//! SoW §3.1 bullet 1: the layer model fields reach the plan or the backend
//! unchanged, and changing only one of them between two frames changes what
//! the backend commits.
//!
//! Covered here: z-order, blend mode, alpha, pixel format and modifier.
//! Rectangles and clipping are in `sow3_clipping.rs`.
//!
//! How each field is observed (host fake, never milestone evidence):
//!
//! * z-order: `Plan::assignments()[..].zpos` and the fake's `scanout()`
//!   (`PlaneState::zpos`).
//! * blend mode, alpha: the `Frame` the backend receives in `check`
//!   (captured with `set_check_hook`). The `Plan` and `PlaneState` have no
//!   field for them.
//! * pixel format, modifier: they are registered buffer metadata, not layer
//!   fields; neither `Frame`, `Plan` nor `PlaneState` carries them. They are
//!   observed through their effect: which plane the plan picks, and so the
//!   committed plane.
//!
//! Gaps (need a src change or an owner decision; none made here):
//!
//! * `FakeBackend`'s committed state (`PlaneState`) records only plane,
//!   buffer and zpos. Blend, alpha, format and modifier as programmed cannot
//!   be read back from it. The tests prove "reaches the backend call", not
//!   "is programmed into the committed state".
//! * `DisplayBackend::check`/`commit` receive no buffer metadata, so a real
//!   backend must keep its own copy of the format and modifier it was told.

use std::cell::RefCell;
use std::rc::Rc;

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
    ALPHA_OPAQUE,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const SIZE: Size = Size::new(640, 480);
const MOD_X: Modifier = Modifier(0x0123_4567);
const ARGB: PixelFormat = PixelFormat::ARGB8888;
const ALL_BLEND: u8 = 0b111;

fn plane(id: u32, kind: PlaneKind, formats: &[FormatModifier]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        zpos: Zpos::Range { min: 0, max: 7 },
        plane_alpha: true,
        blend_modes: ALL_BLEND,
        ..PlaneCaps::default()
    };
    for f in formats {
        caps.formats.push(*f).unwrap();
    }
    caps
}

fn caps(planes: &[PlaneCaps]) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        caps.planes.push(*p).unwrap();
    }
    caps
}

type Seen = Rc<RefCell<Vec<Vec<Layer>>>>;

fn engine(
    planes: &[PlaneCaps],
    buffers: &[(u32, PixelFormat, Modifier)],
) -> (Engine<FakeBackend>, Seen) {
    let mut backend = FakeBackend::new(caps(planes));
    let seen: Seen = Rc::default();
    let sink = seen.clone();
    backend.set_check_hook(move |frame: &Frame<'_>, _| {
        sink.borrow_mut().push(frame.layers.to_vec());
        true
    });
    let mut engine = Engine::new(backend);
    for (id, format, modifier) in buffers {
        let b = BufferId(*id);
        let info = BufferInfo {
            size: SIZE,
            format: *format,
            modifier: *modifier,
        };
        engine.register_buffer(b, info).unwrap();
        engine.finish_write(b).unwrap();
    }
    (engine, seen)
}

