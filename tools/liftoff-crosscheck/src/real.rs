// provenance: synthetic - the fixtures in this file (AFBC_FRAMES, header()) are hand-written host-test data; no recorded board data (board names appear only in doc comments).
//! Real-device mode: `advise` and the engine against a DRM device, joined
//! with the output of the C driver that runs libliftoff on the same device.
//!
//! The device sits behind [`Device`], so that everything here except
//! [`open_drm`] runs on a fake backend in the host tests. Nothing in this
//! module commits a frame: the only requests are `TEST_ONLY` checks through
//! [`DisplayBackend::check`].
//!
//! Per frame of an `xcheck` file, with the capabilities the device reports:
//!
//! - `advise`: `composition_core::advise` with the device's check as the
//!   callback, and a composition target (XRGB8888, linear, opaque, the size
//!   of the output) so that a frame that does not fit splits into layers on
//!   planes and composed layers, as libliftoff's does.
//! - `engine`: `composition_core::planner::plan` (the static answer, no
//!   check) followed by `Engine::validate` (the planner with the device's
//!   check).
//!
//! Layers with alpha 0 are left out on this side, as libliftoff drops them
//! (`compare.rs` does the same); layer numbers are always those of the file.
//!
//! A result says how the planners and one kernel treated a frame list on one
//! device, kernel and boot. No hardware milestone is claimed by it.

use std::fmt::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use composition_core::planner::{plan as static_plan, plan_with};
use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, Assignment, BackendError, BackendEvent, BlendMode,
    Blocker, BufferId, BufferInfo, BufferLookup, Capabilities, ComposeTarget, DisplayBackend,
    Engine, Error, Frame, Layer, Modifier, OutputId, PixelFormat, Placement, Plan, PlanError,
    ReadyToken, ScaleLimits, SearchLimits, Size, SubmissionId, Transform, Verdict as CoreVerdict,
    ALPHA_OPAQUE,
};
use composition_drm::{DmabufPlane, DriverProfile, DrmBackend, DrmFailure, DrmOptions};
use drm::control::Device as _;

use crate::core_side::CoreSide;
use crate::xcheck::{self, Profile, XCheck};

/// The libliftoff commit the C driver is built against
/// (`build-liftoff.sh`, `docs/libliftoff-tests-source.md`).
pub const LIFTOFF_PIN: &str = "c4226a7 (v0.5.0)";

/// Iterations per frame and planner when `--iterations` is not given.
pub const DEFAULT_ITERATIONS: u32 = 100;

/// First buffer id of the composition targets (one per output, counted
/// down). A file that uses such an id is refused.
const TARGET_ID_BASE: u32 = 0xFFFF_FF00;

// ------------------------------------------------------------------ device

/// What the real-device mode needs from a device beyond the backend
/// contract. Implemented by [`DrmBackend`] here and by stubs in the tests.
pub trait Device: DisplayBackend {
    /// Name of the kernel driver, such as `vc4`.
    fn driver_name(&self) -> String;

    /// Makes a framebuffer for `buffer` with the given metadata, so that a
    /// check can name it. The content is never shown.
    fn add_buffer(&mut self, buffer: BufferId, info: BufferInfo) -> Result<(), String>;

    /// The refusals since the last call, oldest first, as words such as
    /// `EINVAL` or `needs-modeset:EINVAL`.
    fn take_refusals(&mut self) -> Vec<String>;

    /// Makes an Arm AFBC framebuffer for `buffer` with the given metadata
    /// (its modifier is the AFBC one) and the layout [`afbc_layout`] gave
    /// for it. Only called with the frame file's `liftoff-afbc-layers on`
    /// ([`afbc_layers_directive`]). The content is never shown and never
    /// written. A device without AFBC support keeps this default.
    fn add_afbc_buffer(
        &mut self,
        buffer: BufferId,
        info: BufferInfo,
        layout: &AfbcLayout,
    ) -> Result<(), String> {
        let _ = (buffer, info, layout);
        Err("this device makes no AFBC buffers".into())
    }

    /// Whether the kernel lists the pair `format`/`modifier` in the
    /// `IN_FORMATS` property of `plane`: `None` when that is not known (no
    /// such plane, no `IN_FORMATS` blob, a read error, or a device that does
    /// not say, as this default).
    fn offered(&self, plane: u32, format: PixelFormat, modifier: Modifier) -> Option<bool> {
        let _ = (plane, format, modifier);
        None
    }
}

// -------------------------------------------------------------------- AFBC

/// `DRM_FORMAT_MOD_VENDOR_ARM`, the top byte of an Arm modifier.
const ARM_VENDOR: u64 = 0x08;
/// `AFBC_FORMAT_MOD_TILED`.
const AFBC_TILED: u64 = 1 << 8;

/// Block width and height of an Arm AFBC modifier that `real` can lay out:
/// type AFBC (`DRM_FORMAT_MOD_ARM_TYPE_AFBC`, 0), block size 16x16 or 32x8,
/// not `TILED`. The other flag bits (YTR, SPARSE, SPLIT, CBR, ...) are
/// passed to the kernel as they are. `None` for anything else, linear
/// included. The same rule as `afbc_block` of `c/real/driver_real.c`.
pub fn afbc_block(modifier: Modifier) -> Option<(u32, u32)> {
    let m = modifier.0;
    if m >> 56 != ARM_VENDOR || (m >> 52) & 0xf != 0 || m & AFBC_TILED != 0 {
        return None;
    }
    match m & 0xf {
        1 => Some((16, 16)),
        2 => Some((32, 8)),
        _ => None,
    }
}

/// Whether `modifier` is an Arm modifier of type AFBC, whether or not `real`
/// can lay it out ([`afbc_block`]).
pub fn is_arm_afbc(modifier: Modifier) -> bool {
    modifier.0 >> 56 == ARM_VENDOR && (modifier.0 >> 52) & 0xf == 0 && modifier != Modifier::LINEAR
}

/// The single-plane 32 bpp formats an AFBC buffer can have here (those of
/// the C real driver's 32 bpp class).
fn afbc_format(format: PixelFormat) -> bool {
    [
        b"XR24", b"AR24", b"XB24", b"AB24", b"RX24", b"RA24", b"BX24", b"BA24", b"XR30", b"AR30",
        b"XB30", b"AB30",
    ]
    .iter()
    .any(|code| PixelFormat::fourcc(code) == format)
}

/// Layout of a 32 bpp Arm AFBC buffer in one dumb buffer.
///
/// The kernel's minimum size (`drm_gem_afbc_min_size`,
/// `drm_gem_framebuffer_helper.c`, with 4 bytes per pixel): the size
/// aligned up to whole superblocks; a 16-byte header per superblock,
/// 64-byte aligned as a whole (not `TILED`); then one body of
/// `256 * 4` bytes (128-aligned) per superblock. The dumb buffer is
/// `aligned_w` pixels wide, so its pitch is `aligned_w * 4`, and as many
/// rows high as hold the header and the bodies. Same arithmetic as
/// `afbc_layout` of `c/real/driver_real.c`
/// (`docs/liftoff-afbc-composition-buffer-design.md` section 6.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AfbcLayout {
    /// Width aligned up to the block width.
    pub aligned_w: u32,
    /// Height aligned up to the block height.
    pub aligned_h: u32,
    /// Number of superblocks.
    pub blocks: u64,
    /// Header plus payload, in bytes: what the kernel wants at least.
    pub afbc_size: u64,
    /// Pitch of the framebuffer's one plane, in bytes.
    pub pitch: u32,
    /// Width of the dumb buffer, in 32 bpp pixels.
    pub dumb_w: u32,
    /// Height of the dumb buffer, in rows.
    pub dumb_h: u32,
}

/// The layout of a `width` x `height` buffer of `format` with `modifier`, or
/// `None` when the modifier is not one [`afbc_block`] takes, the format is
/// not 32 bpp single-plane, or the size is 0 or above 65536.
pub fn afbc_layout(
    width: u32,
    height: u32,
    format: PixelFormat,
    modifier: Modifier,
) -> Option<AfbcLayout> {
    let (bw, bh) = afbc_block(modifier)?;
    if !afbc_format(format) || width == 0 || height == 0 || width > 65536 || height > 65536 {
        return None;
    }
    let aligned_w = width.div_ceil(bw) * bw;
    let aligned_h = height.div_ceil(bh) * bh;
    // Both block sizes hold 256 pixels.
    let blocks = u64::from(aligned_w) * u64::from(aligned_h) / 256;
    let body = (32u64 * 256 / 8).div_ceil(128) * 128;
    let afbc_size = (blocks * 16).div_ceil(64) * 64 + blocks * body;
    let pitch = aligned_w.checked_mul(4)?;
    let dumb_h = u32::try_from(afbc_size.div_ceil(u64::from(pitch))).ok()?;
    Some(AfbcLayout {
        aligned_w,
        aligned_h,
        blocks,
        afbc_size,
        pitch,
        dumb_w: aligned_w,
        dumb_h,
    })
}

/// How [`run`] makes the framebuffer of one `buffer` line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BufferPath {
    /// [`Device::add_buffer`]: linear dumb buffers, as always. Also every
    /// non-linear modifier without the AFBC opt-in, which the device then
    /// refuses as before.
    Plain,
    /// [`Device::add_afbc_buffer`] with this layout.
    Afbc(AfbcLayout),
    /// The opt-in is on and the modifier is Arm AFBC, but no layout exists
    /// for it (another block size, `TILED`, a format that is not 32 bpp, or
    /// the size): the buffer is not made.
    NoAfbcLayout,
}

/// The path for a buffer with `info`: the modifier of the `buffer` line
/// decides, and only with `afbc_layers` (the frame file's
/// `liftoff-afbc-layers on`) is an Arm AFBC modifier made as AFBC. Linear is
/// always [`BufferPath::Plain`].
pub fn buffer_path(info: BufferInfo, afbc_layers: bool) -> BufferPath {
    if !afbc_layers || !is_arm_afbc(info.modifier) {
        return BufferPath::Plain;
    }
    match afbc_layout(
        info.size.width,
        info.size.height,
        info.format,
        info.modifier,
    ) {
        Some(layout) => BufferPath::Afbc(layout),
        None => BufferPath::NoAfbcLayout,
    }
}

