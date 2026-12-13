//! The `vgem` driver as a fence source an in-fence test controls, for
//! kernels built without `CONFIG_SW_SYNC` (see [`crate::sw_sync`]).
//!
//! `vgem` ("Virtual GEM provider") is a DRM driver without display
//! hardware. Two driver ioctls make it a userspace-controlled fence
//! source (`drivers/gpu/drm/vgem/vgem_fence.c`):
//!
//! - `DRM_IOCTL_VGEM_FENCE_ATTACH` creates a new, unsignalled fence, adds it
//!   to the reservation object of one GEM buffer (as a write fence with
//!   `VGEM_FENCE_WRITE`, else as a read fence) and returns a fence id, local
//!   to the open file and starting at 1;
//! - `DRM_IOCTL_VGEM_FENCE_SIGNAL` signals the fence with that id.
//!
//! Exporting the buffer as a dma-buf (`DRM_IOCTL_PRIME_HANDLE_TO_FD`) and
//! asking the dma-buf for a `sync_file` with
//! [`crate::dma_buf::export_sync_file`] and [`SyncAccess::Read`] (a reader
//! waits on the writer) turns that fence into a `sync_file` descriptor,
//! usable as an `IN_FENCE_FD` or for [`crate::dma_buf::import_sync_file`].
//! [`FencedBuffer`] does all of it in one call.
//!
//! What the kernel does that a caller must know (read from
//! `vgem_fence.c` of raspberrypi/linux, branch `rpi-6.18.y`, commit
//! `7b0090ac2e6e`, `Makefile` 6.18.67; mainline has the same code):
//!
//! - **The fence signals itself after 10 s** (`VGEM_FENCE_TIMEOUT`,
//!   `10*HZ`, a timer armed when the fence is created). A hold longer than
//!   that cannot be made with one fence. Signalling a fence that the timer
//!   has already signalled fails with `ETIMEDOUT` (the fence is signalled
//!   all the same); [`Vgem::signal`] returns that error unchanged.
//! - **One buffer per fence**: an attach on a buffer that still has an
//!   unsignalled conflicting fence fails with `EBUSY` (a write attach
//!   conflicts with every fence, a read attach with write fences).
//!   [`FencedBuffer`] therefore creates a new buffer for every fence.
//! - **Closing the device signals every fence still pending**
//!   (`vgem_fence_close`, called when the last reference to the open file
//!   goes). [`Vgem`] shares its file with every [`Bo`] and [`FencedBuffer`]
//!   made from it, so the file stays open while any of them lives; a
//!   `sync_file` or dma-buf descriptor handed out does not keep it open.
//! - A fence id is used once: after a signal the id is gone (`ENOENT` on a
//!   second signal). Ids are per open file.
//!
//! `DRM_IOCTL_MODE_CREATE_DUMB` is not allowed on render nodes
//! (`drm_ioctl.c`: no `DRM_RENDER_ALLOW`), so the device to open is the
//! primary node of `vgem`, `/dev/dri/cardN`, not `renderD*`. The other
//! ioctls used here are allowed on both. [`find_card_node`] finds it
//! through sysfs (the `device` link of a `vgem` card ends in `vgem`: a
//! faux device since 6.15, a platform device before) without opening any
//! DRM device.
//!
//! This module never loads a module, never creates a device node and opens
//! only the path it is given: when `vgem` is not loaded, [`find_card_node`]
//! returns `None` and [`Vgem::open`] fails, and a caller reports "no fence
//! source". [`Vgem::open`] checks the driver name with
//! `DRM_IOCTL_VERSION` and refuses a device whose driver is not `vgem`.
//!
//! Request numbers and argument layouts are those of
//! `include/uapi/drm/vgem_drm.h`, `include/uapi/drm/drm.h` and
//! `include/uapi/drm/drm_mode.h` (same commit as above; the vgem header is
//! identical to Linux 6.8's apart from the include guard). The host tests
//! check them against values printed by a C compiler from those headers on
//! x86_64; `DRM_IOCTL_VERSION` holds pointers, so its number differs on
//! 32-bit targets.
//!
//! Host-tested only: the tests check the request numbers, the struct
//! layouts, the sysfs lookup and the error paths on files that are not DRM
//! devices. The round trip against a kernel is an `#[ignore]`d test that
//! nothing here has run.

