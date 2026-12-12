//! `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` and `DMA_BUF_IOCTL_EXPORT_SYNC_FILE`
//! (Linux 6.0 and later, `include/uapi/linux/dma-buf.h`), the two ioctls
//! that move fences between a `sync_file` and the implicit-sync
//! reservation object of a dma-buf (`docs/fences/dma-buf-export-sync-file-source.md`).
//!
//! - [`import_sync_file`] attaches the fence of a `sync_file` to a dma-buf as
//!   a read or write fence, so later implicit-sync users of the buffer (for
//!   example a display driver that waits on the framebuffer's fences) wait
//!   for it.
//! - [`export_sync_file`] returns a new `sync_file` that merges the fences
//!   currently on the dma-buf for the given access.
//!
//! A kernel without the ioctl (before 6.0, or without `CONFIG_SYNC_FILE`)
//! fails with `ENOTTY`; the [`io::Error`] is returned unchanged, so a caller
//! can report that case as blocked. A descriptor that is not a dma-buf (a
//! regular file, a pipe) fails as well (`ENOTTY`); no descriptor is ever
//! adopted after a failure.
//!
//! Host-tested only: the tests check the request numbers, the struct layout
//! and the error paths. Nothing here has run against a real dma-buf.

use std::ffi::c_int;
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd};

/// The access a fence stands for, the `flags` of both ioctls
/// (`DMA_BUF_SYNC_READ`, `DMA_BUF_SYNC_WRITE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncAccess {
    /// `DMA_BUF_SYNC_READ` (1).
    Read,
    /// `DMA_BUF_SYNC_WRITE` (2): later readers and writers wait on it.
    Write,
    /// `DMA_BUF_SYNC_RW` (3).
    ReadWrite,
}

impl SyncAccess {
    /// The kernel flag value.
    pub const fn flags(self) -> u32 {
        match self {
            SyncAccess::Read => DMA_BUF_SYNC_READ,
            SyncAccess::Write => DMA_BUF_SYNC_WRITE,
            SyncAccess::ReadWrite => DMA_BUF_SYNC_RW,
        }
    }
}

/// `DMA_BUF_SYNC_READ`.
pub const DMA_BUF_SYNC_READ: u32 = 1;
/// `DMA_BUF_SYNC_WRITE`.
pub const DMA_BUF_SYNC_WRITE: u32 = 2;
/// `DMA_BUF_SYNC_RW`.
pub const DMA_BUF_SYNC_RW: u32 = DMA_BUF_SYNC_READ | DMA_BUF_SYNC_WRITE;

/// `struct dma_buf_import_sync_file { __u32 flags; __s32 fd; }`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct ImportSyncFile {
    flags: u32,
    fd: i32,
}

/// `struct dma_buf_export_sync_file { __u32 flags; __s32 fd; }`; the kernel
/// writes the new descriptor into `fd`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct ExportSyncFile {
    flags: u32,
    fd: i32,
}