/// Whether a frame file switches the AFBC opt-in on: a
/// `liftoff-afbc-layers on` record (the C real driver's directive,
/// `c/real/PROTOCOL-real.md` "AFBC frame-layer opt-in"). The xcheck reader
/// has checked its form and place already and drops it; this only looks
/// for it. With `off` or without the line, `real` makes what it always made.
pub fn afbc_layers_directive(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.split('#').next().unwrap_or("");
        let mut toks = line.split_whitespace();
        toks.next() == Some("liftoff-afbc-layers") && toks.next() == Some("on")
    })
}

/// Whether an `IN_FORMATS` blob (`struct drm_format_modifier_blob`) lists
/// `format` with `modifier`. A blob too short for its own offsets lists
/// nothing beyond what could be read.
pub fn in_formats_lists(blob: &[u8], format: PixelFormat, modifier: Modifier) -> bool {
    let u32_at = |offset: usize| {
        blob.get(offset..offset.checked_add(4)?)
            .map(|b| u32::from_ne_bytes([b[0], b[1], b[2], b[3]]))
    };
    let u64_at = |offset: usize| {
        let lo = u32_at(offset)?;
        let hi = u32_at(offset.checked_add(4)?)?;
        Some(u64::from(lo) | (u64::from(hi) << 32))
    };
    let (Some(count_formats), Some(formats_offset), Some(count_modifiers), Some(modifiers_offset)) =
        (u32_at(8), u32_at(12), u32_at(16), u32_at(20))
    else {
        return false;
    };
    let Some(index) = (0..count_formats as usize)
        .find(|i| u32_at(formats_offset as usize + i * 4).is_some_and(|f| f == format.0))
    else {
        return false;
    };
    (0..count_modifiers as usize).any(|m| {
        let base = modifiers_offset as usize + m * 24;
        let (Some(mask), Some(first), Some(value)) =
            (u64_at(base), u32_at(base + 8), u64_at(base + 16))
        else {
            return false;
        };
        value == modifier.0
            && index >= first as usize
            && index - (first as usize) < 64
            && mask & (1 << (index - first as usize)) != 0
    })
}

/// A plane/format/modifier triple the kernel does not list in the plane's
/// `IN_FORMATS`: reported as "not offered by the kernel", never as a
/// refusal, and never sent in a check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotOffered {
    /// The plane id.
    pub plane: u32,
    /// The buffer's format.
    pub format: PixelFormat,
    /// The buffer's modifier.
    pub modifier: Modifier,
    /// The `buffer` lines with that format and modifier.
    pub buffers: Vec<u32>,
}

/// The four characters of a fourcc code.
fn fourcc_word(format: PixelFormat) -> String {
    format
        .0
        .to_le_bytes()
        .iter()
        .map(|&b| if b.is_ascii_graphic() { b as char } else { '?' })
        .collect()
}

/// Name of an errno value on Linux, or `E<n>`.
pub fn errno_name(errno: i32) -> String {
    let name = match errno {
        1 => "EPERM",
        2 => "ENOENT",
        9 => "EBADF",
        11 => "EAGAIN",
        12 => "ENOMEM",
        13 => "EACCES",
        16 => "EBUSY",
        19 => "ENODEV",
        22 => "EINVAL",
        28 => "ENOSPC",
        34 => "ERANGE",
        75 => "EOVERFLOW",
        95 => "EOPNOTSUPP",
        _ => return format!("E{errno}"),
    };
    name.to_string()
}

/// One word without spaces or commas from a `Debug` rendering.
fn word(value: &dyn std::fmt::Debug) -> String {
    format!("{value:?}")
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| if c == ',' { ';' } else { c })
        .collect()
}

/// `DRM_CLOEXEC`, the flag of the PRIME export.
const DRM_CLOEXEC: u32 = 0o2_000_000;

/// Lines of the luma plane plus the chroma plane of a two-plane 8-bit YUV
/// format, or `None` for any other format.
fn two_plane_rows(format: PixelFormat, height: u32) -> Option<u32> {
    let nv = |code: &[u8; 4]| PixelFormat::fourcc(code) == format;
    if nv(b"NV12") || nv(b"NV21") {
        Some(height + height.div_ceil(2))
    } else if nv(b"NV16") || nv(b"NV61") {
        Some(height * 2)
    } else {
        None
    }
}

impl Device for DrmBackend {
    fn driver_name(&self) -> String {
        DrmBackend::driver_name(self).unwrap_or_else(|_| "unknown".into())
    }

    /// RGB buffers are the backend's dumb buffers. NV12, NV21, NV16 and NV61
    /// are one 8-bit dumb buffer holding both planes, exported and imported
    /// again as a DMA-BUF, because a dumb buffer has one plane.
    fn add_buffer(&mut self, buffer: BufferId, info: BufferInfo) -> Result<(), String> {
        let Some(rows) = two_plane_rows(info.format, info.size.height) else {
            return self
                .create_dumb_buffer(buffer, info)
                .map_err(|e| e.to_string());
        };
        if info.modifier != Modifier::LINEAR {
            return Err("only linear YUV buffers can be made".into());
        }
        let step = |what: &str, e: std::io::Error| format!("{what}: {e}");
        let dumb = self
            .card()
            .create_dumb_buffer((info.size.width, rows), drm::buffer::DrmFourcc::R8, 8)
            .map_err(|e| step("dumb buffer", e))?;
        let pitch = drm::buffer::Buffer::pitch(&dumb);
        let handle = drm::buffer::Buffer::handle(&dumb);
        let fd = match self.card().buffer_to_prime_fd(handle, DRM_CLOEXEC) {
            Ok(fd) => fd,
            Err(e) => {
                let _ = self.card().destroy_dumb_buffer(dumb);
                return Err(step("prime export", e));
            }
        };
        let planes = [
            DmabufPlane {
                fd: std::os::fd::AsFd::as_fd(&fd),
                offset: 0,
                pitch,
            },
            DmabufPlane {
                fd: std::os::fd::AsFd::as_fd(&fd),
                offset: pitch * info.size.height,
                pitch,
            },
        ];
        // The import closes the GEM handle it gets, which is the dumb
        // buffer's own: the framebuffer keeps the memory, and the dumb
        // buffer is not destroyed a second time.
        self.import_dmabuf(buffer, info, &planes)
            .map_err(|e| step("framebuffer", e))
    }

    fn take_refusals(&mut self) -> Vec<String> {
        self.take_failures()
            .map(|failure| match failure {
                DrmFailure::Refused { errno, .. } => errno_name(errno),
                DrmFailure::NotMaster { errno, .. } => format!("not-master:{}", errno_name(errno)),
                DrmFailure::NeedsModeset { errno } => {
                    format!("needs-modeset:{}", errno_name(errno))
                }
                other => word(&other),
            })
            .collect()
    }

    /// One 32 bpp dumb buffer of `layout.dumb_w` x `layout.dumb_h`, exported
    /// and imported again as a DMA-BUF with the AFBC modifier
    /// (`DRM_IOCTL_MODE_ADDFB2` with `DRM_MODE_FB_MODIFIERS`, through
    /// `import_dmabuf`), one plane at offset 0 with the layout's pitch. The
    /// zero-filled content is never written: `TEST_ONLY` reads no pixel.
    fn add_afbc_buffer(
        &mut self,
        buffer: BufferId,
        info: BufferInfo,
        layout: &AfbcLayout,
    ) -> Result<(), String> {
        let step = |what: &str, e: std::io::Error| format!("{what}: {e}");
        let dumb = self
            .card()
            .create_dumb_buffer(
                (layout.dumb_w, layout.dumb_h),
                drm::buffer::DrmFourcc::Xrgb8888,
                32,
            )
            .map_err(|e| step("afbc dumb buffer", e))?;
        let pitch = drm::buffer::Buffer::pitch(&dumb);
        if pitch != layout.pitch {
            let _ = self.card().destroy_dumb_buffer(dumb);
            return Err(format!(
                "afbc layout: dumb pitch {pitch}, the layout needs {}",
                layout.pitch
            ));
        }
        let handle = drm::buffer::Buffer::handle(&dumb);
        let fd = match self.card().buffer_to_prime_fd(handle, DRM_CLOEXEC) {
            Ok(fd) => fd,
            Err(e) => {
                let _ = self.card().destroy_dumb_buffer(dumb);
                return Err(step("prime export", e));
            }
        };
        let planes = [DmabufPlane {
            fd: std::os::fd::AsFd::as_fd(&fd),
            offset: 0,
            pitch,
        }];
        // As for the YUV buffers: the import closes the dumb buffer's own
        // GEM handle, and the framebuffer keeps the memory.
        self.import_dmabuf(buffer, info, &planes)
            .map_err(|e| step("afbc framebuffer", e))
    }

    /// Reads the plane's `IN_FORMATS` blob from the kernel.
    fn offered(&self, plane: u32, format: PixelFormat, modifier: Modifier) -> Option<bool> {
        let card = self.card();
        let handle = card
            .plane_handles()
            .ok()?
            .into_iter()
            .find(|h| u32::from(*h) == plane)?;
        let props = card.get_properties(handle).ok()?;
        for (prop, value) in props.iter() {
            let info = card.get_property(*prop).ok()?;
            if info.name().to_bytes() == b"IN_FORMATS" {
                if *value == 0 {
                    return None;
                }
                let blob = card.get_property_blob(*value).ok()?;
                return Some(in_formats_lists(&blob, format, modifier));
            }
        }
        None
    }
}

/// The backend options a frame file implies: its `profile`. The scaling
/// limits are not here: `composition-drm` takes one limit for all planes,
/// so `real` applies the file's per-plane `scaling=` itself ([`PerPlane`]).
/// The kernel's `TEST_ONLY` answer stays the final word.
pub fn drm_options(x: &XCheck) -> DrmOptions {
    DrmOptions {
        scaling: None,
        profile: match x.profile {
            Profile::Generic => DriverProfile::Generic,
            Profile::Imx95Dpu => DriverProfile::Imx95Dpu,
            Profile::Imx8mp => DriverProfile::Imx8mpLcdifv3,
        },
    }
}

/// The scaling limits of one plane line: its own `scaling=`, or none (KMS
/// reports no limits, and without them a plane is offered no scaled layer).
fn plane_limits(plane: &xcheck::Plane) -> Option<ScaleLimits> {
    plane.scaling.map(|s| ScaleLimits {
        max_upscale: s.up,
        max_downscale: s.down,
    })
}

