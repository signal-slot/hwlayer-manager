//! CPU access to a dma-buf: a shared, read-write `mmap` of the buffer
//! ([`DmaBufMapping`]) whose bytes can only be reached inside a
//! `DMA_BUF_IOCTL_SYNC` bracket ([`DmaBufAccess`]), as
//! `docs/precomposition-design.md` section 6.2 needs for a blender that
//! reads and writes a DMA-BUF with the CPU.
//!
//! The kernel's rules (`include/uapi/linux/dma-buf.h` and
//! `Documentation/driver-api/dma-buf.rst`, "CPU Access to DMA Buffer
//! Objects"):
//!
//! - `mmap` of the dma-buf descriptor maps the buffer; the offset is 0 and
//!   the length at most the buffer's size (the exporter refuses a larger
//!   mapping, `EINVAL`).
//! - Every CPU access through that mapping is bracketed by
//!   `DMA_BUF_IOCTL_SYNC` with `DMA_BUF_SYNC_START` and then
//!   `DMA_BUF_SYNC_END`, both with the same `DMA_BUF_SYNC_READ`,
//!   `DMA_BUF_SYNC_WRITE` or `DMA_BUF_SYNC_RW` access. `SYNC_START` waits
//!   for the fences on the buffer that the access must wait for and lets
//!   the exporter make the CPU's view coherent (cache invalidation);
//!   `SYNC_END` lets it flush the CPU's writes. The ioctl "may return
//!   -EAGAIN or -EINTR, in which case it must be restarted"; this module
//!   restarts on both.
//!
//! The type enforces the bracket: [`DmaBufMapping::begin`] issues
//! `SYNC_START` and returns a guard, the guard's `Drop` (or
//! [`DmaBufAccess::end`], which reports the error) issues `SYNC_END`, and
//! the bytes are reachable only through the guard, as `&[u8]` (any access)
//! or `&mut [u8]` (an access that includes write). `begin` takes the
//! mapping by `&mut`, so at most one guard and one slice exist per mapping
//! at a time.
//!
//! What the type cannot enforce, and the caller is trusted with: a
//! `MAP_SHARED` mapping is memory other parties can reach too, another
//! mapping of the same buffer (in this process or another) or a device.
//! The slices are sound only while nobody else writes the bytes during the
//! bracket. The `SYNC_START` fence wait covers the devices that follow
//! implicit sync; a second CPU mapping, or a device whose work was not
//! fenced on the buffer, is the caller's to keep away for the length of a
//! bracket. This is the same contract every safe wrapper of a shared
//! mapping rests on.
//!
//! The mapping keeps its own duplicate of the descriptor (`F_DUPFD_CLOEXEC`
//! through [`BorrowedFd::try_clone_to_owned`]) for the sync ioctls, so it
//! does not borrow the caller's descriptor; it unmaps on drop.
//!
//! A descriptor that maps but is not a dma-buf (a regular file) gives a
//! mapping whose `begin` fails with `ENOTTY`: no bytes are ever handed out
//! without a successful `SYNC_START`.
//!
//! Host-tested: the request number, flag values and struct layout against
//! the uapi header, the length refusals and the error paths. The round trip
//! on a real dma-buf (a vgem dumb buffer) is an `#[ignore]`d test in
//! `tests/dma_buf_map.rs`.

use crate::dma_buf::SyncAccess;
use std::ffi::{c_int, c_void};
use std::fmt;
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};
use std::ptr::NonNull;

/// `struct dma_buf_sync { __u64 flags; }`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct DmaBufSync {
    flags: u64,
}

/// `DMA_BUF_SYNC_START` (`0 << 2`).
pub const DMA_BUF_SYNC_START: u64 = 0;
/// `DMA_BUF_SYNC_END` (`1 << 2`).
pub const DMA_BUF_SYNC_END: u64 = 1 << 2;

