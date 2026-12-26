//! The Vivante `galcore` driver as a fence source: a user signal of the
//! driver wrapped in a native fence (`sync_file`), set from the CPU. Two
//! builds are known, with different interface layouts:
//!
//! - NXP galcore 6.4.11.p4 (Armadillo-X2), ABI [`Abi::Nxp6_4_11`];
//! - ST gcnano galcore 6.4.21 (STM32MP257F-DK), ABI [`Abi::St6_4_21`].
//!
//! Design: `docs/fences/vendor-gpu-fence-sources-design.md` sections 4 and 5
//! (`read from source`; `G/` is the NXP tree `at-6.12.105 @ c81457c3`, `S/`,
//! `K/` and `O/` the ST tree `gcnano @ dc7084b`). This module carries the raw
//! uAPI only; `tools/drm-harness` decides what to do with it and stays
//! `#![forbid(unsafe_code)]`.
//!
//! **The fence is a CPU-signalled fence, not a GPU job fence.** User signals
//! and native fences need no GPU work and no command queue (`read from
//! source`, design §4.7). A PASS counts like a `sw_sync` PASS. Nothing here
//! sends `gcvHAL_EVENT_COMMIT` or any other GPU command, and nothing reads
//! galcore debugfs (its `dump_trigger` read powers the GPU and dumps state).
//!
//! The interface: one fd on `/dev/galcore`, one ioctl with the raw request
//! number `30000` (not an `_IOC` encoding) whose argument is a
//! [`DriverArgs`] pointing at one `gcsHAL_INTERFACE` buffer, used for input
//! and output. The ioctl's return is not the command's result: the result is
//! the interface's `status` (0 OK, negative failure), so every call here
//! checks both (design §4.2).
//!
//! What [`Galcore::open`] does, in order (each step names itself in a
//! [`GalcoreError`]):
//!
//! 1. open the node `O_RDWR | O_CLOEXEC` (`open`);
//! 2. `gcvHAL_VERSION` in the probe order of design §5.3 (`version`): the
//!    NXP form first (64 bytes, union at 40); only if the kernel *refused*
//!    it (the ioctl failed), the ST form (376 bytes, union at 32). A reply
//!    must equal its ABI's expected version exactly, else the result is
//!    [`Cause::AbiUnknown`] and nothing more is sent. The order matters: the
//!    NXP build accepts any size up to its full interface (384 bytes in the
//!    survey's host compile), so it would read a 376-byte ST-form buffer with
//!    the wrong header offsets; the ST build refuses any size but its own
//!    before dispatch (`inferred`);
//! 3. the `hardwareType` probe (`hw-type`): a `USER_SIGNAL` `CREATE` and
//!    `DESTROY` pair with `gcvHARDWARE_3D` (2), then, if that failed, with
//!    `gcvHARDWARE_3D2D` (1).
//!
//! For the read-only `drm-harness galcore-abi-probe` the same calls are
//! also here one by one: [`probe_abi_with`] (the `VERSION` probe, handing
//! each form's raw [`VersionReply`] to the caller), [`send_version`] and
//! [`send_version_sized`] (one `VERSION` call in one form or of one buffer
//! size), [`send_version_preset`] (one form with the `status` sentinel) and
//! [`try_hw_type`] (one `CREATE`/`DESTROY` pair). They send only
//! `VERSION` and `USER_SIGNAL` `CREATE`/`DESTROY`.
//!
//! Order rule for a caller (design §4.2, §5.2): make the native fence while
//! the signal is still unset, and only one fence per signal. A second fence
//! on the same signal detaches the first on the NXP build, which then never
//! signals. **Orphan hazard** (design §4.6): a process killed between
//! create and set leaves a fence that nothing signals; the driver keeps the
//! id while the fence holds it, so another process can set it by id
//! ([`release_signal_ids`]; `inferred`, `not measured`).

use std::ffi::c_int;
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io;
use std::mem::{offset_of, size_of};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// The device node.
pub const DEV_GALCORE: &str = "/dev/galcore";

/// The one ioctl request of the driver, a plain integer
/// (`G/sh/gc_hal_driver_shared.h:89`, `S/gc_hal_driver_shared.h:90`).
pub const IOCTL_GCHAL_INTERFACE: u32 = 30000;

/// `gcvHAL_VERSION`.
pub const HAL_VERSION: u32 = 1;
/// `gcvHAL_USER_SIGNAL`.
pub const HAL_USER_SIGNAL: u32 = 20;
/// `gcvHAL_CREATE_NATIVE_FENCE`.
pub const HAL_CREATE_NATIVE_FENCE: u32 = 37;

/// `gcvUSER_SIGNAL_CREATE`.
pub const USER_SIGNAL_CREATE: u32 = 0;
/// `gcvUSER_SIGNAL_DESTROY`.
pub const USER_SIGNAL_DESTROY: u32 = 1;
/// `gcvUSER_SIGNAL_SIGNAL`.
pub const USER_SIGNAL_SIGNAL: u32 = 2;

/// `gcvHARDWARE_3D2D`.
pub const HARDWARE_3D2D: u32 = 1;
/// `gcvHARDWARE_3D`.
pub const HARDWARE_3D: u32 = 2;

/// The `hardwareType` values the open-time probe tries, in order.
pub const HW_TYPE_PROBE_ORDER: [u32; 2] = [HARDWARE_3D, HARDWARE_3D2D];

/// The full `sizeof(gcsHAL_INTERFACE)` of the NXP build in the X2 survey's
/// host compile (`inferred` for the board build). Only an upper bound: the
/// NXP form sends [`Abi::buffer_size`] bytes.
pub const NXP_FULL_INTERFACE_SIZE: usize = 384;

/// `struct _DRIVER_ARGS` (`G/os/gc_hal_kernel_os.h:124-129`,
/// `O/gc_hal_kernel_os.h:133-138`), 32 bytes, the same in both builds.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DriverArgs {
    /// User pointer to the `gcsHAL_INTERFACE`.
    pub input_buffer: u64,
    /// Its size.
    pub input_buffer_size: u64,
    /// The same pointer.
    pub output_buffer: u64,
    /// The same size.
    pub output_buffer_size: u64,
}

/// `gcsHAL_VERSION`, 16 bytes, the same in both builds.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HalVersion {
    /// Out.
    pub major: i32,
    /// Out.
    pub minor: i32,
    /// Out.
    pub patch: i32,
    /// Out.
    pub build: u32,
}

/// `gcsHAL_USER_SIGNAL`, 24 bytes, the same in both builds.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HalUserSignal {
    /// `gceUSER_SIGNAL_COMMAND_CODES`: [`USER_SIGNAL_CREATE`], ...
    pub command: u32,
    /// In/out: the signal id (out for `CREATE`).
    pub id: i32,
    /// `gctBOOL`, `CREATE` only.
    pub manual_reset: i32,
    /// Milliseconds, `WAIT` only.
    pub wait: u32,
    /// `gctBOOL`, `SIGNAL`: 1 sets the signal.
    pub state: i32,
    /// `gceSIGNAL_STATUS`.
    pub status: i32,
}

/// `gcsHAL_CREATE_NATIVE_FENCE`, 16 bytes, the same in both builds.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HalCreateNativeFence {
    /// The signal id.
    pub signal: u64,
    /// Out: the `sync_file` descriptor.
    pub fence_fd: i32,
    /// Tail padding of the C struct.
    pub pad: u32,
}

/// A union member of `gcsHAL_INTERFACE`, encoded into and decoded from the
/// interface buffer at the ABI's union offset, field by field at the
/// offsets of its `#[repr(C)]` mirror.
trait Member: Sized {
    fn encode(&self, out: &mut [u8]);
    fn decode(bytes: &[u8]) -> Self;
}

fn put_u32(buf: &mut [u8], at: usize, v: u32) {
    buf[at..at + 4].copy_from_slice(&v.to_ne_bytes());
}
fn put_i32(buf: &mut [u8], at: usize, v: i32) {
    buf[at..at + 4].copy_from_slice(&v.to_ne_bytes());
}
fn put_u64(buf: &mut [u8], at: usize, v: u64) {
    buf[at..at + 8].copy_from_slice(&v.to_ne_bytes());
}
fn get_u32(buf: &[u8], at: usize) -> u32 {
    u32::from_ne_bytes(buf[at..at + 4].try_into().expect("4 bytes"))
}
fn get_i32(buf: &[u8], at: usize) -> i32 {
    i32::from_ne_bytes(buf[at..at + 4].try_into().expect("4 bytes"))
}
fn get_u64(buf: &[u8], at: usize) -> u64 {
    u64::from_ne_bytes(buf[at..at + 8].try_into().expect("8 bytes"))
}