/// A device whose capabilities carry the scaling limits and the
/// `full_output` flag of the frame file's plane lines, matched by plane id, whatever the inner device reports.
/// A plane that is not in the file keeps what the device says. Under the
/// `imx95dpu` and `imx8mp` profiles (no explicit scaling in the file; the
/// profile reaches the device through [`drm_options`]) nothing is changed.
/// Checks, commits and events are the inner device's.
///
/// It also keeps the pairs the kernel does not offer ([`NotOffered`]): a
/// check whose plan puts a buffer on a plane that does not list the
/// buffer's format and modifier is answered `Rejected` here and not sent to
/// the device, so it is counted ([`PerPlane::take_screened`]) and never
/// appears among the device's refusals.
pub struct PerPlane<D> {
    inner: D,
    limits: Vec<(u32, Option<ScaleLimits>, bool)>,
    infos: Vec<(BufferId, BufferInfo)>,
    not_offered: Vec<(u32, PixelFormat, Modifier)>,
    screened: u32,
}

impl<D> PerPlane<D> {
    /// Wraps `inner` with the plane lines of `x`.
    pub fn new(inner: D, x: &XCheck) -> Self {
        let limits = match x.profile {
            Profile::Generic => x
                .planes
                .iter()
                .map(|p| (p.id, plane_limits(p), p.full_output))
                .collect(),
            Profile::Imx95Dpu | Profile::Imx8mp => Vec::new(),
        };
        Self {
            inner,
            limits,
            infos: Vec::new(),
            not_offered: Vec::new(),
            screened: 0,
        }
    }

    /// From now on, a check that puts a buffer of `format` with `modifier`
    /// on `plane` is not sent to the device.
    pub fn mark_not_offered(&mut self, plane: u32, format: PixelFormat, modifier: Modifier) {
        if !self.not_offered.contains(&(plane, format, modifier)) {
            self.not_offered.push((plane, format, modifier));
        }
    }

    /// The checks answered here since the last call because they named a
    /// pair the kernel does not offer.
    pub fn take_screened(&mut self) -> u32 {
        std::mem::take(&mut self.screened)
    }

    /// Whether `plan` puts a buffer on a plane that does not offer its pair.
    fn names_not_offered(&self, frame: &Frame<'_>, plan: &Plan) -> bool {
        !self.not_offered.is_empty()
            && plan.assignments().iter().any(|a| {
                frame
                    .layers
                    .get(a.layer)
                    .and_then(|l| self.infos.iter().find(|(id, _)| *id == l.buffer))
                    .is_some_and(|(_, info)| {
                        self.not_offered
                            .contains(&(a.plane.0, info.format, info.modifier))
                    })
            })
    }

    fn remember(&mut self, buffer: BufferId, info: BufferInfo) {
        self.infos.retain(|(id, _)| *id != buffer);
        self.infos.push((buffer, info));
    }
}

impl<D: DisplayBackend> DisplayBackend for PerPlane<D> {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        self.inner.capabilities(caps);
        for plane in caps.planes.as_mut_slice() {
            if let Some((_, scaling, full_output)) =
                self.limits.iter().find(|(id, _, _)| *id == plane.id.0)
            {
                plane.scaling = *scaling;
                plane.full_output_only = *full_output;
            }
        }
    }

    fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        if self.names_not_offered(frame, plan) {
            self.screened += 1;
            return Err(BackendError::Rejected);
        }
        self.inner.check(frame, plan)
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        plan: &Plan,
    ) -> Result<(), BackendError> {
        self.inner.commit(submission, frame, plan)
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.inner.poll_event()
    }

    fn waits_for_readiness(&self) -> bool {
        self.inner.waits_for_readiness()
    }

    fn set_readiness(&mut self, buffer: BufferId, token: ReadyToken) -> Result<(), BackendError> {
        self.inner.set_readiness(buffer, token)
    }

    fn clear_readiness(&mut self, buffer: BufferId) {
        self.inner.clear_readiness(buffer);
    }

    fn readiness_failed(&mut self, token: ReadyToken) {
        self.inner.readiness_failed(token);
    }
}

impl<D: Device> Device for PerPlane<D> {
    fn driver_name(&self) -> String {
        self.inner.driver_name()
    }

    fn add_buffer(&mut self, buffer: BufferId, info: BufferInfo) -> Result<(), String> {
        self.inner.add_buffer(buffer, info)?;
        self.remember(buffer, info);
        Ok(())
    }

    fn take_refusals(&mut self) -> Vec<String> {
        self.inner.take_refusals()
    }

    fn add_afbc_buffer(
        &mut self,
        buffer: BufferId,
        info: BufferInfo,
        layout: &AfbcLayout,
    ) -> Result<(), String> {
        self.inner.add_afbc_buffer(buffer, info, layout)?;
        self.remember(buffer, info);
        Ok(())
    }

    fn offered(&self, plane: u32, format: PixelFormat, modifier: Modifier) -> Option<bool> {
        self.inner.offered(plane, format, modifier)
    }
}

/// The options of [`drm_options`] as printed in the header, with the scaling
/// limits per plane (`plane<id>=up:<hex>/down:<hex>` or `none`).
pub fn options_word(options: &DrmOptions, x: &XCheck) -> String {
    let scaling = match x.profile {
        Profile::Imx95Dpu | Profile::Imx8mp => "profile".to_string(),
        Profile::Generic if x.planes.is_empty() => "none".to_string(),
        Profile::Generic => x
            .planes
            .iter()
            .map(|p| {
                let s = plane_limits(p).map_or_else(
                    || "none".to_string(),
                    |s| format!("up:{:#x}/down:{:#x}", s.max_upscale, s.max_downscale),
                );
                format!("{}={s}", p.id)
            })
            .collect::<Vec<_>>()
            .join(","),
    };
    format!("profile={} scaling={scaling}", word(&options.profile))
}

/// Opens a DRM device node with `composition-drm`'s backend, as it is.
/// Never called by a test.
pub fn open_drm(path: &std::path::Path, options: DrmOptions) -> Result<DrmBackend, String> {
    DrmBackend::open(path, options).map_err(|e| format!("{}: {e}", path.display()))
}

// ---------------------------------------------------------------- protocol

/// A malformed line of the C driver's output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocolError {
    /// Line number, from 1; 0 for the file as a whole.
    pub line: usize,
    /// What is wrong.
    pub message: String,
}

impl std::fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

/// An accept or a refusal with its reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Accepted.
    Accept,
    /// Refused, with the error (an errno name, a planner error).
    Reject(String),
    /// Not run, with the reason.
    Skipped(String),
}

impl std::fmt::Display for Verdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Verdict::Accept => f.write_str("accept"),
            Verdict::Reject(e) => write!(f, "reject:{e}"),
            Verdict::Skipped(r) => write!(f, "skipped:{r}"),
        }
    }
}

/// One frame of the C driver's output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiftoffFrame {
    /// The index the driver printed.
    pub index: usize,
    /// The frame's name.
    pub name: String,
    /// `accept`, `reject:<errno-name>`, or `skipped:<reason>` (then the
    /// other fields are empty).
    pub verdict: Verdict,
    /// `placed=<m>/<n>`.
    pub placed: (usize, usize),
    /// Per layer: the plane id, or `None` for `-`.
    pub planes: Vec<(usize, Option<u32>)>,
    /// The layers left to composition.
    pub composed: Vec<usize>,
    /// Wall time of `liftoff_output_apply`, as the driver measured it.
    pub apply_ns: u64,
    /// Time inside the `TEST_ONLY` commits of that call.
    pub test_ns: u64,
}

fn field<'a>(part: Option<&'a str>, key: &str) -> Result<&'a str, String> {
    part.and_then(|p| p.strip_prefix(key))
        .and_then(|p| p.strip_prefix('='))
        .ok_or_else(|| format!("expected {key}=<value>"))
}

fn number<T: std::str::FromStr>(text: &str, what: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("bad {what} {text:?}"))
}

fn plane_list(text: &str) -> Result<Vec<(usize, Option<u32>)>, String> {
    if text == "-" {
        return Ok(Vec::new());
    }
    text.split(',')
        .map(|entry| {
            let (layer, plane) = entry
                .split_once(':')
                .ok_or_else(|| format!("bad planes entry {entry:?}"))?;
            let plane = match plane {
                "-" => None,
                id => Some(number(id, "plane id")?),
            };
            Ok((number(layer, "layer")?, plane))
        })
        .collect()
}

fn layer_list(text: &str) -> Result<Vec<usize>, String> {
    if text == "-" {
        return Ok(Vec::new());
    }
    text.split(',').map(|l| number(l, "layer")).collect()
}

