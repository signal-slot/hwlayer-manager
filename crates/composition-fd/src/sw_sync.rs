//! A kernel `sw_sync` timeline, the fence source an in-fence test controls
//! (`docs/fences/vkms-source.md`, section 5, the `sw_sync` row).
//!
//! Each `open` of `/sys/kernel/debug/sync/sw_sync` creates a new timeline
//! at point 0, owned by that file descriptor. `SW_SYNC_IOC_CREATE_FENCE`
//! returns a `sync_file` descriptor for a fence at a chosen point of the
//! timeline; it stays unsignalled until `SW_SYNC_IOC_INC` advances the
//! timeline to that point or beyond. Closing the timeline descriptor
//! signals nothing by itself; fences still pending keep the timeline
//! alive in the kernel (`drivers/dma-buf/sw_sync.c`).
//!
//! The file exists only on kernels built with `CONFIG_SW_SYNC` (a `bool`
//! that depends on `DEBUG_FS`) and only when `debugfs` is mounted. This
//! module never mounts anything, never creates the path and never loads a
//! module: [`Timeline::open`] returns the error of the plain open, and a
//! caller treats that as "no fence source". Opening it usually needs root.
//!
//! The ioctls are called through an `extern "C"` declaration of `ioctl`
//! from the C library that `std` already links, so the crate keeps no
//! dependencies. Request numbers and the argument layout are those of
//! `drivers/dma-buf/sw_sync.c` (`struct sw_sync_create_fence_data`,
//! `SW_SYNC_IOC_CREATE_FENCE`, `SW_SYNC_IOC_INC`; there is no uapi header
//! for them), and the host tests check them against the kernel values.
//!
//! Host-tested only: the tests check the request numbers, the struct
//! layout, name truncation and the error paths. The real round trip
//! against a kernel is an `#[ignore]`d test that nothing here has run.

use std::ffi::c_int;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::path::Path;

/// Where the kernel creates the `sw_sync` file when `CONFIG_SW_SYNC` is set
/// and `debugfs` is mounted at its usual place.
pub const SW_SYNC_PATH: &str = "/sys/kernel/debug/sync/sw_sync";

/// Length of the `name` field of `struct sw_sync_create_fence_data`,
/// including the terminating NUL.
pub const FENCE_NAME_LEN: usize = 32;

/// `struct sw_sync_create_fence_data` of `drivers/dma-buf/sw_sync.c`:
/// `{ __u32 value; char name[32]; __s32 fence; }`, 40 bytes. The kernel
/// writes the new `sync_file` descriptor into `fence`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct CreateFenceData {
    value: u32,
    name: [u8; FENCE_NAME_LEN],
    fence: i32,
}