impl Member for HalVersion {
    fn encode(&self, out: &mut [u8]) {
        put_i32(out, offset_of!(HalVersion, major), self.major);
        put_i32(out, offset_of!(HalVersion, minor), self.minor);
        put_i32(out, offset_of!(HalVersion, patch), self.patch);
        put_u32(out, offset_of!(HalVersion, build), self.build);
    }
    fn decode(b: &[u8]) -> Self {
        HalVersion {
            major: get_i32(b, offset_of!(HalVersion, major)),
            minor: get_i32(b, offset_of!(HalVersion, minor)),
            patch: get_i32(b, offset_of!(HalVersion, patch)),
            build: get_u32(b, offset_of!(HalVersion, build)),
        }
    }
}

impl Member for HalUserSignal {
    fn encode(&self, out: &mut [u8]) {
        put_u32(out, offset_of!(HalUserSignal, command), self.command);
        put_i32(out, offset_of!(HalUserSignal, id), self.id);
        put_i32(
            out,
            offset_of!(HalUserSignal, manual_reset),
            self.manual_reset,
        );
        put_u32(out, offset_of!(HalUserSignal, wait), self.wait);
        put_i32(out, offset_of!(HalUserSignal, state), self.state);
        put_i32(out, offset_of!(HalUserSignal, status), self.status);
    }
    fn decode(b: &[u8]) -> Self {
        HalUserSignal {
            command: get_u32(b, offset_of!(HalUserSignal, command)),
            id: get_i32(b, offset_of!(HalUserSignal, id)),
            manual_reset: get_i32(b, offset_of!(HalUserSignal, manual_reset)),
            wait: get_u32(b, offset_of!(HalUserSignal, wait)),
            state: get_i32(b, offset_of!(HalUserSignal, state)),
            status: get_i32(b, offset_of!(HalUserSignal, status)),
        }
    }
}

impl Member for HalCreateNativeFence {
    fn encode(&self, out: &mut [u8]) {
        put_u64(out, offset_of!(HalCreateNativeFence, signal), self.signal);
        put_i32(
            out,
            offset_of!(HalCreateNativeFence, fence_fd),
            self.fence_fd,
        );
        put_u32(out, offset_of!(HalCreateNativeFence, pad), self.pad);
    }
    fn decode(b: &[u8]) -> Self {
        HalCreateNativeFence {
            signal: get_u64(b, offset_of!(HalCreateNativeFence, signal)),
            fence_fd: get_i32(b, offset_of!(HalCreateNativeFence, fence_fd)),
            pad: get_u32(b, offset_of!(HalCreateNativeFence, pad)),
        }
    }
}

/// The largest union member this module uses.
const LARGEST_MEMBER: usize = size_of::<HalUserSignal>();

/// A `VERSION` reply: `major.minor.patch` and the build number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    /// Major.
    pub major: i32,
    /// Minor.
    pub minor: i32,
    /// Patch.
    pub patch: i32,
    /// Build number.
    pub build: u32,
}

impl From<HalVersion> for Version {
    fn from(v: HalVersion) -> Version {
        Version {
            major: v.major,
            minor: v.minor,
            patch: v.patch,
            build: v.build,
        }
    }
}

impl fmt::Display for Version {
    /// `major.minor.patch build=<n>`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}.{}.{} build={}",
            self.major, self.minor, self.patch, self.build
        )
    }
}

/// A known `gcsHAL_INTERFACE` layout. Offsets: design §4.3 (NXP, X2
/// survey's host compile) and §5.3 (ST, STM32 survey's host compile); both
/// `read from source` for the fields and `inferred` for the board builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Abi {
    /// NXP galcore 6.4.11.p4 (Armadillo-X2): header with `devIndex` and
    /// `devCtxt`, union at 40, any buffer size up to the full struct.
    Nxp6_4_11,
    /// ST gcnano galcore 6.4.21 (STM32MP257F-DK): no `devIndex`, no
    /// `devCtxt`, union at 32, exactly 376 bytes.
    St6_4_21,
}

impl Abi {
    /// The probe order of design §5.3.
    pub const PROBE_ORDER: [Abi; 2] = [Abi::Nxp6_4_11, Abi::St6_4_21];

    /// `nxp-6.4.11` or `st-6.4.21`, the name in the harness info line.
    pub fn name(self) -> &'static str {
        match self {
            Abi::Nxp6_4_11 => "nxp-6.4.11",
            Abi::St6_4_21 => "st-6.4.21",
        }
    }

    /// The size of the interface header in front of the union.
    pub fn header_size(self) -> usize {
        match self {
            Abi::Nxp6_4_11 => 40,
            Abi::St6_4_21 => 32,
        }
    }

    /// The offset of the union `u`.
    pub fn union_offset(self) -> usize {
        self.header_size()
    }

    /// The offset of `command` (u32).
    pub fn command_offset(self) -> usize {
        0
    }

    /// The offset of `hardwareType` (u32).
    pub fn hardware_type_offset(self) -> usize {
        4
    }

    /// The offset of `devIndex` (u32), NXP only.
    pub fn dev_index_offset(self) -> Option<usize> {
        match self {
            Abi::Nxp6_4_11 => Some(8),
            Abi::St6_4_21 => None,
        }
    }

    /// The offset of `coreIndex` (u32).
    pub fn core_index_offset(self) -> usize {
        match self {
            Abi::Nxp6_4_11 => 12,
            Abi::St6_4_21 => 8,
        }
    }

    /// The offset of `status` (i32, out).
    pub fn status_offset(self) -> usize {
        match self {
            Abi::Nxp6_4_11 => 16,
            Abi::St6_4_21 => 12,
        }
    }

    /// The offset of `engine` (u32).
    pub fn engine_offset(self) -> usize {
        match self {
            Abi::Nxp6_4_11 => 20,
            Abi::St6_4_21 => 16,
        }
    }

    /// The offset of `ignoreTLS` (u32).
    pub fn ignore_tls_offset(self) -> usize {
        match self {
            Abi::Nxp6_4_11 => 24,
            Abi::St6_4_21 => 20,
        }
    }

    /// The offset of `commitMutex` (u32).
    pub fn commit_mutex_offset(self) -> usize {
        match self {
            Abi::Nxp6_4_11 => 28,
            Abi::St6_4_21 => 24,
        }
    }

    /// The offset of `devCtxt` (u64), NXP only.
    pub fn dev_ctxt_offset(self) -> Option<usize> {
        match self {
            Abi::Nxp6_4_11 => Some(32),
            Abi::St6_4_21 => None,
        }
    }

    /// The buffer size this module sends: 64 for NXP (header plus the
    /// largest member used; the build accepts any size up to the full
    /// struct), exactly `sizeof(gcsHAL_INTERFACE)` = 376 for ST (the build
    /// refuses any other).
    pub fn buffer_size(self) -> usize {
        match self {
            Abi::Nxp6_4_11 => 64,
            Abi::St6_4_21 => 376,
        }
    }

    /// The `VERSION` reply this ABI belongs to, exactly.
    pub fn expected_version(self) -> Version {
        match self {
            Abi::Nxp6_4_11 => Version {
                major: 6,
                minor: 4,
                patch: 11,
                build: 1_190_909,
            },
            Abi::St6_4_21 => Version {
                major: 6,
                minor: 4,
                patch: 21,
                build: 1_058_597,
            },
        }
    }
}

impl fmt::Display for Abi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One `gcsHAL_INTERFACE` encoded for one ABI: header, union member, and
/// zeros up to the ABI's buffer size. One code path for both layouts.
#[derive(Debug, Clone)]
struct Interface {
    abi: Abi,
    buf: Vec<u8>,
}

impl Interface {
    fn new<M: Member>(abi: Abi, command: u32, hardware_type: u32, member: &M) -> Interface {
        Interface::sized(abi, command, hardware_type, member, abi.buffer_size())
    }

    /// As [`Interface::new`] with a buffer of exactly `size` bytes; `size`
    /// must hold the header and the member.
    fn sized<M: Member>(
        abi: Abi,
        command: u32,
        hardware_type: u32,
        member: &M,
        size: usize,
    ) -> Interface {
        let mut buf = vec![0u8; size];
        put_u32(&mut buf, abi.command_offset(), command);
        put_u32(&mut buf, abi.hardware_type_offset(), hardware_type);
        // devIndex, coreIndex, engine, ignoreTLS, commitMutex, devCtxt and
        // status stay 0.
        member.encode(&mut buf[abi.union_offset()..]);
        Interface { abi, buf }
    }

    fn status(&self) -> i32 {
        get_i32(&self.buf, self.abi.status_offset())
    }

    fn member<M: Member>(&self) -> M {
        M::decode(&self.buf[self.abi.union_offset()..])
    }
}

const _: () = assert!(40 + LARGEST_MEMBER <= 64);
const _: () = assert!(32 + LARGEST_MEMBER <= 376);

