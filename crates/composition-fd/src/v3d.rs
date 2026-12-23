//! The Broadcom GPU driver `v3d` (Raspberry Pi 4 and 5) as a producer fence
//! source: a `SUBMIT_CL` job whose render control list walks a long, straight
//! chain of sub-list calls gives a `sync_file` that stays unsignalled until
//! this module rewrites one 32-bit word of the list, and that ends with an
//! error when the word is made to stall the list.
//!
//! Design: `docs/fences/v3d-producer-design.md` (sections 2, 4 and 9.1,
//! mechanism (a1)). This module carries the raw uAPI, the control-list
//! packets and the layout of the hold program; `tools/drm-harness` decides
//! what to do with them (sizing, calibration, the self-test) and stays
//! `#![forbid(unsafe_code)]`.
//!
//! What [`Producer::open`] does, in order (each step names itself in a
//! [`SetupError`]):
//!
//! 1. open the render node read-write (`open`), check the driver is `v3d`
//!    (`DRM_IOCTL_VERSION`: `version`, `driver`) and that `DRM_CAP_SYNCOBJ`
//!    is 1 (`syncobj-cap`);
//! 2. `GET_PARAM` `V3D_HUB_IDENT1` (`get-param`) and decode the generation
//!    from it (`gen`): 42 on the Pi 4, 71 on the Pi 5, anything else is
//!    refused.
//!
//! Then [`Producer::hold_job`] makes one fence (steps `program`,
//! `bo-create`, `bo-offset`, `mmap`, `syncobj`, `submit`, `export`):
//!
//! 1. `CREATE_BO` of the tile-alloc buffer (131 pages), the tile-state
//!    buffer (one page) and the program buffer, and `GET_BO_OFFSET` of each
//!    (it must match the offset `CREATE_BO` returned);
//! 2. the program image ([`program::HoldProgram`]) is built for the program
//!    buffer's GPU address, the buffer is mapped (`MMAP_BO`, `mmap`) and the
//!    image copied in; every gate word is then stored again with its hold
//!    value (one aligned 32-bit store each), a store barrier follows, and
//!    the words are read back (`mmap` names a mismatch);
//! 3. a new syncobj is the `out_sync` of one `SUBMIT_CL` (bin list, render
//!    list, the three buffers, flags 0, no extension);
//! 4. the syncobj is exported as a `sync_file` and its handle destroyed.
//!
//! [`Producer::release`] is one aligned volatile 32-bit store per gate word
//! of the program (the block's GATE, then each group's), followed by one
//! store barrier (`dsb st` on aarch64); [`Producer::stall`] is one store into
//! the block's GATE and the barrier. [`Producer::retire`] unmaps the program
//! and closes the three buffer handles. Dropping the producer releases every
//! job that still holds, then retires all of them.
//!
//! # Why a release returns instead of branching to the exit
//!
//! The first form of this program (design §4.1) released a job by pointing
//! the block's GATE at EXIT: the list left the block with a `Branch`, so
//! the `Branch to Sub-list` that had called the block never got its
//! `Return from sub-list`, and the job ended with that sub-list still open,
//! one level deeper than any list Mesa or IGT builds (their deepest render
//! list is the generic tile list calling the implicit tile list, two
//! levels; the released EXIT made that three). On the Pi 5 (2026-12-19,
//! `3ec4792b:docs/fences/v3d-producer-run-rpi5-2026-12-19.md`) the next hold job of
//! the same process then ended by itself with status 1 about 3 ms after its
//! submit; a job after a run-out (no release) or after a GPU reset held.
//! On the Pi 4 (`v3d-producer-run-rpi4-2026-12-19.md`) every calibration
//! after the first probe's released job was too fast, in every later
//! process. Read from source (Raspberry Pi tree, `R612` = `a1073743767f`,
//! `R618` = `0c0042cbe171`, both re-read for this change; `V` =
//! `drivers/gpu/drm/v3d/`):
//!
//! - **Nothing resets the render control list engine between jobs.**
//!   `v3d_render_job_run` only invalidates caches and writes
//!   `V3D_CLE_CT1QBA` and `V3D_CLE_CT1QEA` (`V`v3d_sched.c `R612:327-328 /
//!   R618:313-314`). Its sub-list return state (`V3D_CLE_CTNRA`,
//!   `V`v3d_regs.h) is left as the last job left it (inferred from the
//!   absence of any write; the hardware is not documented in the tree).
//! - **A GPU reset clears it** (`v3d_reset`, `V`v3d_gem.c `R618:130`), which
//!   matches "a reset clears this" on the board.
//! - **On the Pi 5 kernel only, so does 50 ms of idle.** `R618` has runtime
//!   power management with `pm_runtime_set_autosuspend_delay(dev, 50)`
//!   (`V`v3d_drv.c `R618:434`); suspend powers the core off and resume runs
//!   `v3d_init_hw_state` (`V`v3d_power.c `R618:47-96`). `R612` has neither (no
//!   `v3d_power.c`, no autosuspend in `v3d_drv.c`). That fits the boards:
//!   on the Pi 5 a job created right after a released one (the probe's
//!   next check, F2's second repetition) ended early while F1 after the
//!   self-test held (a modeset in between); on the Pi 4 the state stayed
//!   until a reset, across processes.
//! - **The fresh buffer is not the cause.** Every job already has new
//!   buffers and a newly built image ([`Producer::hold_job`]), and the
//!   kernel flushes the MMU cache and TLB on every buffer map and unmap
//!   (`V`v3d_mmu.c `R618` `v3d_mmu_insert_ptes`, `v3d_mmu_remove_ptes`), so
//!   no released GATE value of an earlier job can be read through a new
//!   job's address (read from source; the re-arm above makes the hold
//!   values explicit anyway).
//!
//! Inferred, not checked on a board: the state that survives is the open
//! sub-list (return stack) of the render CLE. The fix therefore never ends
//! a job inside a sub-list: the chain is two levels deep (top-level calls
//! of groups, each group calling the block), every gate is a `Branch`
//! whose release value is its own `Return`, and EXIT runs only at the top
//! level, so released, run-out and queued jobs all reach `End of rendering`
//! with no sub-list open and never deeper than two levels. The price is a
//! longer release: the rest of the block in progress, then at most about
//! `2 * sqrt(segments)` calls that return at once ([`program::group_size`]).
//! A stalled job still spins inside the block; the reset that ends it
//! clears the engine. The hang check still sees progress during a hold: the
//! return address is a different call site at every block call, and a group
//! lasts `group_size` block calls (milliseconds), far less than the 500 ms
//! period, so the outer return address changes between two samples too.
//!
//! What the kernel does that a caller must know. Read from source in the
//! Raspberry Pi vendor tree at the two board kernels: `R612` =
//! `a1073743767f` (rpi-6.12.y, 6.12.62, Pi 4) and `R618` = `0c0042cbe171`
//! (rpi-6.18.y, 6.18.50, Pi 5); `V` = `drivers/gpu/drm/v3d/`, lines as
//! `R612 / R618` (design §1.2):
//!
//! - **The fence is the render job's.** `out_sync` gets the finished fence
//!   of the last job of the submit, the render job when the flush flag is
//!   clear (`V`v3d_submit.c `R612:1035 / R618:1008`).
//! - **A job that stops moving is reset after 500 to 1000 ms**, and its
//!   fence ends with `-ECANCELED`; a job whose control-list addresses
//!   differ at every 500 ms sample is never reset (`V`v3d_sched.c
//!   `R612:763-788 / R618:761-782`). [`HANG_CHECK`] is that period.
//!   [`Producer::stall`] uses the first, the hold chain relies on the
//!   second.
//! - **One render job runs at a time**, for all clients, and the jobs of
//!   one file run in submission order (`V`v3d_sched.c `R612:872 /
//!   R618:869`). A holding job therefore blocks every other v3d render job
//!   on the board until it is released or its chain runs out.
//! - **The job keeps its buffers.** `v3d_lookup_bos` takes a reference on
//!   every buffer in `bo_handles` and `v3d_job_free` drops it
//!   (`V`v3d_submit.c `R612:107-126, 129-151 / R618:66-85, 88-109`), so
//!   closing the handles while the job runs is safe. A job on the hardware
//!   also outlives the DRM file (design §2.2); only the chain's run-out
//!   ends it then.
//! - **`GET_PARAM` refuses unknown parameters with `EINVAL`**, and wants
//!   `pad` and (for the register parameters) `value` zero on input
//!   (`V`v3d_drv.c `R612:50-118 / R618:51-138`). The reset counters exist
//!   at `R618` only; [`Producer::reset_counter`] is `None` at `R612`.
//! - **`SUBMIT_CL` refuses a non-zero `pad` and unknown flags**
//!   (`V`v3d_submit.c `R612:968-976 / R618:941-949`). The kernel does not parse the
//!   control lists.
//! - **Buffers are write-combined shmem** (`V`v3d_bo.c `R612:94 /
//!   R618:93`), `CREATE_BO` rounds the size up to a page and returns the
//!   GPU address, which is a multiple of 4096 and never 0 (`V`v3d_bo.c
//!   `R618:208-230`; `V3D_MMU_PAGE_SHIFT` 12, `V`v3d_drv.h `R612:22 /
//!   R618:23`).
//!
//! Request numbers and layouts are those of `include/uapi/drm/v3d_drm.h` at
//! both pins (`uapi` below; the two headers differ only by the two reset
//! counter parameters) and of `include/uapi/drm/drm.h`. The host tests check
//! them against values gcc printed from those headers on x86_64.
//!
//! One layout differs between the two kernels: `struct drm_syncobj_handle`
//! is 16 bytes at `R612` (`drm.h:909-915`) and 24 at `R618`, which appends a
//! `point` (`drm.h:942-950`). This module sends the 16-byte form, request
//! `0xc01064c1`: it is the native one at `R612`, and at `R618` the DRM core
//! zero-fills what a shorter request leaves out (`drivers/gpu/drm/drm_ioctl.c`
//! `R612:802-840 / R618:855-893`) and reads `point` only with the timeline
//! flag (`drm_syncobj.c` `R618:898-899`), which is never set here.
//!
//! The control-list packets are read from Mesa `mesa-26.3.2` (commit
//! `959338a325b2`), `src/broadcom/cle/v3d_packet.xml` (`xml` below); the
//! no-op frame is the one of IGT `igt-gpu-tools` `195e35b731b0`,
//! `lib/igt_v3d.c` `igt_v3d_noop_job` (V3D 4.2), with the 7.1 forms of the
//! version-specific packets taken from Mesa's `emit_rcl_prologue`
//! (`src/broadcom/vulkan/v3dvx_meta_common.c:45-186`); see [`cl`].
//!
//! Host-tested only: request numbers, layouts, packet bytes for both
//! generations, the program layout, the generation decode, the sysfs lookup
//! and the error paths on files that are not DRM devices. The kernel round
//! trip is an `#[ignore]`d test that nothing here has run. That the control
//! list engine sees the CPU store, that a hold in the render list runs on
//! 4.2 and 7.1, and that the 7.1 no-op frame completes are open board checks
//! (design §8).

use std::ffi::{c_int, c_void};
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::panthor::{get_cap, DRM_CAP_SYNCOBJ};

/// The driver name `DRM_IOCTL_VERSION` reports for v3d (`DRIVER_NAME`,
/// `V`v3d_drv.c `R612:36 / R618:34`).
pub const V3D_DRIVER_NAME: &str = "v3d";

/// The period of v3d's hang check (`V`v3d_sched.c `R612:874 / R618:870`): a
/// bin or render job whose control-list addresses did not change over one
/// full period is reset and its fence ends with `-ECANCELED`.
pub const HANG_CHECK: Duration = Duration::from_millis(500);

/// The largest program image [`program::HoldProgram::build`] makes: 8 MiB
/// per fence (`V3D_PROGRAM_CAP`, design §4.4; a choice of the design, not a
/// kernel limit).
pub const PROGRAM_CAP: u64 = 8 << 20;

/// Bytes of the tile-alloc buffer: 131 pages, as `igt_v3d_noop_job`
/// (`igt_v3d.c:238`).
pub const TILE_ALLOC_SIZE: u32 = 131 * 4096;
/// Bytes of the tile-state buffer: one page (`igt_v3d.c:239`).
pub const TILE_STATE_SIZE: u32 = 4096;

/// `DRM_V3D_PARAM_V3D_HUB_IDENT1` (`uapi`v3d_drm.h:283): the hub identity
/// register, from which [`Gen`] is decoded.
pub const PARAM_HUB_IDENT1: u32 = 1;
/// `DRM_V3D_PARAM_SUPPORTS_CSD` (`uapi`v3d_drm.h:290).
pub const PARAM_SUPPORTS_CSD: u32 = 8;
/// `DRM_V3D_PARAM_SUPPORTS_MULTISYNC_EXT` (`uapi`v3d_drm.h:293).
pub const PARAM_SUPPORTS_MULTISYNC_EXT: u32 = 11;
/// `DRM_V3D_PARAM_SUPPORTS_CPU_QUEUE` (`uapi`v3d_drm.h:294).
pub const PARAM_SUPPORTS_CPU_QUEUE: u32 = 12;
/// `DRM_V3D_PARAM_GLOBAL_RESET_COUNTER` (`uapi`v3d_drm.h `R618:297`; absent
/// at `R612`, where `GET_PARAM` answers `EINVAL`).
pub const PARAM_GLOBAL_RESET_COUNTER: u32 = 15;
/// `DRM_V3D_PARAM_CONTEXT_RESET_COUNTER` (`uapi`v3d_drm.h `R618:298`; absent
/// at `R612`).
pub const PARAM_CONTEXT_RESET_COUNTER: u32 = 16;

/// `DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE` (`uapi`drm.h
/// `R612:908 / R618:940`).
const DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE: u32 = 1 << 0;

/// `EINVAL`.
const EINVAL: i32 = 22;

/// The `_IOC` encoding of the generic Linux ioctl layout (x86, arm, arm64,
/// riscv), as in `vgem` and `panthor`.
const fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> u32 {
    (dir << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | nr as u32
}
const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;
/// `DRM_IOCTL_BASE`.
const DRM_BASE: u8 = b'd';
/// `DRM_COMMAND_BASE` (`uapi`drm.h `R612:1299 / R618:1359`).
const DRM_COMMAND_BASE: u8 = 0x40;

const fn drm_iowr<T>(nr: u8) -> u32 {
    ioc(IOC_READ | IOC_WRITE, DRM_BASE, nr, std::mem::size_of::<T>())
}
const fn drm_iow<T>(nr: u8) -> u32 {
    ioc(IOC_WRITE, DRM_BASE, nr, std::mem::size_of::<T>())
}

/// `struct drm_v3d_submit_cl` (`uapi`v3d_drm.h:153-224). `bo_handles` is a
/// user pointer to `bo_handle_count` `u32`s, as `u64`; `extensions` is a
/// user pointer the kernel follows only with `DRM_V3D_SUBMIT_EXTENSION`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct SubmitCl {
    bcl_start: u32,
    bcl_end: u32,
    rcl_start: u32,
    rcl_end: u32,
    in_sync_bcl: u32,
    in_sync_rcl: u32,
    out_sync: u32,
    qma: u32,
    qms: u32,
    qts: u32,
    bo_handles: u64,
    bo_handle_count: u32,
    flags: u32,
    perfmon_id: u32,
    pad: u32,
    extensions: u64,
}

/// `struct drm_v3d_wait_bo` (`uapi`v3d_drm.h:234-238). Only its size is
/// used, for [`DRM_IOCTL_V3D_WAIT_BO`]; this module never waits on a buffer.
#[repr(C)]
#[allow(dead_code)]
struct WaitBo {
    handle: u32,
    pad: u32,
    timeout_ns: u64,
}

/// `struct drm_v3d_create_bo` (`uapi`v3d_drm.h:246-260).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct CreateBo {
    size: u32,
    flags: u32,
    handle: u32,
    offset: u32,
}

/// `struct drm_v3d_mmap_bo` (`uapi`v3d_drm.h:273-279).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct MmapBo {
    handle: u32,
    flags: u32,
    offset: u64,
}

/// `struct drm_v3d_get_param` (`uapi`v3d_drm.h `R612:299-303 /
/// R618:301-305`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct GetParam {
    param: u32,
    pad: u32,
    value: u64,
}

/// `struct drm_v3d_get_bo_offset` (`uapi`v3d_drm.h `R612:310-313 /
/// R618:312-315`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct GetBoOffset {
    handle: u32,
    offset: u32,
}

/// `struct drm_gem_close` (`uapi`drm.h `R612:601-607 / R618:607-613`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct GemClose {
    handle: u32,
    pad: u32,
}

/// `struct drm_syncobj_create` (`uapi`drm.h `R612:896-900 / R618:927-931`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct SyncobjCreate {
    handle: u32,
    flags: u32,
}