use std::ffi::c_int;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::dma_buf::{export_sync_file, SyncAccess};

/// Where udev creates DRM device nodes.
pub const DEV_DRI: &str = "/dev/dri";

/// The sysfs class directory of DRM devices.
pub const SYS_CLASS_DRM: &str = "/sys/class/drm";

/// The driver name `DRM_IOCTL_VERSION` reports for vgem (`DRIVER_NAME`).
pub const VGEM_DRIVER_NAME: &str = "vgem";

/// `VGEM_FENCE_WRITE`, the only flag of `struct drm_vgem_fence_attach`.
pub const VGEM_FENCE_WRITE: u32 = 0x1;

/// How long a vgem fence stays unsignalled at most (`VGEM_FENCE_TIMEOUT`,
/// `10*HZ`): the kernel signals it itself after that.
pub const VGEM_FENCE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// `DRM_CLOEXEC` (`O_CLOEXEC`) for `DRM_IOCTL_PRIME_HANDLE_TO_FD`.
const DRM_CLOEXEC: u32 = 0o2_000_000;
/// `DRM_RDWR` (`O_RDWR`) for `DRM_IOCTL_PRIME_HANDLE_TO_FD`.
const DRM_RDWR: u32 = 0o2;

/// `struct drm_version` of `drm.h`. The kernel writes the three numbers and
/// the full lengths, and copies at most `*_len` bytes of each string to a
/// non-null pointer.
#[repr(C)]
#[derive(Debug)]
struct DrmVersion {
    version_major: c_int,
    version_minor: c_int,
    version_patchlevel: c_int,
    name_len: usize,
    name: *mut u8,
    date_len: usize,
    date: *mut u8,
    desc_len: usize,
    desc: *mut u8,
}

/// `struct drm_gem_close { __u32 handle; __u32 pad; }`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct GemClose {
    handle: u32,
    pad: u32,
}

/// `struct drm_prime_handle { __u32 handle; __u32 flags; __s32 fd; }`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct PrimeHandle {
    handle: u32,
    flags: u32,
    fd: i32,
}

/// `struct drm_mode_create_dumb` of `drm_mode.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct CreateDumb {
    height: u32,
    width: u32,
    bpp: u32,
    flags: u32,
    handle: u32,
    pitch: u32,
    size: u64,
}

/// `struct drm_vgem_fence_attach` of `vgem_drm.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct FenceAttach {
    handle: u32,
    flags: u32,
    out_fence: u32,
    pad: u32,
}

/// `struct drm_vgem_fence_signal` of `vgem_drm.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct FenceSignal {
    fence: u32,
    flags: u32,
}

