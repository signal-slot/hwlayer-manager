//! SoW §6 item 7 (protected or priority layers are kept, or the frame is
//! rejected, never silently weakened): the cases that
//! `sow6_priority_policy.rs`, `sow6_priority_core.rs` and `sow6_c_noweaken.rs`
//! do not pin. These are host tests only: no device, no hardware.
//!
//! Priority is expressed only through `z_order` and plane assignment; `Layer`
//! has no priority flag. So "priority layer kept" means: every layer of an
//! accepted plan is on a plane and the plane stacking follows `z_order`.
//!
//! Cases (all as found, no defect recorded):
//! (a) a backend check that refuses the first candidate (`set_check_hook`)
//!     makes the planner try the next one; the accepted plan still places
//!     every layer with z order preserved, and when the backend refuses all
//!     candidates the frame is rejected (`BackendRejected`), not weakened.
//! (b) `advise()` on a frame that does not fit: the composed run is a
//!     contiguous run of the *lowest* layers; the top layer keeps a plane.
//!     Direct planes are never given to a layer below one that is composed
//!     above it.
//! (c) a frame refused through `Engine::present` leaves scanout, the pending
//!     submission, the commit count and every buffer state unchanged.

use composition_core::{
    advise, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, BufferState,
    Capabilities, ComposeTarget, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps,
    OutputId, PixelFormat, Placement, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, Size,
    Verdict, Zpos,
};
use composition_fake::FakeBackend;
use std::cell::Cell;
use std::rc::Rc;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const XRGB: PixelFormat = PixelFormat::XRGB8888;

fn plane(id: u32, zpos: Zpos) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        zpos,
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    caps.formats.push(FormatModifier::linear(XRGB)).unwrap();
    caps
}

fn caps_of(planes: &[PlaneCaps]) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        caps.planes.push(*p).unwrap();
    }
    caps
}

fn info() -> BufferInfo {
    BufferInfo {
        size: SCREEN,
        format: XRGB,
        modifier: Modifier::LINEAR,
    }
}