/// `struct drm_syncobj_destroy` (`uapi`drm.h `R612:902-905 /
/// R618:933-936`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct SyncobjDestroy {
    handle: u32,
    pad: u32,
}

/// `struct drm_syncobj_handle` in its 16-byte form (`uapi`drm.h
/// `R612:909-915`). `R618` appends `__u64 point` (`drm.h:942-950`), which
/// this module leaves out; see the module docs.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct SyncobjHandle {
    handle: u32,
    flags: u32,
    fd: i32,
    pad: u32,
}

// Driver ioctls (`uapi`v3d_drm.h:33-53): `DRM_IOWR(DRM_COMMAND_BASE + nr,
// struct ...)`.
/// `DRM_IOCTL_V3D_SUBMIT_CL` = `0xc0486440`.
pub const DRM_IOCTL_V3D_SUBMIT_CL: u32 = drm_iowr::<SubmitCl>(DRM_COMMAND_BASE);
/// `DRM_IOCTL_V3D_WAIT_BO` = `0xc0106441` (listed for the design's table;
/// not called here).
pub const DRM_IOCTL_V3D_WAIT_BO: u32 = drm_iowr::<WaitBo>(DRM_COMMAND_BASE + 1);
/// `DRM_IOCTL_V3D_CREATE_BO` = `0xc0106442`.
pub const DRM_IOCTL_V3D_CREATE_BO: u32 = drm_iowr::<CreateBo>(DRM_COMMAND_BASE + 2);
/// `DRM_IOCTL_V3D_MMAP_BO` = `0xc0106443`.
pub const DRM_IOCTL_V3D_MMAP_BO: u32 = drm_iowr::<MmapBo>(DRM_COMMAND_BASE + 3);
/// `DRM_IOCTL_V3D_GET_PARAM` = `0xc0106444`.
pub const DRM_IOCTL_V3D_GET_PARAM: u32 = drm_iowr::<GetParam>(DRM_COMMAND_BASE + 4);
/// `DRM_IOCTL_V3D_GET_BO_OFFSET` = `0xc0086445`.
pub const DRM_IOCTL_V3D_GET_BO_OFFSET: u32 = drm_iowr::<GetBoOffset>(DRM_COMMAND_BASE + 5);

/// `DRM_IOW(0x09, struct drm_gem_close)` = `0x40086409`.
const DRM_IOCTL_GEM_CLOSE: u32 = drm_iow::<GemClose>(0x09);
/// `DRM_IOWR(0xBF, struct drm_syncobj_create)` = `0xc00864bf`.
const DRM_IOCTL_SYNCOBJ_CREATE: u32 = drm_iowr::<SyncobjCreate>(0xbf);
/// `DRM_IOWR(0xC0, struct drm_syncobj_destroy)` = `0xc00864c0`.
const DRM_IOCTL_SYNCOBJ_DESTROY: u32 = drm_iowr::<SyncobjDestroy>(0xc0);
/// `DRM_IOWR(0xC1, struct drm_syncobj_handle)` with the 16-byte struct =
/// `0xc01064c1`, the number of `R612` (`R618`: `0xc01864c1`; module docs).
const DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD: u32 = drm_iowr::<SyncobjHandle>(0xc1);

/// The request parameter type of the C library's `ioctl`: `unsigned long`
/// in glibc, `int` in musl.
#[cfg(not(target_env = "musl"))]
type Request = std::ffi::c_ulong;
#[cfg(target_env = "musl")]
type Request = c_int;

const PROT_READ: c_int = 0x1;
const PROT_WRITE: c_int = 0x2;
const MAP_SHARED: c_int = 0x01;
/// `MAP_FAILED`, `(void *) -1`.
const MAP_FAILED: *mut c_void = !0usize as *mut c_void;

unsafe extern "C" {
    /// `int ioctl(int fd, unsigned long request, ...)` of the C library.
    fn ioctl(fd: c_int, request: Request, ...) -> c_int;
    /// `void *mmap(void *addr, size_t len, int prot, int flags, int fd,
    /// off_t off)` with a 64-bit `off_t` (64-bit targets and musl).
    #[cfg(any(target_pointer_width = "64", target_env = "musl"))]
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: c_int,
        flags: c_int,
        fd: c_int,
        off: i64,
    ) -> *mut c_void;
    /// glibc's `mmap64` on 32-bit targets, whose `mmap` takes a 32-bit
    /// `off_t`; DRM mmap offsets are above 4 GiB on 64-bit kernels.
    #[cfg(all(target_pointer_width = "32", not(target_env = "musl")))]
    #[link_name = "mmap64"]
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: c_int,
        flags: c_int,
        fd: c_int,
        off: i64,
    ) -> *mut c_void;
    /// `int munmap(void *addr, size_t len)`.
    fn munmap(addr: *mut c_void, len: usize) -> c_int;
}

/// An ioctl argument struct and the one request that takes it.
///
/// # Safety
///
/// `Self` is `#[repr(C)]` with the layout of the kernel struct of
/// `REQUEST` (for [`SyncobjHandle`]: a prefix of it that the kernel
/// zero-extends), and `REQUEST` encodes `size_of::<Self>()`, so the kernel
/// reads and writes only within the value. Every user pointer inside the
/// value (`SubmitCl::bo_handles`), in every value passed to [`drm_ioctl`],
/// is either 0 with a count of 0, or points to live memory of at least the
/// stated count of `u32`s for the whole call.
unsafe trait DrmArg {
    const REQUEST: u32;
}

// SAFETY: layout checked in the tests. Values are only built in
// `Producer::submit`, which points `bo_handles` at a live local array of
// exactly `bo_handle_count` `u32`s that outlives the call, and leaves
// `extensions` 0 with the extension flag clear.
unsafe impl DrmArg for SubmitCl {
    const REQUEST: u32 = DRM_IOCTL_V3D_SUBMIT_CL;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for CreateBo {
    const REQUEST: u32 = DRM_IOCTL_V3D_CREATE_BO;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for MmapBo {
    const REQUEST: u32 = DRM_IOCTL_V3D_MMAP_BO;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for GetParam {
    const REQUEST: u32 = DRM_IOCTL_V3D_GET_PARAM;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for GetBoOffset {
    const REQUEST: u32 = DRM_IOCTL_V3D_GET_BO_OFFSET;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for GemClose {
    const REQUEST: u32 = DRM_IOCTL_GEM_CLOSE;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for SyncobjCreate {
    const REQUEST: u32 = DRM_IOCTL_SYNCOBJ_CREATE;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for SyncobjDestroy {
    const REQUEST: u32 = DRM_IOCTL_SYNCOBJ_DESTROY;
}
// SAFETY: plain integers; the 16-byte layout is the whole kernel struct at
// R612 and its first 16 bytes at R618, where the kernel zero-fills the rest
// (module docs). Layout checked in the tests.
unsafe impl DrmArg for SyncobjHandle {
    const REQUEST: u32 = DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD;
}

/// Calls `T::REQUEST` on `fd` with `arg`, restarting on `EINTR`/`EAGAIN`
/// as libdrm does. The plain errno comes back as the [`io::Error`].
fn drm_ioctl<T: DrmArg>(fd: BorrowedFd<'_>, arg: &mut T) -> io::Result<()> {
    loop {
        // SAFETY: `fd` is borrowed, so open for the whole call. By the
        // `DrmArg` contract the request matches the `#[repr(C)]` layout and
        // size of `T`, and every user pointer inside `arg` is 0 or valid
        // for what it describes; `arg` is a live, exclusively borrowed value.
        let ret = unsafe { ioctl(fd.as_raw_fd(), T::REQUEST as Request, arg as *mut T) };
        if ret >= 0 {
            return Ok(());
        }
        let err = io::Error::last_os_error();
        if !matches!(
            err.kind(),
            io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
        ) {
            return Err(err);
        }
    }
}

/// Makes stores to a write-combined mapping visible to other bus masters
/// before returning: `dsb st` on aarch64 (v3d buffers are mapped
/// write-combined, so a store can otherwise sit in the core's write
/// buffer), a sequentially consistent fence elsewhere (the host tests; 32-bit
/// arm builds get the fence only, which is not known to drain the buffer).
fn store_barrier() {
    #[cfg(target_arch = "aarch64")]
    // SAFETY: `dsb st` takes no operand, reads and writes no register or
    // memory Rust knows about, uses no stack and is allowed at EL0. It only
    // waits until earlier stores of this core have completed.
    unsafe {
        core::arch::asm!("dsb st", options(nostack, preserves_flags));
    }
    #[cfg(not(target_arch = "aarch64"))]
    std::sync::atomic::fence(Ordering::SeqCst);
}

/// Finds the render node of the v3d device through sysfs, without opening
/// any DRM device: [`crate::panthor::find_render_node`] for
/// [`V3D_DRIVER_NAME`]. `None` when there is none (never a `card` node, and
/// never the `vc4` display device). Pass [`crate::vgem::SYS_CLASS_DRM`] and
/// [`crate::vgem::DEV_DRI`] on a board.
pub fn find_render_node(sys_class_drm: &Path, dev_dri: &Path) -> io::Result<Option<PathBuf>> {
    crate::panthor::find_render_node(sys_class_drm, dev_dri, V3D_DRIVER_NAME)
}

/// The V3D generations this module has control lists for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gen {
    /// V3D 4.2: BCM2711, Raspberry Pi 4 (`brcm,2711-v3d`).
    V42,
    /// V3D 7.1: BCM2712, Raspberry Pi 5 (`brcm,2712-v3d`).
    V71,
}

impl Gen {
    /// The generation of the `V3D_HUB_IDENT1` value `ident1`
    /// ([`hub_ident1_version`]): 42 and 71 only.
    pub fn from_hub_ident1(ident1: u32) -> Result<Gen, UnknownGen> {
        match hub_ident1_version(ident1) {
            42 => Ok(Gen::V42),
            71 => Ok(Gen::V71),
            other => Err(UnknownGen(other)),
        }
    }

    /// 42 or 71, as the kernel's `v3d->ver` and the harness's `gen=` field.
    pub fn number(self) -> u32 {
        match self {
            Gen::V42 => 42,
            Gen::V71 => 71,
        }
    }
}

impl fmt::Display for Gen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.number())
    }
}

/// The version the kernel computes from `V3D_HUB_IDENT1` at probe: `TVER *
/// 10 + REV`, with `TVER` in bits 3:0 and `REV` in bits 7:4 (`V`v3d_regs.h
/// `R618:46-49`; `V`v3d_drv.c `R612:378-380 / R618:418-420`).
pub fn hub_ident1_version(ident1: u32) -> u32 {
    (ident1 & 0xf) * 10 + ((ident1 >> 4) & 0xf)
}

/// A `V3D_HUB_IDENT1` version other than 42 or 71 (for the harness's
/// `v3d-unknown-gen-<n>` reason; `.0` is `<n>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownGen(pub u32);

impl fmt::Display for UnknownGen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "V3D generation {} has no control lists here (42 and 71 do)",
            self.0
        )
    }
}

impl std::error::Error for UnknownGen {}

/// The control-list (CL) packets this module emits, encoded from the field
/// positions of Mesa's `src/broadcom/cle/v3d_packet.xml` (mesa-26.3.2).
/// Pure functions, host-tested byte by byte.
///
/// Read from source (Mesa 26.3.2, `xml`; `gen_pack_header.py` output as
/// shipped in IGT `lib/v3d/v3d_packet.h` for 4.2):
///
/// - a packet is one opcode byte followed by its fields, packed little
///   endian from bit 0 of the byte after the opcode; its length is the
///   opcode plus the bytes up to the highest field bit;
/// - a field marked `minus_one` stores the value less 1;
/// - a 32-bit `address` field holds the GPU address as is; the 26-bit
///   address of `Multicore Rendering Tile List Set Base` (bits 6-31) holds
///   bits 6-31 of a 64-byte aligned address, so the four bytes are the
///   address with the set number in its low bits;
/// - packets whose `xml` entry carries `max_ver="42"` or `min_ver="71"`
///   differ between the Pi 4 and the Pi 5; those functions take a
///   [`Gen`] or are named `_v42` / `_v71`.
///
/// Inferred, not read: that `NOP`, `Branch`, `Branch to Sub-list` and
/// `Return from sub-list` are valid in a render list before the rendering
/// configuration (design §2.5, §8), and that the 7.1 no-op frame below
/// completes: IGT has only the 4.2 one.
pub mod cl {
    use super::Gen;

    /// `NOP` (`xml`:428).
    pub const OP_NOP: u8 = 1;
    /// `Flush` (`xml`:429).
    pub const OP_FLUSH: u8 = 4;
    /// `Start Tile Binning` (`xml`:431).
    pub const OP_START_TILE_BINNING: u8 = 6;
    /// `End of rendering` (`xml`:438).
    pub const OP_END_OF_RENDERING: u8 = 13;
    /// `Branch` (`xml`:448).
    pub const OP_BRANCH: u8 = 16;
    /// `Branch to Sub-list` (`xml`:452).
    pub const OP_BRANCH_TO_SUB_LIST: u8 = 17;
    /// `Return from sub-list` (`xml`:456).
    pub const OP_RETURN_FROM_SUB_LIST: u8 = 18;
    /// `Flush VCD cache` (`xml`:457).
    pub const OP_FLUSH_VCD_CACHE: u8 = 19;
    /// `Start Address of Generic Tile List` (`xml`:459).
    pub const OP_START_ADDRESS_OF_GENERIC_TILE_LIST: u8 = 20;
    /// `Branch to Implicit Tile List` (`xml`:464).
    pub const OP_BRANCH_TO_IMPLICIT_TILE_LIST: u8 = 21;
    /// `Supertile Coordinates` (`xml`:475).
    pub const OP_SUPERTILE_COORDINATES: u8 = 23;
    /// `Clear Tile Buffers` (4.2, `xml`:480) and `Clear Render Targets`
    /// (7.1, `xml`:485): the same code.
    pub const OP_CLEAR: u8 = 25;
    /// `End of Loads` (`xml`:487).
    pub const OP_END_OF_LOADS: u8 = 26;
    /// `End of Tile Marker` (`xml`:489).
    pub const OP_END_OF_TILE_MARKER: u8 = 27;
    /// `Store Tile Buffer General` (`xml`:491).
    pub const OP_STORE_TILE_BUFFER_GENERAL: u8 = 29;
    /// `Number of Layers` (`xml`:939).
    pub const OP_NUMBER_OF_LAYERS: u8 = 119;
    /// `Tile Binning Mode Cfg` (`xml`:943, :967).
    pub const OP_TILE_BINNING_MODE_CFG: u8 = 120;
    /// `Tile Rendering Mode Cfg (...)`, sub-typed by its `sub-id` field
    /// (`xml`:996-1157).
    pub const OP_TILE_RENDERING_MODE_CFG: u8 = 121;
    /// `Multicore Rendering Supertile Cfg` (`xml`:1164).
    pub const OP_MULTICORE_RENDERING_SUPERTILE_CFG: u8 = 122;
    /// `Multicore Rendering Tile List Set Base` (`xml`:1179).
    pub const OP_MULTICORE_RENDERING_TILE_LIST_SET_BASE: u8 = 123;
    /// `Tile Coordinates Implicit` (`xml`:1185).
    pub const OP_TILE_COORDINATES_IMPLICIT: u8 = 125;
    /// `Tile List Initial Block Size` (`xml`:1187).
    pub const OP_TILE_LIST_INITIAL_BLOCK_SIZE: u8 = 126;

    /// `Internal BPP` 32 (`xml`:135-139).
    const INTERNAL_BPP_32: u64 = 0;
    /// `Internal Type` 8 (`xml`:123-133), the 4.2 colour type of
    /// `igt_v3d_noop_job`.
    const INTERNAL_TYPE_8: u64 = 2;
    /// `Render Target Type Clamp` 8 (`xml`:154-175, 7.1): type 8, no
    /// clamping (Mesa `clamp_for_format_and_type`,
    /// `v3dvx_cmd_buffer.c:870-871`).
    const RENDER_TARGET_TYPE_CLAMP_8: u64 = 8;
    /// `Store Tile Buffer General` buffer `None` (`xml`:521).
    const STORE_NONE: u64 = 8;
    /// The 7.1 `Log2 Tile Width` / `Height` value for 64 pixels
    /// (`xml`:971-982): the tile size Mesa picks on 7.1 for one 32 bpp
    /// render target without multisampling (`v3d_choose_tile_size`,
    /// `src/broadcom/common/v3d_util.c:133-178`; `log2_tile_size`,
    /// `v3d_util.h:84-99`).
    pub const LOG2_TILE_SIZE_64_V71: u64 = 3;
    /// The 7.1 render target stride for that tile, in 128-bit units over two
    /// rows: `tile_width * bpp_words / 2` = `64 * 1 / 2`
    /// (`v3d_compute_rt_row_row_stride_128_bits`, `v3d_util.c:315-325`).
    pub const RT_STRIDE_64_BPP32_V71: u64 = 32;