fn liftoff_frame(rest: &str) -> Result<LiftoffFrame, String> {
    let mut parts = rest.split(' ');
    let index = number(parts.next().unwrap_or(""), "frame index")?;
    let name = parts.next().filter(|n| !n.is_empty()).ok_or("no name")?;
    let mut frame = LiftoffFrame {
        index,
        name: name.to_string(),
        verdict: Verdict::Accept,
        placed: (0, 0),
        planes: Vec::new(),
        composed: Vec::new(),
        apply_ns: 0,
        test_ns: 0,
    };
    let kind = parts.next().ok_or("expected liftoff or skipped:<reason>")?;
    if let Some(reason) = kind.strip_prefix("skipped:") {
        if reason.is_empty() || parts.next().is_some() {
            return Err("expected skipped:<reason> and nothing after it".into());
        }
        frame.verdict = Verdict::Skipped(reason.to_string());
        return Ok(frame);
    }
    if kind != "liftoff" {
        return Err(format!(
            "expected liftoff or skipped:<reason>, got {kind:?}"
        ));
    }
    frame.verdict = match field(parts.next(), "verdict")? {
        "accept" => Verdict::Accept,
        other => match (
            other.strip_prefix("reject:"),
            other.strip_prefix("skipped:"),
        ) {
            (Some(errno), _) if !errno.is_empty() => Verdict::Reject(errno.to_string()),
            // The driver prints a skipped frame in this form, with the
            // remaining fields (placed=0/n, planes=i:-, zero timings).
            (_, Some(reason)) if !reason.is_empty() => Verdict::Skipped(reason.to_string()),
            _ => return Err(format!("bad verdict {other:?}")),
        },
    };
    let placed = field(parts.next(), "placed")?;
    let (m, n) = placed
        .split_once('/')
        .ok_or_else(|| format!("bad placed {placed:?}"))?;
    frame.placed = (number(m, "placed")?, number(n, "placed")?);
    frame.planes = plane_list(field(parts.next(), "planes")?)?;
    frame.composed = layer_list(field(parts.next(), "composed")?)?;
    frame.apply_ns = number(field(parts.next(), "apply_ns")?, "apply_ns")?;
    frame.test_ns = number(field(parts.next(), "test_ns")?, "test_ns")?;
    // With the frame file's `liftoff-composition-layer on`, the driver ends
    // the line with `comp=<plane-id|->` (c/real/PROTOCOL-real.md). It is
    // checked and not kept: the planners here have no composition layer.
    let mut next = parts.next();
    if let Some(comp) = next.and_then(|p| p.strip_prefix("comp=")) {
        if comp != "-" {
            number::<u32>(comp, "comp plane id")?;
        }
        next = parts.next();
    }
    // With `liftoff-apply-repeat <N>`, the apply-repeat fields follow
    // (c/real/PROTOCOL-real.md "Apply-repeat opt-in"). They are checked
    // and not kept.
    if let Some(first) = next {
        apply_repeat_fields(first, &mut parts)
            .map_err(|e| format!("text after test_ns or comp: {e}"))?;
    }
    if parts.next().is_some() {
        return Err("text after the last field".into());
    }
    Ok(frame)
}

/// Checks the apply-repeat fields of a frame line: `apply_n=0`, or
/// `apply_n=<1..1000>` and the median, minimum, maximum, 10th and 90th
/// percentile in that order, with min <= p10 <= median <= p90 <= max.
fn apply_repeat_fields<'a>(
    first: &'a str,
    parts: &mut impl Iterator<Item = &'a str>,
) -> Result<(), String> {
    let count = field(Some(first), "apply_n")?;
    if count.len() > 1 && count.starts_with('0') {
        return Err(format!("bad apply_n {count:?}"));
    }
    let count: u32 = number(count, "apply_n")?;
    if count == 0 {
        return Ok(());
    }
    if count > 1000 {
        return Err(format!("apply_n {count} above 1000"));
    }
    let mut value = |key: &str| -> Result<u64, String> { number(field(parts.next(), key)?, key) };
    let med = value("apply_med_ns")?;
    let min = value("apply_min_ns")?;
    let max = value("apply_max_ns")?;
    let p10 = value("apply_p10_ns")?;
    let p90 = value("apply_p90_ns")?;
    if !(min <= p10 && p10 <= med && med <= p90 && p90 <= max) {
        return Err("apply times out of order (want min <= p10 <= med <= p90 <= max)".into());
    }
    Ok(())
}

/// Parses the C driver's output: one `frame` line per frame and a final
/// `done frames=<n>`. Empty lines and lines starting with `#` are skipped;
/// anything else is an error, as is a missing or wrong `done` line (a
/// truncated run must not look complete).
pub fn parse_liftoff(text: &str) -> Result<Vec<LiftoffFrame>, ProtocolError> {
    let mut frames: Vec<LiftoffFrame> = Vec::new();
    let mut done = false;
    for (i, line) in text.lines().enumerate() {
        let fail = |message: String| ProtocolError {
            line: i + 1,
            message,
        };
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if done {
            return Err(fail("text after the done line".into()));
        }
        if let Some(rest) = line.strip_prefix("frame ") {
            let frame = liftoff_frame(rest).map_err(fail)?;
            if frames.iter().any(|f| f.index == frame.index) {
                return Err(fail(format!("frame index {} twice", frame.index)));
            }
            frames.push(frame);
        } else if let Some(count) = line.strip_prefix("done frames=") {
            let count: usize = number(count, "frame count").map_err(fail)?;
            if count != frames.len() {
                return Err(fail(format!(
                    "done says {count} frames, {} were read",
                    frames.len()
                )));
            }
            done = true;
        } else {
            return Err(fail(format!("unknown line {line:?}")));
        }
    }
    if !done {
        return Err(ProtocolError {
            line: 0,
            message: "no done line: the driver's output is incomplete".into(),
        });
    }
    Ok(frames)
}

// ------------------------------------------------------------------ timing

/// Median and 99th percentile of per-iteration wall times.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timing {
    /// Median; the mean of the two middle samples for an even count.
    pub median_ns: u64,
    /// 99th percentile by nearest rank (the maximum below 100 samples).
    pub p99_ns: u64,
}

/// Statistics of `samples` (nanoseconds); zeros for no samples.
pub fn timing(samples: &[u64]) -> Timing {
    if samples.is_empty() {
        return Timing::default();
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let n = sorted.len();
    let median_ns = sorted[(n - 1) / 2] / 2
        + sorted[n / 2] / 2
        + (sorted[(n - 1) / 2] % 2 + sorted[n / 2] % 2) / 2;
    let rank = (n * 99).div_ceil(100).max(1);
    Timing {
        median_ns,
        p99_ns: sorted[rank - 1],
    }
}

// --------------------------------------------------------------------- run

/// What `advise` answered for one frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdviseResult {
    /// `accept`: a configuration passed the device's check (all layers on
    /// planes, or some on planes and the rest in the composition target).
    /// `reject`: the `AdviceError`, or `no-direct-assignment` when the
    /// frame does not fit and no composition target could be used.
    pub verdict: Verdict,
    /// Layers on planes, and layers on the output.
    pub placed: (usize, usize),
    /// Per layer on the output: its plane, or `None` when composed.
    pub planes: Vec<(usize, Option<u32>)>,
    /// The composed layers.
    pub composed: Vec<usize>,
    /// The blocker of each composed layer, with the static reasons.
    pub blockers: Vec<(usize, String)>,
    /// The plane of the composition target.
    pub target: Option<u32>,
    /// `Advice::candidates`.
    pub candidates: u32,
    /// `Advice::backend_checks`.
    pub checks: u32,
    /// Composed candidates that could not be rebuilt as a frame for the
    /// device's check and were passed over (see [`run`]).
    pub unmatched: u32,
    /// What the device refused during the call.
    pub refusals: Vec<String>,
}

/// What the static planner and `Engine::validate` answered for one frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineResult {
    /// `planner::plan`: no check, the capability data alone.
    pub plan: Verdict,
    /// `Engine::validate`: the planner with the device's check.
    pub verdict: Verdict,
    /// The validated assignment.
    pub planes: Vec<(usize, Option<u32>)>,
    /// What the device refused during the call.
    pub refusals: Vec<String>,
}

/// One frame on the Rust side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameResult {
    /// Position in the file, from 0.
    pub position: usize,
    /// The frame's name.
    pub name: String,
    /// Layers in the file's frame.
    pub layers: usize,
    /// Layers with alpha 0, left out.
    pub alpha0: Vec<usize>,
    /// Why the frame was not run, if it was not.
    pub skipped: Option<String>,
    /// `advise`, first iteration.
    pub advise: Option<AdviseResult>,
    /// Whether every iteration of `advise` gave the same result.
    pub advise_stable: bool,
    /// Wall time of the `advise` call with its checks.
    pub advise_time: Timing,
    /// The engine, first iteration.
    pub engine: Option<EngineResult>,
    /// Whether every iteration of the engine gave the same result.
    pub engine_stable: bool,
    /// Wall time of `planner::plan` plus `Engine::validate`.
    pub engine_time: Timing,
}

/// A run over a frame file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The device's driver name.
    pub driver: String,
    /// Output ids (CRTC ids) the device reports.
    pub outputs: Vec<u32>,
    /// Plane ids the device reports.
    pub planes: Vec<u32>,
    /// Iterations per frame and planner.
    pub iterations: u32,
    /// Things the reader of the result must know: buffers that could not
    /// be made, outputs without a composition target.
    pub notes: Vec<String>,
    /// Whether the AFBC opt-in was on ([`RunOptions::afbc_layers`]).
    pub afbc_layers: bool,
    /// Plane/format/modifier triples of the non-linear buffers that the
    /// kernel does not list in the plane's `IN_FORMATS`, in plane order.
    /// Planes whose `IN_FORMATS` could not be read are not here.
    pub not_offered: Vec<NotOffered>,
    /// One entry per frame of the file, in file order.
    pub frames: Vec<FrameResult>,
}

/// Options of [`run_with`] beyond the frame file's data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunOptions {
    /// Make the `buffer` lines with an Arm AFBC modifier as AFBC
    /// framebuffers ([`buffer_path`]). Off by default: every buffer is
    /// made as before, linear only. `main` sets it from the frame file's
    /// `liftoff-afbc-layers on` ([`afbc_layers_directive`]).
    pub afbc_layers: bool,
}

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|e| e.1)
    }
}

/// The composition target of [`run`].
pub const COMPOSE_TARGET: ComposeTarget = ComposeTarget {
    format: PixelFormat::XRGB8888,
    modifier: Modifier::LINEAR,
    blend: BlendMode::Opaque,
};

fn core_verdict(result: Result<(), BackendError>, fatal: &mut Option<BackendError>) -> CoreVerdict {
    match result {
        Ok(()) => CoreVerdict::Accept,
        Err(BackendError::Rejected) => CoreVerdict::TryNext,
        Err(error) => {
            *fatal = Some(error);
            CoreVerdict::GiveUp
        }
    }
}

fn same(a: &Assignment, b: &Assignment) -> bool {
    a.plane_index == b.plane_index
        && a.zpos == b.zpos
        && a.source == b.source
        && a.destination == b.destination
}

