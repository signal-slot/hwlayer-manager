//! Baseline of `composition_core::advise` next to the fake `Engine`, as it is
//! TODAY: stateless.
//!
//! `docs/engine-advise-stateful-design.md` designs a stateful
//! `Engine::advise` (waiting on the WP5-03 owner decisions). These tests
//! describe the stateless baseline and must change on purpose, in the same
//! change, when the stateful version lands; a failure here then is a
//! decision to record, not a regression to hide. Host tests on the fake
//! backend: a model, not a hardware result. Public API only.
//!
//! The scenes are small and local (two outputs, a primary and an overlay
//! plane each); the recorded driver scenes are in `advise_scenes.rs` and
//! `advise_vs_plan.rs`, whose relations are not repeated here.
//!
//! - (a) the advice does not depend on what was committed in between;
//! - (b) the advice agrees with what the engine commits. A direct advice is
//!   compared with the planes the fake scans out (plane, buffer, zpos). For a
//!   frame the engine refuses, advice only has to say "not direct" and name a
//!   composed run; which plane the composed run later gets is not promised
//!   (advice is advisory, not a plan), so only the reduced frame it
//!   describes is committed and checked to be accepted;
//! - (c) one output's advice does not change when another output commits.

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, Engine, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Verdict, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT_A: OutputId = OutputId(0);
const OUT_B: OutputId = OutputId(1);
const SCREEN: Size = Size::new(640, 480);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const XR24: PixelFormat = PixelFormat::XRGB8888;
/// Composition buffer of output A.
const TARGET_A: BufferId = BufferId(900);

/// Buffers 1..=3 belong to output A, 11..=12 to output B.
const BUFFERS: [BufferId; 6] = [
    BufferId(1),
    BufferId(2),
    BufferId(3),
    BufferId(11),
    BufferId(12),
    TARGET_A,
];

fn info() -> BufferInfo {
    BufferInfo {
        size: SCREEN,
        format: XR24,
        modifier: Modifier::LINEAR,
    }
}

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        BUFFERS.contains(&buffer).then(info)
    }
}