/// The `_IOC` encoding of the generic Linux ioctl layout (x86, arm, arm64,
/// riscv; not alpha, mips, powerpc or sparc, whose direction bits differ).
const fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> u32 {
    (dir << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | nr as u32
}
const IOC_WRITE: u32 = 1;
const DMA_BUF_BASE: u8 = b'b';

/// `_IOW('b', 0, struct dma_buf_sync)` = `0x40086200`.
pub const DMA_BUF_IOCTL_SYNC: u32 = ioc(
    IOC_WRITE,
    DMA_BUF_BASE,
    0,
    std::mem::size_of::<DmaBufSync>(),
);

const PROT_READ: c_int = 0x1;
const PROT_WRITE: c_int = 0x2;
const MAP_SHARED: c_int = 0x01;
/// `MAP_FAILED`, `(void *) -1`.
const MAP_FAILED: *mut c_void = !0usize as *mut c_void;

/// The request parameter type of the C library's `ioctl`: `unsigned long`
/// in glibc, `int` in musl.
#[cfg(not(target_env = "musl"))]
type Request = std::ffi::c_ulong;
#[cfg(target_env = "musl")]
type Request = c_int;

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
    /// `off_t` (as in `panthor`; the offset here is always 0).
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

/// The checks on a requested mapping length, before any system call: 0 is
/// refused (`mmap` fails with `EINVAL`, and an empty bracket has no use),
/// and so is a length over `isize::MAX`, which no slice can cover.
pub fn check_len(len: usize) -> io::Result<()> {
    if len == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a dma-buf mapping of length 0",
        ));
    }
    if len > isize::MAX as usize {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("a dma-buf mapping of {len} bytes is over isize::MAX"),
        ));
    }
    Ok(())
}

/// Issues `DMA_BUF_IOCTL_SYNC` with `flags` on `fd`, restarting on
/// `EINTR`/`EAGAIN` as the uapi header asks. Every other errno comes back
/// unchanged (`ENOTTY` for a descriptor that is not a dma-buf, `EINVAL` for
/// flags the kernel refuses).
fn sync(fd: BorrowedFd<'_>, flags: u64) -> io::Result<()> {
    let arg = DmaBufSync { flags };
    loop {
        // SAFETY: `fd` is borrowed, so open for the whole call. The request
        // is _IOW of `DmaBufSync`, a `#[repr(C)]` struct matching the
        // kernel's 8-byte `struct dma_buf_sync` (checked in the tests); the
        // kernel only reads that many bytes from the pointer, which points
        // to `arg`, a live local.
        let ret = unsafe {
            ioctl(
                fd.as_raw_fd(),
                DMA_BUF_IOCTL_SYNC as Request,
                &arg as *const DmaBufSync,
            )
        };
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

/// A shared, read-write CPU mapping of a whole dma-buf (or its first
/// `len` bytes), unmapped on drop. Its bytes are reachable only through
/// [`DmaBufMapping::begin`].
pub struct DmaBufMapping {
    fd: OwnedFd,
    ptr: NonNull<u8>,
    len: usize,
}

// SAFETY: the mapping is process-wide memory owned by this value (the
// pointer is not tied to the creating thread), and `OwnedFd` is `Send`.
// Moving the value moves the right to unmap it with it.
unsafe impl Send for DmaBufMapping {}
// SAFETY: a shared reference reaches no bytes: every access to the
// mapping goes through `begin`, which takes `&mut self`. The methods on
// `&self` only read the length and the descriptor.
unsafe impl Sync for DmaBufMapping {}

impl fmt::Debug for DmaBufMapping {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DmaBufMapping")
            .field("fd", &self.fd.as_raw_fd())
            .field("len", &self.len)
            .finish_non_exhaustive()
    }
}

impl DmaBufMapping {
    /// Maps the first `len` bytes of the dma-buf `fd` with
    /// `PROT_READ | PROT_WRITE` and `MAP_SHARED` at offset 0. `fd` is
    /// duplicated, not consumed; it must have been opened read-write (for
    /// a PRIME export, `DRM_RDWR`), else `mmap` fails with `EACCES`.
    ///
    /// `len` 0 or over `isize::MAX` is refused with `InvalidInput` before
    /// any system call ([`check_len`]); a length over the buffer's size is
    /// the exporter's `EINVAL`. The `mmap` errno comes back unchanged.
    pub fn new(fd: BorrowedFd<'_>, len: usize) -> io::Result<DmaBufMapping> {
        check_len(len)?;
        let fd = fd.try_clone_to_owned()?;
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
                0,
            )
        };
        if ptr == MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        let Some(ptr) = NonNull::new(ptr.cast::<u8>()) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "mmap returned null",
            ));
        };
        Ok(DmaBufMapping { fd, ptr, len })
    }

    /// The mapped length in bytes, as given to [`DmaBufMapping::new`].
    pub fn len(&self) -> usize {
        self.len
    }

    /// Always `false`: a mapping of length 0 is refused.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The mapping's own duplicate of the dma-buf descriptor, for example
    /// for [`crate::dma_buf::export_sync_file`].
    pub fn fd(&self) -> BorrowedFd<'_> {
        self.fd.as_fd()
    }

    /// Starts a CPU access (`DMA_BUF_IOCTL_SYNC`, `SYNC_START | access`):
    /// waits for the fences the access must wait for and lets the exporter
    /// make the mapping coherent for the CPU. The returned guard issues
    /// `SYNC_END` with the same access when it is dropped or ended.
    ///
    /// On an error no guard exists and no `SYNC_END` is owed: `ENOTTY` when
    /// the descriptor is not a dma-buf; other errnos unchanged.
    pub fn begin(&mut self, access: SyncAccess) -> io::Result<DmaBufAccess<'_>> {
        sync(
            self.fd.as_fd(),
            DMA_BUF_SYNC_START | u64::from(access.flags()),
        )?;
        Ok(DmaBufAccess {
            mapping: self,
            access,
            ended: false,
        })
    }
}

