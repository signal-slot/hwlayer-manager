//! `DriverProfile::Generic` on the recorded Luna SL1680 plane topology.
//!
//! Host results on recorded data, not hardware evidence.
//!
//! Observed 2026-12-29, copied into `tests/data/sl1680/topology-2026-12-29.md`
//! so that nothing reads `docs/`: the planes (type, possible CRTCs, formats,
//! `alpha`, `zpos`), no `pixel blend mode` or `rotation` property, a
//! 1920x1080 mode on the HDMI CRTC only, and the two refusals of the RGB
//! scene (`reasons=0x413` and `0x403`).
//!
//! Assumed, from what the backend's discovery does with such planes (read
//! from source, `src/lib.rs`), not observed as capabilities:
//! - only the connected HDMI CRTC is an output (output 0), so plane 37, which
//!   reaches the DSI CRTC only, can reach no output;
//! - without `pixel blend mode` a plane blends premultiplied only;
//! - no scaling, transforms, source limit or full-output rule: KMS reports
//!   none and `Generic` adds none;
//! - planes are ordered by `keep_planes`: 40, 32, 37.
//!
//! The scene's geometry follows `examples/m2scene.rs`. The acceptances and
//! the results with YUV layers were not observed: whether the driver takes
//! such a commit (`TEST_ONLY`, a `zpos` order with the RGB primary on top)
//! and what it shows are not measured.

use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, ALPHA_OPAQUE,
};
use composition_drm::{classify_zpos, keep_planes, DriverProfile};
use drm::control::property::ValueType;

const OUT: OutputId = OutputId(0);
const MODE: Size = Size::new(1920, 1080);
const HALF_ALPHA: u16 = 0x8000;

struct Plane {
    id: u32,
    kind: PlaneKind,
    /// The kernel's `possible_crtcs`: bit 0 is CRTC 45 (HDMI), bit 1 is
    /// CRTC 46 (DSI).
    possible_crtcs: u32,
    formats: &'static [&'static [u8; 4]],
    alpha: bool,
    /// Current value of the writable `zpos` range 0..=2.
    zpos: u64,
}

/// In the order of the kernel's plane list.
const PLANES: [Plane; 3] = [
    Plane {
        id: 32,
        kind: PlaneKind::Overlay,
        possible_crtcs: 0b01,
        formats: &[b"NV12", b"NV21", b"UYVY", b"VYUY", b"YUYV", b"YVYU"],
        alpha: true,
        zpos: 2,
    },
    Plane {
        id: 37,
        kind: PlaneKind::Primary,
        possible_crtcs: 0b10,
        formats: &[b"XR24", b"AR24", b"XB24", b"AB24", b"NV12", b"NV21"],
        alpha: false,
        zpos: 1,
    },
    Plane {
        id: 40,
        kind: PlaneKind::Primary,
        possible_crtcs: 0b01,
        formats: &[b"XR24", b"AR24", b"XB24", b"AB24"],
        alpha: true,
        zpos: 0,
    },
];

/// The capabilities the backend's discovery would report, then `Generic`.
fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: MODE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    let planes: Vec<PlaneCaps> = PLANES
        .iter()
        .map(|p| {
            let (zpos, writable) = classify_zpos(&ValueType::UnsignedRange(0, 2), true, p.zpos);
            assert!(writable);
            let mut plane = PlaneCaps {
                id: PlaneId(p.id),
                kind: p.kind,
                // Output 0 is CRTC 45; CRTC 46 is no output.
                outputs: p.possible_crtcs & 0b01,
                plane_alpha: p.alpha,
                blend_modes: BlendMode::Premultiplied.mask(),
                zpos,
                ..PlaneCaps::default()
            };
            for code in p.formats {
                plane
                    .formats
                    .push(FormatModifier::linear(PixelFormat::fourcc(code)))
                    .unwrap();
            }
            plane
        })
        .collect();
    for plane in keep_planes(planes, |p| (p.outputs != 0, p.kind)) {
        caps.planes.push(plane).unwrap();
    }
    DriverProfile::Generic.apply(&mut caps);
    caps
}

const BASE: BufferId = BufferId(1);
const TOP: BufferId = BufferId(2);

