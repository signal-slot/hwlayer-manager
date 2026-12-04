#![forbid(unsafe_code)]
//! Pins what `DriverProfile::Stm32Ltdc` claims about blending and plane alpha
//! on the three LTDC planes of the STM32MP257F-DK, and compares each claim
//! with the source read in `docs/stm32mp257-ltdc-blend-source.md` and
//! `docs/stm32mp257-ltdc-cursor-source.md` (ST `linux` v6.6-stm32mp at
//! 548f960c, `drivers/gpu/drm/stm/ltdc.c`). Nothing here measures hardware.
//!
//! Three claims:
//! 1. blend mode per plane: `Coverage` (straight alpha) on every plane;
//! 2. plane alpha per plane: supported on every plane, as KMS reports it;
//! 3. a layer whose blend mode a plane does not claim is refused with
//!    `RejectReasons::BLEND`, never placed on that plane.
//!
//! Source contradiction, reported not fixed: the source read says the driver
//! creates no `pixel blend mode` property (`ltdc.c:2228`, 2258-2261,
//! 2305-2308), so KMS reports "premultiplied" and the doc's section 3 calls
//! the hardware factors (`ltdc.c:1825-1828`) straight (inferred). The profile
//! replaces the KMS value with `Coverage`. That matches the hardware reading
//! (inferred) but is not the KMS interface the doc describes; the doc's
//! "Not claimed" section expects the profile to say "premultiplied". The
//! assertions below pin the profile as it is.

use composition_core::planner::{plan, BufferLookup, PlanError, RejectReasons};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Transform, Zpos,
    ALPHA_OPAQUE,
};
use composition_drm::DriverProfile;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const ARGB: BufferId = BufferId(1);
const XRGB: BufferId = BufferId(2);

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let format = match buffer {
            ARGB => PixelFormat::ARGB8888,
            XRGB => PixelFormat::XRGB8888,
            _ => return None,
        };
        Some(BufferInfo {
            size: Size::new(1920, 1080),
            format,
            modifier: Modifier::LINEAR,
        })
    }
}

/// The KMS description of the board (`docs/platform-capabilities.md` (STM32MP257 section)): planes
/// 34 primary, 42 and 49 overlays, alpha, blend "premultiplied" because the
/// driver has no blend property.
fn kms(plane_alpha: bool) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (index, kind) in [PlaneKind::Primary, PlaneKind::Overlay, PlaneKind::Overlay]
        .into_iter()
        .enumerate()
    {
        let mut plane = PlaneCaps {
            id: PlaneId([34, 42, 49][index]),
            kind,
            outputs: 1,
            plane_alpha,
            blend_modes: BlendMode::Premultiplied.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: 2 },
            ..PlaneCaps::default()
        };
        for format in [PixelFormat::ARGB8888, PixelFormat::XRGB8888] {
            plane.formats.push(FormatModifier::linear(format)).unwrap();
        }
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn profiled(plane_alpha: bool) -> Capabilities {
    let mut caps = kms(plane_alpha);
    DriverProfile::Stm32Ltdc.apply(&mut caps);
    caps
}

fn layer(buffer: BufferId, blend: BlendMode, alpha: u16) -> Layer {
    let mut layer = Layer::new(buffer, FULL, FULL, 0);
    layer.blend = blend;
    layer.alpha = alpha;
    layer
}

fn try_plan(caps: &Capabilities, layer: Layer) -> Result<Vec<u32>, PlanError> {
    let layers = [layer];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    plan(&frame, caps, &Buffers).map(|p| p.assignments().iter().map(|a| a.plane.0).collect())
}

/// Claim 1. Source: no `pixel blend mode` property on any layer, one set of
/// blend factors for all layers (`ltdc.c:1825-1828`, `2228`); that planes 34
/// and 49 blend like plane 42 is inferred. The profile's `Coverage` comes
/// from the CRC measurement on plane 42 (`docs/stm32mp257-ltdc-session-
/// 2026-11-28.md`, Q2), not from the source (see the module comment).
#[test]
fn every_plane_claims_coverage_only() {
    for plane in profiled(true).planes.as_slice() {
        assert_eq!(
            plane.blend_modes,
            BlendMode::Coverage.mask(),
            "{:?}",
            plane.id
        );
        assert_eq!(plane.blend_modes & BlendMode::Premultiplied.mask(), 0);
        assert_eq!(plane.blend_modes & BlendMode::Opaque.mask(), 0);
    }
}

/// Claim 2. Source: `ltdc_plane_create` gives every plane, primary and
/// overlays, the `alpha` property (`ltdc.c:2228`); the profile leaves what
/// KMS reported. Hardware truncates the 16-bit value to 8 bits
/// (`ltdc.c:1818-1820`); the profile does not model that.
#[test]
fn plane_alpha_is_supported_on_every_plane() {
    for plane in profiled(true).planes.as_slice() {
        assert!(plane.plane_alpha, "{:?}", plane.id);
    }
    // The profile adds no alpha claim: a plane KMS reported without alpha
    // stays without it.
    for plane in profiled(false).planes.as_slice() {
        assert!(!plane.plane_alpha, "{:?}", plane.id);
    }
}

/// Claim 2, in the planner: a half-transparent coverage layer is placed on
/// each of the three planes (blocking the others in turn is not needed: the
/// first-fit plane is enough to show alpha is not the reason for a refusal).
#[test]
fn plane_alpha_layer_is_accepted() {
    let caps = profiled(true);
    let planes = try_plan(&caps, layer(ARGB, BlendMode::Coverage, 0x8000)).unwrap();
    assert_eq!(planes.len(), 1);
    assert!([34, 42, 49].contains(&planes[0]));
}

/// Claim 3. A layer whose blend mode the planes do not claim is refused with
/// `BLEND`; it is never silently placed. Premultiplied is what KMS reports,
/// so without the profile it would fit (control).
#[test]
fn unclaimed_blend_mode_is_refused_with_blend() {
    assert!(try_plan(
        &kms(true),
        layer(ARGB, BlendMode::Premultiplied, ALPHA_OPAQUE)
    )
    .is_ok());

    let caps = profiled(true);
    for blend in [BlendMode::Premultiplied, BlendMode::Opaque] {
        let Err(PlanError::NoPlane { layer: 0, reasons }) =
            try_plan(&caps, layer(ARGB, blend, ALPHA_OPAQUE))
        else {
            panic!("{blend:?} on ARGB8888 must be refused");
        };
        assert!(
            reasons.contains(RejectReasons::BLEND),
            "{blend:?}: {reasons:?}"
        );
    }
}

/// Claim 3, exception: `Opaque` on a format known to have no alpha channel
/// needs no hardware blend support, so it is placed. Source: for such formats
/// the driver programs the constant-alpha factors (`ltdc.c:1826-1828`); on
/// 4.x hardware overlays may use XR24 (`ltdc.c:1831-1833`, `2561`).
#[test]
fn opaque_layer_on_alpha_less_format_is_placed() {
    let caps = profiled(true);
    assert!(try_plan(&caps, layer(XRGB, BlendMode::Opaque, ALPHA_OPAQUE)).is_ok());
}