/// The transport of the one galcore ioctl: sends `buf` (one encoded
/// `gcsHAL_INTERFACE`, used for input and output) and returns once the
/// kernel answered. An `Err` means the ioctl itself failed (the command may
/// not have run); `Ok` says nothing about the command's `status`.
///
/// The real transport is [`Device`]; tests inject a fake.
pub trait Ioctl {
    /// One `ioctl(fd, 30000, &DRIVER_ARGS{buf, len, buf, len})`.
    fn call(&self, buf: &mut [u8]) -> io::Result<()>;
}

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

/// An open `/dev/galcore`: the real [`Ioctl`] transport.
#[derive(Debug)]
pub struct Device {
    file: File,
}

impl Device {
    /// Opens `path` `O_RDWR | O_CLOEXEC`.
    pub fn open(path: &Path) -> io::Result<Device> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(O_CLOEXEC)
            .open(path)?;
        Ok(Device { file })
    }
}

impl AsFd for Device {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }
}

impl Ioctl for Device {
    /// Restarts on `EINTR` (`gcvSTATUS_INTERRUPTED` becomes `-ERESTARTSYS`).
    /// A restart resends the same bytes; the kernel only writes out-fields
    /// (`status`, `VERSION`'s numbers, `CREATE`'s `id`, `fenceFD`), so the
    /// inputs of a resent command are unchanged.
    fn call(&self, buf: &mut [u8]) -> io::Result<()> {
        let len = buf.len() as u64;
        let ptr = buf.as_mut_ptr() as usize as u64;
        let mut args = DriverArgs {
            input_buffer: ptr,
            input_buffer_size: len,
            output_buffer: ptr,
            output_buffer_size: len,
        };
        loop {
            // SAFETY: `self.file` is open for the whole call. Request 30000
            // takes a `DRIVER_ARGS` (`#[repr(C)]`, 32 bytes, layout checked
            // in the tests); `args` is a live, exclusively borrowed local.
            // Its two user pointers are the address of `buf`, a live,
            // exclusively borrowed slice of exactly `len` bytes, so the
            // kernel's `copy_from_user`/`copy_to_user` of up to `len` bytes
            // stay inside it.
            let ret = unsafe {
                ioctl(
                    self.file.as_raw_fd(),
                    IOCTL_GCHAL_INTERFACE as Request,
                    &mut args as *mut DriverArgs,
                )
            };
            if ret >= 0 {
                return Ok(());
            }
            let err = io::Error::last_os_error();
            if err.kind() != io::ErrorKind::Interrupted {
                return Err(err);
            }
        }
    }
}

/// `O_CLOEXEC` (`custom_flags` takes the raw flag; std already ORs it in,
/// this keeps the flag explicit and the same on every Linux target).
const O_CLOEXEC: i32 = 0o2000000;

/// The step that failed. [`Step::as_str`] gives the names the harness puts
/// in its `galcore-*` reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Opening the node (`NotFound`, `PermissionDenied`, ...).
    Open,
    /// The `VERSION` probe ([`Cause::AbiUnknown`] when no form matched).
    Version,
    /// The `hardwareType` probe: neither 3D nor 3D2D answered `CREATE`.
    HwType,
    /// `USER_SIGNAL` `CREATE`.
    Create,
    /// `CREATE_NATIVE_FENCE` (a non-OK status: no native fence).
    NativeFence,
    /// `USER_SIGNAL` `SIGNAL`.
    Signal,
    /// `USER_SIGNAL` `DESTROY`.
    Destroy,
}

impl Step {
    /// The step's kebab-case name: `open`, `version`, `hw-type`, `create`,
    /// `native-fence`, `signal`, `destroy`.
    pub fn as_str(self) -> &'static str {
        match self {
            Step::Open => "open",
            Step::Version => "version",
            Step::HwType => "hw-type",
            Step::Create => "create",
            Step::NativeFence => "native-fence",
            Step::Signal => "signal",
            Step::Destroy => "destroy",
        }
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What one `VERSION` probe of one form got back.
#[derive(Debug)]
pub enum ProbeReply {
    /// The ioctl failed: the kernel refused the form.
    Refused(io::Error),
    /// The ioctl succeeded with a negative `status`.
    Status(i32),
    /// The ioctl and the status succeeded with this version.
    Version(Version),
}

impl fmt::Display for ProbeReply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProbeReply::Refused(e) => write!(f, "refused ({e})"),
            ProbeReply::Status(s) => write!(f, "status {s}"),
            ProbeReply::Version(v) => write!(f, "version {v}"),
        }
    }
}

/// Why a step failed.
#[derive(Debug)]
pub enum Cause {
    /// The ioctl (or the `open`) failed.
    Os(io::Error),
    /// The ioctl succeeded and the interface `status` is negative.
    Status(i32),
    /// No probe form gave its ABI's exact version. `nxp` is the NXP-form
    /// reply; `st` the ST-form reply, `None` when it was not sent (the NXP
    /// form was not refused).
    AbiUnknown {
        /// The NXP-form reply.
        nxp: ProbeReply,
        /// The ST-form reply, if sent.
        st: Option<ProbeReply>,
    },
    /// `CREATE_NATIVE_FENCE` reported OK but returned no descriptor.
    NoDescriptor,
    /// A probe call returned 0 but left this field as the probe preset it
    /// ([`PROBE_STATUS_SENTINEL`], [`PROBE_ID_SENTINEL`]): the driver
    /// rejected the command without writing it back (an early return of
    /// `gckDEVICE_Dispatch`, `K/gc_hal_kernel.c:5775-5793`,
    /// `G/k/gc_hal_kernel.c:5614-5632`), which a zero preset would show as
    /// success. `"status"` or `"id"`.
    Untouched(&'static str),
}

/// A failed step and why.
#[derive(Debug)]
pub struct GalcoreError {
    /// The step that failed.
    pub step: Step,
    /// Why.
    pub cause: Cause,
}

impl GalcoreError {
    fn os(step: Step) -> impl FnOnce(io::Error) -> GalcoreError {
        move |e| GalcoreError {
            step,
            cause: Cause::Os(e),
        }
    }

    /// The raw interface `status`, when the step failed on one.
    pub fn status(&self) -> Option<i32> {
        match &self.cause {
            Cause::Status(s) => Some(*s),
            _ => None,
        }
    }

    /// The OS error, when the step failed on one.
    pub fn os_error(&self) -> Option<&io::Error> {
        match &self.cause {
            Cause::Os(e) => Some(e),
            _ => None,
        }
    }

    /// Whether the `VERSION` probe found no known ABI.
    pub fn is_abi_unknown(&self) -> bool {
        matches!(self.cause, Cause::AbiUnknown { .. })
    }
}

impl fmt::Display for GalcoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.cause {
            Cause::Os(e) => write!(f, "{}: {e}", self.step),
            Cause::Status(s) => write!(f, "{}: status {s}", self.step),
            Cause::AbiUnknown { nxp, st } => {
                write!(f, "{}: unknown ABI (nxp form: {nxp}", self.step)?;
                match st {
                    Some(st) => write!(f, "; st form: {st})"),
                    None => write!(f, "; st form not sent)"),
                }
            }
            Cause::NoDescriptor => write!(f, "{}: no fence descriptor returned", self.step),
            Cause::Untouched(field) => {
                write!(
                    f,
                    "{}: {field} left as preset (silent rejection)",
                    self.step
                )
            }
        }
    }
}

impl std::error::Error for GalcoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.cause {
            Cause::Os(e) => Some(e),
            _ => None,
        }
    }
}

impl From<GalcoreError> for io::Error {
    fn from(e: GalcoreError) -> io::Error {
        let kind = match &e.cause {
            Cause::Os(os) => os.kind(),
            Cause::AbiUnknown { .. } => io::ErrorKind::Unsupported,
            _ => io::ErrorKind::Other,
        };
        io::Error::new(kind, e)
    }
}

/// Sends one command: the ioctl, then the status check.
fn command<T: Ioctl, M: Member>(
    dev: &T,
    abi: Abi,
    command: u32,
    hardware_type: u32,
    member: &M,
    step: Step,
) -> Result<M, GalcoreError> {
    let mut iface = Interface::new(abi, command, hardware_type, member);
    dev.call(&mut iface.buf).map_err(GalcoreError::os(step))?;
    let status = iface.status();
    if status < 0 {
        return Err(GalcoreError {
            step,
            cause: Cause::Status(status),
        });
    }
    Ok(iface.member())
}

/// The `status` the probe calls ([`try_hw_type`],
/// [`send_version_preset`]) preset before the ioctl, so that a reply the
/// driver did not write back is not read as `gcvSTATUS_OK` (0). Not a
/// `gceSTATUS` either build returns.
pub const PROBE_STATUS_SENTINEL: i32 = 0x5a5a_5a5a;

/// The `id` [`try_hw_type`] presets in `CREATE`, for the same reason. Not
/// an id either build hands out (they are small positive handles).
pub const PROBE_ID_SENTINEL: i32 = 0x7a7a_7a7a;