/// The `_IOC` encoding of the generic Linux ioctl layout (x86, arm, arm64,
/// riscv; not alpha, mips, powerpc or sparc, whose direction bits differ).
const fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> u32 {
    (dir << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | nr as u32
}
const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;
/// `DRM_IOCTL_BASE`.
const DRM_BASE: u8 = b'd';
/// `DRM_COMMAND_BASE`, where driver ioctls start.
const DRM_COMMAND_BASE: u8 = 0x40;

const fn drm_iowr<T>(nr: u8) -> u32 {
    ioc(IOC_READ | IOC_WRITE, DRM_BASE, nr, std::mem::size_of::<T>())
}
const fn drm_iow<T>(nr: u8) -> u32 {
    ioc(IOC_WRITE, DRM_BASE, nr, std::mem::size_of::<T>())
}

/// `DRM_IOWR(0x00, struct drm_version)`: `0xc0406400` on 64-bit targets,
/// `0xc0246400` on 32-bit ones.
pub const DRM_IOCTL_VERSION: u32 = drm_iowr::<DrmVersion>(0x00);
/// `DRM_IOW(0x09, struct drm_gem_close)` = `0x40086409`.
pub const DRM_IOCTL_GEM_CLOSE: u32 = drm_iow::<GemClose>(0x09);
/// `DRM_IOWR(0x2d, struct drm_prime_handle)` = `0xc00c642d`.
pub const DRM_IOCTL_PRIME_HANDLE_TO_FD: u32 = drm_iowr::<PrimeHandle>(0x2d);
/// `DRM_IOWR(0xB2, struct drm_mode_create_dumb)` = `0xc02064b2`.
pub const DRM_IOCTL_MODE_CREATE_DUMB: u32 = drm_iowr::<CreateDumb>(0xb2);
/// `DRM_IOWR(DRM_COMMAND_BASE + 0x1, struct drm_vgem_fence_attach)` =
/// `0xc0106441`.
pub const DRM_IOCTL_VGEM_FENCE_ATTACH: u32 = drm_iowr::<FenceAttach>(DRM_COMMAND_BASE + 0x1);
/// `DRM_IOW(DRM_COMMAND_BASE + 0x2, struct drm_vgem_fence_signal)` =
/// `0x40086442`.
pub const DRM_IOCTL_VGEM_FENCE_SIGNAL: u32 = drm_iow::<FenceSignal>(DRM_COMMAND_BASE + 0x2);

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

/// An ioctl argument struct and the one request that takes it.
///
/// # Safety
///
/// `Self` is `#[repr(C)]` with the layout of the kernel struct of
/// `REQUEST`, and `REQUEST` encodes `size_of::<Self>()`, so the kernel reads
/// and writes only within the value. Any pointer field the kernel follows
/// is, in every value of `Self` passed to [`drm_ioctl`], either null or
/// valid for writes of the length beside it for the whole call.
unsafe trait DrmArg {
    const REQUEST: u32;
}

// SAFETY: layout checked in the tests. Values with pointers are only built
// in `driver_name`, which points them at a live local buffer of the stated
// length, or leaves them null with length 0.
unsafe impl DrmArg for DrmVersion {
    const REQUEST: u32 = DRM_IOCTL_VERSION;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for GemClose {
    const REQUEST: u32 = DRM_IOCTL_GEM_CLOSE;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for PrimeHandle {
    const REQUEST: u32 = DRM_IOCTL_PRIME_HANDLE_TO_FD;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for CreateDumb {
    const REQUEST: u32 = DRM_IOCTL_MODE_CREATE_DUMB;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for FenceAttach {
    const REQUEST: u32 = DRM_IOCTL_VGEM_FENCE_ATTACH;
}
// SAFETY: plain integers; layout checked in the tests.
unsafe impl DrmArg for FenceSignal {
    const REQUEST: u32 = DRM_IOCTL_VGEM_FENCE_SIGNAL;
}

/// Calls `T::REQUEST` on `fd` with `arg`. The plain errno comes back as the
/// [`io::Error`]. (libdrm restarts on `EINTR`/`EAGAIN`; so does this.)
fn drm_ioctl<T: DrmArg>(fd: BorrowedFd<'_>, arg: &mut T) -> io::Result<()> {
    loop {
        // SAFETY: `fd` is borrowed, so open for the whole call. By the
        // `DrmArg` contract the request matches the `#[repr(C)]` layout and
        // size of `T`, and any pointer inside `arg` is null or valid for
        // the length beside it; `arg` is a live, exclusively borrowed value.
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

/// The driver name of the DRM device open as `fd` (`DRM_IOCTL_VERSION`),
/// for example `"vgem"` or `"vc4"`. Fails (`ENOTTY`) on a descriptor that
/// is not a DRM device.
pub fn driver_name(fd: BorrowedFd<'_>) -> io::Result<String> {
    let mut buf = [0u8; 64];
    let mut v = DrmVersion {
        version_major: 0,
        version_minor: 0,
        version_patchlevel: 0,
        name_len: buf.len(),
        name: buf.as_mut_ptr(),
        date_len: 0,
        date: std::ptr::null_mut(),
        desc_len: 0,
        desc: std::ptr::null_mut(),
    };
    drm_ioctl(fd, &mut v)?;
    // The kernel reports the full length and copied at most buf.len().
    let n = v.name_len.min(buf.len());
    Ok(String::from_utf8_lossy(&buf[..n]).into_owned())
}

/// Finds the primary node of a loaded `vgem` through sysfs, without
/// opening any DRM device: the first `cardN` (by number) under
/// `sys_class_drm` whose `device` link ends in `vgem`, as a path under
/// `dev_dri`. `None` when there is none (vgem not loaded). Pass
/// [`SYS_CLASS_DRM`] and [`DEV_DRI`] on a board.
pub fn find_card_node(sys_class_drm: &Path, dev_dri: &Path) -> io::Result<Option<PathBuf>> {
    let mut cards: Vec<(u32, String)> = Vec::new();
    for entry in std::fs::read_dir(sys_class_drm)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        // `card0` is a device; `card0-HDMI-A-1` is one of its connectors.
        let Some(Ok(number)) = name.strip_prefix("card").map(str::parse::<u32>) else {
            continue;
        };
        let Ok(target) = std::fs::read_link(entry.path().join("device")) else {
            continue;
        };
        if target.file_name().is_some_and(|f| f == VGEM_DRIVER_NAME) {
            cards.push((number, name));
        }
    }
    cards.sort();
    Ok(cards.into_iter().next().map(|(_, name)| dev_dri.join(name)))
}

/// An open `vgem` device. Cloning shares the open file; the file closes,
/// and the kernel signals every fence still pending on it, when the last
/// clone and every [`Bo`] and [`FencedBuffer`] made from it are dropped.
#[derive(Debug, Clone)]
pub struct Vgem {
    file: Arc<File>,
}

impl Vgem {
    /// Opens the existing device node `path` read-write and checks that
    /// its driver is `vgem`. Never creates the node and never loads
    /// anything: a missing node is the open's `NotFound`, a node of another
    /// driver is `InvalidInput`, and a file that is not a DRM device fails
    /// with the `DRM_IOCTL_VERSION` error (`ENOTTY`).
    ///
    /// `path` should be the primary node (`/dev/dri/cardN`, see
    /// [`find_card_node`]); on a render node creating a buffer fails.
    pub fn open(path: &Path) -> io::Result<Vgem> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(false)
            .open(path)?;
        let name = driver_name(file.as_fd())?;
        if name != VGEM_DRIVER_NAME {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} is driven by {name:?}, not vgem", path.display()),
            ));
        }
        Ok(Vgem {
            file: Arc::new(file),
        })
    }

    /// Creates a dumb buffer of `width` x `height` pixels of `bpp` bits
    /// (`DRM_IOCTL_MODE_CREATE_DUMB`).
    pub fn create_dumb(&self, width: u32, height: u32, bpp: u32) -> io::Result<Bo> {
        let mut arg = CreateDumb {
            height,
            width,
            bpp,
            flags: 0,
            handle: 0,
            pitch: 0,
            size: 0,
        };
        drm_ioctl(self.file.as_fd(), &mut arg)?;
        Ok(Bo {
            file: Arc::clone(&self.file),
            handle: arg.handle,
            size: arg.size,
        })
    }

    /// Attaches a new unsignalled fence to `bo` (`DRM_IOCTL_VGEM_FENCE_ATTACH`)
    /// and returns its id. With `write` it is a write fence, which a reader
    /// waits for. `EBUSY` when `bo` still holds a conflicting unsignalled
    /// fence (see the module docs). The kernel signals the fence itself
    /// after [`VGEM_FENCE_TIMEOUT`].
    pub fn attach_fence(&self, bo: &Bo, write: bool) -> io::Result<u32> {
        let mut arg = FenceAttach {
            handle: bo.handle,
            flags: if write { VGEM_FENCE_WRITE } else { 0 },
            out_fence: 0,
            pad: 0,
        };
        drm_ioctl(self.file.as_fd(), &mut arg)?;
        Ok(arg.out_fence)
    }

    /// Signals the fence with id `fence` (`DRM_IOCTL_VGEM_FENCE_SIGNAL`).
    /// The errno comes back unchanged: `ENOENT` for an unknown or already
    /// signalled id, `ETIMEDOUT` (110) when the kernel's timer had
    /// signalled it first (it is signalled either way).
    pub fn signal(&self, fence: u32) -> io::Result<()> {
        let mut arg = FenceSignal { fence, flags: 0 };
        drm_ioctl(self.file.as_fd(), &mut arg)
    }

    /// Creates a new one-pixel buffer with one pending write fence, and its
    /// dma-buf. See [`FencedBuffer`].
    pub fn create_fenced_buffer(&self) -> io::Result<FencedBuffer> {
        let bo = self.create_dumb(1, 1, 32)?;
        let fence = self.attach_fence(&bo, true)?;
        let dmabuf = match bo.export_dmabuf() {
            Ok(fd) => fd,
            Err(e) => {
                // Do not leave the fence pending until the timeout.
                let _ = self.signal(fence);
                return Err(e);
            }
        };
        Ok(FencedBuffer {
            vgem: self.clone(),
            bo,
            dmabuf,
            fence,
        })
    }
}

impl AsFd for Vgem {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }
}

/// A GEM buffer of a [`Vgem`] device. Dropping it closes the handle
/// (`DRM_IOCTL_GEM_CLOSE`); a dma-buf exported from it keeps the buffer
/// itself alive.
#[derive(Debug)]
pub struct Bo {
    file: Arc<File>,
    handle: u32,
    size: u64,
}

impl Bo {
    /// The GEM handle, valid on the device it was made on.
    pub fn handle(&self) -> u32 {
        self.handle
    }

    /// The size in bytes the kernel allocated.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// Exports the buffer as a dma-buf descriptor
    /// (`DRM_IOCTL_PRIME_HANDLE_TO_FD`, `DRM_CLOEXEC | DRM_RDWR`).
    pub fn export_dmabuf(&self) -> io::Result<OwnedFd> {
        let mut arg = PrimeHandle {
            handle: self.handle,
            flags: DRM_CLOEXEC | DRM_RDWR,
            fd: -1,
        };
        drm_ioctl(self.file.as_fd(), &mut arg)?;
        if arg.fd < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "DRM_IOCTL_PRIME_HANDLE_TO_FD succeeded without a descriptor",
            ));
        }
        // SAFETY: the ioctl returned success, so the kernel installed a new
        // dma-buf descriptor in this process and wrote its number into
        // `arg.fd` (drm_prime.c: drm_prime_handle_to_fd_ioctl installs it
        // and stores the number). Nothing else knows that number, so it is
        // adopted exactly once.
        Ok(unsafe { OwnedFd::from_raw_fd(arg.fd) })
    }
}

