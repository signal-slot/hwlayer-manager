//! `composition_core::advise` called once per output when two outputs share
//! one `Capabilities` and part of the plane pool: the coexistence case
//! (a compositor owns one output, the lease holder the other).
//!
//! The topology is a MODEL, not a hardware result: output 0 (A) reaches
//! primary 10 and overlays 11, 12; output 1 (B) reaches primary 20 and
//! overlays 21, 22; plane 30 is an overlay both reach (mask 0b11), added only
//! where a test says so. Plane reach is the `outputs` mask of each plane.
//!
//! What `advise` documents (crates/composition-core/src/advise.rs): it keeps
//! no state between calls, the same input always gives the same advice, and it
//! only considers planes whose mask reaches the frame's output. The caller's
//! `accept` check (such as a TEST_ONLY commit) is the arbiter. So:
//! - (a) advice for one output never names a plane the other alone reaches;
//! - (b) a plane both outputs reach is offered to both, independently of call
//!   order; nothing in `advise` claims it for one output. A caller's check can
//!   (and here does) arbitrate;
//! - (c) changing B's scene leaves A's advice unchanged when the planes are
//!   disjoint (and also when one is shared, because nothing is remembered).
//!
//! API gap: `advise` has no cross-output claim set, so "output A holds plane
//! 30, so B must not use it" can only be expressed through the `accept` check.

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    Placement, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Verdict, Zpos,
};
use composition_fake::FakeBackend;

const A: OutputId = OutputId(0);
const B: OutputId = OutputId(1);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const SMALL: Rect = Rect::new(0, 0, 64, 64);
const XR24: PixelFormat = PixelFormat::XRGB8888;

const BG: BufferId = BufferId(1);
const WIN: BufferId = BufferId(2);

const A_PRIMARY: PlaneId = PlaneId(10);
const A_OVERLAYS: [PlaneId; 2] = [PlaneId(11), PlaneId(12)];
const B_PRIMARY: PlaneId = PlaneId(20);
const B_OVERLAYS: [PlaneId; 2] = [PlaneId(21), PlaneId(22)];
const SHARED: PlaneId = PlaneId(30);

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let size = match buffer {
            BG => SCREEN,
            WIN => Size::new(64, 64),
            _ => return None,
        };
        Some(BufferInfo {
            size,
            format: XR24,
            modifier: Modifier::LINEAR,
        })
    }
}

fn plane(id: PlaneId, kind: PlaneKind, zpos: Zpos, outputs: u32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id,
        kind,
        outputs,
        zpos,
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    p.formats.push(FormatModifier::linear(XR24)).unwrap();
    p
}

fn primary(id: PlaneId, outputs: u32) -> PlaneCaps {
    plane(id, PlaneKind::Primary, Zpos::Fixed(0), outputs)
}

fn overlay(id: PlaneId, outputs: u32) -> PlaneCaps {
    plane(
        id,
        PlaneKind::Overlay,
        Zpos::Range { min: 1, max: 8 },
        outputs,
    )
}

/// Both outputs, their own primaries and overlays, and the shared overlay if
/// `shared`.
fn caps(shared: bool) -> Capabilities {
    let mut caps = Capabilities::default();
    for id in [A, B] {
        caps.outputs
            .push(OutputCaps {
                id,
                size: SCREEN,
                refresh_mhz: 60_000,
            })
            .unwrap();
    }
    caps.planes.push(primary(A_PRIMARY, 0b01)).unwrap();
    for id in A_OVERLAYS {
        caps.planes.push(overlay(id, 0b01)).unwrap();
    }
    caps.planes.push(primary(B_PRIMARY, 0b10)).unwrap();
    for id in B_OVERLAYS {
        caps.planes.push(overlay(id, 0b10)).unwrap();
    }
    if shared {
        caps.planes.push(overlay(SHARED, 0b11)).unwrap();
    }
    caps
}

