//! The Mali CSF GPU driver `panthor` as a producer fence source: a GPU job
//! whose command stream waits on a 64-bit value this module owns gives a
//! `sync_file` that stays unsignalled until the value is written, and that
//! ends with an error when the job's group is destroyed.
//!
//! Design: `docs/fences/panthor-producer-nanopc-t6-2026-12-15.md` (sections
//! 2, 5 and 6, option (a)). This module carries the raw uAPI and the command
//! words; `tools/drm-harness` decides what to do with them and stays
//! `#![forbid(unsafe_code)]`.
//!
//! What [`Producer`] does, in the order [`Producer::open`] runs it (each
//! step names itself in a [`SetupError`]):
//!
//! 1. open the render node read-write, check the driver is `panthor`
//!    (`DRM_IOCTL_VERSION`) and that `DRM_CAP_SYNCOBJ` is 1;
//! 2. `DEV_QUERY` `GPU_INFO` (core masks) and `CSIF_INFO` (register count);
//! 3. `VM_CREATE` (the kernel picks the user VA range);
//! 4. `BO_CREATE` of one page: a 16-byte sync object (the 64-bit wait value,
//!    a status word, padding) at offset 0 and 64-byte stream slots after it;
//! 5. a synchronous `VM_BIND` map of that page at [`BO_GPU_VA`];
//! 6. `BO_MMAP_OFFSET` and `mmap` of the page for the CPU;
//! 7. `GROUP_CREATE` with two queues (0 = wait jobs, 1 = release jobs),
//!    priority `MEDIUM`, no tiler heap.
//!
//! Then [`Producer::wait_job`] submits on queue 0 a job that waits until
//! the value is `>= point` (`SYNC_WAIT64`, condition "greater than
//! `point - 1`") with a signal op on a new syncobj, exports that syncobj as
//! a `sync_file` and destroys the handle. [`Producer::release_gpu`] submits
//! on queue 1 a `SYNC_SET64` job, [`Producer::release_cpu`] writes the value
//! through the mapping, [`Producer::cancel`] destroys the group (pending
//! fences signal with an error), [`Producer::recreate`] makes a new group.
//!
//! What the kernel does that a caller must know (read from source,
//! v6.18.55, commit `725bd2f3c81d`; `PT` = `drivers/gpu/drm/panthor/`):
//!
//! - **A job times out after 5000 ms**, also while it waits on a sync
//!   object (`PT`panthor_sched.c:91 `JOB_TIMEOUT_MS`, :1122-1129). The group
//!   is then terminated and the job's fence signals with `-ETIMEDOUT`.
//!   [`JOB_TIMEOUT`] is that value; holds must stay below it.
//! - **`GROUP_DESTROY` cancels waiting jobs**: their fences signal with
//!   `-ECANCELED` and the group takes no new job (`PT`panthor_sched.c:3661-3690,
//!   :2097-2102). [`Producer::recreate`] makes a new one.
//! - Jobs of one queue run in order, so wait points must be submitted in
//!   increasing order.
//! - The kernel wraps every job in its ring buffer: a cache flush, a `CALL`
//!   of the user stream, then its own `SYNC_ADD64` and `ERROR_BARRIER`
//!   (`PT`panthor_sched.c:3100-3145). The user stream therefore needs no
//!   trailing instruction; it returns at its end (inferred from the `CALL`).
//!   The kernel uses the registers from `cs_reg_count -
//!   unpreserved_cs_reg_count` upward (:3076-3078); the streams here use
//!   r0-r3 only, and [`Producer::open`] checks that those are below the
//!   kernel's.
//! - When the firmware reports a queue blocked on `SYNC_WAIT`, the kernel
//!   re-reads the `seqno` at the wait address on a `CSG_SYNC_UPDATE` event
//!   (`PT`panthor_sched.c:2506-2534, :1644-1656). A GPU `SYNC_SET64` raises
//!   that event; whether a plain CPU write ends the wait is a board question
//!   (design §2.7, §9).
//!
//! Request numbers and layouts are those of `include/uapi/drm/panthor_drm.h`
//! and `include/uapi/drm/drm.h` at v6.18.55 (`uapi` below), fetched from the
//! stable tree with `git fetch --depth 1` of tag `v6.18.55`. The host tests
//! check them against values a C compiler printed from those headers on
//! x86_64. The instruction words are read from Mesa `mesa-26.3.2` (commit
//! `959338a325b2`), `src/panfrost/genxml/v10.xml` (`genxml` below) and
//! `src/panfrost/genxml/cs_builder.h` (`cs_builder` below); see [`cs`].
//!
//! # Uncached sync word (opt-in, not measured)
//!
//! [`ProducerOptions::uncached_sync`] (default `false`) makes the one
//! `VM_BIND` use `MAP | DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED`, as the kernel
//! does for its own syncobjs (`PT`panthor_sched.c ~3600-3607). The GPU then
//! reads and writes the sync word without its cache. The uapi has no
//! per-range flag inside one BO, so the whole single page (sync word and
//! stream slots) is mapped uncached; no second page is needed. The CPU
//! mapping is unchanged. Open with [`Producer::open_with`]; [`Producer::open`]
//! uses the default, and [`Producer::recreate`] keeps the option (the
//! mapping is not remade). Read it back with [`Producer::uncached_sync`].
//! **The effect on the hold is not measured on a board.**
//!
//! Host-tested only: request numbers, layouts, instruction words, stream
//! layouts, the sysfs lookup and the error paths on files that are not DRM
//! devices. The kernel round trip is an `#[ignore]`d test that nothing here
//! has run; the CPU-write release, the error status after `GROUP_DESTROY`
//! and the real hold are open board checks.

use std::ffi::{c_int, c_void};
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::time::Duration;

/// The driver name `DRM_IOCTL_VERSION` reports for panthor.
pub const PANTHOR_DRIVER_NAME: &str = "panthor";

/// panthor's job timeout (`JOB_TIMEOUT_MS`, `PT`panthor_sched.c:91). A wait
/// job that is still waiting this long after it started is killed and its
/// fence signals with `-ETIMEDOUT`.
pub const JOB_TIMEOUT: Duration = Duration::from_millis(5000);

/// `DRM_CAP_SYNCOBJ` (`uapi`drm.h:800).
pub const DRM_CAP_SYNCOBJ: u64 = 0x13;
/// `DRM_CAP_SYNCOBJ_TIMELINE` (`uapi`drm.h:807).
pub const DRM_CAP_SYNCOBJ_TIMELINE: u64 = 0x14;

/// `DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE` (`uapi`drm.h:940).
const DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE: u32 = 1 << 0;

/// `DRM_PANTHOR_DEV_QUERY_GPU_INFO` (`uapi`panthor_drm.h:234).
const DEV_QUERY_GPU_INFO: u32 = 0;
/// `DRM_PANTHOR_DEV_QUERY_CSIF_INFO` (`uapi`panthor_drm.h:237).
const DEV_QUERY_CSIF_INFO: u32 = 1;

/// `DRM_PANTHOR_VM_BIND_OP_TYPE_MAP` (`uapi`panthor_drm.h:480-522): 0.
const VM_BIND_OP_TYPE_MAP: u32 = 0;
/// `DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED` (`uapi`panthor_drm.h:500): `1 << 2`.
/// OR-ed into the op flags it makes the GPU map the BO uncached.
pub const DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED: u32 = 1 << 2;

/// `DRM_PANTHOR_SYNC_OP_HANDLE_TYPE_SYNCOBJ` (`uapi`panthor_drm.h:194).
const SYNC_OP_HANDLE_TYPE_SYNCOBJ: u32 = 0;
/// `DRM_PANTHOR_SYNC_OP_SIGNAL`, bit 31 (`uapi`panthor_drm.h:206).
pub const SYNC_OP_SIGNAL: u32 = 1 << 31;

/// `PANTHOR_GROUP_PRIORITY_MEDIUM` (`uapi`panthor_drm.h:713-733): needs no
/// `CAP_SYS_NICE` and no DRM master.
const GROUP_PRIORITY_MEDIUM: u8 = 1;

/// `DRM_PANTHOR_GROUP_STATE_TIMEDOUT` (`uapi`panthor_drm.h:899).
pub const GROUP_STATE_TIMEDOUT: u32 = 1 << 0;
/// `DRM_PANTHOR_GROUP_STATE_FATAL_FAULT` (`uapi`panthor_drm.h:906).
pub const GROUP_STATE_FATAL_FAULT: u32 = 1 << 1;
/// `DRM_PANTHOR_GROUP_STATE_INNOCENT` (`uapi`panthor_drm.h:915).
pub const GROUP_STATE_INNOCENT: u32 = 1 << 2;