/// The device's check of a candidate of `advise` that composes layers.
///
/// The candidate's plan names the composition target as a layer that is not
/// in the frame, which no backend can check. The same configuration is
/// built as a frame of its own (the layers on planes, bottom first, with
/// the target buffer in the target's place), planned again, and the plan
/// that puts every layer on the candidate's plane with its zpos and
/// rectangles is the one given to the device. `None` if the planner does
/// not offer that plan.
fn check_composed<D: Device>(
    device: &mut D,
    frame: &Frame<'_>,
    candidate: &Plan,
    target_at: usize,
    target: BufferId,
    caps: &Capabilities,
    buffers: &Buffers,
) -> Option<Result<(), BackendError>> {
    let wanted = candidate.assignments();
    let mut layers = Vec::with_capacity(wanted.len());
    for (position, assignment) in wanted.iter().enumerate() {
        let z_order = position as i32;
        if position == target_at {
            layers.push(Layer {
                buffer: target,
                source: assignment.source,
                destination: assignment.destination,
                z_order,
                alpha: ALPHA_OPAQUE,
                blend: COMPOSE_TARGET.blend,
                transform: Transform::Normal,
            });
        } else {
            layers.push(Layer {
                z_order,
                ..*frame.layers.get(assignment.layer)?
            });
        }
    }
    let reduced = Frame {
        output: frame.output,
        layers: &layers,
    };
    let limits = SearchLimits {
        backend_checks: 4096,
        ..SearchLimits::default()
    };
    let mut checked = None;
    let _ = plan_with(&reduced, caps, buffers, limits, |plan| {
        let offered = plan.assignments();
        let matches = offered.len() == wanted.len()
            && offered
                .iter()
                .zip(wanted)
                .enumerate()
                .all(|(i, (o, w))| o.layer == i && same(o, w));
        if !matches {
            return CoreVerdict::TryNext;
        }
        let result = device.check(&reduced, plan);
        checked = Some(result);
        match result {
            Ok(()) => CoreVerdict::Accept,
            Err(_) => CoreVerdict::GiveUp,
        }
    });
    checked
}

fn skip_reason(error: &AdviceError) -> bool {
    matches!(
        error,
        AdviceError::UnknownOutput(_)
            | AdviceError::TooManyLayers { .. }
            | AdviceError::UnknownBuffer { .. }
            | AdviceError::InvalidSource { .. }
            | AdviceError::InvalidDestination { .. }
    )
}

fn plan_skip(error: &PlanError) -> bool {
    crate::core_side::is_skip(error)
        || matches!(
            error,
            PlanError::UnknownOutput(_) | PlanError::TooManyLayers { .. }
        )
}

fn blocker_word(blocker: Blocker, reasons: &dyn std::fmt::Debug) -> String {
    match blocker {
        Blocker::Static => format!("Static({})", word(reasons)),
        other => word(&other),
    }
}

/// `kept[k]` is the file's layer number of layer `k` of the frame given to
/// the planners.
fn advise_result(
    result: Result<Advice, AdviceError>,
    kept: &[usize],
    unmatched: u32,
    refusals: Vec<String>,
) -> AdviseResult {
    let mut out = AdviseResult {
        verdict: Verdict::Accept,
        placed: (0, 0),
        planes: Vec::new(),
        composed: Vec::new(),
        blockers: Vec::new(),
        target: None,
        candidates: 0,
        checks: 0,
        unmatched,
        refusals,
    };
    let advice = match result {
        Ok(advice) => advice,
        Err(error) if skip_reason(&error) => {
            out.verdict = Verdict::Skipped(word(&error));
            return out;
        }
        Err(error) => {
            out.verdict = Verdict::Reject(word(&error));
            return out;
        }
    };
    for (k, layer) in advice.layers().iter().enumerate() {
        let number = kept[k];
        match layer.placement {
            Placement::Plane(assignment) => out.planes.push((number, Some(assignment.plane.0))),
            Placement::Compose => {
                out.planes.push((number, None));
                out.composed.push(number);
                out.blockers
                    .push((number, blocker_word(layer.blocker, &layer.reasons)));
            }
            Placement::Hidden => {}
        }
    }
    out.placed = (advice.promoted(), out.planes.len());
    out.target = advice.compose().map(|a| a.plane.0);
    out.candidates = advice.candidates();
    out.checks = advice.backend_checks();
    if !advice.is_direct() && advice.compose().is_none() {
        out.verdict = Verdict::Reject("no-direct-assignment".into());
    }
    out
}

fn plan_planes(plan: &Plan, kept: &[usize]) -> Vec<(usize, Option<u32>)> {
    let mut planes: Vec<(usize, Option<u32>)> = plan
        .assignments()
        .iter()
        .map(|a| (kept[a.layer], Some(a.plane.0)))
        .collect();
    planes.sort_unstable();
    planes
}

fn plan_verdict(error: &PlanError) -> Verdict {
    if plan_skip(error) {
        Verdict::Skipped(word(error))
    } else {
        Verdict::Reject(word(error))
    }
}

fn nanos(start: Instant) -> u64 {
    u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// Runs every frame of `x` on `device`, `iterations` times per planner.
///
/// The capabilities are the device's ([`DisplayBackend::capabilities`]), not
/// the file's plane lines; the file gives buffers and frames. A frame's
/// `output=` is the device's output id (the CRTC id on DRM). The device
/// gets one framebuffer per `buffer` line and one composition target per
/// output; nothing is committed.
///
/// Times are wall time around one whole call, the device's checks included:
/// for `advise` also the second planning of composed candidates
/// ([`check_composed`]); for the engine `planner::plan` plus
/// `Engine::validate`.
pub fn run<D: Device>(device: D, x: &XCheck, iterations: u32) -> Result<Run, String> {
    run_with(device, x, iterations, RunOptions::default())
}

/// [`run`] with `options`.
///
/// With [`RunOptions::afbc_layers`], a buffer with an Arm AFBC modifier is
/// made by [`Device::add_afbc_buffer`] with its [`afbc_layout`] (one with no
/// layout is not made, `no AFBC layout`). For every buffer with a non-linear
/// modifier that was made, each plane's `IN_FORMATS` is asked
/// ([`Device::offered`]); a plane that does not list the pair is reported in
/// [`Run::not_offered`] and checks putting the buffer there are not sent to
/// the device (see [`PerPlane`]); the count of such checks per frame is a
/// note.
pub fn run_with<D: Device>(
    device: D,
    x: &XCheck,
    iterations: u32,
    options: RunOptions,
) -> Result<Run, String> {
    let iterations = iterations.max(1);
    let driver = device.driver_name();
    // Each plane gets its own limits from the file, for `advise`, the static
    // planner and the engine alike (the engine reads them from the device).
    let mut engine = Engine::new(PerPlane::new(device, x));
    let caps = *engine.capabilities();
    let mut notes = Vec::new();

    let mut buffers = Buffers(Vec::new());
    let mut missing: Vec<u32> = Vec::new();
    for b in &x.buffers {
        if b.id >= TARGET_ID_BASE - caps.outputs.len() as u32 {
            return Err(format!(
                "buffer id {} is reserved for composition targets",
                b.id
            ));
        }
        let id = BufferId(b.id);
        let info = BufferInfo {
            size: Size::new(b.width, b.height),
            format: PixelFormat::fourcc(&b.fourcc),
            modifier: Modifier(b.modifier),
        };
        let made = match buffer_path(info, options.afbc_layers) {
            BufferPath::Plain => engine.backend_mut().add_buffer(id, info),
            BufferPath::Afbc(layout) => engine.backend_mut().add_afbc_buffer(id, info, &layout),
            BufferPath::NoAfbcLayout => Err(format!(
                "no AFBC layout for {}x{} {} modifier {:#018x}",
                b.width,
                b.height,
                fourcc_word(info.format),
                info.modifier.0
            )),
        }
        .and_then(|()| engine.register_buffer(id, info).map_err(|e| word(&e)));
        match made {
            Ok(()) => buffers.0.push((id, info)),
            Err(e) => {
                notes.push(format!("buffer {} not made: {e}", b.id));
                missing.push(b.id);
            }
        }
    }
    // One composition target per output; `None` where it could not be made.
    let mut targets: Vec<Option<BufferId>> = Vec::new();
    for (i, output) in caps.outputs.iter().enumerate() {
        let id = BufferId(TARGET_ID_BASE - i as u32);
        let info = BufferInfo {
            size: output.size,
            format: COMPOSE_TARGET.format,
            modifier: COMPOSE_TARGET.modifier,
        };
        match engine.backend_mut().add_buffer(id, info) {
            Ok(()) => {
                buffers.0.push((id, info));
                targets.push(Some(id));
            }
            Err(e) => {
                notes.push(format!(
                    "output {}: no composition target ({e}); advise runs without composition",
                    output.id.0
                ));
                targets.push(None);
            }
        }
    }
    let _ = engine.backend_mut().take_refusals();

    // The pairs of the non-linear buffers that a plane's IN_FORMATS does not
    // list: reported, and kept out of the device's checks.
    let mut not_offered: Vec<NotOffered> = Vec::new();
    for plane in caps.planes.iter() {
        for (id, info) in &buffers.0 {
            if info.modifier == Modifier::LINEAR {
                continue;
            }
            let device = engine.backend_mut();
            if device.offered(plane.id.0, info.format, info.modifier) != Some(false) {
                continue;
            }
            device.mark_not_offered(plane.id.0, info.format, info.modifier);
            match not_offered.iter_mut().find(|n| {
                n.plane == plane.id.0 && n.format == info.format && n.modifier == info.modifier
            }) {
                Some(n) => n.buffers.push(id.0),
                None => not_offered.push(NotOffered {
                    plane: plane.id.0,
                    format: info.format,
                    modifier: info.modifier,
                    buffers: vec![id.0],
                }),
            }
        }
    }

    let mut frames = Vec::new();
    for (position, f) in x.frames.iter().enumerate() {
        let alpha0: Vec<usize> = (0..f.layers.len())
            .filter(|&i| f.layers[i].alpha == 0)
            .collect();
        let kept: Vec<usize> = (0..f.layers.len())
            .filter(|i| !alpha0.contains(i))
            .collect();
        let all = CoreSide::layers(f);
        let layers: Vec<Layer> = kept.iter().map(|&i| all[i]).collect();
        let frame = Frame {
            output: OutputId(f.output),
            layers: &layers,
        };
        let mut result = FrameResult {
            position,
            name: f.name.clone(),
            layers: f.layers.len(),
            alpha0,
            skipped: None,
            advise: None,
            advise_stable: true,
            advise_time: Timing::default(),
            engine: None,
            engine_stable: true,
            engine_time: Timing::default(),
        };
        let output_index = caps.output_index(frame.output);
        result.skipped = if output_index.is_none() {
            Some("unknown-output".into())
        } else {
            f.layers
                .iter()
                .find(|l| missing.contains(&l.buffer))
                .map(|l| format!("buffer-{}-not-made", l.buffer))
        };
        let Some(output_index) = output_index.filter(|_| result.skipped.is_none()) else {
            frames.push(result);
            continue;
        };
        let target = targets[output_index];
        let options = AdviseOptions {
            compose: target.map(|_| COMPOSE_TARGET),
            ..AdviseOptions::default()
        };

        let mut samples = Vec::with_capacity(iterations as usize);
        for _ in 0..iterations {
            let device = engine.backend_mut();
            let mut unmatched = 0;
            let mut fatal = None;
            let start = Instant::now();
            let advice = advise(&frame, &caps, &buffers, &options, |plan, target_at| {
                let checked = match (target_at, target) {
                    (None, _) => Some(device.check(&frame, plan)),
                    (Some(at), Some(id)) => {
                        check_composed(device, &frame, plan, at, id, &caps, &buffers)
                    }
                    (Some(_), None) => None,
                };
                match checked {
                    Some(result) => core_verdict(result, &mut fatal),
                    None => {
                        unmatched += 1;
                        CoreVerdict::TryNext
                    }
                }
            });
            samples.push(nanos(start));
            let mut refusals = device.take_refusals();
            if let Some(error) = fatal {
                refusals.push(format!("fatal:{}", word(&error)));
            }
            let one = advise_result(advice, &kept, unmatched, refusals);
            match &result.advise {
                None => result.advise = Some(one),
                Some(first) => result.advise_stable &= *first == one,
            }
        }
        result.advise_time = timing(&samples);

        samples.clear();
        for _ in 0..iterations {
            let start = Instant::now();
            let planned = static_plan(&frame, &caps, &buffers);
            let validated = engine.validate(&frame);
            samples.push(nanos(start));
            let refusals = engine.backend_mut().take_refusals();
            let one = EngineResult {
                plan: match &planned {
                    Ok(_) => Verdict::Accept,
                    Err(e) => plan_verdict(e),
                },
                verdict: match &validated {
                    Ok(_) => Verdict::Accept,
                    Err(Error::Plan(e)) => plan_verdict(e),
                    Err(e) => Verdict::Reject(word(e)),
                },
                planes: validated
                    .as_ref()
                    .map(|p| plan_planes(p, &kept))
                    .unwrap_or_default(),
                refusals,
            };
            match &result.engine {
                None => result.engine = Some(one),
                Some(first) => result.engine_stable &= *first == one,
            }
        }
        result.engine_time = timing(&samples);
        let screened = engine.backend_mut().take_screened();
        if screened > 0 {
            notes.push(format!(
                "frame {}: {screened} checks (all iterations, advise and engine) named a plane/modifier pair not offered by the kernel and were not sent",
                f.name
            ));
        }
        frames.push(result);
    }

    Ok(Run {
        driver,
        outputs: caps.outputs.iter().map(|o| o.id.0).collect(),
        planes: caps.planes.iter().map(|p| p.id.0).collect(),
        iterations,
        notes,
        afbc_layers: options.afbc_layers,
        not_offered,
        frames,
    })
}

// -------------------------------------------------------------------- join

/// How `advise` and libliftoff compare on one frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Class {
    /// Both accepted, with the same number of layers on planes. Not the
    /// same assignment: the planes may differ.
    SameSplit,
    /// Both accepted; `advise` put more layers on planes.
    AdviseMorePlanes,
    /// Both accepted; libliftoff put more layers on planes.
    LiftoffMorePlanes,
    /// Both refused.
    BothReject,
    /// One accepted and the other refused.
    VerdictDisagree,
    /// One side did not run the frame, with the reason.
    NotCompared(String),
}

