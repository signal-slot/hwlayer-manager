//! Ownership of the descriptor the kernel installs for a DRM
//! `OUT_FENCE_PTR` request (`docs/fences/out-fence-request.md`, option (d)).
//!
//! `OUT_FENCE_PTR` takes the address of an `s32` in the caller's memory.
//! The kernel writes `-1` there when it parses the property, then, if the
//! atomic ioctl succeeds, the number of a new `sync_file` descriptor that it
//! has installed in the calling process (`O_CLOEXEC`). If the ioctl fails it
//! installs nothing and writes `-1` back (`drm_atomic_uapi.c`, read from
//! source in the note above). That number can only be turned into an
//! [`OwnedFd`] with [`FromRawFd::from_raw_fd`], which is `unsafe`; neither
//! `drm` nor `rustix` has a safe function for it, and safe Rust cannot close
//! a descriptor known only by number. Without ownership every successful
//! commit would leak one descriptor.
//!
//! This crate holds that `unsafe` call so that `composition-drm` stays
//! `#![forbid(unsafe_code)]`. It has no dependencies (std only). The cell
//! the kernel writes to is private to [`OutFenceSlot`]; safe code can only
//! read its address, so the only writer of a value other than `-1` is the
//! kernel, through the pointer handed over in an atomic request.
//!
//! On Linux it also holds the [`sw_sync`] module, a kernel `sw_sync`
//! timeline that in-fence tests (`tools/drm-harness`) use as a fence source
//! they control, so that they need no `unsafe` of their own, and the
//! [`vgem`] module, the same for kernels without `CONFIG_SW_SYNC`: a fence
//! attached to a `vgem` buffer and signalled on demand, exported as a
//! `sync_file` through [`dma_buf`]. The [`panthor`] module is a real GPU
//! producer for boards with neither: a Mali CSF job that waits on a 64-bit
//! value this crate owns, its fence exported as a `sync_file`
//! (`docs/fences/panthor-producer-nanopc-t6-2026-12-15.md`, sections 5-6).
//! The [`v3d`] module is the same for the Raspberry Pi 4 and 5: a v3d
//! `SUBMIT_CL` job whose render control list holds until this crate rewrites
//! one word of it, its fence exported as a `sync_file`
//! (`docs/fences/v3d-producer-design.md`, sections 4 and 9.1).
//! The [`kbase`] module is a fence source for the Arm vendor driver `kbase`
//! (OK3572-C): a KCPU queue's `FENCE_SIGNAL` held behind a `FENCE_WAIT` on a
//! fence the caller controls, a kernel `dma_fence` and not a GPU job fence
//! (`docs/fences/kbase-kcpu-fence-design.md`).
//! The [`pvr`] module is a fence source for the TI `pvrsrvkm` driver (Verdin
//! AM62P): a software counting timeline, a CPU-signalled fence and not a GPU
//! job fence (`docs/fences/vendor-gpu-fence-sources-design.md`, section 3).
//! The [`galcore`] module is a fence source for the Vivante `galcore` driver
//! (Armadillo-X2 NXP 6.4.11, STM32MP257F-DK ST 6.4.21): a user signal
//! wrapped in a native fence, a CPU-signalled fence and not a GPU job fence
//! (same note, sections 4 and 5).
//! The [`dma_buf_map`] module is CPU access to a dma-buf for the
//! pre-composition blender (`docs/precomposition-design.md`, section 6.2):
//! a shared mapping whose bytes are reachable only inside a
//! `DMA_BUF_IOCTL_SYNC` start/end bracket.
//!
//! Exempt from `#![forbid(unsafe_code)]` (with `composition-ffi`, see
//! `CONTRIBUTING.md`). The `unsafe` code, all of it here:
//!
//! - [`OutFenceSlot::take_after_ok_commit`]: one `from_raw_fd` adopting the
//!   descriptor the kernel installs for `OUT_FENCE_PTR`;
//! - `sw_sync` (Linux only): an `extern "C"` declaration of the C library's
//!   `ioctl`, two `ioctl` calls (`SW_SYNC_IOC_CREATE_FENCE`,
//!   `SW_SYNC_IOC_INC`) and one `from_raw_fd` adopting the `sync_file`
//!   descriptor `SW_SYNC_IOC_CREATE_FENCE` installs; its test module adds a
//!   `poll` declaration and call for the ignored kernel round trip;
//! - `dma_buf` (Linux only): the same `ioctl` declaration, one call each for
//!   `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` and `DMA_BUF_IOCTL_EXPORT_SYNC_FILE`,
//!   and one `from_raw_fd` adopting the `sync_file` descriptor the export
//!   installs;
//! - `dma_buf_map` (Linux only): its own `ioctl`, `mmap` (glibc's `mmap64`
//!   on 32-bit targets) and `munmap` declarations; one call site in `sync`
//!   for `DMA_BUF_IOCTL_SYNC` (`SYNC_START` and `SYNC_END`); one `mmap` and
//!   one `munmap` call for the CPU mapping of a dma-buf
//!   (`docs/precomposition-design.md` section 6.2); one `from_raw_parts`
//!   and one `from_raw_parts_mut` that hand out the mapped bytes only
//!   inside a `SYNC_START`/`SYNC_END` bracket; and an `unsafe impl` each of
//!   `Send` and `Sync` for the mapping;
//! - `sync_file` (Linux only): the same `ioctl` declaration and one call
//!   site for `SYNC_IOC_FILE_INFO`, used for the count and again for the
//!   fence array (a `Vec` this crate owns);
//! - `vgem` (Linux only): the same `ioctl` declaration, one call site in
//!   `drm_ioctl` shared by `DRM_IOCTL_VERSION`, `DRM_IOCTL_MODE_CREATE_DUMB`,
//!   `DRM_IOCTL_VGEM_FENCE_ATTACH`, `DRM_IOCTL_VGEM_FENCE_SIGNAL`,
//!   `DRM_IOCTL_PRIME_HANDLE_TO_FD` and `DRM_IOCTL_GEM_CLOSE`, the private
//!   `unsafe trait DrmArg` and its six `unsafe impl`s that tie each
//!   argument struct to its request, and one `from_raw_fd` adopting the
//!   dma-buf descriptor `DRM_IOCTL_PRIME_HANDLE_TO_FD` installs; its test
//!   module adds a `poll` declaration and call for the ignored kernel round
//!   trip;
//! - `panthor` (Linux only): its own `ioctl` declaration and `extern "C"`
//!   declarations of `mmap` (glibc's `mmap64` on 32-bit targets) and
//!   `munmap`; one call site in `drm_ioctl` shared by `DRM_IOCTL_GET_CAP`,
//!   `DRM_IOCTL_GEM_CLOSE`, `DRM_IOCTL_SYNCOBJ_CREATE`,
//!   `DRM_IOCTL_SYNCOBJ_DESTROY`, `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD` and the
//!   panthor `DEV_QUERY`, `VM_CREATE`, `VM_DESTROY`, `VM_BIND`, `BO_CREATE`,
//!   `BO_MMAP_OFFSET`, `GROUP_CREATE`, `GROUP_DESTROY`, `GROUP_SUBMIT` and
//!   `GROUP_GET_STATE`; the private `unsafe trait DrmArg` and its fifteen
//!   `unsafe impl`s that tie each argument struct to its request (four of
//!   them carry user pointers, built only from live locals); one `mmap` and
//!   one `munmap` call for the one-page buffer; one volatile read and one
//!   volatile write site in that mapping (the wait value, the status word,
//!   the command streams); and one `from_raw_fd` adopting the `sync_file`
//!   descriptor `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD` installs. It reuses
//!   `vgem::driver_name` for `DRM_IOCTL_VERSION`. Its test module adds a
//!   `poll` declaration and call for the ignored kernel round trip.
//! - `v3d` (Linux only): its own `ioctl`, `mmap` (glibc's `mmap64` on
//!   32-bit targets) and `munmap` declarations; one call site in
//!   `drm_ioctl` shared by `DRM_IOCTL_GEM_CLOSE`, `DRM_IOCTL_SYNCOBJ_CREATE`,
//!   `DRM_IOCTL_SYNCOBJ_DESTROY`, `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD` and the
//!   v3d `SUBMIT_CL`, `CREATE_BO`, `MMAP_BO`, `GET_PARAM` and
//!   `GET_BO_OFFSET`; the private `unsafe trait DrmArg` and its nine
//!   `unsafe impl`s that tie each argument struct to its request (one of
//!   them, `SUBMIT_CL`, carries a user pointer, built only from a live
//!   local array); one `mmap` and one `munmap` call per program buffer; one
//!   `copy_nonoverlapping` that loads a program image into its fresh
//!   mapping; one volatile read and one volatile write site in that mapping
//!   (the GATE word); one `asm!` block, `dsb st`, on aarch64 only (the store
//!   barrier after a write to the write-combined mapping); and one
//!   `from_raw_fd` adopting the `sync_file` descriptor
//!   `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD` installs. It reuses
//!   `vgem::driver_name`, `panthor::get_cap` and
//!   `panthor::find_render_node`. Its test module adds a `poll` declaration
//!   and call for the ignored kernel round trip.
//! - `kbase` (Linux only): its own `ioctl` declaration; one call site in
//!   `kbase_ioctl` shared by `KBASE_IOCTL_VERSION_CHECK`, `SET_FLAGS`,
//!   `GET_DDK_VERSION`, `KCPU_QUEUE_CREATE`, `KCPU_QUEUE_DELETE` and
//!   `KCPU_QUEUE_ENQUEUE`; the private `unsafe trait KbaseArg` and its six
//!   `unsafe impl`s that tie each argument struct to its request (two of
//!   them carry user pointers, built only from live locals: the enqueue's
//!   command, which points at a `base_fence`, and the DDK version buffer);
//!   and one `from_raw_fd` adopting the `sync_file` descriptor
//!   `FENCE_SIGNAL` installs. Its test module adds a `poll` declaration and
//!   call for the ignored kernel round trip.
//! - `pvr` (Linux only): its own `ioctl` declaration; one call site in
//!   `pvr_ioctl` shared by `SRVKM_INIT`, `SW_SYNC_CREATE_FENCE` and
//!   `SW_SYNC_INC`, and one call site in `force_sw_only` for the
//!   argument-less `SYNC_FORCE_SW_ONLY`; the private `unsafe trait PvrArg`
//!   and its three `unsafe impl`s (plain integers and bytes, no user
//!   pointers); and one `from_raw_fd` adopting the `sync_file` descriptor
//!   `SW_SYNC_CREATE_FENCE` installs.
//! - `galcore` (Linux only): its own `ioctl` declaration; one call site in
//!   `Device::call` (the `Ioctl` transport) for the raw request `30000`,
//!   shared by `gcvHAL_VERSION`, `gcvHAL_USER_SIGNAL` (`CREATE`, `SIGNAL`,
//!   `DESTROY`) and `gcvHAL_CREATE_NATIVE_FENCE` in both ABIs; its argument
//!   `DRIVER_ARGS` carries two user pointers, both the address and length of
//!   the live, exclusively borrowed interface buffer of that call; and one
//!   `from_raw_fd` adopting the `sync_file` descriptor `CREATE_NATIVE_FENCE`
//!   installs. The interface itself is encoded into that byte buffer in safe
//!   code. Its ignored kernel round trip uses `sync_file::file_info`.
//!
//! Host-tested only. Nothing here was run against a kernel in this crate's
//! tests; the kernel is simulated by a test-only writer, and the `sw_sync`,
//! `vgem`, `panthor`, `v3d`, `kbase` and `pvr` round trips and the
//! `dma_buf_map` vgem round trip (`tests/dma_buf_map.rs`) are `#[ignore]`d
//! tests.

