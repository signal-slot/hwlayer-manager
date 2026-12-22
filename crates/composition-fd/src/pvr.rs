//! The TI `img-rogue` driver `pvrsrvkm` (Verdin AM62P) as a fence source:
//! a software counting timeline on the render node, one dedicated fd per
//! timeline.
//!
//! Design: `docs/fences/vendor-gpu-fence-sources-design.md` section 3
//! (`read from source (ti-rogue @ 72723eea)`; `L/` is the driver's
//! `services/server/env/linux`, headers are `include/drm/pvr_drm.h`).
//! This module carries the raw uAPI only; `tools/drm-harness` decides what
//! to do with it and stays `#![forbid(unsafe_code)]`.
//!
//! **The fence is a software counting fence, not a GPU job fence.** No GPU
//! job, no firmware command and no Services connection take part: the
//! `SRVKM_INIT{SYNC}` mode neither initialises the device nor loads
//! firmware (`read from source (ti-rogue @ 72723eea)`,
//! `L/module_common.c:711-730`). A PASS counts like a `sw_sync` PASS.
//!
//! What [`SwTimeline::open`] does, in order (each step names itself in a
//! [`SetupError`]):
//!
//! 1. open the render node `O_RDWR | O_CLOEXEC` (`open`);
//! 2. `DRM_IOCTL_PVR_SRVKM_INIT` with `init_module = 2`
//!    (`PVR_SRVKM_SYNC_INIT`) (`sync-init`); a file that already has a
//!    Services connection answers `EINVAL` (`L/module_common.c:648-662`);
//! 3. `DRM_IOCTL_PVR_SYNC_FORCE_SW_ONLY_CMD` (`force-sw-only`); setup
//!    ioctls answer `EBUSY` once a non-setup sync ioctl ran on the file
//!    (`L/pvr_sync_ioctl_common.c:83-99, 245-309`).
//!
//! `ENOTTY` or `EINVAL` at `sync-init` or `force-sw-only` means the module
//! has no native sync (`inferred`).
//!
//! Point semantics (`read from source (ti-rogue @ 72723eea)`,
//! `L/pvr_counting_timeline.c:127-298`): the timeline starts at
//! `current_value = 0`, `next_value = 1`. [`SwTimeline::create`] gives the
//! fence `next_value++` and returns it; the caller cannot choose it.
//! [`SwTimeline::inc`] advances `current_value` by exactly one and signals
//! every fence with `value <= current_value`; with nothing pending
//! (`current_value == next_value - 1`) the kernel answers `EPERM` and logs a
//! `pr_err`, so a caller must never over-advance. Closing the last fd of
//! the timeline signals every outstanding fence
//! (`L/pvr_sync_file.c:200-233`), so a killed process releases them
//! (`inferred`).

use std::ffi::c_int;
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// The kernel driver name of the `device/driver` link.
pub const DRIVER_NAME: &str = "pvrsrvkm";

/// `PVR_SRVKM_SYNC_INIT`: the `init_module` value of a sync-only file
/// (`pvr_drm.h:94-102`).
pub const PVR_SRVKM_SYNC_INIT: u32 = 2;

/// `struct drm_pvr_srvkm_init_data` (`pvr_drm.h:100-102`), 4 bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SrvkmInitData {
    /// `init_module`.
    pub init_module: u32,
}

/// `struct pvr_sw_sync_create_fence_data` (`pvr_drm.h:81-86`), 48 bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwSyncCreateFenceData {
    /// Ignored by the software path.
    pub name: [u8; 32],
    /// Out: the `sync_file` fd (`O_CLOEXEC`).
    pub fence: i32,
    /// Padding.
    pub pad: u32,
    /// Out: the point the kernel gave this fence.
    pub sync_pt_idx: u64,
}

/// `struct pvr_sw_timeline_advance_data` (`pvr_drm.h:90-92`), 8 bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwTimelineAdvanceData {
    /// Out: the new current value.
    pub sync_pt_idx: u64,
}