/// Presents `layers`, latches it, and returns the plan.
fn show(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> composition_core::Plan {
    let frame = Frame {
        output: OUT,
        layers,
    };
    let plan = engine.validate(&frame).unwrap();
    engine.commit(&frame, &plan).unwrap();
    engine.backend_mut().vsync();
    while engine.poll_event().unwrap().is_some() {}
    plan
}

fn any_planes() -> Vec<PlaneCaps> {
    let f = [FormatModifier::linear(ARGB)];
    vec![
        plane(1, PlaneKind::Primary, &f),
        plane(2, PlaneKind::Overlay, &f),
    ]
}

fn base(buffer: u32, z: i32) -> Layer {
    Layer::new(BufferId(buffer), FULL, FULL, z)
}

fn zpos_of(engine: &Engine<FakeBackend>, buffer: u32) -> i32 {
    engine
        .backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .find(|p| p.buffer == BufferId(buffer))
        .unwrap()
        .zpos
}

fn two_buffers() -> [(u32, PixelFormat, Modifier); 2] {
    [(1, ARGB, Modifier::LINEAR), (2, ARGB, Modifier::LINEAR)]
}

#[test]
fn z_order_reaches_plan_and_committed_state() {
    let (mut e, _) = engine(&any_planes(), &two_buffers());
    let mut a = base(1, 0);
    a.blend = BlendMode::Premultiplied;
    let mut b = base(2, 1);
    b.blend = BlendMode::Premultiplied;
    show(&mut e, &[a, b]);
    assert!(zpos_of(&e, 1) < zpos_of(&e, 2), "larger z_order is on top");
    let before = e.backend().scanout(OUT).unwrap().to_vec();

    // Only the z-order changes: the two layers swap.
    a.z_order = 1;
    b.z_order = 0;
    let plan = show(&mut e, &[a, b]);
    assert!(zpos_of(&e, 2) < zpos_of(&e, 1));
    assert_ne!(e.backend().scanout(OUT).unwrap(), before.as_slice());
    // The plan carries the programmed position per layer index.
    let pos = |layer: usize| {
        plan.assignments()
            .iter()
            .find(|x| x.layer == layer)
            .unwrap()
            .zpos
    };
    assert!(pos(1) < pos(0));
}

#[test]
fn equal_z_order_stacks_later_on_top() {
    let (mut e, _) = engine(&any_planes(), &two_buffers());
    show(&mut e, &[base(1, 3), base(2, 3)]);
    assert!(zpos_of(&e, 1) < zpos_of(&e, 2));
}

#[test]
fn blend_mode_reaches_backend_and_changes_frame() {
    let (mut e, seen) = engine(&any_planes(), &[(1, ARGB, Modifier::LINEAR)]);
    let mut l = base(1, 0);
    let mut last = None;
    for mode in [
        BlendMode::Opaque,
        BlendMode::Premultiplied,
        BlendMode::Coverage,
    ] {
        l.blend = mode;
        show(&mut e, &[l]);
        let got = seen.borrow().last().unwrap()[0];
        assert_eq!(got.blend, mode);
        assert_eq!(got, l, "no other field changes on the way");
        assert_ne!(Some(got.blend), last);
        last = Some(got.blend);
    }
}

#[test]
fn alpha_reaches_backend_and_changes_frame() {
    let (mut e, seen) = engine(&any_planes(), &[(1, ARGB, Modifier::LINEAR)]);
    let mut l = base(1, 0);
    assert_eq!(l.alpha, ALPHA_OPAQUE);
    show(&mut e, &[l]);
    l.alpha = 0x4321;
    show(&mut e, &[l]);
    let seen = seen.borrow();
    let opaque = seen[seen.len() - 2][0];
    let half = seen[seen.len() - 1][0];
    assert_eq!(opaque.alpha, ALPHA_OPAQUE);
    assert_eq!(half.alpha, 0x4321);
    let restored = Layer {
        alpha: ALPHA_OPAQUE,
        ..half
    };
    assert_eq!(restored, opaque);
}

#[test]
fn pixel_format_selects_the_committed_plane() {
    // Plane 1 takes only ARGB8888, plane 2 only RGB565.
    let planes = [
        plane(1, PlaneKind::Primary, &[FormatModifier::linear(ARGB)]),
        plane(
            2,
            PlaneKind::Primary,
            &[FormatModifier::linear(PixelFormat::RGB565)],
        ),
    ];
    let buffers = [
        (1, ARGB, Modifier::LINEAR),
        (2, PixelFormat::RGB565, Modifier::LINEAR),
    ];
    let (mut e, _) = engine(&planes, &buffers);
    let plan = show(&mut e, &[base(1, 0)]);
    assert_eq!(plan.assignments()[0].plane, PlaneId(1));
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].plane, PlaneId(1));

    // Only the buffer's format differs between the frames.
    let plan = show(&mut e, &[base(2, 0)]);
    assert_eq!(plan.assignments()[0].plane, PlaneId(2));
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].plane, PlaneId(2));
}

#[test]
fn modifier_selects_the_committed_plane() {
    let planes = [
        plane(1, PlaneKind::Primary, &[FormatModifier::linear(ARGB)]),
        plane(
            2,
            PlaneKind::Primary,
            &[FormatModifier {
                format: ARGB,
                modifier: MOD_X,
            }],
        ),
    ];
    let (mut e, _) = engine(&planes, &[(1, ARGB, Modifier::LINEAR), (2, ARGB, MOD_X)]);
    let plan = show(&mut e, &[base(1, 0)]);
    assert_eq!(plan.assignments()[0].plane, PlaneId(1));
    let plan = show(&mut e, &[base(2, 0)]);
    assert_eq!(plan.assignments()[0].plane, PlaneId(2));
    assert_eq!(e.backend().scanout(OUT).unwrap()[0].plane, PlaneId(2));
}