    /// `value` as the field at bits `start..start + size` of a packet body.
    ///
    /// # Panics
    ///
    /// When `value` does not fit `size` bits.
    fn field(value: u64, start: u32, size: u32) -> u128 {
        assert!(
            size >= 64 || value >> size == 0,
            "value {value:#x} over {size} bits"
        );
        (value as u128) << start
    }

    /// A packet of `N` bytes: `code`, then the low `N - 1` bytes of `body`,
    /// little endian.
    ///
    /// # Panics
    ///
    /// When `body` has bits beyond the packet.
    fn packet<const N: usize>(code: u8, body: u128) -> [u8; N] {
        let mut out = [0u8; N];
        out[0] = code;
        let bytes = body.to_le_bytes();
        assert!(
            bytes[N - 1..].iter().all(|b| *b == 0),
            "packet {code} body {body:#x} over {} bytes",
            N - 1
        );
        out[1..].copy_from_slice(&bytes[..N - 1]);
        out
    }

    /// `NOP`: `[1]`.
    pub fn nop() -> [u8; 1] {
        [OP_NOP]
    }

    /// `Flush`: `[4]`. Ends a bin list.
    pub fn flush() -> [u8; 1] {
        [OP_FLUSH]
    }

    /// `Start Tile Binning`: `[6]`.
    pub fn start_tile_binning() -> [u8; 1] {
        [OP_START_TILE_BINNING]
    }

    /// `End of rendering`: `[13]`. Ends a render list and raises the frame
    /// done interrupt that signals the render job's fence.
    pub fn end_of_rendering() -> [u8; 1] {
        [OP_END_OF_RENDERING]
    }

    /// `Branch` (`xml`:448-450): `[16, address le32]`. Continues at
    /// `address`; no return address is saved.
    pub fn branch(address: u32) -> [u8; 5] {
        packet(OP_BRANCH, field(address.into(), 0, 32))
    }

    /// `Branch to Sub-list` (`xml`:452-454): `[17, address le32]`. Calls
    /// the list at `address`; `Return from sub-list` comes back to the next
    /// packet.
    pub fn branch_to_sub_list(address: u32) -> [u8; 5] {
        packet(OP_BRANCH_TO_SUB_LIST, field(address.into(), 0, 32))
    }

    /// `Return from sub-list`: `[18]`.
    pub fn return_from_sub_list() -> [u8; 1] {
        [OP_RETURN_FROM_SUB_LIST]
    }

    /// `Flush VCD cache`: `[19]`.
    pub fn flush_vcd_cache() -> [u8; 1] {
        [OP_FLUSH_VCD_CACHE]
    }

    /// `Start Address of Generic Tile List` (`xml`:459-462): `[20, start
    /// le32, end le32]`.
    pub fn start_address_of_generic_tile_list(start: u32, end: u32) -> [u8; 9] {
        packet(
            OP_START_ADDRESS_OF_GENERIC_TILE_LIST,
            field(start.into(), 0, 32) | field(end.into(), 32, 32),
        )
    }

    /// `Branch to Implicit Tile List` (`xml`:464-466): `[21, set number]`.
    pub fn branch_to_implicit_tile_list(tile_list_set_number: u8) -> [u8; 2] {
        packet(
            OP_BRANCH_TO_IMPLICIT_TILE_LIST,
            field(tile_list_set_number.into(), 0, 8),
        )
    }

    /// `Supertile Coordinates` (`xml`:475-478): `[23, column, row]`.
    pub fn supertile_coordinates(column: u8, row: u8) -> [u8; 3] {
        packet(
            OP_SUPERTILE_COORDINATES,
            field(column.into(), 0, 8) | field(row.into(), 8, 8),
        )
    }

    /// `Clear Tile Buffers` of V3D 4.2 (`xml`:480-483): `[25, flags]` with
    /// "clear all render targets" in bit 0 and "clear Z/stencil" in bit 1.
    /// Not part of the hold program (the no-op frame of `igt_v3d_noop_job`
    /// clears nothing).
    pub fn clear_tile_buffers_v42(z_stencil: bool, all_render_targets: bool) -> [u8; 2] {
        packet(
            OP_CLEAR,
            field(all_render_targets.into(), 0, 1) | field(z_stencil.into(), 1, 1),
        )
    }

    /// `Clear Render Targets` of V3D 7.1 (`xml`:485): `[25]`, no fields.
    /// Not part of the hold program.
    pub fn clear_render_targets_v71() -> [u8; 1] {
        [OP_CLEAR]
    }

    /// `End of Loads`: `[26]`.
    pub fn end_of_loads() -> [u8; 1] {
        [OP_END_OF_LOADS]
    }

    /// `End of Tile Marker`: `[27]`.
    pub fn end_of_tile_marker() -> [u8; 1] {
        [OP_END_OF_TILE_MARKER]
    }

    /// `Store Tile Buffer General` (`xml`:491-527) storing buffer `None`:
    /// `[29, 8, 0 x 11]`. Every other field (address, stride, format) is 0.
    pub fn store_tile_buffer_general_none() -> [u8; 13] {
        packet(OP_STORE_TILE_BUFFER_GENERAL, field(STORE_NONE, 0, 4))
    }

    /// `Number of Layers` (`xml`:939-941): `[119, layers - 1]`.
    ///
    /// # Panics
    ///
    /// When `layers` is 0.
    pub fn number_of_layers(layers: u8) -> [u8; 2] {
        assert!(layers >= 1, "at least one layer");
        packet(OP_NUMBER_OF_LAYERS, field((layers - 1).into(), 0, 8))
    }

    /// `Tile Binning Mode Cfg` for a frame of `width` x `height` pixels with
    /// one 32 bpp render target, no multisampling and 64-byte tile
    /// allocation blocks.
    ///
    /// - 4.2 (`xml`:943-965): width - 1 in bits 32-47, height - 1 in bits
    ///   48-63, maximum BPP in bits 12-13 (32: 0), render targets - 1 in
    ///   bits 8-11 (0).
    /// - 7.1 (`xml`:967-994): the same sizes; instead of BPP and target
    ///   count, log2 tile width in bits 8-10 and height in bits 11-13
    ///   ([`LOG2_TILE_SIZE_64_V71`]).
    ///
    /// # Panics
    ///
    /// When `width` or `height` is 0.
    pub fn tile_binning_mode_cfg(gen: Gen, width: u16, height: u16) -> [u8; 9] {
        assert!(width >= 1 && height >= 1, "an empty frame");
        let size = field((width - 1).into(), 32, 16) | field((height - 1).into(), 48, 16);
        let mode = match gen {
            Gen::V42 => field(INTERNAL_BPP_32, 12, 2) | field(0, 8, 4),
            Gen::V71 => field(LOG2_TILE_SIZE_64_V71, 8, 3) | field(LOG2_TILE_SIZE_64_V71, 11, 3),
        };
        packet(OP_TILE_BINNING_MODE_CFG, size | mode)
    }

    /// `Tile Rendering Mode Cfg (Common)`, sub-id 0, for a frame of `width`
    /// x `height` pixels with one render target, early Z disabled, depth
    /// type `depth_32f` (0), as `igt_v3d_noop_job` and Mesa's
    /// `emit_rcl_prologue` set it.
    ///
    /// - 4.2 (`xml`:996-1020): render targets - 1 in bits 4-7, width in
    ///   bits 8-23, height in bits 24-39, maximum BPP in bits 40-41, early-Z
    ///   disable in bit 46.
    /// - 7.1 (`xml`:1025-1056): the same without the BPP; log2 tile width
    ///   in bits 52-54 and height in bits 55-57.
    pub fn tile_rendering_mode_cfg_common(gen: Gen, width: u16, height: u16) -> [u8; 9] {
        let shared = field(0, 0, 3)
            | field(0, 4, 4)
            | field(width.into(), 8, 16)
            | field(height.into(), 24, 16)
            | field(1, 46, 1);
        let mode = match gen {
            Gen::V42 => field(INTERNAL_BPP_32, 40, 2),
            Gen::V71 => field(LOG2_TILE_SIZE_64_V71, 52, 3) | field(LOG2_TILE_SIZE_64_V71, 55, 3),
        };
        packet(OP_TILE_RENDERING_MODE_CFG, shared | mode)
    }

    /// `Tile Rendering Mode Cfg (Color)` of V3D 4.2, sub-id 1
    /// (`xml`:1062-1083): render target 0 with internal BPP 32 (bits 4-5),
    /// internal type 8 (bits 6-9) and no clamp (bits 10-11); targets 1-3
    /// zero, as `igt_v3d_noop_job`.
    pub fn tile_rendering_mode_cfg_color_v42() -> [u8; 9] {
        packet(
            OP_TILE_RENDERING_MODE_CFG,
            field(1, 0, 4) | field(INTERNAL_BPP_32, 4, 2) | field(INTERNAL_TYPE_8, 6, 4),
        )
    }

    /// `Tile Rendering Mode Cfg (Render Target Part1)` of V3D 7.1, sub-id 2
    /// (`xml`:1112-1123), for render target 0: base address 0 (bits 7-17),
    /// stride - 1 in bits 18-24 ([`RT_STRIDE_64_BPP32_V71`]), internal BPP
    /// 32 in bits 25-26, type 8 without clamping in bits 27-31, clear colour
    /// 0 in bits 32-63, as Mesa's `emit_rcl_prologue`
    /// (`v3dvx_meta_common.c:141-152`).
    pub fn tile_rendering_mode_cfg_render_target_part1_v71() -> [u8; 9] {
        packet(
            OP_TILE_RENDERING_MODE_CFG,
            field(2, 0, 3)
                | field(0, 3, 3)
                | field(0, 7, 11)
                | field(RT_STRIDE_64_BPP32_V71 - 1, 18, 7)
                | field(INTERNAL_BPP_32, 25, 2)
                | field(RENDER_TARGET_TYPE_CLAMP_8, 27, 5),
        )
    }

    /// `Tile Rendering Mode Cfg (ZS Clear Values)`: stencil clear value in
    /// bits 8-15, the Z clear value as an IEEE float in bits 16-47. The
    /// sub-id is 2 on 4.2 (`xml`:1085-1092) and 1 on 7.1 (`xml`:1094-1101).
    pub fn tile_rendering_mode_cfg_zs_clear_values(gen: Gen, z: f32, stencil: u8) -> [u8; 9] {
        let sub_id = match gen {
            Gen::V42 => 2,
            Gen::V71 => 1,
        };
        packet(
            OP_TILE_RENDERING_MODE_CFG,
            field(sub_id, 0, 4) | field(stencil.into(), 8, 8) | field(z.to_bits().into(), 16, 32),
        )
    }

    /// `Multicore Rendering Supertile Cfg` (`xml`:1164-1177) for a frame of
    /// one tile in one supertile and one bin tile list: supertile width and
    /// height in tiles, less 1, in bits 0-7 and 8-15; frame width and
    /// height in supertiles in bits 16-23 and 24-31; frame width and height
    /// in tiles in bits 32-43 and 44-55; bin tile lists - 1 in bits 61-63.
    pub fn multicore_rendering_supertile_cfg_one_tile() -> [u8; 9] {
        packet(
            OP_MULTICORE_RENDERING_SUPERTILE_CFG,
            field(0, 0, 8)
                | field(0, 8, 8)
                | field(1, 16, 8)
                | field(1, 24, 8)
                | field(1, 32, 12)
                | field(1, 44, 12)
                | field(0, 61, 3),
        )
    }

    /// `Multicore Rendering Tile List Set Base` (`xml`:1179-1182) for tile
    /// list set 0: `[123, address le32]`, the set number in bits 0-3 and
    /// bits 6-31 of the address in place.
    ///
    /// # Panics
    ///
    /// When `address` is not a multiple of 64.
    pub fn multicore_rendering_tile_list_set_base(address: u32) -> [u8; 5] {
        assert!(
            address % 64 == 0,
            "tile list base {address:#x} not 64-byte aligned"
        );
        packet(
            OP_MULTICORE_RENDERING_TILE_LIST_SET_BASE,
            field(0, 0, 4) | field((address >> 6).into(), 6, 26),
        )
    }

    /// `Tile Coordinates Implicit`: `[125]`.
    pub fn tile_coordinates_implicit() -> [u8; 1] {
        [OP_TILE_COORDINATES_IMPLICIT]
    }

    /// `Tile List Initial Block Size` (`xml`:1187-1195) with auto-chained
    /// tile lists (bit 2) and a first block of 64 bytes (bits 0-1: 0):
    /// `[126, 4]`.
    pub fn tile_list_initial_block_size() -> [u8; 2] {
        packet(
            OP_TILE_LIST_INITIAL_BLOCK_SIZE,
            field(1, 2, 1) | field(0, 0, 2),
        )
    }

    /// Bytes of [`bin_list`]: 14.
    pub const BIN_LIST_LEN: usize = 14;
    /// Bytes of [`tile_list`]: 19.
    pub const TILE_LIST_LEN: usize = 19;
    /// Bytes of [`render_exit`]: 56, on both generations.
    pub const RENDER_EXIT_LEN: usize = 56;

    /// The bin list (BCL) of the no-op frame, as `igt_v3d_noop_job`
    /// (`igt_v3d.c:245-267`): one layer, a 1x1 frame, `Flush VCD cache`,
    /// `Start Tile Binning`, `Flush`. [`BIN_LIST_LEN`] bytes.
    pub fn bin_list(gen: Gen) -> Vec<u8> {
        let mut l = Vec::with_capacity(BIN_LIST_LEN);
        l.extend(number_of_layers(1));
        l.extend(tile_binning_mode_cfg(gen, 1, 1));
        l.extend(flush_vcd_cache());
        l.extend(start_tile_binning());
        l.extend(flush());
        l
    }

    /// The generic tile list (ICL) of the no-op frame, as
    /// `igt_v3d_noop_job` (`igt_v3d.c:310-322`): implicit tile coordinates,
    /// `End of Loads`, the implicit tile list of set 0, a store of buffer
    /// `None`, `End of Tile Marker`, `Return from sub-list`. No packet in
    /// it depends on the generation. [`TILE_LIST_LEN`] bytes.
    pub fn tile_list() -> Vec<u8> {
        let mut l = Vec::with_capacity(TILE_LIST_LEN);
        l.extend(tile_coordinates_implicit());
        l.extend(end_of_loads());
        l.extend(branch_to_implicit_tile_list(0));
        l.extend(store_tile_buffer_general_none());
        l.extend(end_of_tile_marker());
        l.extend(return_from_sub_list());
        l
    }

    /// The no-op render (the EXIT part of the hold program): the render
    /// list of `igt_v3d_noop_job` (`igt_v3d.c:269-303, 324-334`) on 4.2,
    /// and the same sequence with the 7.1 packets of Mesa's
    /// `emit_rcl_prologue` on 7.1. [`RENDER_EXIT_LEN`] bytes:
    ///
    /// 1. `Tile Rendering Mode Cfg (Common)` for a 1x1 frame;
    /// 2. 4.2: `... (Color)`; 7.1: `... (Render Target Part1)`;
    /// 3. `... (ZS Clear Values)`, Z 1.0, stencil 0;
    /// 4. `Tile List Initial Block Size`;
    /// 5. `Multicore Rendering Tile List Set Base` at `tile_alloc`;
    /// 6. `Multicore Rendering Supertile Cfg`, one tile;
    /// 7. `Start Address of Generic Tile List`, `tile_list_start` to
    ///    `tile_list_end`;
    /// 8. `Supertile Coordinates` (0, 0);
    /// 9. `End of rendering`.
    ///
    /// # Panics
    ///
    /// When `tile_alloc` is not a multiple of 64.
    pub fn render_exit(
        gen: Gen,
        tile_alloc: u32,
        tile_list_start: u32,
        tile_list_end: u32,
    ) -> Vec<u8> {
        let mut l = Vec::with_capacity(RENDER_EXIT_LEN);
        l.extend(tile_rendering_mode_cfg_common(gen, 1, 1));
        match gen {
            Gen::V42 => l.extend(tile_rendering_mode_cfg_color_v42()),
            Gen::V71 => l.extend(tile_rendering_mode_cfg_render_target_part1_v71()),
        }
        l.extend(tile_rendering_mode_cfg_zs_clear_values(gen, 1.0, 0));
        l.extend(tile_list_initial_block_size());
        l.extend(multicore_rendering_tile_list_set_base(tile_alloc));
        l.extend(multicore_rendering_supertile_cfg_one_tile());
        l.extend(start_address_of_generic_tile_list(
            tile_list_start,
            tile_list_end,
        ));
        l.extend(supertile_coordinates(0, 0));
        l.extend(end_of_rendering());
        l
    }
}

