//! CPU access to the memory of a DMA-BUF, for the software blend of
//! `composition-drm` (`docs/precomposition-design.md`).
//!
//! A [`Mapping`] holds a DMA-BUF mapped into the process. The memory belongs
//! to others as well: another process, a GPU or a camera may write to it at
//! any time, whatever this process does. So no reference to it is ever
//! given out. [`Reading`] and [`Writing`] copy bytes from and to it, and what
//! a careless producer changes meanwhile shows in the bytes copied, not in
//! memory that Rust believes to be constant.
//!
//! Both bracket the access with `DMA_BUF_IOCTL_SYNC`, which keeps the CPU's
//! caches and the devices' view of the memory in step, and first wait, for a
//! limited time, for the work the devices have queued on the buffer (its
//! implicit fences).
//!
//! # Unsafe code
//!
//! Exempt from `#![forbid(unsafe_code)]` with `composition-ffi` and
//! `composition-fd` (`CONTRIBUTING.md`), so that `composition-drm` need not
//! be. The `unsafe` code, all of it here:
//!
//! - one `mmap` in `Mapping::new` and one `munmap` in its `Drop`;
//! - the `DMA_BUF_IOCTL_SYNC` call in `sync` and the construction of its
//!   argument;
//! - one `copy_nonoverlapping` out of the mapping and one into it, after a
//!   check of the range;
//! - `Send` and `Sync` for [`Mapping`], which its pointer takes away.

#![cfg(target_os = "linux")]
#![allow(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::ptr::NonNull;
use std::time::Duration;

use rustix::event::{poll, PollFd, PollFlags, Timespec};
use rustix::fs::{fstatfs, seek, SeekFrom};
use rustix::io::Errno;
use rustix::ioctl::{ioctl, opcode, Setter};
use rustix::mm::{mmap, munmap, MapFlags, ProtFlags};

/// `DMA_BUF_MAGIC` of `linux/magic.h`: the file system type of a DMA-BUF.
const DMA_BUF_MAGIC: u32 = 0x444d_4142;

// `linux/dma-buf.h`.
const SYNC_READ: u64 = 1;
const SYNC_WRITE: u64 = 2;
const SYNC_RW: u64 = SYNC_READ | SYNC_WRITE;
const SYNC_END: u64 = 4;

/// A DMA-BUF mapped for the CPU.
///
/// It keeps its own descriptor, and with it the memory, until it is dropped.
#[derive(Debug)]
pub struct Mapping {
    buffer: OwnedFd,
    start: NonNull<u8>,
    len: usize,
    writable: bool,
}

// SAFETY: the mapping belongs to the process, not to a thread, and nothing
// but `munmap` in `Drop` ends it.
unsafe impl Send for Mapping {}
// SAFETY: through a shared `Mapping` the memory is only read, by copies.
unsafe impl Sync for Mapping {}

impl Mapping {
    /// Maps all of the DMA-BUF `buffer`, whose descriptor is duplicated.
    ///
    /// It can be written to if the descriptor is open for writing and the
    /// driver behind it agrees ([`Mapping::writable`]).
    ///
    /// # Errors
    ///
    /// [`io::ErrorKind::InvalidInput`] if `buffer` is not a DMA-BUF. The size
    /// of other files can change under a mapping, which ends the process at
    /// the next access; that of a DMA-BUF cannot. Otherwise the kernel's
    /// error, for example for a driver whose buffers the CPU cannot map.
    pub fn new(buffer: BorrowedFd<'_>) -> io::Result<Self> {
        // The type of the field differs between architectures.
        if fstatfs(buffer)?.f_type as u32 != DMA_BUF_MAGIC {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a DMA-BUF"));
        }
        let buffer = buffer.try_clone_to_owned()?;
        // The only seek a DMA-BUF knows, and it moves nothing.
        let len = usize::try_from(seek(&buffer, SeekFrom::End(0))?)
            .map_err(|_| io::Error::from(Errno::OVERFLOW))?;
        let map = |access| {
            // SAFETY: a null hint without `MAP_FIXED` makes the kernel choose
            // free addresses, so no existing memory is affected.
            unsafe {
                mmap(
                    std::ptr::null_mut(),
                    len,
                    access,
                    MapFlags::SHARED,
                    &buffer,
                    0,
                )
            }
        };
        let (start, writable) = match map(ProtFlags::READ | ProtFlags::WRITE) {
            Ok(start) => (start, true),
            Err(_) => (map(ProtFlags::READ)?, false),
        };
        let start = NonNull::new(start.cast()).ok_or(io::Error::from(Errno::FAULT))?;
        Ok(Self {
            buffer,
            start,
            len,
            writable,
        })
    }