#![allow(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(target_os = "linux")]
pub mod sw_sync;

#[cfg(target_os = "linux")]
pub mod sync_file;

#[cfg(target_os = "linux")]
pub mod dma_buf;

#[cfg(target_os = "linux")]
pub mod dma_buf_map;

#[cfg(target_os = "linux")]
pub mod vgem;

#[cfg(target_os = "linux")]
pub mod panthor;

#[cfg(target_os = "linux")]
pub mod v3d;

#[cfg(target_os = "linux")]
pub mod kbase;

#[cfg(target_os = "linux")]
pub mod pvr;

#[cfg(target_os = "linux")]
pub mod galcore;

use std::os::fd::{FromRawFd, OwnedFd, RawFd};
use std::sync::atomic::{AtomicI32, Ordering};

/// The `s32` an `OUT_FENCE_PTR` property points to, armed at `-1`.
///
/// Use: create one per CRTC per real (not `TEST_ONLY`) commit, keep it at a
/// fixed address (for example in a `Box`) until the ioctl has returned, add
/// [`OutFenceSlot::as_ptr_value`] as the property value, then call exactly
/// one of [`OutFenceSlot::take_after_ok_commit`] (the ioctl returned
/// success) or [`OutFenceSlot::discard_after_failed_commit`] (it failed).
///
/// Do not put the slot in a `TEST_ONLY` request: a successful check installs
/// a descriptor as well, and the backend never asks for one there.
#[derive(Debug)]
pub struct OutFenceSlot(AtomicI32);