/// The image of one hold job's program buffer and where its parts are
/// (design §4.1, changed to a two-level chain; see "Why a release returns"
/// in the module docs). Pure, host-tested.
pub mod program {
    use super::{cl, Gen, PROGRAM_CAP};
    use std::fmt;

    /// Offset of the bin list in the image.
    pub const BCL_OFFSET: u32 = 0;
    /// Offset of the generic tile list in the image.
    pub const ICL_OFFSET: u32 = 16;
    /// Offset of the NOP block in the image: a multiple of 8, so the GATE
    /// word at [`GATE_IN_BLOCK`] is 4-byte aligned.
    pub const BLOCK_OFFSET: u32 = 64;
    /// Offset of the `Branch` opcode inside the block: the stall target.
    pub const BRANCH_IN_BLOCK: u32 = 3;
    /// Offset of the GATE word, the `Branch`'s address, inside the block.
    pub const GATE_IN_BLOCK: u32 = 4;
    /// Offset of the first NOP after the GATE inside the block: where the
    /// GATE points while the job holds.
    pub const HOLD_IN_BLOCK: u32 = 8;
    /// The smallest block: three NOPs, the `Branch`, seven NOPs, `Return`.
    pub const MIN_BLOCK_BYTES: u32 = 16;
    /// Bytes of one chain segment: one `Branch to Sub-list` of the block.
    pub const SEGMENT_BYTES: u64 = 5;
    /// Offset of a group's gate word inside the group. A group starts like
    /// the block: three NOPs, a `Branch` at +3, its address at +4.
    pub const GATE_IN_GROUP: u32 = 4;
    /// Offset of a group's first block call inside the group: where the
    /// group gate points while the job holds.
    pub const CALLS_IN_GROUP: u32 = 8;

    /// Why [`HoldProgram::build`] refused.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ProgramError {
        /// `block_bytes` is below [`MIN_BLOCK_BYTES`] or not a multiple of 8.
        BlockBytes(u32),
        /// The image would be this many bytes, over [`PROGRAM_CAP`].
        TooLarge(u64),
        /// The program address is 0 or not a multiple of 4096, the
        /// tile-alloc address is not a multiple of 64, or the image would
        /// end beyond the 32-bit address space.
        Address(u32),
    }

    impl fmt::Display for ProgramError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                ProgramError::BlockBytes(b) => write!(
                    f,
                    "NOP block of {b} bytes (need a multiple of 8, at least {MIN_BLOCK_BYTES})"
                ),
                ProgramError::TooLarge(n) => {
                    write!(
                        f,
                        "hold program of {n} bytes over the {PROGRAM_CAP} byte cap"
                    )
                }
                ProgramError::Address(a) => write!(f, "GPU address {a:#x} not usable"),
            }
        }
    }

    impl std::error::Error for ProgramError {}

    /// Block calls per group for a chain of `segments`: the smallest `n`
    /// with `n * n >= segments` (0 for an empty chain). With about as many
    /// groups as calls per group, a release walks at most about `2 * n`
    /// gated calls that return at once (module docs).
    pub fn group_size(segments: u32) -> u32 {
        let s = u64::from(segments);
        let mut n = (s as f64).sqrt() as u64;
        while n * n < s {
            n += 1;
        }
        while n > 0 && (n - 1) * (n - 1) >= s {
            n -= 1;
        }
        n as u32
    }

    /// Groups of a chain of `segments`: `segments / group_size`, rounded
    /// up; the last group may be shorter.
    pub fn group_count(segments: u32) -> u32 {
        match group_size(segments) {
            0 => 0,
            n => segments.div_ceil(n),
        }
    }

    /// Bytes of a group of `calls` block calls: gate head, the calls,
    /// `Return`, NOPs up to a multiple of 8 (so the next group's gate word
    /// is aligned too).
    fn group_bytes(calls: u64) -> u64 {
        (u64::from(CALLS_IN_GROUP) + SEGMENT_BYTES * calls + 1).next_multiple_of(8)
    }

    /// Bytes of all groups of a chain of `segments`.
    fn groups_bytes(segments: u32) -> u64 {
        let n = u64::from(group_size(segments));
        let g = u64::from(group_count(segments));
        if g == 0 {
            return 0;
        }
        let last = u64::from(segments) - (g - 1) * n;
        (g - 1) * group_bytes(n) + group_bytes(last)
    }

    /// Bytes of the image for a block of `block_bytes` and a chain of
    /// `segments` block calls: [`BLOCK_OFFSET`] + block + the groups + one
    /// top-level call per group + the no-op render. The same on both
    /// generations. The harness sizes with this (design §4.3 step 3).
    pub fn image_len(block_bytes: u32, segments: u32) -> u64 {
        u64::from(BLOCK_OFFSET)
            + u64::from(block_bytes)
            + groups_bytes(segments)
            + SEGMENT_BYTES * u64::from(group_count(segments))
            + cl::RENDER_EXIT_LEN as u64
    }

    /// The longest chain whose image with a block of `block_bytes` fits
    /// [`PROGRAM_CAP`]; 0 when not even the empty chain fits.
    pub fn max_segments(block_bytes: u32) -> u32 {
        if image_len(block_bytes, 0) > PROGRAM_CAP {
            return 0;
        }
        // `image_len` grows with `segments`: the largest that fits.
        let (mut lo, mut hi) = (0u32, u32::MAX);
        while lo < hi {
            let mid = lo + (hi - lo).div_ceil(2);
            if image_len(block_bytes, mid) <= PROGRAM_CAP {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        lo
    }

    /// One 32-bit word the CPU rewrites: a `Branch`'s address.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct GateWord {
        /// Offset in the image; a multiple of 4.
        pub offset: u32,
        /// The value while the job holds (the image's value).
        pub hold: u32,
        /// The value that releases: the address of a `Return from
        /// sub-list`.
        pub release: u32,
    }

    /// One hold job's program: the bytes and the addresses a submit and a
    /// release need.
    ///
    /// ```text
    /// BCL    bin list of the no-op frame                    cl::bin_list
    /// ICL    generic tile list of the no-op frame           cl::tile_list
    /// BLOCK  +0  NOP, NOP, NOP
    ///        +3  Branch                                     <- stall target
    ///        +4  u32 GATE = BLOCK+8 (hold) / BLOCK RET (release)
    ///        +8  NOP x (block_bytes - 9)
    ///        RET Return from sub-list                       (at block_bytes-1)
    /// GROUP j (G groups, 8-byte aligned, n calls each, the last may have fewer)
    ///        +0  NOP, NOP, NOP
    ///        +3  Branch
    ///        +4  u32 GGATE_j = GROUP_j+8 (hold) / GROUP_j RET (release)
    ///        +8  Branch to Sub-list(BLOCK) x n
    ///        RET Return from sub-list, then NOPs to a multiple of 8
    /// RCL    TOP:  Branch to Sub-list(GROUP_j) for j = 0..G  (no loop)
    ///        EXIT: the no-op render                         cl::render_exit
    /// ```
    ///
    /// While every gate holds, each top-level call runs one group, whose
    /// calls each run the block's NOPs and return; after the last group
    /// the list reaches EXIT at the top level (the run-out). A release
    /// points every gate at its own `Return`
    /// ([`HoldProgram::release_stores`]): the block call in progress
    /// finishes its NOPs and returns, every later block and group call
    /// returns at once, and EXIT runs at the top level with no sub-list
    /// open. With `stall_va` in the block's GATE the `Branch` jumps to
    /// itself and the hang check resets the GPU.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct HoldProgram {
        /// The image, from the start of the buffer.
        pub image: Vec<u8>,
        /// `bcl_start` of the submit.
        pub bcl_start: u32,
        /// `bcl_end` of the submit (first byte after the bin list).
        pub bcl_end: u32,
        /// `rcl_start` of the submit: the first top-level call, or EXIT
        /// when the chain is empty.
        pub rcl_start: u32,
        /// `rcl_end` of the submit: first byte after EXIT, the image's end.
        pub rcl_end: u32,
        /// GPU address of the generic tile list.
        pub icl_start: u32,
        /// First byte after the generic tile list.
        pub icl_end: u32,
        /// GPU address of the NOP block.
        pub block_va: u32,
        /// Offset of the block's GATE word in the image; a multiple of 4.
        pub gate_offset: u32,
        /// The block GATE's first value: the address of the block's NOPs
        /// after the GATE (hold).
        pub hold_va: u32,
        /// The block GATE's release value: the address of the block's
        /// `Return from sub-list`.
        pub release_va: u32,
        /// The address of EXIT, the no-op render at the top level.
        pub exit_va: u32,
        /// The value that stalls: the address of the block's `Branch`.
        pub stall_va: u32,
        /// Block calls per group ([`group_size`]).
        pub group_size: u32,
        /// The gate of each group, in address order.
        pub group_gates: Vec<GateWord>,
    }

    impl HoldProgram {
        /// Builds the program for generation `gen`, to be loaded at GPU
        /// address `base_va`, with the tile-alloc buffer at `tile_alloc_va`,
        /// a NOP block of `block_bytes` and a chain of `segments` block
        /// calls in [`group_count`] groups. `segments` may be 0 (the
        /// calibration's empty chain).
        pub fn build(
            gen: Gen,
            base_va: u32,
            tile_alloc_va: u32,
            block_bytes: u32,
            segments: u32,
        ) -> Result<HoldProgram, ProgramError> {
            if block_bytes < MIN_BLOCK_BYTES || block_bytes % 8 != 0 {
                return Err(ProgramError::BlockBytes(block_bytes));
            }
            let len = image_len(block_bytes, segments);
            if len > PROGRAM_CAP {
                return Err(ProgramError::TooLarge(len));
            }
            if base_va == 0 || base_va % 4096 != 0 || u64::from(base_va) + len > u64::from(u32::MAX)
            {
                return Err(ProgramError::Address(base_va));
            }
            if tile_alloc_va % 64 != 0 {
                return Err(ProgramError::Address(tile_alloc_va));
            }
            // All offsets are below `len` <= PROGRAM_CAP, so they fit u32
            // and usize, and `base_va + offset` cannot overflow (checked).
            let groups_offset = BLOCK_OFFSET + block_bytes;
            let rcl_offset = groups_offset + groups_bytes(segments) as u32;
            let n = group_size(segments);
            let exit_offset = rcl_offset + 5 * group_count(segments);
            let va = |offset: u32| base_va + offset;

            let bcl = cl::bin_list(gen);
            let icl = cl::tile_list();
            let icl_start = va(ICL_OFFSET);
            let icl_end = icl_start + icl.len() as u32;
            let block_va = va(BLOCK_OFFSET);
            let hold_va = block_va + HOLD_IN_BLOCK;
            let release_va = block_va + block_bytes - 1;

            // Everything not written below is a NOP: the gaps between the
            // lists, the block's body and the padding after each group.
            let mut image = vec![cl::OP_NOP; len as usize];
            image[..bcl.len()].copy_from_slice(&bcl);
            let at = ICL_OFFSET as usize;
            image[at..at + icl.len()].copy_from_slice(&icl);

            let block = &mut image[BLOCK_OFFSET as usize..groups_offset as usize];
            let gate = GATE_IN_BLOCK as usize;
            block[BRANCH_IN_BLOCK as usize..gate + 4].copy_from_slice(&cl::branch(hold_va));
            block[block_bytes as usize - 1] = cl::OP_RETURN_FROM_SUB_LIST;

            let call_block = cl::branch_to_sub_list(block_va);
            let mut group_gates = Vec::with_capacity(group_count(segments) as usize);
            let mut top = rcl_offset as usize;
            let mut offset = groups_offset;
            let mut left = segments;
            while left > 0 {
                let calls = left.min(n);
                left -= calls;
                let group_va = va(offset);
                let start = offset as usize;
                let first = start + CALLS_IN_GROUP as usize;
                let ret = first + 5 * calls as usize;
                image[start + BRANCH_IN_BLOCK as usize..first]
                    .copy_from_slice(&cl::branch(group_va + CALLS_IN_GROUP));
                for call in image[first..ret].chunks_exact_mut(5) {
                    call.copy_from_slice(&call_block);
                }
                image[ret] = cl::OP_RETURN_FROM_SUB_LIST;
                group_gates.push(GateWord {
                    offset: offset + GATE_IN_GROUP,
                    hold: group_va + CALLS_IN_GROUP,
                    release: va(ret as u32),
                });
                image[top..top + 5].copy_from_slice(&cl::branch_to_sub_list(group_va));
                top += 5;
                offset += group_bytes(u64::from(calls)) as u32;
            }
            debug_assert_eq!(offset, rcl_offset);
            debug_assert_eq!(top, exit_offset as usize);
            let exit = cl::render_exit(gen, tile_alloc_va, icl_start, icl_end);
            image[exit_offset as usize..].copy_from_slice(&exit);

            Ok(HoldProgram {
                image,
                bcl_start: va(BCL_OFFSET),
                bcl_end: va(BCL_OFFSET) + bcl.len() as u32,
                rcl_start: va(rcl_offset),
                rcl_end: va(len as u32),
                icl_start,
                icl_end,
                block_va,
                gate_offset: BLOCK_OFFSET + GATE_IN_BLOCK,
                hold_va,
                release_va,
                exit_va: va(exit_offset),
                stall_va: block_va + BRANCH_IN_BLOCK,
                group_size: n,
                group_gates,
            })
        }

        /// The block's GATE.
        pub fn block_gate(&self) -> GateWord {
            GateWord {
                offset: self.gate_offset,
                hold: self.hold_va,
                release: self.release_va,
            }
        }

        /// Every gate: the block's first, then the groups' in address
        /// order. This is the order of [`HoldProgram::arm_stores`] and
        /// [`HoldProgram::release_stores`].
        pub fn gates(&self) -> Vec<GateWord> {
            let mut all = Vec::with_capacity(1 + self.group_gates.len());
            all.push(self.block_gate());
            all.extend(self.group_gates.iter().copied());
            all
        }

        /// `(offset, value)` stores that put every gate in its hold
        /// position, in [`HoldProgram::gates`] order. The image already
        /// holds these values; the producer stores them again after
        /// loading the image and before the submit, then a store barrier,
        /// and reads them back, so each gate of a new job is armed by one
        /// aligned 32-bit store of its own.
        pub fn arm_stores(&self) -> Vec<(u32, u32)> {
            self.gates().iter().map(|w| (w.offset, w.hold)).collect()
        }

        /// `(offset, value)` stores that release the job, in
        /// [`HoldProgram::gates`] order: the block's GATE first, so the
        /// group in progress stops running NOPs at once, then each group's
        /// gate, so the remaining top-level calls return at once. Every
        /// store points a `Branch` at a `Return`; none touches a call. The
        /// end state does not depend on the order (each store only
        /// shortens the walk, and every path stays balanced); the order is
        /// fixed so the tests can pin it.
        pub fn release_stores(&self) -> Vec<(u32, u32)> {
            self.gates().iter().map(|w| (w.offset, w.release)).collect()
        }

        /// The `(offset, value)` store that stalls the job: the block's
        /// GATE pointed at its own `Branch`.
        pub fn stall_store(&self) -> (u32, u32) {
            (self.gate_offset, self.stall_va)
        }
    }
}

/// The step of [`Producer::open`] or [`Producer::hold_job`] that failed.
/// [`SetupStep::as_str`] gives the names the harness puts in its
/// `v3d-setup-failed-<step>` and `v3d-calibration-failed-<what>` reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupStep {
    /// Opening the node (`NotFound`, `PermissionDenied`, ...).
    Open,
    /// `DRM_IOCTL_VERSION` failed (`ENOTTY`: not a DRM device).
    Version,
    /// The node's driver is not `v3d` (`InvalidInput`).
    Driver,
    /// `DRM_IOCTL_GET_CAP` failed, or `DRM_CAP_SYNCOBJ` is 0 (`Unsupported`).
    SyncobjCap,
    /// `GET_PARAM` of `V3D_HUB_IDENT1`.
    GetParam,
    /// The generation is neither 42 nor 71
    /// ([`SetupError::unknown_gen`] gives the number).
    Gen,
    /// The program does not fit (block size, [`PROGRAM_CAP`], address).
    Program,
    /// `CREATE_BO`.
    BoCreate,
    /// `GET_BO_OFFSET`, or an offset other than the one `CREATE_BO` gave.
    BoOffset,
    /// `MMAP_BO` or `mmap`.
    Mmap,
    /// `DRM_IOCTL_SYNCOBJ_CREATE`.
    Syncobj,
    /// `SUBMIT_CL`.
    Submit,
    /// `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD` (the `sync_file` export).
    Export,
}