    /// Size of the buffer in bytes.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the buffer has no bytes. The kernel makes no such DMA-BUF.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Whether [`Mapping::write`] is possible.
    pub fn writable(&self) -> bool {
        self.writable
    }

    /// Begins to read, once the devices have finished writing.
    ///
    /// # Errors
    ///
    /// [`io::ErrorKind::TimedOut`] if they have not within `patience`.
    pub fn read(&self, patience: Duration) -> io::Result<Reading<'_>> {
        Ok(Reading(Access::begin(self, SYNC_READ, patience)?))
    }

    /// Begins to read and write, once the devices have finished reading and
    /// writing.
    ///
    /// # Errors
    ///
    /// [`io::ErrorKind::TimedOut`] if they have not within `patience`, and
    /// [`io::ErrorKind::PermissionDenied`] if the mapping is not
    /// [writable](Mapping::writable).
    pub fn write(&mut self, patience: Duration) -> io::Result<Writing<'_>> {
        if !self.writable {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(Writing(Access::begin(self, SYNC_RW, patience)?))
    }

    /// Panics unless `len` bytes from `at` are inside the buffer.
    fn check(&self, at: usize, len: usize) {
        assert!(
            at <= self.len && len <= self.len - at,
            "{len} bytes at {at} of a DMA-BUF of {}",
            self.len
        );
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: `new` mapped exactly this range and nothing else unmaps it.
        // Every access borrows `self`, so none is left.
        let _ = unsafe { munmap(self.start.as_ptr().cast(), self.len) };
    }
}

/// The time between `DMA_BUF_SYNC_START` and `DMA_BUF_SYNC_END`.
#[derive(Debug)]
struct Access<'a> {
    mapping: &'a Mapping,
    direction: u64,
    ended: bool,
}

impl<'a> Access<'a> {
    fn begin(mapping: &'a Mapping, direction: u64, patience: Duration) -> io::Result<Self> {
        // `DMA_BUF_SYNC_START` waits for the fences too, but without a limit:
        // a producer whose work never ends would stop the caller for good.
        wait(mapping.buffer.as_fd(), direction, patience)?;
        sync(mapping.buffer.as_fd(), direction)?;
        Ok(Self {
            mapping,
            direction,
            ended: false,
        })
    }

    fn end(mut self) -> io::Result<()> {
        self.ended = true;
        Ok(sync(
            self.mapping.buffer.as_fd(),
            self.direction | SYNC_END,
        )?)
    }

    fn copy_out(&self, at: usize, to: &mut [u8]) {
        self.mapping.check(at, to.len());
        // SAFETY: the range was checked and stays mapped while `mapping` is
        // borrowed. `to` is a Rust slice, which cannot be part of the
        // mapping, since no reference to that is ever made. Others may write
        // to the memory meanwhile; any bytes are valid `u8`s.
        unsafe {
            let from = self.mapping.start.as_ptr().add(at);
            std::ptr::copy_nonoverlapping(from, to.as_mut_ptr(), to.len());
        }
    }
}

impl Drop for Access<'_> {
    fn drop(&mut self) {
        if !self.ended {
            let _ = sync(self.mapping.buffer.as_fd(), self.direction | SYNC_END);
        }
    }
}

/// Reads a [`Mapping`]. Dropping it ends the access like
/// [`Reading::finish`], but hides an error.
#[derive(Debug)]
pub struct Reading<'a>(Access<'a>);

impl Reading<'_> {
    /// Size of the buffer in bytes.
    pub fn len(&self) -> usize {
        self.0.mapping.len
    }

    /// Whether the buffer has no bytes.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Fills `to` with the bytes from `at` on.
    ///
    /// # Panics
    ///
    /// If they are not all inside the buffer.
    pub fn copy_out(&self, at: usize, to: &mut [u8]) {
        self.0.copy_out(at, to);
    }

    /// Ends the access.
    pub fn finish(self) -> io::Result<()> {
        self.0.end()
    }
}