impl std::fmt::Display for Class {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Class::SameSplit => f.write_str("same-split"),
            Class::AdviseMorePlanes => f.write_str("advise-more-planes"),
            Class::LiftoffMorePlanes => f.write_str("liftoff-more-planes"),
            Class::BothReject => f.write_str("both-reject"),
            Class::VerdictDisagree => f.write_str("verdict-disagree"),
            Class::NotCompared(reason) => write!(f, "not-compared({reason})"),
        }
    }
}

/// The agreement class of one frame. `advise` is `None` when the Rust side
/// skipped the frame; `liftoff` is `None` when the driver's output has no
/// line for it (or none was given).
pub fn classify(advise: Option<&AdviseResult>, liftoff: Option<&LiftoffFrame>) -> Class {
    let Some(liftoff) = liftoff else {
        return Class::NotCompared("no-liftoff".into());
    };
    if matches!(liftoff.verdict, Verdict::Skipped(_)) {
        return Class::NotCompared("liftoff-skipped".into());
    }
    let Some(advise) = advise.filter(|a| !matches!(a.verdict, Verdict::Skipped(_))) else {
        return Class::NotCompared("advise-skipped".into());
    };
    match (&advise.verdict, &liftoff.verdict) {
        (Verdict::Accept, Verdict::Accept) => match advise.placed.0.cmp(&liftoff.placed.0) {
            std::cmp::Ordering::Equal => Class::SameSplit,
            std::cmp::Ordering::Greater => Class::AdviseMorePlanes,
            std::cmp::Ordering::Less => Class::LiftoffMorePlanes,
        },
        (Verdict::Accept, _) | (_, Verdict::Accept) => Class::VerdictDisagree,
        _ => Class::BothReject,
    }
}

/// The index of the first frame in the driver's output: 0 or 1, whichever
/// makes every line's name the name of the file's frame at that index.
/// With no lines it is 0.
pub fn index_base(frames: &[xcheck::Frame], liftoff: &[LiftoffFrame]) -> Result<usize, String> {
    let fits = |base: usize| {
        liftoff.iter().all(|l| {
            l.index
                .checked_sub(base)
                .and_then(|p| frames.get(p))
                .is_some_and(|f| f.name == l.name)
        })
    };
    if fits(0) {
        Ok(0)
    } else if fits(1) {
        Ok(1)
    } else {
        Err(
            "the driver's output is not for this frame file: an index names a different frame"
                .into(),
        )
    }
}

/// What is known at run time about the run, for the header. It names no
/// host and no address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    /// Date of the run, `YYYY-MM-DD` (UTC).
    pub date: String,
    /// Kernel name, release and machine, without the node name.
    pub kernel: String,
    /// The device node as given, such as `/dev/dri/card1`.
    pub device: String,
    /// File name of the frame file (no directory).
    pub input: String,
    /// The frame file's origin line.
    pub origin: String,
    /// The backend options, see [`options_word`].
    pub options: String,
    /// Whether a C driver output was joined.
    pub liftoff: bool,
}

fn planes_word(planes: &[(usize, Option<u32>)]) -> String {
    if planes.is_empty() {
        return "-".into();
    }
    let parts: Vec<String> = planes
        .iter()
        .map(|(layer, plane)| match plane {
            Some(id) => format!("{layer}:{id}"),
            None => format!("{layer}:-"),
        })
        .collect();
    parts.join(",")
}

fn list_word<T: std::fmt::Display>(items: &[T]) -> String {
    if items.is_empty() {
        return "-".into();
    }
    let parts: Vec<String> = items.iter().map(ToString::to_string).collect();
    parts.join(",")
}

/// The result file: `#` header lines, one `frame` line per frame of the
/// file with all three planners, `#` summary lines and a final
/// `done frames=<n>`. The frame index is the driver's when its output is
/// joined (see [`index_base`]), otherwise the position from 0.
pub fn render(
    header: &Header,
    x: &XCheck,
    run: &Run,
    liftoff: Option<&[LiftoffFrame]>,
) -> Result<String, String> {
    let base = match liftoff {
        Some(lines) => index_base(&x.frames, lines)?,
        None => 0,
    };
    let mut out = String::new();
    let build = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let _ = writeln!(out, "# liftoff-crosscheck real 1");
    let _ = writeln!(out, "# date: {}", header.date);
    let _ = writeln!(out, "# kernel: {}", header.kernel);
    let _ = writeln!(out, "# driver: {}", run.driver);
    let _ = writeln!(out, "# device: {}", header.device);
    let _ = writeln!(
        out,
        "# libliftoff: {}",
        if header.liftoff {
            format!("{LIFTOFF_PIN}, joined from the C driver's output")
        } else {
            format!("not run (pin {LIFTOFF_PIN})")
        }
    );
    let _ = writeln!(out, "# input: {}", header.input);
    let _ = writeln!(out, "# origin: {}", header.origin);
    let _ = writeln!(out, "# options: {}", header.options);
    let _ = writeln!(
        out,
        "# compose-target: XR24 linear opaque, the size of the output"
    );
    let _ = writeln!(out, "# device-outputs: {}", list_word(&run.outputs));
    let _ = writeln!(out, "# device-planes: {}", list_word(&run.planes));
    let _ = writeln!(out, "# iterations: {}", run.iterations);
    let _ = writeln!(
        out,
        "# timing: observed {}; wall time (std::time::Instant) around one call with its TEST_ONLY checks, median and p99 over {} iterations, {build} build; liftoff_apply_ns and liftoff_test_ns are the C driver's own figures",
        header.date, run.iterations
    );
    let _ = writeln!(
        out,
        "# claim: one device, kernel and boot; TEST_ONLY only, nothing committed; no hardware milestone is claimed"
    );
    // Only with the opt-in: without it the header is what it always was.
    if run.afbc_layers {
        let _ = writeln!(
            out,
            "# afbc-layers: on; buffers with an Arm AFBC modifier are AFBC framebuffers (ADDFB2 with the modifier, header plus payload), never written"
        );
    }
    for n in &run.not_offered {
        let _ = writeln!(
            out,
            "# not-offered: plane={} format={} modifier={:#018x} buffers={}: not offered by the kernel (IN_FORMATS); not a refusal, not sent in a check",
            n.plane,
            fourcc_word(n.format),
            n.modifier.0,
            list_word(&n.buffers)
        );
    }
    for note in &run.notes {
        let _ = writeln!(out, "# note: {note}");
    }

    let mut classes: Vec<(String, usize)> = Vec::new();
    for f in &run.frames {
        let index = f.position + base;
        let line = liftoff.and_then(|lines| lines.iter().find(|l| l.index == index));
        let class = classify(f.advise.as_ref(), line);
        let _ = write!(
            out,
            "frame {index} {} layers={} alpha0={}",
            f.name,
            f.layers,
            list_word(&f.alpha0)
        );
        if let Some(reason) = &f.skipped {
            let _ = write!(out, " skipped={reason}");
        }
        if let Some(a) = &f.advise {
            let blockers: Vec<String> = a
                .blockers
                .iter()
                .map(|(layer, blocker)| format!("{layer}:{blocker}"))
                .collect();
            let _ = write!(
                out,
                " advise={} advise_placed={}/{} advise_planes={} advise_composed={} advise_blockers={} advise_target={} advise_candidates={} advise_checks={} advise_unmatched={} advise_refusals={} advise_stable={} advise_median_ns={} advise_p99_ns={}",
                a.verdict,
                a.placed.0,
                a.placed.1,
                planes_word(&a.planes),
                list_word(&a.composed),
                list_word(&blockers),
                a.target.map_or_else(|| "-".to_string(), |p| p.to_string()),
                a.candidates,
                a.checks,
                a.unmatched,
                list_word(&a.refusals),
                u8::from(f.advise_stable),
                f.advise_time.median_ns,
                f.advise_time.p99_ns,
            );
        }
        if let Some(e) = &f.engine {
            let _ = write!(
                out,
                " plan={} engine={} engine_planes={} engine_refusals={} engine_stable={} engine_median_ns={} engine_p99_ns={}",
                e.plan,
                e.verdict,
                planes_word(&e.planes),
                list_word(&e.refusals),
                u8::from(f.engine_stable),
                f.engine_time.median_ns,
                f.engine_time.p99_ns,
            );
        }
        match line {
            None => {
                let _ = write!(out, " liftoff=not-run");
            }
            Some(l) if matches!(l.verdict, Verdict::Skipped(_)) => {
                let _ = write!(out, " liftoff={}", l.verdict);
            }
            Some(l) => {
                let _ = write!(
                    out,
                    " liftoff={} liftoff_placed={}/{} liftoff_planes={} liftoff_composed={} liftoff_apply_ns={} liftoff_test_ns={}",
                    l.verdict,
                    l.placed.0,
                    l.placed.1,
                    planes_word(&l.planes),
                    list_word(&l.composed),
                    l.apply_ns,
                    l.test_ns,
                );
            }
        }
        let _ = writeln!(out, " class={class}");
        let label = class.to_string();
        match classes.iter_mut().find(|(c, _)| *c == label) {
            Some(entry) => entry.1 += 1,
            None => classes.push((label, 1)),
        }
    }
    classes.sort();
    let summary: Vec<String> = classes.iter().map(|(c, n)| format!("{c}={n}")).collect();
    let _ = writeln!(out, "# classes: {}", list_word(&summary).replace(',', " "));
    let _ = writeln!(out, "done frames={}", run.frames.len());
    Ok(out)
}