/// The size of the one buffer: one page.
pub const BO_SIZE: u64 = 4096;
/// Where the buffer is mapped in the GPU VM. Page aligned, below 2^48 (so
/// one `MOVE48` loads it) and far below the user VA range the kernel picks
/// (at least 4 GiB or the process's own range, `PT`panthor_mmu.c:1447-1483).
/// Chosen here, not by the kernel (inferred safe; checked against the range
/// `VM_CREATE` returns).
pub const BO_GPU_VA: u64 = 0x0200_0000;
/// Offset of the sync object (`struct panthor_syncobj_64b`: `u64 seqno`,
/// `u32 status`, `u32 pad`, `PT`panthor_sched.c:339-352) in the buffer.
pub const SYNC_OFFSET: u64 = 0;
/// Bytes of one stream slot: one cache line (the kernel wants stream
/// addresses 64-byte aligned, `PT`panthor_sched.c:3862), eight instructions.
pub const SLOT_SIZE: u64 = 64;
/// Stream slots for wait jobs: slots 1..=32 of the page.
pub const WAIT_SLOTS: usize = 32;
/// Stream slots for release jobs: slots 33..=63 of the page.
pub const RELEASE_SLOTS: usize = (BO_SIZE / SLOT_SIZE) as usize - 1 - WAIT_SLOTS;
/// Ring buffer size of each queue (a power of two from 4 KiB to 64 KiB,
/// `PT`panthor_sched.c:3410-3411).
const RINGBUF_SIZE: u32 = 4096;
/// Queue index of wait jobs.
pub const WAIT_QUEUE: u32 = 0;
/// Queue index of release jobs.
pub const RELEASE_QUEUE: u32 = 1;

/// The `_IOC` encoding of the generic Linux ioctl layout (x86, arm, arm64,
/// riscv), as in `vgem`.
const fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> u32 {
    (dir << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | nr as u32
}
const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;
/// `DRM_IOCTL_BASE`.
const DRM_BASE: u8 = b'd';
/// `DRM_COMMAND_BASE` (`uapi`drm.h:1359).
const DRM_COMMAND_BASE: u8 = 0x40;

const fn drm_iowr<T>(nr: u8) -> u32 {
    ioc(IOC_READ | IOC_WRITE, DRM_BASE, nr, std::mem::size_of::<T>())
}
const fn drm_iow<T>(nr: u8) -> u32 {
    ioc(IOC_WRITE, DRM_BASE, nr, std::mem::size_of::<T>())
}

/// `struct drm_panthor_obj_array` (`uapi`panthor_drm.h:164-173). `array`
/// is a user pointer as `u64`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct ObjArray {
    stride: u32,
    count: u32,
    array: u64,
}

impl ObjArray {
    /// The `DRM_PANTHOR_OBJ_ARRAY()` of `items` (`uapi`panthor_drm.h:183).
    /// The value points into `items`; it must not outlive the borrow.
    fn of<T>(items: &[T]) -> ObjArray {
        if items.is_empty() {
            return ObjArray {
                stride: std::mem::size_of::<T>() as u32,
                count: 0,
                array: 0,
            };
        }
        ObjArray {
            stride: std::mem::size_of::<T>() as u32,
            count: items.len() as u32,
            array: items.as_ptr() as usize as u64,
        }
    }
}

/// `struct drm_panthor_sync_op` (`uapi`panthor_drm.h:212-225).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct SyncOp {
    flags: u32,
    handle: u32,
    timeline_value: u64,
}

/// `struct drm_panthor_gpu_info` (`uapi`panthor_drm.h:253-333).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct GpuInfoRaw {
    gpu_id: u32,
    gpu_rev: u32,
    csf_id: u32,
    l2_features: u32,
    tiler_features: u32,
    mem_features: u32,
    mmu_features: u32,
    thread_features: u32,
    max_threads: u32,
    thread_max_workgroup_size: u32,
    thread_max_barrier_size: u32,
    coherency_features: u32,
    texture_features: [u32; 4],
    as_present: u32,
    pad0: u32,
    shader_present: u64,
    l2_present: u64,
    tiler_present: u64,
    core_features: u32,
    pad: u32,
    gpu_features: u64,
}

/// `struct drm_panthor_csif_info` (`uapi`panthor_drm.h:340-369).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct CsifInfoRaw {
    csg_slot_count: u32,
    cs_slot_count: u32,
    cs_reg_count: u32,
    scoreboard_slot_count: u32,
    unpreserved_cs_reg_count: u32,
    pad: u32,
}

/// `struct drm_panthor_dev_query` (`uapi`panthor_drm.h:408-431). `pointer`
/// is a user pointer as `u64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct DevQuery {
    ty: u32,
    size: u32,
    pointer: u64,
}

/// `struct drm_panthor_vm_create` (`uapi`panthor_drm.h:436-464).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct VmCreate {
    flags: u32,
    id: u32,
    user_va_range: u64,
}

/// `struct drm_panthor_vm_destroy` (`uapi`panthor_drm.h:469-475).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct VmDestroy {
    id: u32,
    pad: u32,
}

/// `struct drm_panthor_vm_bind_op` (`uapi`panthor_drm.h:527-566).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct VmBindOp {
    flags: u32,
    bo_handle: u32,
    bo_offset: u64,
    va: u64,
    size: u64,
    syncs: ObjArray,
}

/// `struct drm_panthor_vm_bind` (`uapi`panthor_drm.h:582-591).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct VmBind {
    vm_id: u32,
    flags: u32,
    ops: ObjArray,
}

/// `struct drm_panthor_bo_create` (`uapi`panthor_drm.h:646-677).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct BoCreate {
    size: u64,
    flags: u32,
    exclusive_vm_id: u32,
    handle: u32,
    pad: u32,
}

/// `struct drm_panthor_bo_mmap_offset` (`uapi`panthor_drm.h:682-691).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct BoMmapOffset {
    handle: u32,
    pad: u32,
    offset: u64,
}

/// `struct drm_panthor_queue_create` (`uapi`panthor_drm.h:696-708).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct QueueCreate {
    priority: u8,
    pad: [u8; 3],
    ringbuf_size: u32,
}

/// `struct drm_panthor_group_create` (`uapi`panthor_drm.h:738-811).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct GroupCreate {
    queues: ObjArray,
    max_compute_cores: u8,
    max_fragment_cores: u8,
    max_tiler_cores: u8,
    priority: u8,
    pad: u32,
    compute_core_mask: u64,
    fragment_core_mask: u64,
    tiler_core_mask: u64,
    vm_id: u32,
    group_handle: u32,
}

/// `struct drm_panthor_group_destroy` (`uapi`panthor_drm.h:816-822).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct GroupDestroy {
    group_handle: u32,
    pad: u32,
}

/// `struct drm_panthor_queue_submit` (`uapi`panthor_drm.h:831-874).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct QueueSubmit {
    queue_index: u32,
    stream_size: u32,
    stream_addr: u64,
    latest_flush: u32,
    pad: u32,
    syncs: ObjArray,
}

/// `struct drm_panthor_group_submit` (`uapi`panthor_drm.h:879-888).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct GroupSubmit {
    group_handle: u32,
    pad: u32,
    queue_submits: ObjArray,
}

/// `struct drm_panthor_group_get_state` (`uapi`panthor_drm.h:924-939).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct GroupGetState {
    group_handle: u32,
    state: u32,
    fatal_queues: u32,
    pad: u32,
}

/// `struct drm_get_cap` (`uapi`drm.h:817-820).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct GetCap {
    capability: u64,
    value: u64,
}

/// `struct drm_gem_close` (`uapi`drm.h:607-613).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct GemClose {
    handle: u32,
    pad: u32,
}

/// `struct drm_syncobj_create` (`uapi`drm.h:927-931).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct SyncobjCreate {
    handle: u32,
    flags: u32,
}

/// `struct drm_syncobj_destroy` (`uapi`drm.h:933-936).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct SyncobjDestroy {
    handle: u32,
    pad: u32,
}

/// `struct drm_syncobj_handle` (`uapi`drm.h:942-949).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct SyncobjHandle {
    handle: u32,
    flags: u32,
    fd: i32,
    pad: u32,
    point: u64,
}

/// `DRM_IOWR(0x0c, struct drm_get_cap)` = `0xc010640c` (`uapi`drm.h:1110).
pub const DRM_IOCTL_GET_CAP: u32 = drm_iowr::<GetCap>(0x0c);
/// `DRM_IOW(0x09, struct drm_gem_close)` = `0x40086409` (`uapi`drm.h:1107).
pub const DRM_IOCTL_GEM_CLOSE: u32 = drm_iow::<GemClose>(0x09);
/// `DRM_IOWR(0xBF, struct drm_syncobj_create)` = `0xc00864bf`
/// (`uapi`drm.h:1263).
pub const DRM_IOCTL_SYNCOBJ_CREATE: u32 = drm_iowr::<SyncobjCreate>(0xbf);
/// `DRM_IOWR(0xC0, struct drm_syncobj_destroy)` = `0xc00864c0`
/// (`uapi`drm.h:1264).
pub const DRM_IOCTL_SYNCOBJ_DESTROY: u32 = drm_iowr::<SyncobjDestroy>(0xc0);
/// `DRM_IOWR(0xC1, struct drm_syncobj_handle)` = `0xc01864c1`
/// (`uapi`drm.h:1265).
pub const DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD: u32 = drm_iowr::<SyncobjHandle>(0xc1);

