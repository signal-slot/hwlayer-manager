//! Plane-34 scaling and the planes that do not scale, on the modelled
//! STM32MP257F-DK (LTDC) topology.
//!
//! HOST EVIDENCE ONLY, INFERRED, never observed. The plane set is typed in
//! from `docs/platform-capabilities.md` (STM32MP257 section) and copied from
//! `stm32mp257_advise.rs`: planes 34 (Primary), 42 and 49 (Overlay) on one
//! CRTC. Whether plane 34 scales is still open: the session C Q4 answer
//! (`docs/stm32mp257-ltdc-session-c-outputs-2026-11-28.md`) says the driver
//! reads `LXCR_C1R_SCA` per layer at probe, with 42 scaling and 49 not
//! observed, 34 not probed, upscale only. So each test states which scaling
//! claim it models; none of them says what the board does. The check closure
//! always accepts, so only the engine's own rules decide.
//!
//! The engine rule modelled: per axis, `dst << 16 <= src * max_upscale` and
//! `src << 16 <= dst * max_downscale`, so the limit itself is allowed.

#![forbid(unsafe_code)]

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, ScaleLimits, Size,
    Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const WINDOW_SRC: Rect = Rect::new(0, 0, 384, 540);
const WINDOW_SIZE: Size = Size::new(384, 540);

const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn ltdc_plane(
    id: u32,
    kind: PlaneKind,
    extra: &[&[u8; 4]],
    scaling: Option<ScaleLimits>,
) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        scaling,
        plane_alpha: true,
        blend_modes: BlendMode::Premultiplied.mask(),
        transforms: 0,
        zpos: Zpos::Range { min: 0, max: 2 },
        ..PlaneCaps::default()
    };
    for code in RGB_FORMATS.iter().copied().chain(extra.iter().copied()) {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

/// The observed planes with `scaling` given per plane (34, 42, 49).
fn caps_per_plane(scaling: [Option<ScaleLimits>; 3]) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut yuv42 = PACKED_YUV.to_vec();
    yuv42.extend_from_slice(&PLANAR_YUV);
    for plane in [
        ltdc_plane(34, PlaneKind::Primary, &PACKED_YUV, scaling[0]),
        ltdc_plane(42, PlaneKind::Overlay, &yuv42, scaling[1]),
        ltdc_plane(49, PlaneKind::Overlay, &[], scaling[2]),
    ] {
        caps.planes.push(plane).unwrap();
    }
    caps
}

/// The observed caps: no plane claims scaling.
fn observed_caps() -> Capabilities {
    caps_per_plane([None; 3])
}

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn buf(id: u32, size: Size, format: PixelFormat) -> (BufferId, BufferInfo) {
    (
        BufferId(id),
        BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        },
    )
}

/// Buffer 1 is the full-screen XR24 background, 2..=5 are 384x540 AR24
/// windows, 6 is a full-screen NV12, 7 a 384x540 NV12.
fn buffers() -> Buffers {
    let mut all = vec![buf(1, SCREEN, XR24)];
    for id in 2..=5 {
        all.push(buf(id, WINDOW_SIZE, AR24));
    }
    all.push(buf(6, SCREEN, PixelFormat::NV12));
    all.push(buf(7, WINDOW_SIZE, PixelFormat::NV12));
    Buffers(all)
}

fn layer(buffer: u32, src: Rect, dst: Rect, z: i32) -> Layer {
    let mut layer = Layer::new(BufferId(buffer), src, dst, z);
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn window(buffer: u32, x: i32, z: i32) -> Layer {
    layer(buffer, WINDOW_SRC, Rect::new(x, 100, 384, 540), z)
}

fn options() -> AdviseOptions {
    AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Premultiplied,
        }),
        ..AdviseOptions::default()
    }
}

fn run(caps: &Capabilities, layers: &[Layer]) -> Advice {
    let frame = Frame {
        output: OUT,
        layers,
    };
    advise(&frame, caps, &buffers(), &options(), |_, _| Verdict::Accept).expect("advice")
}

fn plane_of(advice: &Advice, layer: usize) -> Option<u32> {
    match advice.layers()[layer].placement {
        Placement::Plane(a) => Some(a.plane.0),
        _ => None,
    }
}

fn composed(advice: &Advice) -> Vec<usize> {
    advice
        .layers()
        .iter()
        .enumerate()
        .filter(|(_, l)| l.placement == Placement::Compose)
        .map(|(i, _)| i)
        .collect()
}

fn up2() -> Option<ScaleLimits> {
    Some(ScaleLimits {
        max_upscale: 2 << 16,
        max_downscale: 1 << 16,
    })
}

/// The model under test: only plane 34 claims (upscale-only) scaling.
fn only_34_scales() -> Capabilities {
    caps_per_plane([up2(), None, None])
}

fn scaled(buffer: u32, dst: Rect, z: i32) -> Layer {
    layer(buffer, WINDOW_SRC, dst, z)
}

// A 2x layer lands on plane 34 when the model says it scales; the unscaled
// layer is then placed on one of the other planes.
#[test]
fn scaled_layer_takes_plane_34_when_modelled() {
    let layers = [scaled(2, Rect::new(0, 0, 768, 1080), 0), window(3, 900, 1)];
    let advice = run(&only_34_scales(), &layers);
    assert!(advice.is_direct(), "{:?}", advice.layers());
    assert_eq!(plane_of(&advice, 0), Some(34));
    assert!(matches!(plane_of(&advice, 1), Some(42 | 49)));
}

