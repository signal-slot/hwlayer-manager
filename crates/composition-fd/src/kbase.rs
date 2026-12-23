//! The Arm vendor GPU driver `kbase` ("mali", Valhall CSF) as a fence
//! source: a KCPU queue whose `FENCE_SIGNAL` command waits behind a
//! `FENCE_WAIT` on a fence the caller controls.
//!
//! Design: `docs/fences/kbase-kcpu-fence-design.md` (sections 2, 3, 6 and
//! 7.1); the survey it rests on is
//! `docs/fences/gpu-driver-ok3572-c-2026-12-19.md`. This module carries the
//! raw uAPI only; `tools/drm-harness` decides what to do with it (the gate
//! timeline, the self-test, the hold limit) and stays
//! `#![forbid(unsafe_code)]`.
//!
//! **The fence is a kernel `dma_fence`, not a GPU job fence.** The KCPU
//! queue's `FENCE_SIGNAL` creates a `dma_fence` (driver name "mali") and
//! exports it as a `sync_file`; the kernel's KCPU queue code signals it
//! when the command before it in the queue has finished. No GPU work, no
//! command stream and no firmware take part in it (design §0).
//!
//! What [`Kbase::open`] does, in order (each step names itself in a
//! [`SetupError`]):
//!
//! 1. open the device read-write (`open`);
//! 2. `KBASE_IOCTL_VERSION_CHECK` (nr 52, not the reserved nr 0 that the
//!    kernel answers `EPERM`) with 1.38; a returned major other than 1 is
//!    refused (`handshake`);
//! 3. `KBASE_IOCTL_SET_FLAGS` with `create_flags = 0` (`set-flags`).
//!
//! Then [`Kbase::hold`] makes one fence: `KCPU_QUEUE_CREATE`
//! (`queue-create`), then two `KCPU_QUEUE_ENQUEUE`s of one command each,
//! `FENCE_WAIT` on the gate and `FENCE_SIGNAL` (`enqueue`). The fd of the
//! `FENCE_SIGNAL` is returned by the enqueue ioctl itself, while the fence
//! still waits behind the `FENCE_WAIT`. When an enqueue fails the queue is
//! deleted again, so nothing is left pending.
//!
//! What the kernel does that a caller must know. Read from source in the
//! Rockchip kernel tree `rockchip-linux/kernel`, branch `develop-6.12`,
//! commit `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2` (`U` =
//! `include/uapi/gpu/arm/valhall/`, `V` = `drivers/gpu/arm/valhall/`; the
//! lines are the design note's):
//!
//! - **The ioctl type byte is `0x80`** (`U`mali_kbase_ioctl.h:34). The
//!   request numbers and layouts below are those of `U`mali_kbase_ioctl.h,
//!   `U`csf/mali_kbase_csf_ioctl.h, `U`mali_base_kernel.h and
//!   `U`csf/mali_base_csf_kernel.h; the host tests check them against the
//!   values gcc printed from those headers on x86_64 (2026-12-21).
//! - **One command per enqueue**: `nr_commands != 1` is `EINVAL`
//!   (`V`csf/mali_kbase_csf_kcpu.c:2579). A kernel without
//!   `CONFIG_SYNC_FILE` answers a fence command with `EINVAL` too
//!   (`:2646-2653`).
//! - **`FENCE_SIGNAL`'s `base_fence` is in/out**: the kernel creates the
//!   fence and the `sync_file`, installs the fd `O_CLOEXEC` after its
//!   `copy_to_user` succeeded and writes the number into `basep.fd`
//!   (`:1859`, `:1867`, `:1888-1928`).
//! - **`FENCE_WAIT`'s `base_fence` is in only**; a fd that is not a
//!   `sync_file` is `ENOENT`, and the kernel takes its own reference on the
//!   fence (`sync_file_get_fence`, `:1579-1599`), so the caller may close
//!   the gate fd after the enqueue.
//! - **The queue does not advance past an unresolved `FENCE_WAIT`**
//!   (`:2192-2199`); the wait's callback reprocesses the queue on a work
//!   queue when the gate signals (`:1384-1400`).
//! - **A pending `FENCE_SIGNAL` is force-signalled with `-ETIMEDOUT`** after
//!   `fence_signal_timeout_ms` (default 10000, debugfs) from the enqueue of
//!   the queue's first pending signal (`:1673-1715`, `:1917-1918`;
//!   `V`device/mali_kbase_device.c:372-378). [`read_signal_timeout`] reads
//!   the live value; nothing here writes it.
//! - **`KCPU_QUEUE_DELETE` drains**: pending waits are cancelled and pending
//!   signals signalled without an error (`:2050-2090`, `:2162-2216`).
//!   Closing the device file terminates the context's remaining queues
//!   (`kbase_csf_kcpu_queue_context_term`, `:2749-2764`).
//! - **A queue id is a `u8`** (`U`csf/mali_kbase_csf_ioctl.h:443); a
//!   context has at most 256 queues (`:2812`).
//!
//! Host-tested only: request numbers, layouts, the handshake's version
//! rule, the sysfs lookup, the debugfs parser and the error paths on files
//! that are not kbase devices. The kernel round trip is an `#[ignore]`d test
//! that nothing here has run. Whether the KCPU ioctls work on a context that
//! only did the handshake and `SET_FLAGS 0` is an open board check (design
//! §9).