// Driver ioctls: `DRM_IOCTL_PANTHOR(WR, ...)` (`uapi`panthor_drm.h:1056-1089)
// with the ids of `enum drm_panthor_ioctl_id` (:85-147).
/// `0xc0106440`.
pub const DRM_IOCTL_PANTHOR_DEV_QUERY: u32 = drm_iowr::<DevQuery>(DRM_COMMAND_BASE);
/// `0xc0106441`.
pub const DRM_IOCTL_PANTHOR_VM_CREATE: u32 = drm_iowr::<VmCreate>(DRM_COMMAND_BASE + 1);
/// `0xc0086442`.
pub const DRM_IOCTL_PANTHOR_VM_DESTROY: u32 = drm_iowr::<VmDestroy>(DRM_COMMAND_BASE + 2);
/// `0xc0186443`.
pub const DRM_IOCTL_PANTHOR_VM_BIND: u32 = drm_iowr::<VmBind>(DRM_COMMAND_BASE + 3);
/// `0xc0186445` (id 4 is `VM_GET_STATE`, not used).
pub const DRM_IOCTL_PANTHOR_BO_CREATE: u32 = drm_iowr::<BoCreate>(DRM_COMMAND_BASE + 5);
/// `0xc0106446`.
pub const DRM_IOCTL_PANTHOR_BO_MMAP_OFFSET: u32 = drm_iowr::<BoMmapOffset>(DRM_COMMAND_BASE + 6);
/// `0xc0386447`.
pub const DRM_IOCTL_PANTHOR_GROUP_CREATE: u32 = drm_iowr::<GroupCreate>(DRM_COMMAND_BASE + 7);
/// `0xc0086448`.
pub const DRM_IOCTL_PANTHOR_GROUP_DESTROY: u32 = drm_iowr::<GroupDestroy>(DRM_COMMAND_BASE + 8);
/// `0xc0186449`.
pub const DRM_IOCTL_PANTHOR_GROUP_SUBMIT: u32 = drm_iowr::<GroupSubmit>(DRM_COMMAND_BASE + 9);
/// `0xc010644a`.
pub const DRM_IOCTL_PANTHOR_GROUP_GET_STATE: u32 = drm_iowr::<GroupGetState>(DRM_COMMAND_BASE + 10);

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
/// `REQUEST`, and `REQUEST` encodes `size_of::<Self>()`, so the kernel reads
/// and writes only within the value. Every user pointer inside the value
/// (an [`ObjArray`] `array`, a `DevQuery` `pointer`), in every value passed
/// to [`drm_ioctl`], is either 0 with a count or size of 0, or points to
/// live memory of at least the stated count times stride (or size) for the
/// whole call, writable where the kernel writes.
unsafe trait DrmArg {
    const REQUEST: u32;
}