impl Default for OutFenceSlot {
    fn default() -> Self {
        Self::new()
    }
}

impl OutFenceSlot {
    /// An armed slot: it holds `-1`, no descriptor.
    pub fn new() -> Self {
        Self(AtomicI32::new(-1))
    }

    /// The address of the cell, as the `u64` value of an `OUT_FENCE_PTR`
    /// property. Valid as long as `self` is neither moved nor dropped.
    pub fn as_ptr_value(&self) -> u64 {
        self.0.as_ptr() as usize as u64
    }

    /// The raw value the cell holds now: `-1` when no descriptor was
    /// written, or a descriptor number not yet taken.
    pub fn raw(&self) -> RawFd {
        self.0.load(Ordering::Acquire)
    }

    /// Takes ownership of the descriptor the kernel wrote, and re-arms the
    /// slot. `None` when the cell holds `-1` (no request was made with this
    /// slot, the kernel did not install a descriptor, or it was taken
    /// already).
    ///
    /// Call this only after the atomic ioctl that carried the slot returned
    /// success; after a failure call
    /// [`OutFenceSlot::discard_after_failed_commit`].
    pub fn take_after_ok_commit(&self) -> Option<OwnedFd> {
        let raw = self.0.swap(-1, Ordering::AcqRel);
        if raw < 0 {
            return None;
        }
        // SAFETY: the cell is private and only its address leaves this
        // type, so a value other than -1 was written by the kernel through
        // an OUT_FENCE_PTR request. After a successful ioctl the kernel has
        // installed that descriptor in this process for the caller and
        // nothing else owns it (drm_atomic_uapi.c: fd_install when the
        // ioctl succeeds). The swap above re-arms the cell, so the same
        // number is never adopted twice.
        Some(unsafe { OwnedFd::from_raw_fd(raw) })
    }