/// The `_IOC` encoding of the generic Linux ioctl layout (x86, arm, arm64,
/// riscv; not alpha, mips, powerpc or sparc, whose direction bits differ).
const fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> u32 {
    (dir << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | nr as u32
}
const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;
const DMA_BUF_BASE: u8 = b'b';

/// `_IOWR('b', 2, struct dma_buf_export_sync_file)` = `0xc0086202`.
pub const DMA_BUF_IOCTL_EXPORT_SYNC_FILE: u32 = ioc(
    IOC_READ | IOC_WRITE,
    DMA_BUF_BASE,
    2,
    std::mem::size_of::<ExportSyncFile>(),
);

/// `_IOW('b', 3, struct dma_buf_import_sync_file)` = `0x40086203`.
pub const DMA_BUF_IOCTL_IMPORT_SYNC_FILE: u32 = ioc(
    IOC_WRITE,
    DMA_BUF_BASE,
    3,
    std::mem::size_of::<ImportSyncFile>(),
);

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

/// Attaches the fence of `sync_file` to `dmabuf` as a fence for `access`
/// (`DMA_BUF_IOCTL_IMPORT_SYNC_FILE`). Neither descriptor is consumed.
///
/// `ENOTTY` (kernel without the ioctl, or `dmabuf` is not a dma-buf) and
/// every other errno come back as the plain [`io::Error`].
pub fn import_sync_file(
    dmabuf: BorrowedFd<'_>,
    sync_file: BorrowedFd<'_>,
    access: SyncAccess,
) -> io::Result<()> {
    let arg = ImportSyncFile {
        flags: access.flags(),
        fd: sync_file.as_raw_fd(),
    };
    // SAFETY: both descriptors are borrowed, so open for the whole call.
    // The request is _IOW of `ImportSyncFile`, a `#[repr(C)]` struct that
    // matches the kernel's 8-byte struct (checked in the tests); the kernel
    // only reads that many bytes from the pointer, which points to `arg`, a
    // live local.
    let ret = unsafe {
        ioctl(
            dmabuf.as_raw_fd(),
            DMA_BUF_IOCTL_IMPORT_SYNC_FILE as Request,
            &arg as *const ImportSyncFile,
        )
    };
    if ret < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Returns a new `sync_file` holding the fences currently on `dmabuf` that
/// `access` must wait for (`DMA_BUF_IOCTL_EXPORT_SYNC_FILE`): with
/// [`SyncAccess::Read`] the write fences, with a write flag all fences.
/// When the buffer has no fence the kernel returns an already signalled one.
pub fn export_sync_file(dmabuf: BorrowedFd<'_>, access: SyncAccess) -> io::Result<OwnedFd> {
    let mut arg = ExportSyncFile {
        flags: access.flags(),
        fd: -1,
    };
    // SAFETY: `dmabuf` is borrowed, so open for the whole call. The request
    // is _IOWR of `ExportSyncFile`, a `#[repr(C)]` struct matching the
    // kernel's 8-byte struct (checked in the tests); the kernel reads and
    // writes only within `arg`, a live, exclusively borrowed local.
    let ret = unsafe {
        ioctl(
            dmabuf.as_raw_fd(),
            DMA_BUF_IOCTL_EXPORT_SYNC_FILE as Request,
            &mut arg as *mut ExportSyncFile,
        )
    };
    if ret < 0 {
        return Err(io::Error::last_os_error());
    }
    if arg.fd < 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "DMA_BUF_IOCTL_EXPORT_SYNC_FILE succeeded without a descriptor",
        ));
    }
    // SAFETY: the ioctl returned success, so the kernel installed a new
    // sync_file descriptor in this process and wrote its number into
    // `arg.fd` (dma-buf.c: fd_install, and the copy_to_user failure path
    // closes it again). Nothing else knows that number, so it is adopted
    // exactly once.
    Ok(unsafe { OwnedFd::from_raw_fd(arg.fd) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};
    use std::os::fd::AsFd;
    use std::os::unix::net::UnixStream;

    #[test]
    fn request_numbers_match_the_kernel() {
        // Checked against include/uapi/linux/dma-buf.h with a C compiler.
        assert_eq!(DMA_BUF_IOCTL_IMPORT_SYNC_FILE, 0x4008_6203);
        assert_eq!(DMA_BUF_IOCTL_EXPORT_SYNC_FILE, 0xc008_6202);
        assert_eq!(
            DMA_BUF_IOCTL_IMPORT_SYNC_FILE as Request as u32,
            0x4008_6203
        );
        assert_eq!(
            DMA_BUF_IOCTL_EXPORT_SYNC_FILE as Request as u32,
            0xc008_6202
        );
    }

    #[test]
    fn access_flags_match_the_kernel() {
        assert_eq!(SyncAccess::Read.flags(), 1);
        assert_eq!(SyncAccess::Write.flags(), 2);
        assert_eq!(SyncAccess::ReadWrite.flags(), 3);
    }

    #[test]
    fn the_structs_have_the_kernel_layout() {
        assert_eq!(size_of::<ImportSyncFile>(), 8);
        assert_eq!(align_of::<ImportSyncFile>(), 4);
        assert_eq!(offset_of!(ImportSyncFile, flags), 0);
        assert_eq!(offset_of!(ImportSyncFile, fd), 4);
        assert_eq!(size_of::<ExportSyncFile>(), 8);
        assert_eq!(align_of::<ExportSyncFile>(), 4);
        assert_eq!(offset_of!(ExportSyncFile, flags), 0);
        assert_eq!(offset_of!(ExportSyncFile, fd), 4);
    }

    #[test]
    fn an_ioctl_on_a_regular_file_is_an_error_not_a_descriptor() {
        let path = std::env::temp_dir().join(format!(
            "composition-fd-dma-buf-plain-{}",
            std::process::id()
        ));
        std::fs::write(&path, b"").unwrap();
        let file = std::fs::File::open(&path).unwrap();
        let other = std::fs::File::open(&path).unwrap();
        assert!(export_sync_file(file.as_fd(), SyncAccess::ReadWrite).is_err());
        assert!(import_sync_file(file.as_fd(), other.as_fd(), SyncAccess::Write).is_err());
        drop((file, other));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn an_ioctl_on_a_pipe_is_enotty_unchanged() {
        let (a, b) = UnixStream::pair().unwrap();
        let err = export_sync_file(a.as_fd(), SyncAccess::Read).expect_err("not a dma-buf");
        assert_eq!(err.raw_os_error(), Some(25), "ENOTTY");
        let err =
            import_sync_file(a.as_fd(), b.as_fd(), SyncAccess::Write).expect_err("not a dma-buf");
        assert_eq!(err.raw_os_error(), Some(25), "ENOTTY");
    }
}