fn engine(planes: &[PlaneCaps], buffers: u32) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps_of(planes)));
    for id in 1..=buffers {
        engine.register_buffer(BufferId(id), info()).unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

fn layers(n: u32) -> Vec<Layer> {
    (0..n)
        .map(|i| Layer::new(BufferId(i + 1), FULL, FULL, i as i32))
        .collect()
}

/// Four overlay planes with a free stacking range, so that several legal
/// assignments of three layers exist and a refused first one has successors.
fn range_planes() -> Vec<PlaneCaps> {
    (0..4)
        .map(|i| plane(10 + i, Zpos::Range { min: 0, max: 3 }))
        .collect()
}

/// (a) The backend refuses the first candidate: the plan finally accepted
/// has every layer on its own plane and the programmed zpos strictly rises
/// with `z_order`. No layer is dropped or moved below another.
#[test]
fn refused_first_candidate_keeps_every_layer_in_z_order() {
    let mut e = engine(&range_planes(), 3);
    let calls = Rc::new(Cell::new(0u32));
    let seen = calls.clone();
    e.backend_mut().set_check_hook(move |_, _| {
        seen.set(seen.get() + 1);
        seen.get() > 1
    });
    let ls = layers(3);
    let frame = Frame {
        output: OUT,
        layers: &ls,
    };
    let plan = e.validate(&frame).expect("a later candidate is accepted");
    assert!(
        calls.get() >= 2,
        "the first candidate was offered and refused"
    );
    let mut a: Vec<_> = plan.assignments().to_vec();
    assert_eq!(a.len(), 3, "no layer dropped");
    a.sort_by_key(|x| x.layer);
    for (i, x) in a.iter().enumerate() {
        assert_eq!(x.layer, i);
    }
    let mut planes: Vec<_> = a.iter().map(|x| x.plane_index).collect();
    planes.sort_unstable();
    planes.dedup();
    assert_eq!(planes.len(), 3, "each layer on its own plane");
    assert!(
        a.windows(2).all(|w| w[0].zpos < w[1].zpos),
        "z order preserved: {a:?}"
    );
}

/// (a, all refused) When the backend refuses every candidate there is no
/// weaker plan to fall back on: the frame is rejected and nothing is shown.
#[test]
fn backend_refusing_every_candidate_rejects_the_frame() {
    let mut e = engine(&range_planes(), 3);
    e.backend_mut().set_check_hook(|_, _| false);
    let ls = layers(3);
    let frame = Frame {
        output: OUT,
        layers: &ls,
    };
    assert!(matches!(
        e.present(&frame),
        Err(Error::Plan(PlanError::BackendRejected { .. }))
    ));
    assert_eq!(e.backend().commit_count(), 0);
    assert_eq!(e.backend().pending(OUT), None);
    assert_eq!(e.backend().scanout(OUT), None);
}

struct Buffers;
impl BufferLookup for Buffers {
    fn buffer_info(&self, _: BufferId) -> Option<BufferInfo> {
        Some(info())
    }
}

/// (b) `advise` on three layers and two planes. As found: the layers that
/// are composed are the lowest ones, the top layer keeps a plane, and no
/// plane layer lies below a composed layer.
#[test]
fn advise_composes_the_lower_layers_and_keeps_the_top_on_a_plane() {
    let caps = caps_of(&[plane(10, Zpos::Fixed(0)), plane(11, Zpos::Fixed(1))]);
    let ls = layers(3);
    let frame = Frame {
        output: OUT,
        layers: &ls,
    };
    let options = AdviseOptions {
        compose: Some(ComposeTarget {
            format: XRGB,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    let advice = advise(&frame, &caps, &Buffers, &options, |_, _| Verdict::Accept)
        .expect("a composed run makes the frame fit");
    assert!(!advice.is_direct());
    let composed: Vec<usize> = advice
        .layers()
        .iter()
        .enumerate()
        .filter(|(_, l)| l.placement == Placement::Compose)
        .map(|(i, _)| i)
        .collect();
    assert!(!composed.is_empty());
    assert!(
        matches!(advice.layers()[2].placement, Placement::Plane(_)),
        "the top layer is never put in the composed run: {:?}",
        advice.layers()
    );
    let top = *composed.last().unwrap();
    assert_eq!(composed, (composed[0]..=top).collect::<Vec<_>>());
    for i in 0..top {
        assert_eq!(
            advice.layers()[i].placement,
            Placement::Compose,
            "no direct plane below a composed layer"
        );
    }
}

/// (b, refused) The same frame when the caller's check refuses the
/// candidate that keeps the top layer direct: the advice either still keeps
/// it on a plane or fails; it never returns a plan that hides it.
#[test]
fn advise_never_hides_the_top_layer() {
    let caps = caps_of(&[plane(10, Zpos::Fixed(0)), plane(11, Zpos::Fixed(1))]);
    let ls = layers(3);
    let frame = Frame {
        output: OUT,
        layers: &ls,
    };
    let options = AdviseOptions {
        compose: Some(ComposeTarget {
            format: XRGB,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    let mut first = true;
    let result = advise(&frame, &caps, &Buffers, &options, |_, _| {
        if core::mem::take(&mut first) {
            Verdict::TryNext
        } else {
            Verdict::Accept
        }
    });
    if let Ok(advice) = result {
        assert_ne!(advice.layers()[2].placement, Placement::Hidden);
    }
}

/// (c) A frame refused through `present` changes nothing: scanout, pending
/// submission, commit count and the state of every buffer stay as they were.
#[test]
fn present_refusal_leaves_scanout_pending_and_buffers_unchanged() {
    let mut e = engine(&[plane(10, Zpos::Fixed(0)), plane(11, Zpos::Fixed(1))], 4);
    let ok = layers(1);
    e.present(&Frame {
        output: OUT,
        layers: &ok,
    })
    .expect("one layer fits");
    let snapshot = |e: &Engine<FakeBackend>| {
        (
            e.backend().commit_count(),
            e.backend().pending(OUT),
            format!("{:?}", e.backend().scanout(OUT)),
            (1..=4)
                .map(|i| e.buffer_state(BufferId(i)))
                .collect::<Vec<Option<BufferState>>>(),
        )
    };
    let before = snapshot(&e);
    // Three layers on two planes (buffers 2..=4): rejected by the planner.
    let too_many: Vec<Layer> = (2..=4)
        .map(|b| Layer::new(BufferId(b), FULL, FULL, b as i32))
        .collect();
    assert!(matches!(
        e.present(&Frame {
            output: OUT,
            layers: &too_many,
        }),
        Err(Error::Plan(PlanError::NoPlane { .. }))
    ));
    assert_eq!(snapshot(&e), before);

    // Same for a refusal by the backend check.
    e.backend_mut().set_check_hook(|_, _| false);
    let two = [
        Layer::new(BufferId(2), FULL, FULL, 0),
        Layer::new(BufferId(3), FULL, FULL, 1),
    ];
    assert!(matches!(
        e.present(&Frame {
            output: OUT,
            layers: &two,
        }),
        Err(Error::Plan(PlanError::BackendRejected { .. }))
    ));
    assert_eq!(snapshot(&e), before);
}