/// As [`command`], with `status` preset to [`PROBE_STATUS_SENTINEL`]: a
/// reply that leaves it there is [`Cause::Untouched`]`("status")`.
fn probe_command<T: Ioctl, M: Member>(
    dev: &T,
    abi: Abi,
    command: u32,
    hardware_type: u32,
    member: &M,
    step: Step,
) -> Result<M, GalcoreError> {
    let mut iface = Interface::new(abi, command, hardware_type, member);
    put_i32(&mut iface.buf, abi.status_offset(), PROBE_STATUS_SENTINEL);
    dev.call(&mut iface.buf).map_err(GalcoreError::os(step))?;
    let status = iface.status();
    let cause = if status == PROBE_STATUS_SENTINEL {
        Cause::Untouched("status")
    } else if status < 0 {
        Cause::Status(status)
    } else {
        return Ok(iface.member());
    };
    Err(GalcoreError { step, cause })
}

/// The `hardwareType` sent with `VERSION`, a device-level command
/// (`G/k/gc_hal_kernel.c:5593`, `K/gc_hal_kernel.c:5754`; design §4.3).
const VERSION_HW_TYPE: u32 = HARDWARE_3D;

/// The smallest buffer [`send_version_sized`] sends: the larger header
/// (NXP, 40 bytes) and `gcsHAL_VERSION` (16 bytes).
pub const VERSION_MIN_SIZE: usize = 56;

/// The largest buffer [`send_version_sized`] sends (a bound of this module,
/// far above both known `sizeof(gcsHAL_INTERFACE)`).
pub const VERSION_MAX_SIZE: usize = 4096;

/// The raw reply to one `VERSION` call, with the fields a probe reports:
/// the ioctl's return, its errno, the interface `status` and the version
/// numbers, the last two read at one ABI's offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionReply {
    /// The ioctl returned -1: the kernel refused the buffer. `errno` is the
    /// raw OS error (`None` for a transport error without one), `kind` its
    /// kind.
    Refused {
        /// The raw OS error.
        errno: Option<i32>,
        /// Its kind.
        kind: io::ErrorKind,
    },
    /// The ioctl returned 0: `status` and the union as the ABI reads them.
    Answered {
        /// The interface `status` (0 OK, negative failure).
        status: i32,
        /// The `gcsHAL_VERSION` numbers.
        version: Version,
    },
}

impl VersionReply {
    /// Whether the ioctl accepted the buffer (whatever the `status`).
    pub fn accepted(&self) -> bool {
        matches!(self, VersionReply::Answered { .. })
    }

    /// Whether the reply is `abi`'s exact version with an OK status.
    pub fn is_version_of(&self, abi: Abi) -> bool {
        matches!(self, VersionReply::Answered { status, version }
            if *status >= 0 && *version == abi.expected_version())
    }
}

impl From<VersionReply> for ProbeReply {
    fn from(reply: VersionReply) -> ProbeReply {
        match reply {
            VersionReply::Refused {
                errno: Some(errno), ..
            } => ProbeReply::Refused(io::Error::from_raw_os_error(errno)),
            VersionReply::Refused { errno: None, kind } => ProbeReply::Refused(kind.into()),
            VersionReply::Answered { status, .. } if status < 0 => ProbeReply::Status(status),
            VersionReply::Answered { version, .. } => ProbeReply::Version(version),
        }
    }
}

/// One `VERSION` call in `abi`'s form ([`Abi::buffer_size`] bytes).
pub fn send_version<T: Ioctl>(dev: &T, abi: Abi) -> VersionReply {
    send_version_sized(dev, abi, abi.buffer_size()).expect("both forms are in range")
}

/// One `VERSION` call with a buffer of exactly `size` bytes, its reply read
/// at `abi`'s offsets; the size scan of `drm-harness galcore-abi-probe`.
/// The bytes sent do not depend on `abi`: `command` (1) at 0,
/// `hardwareType` (3D) at 4, zeros elsewhere (the `VERSION` member is
/// output only), so the call is the same request on either build and only
/// its size differs. The buffer is allocated with `size` bytes and
/// [`Device`] passes its length, so the kernel is never told a size larger
/// than the buffer. `InvalidInput`, with nothing sent, when `size` is
/// outside [`VERSION_MIN_SIZE`]`..=`[`VERSION_MAX_SIZE`].
pub fn send_version_sized<T: Ioctl>(dev: &T, abi: Abi, size: usize) -> io::Result<VersionReply> {
    if !(VERSION_MIN_SIZE..=VERSION_MAX_SIZE).contains(&size) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "galcore: VERSION size {size} is outside {VERSION_MIN_SIZE}..={VERSION_MAX_SIZE}"
            ),
        ));
    }
    let mut iface = Interface::sized(
        abi,
        HAL_VERSION,
        VERSION_HW_TYPE,
        &HalVersion::default(),
        size,
    );
    Ok(match dev.call(&mut iface.buf) {
        Err(e) => VersionReply::Refused {
            errno: e.raw_os_error(),
            kind: e.kind(),
        },
        Ok(()) => VersionReply::Answered {
            status: iface.status(),
            version: iface.member::<HalVersion>().into(),
        },
    })
}

/// One `VERSION` call in `abi`'s form with `status` preset to
/// [`PROBE_STATUS_SENTINEL`]; the second value is whether the buffer came
/// back byte for byte as sent (the refusal check of `drm-harness
/// galcore-abi-probe`: a refused call must write nothing). An answered
/// call that does not write `status` shows the sentinel in the reply.
pub fn send_version_preset<T: Ioctl>(dev: &T, abi: Abi) -> (VersionReply, bool) {
    let mut iface = Interface::new(abi, HAL_VERSION, VERSION_HW_TYPE, &HalVersion::default());
    put_i32(&mut iface.buf, abi.status_offset(), PROBE_STATUS_SENTINEL);
    let sent = iface.buf.clone();
    let reply = match dev.call(&mut iface.buf) {
        Err(e) => VersionReply::Refused {
            errno: e.raw_os_error(),
            kind: e.kind(),
        },
        Ok(()) => VersionReply::Answered {
            status: iface.status(),
            version: iface.member::<HalVersion>().into(),
        },
    };
    (reply, iface.buf == sent)
}

/// What one `hardwareType` attempt of [`try_hw_type`] got.
#[derive(Debug)]
pub struct HwTypeAttempt {
    /// The `hardwareType` sent.
    pub hw_type: u32,
    /// `USER_SIGNAL` `CREATE`: the new id, or why it failed.
    pub create: Result<i32, GalcoreError>,
    /// `USER_SIGNAL` `DESTROY` of that id; `None` when `CREATE` failed.
    pub destroy: Option<Result<(), GalcoreError>>,
}

impl HwTypeAttempt {
    /// Whether `CREATE` and `DESTROY` both answered OK.
    pub fn answered(&self) -> bool {
        self.create.is_ok() && matches!(self.destroy, Some(Ok(())))
    }
}

/// One `hardwareType` probe on `dev` in `abi`'s form: `USER_SIGNAL`
/// `CREATE` (manual reset) with `hw_type`, then, if it gave an id,
/// `DESTROY` of that id with the same `hw_type`. No fence is made, so a
/// failed destroy leaves only a signal the driver destroys at close.
/// Both calls preset `status` to [`PROBE_STATUS_SENTINEL`] and `CREATE`
/// presets `id` to [`PROBE_ID_SENTINEL`]: a call that leaves either as
/// preset is a silent rejection ([`Cause::Untouched`]), not an answer.
pub fn try_hw_type<T: Ioctl>(dev: &T, abi: Abi, hw_type: u32) -> HwTypeAttempt {
    let signal = |member: HalUserSignal, step: Step| {
        probe_command(dev, abi, HAL_USER_SIGNAL, hw_type, &member, step)
    };
    let create = signal(
        HalUserSignal {
            command: USER_SIGNAL_CREATE,
            id: PROBE_ID_SENTINEL,
            manual_reset: 1,
            ..HalUserSignal::default()
        },
        Step::Create,
    )
    .and_then(|out| {
        if out.id == PROBE_ID_SENTINEL {
            Err(GalcoreError {
                step: Step::Create,
                cause: Cause::Untouched("id"),
            })
        } else {
            Ok(out.id)
        }
    });
    let destroy = create.as_ref().ok().map(|&id| {
        signal(
            HalUserSignal {
                command: USER_SIGNAL_DESTROY,
                id,
                ..HalUserSignal::default()
            },
            Step::Destroy,
        )
        .map(drop)
    });
    HwTypeAttempt {
        hw_type,
        create,
        destroy,
    }
}

/// The `VERSION` probe of design §5.3 on `dev`: the NXP form, then the ST
/// form only if the NXP form was refused. Returns the ABI and its version.
pub fn probe_abi<T: Ioctl>(dev: &T) -> Result<(Abi, Version), GalcoreError> {
    probe_abi_with(dev, |_, _| {})
}