impl SetupStep {
    /// The step's kebab-case name: `open`, `version`, `driver`,
    /// `syncobj-cap`, `get-param`, `gen`, `program`, `bo-create`,
    /// `bo-offset`, `mmap`, `syncobj`, `submit`, `export`.
    pub fn as_str(self) -> &'static str {
        match self {
            SetupStep::Open => "open",
            SetupStep::Version => "version",
            SetupStep::Driver => "driver",
            SetupStep::SyncobjCap => "syncobj-cap",
            SetupStep::GetParam => "get-param",
            SetupStep::Gen => "gen",
            SetupStep::Program => "program",
            SetupStep::BoCreate => "bo-create",
            SetupStep::BoOffset => "bo-offset",
            SetupStep::Mmap => "mmap",
            SetupStep::Syncobj => "syncobj",
            SetupStep::Submit => "submit",
            SetupStep::Export => "export",
        }
    }
}

impl fmt::Display for SetupStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A failed step and its error.
#[derive(Debug)]
pub struct SetupError {
    /// Which step failed.
    pub step: SetupStep,
    /// The error of that step (the kernel's errno where there is one).
    pub error: io::Error,
}

impl SetupError {
    fn at(step: SetupStep) -> impl FnOnce(io::Error) -> SetupError {
        move |error| SetupError { step, error }
    }

    /// The error of step [`SetupStep::Gen`] for generation `unknown`.
    pub fn from_unknown_gen(unknown: UnknownGen) -> SetupError {
        SetupError {
            step: SetupStep::Gen,
            error: io::Error::new(io::ErrorKind::Unsupported, unknown),
        }
    }

    /// The generation number when the step is [`SetupStep::Gen`] (for
    /// `v3d-unknown-gen-<n>`).
    pub fn unknown_gen(&self) -> Option<u32> {
        if self.step != SetupStep::Gen {
            return None;
        }
        self.error
            .get_ref()
            .and_then(|inner| inner.downcast_ref::<UnknownGen>())
            .map(|unknown| unknown.0)
    }
}

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "v3d setup step {} failed: {}", self.step, self.error)
    }
}

impl std::error::Error for SetupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}

impl From<SetupError> for io::Error {
    fn from(e: SetupError) -> io::Error {
        io::Error::new(e.error.kind(), e)
    }
}

/// `Ok(None)` for the `EINVAL` with which `GET_PARAM` refuses a parameter
/// the kernel does not have; other results unchanged.
fn optional_param(result: io::Result<u64>) -> io::Result<Option<u64>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.raw_os_error() == Some(EINVAL) => Ok(None),
        Err(e) => Err(e),
    }
}

/// The CPU mapping of a program buffer.
#[derive(Debug)]
struct Mapping {
    ptr: NonNull<u8>,
    len: usize,
}

impl Mapping {
    /// `mmap`s `len` bytes of `fd` at `offset`, read-write and shared.
    fn new(fd: BorrowedFd<'_>, len: usize, offset: u64) -> io::Result<Mapping> {
        let off = i64::try_from(offset)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "mmap offset over i64::MAX"))?;
        // SAFETY: a new mapping at an address the kernel chooses (null
        // hint, no MAP_FIXED), so no existing memory is replaced; `fd` is
        // open for the call. The result is checked before use.
        let ptr = unsafe {
            mmap(
                std::ptr::null_mut(),
                len,
                PROT_READ | PROT_WRITE,
                MAP_SHARED,
                fd.as_raw_fd(),
                off,
            )
        };
        if ptr == MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        let ptr = NonNull::new(ptr.cast::<u8>())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "mmap returned null"))?;
        Ok(Mapping { ptr, len })
    }

    /// Copies `image` to the start of the mapping.
    ///
    /// # Panics
    ///
    /// When `image` is longer than the mapping.
    fn load(&self, image: &[u8]) {
        assert!(image.len() <= self.len, "image over the mapping");
        // SAFETY: the destination is the live mapping, writable
        // (PROT_WRITE) and at least `image.len()` bytes long (checked);
        // the source is a live slice; a fresh mapping cannot overlap it.
        // No job reads the buffer yet: the image is loaded before the
        // submit.
        unsafe { std::ptr::copy_nonoverlapping(image.as_ptr(), self.ptr.as_ptr(), image.len()) }
    }

    /// The address of the 4-byte word at `offset`.
    ///
    /// # Panics
    ///
    /// When the word is not inside the mapping or not 4-byte aligned.
    fn word(&self, offset: u32) -> *mut u32 {
        let offset = offset as usize;
        assert!(offset % 4 == 0 && offset + 4 <= self.len, "word {offset}");
        self.ptr.as_ptr().wrapping_add(offset).cast::<u32>()
    }

    fn read_u32(&self, offset: u32) -> u32 {
        let p = self.word(offset);
        // SAFETY: `p` is 4-byte aligned and inside the live mapping
        // (checked in `word`; the mapping is page aligned). The GPU reads
        // the same memory, hence the volatile access.
        u32::from_le(unsafe { p.read_volatile() })
    }

    /// One aligned 32-bit store, so the control list engine sees the old
    /// or the new address and never a mix (inferred: an aligned word store
    /// is a single bus write).
    fn write_u32(&self, offset: u32, value: u32) {
        let p = self.word(offset);
        // SAFETY: as in `read_u32`; the mapping is writable (PROT_WRITE)
        // and only reached through this type, which `Producer` owns.
        unsafe { p.write_volatile(value.to_le()) }
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: `ptr`/`len` are exactly what `mmap` returned, unmapped
        // once, here; no reference into the mapping outlives `self`
        // (accesses go through raw pointers within one call).
        let _ = unsafe { munmap(self.ptr.as_ptr().cast::<c_void>(), self.len) };
    }
}

/// What the GATE of a job was last set to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gate {
    Hold,
    Released,
    Stalled,
}

/// One submitted hold job, kept by the [`Producer`].
#[derive(Debug)]
struct Job {
    serial: u64,
    /// Program, tile-alloc and tile-state buffer handles.
    bos: [u32; 3],
    map: Mapping,
    gate_offset: u32,
    /// [`program::HoldProgram::release_stores`]: every gate to its
    /// `Return`, the block's first.
    release: Vec<(u32, u32)>,
    /// [`program::HoldProgram::stall_store`].
    stall: (u32, u32),
    gate: Gate,
}

impl Job {
    /// The release stores, one aligned 32-bit store each, in order. The
    /// caller issues the store barrier.
    fn store_release(&self) {
        for &(offset, value) in &self.release {
            self.map.write_u32(offset, value);
        }
    }
}

/// A hold job of a [`Producer`]: the token for [`Producer::release`],
/// [`Producer::stall`] and [`Producer::retire`]. Dropping it without
/// retiring leaves the job to the producer's own drop.
#[derive(Debug, PartialEq, Eq)]
pub struct HoldJob {
    producer: u64,
    serial: u64,
}

/// A v3d render client that makes job fences on demand (see the module
/// docs). It only holds the open render node and the buffers of its live
/// jobs.
///
/// Dropping it releases every job whose GATE still holds (so no job is
/// left to its run-out), unmaps the programs, closes the buffer handles and
/// the file. A `sync_file` handed out keeps its fence. A stalled job is
/// left to the hang check.
#[derive(Debug)]
pub struct Producer {
    file: File,
    id: u64,
    gen: Gen,
    hub_ident1: u32,
    jobs: Vec<Job>,
    next_serial: u64,
}

/// Gives every [`Producer`] its own id, so a [`HoldJob`] of one is never
/// taken for a job of another.
static NEXT_PRODUCER_ID: AtomicU64 = AtomicU64::new(1);

impl Producer {
    /// Opens the existing render node `path` read-write, checks the driver
    /// and the syncobj capability and reads the generation (see the module
    /// docs). Never creates the node, never loads anything and submits
    /// nothing. The error names the step.
    pub fn open(path: &Path) -> Result<Producer, SetupError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(false)
            .open(path)
            .map_err(SetupError::at(SetupStep::Open))?;
        let name =
            crate::vgem::driver_name(file.as_fd()).map_err(SetupError::at(SetupStep::Version))?;
        if name != V3D_DRIVER_NAME {
            return Err(SetupError {
                step: SetupStep::Driver,
                error: io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("{} is driven by {name:?}, not v3d", path.display()),
                ),
            });
        }
        let cap = get_cap(file.as_fd(), DRM_CAP_SYNCOBJ)
            .map_err(SetupError::at(SetupStep::SyncobjCap))?;
        if cap == 0 {
            return Err(SetupError {
                step: SetupStep::SyncobjCap,
                error: io::Error::new(io::ErrorKind::Unsupported, "DRM_CAP_SYNCOBJ is 0"),
            });
        }
        let ident1 = get_param(file.as_fd(), PARAM_HUB_IDENT1)
            .map_err(SetupError::at(SetupStep::GetParam))?;
        // The register is 32 bits wide; the kernel zero-extends it.
        let hub_ident1 = ident1 as u32;
        let gen = Gen::from_hub_ident1(hub_ident1).map_err(SetupError::from_unknown_gen)?;
        Ok(Producer {
            file,
            id: NEXT_PRODUCER_ID.fetch_add(1, Ordering::Relaxed),
            gen,
            hub_ident1,
            jobs: Vec::new(),
            next_serial: 1,
        })
    }

    /// The generation read at open.
    pub fn gen(&self) -> Gen {
        self.gen
    }

    /// The raw `V3D_HUB_IDENT1` value read at open.
    pub fn hub_ident1(&self) -> u32 {
        self.hub_ident1
    }

    /// `GET_PARAM` of `param` ([`PARAM_SUPPORTS_CSD`], ...). `EINVAL` for a
    /// parameter this kernel does not have.
    pub fn param(&self, param: u32) -> io::Result<u64> {
        get_param(self.file.as_fd(), param)
    }

    /// The device's GPU reset count
    /// ([`PARAM_GLOBAL_RESET_COUNTER`]): `None` on a kernel without the
    /// parameter (6.12, the Pi 4), where only the kernel log shows a reset.
    pub fn reset_counter(&self) -> io::Result<Option<u64>> {
        optional_param(self.param(PARAM_GLOBAL_RESET_COUNTER))
    }

    /// The number of jobs submitted and not yet retired.
    pub fn live_jobs(&self) -> usize {
        self.jobs.len()
    }

    /// Submits one hold job with a NOP block of `block_bytes` and a chain
    /// of `segments` calls, and returns its token and its fence as a
    /// `sync_file`. The fence signals when the job is released
    /// ([`Producer::release`]), when its chain runs out (both with status
    /// 1), or with an error some 500 to 1000 ms after a
    /// [`Producer::stall`]. The syncobj handle is destroyed before
    /// returning; the descriptor keeps the fence.
    ///
    /// Jobs of one producer run in submission order, and a holding job
    /// blocks every other render job on the GPU. `segments` 0 gives a job
    /// that does not hold (the calibration's empty chain).
    ///
    /// The error names the step. After a failed `submit` nothing is left;
    /// after a failed `export` the job was submitted, so it is released and
    /// retired here before the error is returned.
    pub fn hold_job(
        &mut self,
        block_bytes: u32,
        segments: u32,
    ) -> Result<(HoldJob, OwnedFd), SetupError> {
        let len = program::image_len(block_bytes, segments);
        if len > PROGRAM_CAP {
            return Err(program_error(program::ProgramError::TooLarge(len)));
        }
        // At most three handles, closed again on every error path below.
        let mut bos: Vec<u32> = Vec::with_capacity(3);
        let result = self.hold_job_with(block_bytes, segments, len as u32, &mut bos);
        if result.is_err() {
            for handle in bos {
                self.gem_close(handle);
            }
        }
        result
    }

    /// The body of [`Producer::hold_job`]. Every buffer handle made is
    /// pushed to `bos` at once, so the caller can close them on an error;
    /// on success they belong to the job.
    fn hold_job_with(
        &mut self,
        block_bytes: u32,
        segments: u32,
        len: u32,
        bos: &mut Vec<u32>,
    ) -> Result<(HoldJob, OwnedFd), SetupError> {
        let (program_bo, program_va) = self.create_bo(len, bos)?;
        let (tile_alloc_bo, tile_alloc_va) = self.create_bo(TILE_ALLOC_SIZE, bos)?;
        let (tile_state_bo, tile_state_va) = self.create_bo(TILE_STATE_SIZE, bos)?;

        let program =
            program::HoldProgram::build(self.gen, program_va, tile_alloc_va, block_bytes, segments)
                .map_err(program_error)?;

        let mut mo = MmapBo {
            handle: program_bo,
            ..MmapBo::default()
        };
        drm_ioctl(self.file.as_fd(), &mut mo).map_err(SetupError::at(SetupStep::Mmap))?;
        // The kernel rounded the buffer up to whole pages; map all of it.
        let map_len = (len as usize).next_multiple_of(4096);
        let map = Mapping::new(self.file.as_fd(), map_len, mo.offset)
            .map_err(SetupError::at(SetupStep::Mmap))?;
        map.load(&program.image);
        // Re-arm every gate with one aligned 32-bit store of its own, then
        // the barrier, and read the words back: nothing of an earlier job
        // can be in this buffer (it is new), and the submit below sees
        // exactly the hold values (module docs, "Why a release returns").
        let arm = program.arm_stores();
        for &(offset, value) in &arm {
            map.write_u32(offset, value);
        }
        store_barrier();
        if let Some(&(offset, value)) = arm.iter().find(|&&(o, v)| map.read_u32(o) != v) {
            return Err(SetupError {
                step: SetupStep::Mmap,
                error: io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "gate word at {offset:#x} reads {:#x} after arming it to {value:#x}",
                        map.read_u32(offset)
                    ),
                ),
            });
        }

        let syncobj = self
            .syncobj_create()
            .map_err(SetupError::at(SetupStep::Syncobj))?;
        let handles = [program_bo, tile_alloc_bo, tile_state_bo];
        if let Err(e) = self.submit(&program, tile_alloc_va, tile_state_va, &handles, syncobj) {
            self.syncobj_destroy(syncobj);
            return Err(SetupError {
                step: SetupStep::Submit,
                error: e,
            });
        }
        // The job exists from here on: it owns its buffers through `jobs`.
        bos.clear();
        let serial = self.next_serial;
        self.next_serial += 1;
        self.jobs.push(Job {
            serial,
            bos: handles,
            map,
            gate_offset: program.gate_offset,
            release: program.release_stores(),
            stall: program.stall_store(),
            gate: Gate::Hold,
        });
        let job = HoldJob {
            producer: self.id,
            serial,
        };
        let fd = self.syncobj_export_sync_file(syncobj);
        self.syncobj_destroy(syncobj);
        match fd {
            Ok(fd) => Ok((job, fd)),
            Err(e) => {
                self.release(&job);
                self.retire(job);
                Err(SetupError {
                    step: SetupStep::Export,
                    error: e,
                })
            }
        }
    }

    /// `CREATE_BO` of `size` bytes, pushed to `bos`, and the check that
    /// `GET_BO_OFFSET` agrees. Returns the handle and the GPU address.
    fn create_bo(&self, size: u32, bos: &mut Vec<u32>) -> Result<(u32, u32), SetupError> {
        let mut bo = CreateBo {
            size,
            ..CreateBo::default()
        };
        drm_ioctl(self.file.as_fd(), &mut bo).map_err(SetupError::at(SetupStep::BoCreate))?;
        bos.push(bo.handle);
        let mut off = GetBoOffset {
            handle: bo.handle,
            offset: 0,
        };
        drm_ioctl(self.file.as_fd(), &mut off).map_err(SetupError::at(SetupStep::BoOffset))?;
        if off.offset != bo.offset {
            return Err(SetupError {
                step: SetupStep::BoOffset,
                error: io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "GET_BO_OFFSET {:#x} differs from CREATE_BO {:#x}",
                        off.offset, bo.offset
                    ),
                ),
            });
        }
        Ok((bo.handle, bo.offset))
    }

    /// One `SUBMIT_CL` of `program` with `out_sync` as its completion
    /// syncobj: no in-syncs, flags 0, no perfmon, no extension.
    fn submit(
        &self,
        program: &program::HoldProgram,
        tile_alloc_va: u32,
        tile_state_va: u32,
        handles: &[u32; 3],
        out_sync: u32,
    ) -> io::Result<()> {
        let mut arg = SubmitCl {
            bcl_start: program.bcl_start,
            bcl_end: program.bcl_end,
            rcl_start: program.rcl_start,
            rcl_end: program.rcl_end,
            in_sync_bcl: 0,
            in_sync_rcl: 0,
            out_sync,
            qma: tile_alloc_va,
            qms: TILE_ALLOC_SIZE,
            qts: tile_state_va,
            bo_handles: handles.as_ptr() as usize as u64,
            bo_handle_count: handles.len() as u32,
            flags: 0,
            perfmon_id: 0,
            pad: 0,
            extensions: 0,
        };
        drm_ioctl(self.file.as_fd(), &mut arg)
    }

    fn syncobj_create(&self) -> io::Result<u32> {
        let mut arg = SyncobjCreate::default();
        drm_ioctl(self.file.as_fd(), &mut arg)?;
        Ok(arg.handle)
    }

    fn syncobj_destroy(&self, handle: u32) {
        let mut arg = SyncobjDestroy { handle, pad: 0 };
        // Nothing to do about a failure; the handle goes with the file.
        let _ = drm_ioctl(self.file.as_fd(), &mut arg);
    }

    fn syncobj_export_sync_file(&self, handle: u32) -> io::Result<OwnedFd> {
        let mut arg = SyncobjHandle {
            handle,
            flags: DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE,
            fd: -1,
            pad: 0,
        };
        drm_ioctl(self.file.as_fd(), &mut arg)?;
        if arg.fd < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD succeeded without a descriptor",
            ));
        }
        // SAFETY: the ioctl returned success, so the kernel installed a new
        // sync_file descriptor in this process and wrote its number into
        // `arg.fd` (drm_syncobj.c: drm_syncobj_export_sync_file, fd_install
        // then the copy back). Nothing else knows that number, so it is
        // adopted exactly once.
        Ok(unsafe { OwnedFd::from_raw_fd(arg.fd) })
    }

    fn gem_close(&self, handle: u32) {
        let mut arg = GemClose { handle, pad: 0 };
        // Nothing to do about a failure; the handle goes with the file.
        let _ = drm_ioctl(self.file.as_fd(), &mut arg);
    }

    fn job_mut(&mut self, job: &HoldJob) -> Option<&mut Job> {
        if job.producer != self.id {
            return None;
        }
        self.jobs.iter_mut().find(|j| j.serial == job.serial)
    }

    /// Releases `job`: points every gate of its program at that gate's own
    /// `Return from sub-list` (one aligned 32-bit store per gate, the
    /// block's first, then one store barrier). The block call in progress
    /// finishes its NOPs and returns, every later call returns at once,
    /// the list reaches its no-op render at the top level with no sub-list
    /// open, and the fence signals with status 1. A job still queued
    /// behind another returns from every call. Does nothing for a token of
    /// another producer.
    ///
    /// Releasing a stalled job before the hang check fired turns the stall
    /// back into a release; that is the caller's choice.
    pub fn release(&mut self, job: &HoldJob) {
        if let Some(j) = self.job_mut(job) {
            j.store_release();
            store_barrier();
            j.gate = Gate::Released;
        }
    }

    /// Stalls `job`: stores the address of the block's own `Branch` into
    /// its GATE, so the list spins in place. The hang check then resets the
    /// GPU within 500 to 1000 ms and the fence ends with `-ECANCELED`
    /// (module docs). This costs one GPU reset, which every v3d client on
    /// the board sees. Does nothing for a token of another producer.
    pub fn stall(&mut self, job: &HoldJob) {
        if let Some(j) = self.job_mut(job) {
            let (offset, value) = j.stall;
            j.map.write_u32(offset, value);
            store_barrier();
            j.gate = Gate::Stalled;
        }
    }

    /// The block's GATE word of `job` now (a volatile read of the
    /// mapping): the hold, release or stall address. `None` for a token of another producer.
    pub fn gate(&self, job: &HoldJob) -> Option<u32> {
        if job.producer != self.id {
            return None;
        }
        self.jobs
            .iter()
            .find(|j| j.serial == job.serial)
            .map(|j| j.map.read_u32(j.gate_offset))
    }

    /// Retires `job`: unmaps its program and closes its three buffer
    /// handles. Safe while the job runs, because the job holds its own
    /// references to the buffers (module docs). It does not release: a job
    /// retired while it holds runs until its chain runs out, and can no
    /// longer be released.
    pub fn retire(&mut self, job: HoldJob) {
        if job.producer != self.id {
            return;
        }
        if let Some(at) = self.jobs.iter().position(|j| j.serial == job.serial) {
            let j = self.jobs.swap_remove(at);
            self.close_job(j);
        }
    }

    fn close_job(&self, job: Job) {
        let Job { bos, map, .. } = job;
        drop(map);
        for handle in bos {
            self.gem_close(handle);
        }
    }
}