/// The `_IOC` encoding of the generic Linux ioctl layout (x86, arm, arm64,
/// riscv; not alpha, mips, powerpc or sparc, whose direction bits differ).
const fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> u32 {
    (dir << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | nr as u32
}
const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;

/// `_IOWR('W', 0, struct sw_sync_create_fence_data)` = `0xc0285700`.
pub const SW_SYNC_IOC_CREATE_FENCE: u32 = ioc(
    IOC_READ | IOC_WRITE,
    b'W',
    0,
    std::mem::size_of::<CreateFenceData>(),
);

/// `_IOW('W', 1, __u32)` = `0x40045701`.
pub const SW_SYNC_IOC_INC: u32 = ioc(IOC_WRITE, b'W', 1, std::mem::size_of::<u32>());

/// The request parameter type of the C library's `ioctl`: `unsigned long`
/// in glibc, `int` in musl.
#[cfg(not(target_env = "musl"))]
type Request = std::ffi::c_ulong;
#[cfg(target_env = "musl")]
type Request = c_int;

unsafe extern "C" {
    /// `int ioctl(int fd, unsigned long request, ...)` of the C library.
    fn ioctl(fd: c_int, request: Request, ...) -> c_int;
}

/// The fence name as the kernel field holds it: at most 31 bytes of
/// `name`, then NUL bytes. A longer name is cut at byte 31 (possibly inside
/// a UTF-8 character; the kernel treats it as bytes). An interior NUL ends
/// the name for the kernel.
fn encode_name(name: &str) -> [u8; FENCE_NAME_LEN] {
    let mut out = [0u8; FENCE_NAME_LEN];
    let bytes = name.as_bytes();
    let n = bytes.len().min(FENCE_NAME_LEN - 1);
    out[..n].copy_from_slice(&bytes[..n]);
    out
}

/// One `sw_sync` timeline, owned through its open file. Dropping it closes
/// the descriptor.
#[derive(Debug)]
pub struct Timeline {
    file: File,
}

impl Timeline {
    /// Opens `path` read-write, which makes the kernel create a new
    /// timeline at point 0. Never creates the file or mounts anything: when
    /// the file does not exist the error is the open's (`NotFound`), and
    /// without privileges it is usually `PermissionDenied`.
    pub fn open(path: &Path) -> io::Result<Timeline> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(false)
            .open(path)?;
        Ok(Timeline { file })
    }

    /// Creates a fence at point `value` of this timeline and returns its
    /// `sync_file` descriptor. The fence is signalled at once if the
    /// timeline is already at or past `value`. `name` is shown in the
    /// kernel's sync debug output; see [`FENCE_NAME_LEN`] for truncation.
    pub fn create_fence(&self, value: u32, name: &str) -> io::Result<OwnedFd> {
        let mut data = CreateFenceData {
            value,
            name: encode_name(name),
            fence: -1,
        };
        // SAFETY: the descriptor is open and owned by `self.file` for the
        // whole call. The request is _IOWR with the size of
        // `CreateFenceData`, which is `#[repr(C)]` and matches the kernel's
        // 40-byte struct (checked in the tests), so the kernel reads and
        // writes only within `data`, a live, exclusively borrowed local.
        let ret = unsafe {
            ioctl(
                self.file.as_raw_fd(),
                SW_SYNC_IOC_CREATE_FENCE as Request,
                &mut data as *mut CreateFenceData,
            )
        };
        if ret < 0 {
            return Err(io::Error::last_os_error());
        }
        if data.fence < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "SW_SYNC_IOC_CREATE_FENCE succeeded without a descriptor",
            ));
        }
        // SAFETY: the ioctl returned success, so the kernel installed a new
        // sync_file descriptor in this process and wrote its number into
        // `data.fence` (sw_sync.c: fd_install before copy_to_user succeeds).
        // Nothing else knows that number, so it is adopted exactly once.
        Ok(unsafe { OwnedFd::from_raw_fd(data.fence) })
    }

    /// Advances the timeline by `n` points, which signals every fence of it
    /// at or below the new point.
    pub fn inc(&self, n: u32) -> io::Result<()> {
        let value: u32 = n;
        // SAFETY: the descriptor is open and owned by `self.file` for the
        // whole call. The request is _IOW of a `__u32`; the kernel only
        // reads 4 bytes from the pointer, which points to `value`, a live
        // `u32` local.
        let ret = unsafe {
            ioctl(
                self.file.as_raw_fd(),
                SW_SYNC_IOC_INC as Request,
                &value as *const u32,
            )
        };
        if ret < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl AsFd for Timeline {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn request_numbers_match_the_kernel() {
        assert_eq!(SW_SYNC_IOC_CREATE_FENCE, 0xc028_5700);
        assert_eq!(SW_SYNC_IOC_INC, 0x4004_5701);
        // The cast keeps the bit pattern for both C library types.
        assert_eq!(SW_SYNC_IOC_CREATE_FENCE as Request as u32, 0xc028_5700);
    }

    #[test]
    fn the_create_fence_struct_has_the_kernel_layout() {
        assert_eq!(size_of::<CreateFenceData>(), 40);
        assert_eq!(align_of::<CreateFenceData>(), 4);
        assert_eq!(offset_of!(CreateFenceData, value), 0);
        assert_eq!(offset_of!(CreateFenceData, name), 4);
        assert_eq!(offset_of!(CreateFenceData, fence), 36);
    }

    #[test]
    fn a_short_name_is_copied_and_nul_padded() {
        let n = encode_name("f1");
        assert_eq!(&n[..2], b"f1");
        assert!(n[2..].iter().all(|&b| b == 0));
        assert!(encode_name("").iter().all(|&b| b == 0));
    }

    #[test]
    fn a_long_name_is_cut_to_31_bytes_and_nul_terminated() {
        let exact = "a".repeat(31);
        let n = encode_name(&exact);
        assert_eq!(&n[..31], exact.as_bytes());
        assert_eq!(n[31], 0);

        let long = "0123456789".repeat(5);
        let n = encode_name(&long);
        assert_eq!(&n[..31], &long.as_bytes()[..31]);
        assert_eq!(n[31], 0);
    }

    #[test]
    fn opening_a_missing_path_is_not_found_and_creates_nothing() {
        let dir =
            std::env::temp_dir().join(format!("composition-fd-sw-sync-{}", std::process::id()));
        let path = dir.join("sw_sync");
        let err = Timeline::open(&path).expect_err("no such file");
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        assert!(!path.exists());
        assert!(!dir.exists());
    }

    #[test]
    fn an_ioctl_on_a_regular_file_is_an_error_not_a_descriptor() {
        // A plain file is not a timeline: the kernel rejects the request
        // (ENOTTY), and no descriptor is adopted.
        let path = std::env::temp_dir().join(format!(
            "composition-fd-sw-sync-plain-{}",
            std::process::id()
        ));
        std::fs::write(&path, b"").unwrap();
        let tl = Timeline::open(&path).expect("open a plain file");
        assert!(tl.create_fence(1, "x").is_err());
        assert!(tl.inc(1).is_err());
        drop(tl);
        std::fs::remove_file(&path).unwrap();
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

    /// Whether the sync_file `fd` is signalled now (`poll` with no wait;
    /// a sync_file is readable once its fence has signalled).
    fn signalled(fd: &OwnedFd) -> bool {
        let mut p = PollFd {
            fd: fd.as_raw_fd(),
            events: POLLIN,
            revents: 0,
        };
        // SAFETY: `p` is one live, exclusively borrowed pollfd and nfds is
        // 1; `fd` stays open for the call.
        let ret = unsafe { poll(&mut p, 1, 0) };
        assert!(ret >= 0, "poll: {}", io::Error::last_os_error());
        ret == 1 && p.revents & POLLIN != 0
    }

    /// Real kernel round trip. Needs root, `CONFIG_SW_SYNC` and debugfs
    /// mounted; never mounts anything itself. Run by hand with
    /// `cargo test -p composition-fd -- --ignored` on a machine prepared
    /// for it.
    #[test]
    #[ignore = "needs root, CONFIG_SW_SYNC and debugfs mounted"]
    fn a_fence_signals_when_the_timeline_reaches_it() {
        let tl = Timeline::open(Path::new(SW_SYNC_PATH)).expect("open sw_sync");
        let fence = tl.create_fence(1, "round-trip").expect("create fence");
        assert!(!signalled(&fence), "pending before inc");
        tl.inc(1).expect("inc");
        assert!(signalled(&fence), "signalled after inc");
        let already = tl.create_fence(1, "already").expect("create fence");
        assert!(
            signalled(&already),
            "a fence at a passed point is signalled"
        );
    }
}