/// [`probe_abi`], handing every form sent and its raw reply to `seen`, in
/// order (the NXP form, then the ST form if it was sent).
pub fn probe_abi_with<T: Ioctl>(
    dev: &T,
    mut seen: impl FnMut(Abi, &VersionReply),
) -> Result<(Abi, Version), GalcoreError> {
    let mut send = |abi: Abi| -> ProbeReply {
        let reply = send_version(dev, abi);
        seen(abi, &reply);
        reply.into()
    };
    let nxp = send(Abi::Nxp6_4_11);
    match nxp {
        ProbeReply::Version(v) if v == Abi::Nxp6_4_11.expected_version() => {
            return Ok((Abi::Nxp6_4_11, v))
        }
        ProbeReply::Refused(_) => {}
        // Dispatched by a build that took the NXP form: never send it the
        // ST form.
        _ => {
            return Err(GalcoreError {
                step: Step::Version,
                cause: Cause::AbiUnknown { nxp, st: None },
            })
        }
    }
    let st = send(Abi::St6_4_21);
    match st {
        ProbeReply::Version(v) if v == Abi::St6_4_21.expected_version() => Ok((Abi::St6_4_21, v)),
        _ => Err(GalcoreError {
            step: Step::Version,
            cause: Cause::AbiUnknown { nxp, st: Some(st) },
        }),
    }
}

/// One `/dev/galcore` client after the ABI and `hardwareType` probes.
/// Dropping it closes the fd; the driver then destroys this process's
/// signals, but a fence made on an unset signal stays unsignalled (design
/// §4.6): set every signal before dropping.
#[derive(Debug)]
pub struct Galcore<T: Ioctl = Device> {
    dev: T,
    abi: Abi,
    version: Version,
    hw_type: u32,
}

impl Galcore<Device> {
    /// Opens `path` and runs the `VERSION` and `hardwareType` probes.
    pub fn open(path: &Path) -> Result<Galcore<Device>, GalcoreError> {
        let dev = Device::open(path).map_err(GalcoreError::os(Step::Open))?;
        Galcore::with_device(dev)
    }
}

impl<T: Ioctl> Galcore<T> {
    /// Runs the `VERSION` probe ([`probe_abi`]) and the `hardwareType`
    /// probe on an already open transport.
    pub fn with_device(mut dev: T) -> Result<Galcore<T>, GalcoreError> {
        let (abi, version) = probe_abi(&dev)?;
        let mut last = None;
        for hw_type in HW_TYPE_PROBE_ORDER {
            let probe = Galcore {
                dev,
                abi,
                version,
                hw_type,
            };
            match probe.user_signal_create() {
                Ok(id) => {
                    probe.user_signal_destroy(id)?;
                    return Ok(probe);
                }
                Err(e) => {
                    last = Some(e.cause);
                    dev = probe.dev;
                }
            }
        }
        Err(GalcoreError {
            step: Step::HwType,
            cause: last.expect("the probe order is not empty"),
        })
    }

    /// The ABI the probe found.
    pub fn abi(&self) -> Abi {
        self.abi
    }

    /// `major.minor.patch` of the `VERSION` reply.
    pub fn version(&self) -> (i32, i32, i32) {
        (self.version.major, self.version.minor, self.version.patch)
    }

    /// The build number of the `VERSION` reply.
    pub fn build(&self) -> u32 {
        self.version.build
    }

    /// The `hardwareType` that answered the probe: [`HARDWARE_3D`] or
    /// [`HARDWARE_3D2D`].
    pub fn hw_type(&self) -> u32 {
        self.hw_type
    }

    /// The transport.
    pub fn device(&self) -> &T {
        &self.dev
    }

    fn user_signal(
        &self,
        member: HalUserSignal,
        step: Step,
    ) -> Result<HalUserSignal, GalcoreError> {
        command(
            &self.dev,
            self.abi,
            HAL_USER_SIGNAL,
            self.hw_type,
            &member,
            step,
        )
    }

    /// `USER_SIGNAL` `CREATE` with `manualReset = 1`; returns the new id.
    pub fn user_signal_create(&self) -> Result<i32, GalcoreError> {
        let out = self.user_signal(
            HalUserSignal {
                command: USER_SIGNAL_CREATE,
                manual_reset: 1,
                ..HalUserSignal::default()
            },
            Step::Create,
        )?;
        Ok(out.id)
    }

    /// `CREATE_NATIVE_FENCE` on signal `id`: the `sync_file`. Make it while
    /// the signal is unset, and only one per signal.
    pub fn native_fence(&self, id: i32) -> Result<OwnedFd, GalcoreError> {
        let out = command(
            &self.dev,
            self.abi,
            HAL_CREATE_NATIVE_FENCE,
            self.hw_type,
            &HalCreateNativeFence {
                signal: id as u32 as u64,
                fence_fd: -1,
                pad: 0,
            },
            Step::NativeFence,
        )?;
        if out.fence_fd < 0 {
            return Err(GalcoreError {
                step: Step::NativeFence,
                cause: Cause::NoDescriptor,
            });
        }
        // SAFETY: the command succeeded (ioctl and status), and on success
        // `gckOS_CreateNativeFence` installs `fenceFD` as a new descriptor
        // of this process (`sync_file_create`, `fd_install`;
        // `G/os/gc_hal_kernel_os.c:6661-6716`,
        // `O/gc_hal_kernel_os.c:6652-6700`) that nothing else owns.
        Ok(unsafe { OwnedFd::from_raw_fd(out.fence_fd) })
    }

    /// `USER_SIGNAL` `SIGNAL` with `state = 1` on `id`: sets the signal,
    /// which signals its fence synchronously in the ioctl.
    pub fn user_signal_set(&self, id: i32) -> Result<(), GalcoreError> {
        self.user_signal(
            HalUserSignal {
                command: USER_SIGNAL_SIGNAL,
                id,
                state: 1,
                ..HalUserSignal::default()
            },
            Step::Signal,
        )
        .map(drop)
    }

    /// `USER_SIGNAL` `DESTROY` on `id`.
    pub fn user_signal_destroy(&self, id: i32) -> Result<(), GalcoreError> {
        self.user_signal(
            HalUserSignal {
                command: USER_SIGNAL_DESTROY,
                id,
                ..HalUserSignal::default()
            },
            Step::Destroy,
        )
        .map(drop)
    }

    /// Sets each of `ids` in order, going on past failures; one result per
    /// id. For orphan recovery (design §4.6): the driver looks the id up in
    /// its global table with no owner check, so this works on ids another
    /// (killed) process created (`inferred`, `not measured`). Never pass an
    /// id this harness did not create: another client (weston on the STM32)
    /// has its own.
    pub fn set_ids(&self, ids: &[i32]) -> SetResults {
        ids.iter()
            .map(|&id| (id, self.user_signal_set(id)))
            .collect()
    }
}

/// One `(id, result)` per id of [`Galcore::set_ids`], in order.
pub type SetResults = Vec<(i32, Result<(), GalcoreError>)>;