/// Reads and writes a [`Mapping`]. Dropping it ends the access like
/// [`Writing::finish`], but hides an error.
#[derive(Debug)]
pub struct Writing<'a>(Access<'a>);

impl Writing<'_> {
    /// Size of the buffer in bytes.
    pub fn len(&self) -> usize {
        self.0.mapping.len
    }

    /// Whether the buffer has no bytes.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Fills `to` with the bytes from `at` on.
    ///
    /// # Panics
    ///
    /// If they are not all inside the buffer.
    pub fn copy_out(&self, at: usize, to: &mut [u8]) {
        self.0.copy_out(at, to);
    }

    /// Writes `from` to the bytes from `at` on.
    ///
    /// # Panics
    ///
    /// If they are not all inside the buffer.
    pub fn copy_in(&mut self, at: usize, from: &[u8]) {
        let mapping = self.0.mapping;
        mapping.check(at, from.len());
        // SAFETY: as in `Access::copy_out`, and the mapping is writable: only
        // `Mapping::write` makes a `Writing`, after checking that. It took
        // the `Mapping` exclusively, so no other copy through it is under
        // way.
        unsafe {
            let to = mapping.start.as_ptr().add(at);
            std::ptr::copy_nonoverlapping(from.as_ptr(), to, from.len());
        }
    }

    /// Ends the access. After it the devices see what was written.
    pub fn finish(self) -> io::Result<()> {
        self.0.end()
    }
}

/// Waits until the fences that an access in `direction` conflicts with have
/// signalled: those of writers for reading, all of them for writing.
fn wait(buffer: BorrowedFd<'_>, direction: u64, patience: Duration) -> io::Result<()> {
    let flags = if direction == SYNC_READ {
        PollFlags::IN
    } else {
        PollFlags::OUT
    };
    let deadline = std::time::Instant::now() + patience;
    loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        let left = Timespec::try_from(left).map_err(|_| io::ErrorKind::InvalidInput)?;
        let mut polled = [PollFd::from_borrowed_fd(buffer, flags)];
        match poll(&mut polled, Some(&left)) {
            Ok(0) => return Err(io::ErrorKind::TimedOut.into()),
            Ok(_) if polled[0].revents().contains(flags) => return Ok(()),
            Ok(_) => return Err(Errno::IO.into()),
            Err(Errno::INTR) => {}
            Err(error) => return Err(error.into()),
        }
    }
}

/// `DMA_BUF_IOCTL_SYNC`, repeated as `linux/dma-buf.h` asks.
fn sync(buffer: BorrowedFd<'_>, flags: u64) -> rustix::io::Result<()> {
    /// `_IOW('b', 0, struct dma_buf_sync)`, a structure of one `__u64`.
    const SYNC: rustix::ioctl::Opcode = opcode::write::<u64>(b'b', 0);
    loop {
        // SAFETY: the kernel reads a `u64` for this request, which is what
        // the opcode says and `Setter` passes, and writes nothing.
        let result = unsafe { ioctl(buffer, Setter::<SYNC, u64>::new(flags)) };
        match result {
            Err(Errno::INTR | Errno::AGAIN) => {}
            other => return other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::fs::{memfd_create, MemfdFlags};

    /// The rest needs a real DMA-BUF: `composition-drm/tests/vkms_dmabuf.rs`.
    #[test]
    fn only_a_dma_buf_is_mapped() {
        let memory = memfd_create("not-a-dma-buf", MemfdFlags::CLOEXEC).unwrap();
        rustix::fs::ftruncate(&memory, 4096).unwrap();
        let error = Mapping::new(memory.as_fd()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn the_request_is_that_of_the_kernel_header() {
        assert_eq!(opcode::write::<u64>(b'b', 0) as u32, 0x4008_6200);
    }

    #[test]
    fn a_mapping_can_move_between_threads() {
        fn both<T: Send + Sync>() {}
        both::<Mapping>();
    }
}