// SAFETY: layout checked in the tests. Values are only built in
// `dev_query`, which points `pointer` at a live, exclusively borrowed
// `#[repr(C)]` value of exactly `size` bytes.
unsafe impl DrmArg for DevQuery {
    const REQUEST: u32 = DRM_IOCTL_PANTHOR_DEV_QUERY;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for VmCreate {
    const REQUEST: u32 = DRM_IOCTL_PANTHOR_VM_CREATE;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for VmDestroy {
    const REQUEST: u32 = DRM_IOCTL_PANTHOR_VM_DESTROY;
}
// SAFETY: layout checked in the tests. Values are only built in
// `Producer::open`, whose `ops` comes from `ObjArray::of` over a live local
// array that outlives the call, and whose op has an empty `syncs`.
unsafe impl DrmArg for VmBind {
    const REQUEST: u32 = DRM_IOCTL_PANTHOR_VM_BIND;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for BoCreate {
    const REQUEST: u32 = DRM_IOCTL_PANTHOR_BO_CREATE;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for BoMmapOffset {
    const REQUEST: u32 = DRM_IOCTL_PANTHOR_BO_MMAP_OFFSET;
}
// SAFETY: layout checked in the tests. Values are only built in
// `create_group`, whose `queues` comes from `ObjArray::of` over a live
// local array that outlives the call.
unsafe impl DrmArg for GroupCreate {
    const REQUEST: u32 = DRM_IOCTL_PANTHOR_GROUP_CREATE;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for GroupDestroy {
    const REQUEST: u32 = DRM_IOCTL_PANTHOR_GROUP_DESTROY;
}
// SAFETY: layout checked in the tests. Values are only built in
// `Producer::submit`, whose `queue_submits` (and the one queue submit's
// `syncs`) come from `ObjArray::of` over live locals that outlive the call.
unsafe impl DrmArg for GroupSubmit {
    const REQUEST: u32 = DRM_IOCTL_PANTHOR_GROUP_SUBMIT;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for GroupGetState {
    const REQUEST: u32 = DRM_IOCTL_PANTHOR_GROUP_GET_STATE;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for GetCap {
    const REQUEST: u32 = DRM_IOCTL_GET_CAP;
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
// SAFETY: plain integers; layout checked in the tests.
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

/// The value of DRM capability `cap` on the device open as `fd`
/// (`DRM_IOCTL_GET_CAP`), for example [`DRM_CAP_SYNCOBJ`].
pub fn get_cap(fd: BorrowedFd<'_>, cap: u64) -> io::Result<u64> {
    let mut arg = GetCap {
        capability: cap,
        value: 0,
    };
    drm_ioctl(fd, &mut arg)?;
    Ok(arg.value)
}

/// Finds the render node of a DRM device driven by `driver` through sysfs,
/// without opening any DRM device: the first `renderDN` (by number) under
/// `sys_class_drm` whose `device/driver` link ends in `driver`, as a path
/// under `dev_dri`. `None` when there is none. Pass
/// [`crate::vgem::SYS_CLASS_DRM`] and [`crate::vgem::DEV_DRI`] on a board.
pub fn find_render_node(
    sys_class_drm: &Path,
    dev_dri: &Path,
    driver: &str,
) -> io::Result<Option<PathBuf>> {
    let mut nodes: Vec<(u32, String)> = Vec::new();
    for entry in std::fs::read_dir(sys_class_drm)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let Some(Ok(number)) = name.strip_prefix("renderD").map(str::parse::<u32>) else {
            continue;
        };
        let Ok(target) = std::fs::read_link(entry.path().join("device").join("driver")) else {
            continue;
        };
        if target.file_name().is_some_and(|f| f == driver) {
            nodes.push((number, name));
        }
    }
    nodes.sort();
    Ok(nodes.into_iter().next().map(|(_, name)| dev_dri.join(name)))
}

/// The `power/runtime_status` file of the device behind the render node
/// `node`, reached through the node's `device` link under `sys_class_drm`.
/// `None` when `node` has no file name.
pub fn runtime_status_path(sys_class_drm: &Path, node: &Path) -> Option<PathBuf> {
    let name = node.file_name()?;
    Some(
        sys_class_drm
            .join(name)
            .join("device")
            .join("power")
            .join("runtime_status"),
    )
}

/// The trimmed text of the file at `path` (a read-only file read), or
/// `unreadable` when there is no path or the read fails.
pub fn read_runtime_status(path: Option<&Path>) -> String {
    path.and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| t.trim().replace(char::is_whitespace, "_"))
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| "unreadable".to_string())
}

/// The 64-bit CSF instructions this module emits, encoded from the field
/// layouts of Mesa's `genxml` (`src/panfrost/genxml/v10.xml`, mesa-26.3.2),
/// with the register rules of `cs_builder.h`. Pure functions, host-tested
/// bit by bit.
///
/// Read from source (Mesa 26.3.2):
///
/// - every instruction is 64 bits, opcode in bits 56-63 (`CS Base`,
///   genxml:582-585; opcodes genxml:535-575);
/// - a 64-bit operand is a register pair starting at an even register
///   (`cs_reg64` asserts `reg % 2 == 0`, cs_builder:454-457), and
///   `cs_move64_to` uses one `MOVE48` (zero-extending) for values below
///   2^48 and two `MOVE32` otherwise (cs_builder:1480-1489);
/// - `SYNC_SET64` is synchronous when its wait mask is 0, and on v10 its
///   signal slot is then written as 0 (`cs_apply_async`,
///   cs_builder:865-875, `cs_instr_is_asynchronous` :818-861);
/// - `SYNC_WAIT64` takes only the conditions `Lequal` and `Greater`
///   (`CS_SYNC_OPS`, cs_builder:2273-2315).
///
/// Inferred, not read: that the user stream needs no trailing instruction
/// (the kernel `CALL`s it, `PT`panthor_sched.c:3125-3130), and that r0-r3
/// are free for a user stream (the kernel's registers start at
/// `cs_reg_count - unpreserved_cs_reg_count`, :3076-3078; Mesa reserves
/// `nr_kernel_registers` at the top, cs_builder:436).
pub mod cs {
    /// `MOVE48` (genxml:537).
    pub const OPCODE_MOVE48: u8 = 1;
    /// `MOVE32` (genxml:538).
    pub const OPCODE_MOVE32: u8 = 2;
    /// `SYNC_SET64` (genxml:573).
    pub const OPCODE_SYNC_SET64: u8 = 52;
    /// `SYNC_WAIT64` (genxml:574).
    pub const OPCODE_SYNC_WAIT64: u8 = 53;

    /// The largest immediate `MOVE48` takes.
    pub const MOVE48_MAX: u64 = (1 << 48) - 1;

    /// `CS Condition` (genxml:492-500), the two a sync wait takes.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(u8)]
    pub enum Condition {
        /// Continue when `value <= ref` (`Lequal`, 0).
        Lequal = 0,
        /// Continue when `value > ref` (`Greater`, 1).
        Greater = 1,
    }

    /// `CS Sync Scope` (genxml:526-529).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(u8)]
    pub enum SyncScope {
        /// `System` (0): visible to the CPU and other groups.
        System = 0,
        /// `CSG` (2): this command stream group only.
        Csg = 2,
    }

    fn opcode(op: u8) -> u64 {
        (op as u64) << 56
    }

    fn assert_pair(reg: u8) {
        assert!(
            reg % 2 == 0,
            "64-bit operand r{reg} is not an even register"
        );
    }

    /// `MOVE48` (genxml:593-597): immediate bits 0-47, destination register
    /// bits 48-55. Loads the zero-extended immediate into the pair `dest`,
    /// `dest + 1`.
    ///
    /// # Panics
    ///
    /// When `imm` exceeds [`MOVE48_MAX`] or `dest` is odd.
    pub fn move48(dest: u8, imm: u64) -> u64 {
        assert!(imm <= MOVE48_MAX, "MOVE48 immediate {imm:#x} over 48 bits");
        assert_pair(dest);
        opcode(OPCODE_MOVE48) | ((dest as u64) << 48) | imm
    }

    /// `MOVE32` (genxml:599-603): immediate bits 0-31, destination register
    /// bits 48-55.
    pub fn move32(dest: u8, imm: u32) -> u64 {
        opcode(OPCODE_MOVE32) | ((dest as u64) << 48) | imm as u64
    }

    /// Instructions that load the 64-bit `value` into the pair `dest`,
    /// `dest + 1`, as `cs_move64_to` does: one `MOVE48` below 2^48, else a
    /// `MOVE32` per half.
    ///
    /// # Panics
    ///
    /// When `dest` is odd.
    pub fn move64(dest: u8, value: u64) -> Vec<u64> {
        assert_pair(dest);
        if value <= MOVE48_MAX {
            vec![move48(dest, value)]
        } else {
            vec![
                move32(dest, value as u32),
                move32(dest + 1, (value >> 32) as u32),
            ]
        }
    }

    /// `SYNC_WAIT64` (genxml:873-879): error reject bit 0, condition bits
    /// 28-31, data register bits 32-39, address register bits 40-47. Waits
    /// until the 64-bit value at the address in the pair `addr_reg` meets
    /// `cond` against the reference in the pair `data_reg`.
    ///
    /// # Panics
    ///
    /// When `data_reg` or `addr_reg` is odd.
    pub fn sync_wait64(error_reject: bool, cond: Condition, data_reg: u8, addr_reg: u8) -> u64 {
        assert_pair(data_reg);
        assert_pair(addr_reg);
        opcode(OPCODE_SYNC_WAIT64)
            | ((addr_reg as u64) << 40)
            | ((data_reg as u64) << 32)
            | ((cond as u64) << 28)
            | error_reject as u64
    }

    /// `SYNC_SET64` (genxml:863-871): error propagate bit 0, scope bits
    /// 1-2, wait mask bits 16-31, data register bits 32-39, address
    /// register bits 40-47, signal slot bits 48-51. Sets the 64-bit value
    /// at the address in the pair `addr_reg` to the pair `data_reg`.
    ///
    /// # Panics
    ///
    /// When `data_reg` or `addr_reg` is odd, or `signal_slot` is over 15.
    pub fn sync_set64(
        error_propagate: bool,
        scope: SyncScope,
        wait_mask: u16,
        data_reg: u8,
        addr_reg: u8,
        signal_slot: u8,
    ) -> u64 {
        assert_pair(data_reg);
        assert_pair(addr_reg);
        assert!(signal_slot < 16, "signal slot {signal_slot} over 4 bits");
        opcode(OPCODE_SYNC_SET64)
            | ((signal_slot as u64) << 48)
            | ((addr_reg as u64) << 40)
            | ((data_reg as u64) << 32)
            | ((wait_mask as u64) << 16)
            | ((scope as u64) << 1)
            | error_propagate as u64
    }

    /// The register pair holding the sync object's GPU address.
    pub const ADDR_REG: u8 = 0;
    /// The register pair holding the reference or the value to set.
    pub const DATA_REG: u8 = 2;
    /// Registers the streams use: r0-r3.
    pub const REGS_USED: u32 = 4;

    /// The stream of a wait job: wait until the 64-bit value at `sync_va`
    /// is `>= point` (`Greater` than `point - 1`, as the kernel evaluates
    /// it, `PT`panthor_sched.c:2524-2527). No error reject: a release only
    /// writes the value. 3 or 4 instructions.
    ///
    /// # Panics
    ///
    /// When `point` is 0 (nothing to wait for) or `sync_va` exceeds
    /// [`MOVE48_MAX`].
    pub fn wait_stream(sync_va: u64, point: u64) -> Vec<u64> {
        assert!(point >= 1, "a wait point starts at 1");
        let mut s = vec![move48(ADDR_REG, sync_va)];
        s.extend(move64(DATA_REG, point - 1));
        s.push(sync_wait64(false, Condition::Greater, DATA_REG, ADDR_REG));
        s
    }

    /// The stream of a release job: set the 64-bit value at `sync_va` to
    /// `value`, synchronously (wait mask 0, signal slot 0), system scope so
    /// the CPU and the kernel see it. 3 or 4 instructions.
    ///
    /// # Panics
    ///
    /// When `sync_va` exceeds [`MOVE48_MAX`].
    pub fn release_stream(sync_va: u64, value: u64) -> Vec<u64> {
        let mut s = vec![move48(ADDR_REG, sync_va)];
        s.extend(move64(DATA_REG, value));
        s.push(sync_set64(
            false,
            SyncScope::System,
            0,
            DATA_REG,
            ADDR_REG,
            0,
        ));
        s
    }
}

/// The step of [`Producer::open`] (or [`Producer::recreate`]) that failed.
/// [`SetupStep::as_str`] gives the names the harness puts in
/// `panthor-setup-failed-<step>` reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupStep {
    /// Opening the node (`NotFound`, `PermissionDenied`, ...).
    Open,
    /// `DRM_IOCTL_VERSION` failed (`ENOTTY`: not a DRM device).
    Version,
    /// The node's driver is not `panthor` (`InvalidInput`).
    Driver,
    /// `DRM_IOCTL_GET_CAP` failed, or `DRM_CAP_SYNCOBJ` is 0 (`Unsupported`).
    SyncobjCap,
    /// `DEV_QUERY` (GPU or CSIF info), or too few user registers.
    DevQuery,
    /// `VM_CREATE`, or a user VA range too small for [`BO_GPU_VA`].
    VmCreate,
    /// `BO_CREATE`.
    BoCreate,
    /// `VM_BIND`.
    VmBind,
    /// `BO_MMAP_OFFSET` or `mmap`.
    Mmap,
    /// `GROUP_CREATE` (for example GPU firmware not loaded).
    GroupCreate,
}

impl SetupStep {
    /// The step's kebab-case name: `open`, `version`, `driver`,
    /// `syncobj-cap`, `dev-query`, `vm-create`, `bo-create`, `vm-bind`,
    /// `mmap`, `group-create`.
    pub fn as_str(self) -> &'static str {
        match self {
            SetupStep::Open => "open",
            SetupStep::Version => "version",
            SetupStep::Driver => "driver",
            SetupStep::SyncobjCap => "syncobj-cap",
            SetupStep::DevQuery => "dev-query",
            SetupStep::VmCreate => "vm-create",
            SetupStep::BoCreate => "bo-create",
            SetupStep::VmBind => "vm-bind",
            SetupStep::Mmap => "mmap",
            SetupStep::GroupCreate => "group-create",
        }
    }
}

impl fmt::Display for SetupStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A failed setup step and its error.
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
}

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "panthor setup step {} failed: {}", self.step, self.error)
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

/// What [`Producer::open`] read from `DEV_QUERY`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuInfo {
    /// `gpu_id` (architecture and product in the high bits).
    pub gpu_id: u32,
    /// `csf_id`.
    pub csf_id: u32,
    /// `shader_present`, the compute and fragment core mask used.
    pub shader_present: u64,
    /// `tiler_present`, the tiler core mask used.
    pub tiler_present: u64,
    /// `cs_reg_count` of the command stream interface.
    pub cs_reg_count: u32,
    /// `unpreserved_cs_reg_count`, the registers the kernel may use.
    pub unpreserved_cs_reg_count: u32,
}

/// `GROUP_GET_STATE` of the current group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupState {
    /// The raw `state` flags ([`GROUP_STATE_TIMEDOUT`], ...).
    pub state: u32,
    /// Bit mask of queues that had a fatal fault.
    pub fatal_queues: u32,
}

impl GroupState {
    /// The group had unfinished jobs when it was killed (timeout).
    pub fn timed_out(&self) -> bool {
        self.state & GROUP_STATE_TIMEDOUT != 0
    }
    /// The group had a fatal fault.
    pub fn fatal_fault(&self) -> bool {
        self.state & GROUP_STATE_FATAL_FAULT != 0
    }
    /// The group was killed by a reset another group caused.
    pub fn innocent(&self) -> bool {
        self.state & GROUP_STATE_INNOCENT != 0
    }
    /// Neither timed out nor faulted: the group can take jobs.
    pub fn usable(&self) -> bool {
        self.state & (GROUP_STATE_TIMEDOUT | GROUP_STATE_FATAL_FAULT) == 0
    }
}