/// The `_IOC` encoding of the generic Linux ioctl layout (x86, arm, arm64,
/// riscv; not alpha, mips, powerpc or sparc).
const fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> u32 {
    (dir << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | nr as u32
}
const IOC_NONE: u32 = 0;
const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;

/// `DRM_IOCTL_BASE`.
const DRM_IOCTL_BASE: u8 = b'd';
/// `DRM_COMMAND_BASE`.
const DRM_COMMAND_BASE: u8 = 0x40;

const fn drm_io(nr: u8) -> u32 {
    ioc(IOC_NONE, DRM_IOCTL_BASE, DRM_COMMAND_BASE + nr, 0)
}
const fn drm_iow<T>(nr: u8) -> u32 {
    ioc(
        IOC_WRITE,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + nr,
        std::mem::size_of::<T>(),
    )
}
const fn drm_ior<T>(nr: u8) -> u32 {
    ioc(
        IOC_READ,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + nr,
        std::mem::size_of::<T>(),
    )
}
const fn drm_iowr<T>(nr: u8) -> u32 {
    ioc(
        IOC_READ | IOC_WRITE,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + nr,
        std::mem::size_of::<T>(),
    )
}

/// `DRM_IOCTL_PVR_SRVKM_INIT`, `_IOW('d', 0x40 + 5, ...)` = `0x40046445`.
pub const DRM_IOCTL_PVR_SRVKM_INIT: u32 = drm_iow::<SrvkmInitData>(5);
/// `DRM_IOCTL_PVR_SYNC_FORCE_SW_ONLY_CMD`, `_IO('d', 0x40 + 2)` = `0x00006442`.
pub const DRM_IOCTL_PVR_SYNC_FORCE_SW_ONLY_CMD: u32 = drm_io(2);
/// `DRM_IOCTL_PVR_SW_SYNC_CREATE_FENCE_CMD`, `_IOWR('d', 0x40 + 3, ...)` =
/// `0xC0306443`.
pub const DRM_IOCTL_PVR_SW_SYNC_CREATE_FENCE_CMD: u32 = drm_iowr::<SwSyncCreateFenceData>(3);
/// `DRM_IOCTL_PVR_SW_SYNC_INC_CMD`, `_IOR('d', 0x40 + 4, ...)` =
/// `0x80086444`.
pub const DRM_IOCTL_PVR_SW_SYNC_INC_CMD: u32 = drm_ior::<SwTimelineAdvanceData>(4);

/// The request parameter type of the C library's `ioctl`: `unsigned long`
/// in glibc, `int` in musl.
#[cfg(not(target_env = "musl"))]
type Request = std::ffi::c_ulong;
#[cfg(target_env = "musl")]
type Request = c_int;

unsafe extern "C" {
    /// `int ioctl(int fd, unsigned long request, ...)` on glibc, `int ioctl(int fd, int request, ...)` on musl.
    fn ioctl(fd: c_int, request: Request, ...) -> c_int;
}

/// An ioctl argument struct and the one request that takes it.
///
/// # Safety
///
/// `Self` is `#[repr(C)]` with the layout of the kernel struct of
/// `REQUEST`, and `REQUEST` encodes `size_of::<Self>()`, so the kernel reads
/// and writes only within the value. It holds no user pointers.
unsafe trait PvrArg {
    const REQUEST: u32;
}

// SAFETY: plain integer; layout checked in the tests.
unsafe impl PvrArg for SrvkmInitData {
    const REQUEST: u32 = DRM_IOCTL_PVR_SRVKM_INIT;
}
// SAFETY: plain integers and bytes; layout checked in the tests.
unsafe impl PvrArg for SwSyncCreateFenceData {
    const REQUEST: u32 = DRM_IOCTL_PVR_SW_SYNC_CREATE_FENCE_CMD;
}
// SAFETY: plain integer; layout checked in the tests.
unsafe impl PvrArg for SwTimelineAdvanceData {
    const REQUEST: u32 = DRM_IOCTL_PVR_SW_SYNC_INC_CMD;
}

/// Restarts `f` while it fails with `EINTR`/`EAGAIN`; returns the result.
fn restarting(mut f: impl FnMut() -> c_int) -> io::Result<c_int> {
    loop {
        let ret = f();
        if ret >= 0 {
            return Ok(ret);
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

/// Calls `T::REQUEST` on `fd` with `arg`.
fn pvr_ioctl<T: PvrArg>(fd: BorrowedFd<'_>, arg: &mut T) -> io::Result<c_int> {
    restarting(|| {
        // SAFETY: `fd` is borrowed, so open for the whole call. By the
        // `PvrArg` contract the request matches the `#[repr(C)]` layout and
        // size of `T`, which holds no pointers; `arg` is a live, exclusively
        // borrowed value.
        unsafe { ioctl(fd.as_raw_fd(), T::REQUEST as Request, arg as *mut T) }
    })
}

/// `DRM_IOCTL_PVR_SYNC_FORCE_SW_ONLY_CMD`, which takes no argument.
fn force_sw_only(fd: BorrowedFd<'_>) -> io::Result<c_int> {
    restarting(|| {
        // SAFETY: `fd` is borrowed, so open for the whole call. The request
        // is `_IO` (size 0, no direction), so the kernel reads no argument
        // and none is passed.
        unsafe {
            ioctl(
                fd.as_raw_fd(),
                DRM_IOCTL_PVR_SYNC_FORCE_SW_ONLY_CMD as Request,
            )
        }
    })
}

/// The step of [`SwTimeline`] that failed. [`SetupStep::as_str`] gives the
/// names the harness puts in its `pvr-sw-*` reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupStep {
    /// Opening the render node (`NotFound`, `PermissionDenied`, ...).
    Open,
    /// `SRVKM_INIT{SYNC}` (`ENOTTY`/`EINVAL`: no native sync).
    SyncInit,
    /// `SYNC_FORCE_SW_ONLY` (`ENOTTY`/`EINVAL`: no native sync).
    ForceSwOnly,
    /// `SW_SYNC_CREATE_FENCE`, or one that returned no descriptor.
    Create,
    /// `SW_SYNC_INC` (`EPERM`: nothing pending).
    Inc,
}

impl SetupStep {
    /// The step's kebab-case name: `open`, `sync-init`, `force-sw-only`,
    /// `create`, `inc`.
    pub fn as_str(self) -> &'static str {
        match self {
            SetupStep::Open => "open",
            SetupStep::SyncInit => "sync-init",
            SetupStep::ForceSwOnly => "force-sw-only",
            SetupStep::Create => "create",
            SetupStep::Inc => "inc",
        }
    }
}

impl fmt::Display for SetupStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A failed step and the OS error under it.
#[derive(Debug)]
pub struct SetupError {
    /// The step that failed.
    pub step: SetupStep,
    /// The error of that step.
    pub source: io::Error,
}

impl SetupError {
    fn at(step: SetupStep) -> impl FnOnce(io::Error) -> SetupError {
        move |source| SetupError { step, source }
    }

    /// Whether the kernel says the node has no native sync: `ENOTTY` or
    /// `EINVAL` at `sync-init` or `force-sw-only`.
    pub fn is_no_native_sync(&self) -> bool {
        matches!(self.step, SetupStep::SyncInit | SetupStep::ForceSwOnly)
            && matches!(
                self.source.raw_os_error(),
                Some(code) if code == ENOTTY || code == EINVAL
            )
    }
}

const ENOTTY: i32 = 25;
const EINVAL: i32 = 22;

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.step, self.source)
    }
}

