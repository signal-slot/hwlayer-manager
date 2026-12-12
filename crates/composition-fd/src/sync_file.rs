//! Reading a `sync_file` with `SYNC_IOC_FILE_INFO` (`include/uapi/linux/sync_file.h`),
//! chiefly to learn the kernel's own signal time of a fence.
//!
//! The ioctl is called twice, as the header describes: first with
//! `num_fences = 0`, which makes the kernel store the fence count, then with
//! a buffer of that many `struct sync_fence_info` that this module allocates
//! and whose address goes in `sync_fence_info`.
//!
//! `timestamp_ns` is the kernel's signal time of the fence, taken from the
//! fence's `ktime` (`CLOCK_MONOTONIC`, nanoseconds), the same clock as
//! `clock_gettime(CLOCK_MONOTONIC)`. For an unsignalled fence the kernel
//! reports 0. `status` is 1 signalled, 0 active, negative an error.
//!
//! The ioctl goes through an `extern "C"` declaration of the C library's
//! `ioctl`, as in [`crate::sw_sync`]; the crate keeps no dependencies.
//!
//! Host-tested: request number, struct layouts, the error path on a pipe.
//! The real round trip with a `sw_sync` fence skips when `sw_sync` cannot
//! be opened.

use std::ffi::c_int;
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd};

/// Length of the name fields, including the terminating NUL.
const NAME_LEN: usize = 32;

/// `struct sync_file_info`: `{ char name[32]; __s32 status; __u32 flags;
/// __u32 num_fences; __u32 pad; __u64 sync_fence_info; }`, 56 bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct RawFileInfo {
    name: [u8; NAME_LEN],
    status: i32,
    flags: u32,
    num_fences: u32,
    pad: u32,
    sync_fence_info: u64,
}

/// `struct sync_fence_info`: `{ char obj_name[32]; char driver_name[32];
/// __s32 status; __u32 flags; __u64 timestamp_ns; }`, 80 bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct RawFenceInfo {
    obj_name: [u8; NAME_LEN],
    driver_name: [u8; NAME_LEN],
    status: i32,
    flags: u32,
    timestamp_ns: u64,
}

/// `_IOWR('>', 4, struct sync_file_info)` = `0xc0383e04`.
pub const SYNC_IOC_FILE_INFO: u32 =
    (3 << 30) | ((std::mem::size_of::<RawFileInfo>() as u32) << 16) | ((b'>' as u32) << 8) | 4;

#[cfg(not(target_env = "musl"))]
type Request = std::ffi::c_ulong;
#[cfg(target_env = "musl")]
type Request = c_int;

unsafe extern "C" {
    /// `int ioctl(int fd, unsigned long request, ...)` of the C library.
    fn ioctl(fd: c_int, request: Request, ...) -> c_int;
}

/// One fence of a `sync_file`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FenceInfo {
    /// The driver that owns the fence (for example `sw_sync`, `vkms`).
    pub driver_name: String,
    /// The fence's timeline name.
    pub obj_name: String,
    /// 1 signalled, 0 active, negative error.
    pub status: i32,
    /// The kernel's signal time in `CLOCK_MONOTONIC` nanoseconds; 0 while
    /// the fence is not signalled.
    pub timestamp_ns: u64,
}

/// What `SYNC_IOC_FILE_INFO` reports for a `sync_file`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncFileInfo {
    /// The sync_file's name.
    pub name: String,
    /// 1 signalled, 0 active, negative error (merged over all fences).
    pub status: i32,
    /// Flags of the sync_file (none are defined).
    pub flags: u32,
    /// The fences it holds.
    pub fences: Vec<FenceInfo>,
}