// Plane 34 is the only scaler, so two scaled layers cannot both be direct:
// one is composed, and the composed layer is blocked by the combination.
#[test]
fn second_scaled_layer_is_composed() {
    let layers = [
        scaled(2, Rect::new(0, 0, 768, 1080), 0),
        scaled(3, Rect::new(800, 0, 768, 1080), 1),
    ];
    let advice = run(&only_34_scales(), &layers);
    assert!(!advice.is_direct());
    let c = composed(&advice);
    assert_eq!(c.len(), 1, "{:?}", advice.layers());
    assert_eq!(advice.layers()[c[0]].blocker, Blocker::Combination);
    assert_eq!(plane_of(&advice, 1 - c[0]), Some(34));
}

// With no scaling claim anywhere, 34 refuses a scaled layer as well: the
// layer is statically blocked by SCALING and composed, never placed on 34.
#[test]
fn scaled_layer_is_never_on_34_without_a_claim() {
    let layers = [
        layer(1, FULL, FULL, 0),
        scaled(2, Rect::new(900, 0, 768, 1080), 1),
    ];
    let advice = run(&observed_caps(), &layers);
    assert_eq!(composed(&advice), [1]);
    let l = advice.layers()[1];
    assert_eq!(l.blocker, Blocker::Static);
    assert!(l.reasons.contains(RejectReasons::SCALING));
    assert_eq!(plane_of(&advice, 0), Some(34));
}

// On a model where 42 scales but 34 does not, a scaled layer stays off 34.
#[test]
fn scaled_layer_stays_off_34_when_only_42_scales() {
    let caps = caps_per_plane([None, up2(), None]);
    let layers = [
        layer(1, FULL, FULL, 0),
        scaled(2, Rect::new(900, 0, 768, 1080), 1),
    ];
    let advice = run(&caps, &layers);
    assert!(advice.is_direct(), "{:?}", advice.layers());
    assert_eq!(plane_of(&advice, 1), Some(42));
    assert_ne!(plane_of(&advice, 0), Some(42));
}

// Upscale edge: exactly the limit (2x on both axes) is allowed on 34, one
// pixel more on either axis is refused by every plane and composed.
#[test]
fn upscale_limit_edge() {
    let caps = only_34_scales();
    let exact = [scaled(2, Rect::new(0, 0, 768, 1080), 0)];
    assert_eq!(plane_of(&run(&caps, &exact), 0), Some(34));

    // One pixel over on the width, then one over on the height (a 539-high
    // source shown 1080 high), both inside the 1920x1080 screen.
    let over_w = scaled(2, Rect::new(0, 0, 769, 1080), 0);
    let over_h = layer(2, Rect::new(0, 0, 384, 539), Rect::new(0, 0, 768, 1080), 0);
    for (name, l) in [("width", over_w), ("height", over_h)] {
        let advice = run(&caps, &[l]);
        assert_eq!(composed(&advice), [0], "{name}");
        let l = advice.layers()[0];
        assert_eq!(l.blocker, Blocker::Static, "{name}");
        assert!(l.reasons.contains(RejectReasons::SCALING), "{name}");
    }
}

// Downscale edge: the limit is 1.0 (upscale only, as the driver is read to
// do), so a layer smaller than its source is refused on every plane, 34 too.
#[test]
fn downscale_is_refused_by_the_model() {
    let caps = only_34_scales();
    let layers = [layer(1, FULL, Rect::new(0, 0, 960, 1080), 0)];
    let advice = run(&caps, &layers);
    assert_eq!(composed(&advice), [0]);
    let l = advice.layers()[0];
    assert_eq!(l.blocker, Blocker::Static);
    assert!(l.reasons.contains(RejectReasons::SCALING));
    // One axis down, the other up, is refused too.
    let mixed = [scaled(2, Rect::new(0, 0, 768, 270), 0)];
    assert_eq!(composed(&run(&caps, &mixed)), [0]);
}

// A model that allows 2x downscale on 34 accepts exactly that and refuses a
// larger reduction.
#[test]
fn downscale_edge_when_modelled() {
    let down = Some(ScaleLimits {
        max_upscale: 1 << 16,
        max_downscale: 2 << 16,
    });
    let caps = caps_per_plane([down, None, None]);
    let ok = [layer(1, FULL, Rect::new(0, 0, 960, 540), 0)];
    assert_eq!(plane_of(&run(&caps, &ok), 0), Some(34));
    let too_far = [layer(1, FULL, Rect::new(0, 0, 959, 540), 0)];
    assert_eq!(composed(&run(&caps, &too_far)), [0]);
}

// 1:1 layers need no scaler: all three planes are used even when only 34
// scales.
#[test]
fn unscaled_layers_use_the_non_scaling_planes() {
    let layers = [window(2, 0, 0), window(3, 400, 1), window(4, 800, 2)];
    let advice = run(&only_34_scales(), &layers);
    assert!(advice.is_direct());
    let mut planes: Vec<u32> = (0..3).filter_map(|i| plane_of(&advice, i)).collect();
    planes.sort_unstable();
    assert_eq!(planes, [34, 42, 49]);
}

// The source rectangle, not the buffer, is compared with the destination.
#[test]
fn source_rect_size_decides_scaling() {
    // 192x270 of a 384x540 buffer shown at 384x540: 2x up, needs the scaler.
    let l = layer(2, Rect::new(0, 0, 192, 270), Rect::new(0, 0, 384, 540), 0);
    assert_eq!(plane_of(&run(&only_34_scales(), &[l]), 0), Some(34));
    let advice = run(&observed_caps(), &[l]);
    assert_eq!(composed(&advice), [0]);
    // The full source at the same size is 1:1 and needs none.
    assert!(run(&observed_caps(), &[window(2, 0, 0)]).is_direct());
}