    /// Re-arms the slot after the ioctl failed. The kernel installs no
    /// descriptor on failure and writes `-1` back itself; this only makes
    /// sure the cell does not hold a stale number.
    pub fn discard_after_failed_commit(&self) {
        self.0.store(-1, Ordering::Release);
    }

    /// Stands in for the kernel in tests: writes the number of `fd`,
    /// whose ownership passes to the cell, as the kernel would.
    #[cfg(test)]
    fn simulate_kernel_write(&self, fd: OwnedFd) {
        use std::os::fd::IntoRawFd;
        self.0.store(fd.into_raw_fd(), Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::os::fd::AsRawFd;
    use std::os::unix::net::UnixStream;

    /// A connected pair: `(reader, writer)`.
    fn pipe() -> (UnixStream, UnixStream) {
        UnixStream::pair().expect("socket pair")
    }

    #[test]
    fn a_new_slot_is_armed_at_minus_one_and_takes_nothing() {
        let slot = OutFenceSlot::new();
        assert_eq!(slot.raw(), -1);
        assert!(slot.take_after_ok_commit().is_none());
        assert_eq!(OutFenceSlot::default().raw(), -1);
    }

    #[test]
    fn the_pointer_value_is_the_cell_address() {
        let slot = Box::new(OutFenceSlot::new());
        let value = slot.as_ptr_value();
        assert_ne!(value, 0);
        assert_eq!(value % std::mem::align_of::<i32>() as u64, 0);
        assert_eq!(value, slot.as_ptr_value());
    }

    #[test]
    fn a_taken_descriptor_is_owned_and_closed_on_drop() {
        let (reader, writer) = pipe();
        let slot = OutFenceSlot::new();
        let number = writer.as_raw_fd();
        slot.simulate_kernel_write(writer.into());
        assert_eq!(slot.raw(), number);

        let owned = slot.take_after_ok_commit().expect("descriptor");
        assert_eq!(owned.as_raw_fd(), number);
        assert_eq!(slot.raw(), -1, "re-armed");
        assert!(slot.take_after_ok_commit().is_none(), "taken once only");

        // The descriptor works, and dropping it closes it: the reader then
        // sees end of file, which needs every descriptor of the other end
        // closed (checked without /proc).
        let mut writer = UnixStream::from(owned);
        writer.write_all(b"x").unwrap();
        drop(writer);
        let mut reader = reader;
        let mut got = Vec::new();
        reader.read_to_end(&mut got).unwrap();
        assert_eq!(got, b"x");
    }

    #[test]
    fn after_a_failed_commit_nothing_is_taken() {
        let slot = OutFenceSlot::new();
        // The kernel resets the cell to -1 on failure; discard does as well.
        slot.discard_after_failed_commit();
        assert!(slot.take_after_ok_commit().is_none());
        assert_eq!(slot.raw(), -1);
    }
}