impl Drop for DmaBufMapping {
    fn drop(&mut self) {
        // SAFETY: `ptr`/`len` are exactly what `mmap` returned, unmapped
        // once, here. Every slice into the mapping borrows a guard that
        // borrows `self` mutably, so none outlives this call.
        let _ = unsafe { munmap(self.ptr.as_ptr().cast::<c_void>(), self.len) };
    }
}

/// One CPU access to a [`DmaBufMapping`], between `SYNC_START` and
/// `SYNC_END`. Dropping it issues `SYNC_END` (an error there is ignored;
/// [`DmaBufAccess::end`] reports it).
pub struct DmaBufAccess<'a> {
    mapping: &'a mut DmaBufMapping,
    access: SyncAccess,
    ended: bool,
}

impl fmt::Debug for DmaBufAccess<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DmaBufAccess")
            .field("mapping", &self.mapping)
            .field("access", &self.access)
            .finish()
    }
}

impl DmaBufAccess<'_> {
    /// The access this bracket was started with.
    pub fn access(&self) -> SyncAccess {
        self.access
    }

    /// The mapped bytes. Available for every access; after a
    /// [`SyncAccess::Write`]-only start the exporter need not have made
    /// them coherent for reading, so read under [`SyncAccess::Read`] or
    /// [`SyncAccess::ReadWrite`].
    pub fn as_slice(&self) -> &[u8] {
        // SAFETY: `ptr` is non-null and valid for `len` bytes (a live
        // PROT_READ mapping owned by `mapping`, which this guard borrows
        // mutably, so it is neither unmapped nor reached by another guard
        // or slice from this process meanwhile); `len` is at most
        // isize::MAX (`check_len`); u8 has no alignment or validity
        // requirement. Writes by other mappings or devices during the
        // bracket are excluded by the caller (module documentation).
        unsafe { std::slice::from_raw_parts(self.mapping.ptr.as_ptr(), self.mapping.len) }
    }

    /// The mapped bytes for writing, `None` when the bracket was started
    /// with [`SyncAccess::Read`] (`SYNC_END` would then not flush the CPU's
    /// writes).
    pub fn as_mut_slice(&mut self) -> Option<&mut [u8]> {
        if self.access == SyncAccess::Read {
            return None;
        }
        // SAFETY: as in `as_slice`, and the mapping is PROT_WRITE; the
        // returned slice borrows `self` mutably, so it is the only
        // reference into the mapping from this process while it lives.
        Some(unsafe { std::slice::from_raw_parts_mut(self.mapping.ptr.as_ptr(), self.mapping.len) })
    }

    /// Ends the access (`SYNC_END | access`) and reports its error, which
    /// `Drop` would ignore. `SYNC_END` is issued once either way.
    pub fn end(mut self) -> io::Result<()> {
        self.ended = true;
        self.sync_end()
    }

    fn sync_end(&self) -> io::Result<()> {
        sync(
            self.mapping.fd.as_fd(),
            DMA_BUF_SYNC_END | u64::from(self.access.flags()),
        )
    }
}