/// Only the shared overlay and the two primaries.
fn caps_shared_only() -> Capabilities {
    let mut caps = caps(false);
    let keep = [A_PRIMARY, B_PRIMARY];
    let mut only = Capabilities::default();
    for o in caps.outputs.iter() {
        only.outputs.push(*o).unwrap();
    }
    for p in caps.planes.iter().filter(|p| keep.contains(&p.id)) {
        only.planes.push(*p).unwrap();
    }
    only.planes.push(overlay(SHARED, 0b11)).unwrap();
    caps = only;
    caps
}

/// A background plus `windows` small windows, bottom to top.
fn scene(windows: usize) -> Vec<Layer> {
    let mut layers = vec![Layer::new(BG, FULL, FULL, 0)];
    for n in 0..windows {
        layers.push(Layer::new(
            WIN,
            SMALL,
            Rect::new(20 * n as i32, 20 * n as i32, 64, 64),
            n as i32 + 1,
        ));
    }
    layers
}

fn options() -> AdviseOptions {
    AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    }
}

fn advise_for(output: OutputId, layers: &[Layer], caps: &Capabilities) -> Advice {
    advise(
        &Frame { output, layers },
        caps,
        &Buffers,
        &options(),
        |_, _| Verdict::Accept,
    )
    .expect("advice")
}

/// Planes the advice uses: layers on planes plus the composition target.
fn planes_used(advice: &Advice) -> Vec<PlaneId> {
    let mut used: Vec<PlaneId> = advice
        .layers()
        .iter()
        .filter_map(|l| match l.placement {
            Placement::Plane(a) => Some(a.plane),
            _ => None,
        })
        .collect();
    used.extend(advice.compose().map(|a| a.plane));
    used
}

fn exclusive_to(output: OutputId, plane: PlaneId) -> bool {
    let (other_primary, other_overlays) = if output == A {
        (B_PRIMARY, B_OVERLAYS)
    } else {
        (A_PRIMARY, A_OVERLAYS)
    };
    plane != other_primary && !other_overlays.contains(&plane)
}

// (a) Disjoint pools: each output's advice stays on planes it reaches, for
// scenes that fit directly and for scenes that need composing.
#[test]
fn advice_uses_no_plane_only_the_other_output_reaches() {
    let caps = caps(false);
    for windows in 0..=5 {
        let layers = scene(windows);
        for output in [A, B] {
            let advice = advise_for(output, &layers, &caps);
            let used = planes_used(&advice);
            assert!(!used.is_empty());
            for p in &used {
                assert!(exclusive_to(output, *p), "{output:?} got {p:?}");
            }
            let mut sorted = used.clone();
            sorted.sort_unstable_by_key(|p| p.0);
            sorted.dedup();
            assert_eq!(sorted.len(), used.len(), "a plane is used twice");
        }
    }
}

// (a) The same holds when the scene is too large for the output's own planes:
// B has primary + 2 overlays, so 4 layers on B is 1 more than fits, and the
// plane A has spare is not borrowed.
#[test]
fn spare_planes_of_the_other_output_are_not_borrowed() {
    let caps = caps(false);
    let layers = scene(3);
    let advice = advise_for(B, &layers, &caps);
    assert!(!advice.is_direct());
    assert!(advice.compose().is_some());
    for p in planes_used(&advice) {
        assert!(!A_OVERLAYS.contains(&p) && p != A_PRIMARY);
    }
    // The same scene on A is equally short and equally composed.
    let on_a = advise_for(A, &layers, &caps);
    assert_eq!(on_a.compose_run(), advice.compose_run());
    assert_eq!(on_a.promoted(), advice.promoted());
}

// (c) With disjoint planes B's scene does not change A's advice, and the
// reverse; the first call of each is the baseline.
#[test]
fn changing_one_outputs_scene_leaves_the_other_advice_unchanged() {
    let caps = caps(false);
    let a_layers = scene(2);
    let b_layers = scene(1);
    let a_base = advise_for(A, &a_layers, &caps);
    let b_base = advise_for(B, &b_layers, &caps);
    for windows in 0..=6 {
        let _ = advise_for(B, &scene(windows), &caps);
        assert_eq!(advise_for(A, &a_layers, &caps), a_base);
    }
    for windows in 0..=6 {
        let _ = advise_for(A, &scene(windows), &caps);
        assert_eq!(advise_for(B, &b_layers, &caps), b_base);
    }
}