use std::ffi::c_int;
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};

/// The misc device name of the first kbase device.
pub const MALI_DEVICE_NAME: &str = "mali0";

/// The sysfs class directory of misc devices.
pub const SYS_CLASS_MISC: &str = "/sys/class/misc";

/// The directory of device nodes.
pub const DEV: &str = "/dev";

/// The debugfs directory of the first kbase device (debugfs mounted at its
/// usual place).
pub const DEBUGFS_DIR: &str = "/sys/kernel/debug/mali0";

/// The debugfs file with the force-signal timeout, in ms.
pub const SIGNAL_TIMEOUT_FILE: &str = "fence_signal_timeout_ms";

/// The debugfs file that says whether the force-signal timer is on.
pub const SIGNAL_TIMEOUT_ENABLE_FILE: &str = "fence_signal_timeout_enable";

/// `BASE_UK_VERSION_MAJOR` (`U`csf/mali_kbase_csf_ioctl.h:142).
pub const BASE_UK_VERSION_MAJOR: u16 = 1;
/// `BASE_UK_VERSION_MINOR` (`U`csf/mali_kbase_csf_ioctl.h:143).
pub const BASE_UK_VERSION_MINOR: u16 = 38;

/// `BASE_KCPU_COMMAND_TYPE_FENCE_SIGNAL`.
pub const KCPU_FENCE_SIGNAL: u8 = 0;
/// `BASE_KCPU_COMMAND_TYPE_FENCE_WAIT`.
pub const KCPU_FENCE_WAIT: u8 = 1;

/// The most KCPU queues one context can have (a `u8` id).
pub const MAX_KCPU_QUEUES: usize = 256;

/// `ENOTTY`, the reply of a file that is not a kbase device.
const ENOTTY: i32 = 25;

/// `struct kbase_ioctl_version_check { __u16 major; __u16 minor; }`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct VersionCheck {
    major: u16,
    minor: u16,
}

/// `struct kbase_ioctl_set_flags { __u32 create_flags; }`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct SetFlags {
    create_flags: u32,
}

/// `struct kbase_ioctl_get_ddk_version { __u64 version_buffer; __u32 size;
/// __u32 padding; }`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct GetDdkVersion {
    version_buffer: u64,
    size: u32,
    padding: u32,
}

/// `struct kbase_ioctl_kcpu_queue_new { __u8 id; __u8 padding[7]; }`; the
/// kernel writes `id`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KcpuQueueNew {
    id: u8,
    padding: [u8; 7],
}

/// `struct kbase_ioctl_kcpu_queue_delete { __u8 id; __u8 padding[7]; }`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KcpuQueueDelete {
    id: u8,
    padding: [u8; 7],
}

/// `struct kbase_ioctl_kcpu_queue_enqueue { __u64 addr; __u32 nr_commands;
/// __u8 id; __u8 padding[3]; }`: `addr` points to `nr_commands`
/// [`KcpuCommand`]s.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KcpuQueueEnqueue {
    addr: u64,
    nr_commands: u32,
    id: u8,
    padding: [u8; 3],
}

/// `struct base_fence { struct { int fd; int stream_fd; } basep; }`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct BaseFence {
    fd: c_int,
    stream_fd: c_int,
}

