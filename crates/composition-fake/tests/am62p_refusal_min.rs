//! Refusals on the AM62P DSS two-plane topology, on the fake engine.
//!
//! HOST SIMULATION, NOT A HARDWARE RESULT. Nothing here ran on a board.
//!
//! The topology is typed in from `docs/am62p-dss-source.md` and
//! `docs/am62p-dss-limits-source.md` (source reading only): one video port,
//! two planes, `vidl1` (lite, primary, cannot scale) and `vid` (full,
//! overlay, scales up to 16x and down to 4x with the 5-tap filter), zpos
//! 0..=1, linear buffers only.
//!
//! Choices that go beyond the source, all marked as such:
//! * Formats: the driver lists 28 formats for both pipes (limits study
//!   section 3); the topology here offers only ARGB8888, XRGB8888 and
//!   RGB565, the formats of the engine's two-plane scenes. A YUV buffer is
//!   refused because of that choice, not because of a DSS limit.
//! * Largest source: the limits study read no per-plane maximum ("not
//!   recorded"). The topology uses the mode limit, 4096x4096 (section 4),
//!   as a stand-in so that "larger than the plane allows" can be tried.
//!
//! The setup is copied from `am62p_safety.rs`; nothing is imported from it.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, ScaleLimits, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const PANEL: Size = Size::new(1024, 600);
/// `vidl1` is hardware plane 1 (primary), `vid` is plane 0 (overlay).
const VIDL1: PlaneId = PlaneId(1);
const VID: PlaneId = PlaneId(0);
const MAX_SRC: Size = Size::new(4096, 4096);
const ARGB: PixelFormat = PixelFormat::ARGB8888;

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: PANEL,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind, scaling) in [
        (VIDL1, PlaneKind::Primary, None),
        (
            VID,
            PlaneKind::Overlay,
            Some(ScaleLimits {
                // 16.16 fixed point, as `ScaleLimits` takes them.
                max_upscale: 16 << 16,
                max_downscale: 4 << 16,
            }),
        ),
    ] {
        let mut p = PlaneCaps {
            id,
            kind,
            outputs: 1,
            scaling,
            max_source: Some(MAX_SRC),
            plane_alpha: true,
            blend_modes: BlendMode::Premultiplied.mask() | BlendMode::Opaque.mask(),
            transforms: 0,
            zpos: Zpos::Range { min: 0, max: 1 },
            ..PlaneCaps::default()
        };
        for f in [
            PixelFormat::ARGB8888,
            PixelFormat::XRGB8888,
            PixelFormat::RGB565,
        ] {
            p.formats.push(FormatModifier::linear(f)).unwrap();
        }
        caps.planes.push(p).unwrap();
    }
    caps
}

type Eng = Engine<FakeBackend>;

fn engine() -> Eng {
    Engine::new(FakeBackend::new(caps()))
}