impl AsFd for Producer {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }
}

impl Drop for Producer {
    fn drop(&mut self) {
        for j in &mut self.jobs {
            if j.gate == Gate::Hold {
                j.store_release();
                j.gate = Gate::Released;
            }
        }
        store_barrier();
        for j in std::mem::take(&mut self.jobs) {
            self.close_job(j);
        }
    }
}

/// `GET_PARAM` of `param` on the v3d device open as `fd`.
fn get_param(fd: BorrowedFd<'_>, param: u32) -> io::Result<u64> {
    let mut arg = GetParam {
        param,
        pad: 0,
        value: 0,
    };
    drm_ioctl(fd, &mut arg)?;
    Ok(arg.value)
}

/// A [`program::ProgramError`] as the error of step [`SetupStep::Program`].
fn program_error(e: program::ProgramError) -> SetupError {
    SetupError {
        step: SetupStep::Program,
        error: io::Error::new(io::ErrorKind::InvalidInput, e),
    }
}

#[cfg(test)]
mod tests {
    use super::program::*;
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    /// A fresh scratch directory under the system temp dir.
    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("composition-fd-v3d-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    const BASE: u32 = 0x0004_0000;
    const TILE_ALLOC: u32 = 0x0014_0000;

    #[test]
    fn v3d_request_numbers_match_the_header() {
        // Printed by gcc on x86_64 from include/uapi/drm/v3d_drm.h and
        // drm.h of the vendor tree at a1073743767f (6.12.62) and
        // 0c0042cbe171 (6.18.50); the six v3d numbers are the same at both
        // and are those of the design, section 9.1.
        assert_eq!(DRM_IOCTL_V3D_SUBMIT_CL, 0xc048_6440);
        assert_eq!(DRM_IOCTL_V3D_WAIT_BO, 0xc010_6441);
        assert_eq!(DRM_IOCTL_V3D_CREATE_BO, 0xc010_6442);
        assert_eq!(DRM_IOCTL_V3D_MMAP_BO, 0xc010_6443);
        assert_eq!(DRM_IOCTL_V3D_GET_PARAM, 0xc010_6444);
        assert_eq!(DRM_IOCTL_V3D_GET_BO_OFFSET, 0xc008_6445);
        assert_eq!(DRM_IOCTL_GEM_CLOSE, 0x4008_6409);
        assert_eq!(DRM_IOCTL_SYNCOBJ_CREATE, 0xc008_64bf);
        assert_eq!(DRM_IOCTL_SYNCOBJ_DESTROY, 0xc008_64c0);
        // 6.12.62: 0xc01064c1 (16 bytes). 6.18.50 prints 0xc01864c1 (24
        // bytes, a trailing `point`); the 16-byte request is sent to both.
        assert_eq!(DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD, 0xc010_64c1);
        assert_eq!(crate::panthor::DRM_IOCTL_GET_CAP, 0xc010_640c);
        assert_eq!(DRM_IOCTL_V3D_SUBMIT_CL as Request as u32, 0xc048_6440);
    }

    #[test]
    fn v3d_parameter_ids_and_flags_match_the_header() {
        // enum drm_v3d_param, printed by the same gcc run (15 and 16 from
        // the 6.18.50 header only).
        assert_eq!(PARAM_HUB_IDENT1, 1);
        assert_eq!(PARAM_SUPPORTS_CSD, 8);
        assert_eq!(PARAM_SUPPORTS_MULTISYNC_EXT, 11);
        assert_eq!(PARAM_SUPPORTS_CPU_QUEUE, 12);
        assert_eq!(PARAM_GLOBAL_RESET_COUNTER, 15);
        assert_eq!(PARAM_CONTEXT_RESET_COUNTER, 16);
        assert_eq!(DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE, 1);
        assert_eq!(DRM_CAP_SYNCOBJ, 0x13);
        assert_eq!(V3D_DRIVER_NAME, "v3d");
        assert_eq!(HANG_CHECK.as_millis(), 500);
        assert_eq!(PROGRAM_CAP, 8 * 1024 * 1024);
        assert_eq!(TILE_ALLOC_SIZE, 131 * 4096);
        assert_eq!(TILE_STATE_SIZE, 4096);
    }

    #[test]
    fn v3d_structs_have_the_header_layout() {
        // sizeof/_Alignof/offsetof from the same gcc run, identical for
        // both headers.
        assert_eq!((size_of::<SubmitCl>(), align_of::<SubmitCl>()), (72, 8));
        assert_eq!(offset_of!(SubmitCl, bcl_start), 0);
        assert_eq!(offset_of!(SubmitCl, bcl_end), 4);
        assert_eq!(offset_of!(SubmitCl, rcl_start), 8);
        assert_eq!(offset_of!(SubmitCl, rcl_end), 12);
        assert_eq!(offset_of!(SubmitCl, in_sync_bcl), 16);
        assert_eq!(offset_of!(SubmitCl, in_sync_rcl), 20);
        assert_eq!(offset_of!(SubmitCl, out_sync), 24);
        assert_eq!(offset_of!(SubmitCl, qma), 28);
        assert_eq!(offset_of!(SubmitCl, qms), 32);
        assert_eq!(offset_of!(SubmitCl, qts), 36);
        assert_eq!(offset_of!(SubmitCl, bo_handles), 40);
        assert_eq!(offset_of!(SubmitCl, bo_handle_count), 48);
        assert_eq!(offset_of!(SubmitCl, flags), 52);
        assert_eq!(offset_of!(SubmitCl, perfmon_id), 56);
        assert_eq!(offset_of!(SubmitCl, pad), 60);
        assert_eq!(offset_of!(SubmitCl, extensions), 64);
        assert_eq!((size_of::<WaitBo>(), align_of::<WaitBo>()), (16, 8));
        assert_eq!(offset_of!(WaitBo, timeout_ns), 8);
        assert_eq!((size_of::<CreateBo>(), align_of::<CreateBo>()), (16, 4));
        assert_eq!(offset_of!(CreateBo, handle), 8);
        assert_eq!(offset_of!(CreateBo, offset), 12);
        assert_eq!((size_of::<MmapBo>(), align_of::<MmapBo>()), (16, 8));
        assert_eq!(offset_of!(MmapBo, offset), 8);
        assert_eq!((size_of::<GetParam>(), align_of::<GetParam>()), (16, 8));
        assert_eq!(offset_of!(GetParam, value), 8);
        assert_eq!(
            (size_of::<GetBoOffset>(), align_of::<GetBoOffset>()),
            (8, 4)
        );
        assert_eq!(offset_of!(GetBoOffset, offset), 4);
        assert_eq!(size_of::<GemClose>(), 8);
        assert_eq!(size_of::<SyncobjCreate>(), 8);
        assert_eq!(size_of::<SyncobjDestroy>(), 8);
        assert_eq!(size_of::<SyncobjHandle>(), 16);
        assert_eq!(offset_of!(SyncobjHandle, fd), 8);
    }

    #[test]
    fn v3d_shared_packets_have_the_xml_bytes() {
        assert_eq!(cl::nop(), [1]);
        assert_eq!(cl::flush(), [4]);
        assert_eq!(cl::start_tile_binning(), [6]);
        assert_eq!(cl::end_of_rendering(), [13]);
        assert_eq!(cl::return_from_sub_list(), [18]);
        assert_eq!(cl::flush_vcd_cache(), [19]);
        assert_eq!(cl::end_of_loads(), [26]);
        assert_eq!(cl::end_of_tile_marker(), [27]);
        assert_eq!(cl::tile_coordinates_implicit(), [125]);
        assert_eq!(cl::branch(0x1234_5678), [16, 0x78, 0x56, 0x34, 0x12]);
        assert_eq!(
            cl::branch_to_sub_list(0xfedc_ba98),
            [17, 0x98, 0xba, 0xdc, 0xfe]
        );
        assert_eq!(cl::number_of_layers(1), [119, 0]);
        assert_eq!(cl::number_of_layers(4), [119, 3]);
        assert_eq!(
            cl::start_address_of_generic_tile_list(0x0004_0010, 0x0004_0023),
            [20, 0x10, 0x00, 0x04, 0x00, 0x23, 0x00, 0x04, 0x00]
        );
        assert_eq!(cl::branch_to_implicit_tile_list(0), [21, 0]);
        assert_eq!(cl::supertile_coordinates(0, 0), [23, 0, 0]);
        assert_eq!(cl::supertile_coordinates(2, 5), [23, 2, 5]);
        // V3D42_STORE_TILE_BUFFER_GENERAL_pack: buffer_to_store in bits
        // 0-3 of cl[1]; length 13.
        assert_eq!(
            cl::store_tile_buffer_general_none(),
            [29, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        // V3D42_TILE_LIST_INITIAL_BLOCK_SIZE_pack: auto-chain in bit 2.
        assert_eq!(cl::tile_list_initial_block_size(), [126, 0x04]);
        // V3D42_MULTICORE_RENDERING_TILE_LIST_SET_BASE_pack: the address
        // bytes with the set number in the low bits.
        assert_eq!(
            cl::multicore_rendering_tile_list_set_base(TILE_ALLOC),
            [123, 0x00, 0x00, 0x14, 0x00]
        );
        assert_eq!(
            cl::multicore_rendering_tile_list_set_base(0xffff_ffc0),
            [123, 0xc0, 0xff, 0xff, 0xff]
        );
        // V3D42_MULTICORE_RENDERING_SUPERTILE_CFG_pack with the values of
        // igt_v3d_noop_job: cl[3], cl[4] frame size in supertiles, cl[5]
        // width in tiles, cl[6] = height in tiles << 4.
        assert_eq!(
            cl::multicore_rendering_supertile_cfg_one_tile(),
            [122, 0, 0, 1, 1, 1, 0x10, 0, 0]
        );
    }

    #[test]
    #[should_panic(expected = "not 64-byte aligned")]
    fn v3d_the_tile_list_base_refuses_an_unaligned_address() {
        let _ = cl::multicore_rendering_tile_list_set_base(0x1020);
    }

    #[test]
    fn v3d_generation_specific_packets_have_the_xml_bytes() {
        // Tile Binning Mode Cfg. 4.2 (xml:943-965): a 1x1 frame with one
        // 32 bpp target is all zero. 7.1 (xml:967-994): log2 tile width 3
        // in bits 8-10 and height 3 in bits 11-13 of the body, so byte 2
        // is 0b0001_1011.
        assert_eq!(
            cl::tile_binning_mode_cfg(Gen::V42, 1, 1),
            [120, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            cl::tile_binning_mode_cfg(Gen::V71, 1, 1),
            [120, 0, 0x1b, 0, 0, 0, 0, 0, 0]
        );
        // Width - 1 = 0x077f in bytes 5-6, height - 1 = 0x0437 in 7-8.
        assert_eq!(
            cl::tile_binning_mode_cfg(Gen::V42, 1920, 1080),
            [120, 0, 0, 0, 0, 0x7f, 0x07, 0x37, 0x04]
        );
        assert_eq!(
            cl::tile_binning_mode_cfg(Gen::V71, 1920, 1080),
            [120, 0, 0x1b, 0, 0, 0x7f, 0x07, 0x37, 0x04]
        );

        // Tile Rendering Mode Cfg (Common). 4.2 (xml:996-1020,
        // V3D42_TILE_RENDERING_MODE_CFG_COMMON_pack): width in cl[2..4],
        // height in cl[4..6], early-Z disable is bit 6 of cl[6]. 7.1
        // (xml:1025-1056) adds log2 tile width 3 in bits 52-54 (0x30 of
        // byte 7) and height 3 in bits 55-57 (0x80 of byte 7, 0x01 of
        // byte 8).
        assert_eq!(
            cl::tile_rendering_mode_cfg_common(Gen::V42, 1, 1),
            [121, 0x00, 1, 0, 1, 0, 0x40, 0, 0]
        );
        assert_eq!(
            cl::tile_rendering_mode_cfg_common(Gen::V71, 1, 1),
            [121, 0x00, 1, 0, 1, 0, 0x40, 0xb0, 0x01]
        );

        // (Color), 4.2 only (xml:1062-1083): sub-id 1, RT0 BPP 0 in bits
        // 4-5, RT0 type 8 (value 2) in bits 6-9: 0x01 | 2 << 6 = 0x81.
        assert_eq!(
            cl::tile_rendering_mode_cfg_color_v42(),
            [121, 0x81, 0, 0, 0, 0, 0, 0, 0]
        );
        // (Render Target Part1), 7.1 only (xml:1112-1123): sub-id 2,
        // stride - 1 = 31 in bits 18-24, type-and-clamp 8 in bits 27-31:
        // 2 | 31 << 18 | 8 << 27 = 0x407c_0002.
        assert_eq!(
            cl::tile_rendering_mode_cfg_render_target_part1_v71(),
            [121, 0x02, 0x00, 0x7c, 0x40, 0, 0, 0, 0]
        );
        assert_eq!(cl::RT_STRIDE_64_BPP32_V71, 64 / 2);

        // (ZS Clear Values): sub-id 2 on 4.2 (xml:1085-1092), 1 on 7.1
        // (xml:1094-1101); stencil in byte 2; 1.0f = 0x3f80_0000 in bytes
        // 3-6 (V3D42_..._ZS_CLEAR_VALUES_pack: memcpy at cl[3]).
        assert_eq!(
            cl::tile_rendering_mode_cfg_zs_clear_values(Gen::V42, 1.0, 0),
            [121, 0x02, 0, 0x00, 0x00, 0x80, 0x3f, 0, 0]
        );
        assert_eq!(
            cl::tile_rendering_mode_cfg_zs_clear_values(Gen::V71, 1.0, 0),
            [121, 0x01, 0, 0x00, 0x00, 0x80, 0x3f, 0, 0]
        );
        assert_eq!(
            cl::tile_rendering_mode_cfg_zs_clear_values(Gen::V42, 0.0, 0xa5),
            [121, 0x02, 0xa5, 0, 0, 0, 0, 0, 0]
        );

        // Clear Tile Buffers (4.2, xml:480-483) and Clear Render Targets
        // (7.1, xml:485): the same code, with and without a flags byte.
        assert_eq!(cl::clear_tile_buffers_v42(true, true), [25, 0x03]);
        assert_eq!(cl::clear_tile_buffers_v42(false, true), [25, 0x01]);
        assert_eq!(cl::clear_tile_buffers_v42(true, false), [25, 0x02]);
        assert_eq!(cl::clear_render_targets_v71(), [25]);
    }

    #[test]
    #[should_panic(expected = "an empty frame")]
    fn v3d_the_binning_cfg_refuses_an_empty_frame() {
        let _ = cl::tile_binning_mode_cfg(Gen::V42, 0, 1);
    }

    #[test]
    fn v3d_the_v42_no_op_frame_is_the_igt_sequence() {
        // igt_v3d_noop_job (igt_v3d.c:245-334), packet by packet.
        // Bin list: NUMBER_OF_LAYERS(1), TILE_BINNING_MODE_CFG(1x1, 1 RT,
        // 32 bpp), FLUSH_VCD_CACHE, START_TILE_BINNING, FLUSH.
        let mut bcl = vec![119, 0];
        bcl.extend([120, 0, 0, 0, 0, 0, 0, 0, 0]);
        bcl.extend([19, 6, 4]);
        assert_eq!(cl::bin_list(Gen::V42), bcl);
        assert_eq!(bcl.len(), cl::BIN_LIST_LEN);

        // Generic tile list: TILE_COORDINATES_IMPLICIT, END_OF_LOADS,
        // BRANCH_TO_IMPLICIT_TILE_LIST, STORE_TILE_BUFFER_GENERAL(NONE),
        // END_OF_TILE_MARKER, RETURN_FROM_SUB_LIST.
        let mut icl = vec![125, 26, 21, 0];
        icl.extend([29, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        icl.extend([27, 18]);
        assert_eq!(cl::tile_list(), icl);
        assert_eq!(icl.len(), cl::TILE_LIST_LEN);

        // Render list: CFG_COMMON, CFG_COLOR, CFG_ZS_CLEAR_VALUES,
        // TILE_LIST_INITIAL_BLOCK_SIZE, ..._TILE_LIST_SET_BASE(tile_alloc),
        // ..._SUPERTILE_CFG, START_ADDRESS_OF_GENERIC_TILE_LIST,
        // SUPERTILE_COORDINATES(0, 0), END_OF_RENDERING.
        let mut rcl = vec![121, 0x00, 1, 0, 1, 0, 0x40, 0, 0];
        rcl.extend([121, 0x81, 0, 0, 0, 0, 0, 0, 0]);
        rcl.extend([121, 0x02, 0, 0x00, 0x00, 0x80, 0x3f, 0, 0]);
        rcl.extend([126, 0x04]);
        rcl.extend([123, 0x00, 0x00, 0x14, 0x00]);
        rcl.extend([122, 0, 0, 1, 1, 1, 0x10, 0, 0]);
        rcl.extend([20, 0x10, 0x00, 0x04, 0x00, 0x23, 0x00, 0x04, 0x00]);
        rcl.extend([23, 0, 0]);
        rcl.push(13);
        assert_eq!(
            cl::render_exit(Gen::V42, TILE_ALLOC, 0x0004_0010, 0x0004_0023),
            rcl
        );
        assert_eq!(rcl.len(), cl::RENDER_EXIT_LEN);
    }

    #[test]
    fn v3d_the_v71_no_op_frame_swaps_only_the_versioned_packets() {
        let mut bcl = vec![119, 0];
        bcl.extend([120, 0, 0x1b, 0, 0, 0, 0, 0, 0]);
        bcl.extend([19, 6, 4]);
        assert_eq!(cl::bin_list(Gen::V71), bcl);

        // Common (7.1), Render Target Part1 instead of Color, ZS Clear
        // Values with the 7.1 sub-id; the rest as on 4.2.
        let mut rcl = vec![121, 0x00, 1, 0, 1, 0, 0x40, 0xb0, 0x01];
        rcl.extend([121, 0x02, 0x00, 0x7c, 0x40, 0, 0, 0, 0]);
        rcl.extend([121, 0x01, 0, 0x00, 0x00, 0x80, 0x3f, 0, 0]);
        rcl.extend([126, 0x04]);
        rcl.extend([123, 0x00, 0x00, 0x14, 0x00]);
        rcl.extend([122, 0, 0, 1, 1, 1, 0x10, 0, 0]);
        rcl.extend([20, 0x10, 0x00, 0x04, 0x00, 0x23, 0x00, 0x04, 0x00]);
        rcl.extend([23, 0, 0]);
        rcl.push(13);
        let v71 = cl::render_exit(Gen::V71, TILE_ALLOC, 0x0004_0010, 0x0004_0023);
        assert_eq!(v71, rcl);
        assert_eq!(v71.len(), cl::RENDER_EXIT_LEN);

        // Same length and the same bytes from the fourth packet on.
        let v42 = cl::render_exit(Gen::V42, TILE_ALLOC, 0x0004_0010, 0x0004_0023);
        assert_eq!(v42.len(), v71.len());
        assert_eq!(v42[27..], v71[27..]);
        assert_ne!(v42[..27], v71[..27]);
    }

    #[test]
    fn v3d_hold_program_layout() {
        for gen in [Gen::V42, Gen::V71] {
            let block_bytes = 4096;
            let segments = 1024;
            let p = HoldProgram::build(gen, BASE, TILE_ALLOC, block_bytes, segments).unwrap();
            let len = p.image.len() as u32;
            assert_eq!(u64::from(len), image_len(block_bytes, segments));
            // 32 groups of 32 calls: 8 + 5 * 32 + 1 = 169, padded to 176.
            assert_eq!((p.group_size, p.group_gates.len()), (32, 32));
            assert_eq!(len, 64 + 4096 + 32 * 176 + 5 * 32 + 56);

            // Bin list at the start, tile list after it.
            assert_eq!((p.bcl_start, p.bcl_end), (BASE, BASE + 14));
            assert_eq!(p.image[..14], cl::bin_list(gen)[..]);
            assert_eq!((p.icl_start, p.icl_end), (BASE + 16, BASE + 35));
            assert_eq!(p.image[16..35], cl::tile_list()[..]);

            // BLOCK: 8-byte aligned; three NOPs, Branch, GATE = BLOCK+8,
            // NOPs, Return. The release value is that Return.
            assert_eq!(p.block_va, BASE + 64);
            assert_eq!(p.block_va % 8, 0);
            let block = &p.image[64..64 + block_bytes as usize];
            assert_eq!(block[..4], [1, 1, 1, 16]);
            assert_eq!(p.gate_offset, 64 + 4);
            assert_eq!(p.gate_offset % 4, 0, "GATE is one aligned word");
            assert_eq!((BASE + p.gate_offset) % 4, 0, "also in GPU addresses");
            assert_eq!(p.hold_va, p.block_va + 8);
            assert_eq!(block[4..8], p.hold_va.to_le_bytes());
            assert!(block[8..block_bytes as usize - 1].iter().all(|b| *b == 1));
            assert_eq!(
                block[block_bytes as usize - 1],
                18,
                "BLOCK ends with Return"
            );
            assert_eq!(p.release_va, p.block_va + block_bytes - 1);

            // GROUPS: 8-byte aligned, one after the other; each a gate head
            // like the block's, its calls of BLOCK, Return, NOP padding.
            let call_block = cl::branch_to_sub_list(p.block_va);
            let mut at = (64 + block_bytes) as usize;
            let mut calls = 0;
            for g in &p.group_gates {
                assert_eq!(at % 8, 0);
                let va = BASE + at as u32;
                assert_eq!(g.offset as usize, at + 4);
                assert_eq!(g.hold, va + 8);
                assert_eq!(p.image[at..at + 4], [1, 1, 1, 16]);
                assert_eq!(p.image[at + 4..at + 8], g.hold.to_le_bytes());
                let ret = (g.release - BASE) as usize;
                let body = &p.image[at + 8..ret];
                assert_eq!(body.len() % 5, 0);
                assert!(body.chunks_exact(5).all(|c| c == call_block));
                calls += body.len() / 5;
                assert_eq!(p.image[ret], 18, "a group ends with Return");
                let next = (ret + 1).next_multiple_of(8);
                assert!(p.image[ret + 1..next].iter().all(|b| *b == 1));
                at = next;
            }
            assert_eq!(calls, segments as usize, "every segment is one block call");

            // TOP: one call per group, in order, then EXIT; no Branch back.
            assert_eq!(p.rcl_start, BASE + at as u32);
            let top = &p.image[at..at + 5 * p.group_gates.len()];
            for (call, g) in top.chunks_exact(5).zip(&p.group_gates) {
                assert_eq!(call, cl::branch_to_sub_list(g.offset + BASE - 4));
            }
            assert_eq!(p.exit_va, p.rcl_start + 5 * 32);
            let exit = (p.exit_va - BASE) as usize;
            assert_eq!(
                p.image[exit..],
                cl::render_exit(gen, TILE_ALLOC, p.icl_start, p.icl_end)[..]
            );
            assert_eq!(p.rcl_end, BASE + len);
            assert_eq!(*p.image.last().unwrap(), 13, "End of rendering");

            // The stall target is the block's Branch; every target is
            // inside the buffer.
            assert_eq!(p.stall_va, p.block_va + 3);
            assert_eq!(p.image[(p.stall_va - BASE) as usize], 16, "a Branch");
            for va in [p.hold_va, p.release_va, p.exit_va, p.stall_va] {
                assert!((BASE..BASE + len).contains(&va));
            }
        }
    }

    #[test]
    fn v3d_hold_program_with_an_empty_chain_starts_at_exit() {
        let p = HoldProgram::build(Gen::V42, BASE, TILE_ALLOC, 4096, 0).unwrap();
        assert_eq!(p.rcl_start, p.exit_va);
        assert_eq!(p.rcl_end - p.rcl_start, cl::RENDER_EXIT_LEN as u32);
        assert!(p.group_gates.is_empty());
        assert_eq!(p.arm_stores(), [(p.gate_offset, p.hold_va)]);
        let small = HoldProgram::build(Gen::V71, BASE, TILE_ALLOC, MIN_BLOCK_BYTES, 1).unwrap();
        assert_eq!(
            small.image[64..80],
            [1, 1, 1, 16, 0x48, 0x00, 0x04, 0x00, 1, 1, 1, 1, 1, 1, 1, 18]
        );
        // One group of one call: head, call, Return, padding to 16 bytes.
        assert_eq!(small.group_gates.len(), 1);
        assert_eq!(
            small.image[80..96],
            [1, 1, 1, 16, 0x58, 0x00, 0x04, 0x00, 17, 0x40, 0x00, 0x04, 0x00, 18, 1, 1]
        );
    }

    #[test]
    fn v3d_groups_are_about_the_square_root_of_the_chain() {
        for (segments, size, count) in [
            (0, 0, 0),
            (1, 1, 1),
            (2, 2, 1),
            (4, 2, 2),
            (5, 3, 2),
            (1000, 32, 32),
            (1024, 32, 32),
            (1025, 33, 32),
            (889_802, 944, 943),
            (u32::MAX, 65_536, 65_536),
        ] {
            assert_eq!(group_size(segments), size, "{segments}");
            assert_eq!(group_count(segments), count, "{segments}");
            if segments > 0 {
                let n = u64::from(size);
                assert!(n * n >= u64::from(segments) && (n - 1) * (n - 1) < u64::from(segments));
                assert!(u64::from(count) * n >= u64::from(segments));
            }
        }
        // The length counts the groups' heads, Returns and padding.
        assert_eq!(image_len(16, 0), 64 + 16 + 56);
        assert_eq!(image_len(16, 5), 64 + 16 + (24 + 24) + 10 + 56);
    }

    #[test]
    fn v3d_gates_are_armed_and_released_one_aligned_word_each_in_order() {
        let p = HoldProgram::build(Gen::V71, BASE, TILE_ALLOC, 64, 1000).unwrap();
        let gates = p.gates();
        assert_eq!(gates.len(), 1 + 32);
        assert_eq!(gates[0], p.block_gate());
        assert_eq!(gates[1..], p.group_gates[..]);
        // Group gates in address order, after the block's.
        assert!(gates.windows(2).all(|w| w[0].offset < w[1].offset));

        let arm = p.arm_stores();
        let release = p.release_stores();
        assert_eq!(arm[0], (p.gate_offset, p.hold_va), "the block's GATE first");
        assert_eq!(
            release[0],
            (p.gate_offset, p.release_va),
            "the block's GATE first"
        );
        assert_eq!(
            arm.iter().map(|s| s.0).collect::<Vec<_>>(),
            release.iter().map(|s| s.0).collect::<Vec<_>>(),
            "the same words in the same order"
        );
        for (&(offset, hold), &(_, rel)) in arm.iter().zip(&release) {
            assert_eq!(offset % 4, 0);
            assert_eq!((BASE + offset) % 4, 0);
            let at = offset as usize;
            assert_eq!(p.image[at - 1], 16, "the address word of a Branch");
            assert_eq!(
                p.image[at..at + 4],
                hold.to_le_bytes(),
                "the image is armed"
            );
            assert_eq!(p.image[(rel - BASE) as usize], 18, "released to a Return");
            assert_ne!(p.image[(hold - BASE) as usize], 18, "held past it");
        }
        // Arming the built image changes nothing.
        let mut armed = p.image.clone();
        for &(offset, value) in &arm {
            armed[offset as usize..offset as usize + 4].copy_from_slice(&value.to_le_bytes());
        }
        assert_eq!(armed, p.image);
        // No store touches a call or the top-level chain.
        let rcl = (p.rcl_start - BASE) as usize;
        assert!(release.iter().all(|&(o, _)| (o as usize) < rcl));
        assert_eq!(p.stall_store(), (p.gate_offset, p.stall_va));
    }

    /// How a walk of the render list ended.
    #[derive(Debug, PartialEq, Eq)]
    enum Walk {
        /// Reached EXIT with this many sub-lists still open, after
        /// `block_calls` calls of the block and `steps` packets.
        Exit {
            open: usize,
            block_calls: u64,
            steps: u64,
        },
        /// A `Branch` to itself (the stall).
        Spin(u32),
        /// Anything else: a packet the hold never uses, a Return with no
        /// sub-list open, or no end within the step budget.
        Fault(String),
    }

    /// A model of the render control list engine for the packets of the
    /// chain (NOP, Branch, Branch to Sub-list, Return from sub-list), with
    /// an unbounded return stack; EXIT ends the walk. `store(step, image)`
    /// runs before every packet, so a test can write gates while the list
    /// runs. Returns the end and the deepest nesting seen.
    fn walk(p: &HoldProgram, mut store: impl FnMut(u64, &mut [u8]), budget: u64) -> (Walk, usize) {
        let mut image = p.image.clone();
        let mut pc = p.rcl_start;
        let mut stack: Vec<u32> = Vec::new();
        let mut deepest = 0;
        let mut block_calls = 0;
        for step in 0..budget {
            if pc == p.exit_va {
                let end = Walk::Exit {
                    open: stack.len(),
                    block_calls,
                    steps: step,
                };
                return (end, deepest);
            }
            store(step, &mut image);
            let at = (pc - BASE) as usize;
            let word = || u32::from_le_bytes(image[at + 1..at + 5].try_into().unwrap());
            match image[at] {
                1 => pc += 1,
                16 if word() == pc => return (Walk::Spin(pc), deepest),
                16 => pc = word(),
                17 => {
                    stack.push(pc + 5);
                    deepest = deepest.max(stack.len());
                    if word() == p.block_va {
                        block_calls += 1;
                    }
                    pc = word();
                }
                18 => match stack.pop() {
                    Some(ret) => pc = ret,
                    None => return (Walk::Fault(format!("Return at {pc:#x}")), deepest),
                },
                op => return (Walk::Fault(format!("opcode {op} at {pc:#x}")), deepest),
            }
        }
        (Walk::Fault("no end".to_string()), deepest)
    }

    /// Applies `stores` to `image`.
    fn apply(stores: &[(u32, u32)], image: &mut [u8]) {
        for &(offset, value) in stores {
            image[offset as usize..offset as usize + 4].copy_from_slice(&value.to_le_bytes());
        }
    }

    #[test]
    fn v3d_a_run_out_ends_at_exit_with_no_sub_list_open() {
        for (block, segments) in [(16, 1), (16, 2), (64, 5), (64, 1000), (128, 1025)] {
            let p = HoldProgram::build(Gen::V42, BASE, TILE_ALLOC, block, segments).unwrap();
            let (end, deepest) = walk(&p, |_, _| {}, 10_000_000);
            match end {
                Walk::Exit {
                    open, block_calls, ..
                } => {
                    assert_eq!(open, 0, "{block}/{segments}");
                    assert_eq!(block_calls, u64::from(segments), "every segment runs");
                }
                other => panic!("{block}/{segments}: {other:?}"),
            }
            assert_eq!(deepest, 2, "top, group, block: two levels");
        }
    }

    #[test]
    fn v3d_a_release_at_any_point_ends_at_exit_with_no_sub_list_open_and_soon() {
        let (block, segments) = (64, 1000);
        let p = HoldProgram::build(Gen::V71, BASE, TILE_ALLOC, block, segments).unwrap();
        let release = p.release_stores();
        let (Walk::Exit { steps: total, .. }, _) = walk(&p, |_, _| {}, 10_000_000) else {
            panic!("run-out");
        };
        // A packet is one step; a call that returns at once is six (call,
        // three NOPs, Branch, Return), the block in progress at most
        // `block` more.
        let bound = u64::from(block) + 6 * u64::from(p.group_size + group_count(segments)) + 8;
        for at in [0, 1, 7, 61, 500, 12_345, total / 2, total - 70, total - 1] {
            let (end, deepest) = walk(
                &p,
                |step, image| {
                    if step == at {
                        apply(&release, image);
                    }
                },
                10_000_000,
            );
            match end {
                Walk::Exit { open, steps, .. } => {
                    assert_eq!(open, 0, "released at step {at}");
                    assert!(steps - at <= bound, "{at}: {} > {bound}", steps - at);
                }
                other => panic!("released at step {at}: {other:?}"),
            }
            assert!(deepest <= 2);
        }
        // Released before it starts (queued behind another job): no block
        // call runs at all.
        let (end, _) = walk(
            &p,
            |s, i| {
                if s == 0 {
                    apply(&release, i)
                }
            },
            100_000,
        );
        assert!(
            matches!(
                end,
                Walk::Exit {
                    open: 0,
                    block_calls: 0,
                    ..
                }
            ),
            "{end:?}"
        );
        // Released twice (the drop after a release): the same end.
        let (end, _) = walk(
            &p,
            |s, i| {
                if s == 100 || s == 101 {
                    apply(&release, i)
                }
            },
            100_000,
        );
        assert!(matches!(end, Walk::Exit { open: 0, .. }), "{end:?}");
    }

    #[test]
    fn v3d_the_first_release_form_left_sub_lists_open() {
        // What the first form did: the block's GATE pointed at EXIT. The
        // list then reaches EXIT from inside the block, with the block's and
        // the group's calls still open: the state this change removes.
        let p = HoldProgram::build(Gen::V71, BASE, TILE_ALLOC, 64, 1000).unwrap();
        let (end, _) = walk(
            &p,
            |s, i| {
                if s == 500 {
                    apply(&[(p.gate_offset, p.exit_va)], i)
                }
            },
            100_000,
        );
        assert!(matches!(end, Walk::Exit { open: 2, .. }), "{end:?}");
    }

    #[test]
    fn v3d_a_stall_spins_on_the_blocks_branch() {
        let p = HoldProgram::build(Gen::V42, BASE, TILE_ALLOC, 64, 1000).unwrap();
        for at in [0, 300, 40_000] {
            let (end, _) = walk(
                &p,
                |s, i| {
                    if s == at {
                        apply(&[p.stall_store()], i)
                    }
                },
                10_000_000,
            );
            assert_eq!(end, Walk::Spin(p.stall_va), "stalled at step {at}");
        }
        // A release after the stall (before the hang check) still ends
        // with nothing open: the spinning Branch now goes to the Return.
        let release = p.release_stores();
        let (end, _) = walk(
            &p,
            |s, i| match s {
                300 => apply(&[p.stall_store()], i),
                301 => apply(&release, i),
                _ => {}
            },
            100_000,
        );
        assert!(matches!(end, Walk::Exit { open: 0, .. }), "{end:?}");
    }

    #[test]
    fn v3d_hold_program_sizing_refuses_what_does_not_fit() {
        // The largest chain under the cap with a 4096-byte block.
        let max = max_segments(4096);
        assert!(image_len(4096, max) <= PROGRAM_CAP);
        assert!(image_len(4096, max + 1) > PROGRAM_CAP);
        // The groups cost a little over 4 bytes per sqrt(segments) more
        // than the flat chain did.
        let flat = ((PROGRAM_CAP - 64 - 4096 - cl::RENDER_EXIT_LEN as u64) / 5) as u32;
        assert!(max < flat && max > flat - 10_000, "{max} vs {flat}");
        let p = HoldProgram::build(Gen::V42, BASE, TILE_ALLOC, 4096, max).unwrap();
        assert!(p.image.len() as u64 <= PROGRAM_CAP);
        assert_eq!(
            HoldProgram::build(Gen::V42, BASE, TILE_ALLOC, 4096, max + 1),
            Err(ProgramError::TooLarge(image_len(4096, max + 1)))
        );
        assert_eq!(
            HoldProgram::build(Gen::V42, BASE, TILE_ALLOC, 4096, u32::MAX),
            Err(ProgramError::TooLarge(image_len(4096, u32::MAX)))
        );
        // The design's largest block alone fits; 16 MiB does not.
        assert!(HoldProgram::build(Gen::V71, BASE, TILE_ALLOC, 262_144, 1).is_ok());
        assert!(matches!(
            HoldProgram::build(Gen::V71, BASE, TILE_ALLOC, 16 << 20, 1),
            Err(ProgramError::TooLarge(_))
        ));
        assert_eq!(max_segments(16 << 20), 0);

        for bad in [0, 8, 12, 4097] {
            assert_eq!(
                HoldProgram::build(Gen::V42, BASE, TILE_ALLOC, bad, 1),
                Err(ProgramError::BlockBytes(bad))
            );
        }
        for bad in [0, 0x1004, 0xffff_f000] {
            assert_eq!(
                HoldProgram::build(Gen::V42, bad, TILE_ALLOC, 4096, 1),
                Err(ProgramError::Address(bad))
            );
        }
        assert_eq!(
            HoldProgram::build(Gen::V42, BASE, TILE_ALLOC + 32, 4096, 1),
            Err(ProgramError::Address(TILE_ALLOC + 32))
        );
        assert!(ProgramError::TooLarge(9 << 20).to_string().contains("cap"));
        assert!(ProgramError::BlockBytes(12).to_string().contains("12"));
        assert!(ProgramError::Address(0x1004).to_string().contains("0x1004"));
    }

    #[test]
    fn v3d_generation_decode() {
        // TVER in bits 3:0, REV in bits 7:4; the other bits (cores, hosts,
        // feature flags) do not matter.
        assert_eq!(hub_ident1_version(0x24), 42);
        assert_eq!(hub_ident1_version(0x17), 71);
        assert_eq!(Gen::from_hub_ident1(0x24), Ok(Gen::V42));
        assert_eq!(Gen::from_hub_ident1(0x000e_1124), Ok(Gen::V42));
        assert_eq!(Gen::from_hub_ident1(0x17), Ok(Gen::V71));
        assert_eq!(Gen::from_hub_ident1(0x000f_1117), Ok(Gen::V71));
        assert_eq!(Gen::from_hub_ident1(0x33), Err(UnknownGen(33)));
        assert_eq!(Gen::from_hub_ident1(0x14), Err(UnknownGen(41)));
        assert_eq!(Gen::from_hub_ident1(0), Err(UnknownGen(0)));
        assert_eq!((Gen::V42.number(), Gen::V71.number()), (42, 71));
        assert_eq!(
            (Gen::V42.to_string(), Gen::V71.to_string()),
            ("42".into(), "71".into())
        );
        assert!(UnknownGen(33).to_string().contains("33"));
    }

    #[test]
    fn v3d_setup_steps_have_harness_names() {
        let all = [
            (SetupStep::Open, "open"),
            (SetupStep::Version, "version"),
            (SetupStep::Driver, "driver"),
            (SetupStep::SyncobjCap, "syncobj-cap"),
            (SetupStep::GetParam, "get-param"),
            (SetupStep::Gen, "gen"),
            (SetupStep::Program, "program"),
            (SetupStep::BoCreate, "bo-create"),
            (SetupStep::BoOffset, "bo-offset"),
            (SetupStep::Mmap, "mmap"),
            (SetupStep::Syncobj, "syncobj"),
            (SetupStep::Submit, "submit"),
            (SetupStep::Export, "export"),
        ];
        for (step, name) in all {
            assert_eq!(step.as_str(), name);
            assert_eq!(step.to_string(), name);
        }
    }

    #[test]
    fn v3d_setup_errors_keep_the_step_the_kind_and_the_generation() {
        let e = SetupError::from_unknown_gen(UnknownGen(33));
        assert_eq!(e.step, SetupStep::Gen);
        assert_eq!(e.unknown_gen(), Some(33));
        assert_eq!(e.error.kind(), io::ErrorKind::Unsupported);
        assert!(e.to_string().starts_with("v3d setup step gen failed: "));
        let io_err: io::Error = e.into();
        assert_eq!(io_err.kind(), io::ErrorKind::Unsupported);
        let back = io_err
            .get_ref()
            .and_then(|inner| inner.downcast_ref::<SetupError>())
            .expect("the SetupError is the source");
        assert_eq!(back.unknown_gen(), Some(33));

        // Another step never reports a generation, whatever it carries.
        let other = SetupError {
            step: SetupStep::Submit,
            error: io::Error::new(io::ErrorKind::Unsupported, UnknownGen(33)),
        };
        assert_eq!(other.unknown_gen(), None);
        let errno = SetupError::at(SetupStep::Submit)(io::Error::from_raw_os_error(EINVAL));
        assert_eq!(errno.step, SetupStep::Submit);
        assert_eq!(errno.error.raw_os_error(), Some(22));
        assert_eq!(errno.unknown_gen(), None);

        let p = program_error(ProgramError::TooLarge(9 << 20));
        assert_eq!(p.step, SetupStep::Program);
        assert_eq!(p.error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn v3d_a_refused_parameter_is_none_and_other_errors_stay() {
        assert_eq!(optional_param(Ok(7)).unwrap(), Some(7));
        assert_eq!(
            optional_param(Err(io::Error::from_raw_os_error(EINVAL))).unwrap(),
            None,
            "6.12: no reset counter"
        );
        let err = optional_param(Err(io::Error::from_raw_os_error(13))).unwrap_err();
        assert_eq!(err.raw_os_error(), Some(13), "EACCES is not `absent`");
    }

    #[test]
    fn v3d_opening_a_missing_path_fails_at_open_and_creates_nothing() {
        let dir = scratch("missing");
        let path = dir.join("renderD128");
        let err = Producer::open(&path).expect_err("no such file");
        assert_eq!(err.step, SetupStep::Open);
        assert_eq!(err.error.kind(), io::ErrorKind::NotFound);
        assert!(!path.exists());
        let io_err: io::Error = err.into();
        assert_eq!(io_err.kind(), io::ErrorKind::NotFound);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn v3d_a_regular_file_fails_at_version() {
        let dir = scratch("plain");
        let path = dir.join("renderD128");
        std::fs::write(&path, b"").unwrap();
        let err = Producer::open(&path).expect_err("not a DRM device");
        assert_eq!(err.step, SetupStep::Version);
        assert_eq!(err.error.raw_os_error(), Some(25), "ENOTTY");
        let file = File::open(&path).unwrap();
        assert_eq!(
            get_param(file.as_fd(), PARAM_HUB_IDENT1)
                .unwrap_err()
                .raw_os_error(),
            Some(25)
        );
        drop(file);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn v3d_the_sysfs_lookup_finds_the_v3d_render_node_only() {
        use std::os::unix::fs::symlink;
        let dir = scratch("sysfs");
        let class = dir.join("class-drm");
        std::fs::create_dir_all(&class).unwrap();
        let mk = |name: &str, driver: Option<&str>| {
            let d = class.join(name);
            std::fs::create_dir_all(d.join("device")).unwrap();
            if let Some(t) = driver {
                symlink(
                    format!("../../../../bus/platform/drivers/{t}"),
                    d.join("device").join("driver"),
                )
                .unwrap();
            }
        };
        // A Pi without the v3d node: a v3d card node alone is not enough,
        // and the display driver's nodes never count.
        mk("card0", Some("v3d"));
        mk("card1", Some("vc4-drm"));
        mk("card1-HDMI-A-1", Some("vc4-drm"));
        mk("renderD129", Some("vc4-drm"));
        mk("version", None);
        let dev = Path::new("/dev/dri");
        assert_eq!(find_render_node(&class, dev).unwrap(), None);

        mk("renderD128", Some("v3d"));
        mk("renderD130", Some("v3d"));
        assert_eq!(
            find_render_node(&class, dev).unwrap(),
            Some(PathBuf::from("/dev/dri/renderD128")),
            "lowest render node whose driver is v3d, never a card node"
        );
        std::fs::remove_dir_all(&dir).unwrap();

        let err = find_render_node(&dir.join("absent"), dev).expect_err("missing");
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[repr(C)]
    struct PollFd {
        fd: c_int,
        events: i16,
        revents: i16,
    }
    const POLLIN: i16 = 0x1;

    unsafe extern "C" {
        fn poll(fds: *mut PollFd, nfds: std::ffi::c_ulong, timeout: c_int) -> c_int;
    }

    /// Whether the sync_file `fd` signals within `ms` milliseconds.
    fn signalled_within(fd: &OwnedFd, ms: c_int) -> bool {
        let mut p = PollFd {
            fd: fd.as_raw_fd(),
            events: POLLIN,
            revents: 0,
        };
        // SAFETY: `p` is one live, exclusively borrowed pollfd and nfds is
        // 1; `fd` stays open for the call.
        let ret = unsafe { poll(&mut p, 1, ms) };
        assert!(ret >= 0, "poll: {}", io::Error::last_os_error());
        ret == 1 && p.revents & POLLIN != 0
    }

    /// Real kernel round trip. Needs a v3d render node the user can open,
    /// with nothing else rendering on it; submits GPU jobs that block the
    /// render queue while they hold. Run by hand with
    /// `cargo test -p composition-fd v3d -- --ignored` on a Raspberry Pi 4
    /// or 5 prepared for it. Not run by anything here. The chain is the
    /// largest the cap allows, so the hold outlasts the 200 ms check unless
    /// the engine runs more than about 8 MiB of calls in that time.
    ///
    /// Three hold jobs follow each other with no pause, each released by
    /// the CPU: with the first release form the second one ended by itself
    /// a few ms after its submit (module docs, "Why a release returns").
    /// Each must hold here.
    #[test]
    #[ignore = "needs a v3d render node and submits GPU jobs"]
    fn v3d_a_hold_job_stays_pending_until_released() {
        let node = find_render_node(
            Path::new(crate::vgem::SYS_CLASS_DRM),
            Path::new(crate::vgem::DEV_DRI),
        )
        .expect("read sysfs")
        .expect("v3d render node");
        let mut p = Producer::open(&node).expect("open");
        let block = 4096;
        let segments = program::max_segments(block);

        // An empty chain does not hold.
        let (job, fence) = p.hold_job(block, 0).expect("empty-chain job");
        assert!(signalled_within(&fence, 1000), "the no-op frame completes");
        p.retire(job);

        for n in 1..=3 {
            let (job, fence) = p.hold_job(block, segments).expect("hold job");
            assert_eq!(p.live_jobs(), 1);
            assert!(
                !signalled_within(&fence, 200),
                "hold job {n} held before its release"
            );
            p.release(&job);
            assert!(
                signalled_within(&fence, 1000),
                "the CPU release ends hold job {n}"
            );
            assert_eq!(
                crate::sync_file::file_info(fence.as_fd())
                    .expect("info")
                    .status,
                1
            );
            p.retire(job);
        }
        assert_eq!(p.live_jobs(), 0);
    }
}