impl std::error::Error for SetupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

impl From<SetupError> for io::Error {
    fn from(e: SetupError) -> io::Error {
        io::Error::new(e.source.kind(), e)
    }
}

/// Finds the first render node under `sys_class_drm` whose
/// `device/driver` link ends in `pvrsrvkm`, as a path under
/// [`crate::vgem::DEV_DRI`]. `None` when there is none, an error when
/// `sys_class_drm` cannot be read. Pass [`crate::vgem::SYS_CLASS_DRM`] on a
/// board.
pub fn find_render_node(sys_class_drm: &Path) -> io::Result<Option<PathBuf>> {
    crate::panthor::find_render_node(sys_class_drm, Path::new(crate::vgem::DEV_DRI), DRIVER_NAME)
}

/// One software timeline: a render-node file switched to sync-only,
/// software-only mode. Dropping it closes the file, which signals every
/// outstanding fence.
#[derive(Debug)]
pub struct SwTimeline {
    file: File,
}

impl AsFd for SwTimeline {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }
}

impl SwTimeline {
    /// Opens `path` (`O_RDWR | O_CLOEXEC`) on a fresh fd and runs
    /// `SRVKM_INIT{SYNC}` then `FORCE_SW_ONLY`.
    pub fn open(path: &Path) -> Result<SwTimeline, SetupError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(O_CLOEXEC)
            .open(path)
            .map_err(SetupError::at(SetupStep::Open))?;
        let mut init = SrvkmInitData {
            init_module: PVR_SRVKM_SYNC_INIT,
        };
        pvr_ioctl(file.as_fd(), &mut init).map_err(SetupError::at(SetupStep::SyncInit))?;
        force_sw_only(file.as_fd()).map_err(SetupError::at(SetupStep::ForceSwOnly))?;
        Ok(SwTimeline { file })
    }

    /// Makes one fence. Returns the point the kernel gave it (the
    /// timeline's `next_value`, from 1) and the `sync_file`.
    pub fn create(&self) -> io::Result<(u64, OwnedFd)> {
        let mut data = SwSyncCreateFenceData {
            name: [0; 32],
            fence: -1,
            pad: 0,
            sync_pt_idx: 0,
        };
        pvr_ioctl(self.file.as_fd(), &mut data).map_err(|e| {
            io::Error::new(
                e.kind(),
                SetupError {
                    step: SetupStep::Create,
                    source: e,
                },
            )
        })?;
        if data.fence < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                SetupError {
                    step: SetupStep::Create,
                    source: io::Error::other("the kernel returned no fence descriptor"),
                },
            ));
        }
        // SAFETY: the kernel installed `fence` as a new descriptor of this
        // process on success (`get_unused_fd_flags`, `fd_install`), and
        // nothing else owns it.
        Ok((data.sync_pt_idx, unsafe {
            OwnedFd::from_raw_fd(data.fence)
        }))
    }

    /// Advances the timeline by one and returns the new current value.
    /// With nothing pending the kernel answers `EPERM`.
    pub fn inc(&self) -> io::Result<u64> {
        let mut data = SwTimelineAdvanceData::default();
        pvr_ioctl(self.file.as_fd(), &mut data).map_err(|e| {
            io::Error::new(
                e.kind(),
                SetupError {
                    step: SetupStep::Inc,
                    source: e,
                },
            )
        })?;
        Ok(data.sync_pt_idx)
    }
}