fn register(e: &mut Eng, id: u32, size: Size, format: PixelFormat) -> BufferId {
    let id = BufferId(id);
    e.register_buffer(
        id,
        BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.finish_write(id).unwrap();
    id
}

fn rect(s: Size) -> Rect {
    Rect::new(0, 0, s.width, s.height)
}

fn present(e: &mut Eng, layers: &[Layer]) -> Result<(), Error> {
    e.present(&Frame {
        output: OUT,
        layers,
    })
    .map(|_| ())
}

/// The error must be `NoPlane` and its reasons must contain `want`.
fn assert_no_plane(r: Result<(), Error>, want: RejectReasons) {
    match r {
        Err(Error::Plan(PlanError::NoPlane { reasons, .. })) => {
            assert!(reasons.contains(want), "reasons {reasons:?} lack {want:?}")
        }
        other => panic!("expected NoPlane with {want:?}, got {other:?}"),
    }
}

#[test]
fn baseline_two_layers_are_placed() {
    let mut e = engine();
    let bar = Size::new(1024, 100);
    let a = register(&mut e, 1, PANEL, ARGB);
    let b = register(&mut e, 2, bar, ARGB);
    let layers = [
        Layer::new(a, rect(PANEL), rect(PANEL), 0),
        Layer::new(b, rect(bar), Rect::new(0, 500, 1024, 100), 1),
    ];
    present(&mut e, &layers).unwrap();
}

#[test]
fn three_layers_exceed_two_planes() {
    let mut e = engine();
    let a = register(&mut e, 1, PANEL, ARGB);
    let small = Size::new(100, 100);
    let layers = [
        Layer::new(a, rect(PANEL), rect(PANEL), 0),
        Layer::new(a, rect(small), Rect::new(0, 0, 100, 100), 1),
        Layer::new(a, rect(small), Rect::new(200, 0, 100, 100), 2),
    ];
    // Two planes, three layers: some layer finds no plane left.
    match present(&mut e, &layers) {
        Err(Error::Plan(PlanError::NoPlane { layer, reasons })) => {
            assert!(layer <= 2);
            assert!(!reasons.is_empty());
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

#[test]
fn source_larger_than_plane_allows() {
    let mut e = engine();
    let big = Size::new(4097, 600);
    let a = register(&mut e, 1, big, ARGB);
    let layers = [Layer::new(a, rect(big), Rect::new(0, 0, 1024, 600), 0)];
    assert_no_plane(present(&mut e, &layers), RejectReasons::SOURCE_SIZE);
}

#[test]
fn format_the_planes_do_not_take() {
    let mut e = engine();
    // NV12 is in the driver's list (limits study); refused here only
    // because the topology offers just the scene formats.
    let a = register(&mut e, 1, PANEL, PixelFormat::NV12);
    let layers = [Layer::new(a, rect(PANEL), rect(PANEL), 0)];
    assert_no_plane(present(&mut e, &layers), RejectReasons::FORMAT);
}

#[test]
fn two_scaled_layers_but_only_vid_scales() {
    let mut e = engine();
    let s = Size::new(512, 300);
    let a = register(&mut e, 1, s, ARGB);
    let layers = [
        Layer::new(a, rect(s), rect(PANEL), 0),
        Layer::new(a, rect(s), rect(PANEL), 1),
    ];
    // The first scaled layer can take `vid`; the second finds `vidl1`
    // unable to scale and `vid` taken.
    assert_no_plane(present(&mut e, &layers), RejectReasons::SCALING);
}

#[test]
fn scale_beyond_the_vid_limit() {
    // 5x upscale, `vid` allows 16x: placed.
    let mut e = engine();
    let s = Size::new(205, 120);
    let up = register(&mut e, 1, s, ARGB);
    present(&mut e, &[Layer::new(up, rect(s), rect(PANEL), 0)]).unwrap();
    // 4000 -> 1024 wide is more than 3x but under 4x; use a source that
    // needs more than 4x: 4096 -> 1000 wide.
    let mut e = engine();
    let s = Size::new(4096, 600);
    let down = register(&mut e, 2, s, ARGB);
    let layers = [Layer::new(down, rect(s), Rect::new(0, 0, 1000, 600), 0)];
    assert_no_plane(present(&mut e, &layers), RejectReasons::SCALING);
}

#[test]
fn position_wholly_outside_the_panel() {
    let mut e = engine();
    let s = Size::new(100, 100);
    let a = register(&mut e, 1, s, ARGB);
    let layers = [Layer::new(a, rect(s), Rect::new(2000, 0, 100, 100), 0)];
    // NO REFUSAL: the engine has no reason for a destination wholly off the
    // panel. The layer is clipped away and the frame is accepted. Asserted
    // as that behaviour; listed in the handoff.
    assert!(present(&mut e, &layers).is_ok());
}

#[test]
fn scaled_layer_partly_off_panel_cannot_be_clipped() {
    let mut e = engine();
    let s = Size::new(100, 100);
    let a = register(&mut e, 1, s, ARGB);
    // 1.5x on `vid`, starting one pixel left of the panel: the visible part
    // would start at source pixel 2/3, not a whole pixel.
    let layers = [Layer::new(a, rect(s), Rect::new(-1, 0, 150, 150), 0)];
    assert!(matches!(
        present(&mut e, &layers),
        Err(Error::Plan(PlanError::CannotClip { layer: 0 }))
    ));
}
