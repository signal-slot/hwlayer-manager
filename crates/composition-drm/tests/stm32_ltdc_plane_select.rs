#![forbid(unsafe_code)]
//! Which STM32MP257 LTDC plane (34 primary, 42 and 49 overlays) the planner
//! picks for single layers once `DriverProfile::Stm32Ltdc` is applied.
//!
//! Every case here is a *profile claim, not measured*: the planes' formats
//! are the ones `docs/platform-capabilities.md` (STM32MP257 section) lists (NV12 only on plane 42),
//! the scaling and blend claims come from the profile, and no picture or
//! board run backs the selection. Selection only; the per-plane claims
//! themselves are pinned in the other `stm32_ltdc_*` test files.

use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Transform, Zpos,
};
use composition_drm::DriverProfile;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const SMALL_SRC: Rect = Rect::new(0, 0, 960, 540);
const ARGB: BufferId = BufferId(1);
const XRGB: BufferId = BufferId(2);
const NV12: BufferId = BufferId(3);
const ARGB_SMALL: BufferId = BufferId(4);
const NV12_SMALL: BufferId = BufferId(5);

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let (size, format) = match buffer {
            ARGB => (Size::new(1920, 1080), PixelFormat::ARGB8888),
            XRGB => (Size::new(1920, 1080), PixelFormat::XRGB8888),
            NV12 => (Size::new(1920, 1080), PixelFormat::NV12),
            ARGB_SMALL => (Size::new(960, 540), PixelFormat::ARGB8888),
            NV12_SMALL => (Size::new(960, 540), PixelFormat::NV12),
            _ => return None,
        };
        Some(BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        })
    }
}

fn profiled() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind) in [
        (34, PlaneKind::Primary),
        (42, PlaneKind::Overlay),
        (49, PlaneKind::Overlay),
    ] {
        let mut plane = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: 1,
            plane_alpha: true,
            blend_modes: BlendMode::Premultiplied.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: 2 },
            ..PlaneCaps::default()
        };
        let mut formats = vec![PixelFormat::ARGB8888, PixelFormat::XRGB8888];
        if id == 42 {
            formats.push(PixelFormat::NV12);
        }
        for format in formats {
            plane.formats.push(FormatModifier::linear(format)).unwrap();
        }
        caps.planes.push(plane).unwrap();
    }
    DriverProfile::Stm32Ltdc.apply(&mut caps);
    caps
}

/// The plane of the single layer, or `None` when the planner refuses it.
fn select(layer: Layer) -> Option<u32> {
    let layers = [layer];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = plan(&frame, &profiled(), &Buffers).ok()?;
    plan.assignments().first().map(|a| a.plane.0)
}

/// (a) Profile claim, not measured: NV12 exists only on plane 42.
#[test]
fn nv12_layer_goes_to_plane_42() {
    let layer = Layer::new(NV12, FULL, FULL, 0);
    assert_eq!(select(layer), Some(42));
}

/// (b) Profile claim, not measured: an upscaled ARGB layer needs a scaling
/// plane; the profile gives scaling to 34 and the first overlay (42).
#[test]
fn upscaled_argb_layer_goes_to_a_scaling_plane() {
    let mut layer = Layer::new(ARGB_SMALL, SMALL_SRC, FULL, 0);
    layer.blend = BlendMode::Coverage;
    assert_eq!(select(layer), Some(34));
}

/// (c) Profile claim, not measured: a translucent ARGB layer (plane alpha
/// 32768, straight alpha) is placed.
#[test]
fn translucent_argb_layer_is_placed() {
    let mut layer = Layer::new(ARGB, FULL, FULL, 0);
    layer.alpha = 32768;
    layer.blend = BlendMode::Coverage;
    assert_eq!(select(layer), Some(34));
}

/// (c) Profile claim, not measured: with the straight-alpha claim a
/// premultiplied layer has no plane at all.
#[test]
fn premultiplied_layer_is_refused() {
    let mut layer = Layer::new(ARGB, FULL, FULL, 0);
    layer.blend = BlendMode::Premultiplied;
    assert_eq!(select(layer), None);
}

/// (d) Profile claim, not measured: an opaque XRGB layer without scaling.
#[test]
fn opaque_xrgb_layer_selection() {
    let layer = Layer::new(XRGB, FULL, FULL, 0);
    assert_eq!(select(layer), Some(34));
}

/// (e) Profile claim, not measured: the profile does not model the YUV
/// no-scaling rule (source `ltdc.c:1585-1600`), so a scaled NV12 layer is
/// placed on 42, the only NV12 plane, which has scaling.
#[test]
fn scaled_nv12_layer_follows_the_profile() {
    let layer = Layer::new(NV12_SMALL, SMALL_SRC, FULL, 0);
    assert_eq!(select(layer), Some(42));
}