// ---------------------------------------------------------------- run time

/// Today's date in UTC as `YYYY-MM-DD`, from the system clock.
pub fn utc_date() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    civil_date((seconds / 86_400) as i64)
}

/// The date `days` after 1970-01-01 (proleptic Gregorian calendar).
pub fn civil_date(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Kernel name, release and machine as `uname -srm` prints them, read from
/// `/proc/sys/kernel` so that the node name is never touched.
pub fn kernel_uname() -> String {
    let read = |name: &str| {
        std::fs::read_to_string(format!("/proc/sys/kernel/{name}"))
            .map(|s| s.trim().to_string())
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "unknown".into())
    };
    format!(
        "{} {} {}",
        read("ostype"),
        read("osrelease"),
        std::env::consts::ARCH
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_fake::FakeBackend;

    /// `0x0800000000000051`: AFBC 16x16, YTR, SPARSE, what Mesa gives EGL
    /// clients on RK3588 (`docs/rk3588-mesa-modifier-source.md`).
    const MESA_AFBC: Modifier = Modifier(0x0800_0000_0000_0051);
    /// `0x0800000000000001`: AFBC 16x16 alone, the trial scene's modifier.
    const AFBC_16X16: Modifier = Modifier(0x0800_0000_0000_0001);
    const XR24: PixelFormat = PixelFormat::XRGB8888;

    fn info(w: u32, h: u32, format: &[u8; 4], modifier: Modifier) -> BufferInfo {
        BufferInfo {
            size: Size::new(w, h),
            format: PixelFormat::fourcc(format),
            modifier,
        }
    }

    #[test]
    fn afbc_block_takes_16x16_and_32x8_without_tiled() {
        assert_eq!(afbc_block(MESA_AFBC), Some((16, 16)));
        assert_eq!(afbc_block(AFBC_16X16), Some((16, 16)));
        assert_eq!(afbc_block(Modifier(0x0800_0000_0000_0002)), Some((32, 8)));
        assert_eq!(afbc_block(Modifier(0x0800_0000_0000_0052)), Some((32, 8)));
        // Linear, TILED, 64x4, another Arm type, another vendor.
        for m in [
            0,
            0x0800_0000_0000_0101,
            0x0800_0000_0000_0003,
            0x0810_0000_0000_0001,
            0x0100_0000_0000_0001,
        ] {
            assert_eq!(afbc_block(Modifier(m)), None, "{m:#x}");
        }
        assert!(is_arm_afbc(MESA_AFBC));
        assert!(is_arm_afbc(Modifier(0x0800_0000_0000_0101)));
        assert!(!is_arm_afbc(Modifier::LINEAR));
        assert!(!is_arm_afbc(Modifier(0x0100_0000_0000_0001)));
    }

    #[test]
    fn afbc_size_of_a_1080p_16x16_buffer_is_header_plus_payload() {
        let l = afbc_layout(1920, 1080, XR24, MESA_AFBC).unwrap();
        // 1080 rounds up to 1088 (68 rows of 16); 120 x 68 superblocks.
        assert_eq!((l.aligned_w, l.aligned_h), (1920, 1088));
        assert_eq!(l.blocks, 8160);
        // Header 8160 * 16 = 130560 (64-aligned already), payload
        // 8160 * 1024.
        assert_eq!(l.afbc_size, 130_560 + 8_355_840);
        assert_eq!(l.pitch, 7680);
        assert_eq!((l.dumb_w, l.dumb_h), (1920, 1105));
        assert!(u64::from(l.pitch) * u64::from(l.dumb_h) >= l.afbc_size);
        // The flag bits do not change the layout.
        assert_eq!(afbc_layout(1920, 1080, XR24, AFBC_16X16), Some(l));
    }

    #[test]
    fn afbc_size_of_32x8_and_of_small_buffers() {
        let l = afbc_layout(1920, 1080, XR24, Modifier(0x0800_0000_0000_0002)).unwrap();
        assert_eq!((l.aligned_w, l.aligned_h), (1920, 1080));
        assert_eq!(l.blocks, 8100);
        assert_eq!(l.afbc_size, 129_600 + 8_294_400);
        assert_eq!(l.dumb_h, 1097); // 8423999 / 7680 rounded up
                                    // One pixel: one superblock, a 16-byte header aligned to 64.
        let one = afbc_layout(1, 1, XR24, AFBC_16X16).unwrap();
        assert_eq!((one.aligned_w, one.aligned_h, one.blocks), (16, 16, 1));
        assert_eq!(one.afbc_size, 64 + 1024);
        assert_eq!((one.pitch, one.dumb_w, one.dumb_h), (64, 16, 17));
        // Five superblocks: header 80 bytes, aligned to 128.
        let five = afbc_layout(80, 16, XR24, AFBC_16X16).unwrap();
        assert_eq!(five.afbc_size, 128 + 5 * 1024);
    }

    #[test]
    fn afbc_layout_refuses_what_it_cannot_lay_out() {
        assert_eq!(afbc_layout(64, 64, XR24, Modifier::LINEAR), None);
        assert_eq!(
            afbc_layout(64, 64, PixelFormat::fourcc(b"NV12"), AFBC_16X16),
            None
        );
        assert_eq!(
            afbc_layout(64, 64, PixelFormat::fourcc(b"RG16"), AFBC_16X16),
            None
        );
        assert_eq!(afbc_layout(0, 64, XR24, AFBC_16X16), None);
        assert_eq!(afbc_layout(64, 65_537, XR24, AFBC_16X16), None);
        assert!(afbc_layout(64, 64, PixelFormat::fourcc(b"AR30"), AFBC_16X16).is_some());
    }

    #[test]
    fn buffer_path_selects_afbc_only_with_the_opt_in() {
        let afbc = info(1920, 1080, b"XR24", MESA_AFBC);
        let linear = info(1920, 1080, b"XR24", Modifier::LINEAR);
        // Linear is the default, with and without the opt-in.
        assert_eq!(buffer_path(linear, false), BufferPath::Plain);
        assert_eq!(buffer_path(linear, true), BufferPath::Plain);
        // Without the opt-in an AFBC buffer goes the old way (and is not
        // made, as before).
        assert_eq!(buffer_path(afbc, false), BufferPath::Plain);
        // With it, the buffer line's own modifier picks the layout.
        let expect = afbc_layout(1920, 1080, XR24, MESA_AFBC).unwrap();
        assert_eq!(buffer_path(afbc, true), BufferPath::Afbc(expect));
        let scene = info(1920, 1080, b"XR24", AFBC_16X16);
        assert!(matches!(buffer_path(scene, true), BufferPath::Afbc(_)));
        let wide = info(1920, 1080, b"XR24", Modifier(0x0800_0000_0000_0002));
        assert!(matches!(
            buffer_path(wide, true),
            BufferPath::Afbc(AfbcLayout {
                aligned_h: 1080,
                ..
            })
        ));
        // Arm AFBC with no layout here: not made, said so.
        let tiled = info(64, 64, b"XR24", Modifier(0x0800_0000_0000_0101));
        assert_eq!(buffer_path(tiled, true), BufferPath::NoAfbcLayout);
        let yuv = info(64, 64, b"NV12", AFBC_16X16);
        assert_eq!(buffer_path(yuv, true), BufferPath::NoAfbcLayout);
        // Another vendor's modifier is not AFBC.
        let other = info(64, 64, b"XR24", Modifier(0x0100_0000_0000_0001));
        assert_eq!(buffer_path(other, true), BufferPath::Plain);
    }

    #[test]
    fn the_directive_switches_the_opt_in() {
        assert!(afbc_layers_directive(
            "xcheck 1\nliftoff-afbc-layers on\nframe a output=1\n"
        ));
        assert!(afbc_layers_directive("  liftoff-afbc-layers   on  # yes\n"));
        assert!(!afbc_layers_directive("liftoff-afbc-layers off\n"));
        assert!(!afbc_layers_directive("# liftoff-afbc-layers on\n"));
        assert!(!afbc_layers_directive("xcheck 1\n"));
    }

    /// An `IN_FORMATS` blob: XR24 and AR24, both linear, and XR24 alone
    /// with `MESA_AFBC`.
    fn blob() -> Vec<u8> {
        let mut b = Vec::new();
        for v in [1u32, 0, 2, 24, 2, 32] {
            b.extend_from_slice(&v.to_ne_bytes());
        }
        b.extend_from_slice(&XR24.0.to_ne_bytes());
        b.extend_from_slice(&PixelFormat::ARGB8888.0.to_ne_bytes());
        for (mask, modifier) in [(0b11u64, 0u64), (0b01, MESA_AFBC.0)] {
            b.extend_from_slice(&mask.to_ne_bytes());
            b.extend_from_slice(&0u32.to_ne_bytes());
            b.extend_from_slice(&0u32.to_ne_bytes());
            b.extend_from_slice(&modifier.to_ne_bytes());
        }
        b
    }

    #[test]
    fn in_formats_blob_lists_pairs() {
        let b = blob();
        assert!(in_formats_lists(&b, XR24, Modifier::LINEAR));
        assert!(in_formats_lists(
            &b,
            PixelFormat::ARGB8888,
            Modifier::LINEAR
        ));
        assert!(in_formats_lists(&b, XR24, MESA_AFBC));
        assert!(!in_formats_lists(&b, PixelFormat::ARGB8888, MESA_AFBC));
        assert!(!in_formats_lists(&b, XR24, AFBC_16X16));
        assert!(!in_formats_lists(
            &b,
            PixelFormat::fourcc(b"NV12"),
            Modifier::LINEAR
        ));
        assert!(!in_formats_lists(&b[..20], XR24, Modifier::LINEAR));
        assert!(!in_formats_lists(&b[..60], XR24, MESA_AFBC));
    }

    const AFBC_FRAMES: &str = "\
xcheck 1
origin synthetic 2026-12-20 AFBC path host test, imitates no device
profile generic
output 40 64 32 60000
plane 31 kind=primary outputs=0x1 zpos=fixed:0 alpha=0 blend=opaque transforms=normal scaling=none max_source=none full_output=0
  format XR24 0x0
  format XR24 0x0800000000000051
plane 32 kind=overlay outputs=0x1 zpos=fixed:1 alpha=0 blend=opaque transforms=normal scaling=none max_source=none full_output=0
  format XR24 0x0800000000000051
buffer 1 64 32 XR24 0x0800000000000051
frame afbc output=40
  layer buffer=1 src=0,0,64,32 dst=0,0,64,32 z=0 alpha=65535 blend=opaque transform=normal
end
";

    /// A device on the fake backend that makes AFBC buffers and whose
    /// plane 31 does not offer the AFBC pair.
    struct Stub {
        fake: FakeBackend,
        afbc: Vec<(BufferId, AfbcLayout)>,
        /// Planes of the AFBC buffer in the checks the stub got.
        afbc_planes: Vec<u32>,
    }

    impl DisplayBackend for Stub {
        fn capabilities(&mut self, caps: &mut Capabilities) {
            self.fake.capabilities(caps);
        }

        fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
            for a in plan.assignments() {
                if frame.layers[a.layer].buffer == BufferId(1) {
                    self.afbc_planes.push(a.plane.0);
                }
            }
            self.fake.check(frame, plan)
        }

        fn commit(&mut self, _: SubmissionId, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
            panic!("never commits");
        }

        fn poll_event(&mut self) -> Option<BackendEvent> {
            None
        }

        fn set_readiness(&mut self, _: BufferId, _: ReadyToken) -> Result<(), BackendError> {
            Err(BackendError::Rejected)
        }
    }

    impl Device for Stub {
        fn driver_name(&self) -> String {
            "stub".into()
        }

        fn add_buffer(&mut self, _: BufferId, info: BufferInfo) -> Result<(), String> {
            if info.modifier == Modifier::LINEAR {
                Ok(())
            } else {
                Err("dumb buffers are linear".into())
            }
        }

        fn take_refusals(&mut self) -> Vec<String> {
            Vec::new()
        }

        fn add_afbc_buffer(
            &mut self,
            buffer: BufferId,
            _: BufferInfo,
            layout: &AfbcLayout,
        ) -> Result<(), String> {
            self.afbc.push((buffer, *layout));
            Ok(())
        }

        fn offered(&self, plane: u32, _: PixelFormat, modifier: Modifier) -> Option<bool> {
            Some(plane != 31 || modifier == Modifier::LINEAR)
        }
    }

    fn stub(x: &XCheck) -> Stub {
        Stub {
            fake: FakeBackend::new(crate::core_side::CoreSide::new(x).unwrap().caps),
            afbc: Vec::new(),
            afbc_planes: Vec::new(),
        }
    }

    fn header() -> Header {
        Header {
            date: "2026-12-20".into(),
            kernel: "Linux 0.0.0-test aarch64".into(),
            device: "/dev/dri/card9".into(),
            input: "afbc.xcheck".into(),
            origin: "synthetic 2026-12-20 AFBC path host test".into(),
            options: "profile=Generic scaling=none".into(),
            liftoff: false,
        }
    }

    #[test]
    fn without_the_opt_in_an_afbc_buffer_is_not_made_as_before() {
        let x = xcheck::read(AFBC_FRAMES).unwrap();
        let run = run(stub(&x), &x, 1).unwrap();
        assert!(!run.afbc_layers);
        assert!(run.not_offered.is_empty());
        assert_eq!(run.frames[0].skipped.as_deref(), Some("buffer-1-not-made"));
        let text = render(&header(), &x, &run, None).unwrap();
        assert!(!text.contains("# afbc-layers:"));
        assert!(!text.contains("# not-offered:"));
    }

    #[test]
    fn with_the_opt_in_the_afbc_buffer_is_checked_and_a_pair_not_offered_is_not_a_refusal() {
        let x = xcheck::read(&format!("{AFBC_FRAMES}liftoff-afbc-layers on\n"));
        // The reader refuses the directive after a frame; put it first.
        assert!(x.is_err());
        let text = AFBC_FRAMES.replace(
            "profile generic\n",
            "profile generic\nliftoff-afbc-layers on\n",
        );
        let x = xcheck::read(&text).unwrap();
        let options = RunOptions {
            afbc_layers: afbc_layers_directive(&text),
        };
        assert!(options.afbc_layers);

        let mut device = stub(&x);
        device.afbc_planes.clear();
        let run = run_with(device, &x, 2, options);
        let run = run.unwrap();
        assert!(run.afbc_layers);
        let frame = &run.frames[0];
        assert_eq!(frame.skipped, None);
        let advise = frame.advise.as_ref().unwrap();
        assert_eq!(advise.verdict, Verdict::Accept);
        assert_eq!(advise.planes, [(0, Some(32))]);
        assert!(advise.refusals.is_empty(), "{:?}", advise.refusals);
        let engine = frame.engine.as_ref().unwrap();
        assert_eq!(engine.planes, [(0, Some(32))]);
        assert!(engine.refusals.is_empty());
        assert_eq!(
            run.not_offered,
            [NotOffered {
                plane: 31,
                format: XR24,
                modifier: MESA_AFBC,
                buffers: vec![1],
            }]
        );

        let text = render(&header(), &x, &run, None).unwrap();
        assert!(text.contains("\n# afbc-layers: on;"), "{text}");
        assert!(
            text.contains(
                "\n# not-offered: plane=31 format=XR24 modifier=0x0800000000000051 buffers=1: not offered by the kernel"
            ),
            "{text}"
        );
        assert!(text.contains(" advise_refusals=- "), "{text}");
    }

    #[test]
    fn a_check_naming_a_pair_not_offered_never_reaches_the_device() {
        let text = AFBC_FRAMES.replace(
            "profile generic\n",
            "profile generic\nliftoff-afbc-layers on\n",
        );
        let x = xcheck::read(&text).unwrap();
        let mut per = PerPlane::new(stub(&x), &x);
        let info = info(64, 32, b"XR24", MESA_AFBC);
        let layout = afbc_layout(64, 32, XR24, MESA_AFBC).unwrap();
        per.add_afbc_buffer(BufferId(1), info, &layout).unwrap();
        assert_eq!(per.inner.afbc, [(BufferId(1), layout)]);
        per.mark_not_offered(31, XR24, MESA_AFBC);

        let mut caps = Capabilities::default();
        per.capabilities(&mut caps);
        let layers = [Layer {
            buffer: BufferId(1),
            source: composition_core::Rect::new(0, 0, 64, 32),
            destination: composition_core::Rect::new(0, 0, 64, 32),
            z_order: 0,
            alpha: ALPHA_OPAQUE,
            blend: BlendMode::Opaque,
            transform: Transform::Normal,
        }];
        let frame = Frame {
            output: OutputId(40),
            layers: &layers,
        };
        let buffers = Buffers(vec![(BufferId(1), info)]);
        let mut sent = Vec::new();
        let _ = plan_with(&frame, &caps, &buffers, SearchLimits::default(), |plan| {
            let plane = plan.assignments()[0].plane.0;
            let result = per.check(&frame, plan);
            sent.push((plane, result));
            CoreVerdict::TryNext
        });
        assert!(
            sent.contains(&(31, Err(BackendError::Rejected))),
            "{sent:?}"
        );
        assert!(sent.iter().any(|(p, r)| *p == 32 && r.is_ok()), "{sent:?}");
        assert_eq!(per.inner.afbc_planes, [32]);
        assert_eq!(per.take_screened(), 1);
        assert_eq!(per.take_screened(), 0);
        assert!(per.take_refusals().is_empty());
    }
}