impl Drop for DmaBufAccess<'_> {
    fn drop(&mut self) {
        if !self.ended {
            let _ = self.sync_end();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{File, OpenOptions};
    use std::mem::{align_of, offset_of, size_of};
    use std::os::unix::net::UnixStream;
    use std::path::PathBuf;

    #[test]
    fn the_request_number_matches_the_kernel() {
        // _IOW('b', 0, struct dma_buf_sync) of include/uapi/linux/dma-buf.h:
        // (1 << 30) | (8 << 16) | ('b' << 8) | 0.
        assert_eq!(DMA_BUF_IOCTL_SYNC, 0x4008_6200);
        assert_eq!(DMA_BUF_IOCTL_SYNC as Request as u32, 0x4008_6200);
    }

    #[test]
    fn the_flags_match_the_kernel() {
        assert_eq!(DMA_BUF_SYNC_START, 0);
        assert_eq!(DMA_BUF_SYNC_END, 4);
        // DMA_BUF_SYNC_VALID_FLAGS_MASK = DMA_BUF_SYNC_RW | DMA_BUF_SYNC_END.
        let mask = u64::from(SyncAccess::ReadWrite.flags()) | DMA_BUF_SYNC_END;
        assert_eq!(mask, 7);
        for access in [SyncAccess::Read, SyncAccess::Write, SyncAccess::ReadWrite] {
            for edge in [DMA_BUF_SYNC_START, DMA_BUF_SYNC_END] {
                let flags = edge | u64::from(access.flags());
                assert_eq!(flags & !mask, 0, "only valid bits");
                assert_ne!(flags & 3, 0, "an access is always set");
            }
        }
    }

    #[test]
    fn the_struct_has_the_kernel_layout() {
        assert_eq!(size_of::<DmaBufSync>(), 8);
        assert_eq!(align_of::<DmaBufSync>(), align_of::<u64>());
        assert_eq!(offset_of!(DmaBufSync, flags), 0);
    }

    #[test]
    fn length_zero_and_overflow_are_refused_before_any_call() {
        assert_eq!(
            check_len(0).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(
            check_len(isize::MAX as usize + 1).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(
            check_len(usize::MAX).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        check_len(1).unwrap();
        check_len(isize::MAX as usize).unwrap();

        // The same through `new`, on a descriptor that could not be mapped
        // at all: the refusal comes first.
        let (a, _b) = UnixStream::pair().unwrap();
        for len in [0, isize::MAX as usize + 1, usize::MAX] {
            let err = DmaBufMapping::new(a.as_fd(), len).expect_err("refused");
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "len {len}");
        }
    }

    #[test]
    fn a_socket_cannot_be_mapped_and_the_errno_is_unchanged() {
        let (a, _b) = UnixStream::pair().unwrap();
        let err = DmaBufMapping::new(a.as_fd(), 4096).expect_err("no mmap on a socket");
        assert_eq!(err.raw_os_error(), Some(19), "ENODEV");
    }

    /// A 4096-byte scratch file, removed by the caller.
    fn scratch_file(tag: &str) -> (PathBuf, File) {
        let path = std::env::temp_dir().join(format!(
            "composition-fd-dma-buf-map-{tag}-{}",
            std::process::id()
        ));
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
            .unwrap();
        file.set_len(4096).unwrap();
        (path, file)
    }

    #[test]
    fn a_regular_file_maps_but_never_hands_out_bytes() {
        let (path, file) = scratch_file("plain");
        let mut map = DmaBufMapping::new(file.as_fd(), 4096).expect("a file maps");
        assert_eq!(map.len(), 4096);
        assert!(!map.is_empty());
        assert_ne!(map.fd().as_raw_fd(), file.as_raw_fd(), "own duplicate");
        for access in [SyncAccess::Read, SyncAccess::Write, SyncAccess::ReadWrite] {
            let err = map.begin(access).expect_err("not a dma-buf");
            assert_eq!(err.raw_os_error(), Some(25), "ENOTTY");
        }
        // The mapping outlives the caller's descriptor and unmaps on drop.
        drop(file);
        assert!(map.begin(SyncAccess::Read).is_err());
        drop(map);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_read_only_descriptor_cannot_be_mapped_for_writing() {
        let (path, file) = scratch_file("ro");
        drop(file);
        let ro = File::open(&path).unwrap();
        let err = DmaBufMapping::new(ro.as_fd(), 4096).expect_err("PROT_WRITE on O_RDONLY");
        assert_eq!(err.raw_os_error(), Some(13), "EACCES");
        std::fs::remove_file(&path).unwrap();
    }
}