impl Drop for Bo {
    fn drop(&mut self) {
        let mut arg = GemClose {
            handle: self.handle,
            pad: 0,
        };
        // Nothing to do about a failure here; the handle goes with the file.
        let _ = drm_ioctl(self.file.as_fd(), &mut arg);
    }
}

/// One fence the caller controls: a buffer of its own with one pending
/// write fence, and the buffer's dma-buf.
///
/// [`FencedBuffer::sync_file`] gives a `sync_file` that signals when
/// [`FencedBuffer::signal`] is called or, at the latest, after
/// [`VGEM_FENCE_TIMEOUT`] from creation. Dropping the value does not signal
/// the fence: it stays pending until the timeout or until the device file
/// closes (dropping the last [`Vgem`] clone and everything made from it).
#[derive(Debug)]
pub struct FencedBuffer {
    vgem: Vgem,
    bo: Bo,
    dmabuf: OwnedFd,
    fence: u32,
}

impl FencedBuffer {
    /// The vgem fence id.
    pub fn fence_id(&self) -> u32 {
        self.fence
    }

    /// The buffer.
    pub fn bo(&self) -> &Bo {
        &self.bo
    }

    /// The buffer's dma-buf.
    pub fn dmabuf(&self) -> BorrowedFd<'_> {
        self.dmabuf.as_fd()
    }

    /// A new `sync_file` that waits for the buffer's write fence
    /// (`DMA_BUF_IOCTL_EXPORT_SYNC_FILE` with [`SyncAccess::Read`]). Each
    /// call returns a new descriptor for the same fence. Needs Linux 6.0 or
    /// later (`ENOTTY` before).
    pub fn sync_file(&self) -> io::Result<OwnedFd> {
        export_sync_file(self.dmabuf.as_fd(), SyncAccess::Read)
    }

    /// Signals the fence (see [`Vgem::signal`] for the errors, `ETIMEDOUT`
    /// in particular).
    pub fn signal(&self) -> io::Result<()> {
        self.vgem.signal(self.fence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    /// A fresh scratch directory under the system temp dir.
    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("composition-fd-vgem-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn request_numbers_match_the_kernel() {
        // Printed by a C compiler from <drm/drm.h>, <drm/drm_mode.h> and
        // <drm/vgem_drm.h> (Linux 6.8 uapi; the same in rpi-6.18.y).
        assert_eq!(DRM_IOCTL_VGEM_FENCE_ATTACH, 0xc010_6441);
        assert_eq!(DRM_IOCTL_VGEM_FENCE_SIGNAL, 0x4008_6442);
        assert_eq!(DRM_IOCTL_MODE_CREATE_DUMB, 0xc020_64b2);
        assert_eq!(DRM_IOCTL_PRIME_HANDLE_TO_FD, 0xc00c_642d);
        assert_eq!(DRM_IOCTL_GEM_CLOSE, 0x4008_6409);
        #[cfg(target_pointer_width = "64")]
        assert_eq!(DRM_IOCTL_VERSION, 0xc040_6400);
        #[cfg(target_pointer_width = "32")]
        assert_eq!(DRM_IOCTL_VERSION, 0xc024_6400);
        // The cast keeps the bit pattern for both C library types.
        assert_eq!(DRM_IOCTL_VGEM_FENCE_ATTACH as Request as u32, 0xc010_6441);
    }

    #[test]
    fn flags_match_the_kernel() {
        assert_eq!(VGEM_FENCE_WRITE, 0x1);
        assert_eq!(DRM_CLOEXEC, 0x80000, "O_CLOEXEC on the generic layout");
        assert_eq!(DRM_RDWR, 0x2);
        assert_eq!(VGEM_FENCE_TIMEOUT.as_secs(), 10);
    }

    #[test]
    fn the_structs_have_the_kernel_layout() {
        assert_eq!(size_of::<FenceAttach>(), 16);
        assert_eq!(align_of::<FenceAttach>(), 4);
        assert_eq!(offset_of!(FenceAttach, handle), 0);
        assert_eq!(offset_of!(FenceAttach, flags), 4);
        assert_eq!(offset_of!(FenceAttach, out_fence), 8);
        assert_eq!(offset_of!(FenceAttach, pad), 12);

        assert_eq!(size_of::<FenceSignal>(), 8);
        assert_eq!(offset_of!(FenceSignal, fence), 0);
        assert_eq!(offset_of!(FenceSignal, flags), 4);

        assert_eq!(size_of::<CreateDumb>(), 32);
        assert_eq!(align_of::<CreateDumb>(), 8);
        assert_eq!(offset_of!(CreateDumb, handle), 16);
        assert_eq!(offset_of!(CreateDumb, pitch), 20);
        assert_eq!(offset_of!(CreateDumb, size), 24);

        assert_eq!(size_of::<PrimeHandle>(), 12);
        assert_eq!(offset_of!(PrimeHandle, flags), 4);
        assert_eq!(offset_of!(PrimeHandle, fd), 8);

        assert_eq!(size_of::<GemClose>(), 8);
        assert_eq!(offset_of!(GemClose, pad), 4);

        let w = size_of::<usize>();
        assert_eq!(
            size_of::<DrmVersion>(),
            12 + 6 * w + if w == 8 { 4 } else { 0 }
        );
        #[cfg(target_pointer_width = "64")]
        {
            // offsetof from the same C compiler run.
            assert_eq!(offset_of!(DrmVersion, name_len), 16);
            assert_eq!(offset_of!(DrmVersion, name), 24);
            assert_eq!(offset_of!(DrmVersion, date_len), 32);
            assert_eq!(offset_of!(DrmVersion, date), 40);
            assert_eq!(offset_of!(DrmVersion, desc_len), 48);
            assert_eq!(offset_of!(DrmVersion, desc), 56);
            assert_eq!(size_of::<DrmVersion>(), 64);
        }
    }

    #[test]
    fn opening_a_missing_path_is_not_found_and_creates_nothing() {
        let dir = scratch("missing");
        let path = dir.join("card9");
        let err = Vgem::open(&path).expect_err("no such file");
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        assert!(!path.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_regular_file_is_an_error_not_a_device() {
        // Not a DRM device: DRM_IOCTL_VERSION fails (ENOTTY), so no Vgem
        // is made and no descriptor is adopted.
        let dir = scratch("plain");
        let path = dir.join("card0");
        std::fs::write(&path, b"").unwrap();
        let err = Vgem::open(&path).expect_err("not a DRM device");
        assert_eq!(err.raw_os_error(), Some(25), "ENOTTY");
        let file = File::open(&path).unwrap();
        assert_eq!(
            driver_name(file.as_fd()).unwrap_err().raw_os_error(),
            Some(25)
        );
        drop(file);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_sysfs_lookup_finds_the_vgem_card_only() {
        use std::os::unix::fs::symlink;
        let dir = scratch("sysfs");
        let class = dir.join("class-drm");
        std::fs::create_dir_all(&class).unwrap();
        let mk = |name: &str, target: Option<&str>| {
            let d = class.join(name);
            std::fs::create_dir_all(&d).unwrap();
            if let Some(t) = target {
                symlink(t, d.join("device")).unwrap();
            }
        };
        mk("card0", Some("../../../devices/platform/gpu"));
        mk("card0-HDMI-A-1", Some("../../card0/vgem"));
        mk(
            "card1",
            Some("../../../devices/platform/axi/1000120000.pcie/vc4"),
        );
        mk("renderD128", Some("../../../devices/faux/vgem"));
        mk("version", None);
        let dev = Path::new("/dev/dri");
        assert_eq!(find_card_node(&class, dev).unwrap(), None);

        mk("card12", Some("../../../devices/faux/vgem"));
        mk("card3", Some("../../../devices/platform/vgem"));
        assert_eq!(
            find_card_node(&class, dev).unwrap(),
            Some(PathBuf::from("/dev/dri/card3")),
            "lowest card number whose device is vgem"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_sysfs_lookup_of_a_missing_directory_is_an_error() {
        let dir = scratch("nosysfs");
        let err = find_card_node(&dir.join("absent"), Path::new(DEV_DRI)).expect_err("missing");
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

    /// Whether the sync_file `fd` is signalled now (`poll` with no wait).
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

    /// Real kernel round trip. Needs vgem already loaded and access to its
    /// card node; never loads anything itself. Run by hand with
    /// `cargo test -p composition-fd -- --ignored` on a machine prepared
    /// for it.
    #[test]
    #[ignore = "needs vgem loaded and access to its /dev/dri/card node"]
    fn a_vgem_fence_signals_when_signalled() {
        let node = find_card_node(Path::new(SYS_CLASS_DRM), Path::new(DEV_DRI))
            .expect("read sysfs")
            .expect("vgem card node");
        let vgem = Vgem::open(&node).expect("open vgem");
        let fb = vgem.create_fenced_buffer().expect("fenced buffer");
        assert!(fb.fence_id() >= 1);
        let sync = fb.sync_file().expect("export sync_file");
        assert!(!signalled(&sync), "pending before signal");
        let busy = vgem.attach_fence(fb.bo(), true).expect_err("conflict");
        assert_eq!(busy.raw_os_error(), Some(16), "EBUSY");
        fb.signal().expect("signal");
        assert!(signalled(&sync), "signalled after signal");
        let again = fb.signal().expect_err("id is gone");
        assert_eq!(again.raw_os_error(), Some(2), "ENOENT");
        // A new export after the signal is signalled too.
        assert!(signalled(&fb.sync_file().expect("export again")));
    }
}