/// The CPU mapping of the buffer.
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

    /// The address of the 8-byte word at `offset`.
    ///
    /// # Panics
    ///
    /// When the word is not inside the mapping or not 8-byte aligned.
    fn word(&self, offset: u64) -> *mut u64 {
        let offset = usize::try_from(offset).expect("offset fits usize");
        assert!(offset % 8 == 0 && offset + 8 <= self.len, "word {offset}");
        self.ptr.as_ptr().wrapping_add(offset).cast::<u64>()
    }

    fn read_u64(&self, offset: u64) -> u64 {
        let p = self.word(offset);
        // SAFETY: `p` is 8-byte aligned and inside the live mapping
        // (checked in `word`; the mapping is page aligned). The GPU writes
        // the same memory, hence the volatile read.
        unsafe { p.read_volatile() }
    }

    fn write_u64(&self, offset: u64, value: u64) {
        let p = self.word(offset);
        // SAFETY: as in `read_u64`; the mapping is writable (PROT_WRITE) and
        // only reached through this type, which `Producer` owns.
        unsafe { p.write_volatile(value) }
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

/// A panthor GPU context that makes job fences on demand: one VM, one page
/// holding the 64-bit wait value and the command streams, and a group with
/// a wait queue and a release queue. See the module docs.
///
/// Dropping it destroys the group (a still waiting job's fence then
/// signals with an error), unmaps the page, destroys the VM, closes the
/// buffer handle and the file. A `sync_file` handed out keeps its fence.
#[derive(Debug)]
pub struct Producer {
    file: File,
    gpu: GpuInfo,
    user_va_range: u64,
    vm_id: Option<u32>,
    bo_handle: Option<u32>,
    map: Option<Mapping>,
    group: Option<u32>,
    /// The point each wait slot's stream was last written for, while that
    /// job may still read it.
    wait_slots: [Option<u64>; WAIT_SLOTS],
    next_wait_slot: usize,
    next_release_slot: usize,
    uncached_sync: bool,
}

/// Options for [`Producer::open_with`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProducerOptions {
    /// Map the BO with `DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED` (module docs;
    /// effect not measured on a board). Default `false`.
    pub uncached_sync: bool,
}

impl Producer {
    /// Opens the existing render node `path` read-write and sets up the
    /// VM, buffer, mapping and group (see the module docs). Never creates
    /// the node and never loads anything. The error names the step.
    pub fn open(path: &Path) -> Result<Producer, SetupError> {
        Producer::open_with(path, ProducerOptions::default())
    }

    /// Like [`Producer::open`] with `options`.
    pub fn open_with(path: &Path, options: ProducerOptions) -> Result<Producer, SetupError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(false)
            .open(path)
            .map_err(SetupError::at(SetupStep::Open))?;
        let name =
            crate::vgem::driver_name(file.as_fd()).map_err(SetupError::at(SetupStep::Version))?;
        if name != PANTHOR_DRIVER_NAME {
            return Err(SetupError {
                step: SetupStep::Driver,
                error: io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("{} is driven by {name:?}, not panthor", path.display()),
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

        let gpu = query_gpu(file.as_fd()).map_err(SetupError::at(SetupStep::DevQuery))?;
        let mut p = Producer {
            file,
            gpu,
            user_va_range: 0,
            vm_id: None,
            bo_handle: None,
            map: None,
            group: None,
            wait_slots: [None; WAIT_SLOTS],
            next_wait_slot: 0,
            next_release_slot: 0,
            uncached_sync: options.uncached_sync,
        };

        // From here on `p`'s Drop releases whatever was made.
        let mut vm = VmCreate::default();
        drm_ioctl(p.file.as_fd(), &mut vm).map_err(SetupError::at(SetupStep::VmCreate))?;
        p.vm_id = Some(vm.id);
        p.user_va_range = vm.user_va_range;
        if vm.user_va_range < BO_GPU_VA + BO_SIZE {
            return Err(SetupError {
                step: SetupStep::VmCreate,
                error: io::Error::new(
                    io::ErrorKind::Unsupported,
                    format!("user VA range {:#x} too small", vm.user_va_range),
                ),
            });
        }

        let mut bo = BoCreate {
            size: BO_SIZE,
            ..BoCreate::default()
        };
        drm_ioctl(p.file.as_fd(), &mut bo).map_err(SetupError::at(SetupStep::BoCreate))?;
        p.bo_handle = Some(bo.handle);

        let ops = [VmBindOp {
            flags: VM_BIND_OP_TYPE_MAP
                | if options.uncached_sync {
                    DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED
                } else {
                    0
                },
            bo_handle: bo.handle,
            bo_offset: 0,
            va: BO_GPU_VA,
            size: BO_SIZE,
            syncs: ObjArray::of::<SyncOp>(&[]),
        }];
        let mut bind = VmBind {
            vm_id: vm.id,
            // Synchronous: no DRM_PANTHOR_VM_BIND_ASYNC.
            flags: 0,
            ops: ObjArray::of(&ops),
        };
        drm_ioctl(p.file.as_fd(), &mut bind).map_err(SetupError::at(SetupStep::VmBind))?;

        let mut mo = BoMmapOffset {
            handle: bo.handle,
            ..BoMmapOffset::default()
        };
        drm_ioctl(p.file.as_fd(), &mut mo).map_err(SetupError::at(SetupStep::Mmap))?;
        let map = Mapping::new(p.file.as_fd(), BO_SIZE as usize, mo.offset)
            .map_err(SetupError::at(SetupStep::Mmap))?;
        map.write_u64(SYNC_OFFSET, 0);
        map.write_u64(SYNC_OFFSET + 8, 0);
        p.map = Some(map);

        p.create_group()
            .map_err(SetupError::at(SetupStep::GroupCreate))?;
        Ok(p)
    }

    /// What `DEV_QUERY` reported.
    pub fn gpu_info(&self) -> GpuInfo {
        self.gpu
    }

    /// The user VA range `VM_CREATE` returned.
    pub fn user_va_range(&self) -> u64 {
        self.user_va_range
    }

    /// The GPU address of the 64-bit wait value.
    pub fn sync_va(&self) -> u64 {
        BO_GPU_VA + SYNC_OFFSET
    }

    /// Whether a group exists (after [`Producer::cancel`] it does not until
    /// [`Producer::recreate`]).
    pub fn has_group(&self) -> bool {
        self.group.is_some()
    }

    fn map(&self) -> &Mapping {
        self.map.as_ref().expect("mapped after open")
    }

    fn group(&self) -> io::Result<u32> {
        self.group.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotConnected,
                "no panthor group (cancelled); call recreate()",
            )
        })
    }

    fn create_group(&mut self) -> io::Result<()> {
        let queues = [QueueCreate {
            priority: 0,
            pad: [0; 3],
            ringbuf_size: RINGBUF_SIZE,
        }; 2];
        let mut arg = GroupCreate {
            queues: ObjArray::of(&queues),
            max_compute_cores: self.gpu.shader_present.count_ones() as u8,
            max_fragment_cores: self.gpu.shader_present.count_ones() as u8,
            max_tiler_cores: self.gpu.tiler_present.count_ones() as u8,
            priority: GROUP_PRIORITY_MEDIUM,
            pad: 0,
            compute_core_mask: self.gpu.shader_present,
            fragment_core_mask: self.gpu.shader_present,
            tiler_core_mask: self.gpu.tiler_present,
            vm_id: self.vm_id.expect("VM before group"),
            group_handle: 0,
        };
        drm_ioctl(self.file.as_fd(), &mut arg)?;
        self.group = Some(arg.group_handle);
        self.wait_slots = [None; WAIT_SLOTS];
        Ok(())
    }

    /// Writes `stream` into stream slot `slot` (1..=63) and returns its GPU
    /// address and size.
    fn write_slot(&self, slot: usize, stream: &[u64]) -> (u64, u32) {
        assert!((1..(BO_SIZE / SLOT_SIZE) as usize).contains(&slot));
        assert!(stream.len() as u64 * 8 <= SLOT_SIZE);
        let base = slot as u64 * SLOT_SIZE;
        for (i, word) in stream.iter().enumerate() {
            self.map().write_u64(base + 8 * i as u64, *word);
        }
        std::sync::atomic::fence(std::sync::atomic::Ordering::SeqCst);
        (BO_GPU_VA + base, (stream.len() * 8) as u32)
    }

    /// One `GROUP_SUBMIT` of one job on `queue`, with `signal` (a syncobj
    /// handle) as its signal op when given.
    fn submit(
        &self,
        queue: u32,
        stream_addr: u64,
        stream_size: u32,
        signal: Option<u32>,
    ) -> io::Result<()> {
        let group = self.group()?;
        let ops: Vec<SyncOp> = signal
            .map(|handle| SyncOp {
                flags: SYNC_OP_HANDLE_TYPE_SYNCOBJ | SYNC_OP_SIGNAL,
                handle,
                timeline_value: 0,
            })
            .into_iter()
            .collect();
        let qs = [QueueSubmit {
            queue_index: queue,
            stream_size,
            stream_addr,
            // 0: older than any flush id, so the kernel's FLUSH_CACHE2
            // before the CALL always flushes (inferred, design §2.7).
            latest_flush: 0,
            pad: 0,
            syncs: ObjArray::of(&ops),
        }];
        let mut arg = GroupSubmit {
            group_handle: group,
            pad: 0,
            queue_submits: ObjArray::of(&qs),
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
            point: 0,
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

    /// Submits on queue 0 a job that waits until the value is `>= point`
    /// and returns its fence as a `sync_file`. The job's syncobj handle is
    /// destroyed before returning; the descriptor keeps the fence.
    ///
    /// Points must increase from call to call (one queue runs in order).
    /// `InvalidInput` for point 0; `NotConnected` without a group; `EBUSY`
    /// (`ResourceBusy`) when all [`WAIT_SLOTS`] slots hold streams of jobs
    /// whose point the value has not reached. When the submit succeeds but
    /// the export fails, the job stays queued until a release or the
    /// timeout.
    pub fn wait_job(&mut self, point: u64) -> io::Result<OwnedFd> {
        if point == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "wait point 0 is always reached",
            ));
        }
        self.group()?;
        let value = self.read_value();
        let slot = self.next_wait_slot;
        if self.wait_slots[slot].is_some_and(|p| value < p) {
            return Err(io::Error::from_raw_os_error(16)); // EBUSY
        }
        let (addr, size) = self.write_slot(1 + slot, &cs::wait_stream(self.sync_va(), point));
        let handle = self.syncobj_create()?;
        if let Err(e) = self.submit(WAIT_QUEUE, addr, size, Some(handle)) {
            self.syncobj_destroy(handle);
            return Err(e);
        }
        self.wait_slots[slot] = Some(point);
        self.next_wait_slot = (slot + 1) % WAIT_SLOTS;
        let fd = self.syncobj_export_sync_file(handle);
        self.syncobj_destroy(handle);
        fd
    }

    /// Submits on queue 1 a job that sets the value to `value`
    /// (`SYNC_SET64`, system scope). Returns once the job is queued, not
    /// when it ran. Release slots are reused round-robin after
    /// [`RELEASE_SLOTS`] releases; a release job does not wait, so it is
    /// expected to have run long before (inferred).
    pub fn release_gpu(&mut self, value: u64) -> io::Result<()> {
        self.group()?;
        let slot = 1 + WAIT_SLOTS + self.next_release_slot;
        let (addr, size) = self.write_slot(slot, &cs::release_stream(self.sync_va(), value));
        self.submit(RELEASE_QUEUE, addr, size, None)?;
        self.next_release_slot = (self.next_release_slot + 1) % RELEASE_SLOTS;
        Ok(())
    }

    /// Writes `value` through the CPU mapping (a volatile store and a
    /// fence). Whether the firmware or the kernel notices it without a GPU
    /// job is a board question (design §2.7).
    pub fn release_cpu(&self, value: u64) {
        self.map().write_u64(SYNC_OFFSET, value);
        std::sync::atomic::fence(std::sync::atomic::Ordering::SeqCst);
    }

    /// The 64-bit value now (a volatile read of the mapping).
    pub fn read_value(&self) -> u64 {
        self.map().read_u64(SYNC_OFFSET)
    }

    /// The `status` word beside the value (`struct panthor_syncobj_64b`;
    /// this module never sets it, a `SYNC_SET64` with error propagation
    /// would).
    pub fn read_status(&self) -> u32 {
        self.map().read_u64(SYNC_OFFSET + 8) as u32
    }

    /// Destroys the group (`GROUP_DESTROY`): jobs still waiting are
    /// cancelled and their fences signal with an error (`-ECANCELED` read
    /// from source). No new job can be submitted until
    /// [`Producer::recreate`]. Without a group this does nothing.
    pub fn cancel(&mut self) -> io::Result<()> {
        let Some(group) = self.group.take() else {
            return Ok(());
        };
        self.wait_slots = [None; WAIT_SLOTS];
        let mut arg = GroupDestroy {
            group_handle: group,
            pad: 0,
        };
        drm_ioctl(self.file.as_fd(), &mut arg)
    }

    /// Whether the BO was mapped with `MAP_UNCACHED` (module docs).
    pub fn uncached_sync(&self) -> bool {
        self.uncached_sync
    }

    /// Makes a new group, destroying the current one first if there is
    /// one. The value and the buffer stay as they are.
    pub fn recreate(&mut self) -> Result<(), SetupError> {
        let _ = self.cancel();
        self.create_group()
            .map_err(SetupError::at(SetupStep::GroupCreate))
    }

    /// `GROUP_GET_STATE` of the current group (`NotConnected` without one).
    pub fn group_state(&self) -> io::Result<GroupState> {
        let mut arg = GroupGetState {
            group_handle: self.group()?,
            ..GroupGetState::default()
        };
        drm_ioctl(self.file.as_fd(), &mut arg)?;
        Ok(GroupState {
            state: arg.state,
            fatal_queues: arg.fatal_queues,
        })
    }
}