/// `struct base_kcpu_command { __u8 type; __u8 padding[7]; union { ...;
/// __u64 padding[2]; } info; }`. For the two fence commands `info[0]` is
/// `base_kcpu_command_fence_info::fence`, a user pointer to a
/// [`BaseFence`], and `info[1]` is 0.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KcpuCommand {
    ty: u8,
    padding: [u8; 7],
    info: [u64; 2],
}

/// The `_IOC` encoding of the generic Linux ioctl layout (x86, arm, arm64,
/// riscv; not alpha, mips, powerpc or sparc, whose direction bits differ).
const fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> u32 {
    (dir << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | nr as u32
}
const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;

/// `KBASE_IOCTL_TYPE`.
const KBASE_IOCTL_TYPE: u8 = 0x80;

const fn kbase_iowr<T>(nr: u8) -> u32 {
    ioc(
        IOC_READ | IOC_WRITE,
        KBASE_IOCTL_TYPE,
        nr,
        std::mem::size_of::<T>(),
    )
}
const fn kbase_iow<T>(nr: u8) -> u32 {
    ioc(IOC_WRITE, KBASE_IOCTL_TYPE, nr, std::mem::size_of::<T>())
}
const fn kbase_ior<T>(nr: u8) -> u32 {
    ioc(IOC_READ, KBASE_IOCTL_TYPE, nr, std::mem::size_of::<T>())
}

/// `KBASE_IOCTL_VERSION_CHECK`, `_IOWR(0x80, 52, ...)` = `0xc0048034`.
pub const KBASE_IOCTL_VERSION_CHECK: u32 = kbase_iowr::<VersionCheck>(52);
/// `KBASE_IOCTL_SET_FLAGS`, `_IOW(0x80, 1, ...)` = `0x40048001`.
pub const KBASE_IOCTL_SET_FLAGS: u32 = kbase_iow::<SetFlags>(1);
/// `KBASE_IOCTL_GET_DDK_VERSION`, `_IOW(0x80, 13, ...)` = `0x4010800d`.
pub const KBASE_IOCTL_GET_DDK_VERSION: u32 = kbase_iow::<GetDdkVersion>(13);
/// `KBASE_IOCTL_KCPU_QUEUE_CREATE`, `_IOR(0x80, 45, ...)` = `0x8008802d`.
pub const KBASE_IOCTL_KCPU_QUEUE_CREATE: u32 = kbase_ior::<KcpuQueueNew>(45);
/// `KBASE_IOCTL_KCPU_QUEUE_DELETE`, `_IOW(0x80, 46, ...)` = `0x4008802e`.
pub const KBASE_IOCTL_KCPU_QUEUE_DELETE: u32 = kbase_iow::<KcpuQueueDelete>(46);
/// `KBASE_IOCTL_KCPU_QUEUE_ENQUEUE`, `_IOW(0x80, 47, ...)` = `0x4010802f`.
pub const KBASE_IOCTL_KCPU_QUEUE_ENQUEUE: u32 = kbase_iow::<KcpuQueueEnqueue>(47);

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
/// and writes only within the value. Every user pointer inside a value
/// passed to [`kbase_ioctl`] (`KcpuQueueEnqueue::addr`, and the fence
/// pointer inside the command it points to; `GetDdkVersion::version_buffer`)
/// points to live memory of the stated size for the whole call.
unsafe trait KbaseArg {
    const REQUEST: u32;
}

// SAFETY: plain integers; layout checked in the tests.
unsafe impl KbaseArg for VersionCheck {
    const REQUEST: u32 = KBASE_IOCTL_VERSION_CHECK;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl KbaseArg for SetFlags {
    const REQUEST: u32 = KBASE_IOCTL_SET_FLAGS;
}
// SAFETY: layout checked in the tests. Values are only built in
// `Kbase::ddk_version`, which points `version_buffer` at a live local array
// of exactly `size` bytes that outlives the call.
unsafe impl KbaseArg for GetDdkVersion {
    const REQUEST: u32 = KBASE_IOCTL_GET_DDK_VERSION;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl KbaseArg for KcpuQueueNew {
    const REQUEST: u32 = KBASE_IOCTL_KCPU_QUEUE_CREATE;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl KbaseArg for KcpuQueueDelete {
    const REQUEST: u32 = KBASE_IOCTL_KCPU_QUEUE_DELETE;
}
// SAFETY: layout checked in the tests. Values are only built in
// `Kbase::enqueue_fence`, which points `addr` at one live local
// `KcpuCommand` (`nr_commands` 1) whose `info[0]` points at one live local
// `BaseFence`; both outlive the call.
unsafe impl KbaseArg for KcpuQueueEnqueue {
    const REQUEST: u32 = KBASE_IOCTL_KCPU_QUEUE_ENQUEUE;
}

/// Calls `T::REQUEST` on `fd` with `arg`, restarting on `EINTR`/`EAGAIN`.
/// Returns the ioctl's non-negative result (`GET_DDK_VERSION` returns a
/// length); the plain errno comes back as the [`io::Error`].
fn kbase_ioctl<T: KbaseArg>(fd: BorrowedFd<'_>, arg: &mut T) -> io::Result<c_int> {
    loop {
        // SAFETY: `fd` is borrowed, so open for the whole call. By the
        // `KbaseArg` contract the request matches the `#[repr(C)]` layout
        // and size of `T`, and every user pointer inside `arg` is valid for
        // what it describes; `arg` is a live, exclusively borrowed value.
        let ret = unsafe { ioctl(fd.as_raw_fd(), T::REQUEST as Request, arg as *mut T) };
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

/// The step of [`Kbase::open`] or [`Kbase::hold`] that failed.
/// [`SetupStep::as_str`] gives the names the harness puts in its
/// `kbase-setup-failed-<step>` reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupStep {
    /// Opening the device (`NotFound`, `PermissionDenied`, ...).
    Open,
    /// `VERSION_CHECK` failed (`ENOTTY`: not a kbase device), or the kernel
    /// answered a major other than [`BASE_UK_VERSION_MAJOR`]
    /// (`Unsupported`).
    Handshake,
    /// `SET_FLAGS`.
    SetFlags,
    /// `KCPU_QUEUE_CREATE`.
    QueueCreate,
    /// `KCPU_QUEUE_ENQUEUE` of the `FENCE_WAIT` or the `FENCE_SIGNAL`, or a
    /// `FENCE_SIGNAL` that returned no descriptor.
    Enqueue,
}

impl SetupStep {
    /// The step's kebab-case name: `open`, `handshake`, `set-flags`,
    /// `queue-create`, `enqueue`.
    pub fn as_str(self) -> &'static str {
        match self {
            SetupStep::Open => "open",
            SetupStep::Handshake => "handshake",
            SetupStep::SetFlags => "set-flags",
            SetupStep::QueueCreate => "queue-create",
            SetupStep::Enqueue => "enqueue",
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
}

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "kbase setup step {} failed: {}", self.step, self.error)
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

/// The version pair the kernel answered `(major, minor)`: accepted when the
/// major is [`BASE_UK_VERSION_MAJOR`] (the kernel then answers the smaller
/// minor; a minor below 38 is accepted, the KCPU ioctls predate it,
/// inferred). Otherwise an `Unsupported` error naming both.
pub fn check_version(major: u16, minor: u16) -> io::Result<(u16, u16)> {
    if major == BASE_UK_VERSION_MAJOR {
        Ok((major, minor))
    } else {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!(
                "kbase answered API version {major}.{minor}, this module speaks \
                 {BASE_UK_VERSION_MAJOR}.{BASE_UK_VERSION_MINOR}"
            ),
        ))
    }
}

/// Finds the first kbase device through sysfs without opening anything:
/// `Some(<dev>/mali0)` when `<sys_class_misc>/mali0` exists, `None` when it
/// does not, an error when `sys_class_misc` itself cannot be read. Pass
/// [`SYS_CLASS_MISC`] and [`DEV`] on a board.
pub fn find_node(sys_class_misc: &Path, dev: &Path) -> io::Result<Option<PathBuf>> {
    match std::fs::symlink_metadata(sys_class_misc.join(MALI_DEVICE_NAME)) {
        Ok(_) => Ok(Some(dev.join(MALI_DEVICE_NAME))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            std::fs::metadata(sys_class_misc)?;
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

/// The force-signal timer as debugfs shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignalTimeout {
    /// `fence_signal_timeout_ms`.
    pub ms: u64,
    /// `fence_signal_timeout_enable`; `None` when that file cannot be read.
    pub enabled: Option<bool>,
}

/// Parses the text of a debugfs integer file (one number, whitespace
/// around it allowed).
pub fn parse_debugfs_u64(text: &str) -> io::Result<u64> {
    text.trim().parse::<u64>().map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("not a number: {:?} ({e})", text.trim()),
        )
    })
}

/// Reads [`SIGNAL_TIMEOUT_FILE`] and [`SIGNAL_TIMEOUT_ENABLE_FILE`] from
/// `debugfs_dir` ([`DEBUGFS_DIR`] on a board). Read only: never writes,
/// mounts or creates anything. An error when the timeout file cannot be
/// read or parsed.
pub fn read_signal_timeout(debugfs_dir: &Path) -> io::Result<SignalTimeout> {
    let ms = parse_debugfs_u64(&std::fs::read_to_string(
        debugfs_dir.join(SIGNAL_TIMEOUT_FILE),
    )?)?;
    let enabled = std::fs::read_to_string(debugfs_dir.join(SIGNAL_TIMEOUT_ENABLE_FILE))
        .ok()
        .and_then(|t| parse_debugfs_u64(&t).ok())
        .map(|v| v != 0);
    Ok(SignalTimeout { ms, enabled })
}

/// The text of a `GET_DDK_VERSION` reply: the bytes up to the first NUL
/// (the kernel counts it in its reply) or `len`, as UTF-8 with
/// replacements.
fn ddk_text(buf: &[u8], len: usize) -> String {
    let bytes = &buf[..len.min(buf.len())];
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

/// One KCPU queue of a [`Kbase`] context. Not `Clone`: deleting it takes
/// it, so an id is deleted at most once through this type. Dropping it
/// deletes nothing (the context's queues end when the device file closes).
#[derive(Debug, PartialEq, Eq)]
pub struct KcpuQueue {
    id: u8,
}

impl KcpuQueue {
    /// The kernel's id of the queue.
    pub fn id(&self) -> u8 {
        self.id
    }
}

/// An open kbase device with a context set up for KCPU queues. Dropping it
/// closes the file, which terminates every queue still allocated.
#[derive(Debug)]
pub struct Kbase {
    file: File,
    version: (u16, u16),
}

impl Kbase {
    /// Opens `path` read-write, checks the version and sets the context
    /// flags (module docs). Never creates the file or loads anything.
    pub fn open(path: &Path) -> Result<Kbase, SetupError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(false)
            .open(path)
            .map_err(SetupError::at(SetupStep::Open))?;
        let mut version = VersionCheck {
            major: BASE_UK_VERSION_MAJOR,
            minor: BASE_UK_VERSION_MINOR,
        };
        kbase_ioctl(file.as_fd(), &mut version).map_err(SetupError::at(SetupStep::Handshake))?;
        let version = check_version(version.major, version.minor)
            .map_err(SetupError::at(SetupStep::Handshake))?;
        let mut flags = SetFlags { create_flags: 0 };
        kbase_ioctl(file.as_fd(), &mut flags).map_err(SetupError::at(SetupStep::SetFlags))?;
        Ok(Kbase { file, version })
    }

    /// The API version the handshake settled on, `(major, minor)`.
    pub fn version(&self) -> (u16, u16) {
        self.version
    }

    /// The kernel's DDK release string (`KBASE_IOCTL_GET_DDK_VERSION`, for
    /// example `K:g29p1-11eac0(GPL)` read from source); `None` when the
    /// ioctl fails.
    pub fn ddk_version(&self) -> Option<String> {
        let mut buf = [0u8; 64];
        let mut arg = GetDdkVersion {
            version_buffer: buf.as_mut_ptr() as usize as u64,
            size: buf.len() as u32,
            padding: 0,
        };
        let len = kbase_ioctl(self.file.as_fd(), &mut arg).ok()?;
        Some(ddk_text(&buf, usize::try_from(len).ok()?))
    }

    /// A new KCPU queue.
    pub fn create_queue(&self) -> io::Result<KcpuQueue> {
        let mut arg = KcpuQueueNew::default();
        kbase_ioctl(self.file.as_fd(), &mut arg)?;
        Ok(KcpuQueue { id: arg.id })
    }

    /// Deletes `queue`: its pending waits are cancelled and its pending
    /// signals signalled without an error (module docs).
    pub fn delete_queue(&self, queue: KcpuQueue) -> io::Result<()> {
        let mut arg = KcpuQueueDelete {
            id: queue.id,
            padding: [0; 7],
        };
        kbase_ioctl(self.file.as_fd(), &mut arg).map(drop)
    }

    /// Enqueues one fence command of type `ty` with `fence` as its
    /// `base_fence`, which the kernel may write back.
    fn enqueue_fence(&self, queue: &KcpuQueue, ty: u8, fence: &mut BaseFence) -> io::Result<()> {
        let mut command = KcpuCommand {
            ty,
            padding: [0; 7],
            info: [fence as *mut BaseFence as usize as u64, 0],
        };
        let mut arg = KcpuQueueEnqueue {
            addr: &mut command as *mut KcpuCommand as usize as u64,
            nr_commands: 1,
            id: queue.id,
            padding: [0; 3],
        };
        kbase_ioctl(self.file.as_fd(), &mut arg).map(drop)
    }

    /// Enqueues a `FENCE_WAIT` on the `sync_file` `gate`: the queue does
    /// not advance until that fence signals. The kernel keeps its own
    /// reference, so `gate` may be closed afterwards.
    pub fn fence_wait(&self, queue: &KcpuQueue, gate: BorrowedFd<'_>) -> io::Result<()> {
        let mut fence = BaseFence {
            fd: gate.as_raw_fd(),
            stream_fd: -1,
        };
        self.enqueue_fence(queue, KCPU_FENCE_WAIT, &mut fence)
    }

    /// Enqueues a `FENCE_SIGNAL` and returns the `sync_file` of its fence,
    /// which signals when the queue reaches the command.
    pub fn fence_signal(&self, queue: &KcpuQueue) -> io::Result<OwnedFd> {
        let mut fence = BaseFence {
            fd: -1,
            stream_fd: -1,
        };
        self.enqueue_fence(queue, KCPU_FENCE_SIGNAL, &mut fence)?;
        if fence.fd < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "KCPU FENCE_SIGNAL succeeded without a descriptor",
            ));
        }
        // SAFETY: the enqueue returned success, so the kernel installed a new
        // sync_file descriptor in this process and wrote its number into
        // `fence.fd` (mali_kbase_csf_kcpu.c: fd_install after the
        // copy_to_user succeeded). Nothing else knows that number, so it is
        // adopted exactly once.
        Ok(unsafe { OwnedFd::from_raw_fd(fence.fd) })
    }

    /// One held fence: a new queue, `FENCE_WAIT` on `gate`, `FENCE_SIGNAL`.
    /// Returns the queue and the exported fence, which stays pending until
    /// `gate` signals (or the force-signal timer runs out). If an enqueue
    /// fails the queue is deleted again (step `enqueue`).
    pub fn hold(&self, gate: BorrowedFd<'_>) -> Result<(KcpuQueue, OwnedFd), SetupError> {
        let queue = self
            .create_queue()
            .map_err(SetupError::at(SetupStep::QueueCreate))?;
        match self
            .fence_wait(&queue, gate)
            .and_then(|()| self.fence_signal(&queue))
        {
            Ok(fd) => Ok((queue, fd)),
            Err(error) => {
                let _ = self.delete_queue(queue);
                Err(SetupError {
                    step: SetupStep::Enqueue,
                    error,
                })
            }
        }
    }
}