/// Orphan recovery: opens `path` ([`Galcore::open`], including its probes)
/// and sets each of `ids` ([`Galcore::set_ids`]). The outer error is the
/// open; the inner results are one per id.
pub fn release_signal_ids(path: &Path, ids: &[i32]) -> Result<SetResults, GalcoreError> {
    Ok(Galcore::open(path)?.set_ids(ids))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::mem::align_of;
    use std::os::fd::IntoRawFd;
    use std::path::PathBuf;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "composition-fd-galcore-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_members_have_the_kernel_layout() {
        assert_eq!(size_of::<DriverArgs>(), 32);
        assert_eq!(offset_of!(DriverArgs, input_buffer), 0);
        assert_eq!(offset_of!(DriverArgs, input_buffer_size), 8);
        assert_eq!(offset_of!(DriverArgs, output_buffer), 16);
        assert_eq!(offset_of!(DriverArgs, output_buffer_size), 24);

        assert_eq!(size_of::<HalVersion>(), 16);
        assert_eq!(offset_of!(HalVersion, major), 0);
        assert_eq!(offset_of!(HalVersion, minor), 4);
        assert_eq!(offset_of!(HalVersion, patch), 8);
        assert_eq!(offset_of!(HalVersion, build), 12);

        assert_eq!(size_of::<HalUserSignal>(), 24);
        assert_eq!(offset_of!(HalUserSignal, command), 0);
        assert_eq!(offset_of!(HalUserSignal, id), 4);
        assert_eq!(offset_of!(HalUserSignal, manual_reset), 8);
        assert_eq!(offset_of!(HalUserSignal, wait), 12);
        assert_eq!(offset_of!(HalUserSignal, state), 16);
        assert_eq!(offset_of!(HalUserSignal, status), 20);

        assert_eq!(size_of::<HalCreateNativeFence>(), 16);
        assert_eq!(align_of::<HalCreateNativeFence>(), 8);
        assert_eq!(offset_of!(HalCreateNativeFence, signal), 0);
        assert_eq!(offset_of!(HalCreateNativeFence, fence_fd), 8);
    }

    #[test]
    fn the_nxp_abi_has_the_section_4_3_layout() {
        let a = Abi::Nxp6_4_11;
        assert_eq!(a.name(), "nxp-6.4.11");
        assert_eq!(a.header_size(), 40);
        assert_eq!(a.union_offset(), 40);
        assert_eq!(a.command_offset(), 0);
        assert_eq!(a.hardware_type_offset(), 4);
        assert_eq!(a.dev_index_offset(), Some(8));
        assert_eq!(a.core_index_offset(), 12);
        assert_eq!(a.status_offset(), 16);
        assert_eq!(a.engine_offset(), 20);
        assert_eq!(a.ignore_tls_offset(), 24);
        assert_eq!(a.commit_mutex_offset(), 28);
        assert_eq!(a.dev_ctxt_offset(), Some(32));
        assert_eq!(a.buffer_size(), 64);
        assert!(a.buffer_size() <= NXP_FULL_INTERFACE_SIZE);
        assert!(a.union_offset() + LARGEST_MEMBER <= a.buffer_size());
        assert_eq!(
            a.expected_version(),
            Version {
                major: 6,
                minor: 4,
                patch: 11,
                build: 1190909
            }
        );
    }

    #[test]
    fn the_st_abi_has_the_section_5_3_layout() {
        let a = Abi::St6_4_21;
        assert_eq!(a.name(), "st-6.4.21");
        assert_eq!(a.header_size(), 32);
        assert_eq!(a.union_offset(), 32);
        assert_eq!(a.command_offset(), 0);
        assert_eq!(a.hardware_type_offset(), 4);
        assert_eq!(a.dev_index_offset(), None);
        assert_eq!(a.core_index_offset(), 8);
        assert_eq!(a.status_offset(), 12);
        assert_eq!(a.engine_offset(), 16);
        assert_eq!(a.ignore_tls_offset(), 20);
        assert_eq!(a.commit_mutex_offset(), 24);
        assert_eq!(a.dev_ctxt_offset(), None);
        assert_eq!(a.buffer_size(), 376);
        assert_eq!(
            a.expected_version(),
            Version {
                major: 6,
                minor: 4,
                patch: 21,
                build: 1058597
            }
        );
    }

    #[test]
    fn the_command_codes_match_the_enums() {
        assert_eq!(IOCTL_GCHAL_INTERFACE, 30000);
        assert_eq!(IOCTL_GCHAL_INTERFACE as Request as u32, 30000);
        assert_eq!(HAL_VERSION, 1);
        assert_eq!(HAL_USER_SIGNAL, 20);
        assert_eq!(HAL_CREATE_NATIVE_FENCE, 37);
        assert_eq!(USER_SIGNAL_CREATE, 0);
        assert_eq!(USER_SIGNAL_DESTROY, 1);
        assert_eq!(USER_SIGNAL_SIGNAL, 2);
        assert_eq!(HARDWARE_3D2D, 1);
        assert_eq!(HARDWARE_3D, 2);
        assert_eq!(HW_TYPE_PROBE_ORDER, [2, 1]);
        assert_eq!(Abi::PROBE_ORDER, [Abi::Nxp6_4_11, Abi::St6_4_21]);
    }

    #[test]
    fn the_encoder_puts_each_field_at_its_abi_offset() {
        for (abi, union, status, len) in
            [(Abi::Nxp6_4_11, 40, 16, 64), (Abi::St6_4_21, 32, 12, 376)]
        {
            let sig = HalUserSignal {
                command: USER_SIGNAL_SIGNAL,
                id: 0x1234,
                manual_reset: 1,
                wait: 7,
                state: 1,
                status: -3,
            };
            let mut iface = Interface::new(abi, HAL_USER_SIGNAL, HARDWARE_3D2D, &sig);
            assert_eq!(iface.buf.len(), len);
            assert_eq!(get_u32(&iface.buf, 0), HAL_USER_SIGNAL);
            assert_eq!(get_u32(&iface.buf, 4), HARDWARE_3D2D);
            assert!(iface.buf[8..union].iter().all(|&b| b == 0), "{abi}");
            assert_eq!(get_u32(&iface.buf, union), USER_SIGNAL_SIGNAL);
            assert_eq!(get_i32(&iface.buf, union + 4), 0x1234);
            assert_eq!(get_i32(&iface.buf, union + 8), 1);
            assert_eq!(get_u32(&iface.buf, union + 12), 7);
            assert_eq!(get_i32(&iface.buf, union + 16), 1);
            assert_eq!(get_i32(&iface.buf, union + 20), -3);
            assert!(iface.buf[union + 24..].iter().all(|&b| b == 0));
            assert_eq!(iface.member::<HalUserSignal>(), sig);
            put_i32(&mut iface.buf, status, -7);
            assert_eq!(iface.status(), -7);

            let fence = HalCreateNativeFence {
                signal: 9,
                fence_fd: -1,
                pad: 0,
            };
            let iface = Interface::new(abi, HAL_CREATE_NATIVE_FENCE, HARDWARE_3D, &fence);
            assert_eq!(get_u64(&iface.buf, union), 9);
            assert_eq!(get_i32(&iface.buf, union + 8), -1);
            assert_eq!(iface.member::<HalCreateNativeFence>(), fence);

            let v = HalVersion {
                major: 6,
                minor: 4,
                patch: 21,
                build: 1058597,
            };
            let iface = Interface::new(abi, HAL_VERSION, HARDWARE_3D, &v);
            assert_eq!(get_i32(&iface.buf, union + 8), 21);
            assert_eq!(iface.member::<HalVersion>(), v);
        }
    }

    #[test]
    fn the_steps_have_their_names() {
        for (step, name) in [
            (Step::Open, "open"),
            (Step::Version, "version"),
            (Step::HwType, "hw-type"),
            (Step::Create, "create"),
            (Step::NativeFence, "native-fence"),
            (Step::Signal, "signal"),
            (Step::Destroy, "destroy"),
        ] {
            assert_eq!(step.as_str(), name);
            assert_eq!(step.to_string(), name);
        }
    }

    /// What a fake kernel saw in one call.
    #[derive(Debug, Clone, PartialEq, Eq)]
    struct Sent {
        len: usize,
        command: u32,
        hw_type: u32,
        /// `USER_SIGNAL`'s subcommand and id, or `CREATE_NATIVE_FENCE`'s
        /// signal (as `id`).
        sub: Option<(u32, i32)>,
    }

    /// A fake galcore build. It decodes with its own hard-coded offsets,
    /// independent of [`Abi`].
    #[derive(Debug)]
    struct Fake {
        /// `Some(full)`: NXP rule, any size up to `full`; `None`: ST rule,
        /// exactly 376.
        nxp_full: Option<usize>,
        version: (i32, i32, i32, u32),
        version_status: i32,
        hw_types: Vec<u32>,
        /// `USER_SIGNAL` with these types returns 0 and writes nothing
        /// (the early returns of `gckDEVICE_Dispatch`).
        silent_types: Vec<u32>,
        /// `CREATE` writes the status but not the id.
        create_keeps_id: bool,
        fence_fd_ok: bool,
        fence_status: i32,
        failing_set: Vec<i32>,
        next_id: RefCell<i32>,
        sent: RefCell<Vec<Sent>>,
    }

    impl Fake {
        fn nxp() -> Fake {
            Fake {
                nxp_full: Some(NXP_FULL_INTERFACE_SIZE),
                version: (6, 4, 11, 1190909),
                version_status: 0,
                hw_types: vec![HARDWARE_3D],
                silent_types: vec![],
                create_keeps_id: false,
                fence_fd_ok: true,
                fence_status: 0,
                failing_set: vec![],
                next_id: RefCell::new(100),
                sent: RefCell::new(vec![]),
            }
        }
        fn st() -> Fake {
            Fake {
                nxp_full: None,
                version: (6, 4, 21, 1058597),
                ..Fake::nxp()
            }
        }
        fn sent(&self) -> Vec<Sent> {
            self.sent.borrow().clone()
        }
    }

    const EINVAL: i32 = 22;
    const ENOTTY: i32 = 25;

    impl Ioctl for Fake {
        fn call(&self, buf: &mut [u8]) -> io::Result<()> {
            let (union, status_at) = match self.nxp_full {
                Some(full) => {
                    if buf.len() > full {
                        return Err(io::Error::from_raw_os_error(ENOTTY));
                    }
                    (40, 16)
                }
                None => {
                    if buf.len() != 376 {
                        return Err(io::Error::from_raw_os_error(EINVAL));
                    }
                    (32, 12)
                }
            };
            let command = get_u32(buf, 0);
            let hw_type = get_u32(buf, 4);
            let mut sent = Sent {
                len: buf.len(),
                command,
                hw_type,
                sub: None,
            };
            let mut status = 0;
            match command {
                HAL_VERSION => {
                    let (a, b, c, d) = self.version;
                    put_i32(buf, union, a);
                    put_i32(buf, union + 4, b);
                    put_i32(buf, union + 8, c);
                    put_u32(buf, union + 12, d);
                    status = self.version_status;
                }
                HAL_USER_SIGNAL => {
                    let sub = get_u32(buf, union);
                    let id = get_i32(buf, union + 4);
                    sent.sub = Some((sub, id));
                    if self.silent_types.contains(&hw_type) {
                        self.sent.borrow_mut().push(sent);
                        return Ok(());
                    }
                    if !self.hw_types.contains(&hw_type) {
                        status = -13;
                    } else if sub == USER_SIGNAL_CREATE {
                        assert_eq!(get_i32(buf, union + 8), 1, "manualReset");
                        if !self.create_keeps_id {
                            let mut next = self.next_id.borrow_mut();
                            put_i32(buf, union + 4, *next);
                            *next += 1;
                        }
                    } else if sub == USER_SIGNAL_SIGNAL {
                        assert_eq!(get_i32(buf, union + 16), 1, "state");
                        if self.failing_set.contains(&id) {
                            status = -1;
                        }
                    }
                }
                HAL_CREATE_NATIVE_FENCE => {
                    sent.sub = Some((0, get_u64(buf, union) as i32));
                    status = self.fence_status;
                    let fd = if self.fence_fd_ok && status == 0 {
                        File::open("/dev/null").unwrap().into_raw_fd()
                    } else {
                        -1
                    };
                    put_i32(buf, union + 8, fd);
                }
                other => panic!("the fake got command {other}"),
            }
            put_i32(buf, status_at, status);
            self.sent.borrow_mut().push(sent);
            Ok(())
        }
    }

    #[test]
    fn the_nxp_build_answers_the_first_form_and_never_sees_the_st_form() {
        let g = Galcore::with_device(Fake::nxp()).expect("nxp");
        assert_eq!(g.abi(), Abi::Nxp6_4_11);
        assert_eq!(g.version(), (6, 4, 11));
        assert_eq!(g.build(), 1190909);
        assert_eq!(g.hw_type(), HARDWARE_3D);
        let id = g.user_signal_create().unwrap();
        let fence = g.native_fence(id).unwrap();
        drop(fence);
        g.user_signal_set(id).unwrap();
        g.user_signal_destroy(id).unwrap();
        let sent = g.device().sent();
        assert_eq!(
            sent,
            vec![
                Sent {
                    len: 64,
                    command: HAL_VERSION,
                    hw_type: HARDWARE_3D,
                    sub: None
                },
                Sent {
                    len: 64,
                    command: HAL_USER_SIGNAL,
                    hw_type: HARDWARE_3D,
                    sub: Some((USER_SIGNAL_CREATE, 0))
                },
                Sent {
                    len: 64,
                    command: HAL_USER_SIGNAL,
                    hw_type: HARDWARE_3D,
                    sub: Some((USER_SIGNAL_DESTROY, 100))
                },
                Sent {
                    len: 64,
                    command: HAL_USER_SIGNAL,
                    hw_type: HARDWARE_3D,
                    sub: Some((USER_SIGNAL_CREATE, 0))
                },
                Sent {
                    len: 64,
                    command: HAL_CREATE_NATIVE_FENCE,
                    hw_type: HARDWARE_3D,
                    sub: Some((0, 101))
                },
                Sent {
                    len: 64,
                    command: HAL_USER_SIGNAL,
                    hw_type: HARDWARE_3D,
                    sub: Some((USER_SIGNAL_SIGNAL, 101))
                },
                Sent {
                    len: 64,
                    command: HAL_USER_SIGNAL,
                    hw_type: HARDWARE_3D,
                    sub: Some((USER_SIGNAL_DESTROY, 101))
                },
            ]
        );
        assert!(sent.iter().all(|s| s.len != 376), "never the ST form");
    }

    #[test]
    fn the_st_build_refuses_the_nxp_form_then_answers_the_st_form() {
        let g = Galcore::with_device(Fake::st()).expect("st");
        assert_eq!(g.abi(), Abi::St6_4_21);
        assert_eq!(g.version(), (6, 4, 21));
        assert_eq!(g.build(), 1058597);
        let id = g.user_signal_create().unwrap();
        g.native_fence(id).unwrap();
        g.user_signal_set(id).unwrap();
        // The refused NXP form never reaches the fake's log; every call it
        // dispatched is the 376-byte ST form.
        let sent = g.device().sent();
        assert_eq!(sent[0].command, HAL_VERSION);
        assert!(sent.iter().all(|s| s.len == 376));
        assert_eq!(sent.len(), 6);
    }

    #[test]
    fn a_wrong_version_in_the_nxp_form_stops_the_probe() {
        let mut fake = Fake::nxp();
        fake.version = (6, 4, 21, 1058597);
        let err = Galcore::with_device(fake).expect_err("unknown");
        assert_eq!(err.step, Step::Version);
        assert!(err.is_abi_unknown(), "{err}");
        match &err.cause {
            Cause::AbiUnknown {
                nxp: ProbeReply::Version(v),
                st: None,
            } => assert_eq!(v.patch, 21),
            other => panic!("{other:?}"),
        }
        assert!(err.to_string().contains("st form not sent"), "{err}");
    }

    #[test]
    fn a_failed_status_in_the_nxp_form_stops_the_probe() {
        let mut fake = Fake::nxp();
        fake.version_status = -1;
        let dev = fake;
        let err = probe_abi(&dev).expect_err("unknown");
        assert!(matches!(
            err.cause,
            Cause::AbiUnknown {
                nxp: ProbeReply::Status(-1),
                st: None
            }
        ));
        assert_eq!(dev.sent().len(), 1, "nothing more is sent");
    }

    #[test]
    fn a_wrong_version_in_the_st_form_is_abi_unknown() {
        let mut fake = Fake::st();
        fake.version = (6, 4, 22, 1058597);
        let dev = fake;
        let err = probe_abi(&dev).expect_err("unknown");
        assert!(matches!(
            err.cause,
            Cause::AbiUnknown {
                nxp: ProbeReply::Refused(_),
                st: Some(ProbeReply::Version(_))
            }
        ));
        assert_eq!(dev.sent().len(), 1, "only the ST form was dispatched");
    }

    #[test]
    fn a_build_that_refuses_both_forms_is_abi_unknown() {
        let mut fake = Fake::nxp();
        fake.nxp_full = Some(48);
        let dev = fake;
        let err = probe_abi(&dev).expect_err("unknown");
        assert!(matches!(
            err.cause,
            Cause::AbiUnknown {
                nxp: ProbeReply::Refused(_),
                st: Some(ProbeReply::Refused(_))
            }
        ));
        assert!(dev.sent().is_empty());
    }

    #[test]
    fn the_hw_type_probe_falls_back_to_3d2d() {
        let mut fake = Fake::st();
        fake.hw_types = vec![HARDWARE_3D2D];
        let g = Galcore::with_device(fake).expect("3d2d");
        assert_eq!(g.hw_type(), HARDWARE_3D2D);
        let subs: Vec<_> = g.device().sent()[1..]
            .iter()
            .map(|s| (s.hw_type, s.sub))
            .collect();
        assert_eq!(
            subs,
            vec![
                (HARDWARE_3D, Some((USER_SIGNAL_CREATE, 0))),
                (HARDWARE_3D2D, Some((USER_SIGNAL_CREATE, 0))),
                (HARDWARE_3D2D, Some((USER_SIGNAL_DESTROY, 100))),
            ]
        );
        g.user_signal_create().unwrap();
        assert_eq!(g.device().sent().last().unwrap().hw_type, HARDWARE_3D2D);
    }

    #[test]
    fn no_answering_hw_type_is_a_hw_type_error_with_the_status() {
        let mut fake = Fake::nxp();
        fake.hw_types = vec![];
        let err = Galcore::with_device(fake).expect_err("none");
        assert_eq!(err.step, Step::HwType);
        assert_eq!(err.status(), Some(-13));
    }

    #[test]
    fn a_failed_native_fence_carries_its_step_and_status() {
        let mut fake = Fake::nxp();
        fake.fence_status = -2;
        let g = Galcore::with_device(fake).unwrap();
        let id = g.user_signal_create().unwrap();
        let err = g.native_fence(id).expect_err("no fence");
        assert_eq!(err.step, Step::NativeFence);
        assert_eq!(err.status(), Some(-2));
        assert_eq!(io::Error::from(err).kind(), io::ErrorKind::Other);
    }

    #[test]
    fn an_ok_native_fence_without_a_descriptor_is_an_error() {
        let mut fake = Fake::nxp();
        fake.fence_fd_ok = false;
        let g = Galcore::with_device(fake).unwrap();
        let err = g.native_fence(7).expect_err("no fd");
        assert_eq!(err.step, Step::NativeFence);
        assert!(matches!(err.cause, Cause::NoDescriptor));
        assert_eq!(err.status(), None);
    }

    #[test]
    fn set_ids_sets_every_id_in_order_past_failures() {
        let mut fake = Fake::st();
        fake.failing_set = vec![5];
        let g = Galcore::with_device(fake).unwrap();
        let before = g.device().sent().len();
        let results = g.set_ids(&[4, 5, 6]);
        assert_eq!(results.len(), 3);
        assert!(results[0].1.is_ok());
        let e = results[1].1.as_ref().expect_err("5 fails");
        assert_eq!((e.step, e.status()), (Step::Signal, Some(-1)));
        assert!(results[2].1.is_ok());
        let sets: Vec<_> = g.device().sent()[before..].iter().map(|s| s.sub).collect();
        assert_eq!(
            sets,
            vec![
                Some((USER_SIGNAL_SIGNAL, 4)),
                Some((USER_SIGNAL_SIGNAL, 5)),
                Some((USER_SIGNAL_SIGNAL, 6)),
            ]
        );
    }

    #[test]
    fn opening_a_missing_path_is_an_open_error() {
        let dir = scratch("missing");
        let err = Galcore::open(&dir.join("absent")).expect_err("missing");
        assert_eq!(err.step, Step::Open);
        assert_eq!(err.os_error().unwrap().kind(), io::ErrorKind::NotFound);
        let err = release_signal_ids(&dir.join("absent"), &[1]).expect_err("missing");
        assert_eq!(err.step, Step::Open);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_regular_file_refuses_both_forms() {
        let dir = scratch("regular");
        let path = dir.join("file");
        std::fs::write(&path, b"").unwrap();
        let err = Galcore::open(&path).expect_err("not galcore");
        assert_eq!(err.step, Step::Version);
        match &err.cause {
            Cause::AbiUnknown {
                nxp: ProbeReply::Refused(a),
                st: Some(ProbeReply::Refused(b)),
            } => {
                assert_eq!(a.raw_os_error(), Some(ENOTTY));
                assert_eq!(b.raw_os_error(), Some(ENOTTY));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(io::Error::from(err).kind(), io::ErrorKind::Unsupported);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn version_sizes_outside_the_bounds_are_not_sent() {
        let dev = Fake::nxp();
        for size in [0, 8, VERSION_MIN_SIZE - 1, VERSION_MAX_SIZE + 1] {
            let err = send_version_sized(&dev, Abi::Nxp6_4_11, size).expect_err("out of range");
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "{size}");
        }
        assert!(dev.sent().is_empty());
        assert!(send_version_sized(&dev, Abi::Nxp6_4_11, VERSION_MIN_SIZE)
            .unwrap()
            .accepted());
        assert!(!send_version_sized(&dev, Abi::Nxp6_4_11, VERSION_MAX_SIZE)
            .unwrap()
            .accepted());
    }

    #[test]
    fn the_size_scan_bytes_do_not_depend_on_the_abi() {
        for size in [VERSION_MIN_SIZE, 64, 376, 384, 512] {
            let v = HalVersion::default();
            let a = Interface::sized(Abi::Nxp6_4_11, HAL_VERSION, VERSION_HW_TYPE, &v, size);
            let b = Interface::sized(Abi::St6_4_21, HAL_VERSION, VERSION_HW_TYPE, &v, size);
            assert_eq!(a.buf, b.buf, "{size}");
            assert_eq!(a.buf.len(), size);
        }
    }

    #[test]
    fn the_st_build_accepts_only_376_and_the_nxp_build_up_to_384() {
        let st = Fake::st();
        let nxp = Fake::nxp();
        for size in (64..=512).step_by(8) {
            let r = send_version_sized(&st, Abi::St6_4_21, size).unwrap();
            assert_eq!(r.accepted(), size == 376, "st {size}");
            if size == 376 {
                assert!(r.is_version_of(Abi::St6_4_21));
            } else {
                assert_eq!(
                    r,
                    VersionReply::Refused {
                        errno: Some(EINVAL),
                        kind: io::ErrorKind::InvalidInput
                    }
                );
            }
            let r = send_version_sized(&nxp, Abi::Nxp6_4_11, size).unwrap();
            assert_eq!(r.accepted(), size <= 384, "nxp {size}");
            assert_eq!(r.is_version_of(Abi::Nxp6_4_11), size <= 384);
        }
        assert!(st.sent().iter().all(|s| s.len == 376));
        assert_eq!(st.sent().len(), 1);
        assert_eq!(nxp.sent().len(), (64..=384).step_by(8).count());
    }

    #[test]
    fn probe_abi_with_reports_every_form_sent() {
        let mut seen = vec![];
        let (abi, _) = probe_abi_with(&Fake::st(), |a, r| seen.push((a, *r))).unwrap();
        assert_eq!(abi, Abi::St6_4_21);
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[0].0, Abi::Nxp6_4_11);
        assert!(!seen[0].1.accepted());
        assert_eq!(seen[1].0, Abi::St6_4_21);
        assert!(seen[1].1.is_version_of(Abi::St6_4_21));

        let mut seen = vec![];
        let (abi, _) = probe_abi_with(&Fake::nxp(), |a, r| seen.push((a, *r))).unwrap();
        assert_eq!(abi, Abi::Nxp6_4_11);
        assert_eq!(seen.len(), 1, "the NXP build never sees the ST form");
        assert_eq!(
            seen[0],
            (
                Abi::Nxp6_4_11,
                VersionReply::Answered {
                    status: 0,
                    version: Abi::Nxp6_4_11.expected_version()
                }
            )
        );
    }

    #[test]
    fn try_hw_type_creates_and_destroys_or_reports_the_failure() {
        let mut fake = Fake::st();
        fake.hw_types = vec![HARDWARE_3D2D];
        let a = try_hw_type(&fake, Abi::St6_4_21, HARDWARE_3D);
        assert!(!a.answered());
        assert_eq!(a.create.as_ref().unwrap_err().status(), Some(-13));
        assert!(a.destroy.is_none());
        let b = try_hw_type(&fake, Abi::St6_4_21, HARDWARE_3D2D);
        assert!(b.answered());
        assert_eq!(*b.create.as_ref().unwrap(), 100);
        let subs: Vec<_> = fake.sent().iter().map(|s| (s.hw_type, s.sub)).collect();
        assert_eq!(
            subs,
            vec![
                (HARDWARE_3D, Some((USER_SIGNAL_CREATE, PROBE_ID_SENTINEL))),
                (HARDWARE_3D2D, Some((USER_SIGNAL_CREATE, PROBE_ID_SENTINEL))),
                (HARDWARE_3D2D, Some((USER_SIGNAL_DESTROY, 100))),
            ]
        );
        assert!(fake.sent().iter().all(|s| s.len == 376));
    }

    #[test]
    fn try_hw_type_sees_a_silent_rejection_through_the_sentinels() {
        // Status left as preset: a zero preset would read as OK.
        let mut fake = Fake::nxp();
        fake.silent_types = vec![HARDWARE_3D];
        let a = try_hw_type(&fake, Abi::Nxp6_4_11, HARDWARE_3D);
        assert!(!a.answered());
        let e = a.create.unwrap_err();
        assert_eq!(e.step, Step::Create);
        assert!(matches!(e.cause, Cause::Untouched("status")), "{e}");
        assert!(a.destroy.is_none());
        // Status written OK but id left as preset: no id to destroy.
        let mut fake = Fake::st();
        fake.create_keeps_id = true;
        let b = try_hw_type(&fake, Abi::St6_4_21, HARDWARE_3D);
        assert!(matches!(
            b.create.unwrap_err().cause,
            Cause::Untouched("id")
        ));
        assert!(b.destroy.is_none());
        assert_eq!(fake.sent().len(), 1);
    }

    #[test]
    fn send_version_preset_reports_an_untouched_refusal() {
        let st = Fake::st();
        let (r, untouched) = send_version_preset(&st, Abi::Nxp6_4_11);
        assert!(!r.accepted());
        assert!(untouched);
        let (r, untouched) = send_version_preset(&st, Abi::St6_4_21);
        assert!(r.is_version_of(Abi::St6_4_21));
        assert!(!untouched);
    }

    /// Real kernel round trip. Needs `/dev/galcore` that the user can open;
    /// no GPU job runs. Run by hand with
    /// `cargo test -p composition-fd galcore -- --ignored`.
    #[test]
    #[ignore = "needs /dev/galcore"]
    fn a_native_fence_signals_when_its_user_signal_is_set() {
        let g = Galcore::open(Path::new(DEV_GALCORE)).unwrap();
        let id = g.user_signal_create().unwrap();
        let fence = g.native_fence(id).unwrap();
        assert_eq!(
            crate::sync_file::file_info(fence.as_fd()).unwrap().status,
            0
        );
        g.user_signal_set(id).unwrap();
        assert_eq!(
            crate::sync_file::file_info(fence.as_fd()).unwrap().status,
            1
        );
        g.user_signal_destroy(id).unwrap();
    }
}