impl AsFd for Producer {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }
}

impl Drop for Producer {
    fn drop(&mut self) {
        let _ = self.cancel();
        self.map = None;
        if let Some(id) = self.vm_id.take() {
            let mut arg = VmDestroy { id, pad: 0 };
            let _ = drm_ioctl(self.file.as_fd(), &mut arg);
        }
        if let Some(handle) = self.bo_handle.take() {
            let mut arg = GemClose { handle, pad: 0 };
            let _ = drm_ioctl(self.file.as_fd(), &mut arg);
        }
    }
}

/// `DEV_QUERY` of `ty` into `out` (`size` = `size_of::<T>()`).
fn dev_query<T: Copy>(fd: BorrowedFd<'_>, ty: u32, out: &mut T) -> io::Result<()> {
    let mut arg = DevQuery {
        ty,
        size: std::mem::size_of::<T>() as u32,
        pointer: out as *mut T as usize as u64,
    };
    drm_ioctl(fd, &mut arg)
}

/// GPU and CSIF info, and the check that r0-r3 are below the kernel's
/// registers.
fn query_gpu(fd: BorrowedFd<'_>) -> io::Result<GpuInfo> {
    let mut g = GpuInfoRaw::default();
    dev_query(fd, DEV_QUERY_GPU_INFO, &mut g)?;
    let mut c = CsifInfoRaw::default();
    dev_query(fd, DEV_QUERY_CSIF_INFO, &mut c)?;
    let info = GpuInfo {
        gpu_id: g.gpu_id,
        csf_id: g.csf_id,
        shader_present: g.shader_present,
        tiler_present: g.tiler_present,
        cs_reg_count: c.cs_reg_count,
        unpreserved_cs_reg_count: c.unpreserved_cs_reg_count,
    };
    check_registers(&info)?;
    Ok(info)
}