// (c) Adding or removing the other output's planes does not change the advice
// either: the A-only advice is the same on a topology without B's overlays.
#[test]
fn advice_does_not_depend_on_planes_the_output_cannot_reach() {
    let full = caps(false);
    let mut a_only = Capabilities::default();
    for o in full.outputs.iter() {
        a_only.outputs.push(*o).unwrap();
    }
    for p in full.planes.iter().filter(|p| p.outputs == 0b01) {
        a_only.planes.push(*p).unwrap();
    }
    for windows in 0..=4 {
        let layers = scene(windows);
        let with = advise_for(A, &layers, &full);
        let without = advise_for(A, &layers, &a_only);
        assert_eq!(planes_used(&with), planes_used(&without));
        assert_eq!(with.layers(), without.layers());
        assert_eq!(with.compose_run(), without.compose_run());
    }
}

// (b) One shared plane in the pool: it is in both outputs' reach, so each
// advice may name it. `advise` keeps no state, so the advice for B is the same
// whether or not A was advised first, and both name the shared plane.
#[test]
fn a_shared_plane_is_offered_to_both_outputs_independently() {
    let caps = caps_shared_only();
    let layers = scene(1);
    let a_first = (advise_for(A, &layers, &caps), advise_for(B, &layers, &caps));
    let b_first = {
        let b = advise_for(B, &layers, &caps);
        (advise_for(A, &layers, &caps), b)
    };
    assert_eq!(a_first, b_first, "call order does not matter");
    for advice in [&a_first.0, &a_first.1] {
        assert!(advice.is_direct());
        assert!(planes_used(advice).contains(&SHARED));
    }
    // Per-output primaries stay per output.
    assert!(planes_used(&a_first.0).contains(&A_PRIMARY));
    assert!(!planes_used(&a_first.0).contains(&B_PRIMARY));
    assert!(planes_used(&a_first.1).contains(&B_PRIMARY));
    assert!(!planes_used(&a_first.1).contains(&A_PRIMARY));
}

// (b) With the shared plane present, a scene change on B does not change A's
// advice (nothing is remembered), even though both can name plane 30.
#[test]
fn shared_plane_does_not_couple_the_advice_of_two_calls() {
    let caps = caps(true);
    let a_layers = scene(3);
    let a_base = advise_for(A, &a_layers, &caps);
    assert!(
        planes_used(&a_base).contains(&SHARED),
        "A needs the shared plane"
    );
    for windows in 0..=5 {
        let _ = advise_for(B, &scene(windows), &caps);
        assert_eq!(advise_for(A, &a_layers, &caps), a_base);
    }
    // And both outputs claim it for the same scene: double booking is visible
    // in the advice, which is what the caller's check has to resolve.
    let b_same = advise_for(B, &a_layers, &caps);
    assert!(planes_used(&b_same).contains(&SHARED));
}

// (b) The caller's check is the arbiter: a hook that refuses the shared plane
// for B once A holds it makes B's advice avoid it (here by composing).
#[test]
fn a_caller_check_can_keep_the_shared_plane_out_of_the_second_output() {
    let caps = caps(true);
    let layers = scene(3);
    let a = advise_for(A, &layers, &caps);
    assert!(planes_used(&a).contains(&SHARED));

    let mut checks = 0u32;
    let b = advise(
        &Frame {
            output: B,
            layers: &layers,
        },
        &caps,
        &Buffers,
        &options(),
        |plan, _| {
            checks += 1;
            if plan.assignments().iter().any(|x| x.plane == SHARED) {
                Verdict::TryNext
            } else {
                Verdict::Accept
            }
        },
    )
    .expect("advice");
    assert!(checks >= 1);
    assert_eq!(b.backend_checks(), checks);
    assert!(!planes_used(&b).contains(&SHARED));
    assert!(!b.is_direct(), "without the shared plane B must compose");
}

// The fake backend is used only for the topology type check: the capability
// data above is what a `FakeBackend` would report to an engine.
#[test]
fn the_topology_is_accepted_by_the_fake_backend() {
    let _ = FakeBackend::new(caps(true));
}