struct Buffers {
    base: PixelFormat,
    top: PixelFormat,
}

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let (size, format) = match buffer {
            BASE => (MODE, self.base),
            TOP => (Size::new(640, 360), self.top),
            _ => return None,
        };
        Some(BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        })
    }
}

/// The scene of `m2scene` at 1920x1080 with the two formats and the plane
/// alpha of `top` given: `base` full screen, `top` 640x360 at (750, 405).
fn plan_scene(base: PixelFormat, top: PixelFormat, alpha: u16) -> Result<Plan, PlanError> {
    let full = Rect::new(0, 0, 1920, 1080);
    let layers = [
        Layer {
            blend: BlendMode::Premultiplied,
            ..Layer::new(BASE, full, full, 0)
        },
        Layer {
            blend: BlendMode::Premultiplied,
            alpha,
            ..Layer::new(
                TOP,
                Rect::new(0, 0, 640, 360),
                Rect::new(750, 405, 640, 360),
                1,
            )
        },
    ];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    plan(&frame, &caps(), &Buffers { base, top })
}

/// `(layer, plane, zpos)` of an accepted plan.
fn placed(result: Result<Plan, PlanError>) -> Vec<(usize, u32, i32)> {
    result
        .expect("the scene should be accepted")
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane.0, a.zpos))
        .collect()
}

/// The reason bits of a refusal at layer 1.
fn refused_at_layer_1(result: Result<Plan, PlanError>) -> u32 {
    match result {
        Err(PlanError::NoPlane { layer: 1, reasons }) => reasons.bits(),
        other => panic!("expected NoPlane for layer 1, got {other:?}"),
    }
}

const AR24: PixelFormat = PixelFormat::ARGB8888;

#[test]
fn fixture_has_two_planes_on_the_hdmi_output() {
    let caps = caps();
    let planes: Vec<(u32, u32, bool)> = caps
        .planes
        .iter()
        .map(|p| (p.id.0, p.outputs, p.plane_alpha))
        .collect();
    assert_eq!(planes, [(40, 1, true), (32, 1, true), (37, 0, false)]);
}

#[test]
fn rgb_scene_is_refused_with_0x413() {
    let bits = refused_at_layer_1(plan_scene(AR24, AR24, HALF_ALPHA));
    assert_eq!(bits, 0x413);
    let named = RejectReasons::OUTPUT
        | RejectReasons::FORMAT
        | RejectReasons::ALPHA
        | RejectReasons::IN_USE;
    assert_eq!(bits, named.bits());
}

#[test]
fn rgb_scene_with_opaque_plane_alpha_is_refused_with_0x403() {
    let bits = refused_at_layer_1(plan_scene(AR24, AR24, ALPHA_OPAQUE));
    assert_eq!(bits, 0x403);
}

#[test]
fn nv12_top_is_accepted_on_the_overlay() {
    let plan = plan_scene(AR24, PixelFormat::NV12, HALF_ALPHA);
    assert_eq!(placed(plan), [(0, 40, 0), (1, 32, 1)]);
}

#[test]
fn yuyv_top_is_accepted_on_the_overlay() {
    let plan = plan_scene(AR24, PixelFormat::YUYV, HALF_ALPHA);
    assert_eq!(placed(plan), [(0, 40, 0), (1, 32, 1)]);
}

/// Plane 32 is the only plane on the HDMI CRTC that takes YUV.
#[test]
fn two_yuv_layers_are_refused() {
    for base in [PixelFormat::NV12, PixelFormat::YUYV] {
        for top in [PixelFormat::NV12, PixelFormat::YUYV] {
            assert_eq!(refused_at_layer_1(plan_scene(base, top, HALF_ALPHA)), 0x413);
            assert_eq!(
                refused_at_layer_1(plan_scene(base, top, ALPHA_OPAQUE)),
                0x403
            );
        }
    }
}

/// The `zpos` ranges are writable, so the planner puts the overlay at the
/// bottom and the RGB primary above it. Not observed on the board.
#[test]
fn yuv_base_under_an_rgb_top_is_accepted_with_the_primary_above() {
    for base in [PixelFormat::NV12, PixelFormat::YUYV] {
        let plan = plan_scene(base, AR24, HALF_ALPHA);
        assert_eq!(placed(plan), [(0, 32, 0), (1, 40, 1)]);
    }
}