/// Two outputs; each has its own primary (fixed zpos 0) and one overlay.
fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    for (index, id) in [OUT_A, OUT_B].into_iter().enumerate() {
        caps.outputs
            .push(OutputCaps {
                id,
                size: SCREEN,
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mask = 1u32 << index;
        for (n, kind) in [PlaneKind::Primary, PlaneKind::Overlay]
            .into_iter()
            .enumerate()
        {
            let mut plane = PlaneCaps {
                id: PlaneId(10 * (index as u32 + 1) + n as u32),
                kind,
                outputs: mask,
                zpos: match kind {
                    PlaneKind::Primary => Zpos::Fixed(0),
                    _ => Zpos::Range { min: 1, max: 3 },
                },
                blend_modes: BlendMode::Opaque.mask(),
                ..PlaneCaps::default()
            };
            plane.formats.push(FormatModifier::linear(XR24)).unwrap();
            caps.planes.push(plane).unwrap();
        }
    }
    caps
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

fn engine() -> Engine<FakeBackend> {
    let mut e = Engine::new(FakeBackend::new(caps()));
    for b in BUFFERS {
        e.register_buffer(b, info()).unwrap();
        e.finish_write(b).unwrap();
    }
    e
}

/// Output A: three full-output layers, one more than A has planes.
fn layers_a() -> Vec<Layer> {
    (0..3)
        .map(|i| Layer::new(BufferId(1 + i), FULL, FULL, i as i32))
        .collect()
}

/// Output A with two layers: fits its two planes.
fn layers_a_direct() -> Vec<Layer> {
    layers_a()[..2].to_vec()
}

/// Output B: two layers, fits its two planes.
fn layers_b() -> Vec<Layer> {
    (0..2)
        .map(|i| Layer::new(BufferId(11 + i), FULL, FULL, i as i32))
        .collect()
}

fn advice_for(e: &Engine<FakeBackend>, output: OutputId, layers: &[Layer]) -> Advice {
    advise(
        &Frame { output, layers },
        e.capabilities(),
        &Buffers,
        &options(),
        |_, _| Verdict::Accept,
    )
    .unwrap()
}

fn present(e: &mut Engine<FakeBackend>, output: OutputId, layers: &[Layer]) {
    e.present(&Frame { output, layers }).unwrap();
    e.backend_mut().vsync();
    while e.poll_event().unwrap().is_some() {}
}

#[test]
fn advice_does_not_depend_on_committed_history() {
    let mut e = engine();
    for layers in [layers_a(), layers_a_direct()] {
        let before = advice_for(&e, OUT_A, &layers);
        // A frame committed on A itself, then another one.
        present(&mut e, OUT_A, &layers_a_direct());
        let after_same = advice_for(&e, OUT_A, &layers);
        present(&mut e, OUT_A, &layers_a()[1..]);
        let after_other = advice_for(&e, OUT_A, &layers);
        assert_eq!(before, after_same);
        assert_eq!(before, after_other);
    }
}

#[test]
fn direct_advice_is_what_the_engine_commits() {
    let mut e = engine();
    let layers = layers_a_direct();
    let advice = advice_for(&e, OUT_A, &layers);
    assert!(advice.is_direct());
    present(&mut e, OUT_A, &layers);
    let mut expected: Vec<PlaneState> = advice
        .layers()
        .iter()
        .zip(&layers)
        .map(|(l, layer)| match l.placement {
            Placement::Plane(a) => PlaneState {
                plane: a.plane,
                buffer: layer.buffer,
                zpos: a.zpos,
            },
            other => panic!("direct advice with {other:?}"),
        })
        .collect();
    let mut scanned = e.backend().scanout(OUT_A).unwrap().to_vec();
    expected.sort_by_key(|p| p.plane.0);
    scanned.sort_by_key(|p| p.plane.0);
    assert_eq!(scanned, expected);
}

/// The engine refuses a frame the advice calls not direct, and commits the
/// reduced frame (composed run replaced by the composition buffer). Where
/// the engine puts the composition buffer is not asserted: advice is not a
/// plan, so the two need not agree on it.
#[test]
fn indirect_advice_matches_the_refusal_and_its_reduced_frame_commits() {
    let mut e = engine();
    let layers = layers_a();
    let advice = advice_for(&e, OUT_A, &layers);
    assert!(!advice.is_direct());
    assert!(e
        .present(&Frame {
            output: OUT_A,
            layers: &layers
        })
        .is_err());
    assert!(e.backend().scanout(OUT_A).is_none());

    // Inclusive `(low, high)`; all layers are visible, so positions are indices.
    let (start, end) = advice.compose_run().expect("a composed run");
    let mut reduced: Vec<Layer> = layers[..start].to_vec();
    reduced.push(Layer::new(TARGET_A, FULL, FULL, layers[start].z_order));
    reduced.extend_from_slice(&layers[end + 1..]);
    present(&mut e, OUT_A, &reduced);
    assert_eq!(e.backend().scanout(OUT_A).unwrap().len(), reduced.len());
}

#[test]
fn advice_for_one_output_ignores_commits_on_another() {
    let mut e = engine();
    let a_before = advice_for(&e, OUT_A, &layers_a());
    let b_before = advice_for(&e, OUT_B, &layers_b());
    present(&mut e, OUT_B, &layers_b());
    assert_eq!(advice_for(&e, OUT_A, &layers_a()), a_before);
    present(&mut e, OUT_A, &layers_a_direct());
    assert_eq!(advice_for(&e, OUT_B, &layers_b()), b_before);
    // Planes of A and B never mix in B's advice.
    for l in b_before.layers() {
        if let Placement::Plane(a) = l.placement {
            assert!(a.plane.0 >= 20, "output B advice uses plane {:?}", a.plane);
        }
    }
}