/// Fails unless the streams' registers r0-r3 are below the first register
/// the kernel uses (`cs_reg_count - unpreserved_cs_reg_count`).
fn check_registers(info: &GpuInfo) -> io::Result<()> {
    let free = info
        .cs_reg_count
        .saturating_sub(info.unpreserved_cs_reg_count);
    if free < cs::REGS_USED {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!(
                "{free} user CS registers (cs_reg_count {}, unpreserved {}); need {}",
                info.cs_reg_count,
                info.unpreserved_cs_reg_count,
                cs::REGS_USED
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn panthor_runtime_status_path_and_read() {
        let p = runtime_status_path(
            Path::new("/sys/class/drm"),
            Path::new("/dev/dri/renderD129"),
        )
        .unwrap();
        assert_eq!(
            p,
            Path::new("/sys/class/drm/renderD129/device/power/runtime_status")
        );
        assert!(runtime_status_path(Path::new("/s"), Path::new("/")).is_none());
        let dir = std::env::temp_dir().join(format!("rs-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("runtime_status");
        std::fs::write(&f, "suspended\n").unwrap();
        assert_eq!(read_runtime_status(Some(&f)), "suspended");
        assert_eq!(read_runtime_status(Some(&dir.join("none"))), "unreadable");
        assert_eq!(read_runtime_status(None), "unreadable");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    use super::cs::*;
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    /// A fresh scratch directory under the system temp dir.
    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "composition-fd-panthor-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Bits `start..start + size` of `word`.
    fn field(word: u64, start: u32, size: u32) -> u64 {
        (word >> start) & ((1u64 << size) - 1)
    }

    #[test]
    fn panthor_vm_bind_map_uncached_matches_the_header() {
        // include/uapi/drm/panthor_drm.h v6.18.55:500 `1 << 2`.
        assert_eq!(DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED, 4);
        assert_eq!(VM_BIND_OP_TYPE_MAP | DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED, 4);
        assert!(!ProducerOptions::default().uncached_sync);
    }

    #[test]
    fn panthor_request_numbers_match_the_header() {
        // Printed by gcc on x86_64 from include/uapi/drm/panthor_drm.h and
        // drm.h of v6.18.55 (725bd2f3c81d).
        assert_eq!(DRM_IOCTL_PANTHOR_DEV_QUERY, 0xc010_6440);
        assert_eq!(DRM_IOCTL_PANTHOR_VM_CREATE, 0xc010_6441);
        assert_eq!(DRM_IOCTL_PANTHOR_VM_DESTROY, 0xc008_6442);
        assert_eq!(DRM_IOCTL_PANTHOR_VM_BIND, 0xc018_6443);
        assert_eq!(DRM_IOCTL_PANTHOR_BO_CREATE, 0xc018_6445);
        assert_eq!(DRM_IOCTL_PANTHOR_BO_MMAP_OFFSET, 0xc010_6446);
        assert_eq!(DRM_IOCTL_PANTHOR_GROUP_CREATE, 0xc038_6447);
        assert_eq!(DRM_IOCTL_PANTHOR_GROUP_DESTROY, 0xc008_6448);
        assert_eq!(DRM_IOCTL_PANTHOR_GROUP_SUBMIT, 0xc018_6449);
        assert_eq!(DRM_IOCTL_PANTHOR_GROUP_GET_STATE, 0xc010_644a);
        assert_eq!(DRM_IOCTL_GET_CAP, 0xc010_640c);
        assert_eq!(DRM_IOCTL_GEM_CLOSE, 0x4008_6409);
        assert_eq!(DRM_IOCTL_SYNCOBJ_CREATE, 0xc008_64bf);
        assert_eq!(DRM_IOCTL_SYNCOBJ_DESTROY, 0xc008_64c0);
        assert_eq!(DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD, 0xc018_64c1);
        assert_eq!(
            DRM_IOCTL_PANTHOR_GROUP_SUBMIT as Request as u32,
            0xc018_6449
        );
    }

    #[test]
    fn panthor_flags_match_the_header() {
        assert_eq!(SYNC_OP_SIGNAL, 0x8000_0000);
        assert_eq!(SYNC_OP_HANDLE_TYPE_SYNCOBJ, 0);
        assert_eq!(DRM_CAP_SYNCOBJ, 0x13);
        assert_eq!(DRM_CAP_SYNCOBJ_TIMELINE, 0x14);
        assert_eq!(DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE, 1);
        assert_eq!(GROUP_PRIORITY_MEDIUM, 1);
        assert_eq!(
            (
                GROUP_STATE_TIMEDOUT,
                GROUP_STATE_FATAL_FAULT,
                GROUP_STATE_INNOCENT
            ),
            (1, 2, 4)
        );
        assert_eq!(JOB_TIMEOUT.as_millis(), 5000);
    }

    #[test]
    fn panthor_structs_have_the_header_layout() {
        // sizeof/_Alignof/offsetof from the same gcc run.
        assert_eq!((size_of::<ObjArray>(), align_of::<ObjArray>()), (16, 8));
        assert_eq!(size_of::<SyncOp>(), 16);
        assert_eq!(offset_of!(SyncOp, timeline_value), 8);
        assert_eq!(size_of::<GpuInfoRaw>(), 112);
        assert_eq!(offset_of!(GpuInfoRaw, texture_features), 48);
        assert_eq!(offset_of!(GpuInfoRaw, as_present), 64);
        assert_eq!(offset_of!(GpuInfoRaw, shader_present), 72);
        assert_eq!(offset_of!(GpuInfoRaw, l2_present), 80);
        assert_eq!(offset_of!(GpuInfoRaw, tiler_present), 88);
        assert_eq!(offset_of!(GpuInfoRaw, core_features), 96);
        assert_eq!(offset_of!(GpuInfoRaw, gpu_features), 104);
        assert_eq!(
            (size_of::<CsifInfoRaw>(), align_of::<CsifInfoRaw>()),
            (24, 4)
        );
        assert_eq!(offset_of!(CsifInfoRaw, cs_reg_count), 8);
        assert_eq!(offset_of!(CsifInfoRaw, unpreserved_cs_reg_count), 16);
        assert_eq!(size_of::<DevQuery>(), 16);
        assert_eq!(offset_of!(DevQuery, pointer), 8);
        assert_eq!(size_of::<VmCreate>(), 16);
        assert_eq!(offset_of!(VmCreate, user_va_range), 8);
        assert_eq!(size_of::<VmDestroy>(), 8);
        assert_eq!(size_of::<VmBindOp>(), 48);
        assert_eq!(offset_of!(VmBindOp, va), 16);
        assert_eq!(offset_of!(VmBindOp, size), 24);
        assert_eq!(offset_of!(VmBindOp, syncs), 32);
        assert_eq!(size_of::<VmBind>(), 24);
        assert_eq!(offset_of!(VmBind, ops), 8);
        assert_eq!(size_of::<BoCreate>(), 24);
        assert_eq!(offset_of!(BoCreate, handle), 16);
        assert_eq!(size_of::<BoMmapOffset>(), 16);
        assert_eq!(offset_of!(BoMmapOffset, offset), 8);
        assert_eq!(
            (size_of::<QueueCreate>(), align_of::<QueueCreate>()),
            (8, 4)
        );
        assert_eq!(offset_of!(QueueCreate, ringbuf_size), 4);
        assert_eq!(size_of::<GroupCreate>(), 56);
        assert_eq!(offset_of!(GroupCreate, max_compute_cores), 16);
        assert_eq!(offset_of!(GroupCreate, priority), 19);
        assert_eq!(offset_of!(GroupCreate, pad), 20);
        assert_eq!(offset_of!(GroupCreate, compute_core_mask), 24);
        assert_eq!(offset_of!(GroupCreate, fragment_core_mask), 32);
        assert_eq!(offset_of!(GroupCreate, tiler_core_mask), 40);
        assert_eq!(offset_of!(GroupCreate, vm_id), 48);
        assert_eq!(offset_of!(GroupCreate, group_handle), 52);
        assert_eq!(size_of::<GroupDestroy>(), 8);
        assert_eq!(size_of::<QueueSubmit>(), 40);
        assert_eq!(offset_of!(QueueSubmit, stream_addr), 8);
        assert_eq!(offset_of!(QueueSubmit, latest_flush), 16);
        assert_eq!(offset_of!(QueueSubmit, syncs), 24);
        assert_eq!(size_of::<GroupSubmit>(), 24);
        assert_eq!(offset_of!(GroupSubmit, queue_submits), 8);
        assert_eq!(
            (size_of::<GroupGetState>(), align_of::<GroupGetState>()),
            (16, 4)
        );
        assert_eq!(offset_of!(GroupGetState, fatal_queues), 8);
        assert_eq!(size_of::<GetCap>(), 16);
        assert_eq!(size_of::<GemClose>(), 8);
        assert_eq!(size_of::<SyncobjCreate>(), 8);
        assert_eq!(size_of::<SyncobjDestroy>(), 8);
        assert_eq!(size_of::<SyncobjHandle>(), 24);
        assert_eq!(offset_of!(SyncobjHandle, fd), 8);
        assert_eq!(offset_of!(SyncobjHandle, point), 16);
    }

    #[test]
    fn panthor_obj_array_points_at_the_items() {
        let ops = [SyncOp::default(); 3];
        let a = ObjArray::of(&ops);
        assert_eq!((a.stride, a.count), (16, 3));
        assert_eq!(a.array, ops.as_ptr() as usize as u64);
        let e = ObjArray::of::<SyncOp>(&[]);
        assert_eq!((e.stride, e.count, e.array), (16, 0, 0));
    }

    #[test]
    fn panthor_buffer_layout_fits_one_page() {
        assert_eq!(BO_GPU_VA % 4096, 0);
        const { assert!(BO_GPU_VA + BO_SIZE <= MOVE48_MAX) };
        assert_eq!(SLOT_SIZE % 64, 0, "stream addresses 64-byte aligned");
        assert_eq!(
            WAIT_SLOTS + RELEASE_SLOTS + 1,
            (BO_SIZE / SLOT_SIZE) as usize
        );
        const { assert!(RELEASE_SLOTS >= 16) };
        // The longest stream (4 instructions) fits a slot.
        assert!(wait_stream(BO_GPU_VA, u64::MAX).len() as u64 * 8 <= SLOT_SIZE);
        assert!(release_stream(BO_GPU_VA, u64::MAX).len() as u64 * 8 <= SLOT_SIZE);
    }

    #[test]
    fn panthor_move48_word_matches_genxml() {
        let w = move48(2, 0x0000_1234_5678_9abc);
        assert_eq!(field(w, 56, 8), 1, "opcode MOVE48");
        assert_eq!(field(w, 48, 8), 2, "destination");
        assert_eq!(field(w, 0, 48), 0x1234_5678_9abc, "immediate");
        assert_eq!(w, 0x0102_1234_5678_9abc);
        assert_eq!(move48(0, MOVE48_MAX), 0x0100_ffff_ffff_ffff);
        // The kernel's own ring-buffer MOV48 has the same form
        // (PT panthor_sched.c:3125: (1ull << 56) | (reg << 48) | imm).
        assert_eq!(move48(94, 0x1000), (1u64 << 56) | (94u64 << 48) | 0x1000);
    }

    #[test]
    #[should_panic(expected = "over 48 bits")]
    fn panthor_move48_refuses_a_wide_immediate() {
        let _ = move48(0, 1 << 48);
    }

    #[test]
    #[should_panic(expected = "not an even register")]
    fn panthor_move48_refuses_an_odd_pair() {
        let _ = move48(1, 0);
    }

    #[test]
    fn panthor_move32_word_matches_genxml() {
        let w = move32(3, 0xdead_beef);
        assert_eq!(field(w, 56, 8), 2, "opcode MOVE32");
        assert_eq!(field(w, 48, 8), 3, "destination");
        assert_eq!(field(w, 32, 16), 0, "bits 32-47 unused");
        assert_eq!(field(w, 0, 32), 0xdead_beef, "immediate");
        // The kernel's MOV32 (PT panthor_sched.c:3108).
        assert_eq!(move32(96, 7), (2u64 << 56) | (96u64 << 48) | 7);
    }

    #[test]
    fn panthor_move64_splits_like_cs_move64_to() {
        assert_eq!(move64(2, 5), vec![move48(2, 5)]);
        assert_eq!(move64(2, MOVE48_MAX), vec![move48(2, MOVE48_MAX)]);
        assert_eq!(
            move64(2, 0x0001_0000_0000_0000),
            vec![move32(2, 0), move32(3, 0x0001_0000)]
        );
    }

    #[test]
    fn panthor_sync_wait64_word_matches_genxml() {
        let w = sync_wait64(true, Condition::Greater, 2, 0);
        assert_eq!(field(w, 56, 8), 53, "opcode SYNC_WAIT64");
        assert_eq!(field(w, 40, 8), 0, "address register");
        assert_eq!(field(w, 32, 8), 2, "data register");
        assert_eq!(field(w, 28, 4), 1, "condition Greater");
        assert_eq!(field(w, 1, 27), 0, "bits 1-27 unused");
        assert_eq!(field(w, 0, 1), 1, "error reject");
        assert_eq!(w, 0x3500_0002_1000_0001);
        let w = sync_wait64(false, Condition::Lequal, 4, 6);
        assert_eq!(w, 0x3500_0604_0000_0000);
    }

    #[test]
    fn panthor_sync_set64_word_matches_genxml() {
        let w = sync_set64(true, SyncScope::Csg, 0xabcd, 2, 0, 5);
        assert_eq!(field(w, 56, 8), 52, "opcode SYNC_SET64");
        assert_eq!(field(w, 52, 4), 0, "bits 52-55 unused");
        assert_eq!(field(w, 48, 4), 5, "signal slot");
        assert_eq!(field(w, 40, 8), 0, "address register");
        assert_eq!(field(w, 32, 8), 2, "data register");
        assert_eq!(field(w, 16, 16), 0xabcd, "wait mask");
        assert_eq!(field(w, 3, 13), 0, "bits 3-15 unused");
        assert_eq!(field(w, 1, 2), 2, "scope CSG");
        assert_eq!(field(w, 0, 1), 1, "error propagate");
        let w = sync_set64(false, SyncScope::System, 0, 2, 0, 0);
        assert_eq!(w, 0x3400_0002_0000_0000);
        // The kernel's SYNC_ADD64 (opcode 51) has the same field layout
        // (PT panthor_sched.c:3140-3141): system scope, propagate, no wait.
        let add = (51u64 << 56) | (94u64 << 40) | (96u64 << 32) | 1;
        assert_eq!(
            sync_set64(true, SyncScope::System, 0, 96, 94, 0) & !(0xffu64 << 56),
            add & !(0xffu64 << 56)
        );
    }

    #[test]
    fn panthor_wait_stream_waits_for_the_point() {
        let va = BO_GPU_VA;
        assert_eq!(
            wait_stream(va, 3),
            vec![
                move48(ADDR_REG, va),
                move48(DATA_REG, 2),
                sync_wait64(false, Condition::Greater, DATA_REG, ADDR_REG),
            ]
        );
        assert_eq!(wait_stream(va, 1)[1], move48(DATA_REG, 0));
        let wide = wait_stream(va, u64::MAX);
        assert_eq!(wide.len(), 4);
        assert_eq!(wide[1], move32(DATA_REG, 0xffff_fffe));
        assert_eq!(wide[2], move32(DATA_REG + 1, 0xffff_ffff));
    }

    #[test]
    #[should_panic(expected = "starts at 1")]
    fn panthor_wait_stream_refuses_point_zero() {
        let _ = wait_stream(BO_GPU_VA, 0);
    }

    #[test]
    fn panthor_release_stream_sets_the_value() {
        let va = BO_GPU_VA;
        assert_eq!(
            release_stream(va, 7),
            vec![
                move48(ADDR_REG, va),
                move48(DATA_REG, 7),
                sync_set64(false, SyncScope::System, 0, DATA_REG, ADDR_REG, 0),
            ]
        );
        assert_eq!(
            release_stream(va, u64::from(u32::MAX))[1],
            move48(DATA_REG, 0xffff_ffff)
        );
    }

    #[test]
    fn panthor_register_check_needs_four_user_registers() {
        let mut info = GpuInfo {
            gpu_id: 0,
            csf_id: 0,
            shader_present: 0,
            tiler_present: 0,
            cs_reg_count: 96,
            unpreserved_cs_reg_count: 4,
        };
        assert!(check_registers(&info).is_ok());
        info.cs_reg_count = 7;
        assert!(check_registers(&info).is_err());
        info.cs_reg_count = 8;
        assert!(check_registers(&info).is_ok());
    }

    #[test]
    fn panthor_setup_steps_have_harness_names() {
        let all = [
            (SetupStep::Open, "open"),
            (SetupStep::Version, "version"),
            (SetupStep::Driver, "driver"),
            (SetupStep::SyncobjCap, "syncobj-cap"),
            (SetupStep::DevQuery, "dev-query"),
            (SetupStep::VmCreate, "vm-create"),
            (SetupStep::BoCreate, "bo-create"),
            (SetupStep::VmBind, "vm-bind"),
            (SetupStep::Mmap, "mmap"),
            (SetupStep::GroupCreate, "group-create"),
        ];
        for (step, name) in all {
            assert_eq!(step.as_str(), name);
            assert_eq!(step.to_string(), name);
        }
    }

    #[test]
    fn panthor_group_state_flags() {
        let s = GroupState {
            state: GROUP_STATE_TIMEDOUT | GROUP_STATE_INNOCENT,
            fatal_queues: 0,
        };
        assert!(s.timed_out() && s.innocent() && !s.fatal_fault() && !s.usable());
        assert!(GroupState {
            state: 0,
            fatal_queues: 0
        }
        .usable());
    }

    #[test]
    fn panthor_opening_a_missing_path_fails_at_open_and_creates_nothing() {
        let dir = scratch("missing");
        let path = dir.join("renderD129");
        let err = Producer::open(&path).expect_err("no such file");
        assert_eq!(err.step, SetupStep::Open);
        assert_eq!(err.error.kind(), io::ErrorKind::NotFound);
        assert!(!path.exists());
        let io_err: io::Error = err.into();
        assert_eq!(io_err.kind(), io::ErrorKind::NotFound);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn panthor_a_regular_file_fails_at_version() {
        let dir = scratch("plain");
        let path = dir.join("renderD128");
        std::fs::write(&path, b"").unwrap();
        let err = Producer::open(&path).expect_err("not a DRM device");
        assert_eq!(err.step, SetupStep::Version);
        assert_eq!(err.error.raw_os_error(), Some(25), "ENOTTY");
        let file = File::open(&path).unwrap();
        assert_eq!(
            get_cap(file.as_fd(), DRM_CAP_SYNCOBJ)
                .unwrap_err()
                .raw_os_error(),
            Some(25)
        );
        drop(file);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn panthor_the_sysfs_lookup_finds_the_driver_render_node_only() {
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
        mk("card0", Some("rockchip-drm"));
        mk("card1", Some("panthor"));
        mk("card1-HDMI-A-1", Some("panthor"));
        mk("renderD128", Some("rockchip-vop2"));
        mk("version", None);
        let dev = Path::new("/dev/dri");
        assert_eq!(find_render_node(&class, dev, "panthor").unwrap(), None);

        mk("renderD131", Some("panthor"));
        mk("renderD129", Some("panthor"));
        mk("renderD130", None);
        assert_eq!(
            find_render_node(&class, dev, "panthor").unwrap(),
            Some(PathBuf::from("/dev/dri/renderD129")),
            "lowest render node whose driver is panthor, never a card node"
        );
        assert_eq!(
            find_render_node(&class, dev, "rockchip-vop2").unwrap(),
            Some(PathBuf::from("/dev/dri/renderD128"))
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn panthor_the_sysfs_lookup_of_a_missing_directory_is_an_error() {
        let dir = scratch("nosysfs");
        let err = find_render_node(&dir.join("absent"), Path::new("/dev/dri"), "panthor")
            .expect_err("missing");
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        std::fs::remove_dir_all(&dir).unwrap();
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

    /// Real kernel round trip. Needs a panthor render node the user can
    /// open, with its GPU firmware loaded; submits GPU jobs. Run by hand
    /// with `cargo test -p composition-fd panthor -- --ignored` on a board
    /// prepared for it.
    #[test]
    #[ignore = "needs a panthor render node and submits GPU jobs"]
    fn panthor_a_wait_job_holds_until_released() {
        let node = find_render_node(
            Path::new(crate::vgem::SYS_CLASS_DRM),
            Path::new(crate::vgem::DEV_DRI),
            PANTHOR_DRIVER_NAME,
        )
        .expect("read sysfs")
        .expect("panthor render node");
        let mut p = Producer::open(&node).expect("set up");
        assert_eq!(p.read_value(), 0);

        let f1 = p.wait_job(1).expect("wait job 1");
        assert!(!signalled_within(&f1, 200), "held before the release");
        p.release_gpu(1).expect("GPU release");
        assert!(signalled_within(&f1, 1000), "GPU release ends the wait");
        assert_eq!(p.read_value(), 1);
        assert!(crate::sync_file::file_info(f1.as_fd()).is_ok());

        let f2 = p.wait_job(2).expect("wait job 2");
        assert!(!signalled_within(&f2, 200), "held");
        p.cancel().expect("destroy group");
        assert!(signalled_within(&f2, 1000), "cancel ends the wait");
        p.recreate().expect("new group");
        assert!(p.group_state().expect("state").usable());
    }
}