impl AsFd for Kbase {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }
}

/// Whether `error` is the `ENOTTY` of a file that is not a kbase device.
pub fn is_not_a_kbase_device(error: &io::Error) -> bool {
    error.raw_os_error() == Some(ENOTTY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    /// A fresh scratch directory under the system temp dir.
    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("composition-fd-kbase-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn request_numbers_match_the_kernel() {
        // Printed by gcc from the rk-6.12 uapi headers (module docs), x86_64.
        assert_eq!(KBASE_IOCTL_VERSION_CHECK, 0xc004_8034);
        assert_eq!(KBASE_IOCTL_SET_FLAGS, 0x4004_8001);
        assert_eq!(KBASE_IOCTL_GET_DDK_VERSION, 0x4010_800d);
        assert_eq!(KBASE_IOCTL_KCPU_QUEUE_CREATE, 0x8008_802d);
        assert_eq!(KBASE_IOCTL_KCPU_QUEUE_DELETE, 0x4008_802e);
        assert_eq!(KBASE_IOCTL_KCPU_QUEUE_ENQUEUE, 0x4010_802f);
        // The cast keeps the bit pattern for both C library types.
        assert_eq!(KBASE_IOCTL_KCPU_QUEUE_CREATE as Request as u32, 0x8008_802d);
    }

    #[test]
    fn request_numbers_are_the_ioc_of_their_table_entries() {
        // Design note §2: (nr, dir, size).
        for (request, nr, dir, size) in [
            (KBASE_IOCTL_VERSION_CHECK, 52, IOC_READ | IOC_WRITE, 4),
            (KBASE_IOCTL_SET_FLAGS, 1, IOC_WRITE, 4),
            (KBASE_IOCTL_GET_DDK_VERSION, 13, IOC_WRITE, 16),
            (KBASE_IOCTL_KCPU_QUEUE_CREATE, 45, IOC_READ, 8),
            (KBASE_IOCTL_KCPU_QUEUE_DELETE, 46, IOC_WRITE, 8),
            (KBASE_IOCTL_KCPU_QUEUE_ENQUEUE, 47, IOC_WRITE, 16),
        ] {
            assert_eq!(request, ioc(dir, 0x80, nr, size), "nr {nr}");
            assert_eq!(request & 0xff, u32::from(nr));
            assert_eq!((request >> 8) & 0xff, 0x80);
            assert_eq!((request >> 16) & 0x3fff, size as u32);
        }
        // Never the reserved nr 0 that the kernel answers EPERM.
        assert_ne!(KBASE_IOCTL_VERSION_CHECK & 0xff, 0);
    }

    #[test]
    fn constants_match_the_kernel() {
        assert_eq!((BASE_UK_VERSION_MAJOR, BASE_UK_VERSION_MINOR), (1, 38));
        assert_eq!((KCPU_FENCE_SIGNAL, KCPU_FENCE_WAIT), (0, 1));
        assert_eq!(MAX_KCPU_QUEUES, usize::from(u8::MAX) + 1);
    }

    #[test]
    fn the_structs_have_the_kernel_layout() {
        // Sizes and offsets from the same gcc run.
        assert_eq!(size_of::<VersionCheck>(), 4);
        assert_eq!(offset_of!(VersionCheck, minor), 2);
        assert_eq!(size_of::<SetFlags>(), 4);
        assert_eq!(size_of::<GetDdkVersion>(), 16);
        assert_eq!(offset_of!(GetDdkVersion, size), 8);
        assert_eq!(offset_of!(GetDdkVersion, padding), 12);
        assert_eq!(size_of::<KcpuQueueNew>(), 8);
        assert_eq!(offset_of!(KcpuQueueNew, padding), 1);
        assert_eq!(size_of::<KcpuQueueDelete>(), 8);
        assert_eq!(size_of::<KcpuQueueEnqueue>(), 16);
        assert_eq!(align_of::<KcpuQueueEnqueue>(), align_of::<u64>());
        assert_eq!(offset_of!(KcpuQueueEnqueue, nr_commands), 8);
        assert_eq!(offset_of!(KcpuQueueEnqueue, id), 12);
        assert_eq!(offset_of!(KcpuQueueEnqueue, padding), 13);
        assert_eq!(size_of::<BaseFence>(), 8);
        assert_eq!(offset_of!(BaseFence, stream_fd), 4);
        assert_eq!(size_of::<KcpuCommand>(), 24);
        assert_eq!(offset_of!(KcpuCommand, info), 8);
    }

    #[test]
    fn the_steps_have_their_names() {
        let names: Vec<_> = [
            SetupStep::Open,
            SetupStep::Handshake,
            SetupStep::SetFlags,
            SetupStep::QueueCreate,
            SetupStep::Enqueue,
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert_eq!(
            names,
            ["open", "handshake", "set-flags", "queue-create", "enqueue"]
        );
        let e = SetupError {
            step: SetupStep::Enqueue,
            error: io::Error::from_raw_os_error(22),
        };
        assert!(e.to_string().starts_with("kbase setup step enqueue failed"));
        assert_eq!(io::Error::from(e).kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn the_handshake_accepts_major_1_only() {
        assert_eq!(check_version(1, 38).unwrap(), (1, 38));
        assert_eq!(check_version(1, 22).unwrap(), (1, 22));
        let e = check_version(11, 40).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::Unsupported);
        assert!(e.to_string().contains("11.40"), "{e}");
    }

    #[test]
    fn the_ddk_text_stops_at_the_nul() {
        let mut buf = [0u8; 64];
        let s = b"K:g29p1-11eac0(GPL)\0";
        buf[..s.len()].copy_from_slice(s);
        assert_eq!(ddk_text(&buf, s.len()), "K:g29p1-11eac0(GPL)");
        assert_eq!(ddk_text(&buf, 3), "K:g");
        assert_eq!(ddk_text(&buf, 1000), "K:g29p1-11eac0(GPL)");
    }

    #[test]
    fn opening_a_missing_path_is_not_found_and_creates_nothing() {
        let dir = scratch("missing");
        let path = dir.join(MALI_DEVICE_NAME);
        let err = Kbase::open(&path).expect_err("no such file");
        assert_eq!(err.step, SetupStep::Open);
        assert_eq!(err.error.kind(), io::ErrorKind::NotFound);
        assert!(!path.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_regular_file_fails_the_handshake_and_adopts_nothing() {
        let dir = scratch("plain");
        let path = dir.join(MALI_DEVICE_NAME);
        std::fs::write(&path, b"").unwrap();
        let err = Kbase::open(&path).expect_err("not a kbase device");
        assert_eq!(err.step, SetupStep::Handshake);
        assert!(is_not_a_kbase_device(&err.error), "{}", err.error);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_sysfs_lookup_finds_mali0_only() {
        let dir = scratch("sysfs");
        let class = dir.join("class-misc");
        std::fs::create_dir_all(class.join("fuse")).unwrap();
        std::fs::create_dir_all(class.join("mali1")).unwrap();
        let dev = Path::new("/dev");
        assert_eq!(find_node(&class, dev).unwrap(), None);
        std::os::unix::fs::symlink("../../devices/virtual/misc/mali0", class.join("mali0"))
            .unwrap();
        assert_eq!(
            find_node(&class, dev).unwrap(),
            Some(PathBuf::from("/dev/mali0"))
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_sysfs_lookup_of_a_missing_directory_is_an_error() {
        let dir = scratch("nosysfs");
        let err = find_node(&dir.join("absent"), Path::new(DEV)).expect_err("missing");
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_signal_timeout_is_read_from_debugfs_files() {
        let dir = scratch("debugfs");
        assert_eq!(
            read_signal_timeout(&dir).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        std::fs::write(dir.join(SIGNAL_TIMEOUT_FILE), "10000\n").unwrap();
        assert_eq!(
            read_signal_timeout(&dir).unwrap(),
            SignalTimeout {
                ms: 10_000,
                enabled: None
            }
        );
        std::fs::write(dir.join(SIGNAL_TIMEOUT_ENABLE_FILE), "1\n").unwrap();
        assert_eq!(read_signal_timeout(&dir).unwrap().enabled, Some(true));
        std::fs::write(dir.join(SIGNAL_TIMEOUT_ENABLE_FILE), "0").unwrap();
        assert_eq!(read_signal_timeout(&dir).unwrap().enabled, Some(false));
        std::fs::write(dir.join(SIGNAL_TIMEOUT_FILE), "ten").unwrap();
        assert_eq!(
            read_signal_timeout(&dir).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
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

    /// Whether the sync_file `fd` is signalled within `ms`.
    fn signalled(fd: &OwnedFd, ms: c_int) -> bool {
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

    /// Real kernel round trip. Needs a kbase CSF device at /dev/mali0 that
    /// the user may open, and the sw_sync node (root, `CONFIG_SW_SYNC`,
    /// debugfs mounted); mounts and writes nothing. Run by hand with
    /// `cargo test -p composition-fd -- --ignored` on a prepared board.
    #[test]
    #[ignore = "needs /dev/mali0 (kbase CSF) and the sw_sync node"]
    fn a_kcpu_fence_signals_when_its_gate_does() {
        let kbase = Kbase::open(Path::new("/dev/mali0")).expect("open kbase");
        let tl = crate::sw_sync::Timeline::open(Path::new(crate::sw_sync::SW_SYNC_PATH))
            .expect("open sw_sync");
        let gate = tl.create_fence(1, "kbase-gate").expect("gate");
        let (queue, fence) = kbase.hold(gate.as_fd()).expect("hold");
        drop(gate);
        assert!(!signalled(&fence, 50), "pending before the gate");
        tl.inc(1).expect("inc");
        assert!(signalled(&fence, 1000), "signalled after the gate");
        kbase.delete_queue(queue).expect("delete");
    }
}