/// `O_CLOEXEC` (`custom_flags` takes the raw flag; std already ORs it in,
/// this keeps the flag explicit and the same on every Linux target).
const O_CLOEXEC: i32 = 0o2000000;

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("composition-fd-pvr-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_structs_have_the_kernel_layout() {
        assert_eq!(size_of::<SrvkmInitData>(), 4);
        assert_eq!(size_of::<SwSyncCreateFenceData>(), 48);
        assert_eq!(size_of::<SwTimelineAdvanceData>(), 8);
        assert_eq!(align_of::<SrvkmInitData>(), 4);
        assert_eq!(align_of::<SwTimelineAdvanceData>(), 8);
        assert_eq!(offset_of!(SrvkmInitData, init_module), 0);
        assert_eq!(offset_of!(SwSyncCreateFenceData, name), 0);
        assert_eq!(offset_of!(SwSyncCreateFenceData, fence), 32);
        assert_eq!(offset_of!(SwSyncCreateFenceData, pad), 36);
        assert_eq!(offset_of!(SwSyncCreateFenceData, sync_pt_idx), 40);
        assert_eq!(offset_of!(SwTimelineAdvanceData, sync_pt_idx), 0);
    }

    #[test]
    fn request_numbers_match_the_kernel() {
        assert_eq!(DRM_IOCTL_PVR_SRVKM_INIT, 0x4004_6445);
        assert_eq!(DRM_IOCTL_PVR_SYNC_FORCE_SW_ONLY_CMD, 0x0000_6442);
        assert_eq!(DRM_IOCTL_PVR_SW_SYNC_CREATE_FENCE_CMD, 0xC030_6443);
        assert_eq!(DRM_IOCTL_PVR_SW_SYNC_INC_CMD, 0x8008_6444);
        assert_eq!(
            DRM_IOCTL_PVR_SW_SYNC_CREATE_FENCE_CMD as Request as u32,
            0xC030_6443
        );
        assert_eq!(<SrvkmInitData as PvrArg>::REQUEST, 0x4004_6445);
        assert_eq!(<SwSyncCreateFenceData as PvrArg>::REQUEST, 0xC030_6443);
        assert_eq!(<SwTimelineAdvanceData as PvrArg>::REQUEST, 0x8008_6444);
    }

    #[test]
    fn the_steps_have_their_names() {
        for (step, name) in [
            (SetupStep::Open, "open"),
            (SetupStep::SyncInit, "sync-init"),
            (SetupStep::ForceSwOnly, "force-sw-only"),
            (SetupStep::Create, "create"),
            (SetupStep::Inc, "inc"),
        ] {
            assert_eq!(step.as_str(), name);
            assert_eq!(step.to_string(), name);
        }
    }

    #[test]
    fn no_native_sync_is_enotty_or_einval_at_the_setup_ioctls() {
        let e = |step, code| SetupError {
            step,
            source: io::Error::from_raw_os_error(code),
        };
        assert!(e(SetupStep::SyncInit, ENOTTY).is_no_native_sync());
        assert!(e(SetupStep::ForceSwOnly, EINVAL).is_no_native_sync());
        assert!(!e(SetupStep::Open, ENOTTY).is_no_native_sync());
        assert!(!e(SetupStep::Inc, EINVAL).is_no_native_sync());
        assert!(!e(SetupStep::SyncInit, 1).is_no_native_sync());
    }

    #[test]
    fn opening_a_missing_path_is_an_open_error() {
        let dir = scratch("missing");
        let err = SwTimeline::open(&dir.join("absent")).expect_err("missing");
        assert_eq!(err.step, SetupStep::Open);
        assert_eq!(err.source.kind(), io::ErrorKind::NotFound);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_regular_file_fails_sync_init_as_no_native_sync() {
        let dir = scratch("regular");
        let path = dir.join("file");
        std::fs::write(&path, b"").unwrap();
        let err = SwTimeline::open(&path).expect_err("not a pvr node");
        assert_eq!(err.step, SetupStep::SyncInit);
        assert!(err.is_no_native_sync(), "{err}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_sysfs_lookup_finds_the_pvrsrvkm_render_node() {
        let dir = scratch("sysfs");
        let class = dir.join("class-drm");
        let make = |name: &str, driver: &str| {
            let node = class.join(name).join("device");
            std::fs::create_dir_all(&node).unwrap();
            std::os::unix::fs::symlink(
                format!("../../../bus/platform/drivers/{driver}"),
                node.join("driver"),
            )
            .unwrap();
        };
        make("renderD129", "pvrsrvkm");
        make("renderD128", "tidss");
        make("card1", "pvrsrvkm");
        assert_eq!(
            find_render_node(&class).unwrap(),
            Some(PathBuf::from("/dev/dri/renderD129"))
        );
        make("renderD127", "pvrsrvkm");
        assert_eq!(
            find_render_node(&class).unwrap(),
            Some(PathBuf::from("/dev/dri/renderD127"))
        );
        std::fs::remove_dir_all(class.join("renderD127")).unwrap();
        std::fs::remove_dir_all(class.join("renderD129")).unwrap();
        assert_eq!(find_render_node(&class).unwrap(), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_sysfs_lookup_of_a_missing_directory_is_an_error() {
        let dir = scratch("nosysfs");
        let err = find_render_node(&dir.join("absent")).expect_err("missing");
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Real kernel round trip. Needs the `pvrsrvkm` render node, which the
    /// user can open; no GPU job runs. Run by hand with
    /// `cargo test -p composition-fd pvr -- --ignored`.
    #[test]
    #[ignore = "needs a pvrsrvkm render node"]
    fn a_software_fence_signals_when_the_timeline_advances() {
        let node = find_render_node(Path::new(crate::vgem::SYS_CLASS_DRM))
            .unwrap()
            .expect("a pvrsrvkm render node");
        let timeline = SwTimeline::open(&node).unwrap();
        let (point, _fence) = timeline.create().unwrap();
        assert_eq!(point, 1);
        assert_eq!(timeline.inc().unwrap(), 1);
    }
}