fn c_str(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

fn call(fd: BorrowedFd<'_>, info: &mut RawFileInfo) -> io::Result<()> {
    // SAFETY: `fd` is open for the call. The request is _IOWR with the size
    // of `RawFileInfo`, a `#[repr(C)]` mirror of the kernel's 56-byte struct
    // (checked in the tests), so the kernel reads and writes only inside
    // `info`, a live, exclusively borrowed value. When `num_fences` is
    // non-zero, `sync_fence_info` holds the address of a buffer of at least
    // that many `RawFenceInfo` that the caller keeps alive for the call.
    let ret = unsafe {
        ioctl(
            fd.as_raw_fd(),
            SYNC_IOC_FILE_INFO as Request,
            info as *mut RawFileInfo,
        )
    };
    if ret < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Reads the sync_file `fd` with two ioctls: one to learn the fence count,
/// one with a buffer of that size. An error if `fd` is not a sync_file
/// (`ENOTTY`/`EINVAL`).
///
/// If fences are added between the calls (a sync_file is immutable, so this
/// does not happen) the kernel would fail the second call with `EINVAL`.
pub fn file_info(fd: BorrowedFd<'_>) -> io::Result<SyncFileInfo> {
    let mut head = RawFileInfo {
        name: [0; NAME_LEN],
        status: 0,
        flags: 0,
        num_fences: 0,
        pad: 0,
        sync_fence_info: 0,
    };
    call(fd, &mut head)?;
    let n = head.num_fences as usize;
    let mut buf = vec![
        RawFenceInfo {
            obj_name: [0; NAME_LEN],
            driver_name: [0; NAME_LEN],
            status: 0,
            flags: 0,
            timestamp_ns: 0,
        };
        n
    ];
    if n > 0 {
        head.sync_fence_info = buf.as_mut_ptr() as usize as u64;
        call(fd, &mut head)?;
    }
    let count = (head.num_fences as usize).min(n);
    Ok(SyncFileInfo {
        name: c_str(&head.name),
        status: head.status,
        flags: head.flags,
        fences: buf[..count]
            .iter()
            .map(|f| FenceInfo {
                driver_name: c_str(&f.driver_name),
                obj_name: c_str(&f.obj_name),
                status: f.status,
                timestamp_ns: f.timestamp_ns,
            })
            .collect(),
    })
}

/// The kernel's signal time of the sync_file `fd` (`CLOCK_MONOTONIC`
/// nanoseconds): the latest timestamp over its fences when every fence is
/// signalled, `None` while any is active or failed. A sync_file without
/// fences yields `None`.
pub fn signal_time_ns(fd: BorrowedFd<'_>) -> io::Result<Option<u64>> {
    let info = file_info(fd)?;
    if info.fences.is_empty() || info.fences.iter().any(|f| f.status != 1) {
        return Ok(None);
    }
    Ok(info.fences.iter().map(|f| f.timestamp_ns).max())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sw_sync::{Timeline, SW_SYNC_PATH};
    use std::mem::{offset_of, size_of};
    use std::os::fd::AsFd;
    use std::path::Path;

    #[test]
    fn request_number_matches_the_kernel() {
        // include/uapi/linux/sync_file.h: _IOWR('>', 4, struct sync_file_info)
        assert_eq!(SYNC_IOC_FILE_INFO, 0xc038_3e04);
    }

    #[test]
    fn struct_layouts_match_the_kernel() {
        assert_eq!(size_of::<RawFileInfo>(), 56);
        assert_eq!(offset_of!(RawFileInfo, status), 32);
        assert_eq!(offset_of!(RawFileInfo, num_fences), 40);
        assert_eq!(offset_of!(RawFileInfo, sync_fence_info), 48);
        assert_eq!(size_of::<RawFenceInfo>(), 80);
        assert_eq!(offset_of!(RawFenceInfo, driver_name), 32);
        assert_eq!(offset_of!(RawFenceInfo, status), 64);
        assert_eq!(offset_of!(RawFenceInfo, timestamp_ns), 72);
    }

    #[test]
    fn names_stop_at_the_first_nul() {
        assert_eq!(c_str(b"abc\0def"), "abc");
        assert_eq!(c_str(b"abc"), "abc");
    }

    #[test]
    fn an_ioctl_on_a_pipe_is_an_error() {
        let (a, _b) = std::os::unix::net::UnixStream::pair().unwrap();
        assert!(file_info(a.as_fd()).is_err());
        assert!(signal_time_ns(a.as_fd()).is_err());
    }

    #[test]
    fn a_sw_sync_fence_reports_its_signal_time() {
        let Ok(tl) = Timeline::open(Path::new(SW_SYNC_PATH)) else {
            eprintln!("skipped: sw_sync not openable");
            return;
        };
        let fence = tl.create_fence(1, "info").expect("create fence");
        let info = file_info(fence.as_fd()).expect("info");
        assert_eq!(info.status, 0);
        assert_eq!(info.fences.len(), 1);
        assert_eq!(info.fences[0].status, 0);
        assert_eq!(signal_time_ns(fence.as_fd()).unwrap(), None);

        tl.inc(1).expect("inc");
        let info = file_info(fence.as_fd()).expect("info");
        assert_eq!(info.status, 1);
        assert_eq!(info.fences[0].status, 1);
        assert!(!info.fences[0].driver_name.is_empty());
        let ts = signal_time_ns(fence.as_fd()).unwrap().expect("signalled");
        assert!(ts > 0);
    }
}
