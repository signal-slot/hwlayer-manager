//! SoW §3.1 bullet 2: capabilities include "available outputs, and commit
//! behavior". Host evidence only: fake backend, no hardware, nothing here
//! counts toward a milestone.
//!
//! What the core models:
//!
//! * available outputs: `Capabilities::outputs` (`OutputCaps`); a frame for an
//!   output not listed is refused by the planner (`PlanError::UnknownOutput`);
//! * commit behaviour: `Capabilities::replace_pending` (may a commit replace a
//!   submission not yet latched, or is it busy), plus the engine's latch
//!   timeout (`set_latch_timeout`, `advance_time`).
//!
//! Commit-behaviour aspects NOT modelled are listed as `#[ignore = "gap: ..."]`
//! tests at the end. Covering them needs a src change or an owner decision.
//! `pending_busy.rs` covers the busy path in more depth (backend `-EBUSY`).
//! Dimensions of `sow3_cap_dimensions.rs` are not repeated here.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId,
    PlaneKind, PresentError, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;

const FULL: Rect = Rect::new(0, 0, 1280, 720);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);

fn caps(replace_pending: bool, outputs: u32) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    for o in 0..outputs {
        caps.outputs
            .push(OutputCaps {
                id: OutputId(o),
                size: Size::new(1280, 720),
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(o + 1),
            kind: PlaneKind::Primary,
            outputs: 1 << o,
            zpos: Zpos::Fixed(0),
            blend_modes: BlendMode::Opaque.mask(),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::ARGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn engine(replace_pending: bool, outputs: u32) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps(replace_pending, outputs)));
    for buffer in [A, B] {
        engine
            .register_buffer(
                buffer,
                BufferInfo {
                    size: Size::new(1280, 720),
                    format: PixelFormat::ARGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn layers(buffer: BufferId) -> [Layer; 1] {
    [Layer::new(buffer, FULL, FULL, 0)]
}

fn frame(output: u32, layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OutputId(output),
        layers,
    }
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

// (a) available outputs

#[test]
fn frame_for_an_unlisted_output_is_rejected_without_side_effects() {
    let mut engine = engine(false, 1);
    let la = layers(A);
    let bad = frame(7, &la);
    assert_eq!(
        engine.validate(&bad),
        Err(Error::Plan(PlanError::UnknownOutput(OutputId(7))))
    );
    assert!(matches!(
        engine.present(&bad),
        Err(Error::Plan(PlanError::UnknownOutput(_)))
    ));
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.backend().pending(OutputId(7)), None);
    assert!(drain(&mut engine).is_empty());
    // The listed output still works.
    engine.present(&frame(0, &la)).unwrap();
}

#[test]
fn only_listed_outputs_accept_frames() {
    let mut engine = engine(false, 2);
    let (la, lb) = (layers(A), layers(B));
    engine.present(&frame(0, &la)).unwrap();
    engine.present(&frame(1, &lb)).unwrap();
    assert!(engine.validate(&frame(2, &la)).is_err());
}

// (b) commit behaviour: replace_pending

#[test]
fn replace_pending_false_refuses_a_second_commit_as_busy() {
    let mut engine = engine(false, 1);
    let (la, lb) = (layers(A), layers(B));
    engine.present(&frame(0, &la)).unwrap();
    assert_eq!(
        engine.present(&frame(0, &lb)),
        Err(Error::Present(PresentError::Busy(OutputId(0))))
    );
    assert_eq!(engine.backend().commit_count(), 1);
}

#[test]
fn replace_pending_true_replaces_and_drops_the_first() {
    let mut engine = engine(true, 1);
    let (la, lb) = (layers(A), layers(B));
    let first = engine.present(&frame(0, &la)).unwrap();
    let second = engine.present(&frame(0, &lb)).unwrap();
    assert_ne!(first, second);
    assert_eq!(engine.backend().commit_count(), 2);
    assert_eq!(engine.backend().pending(OutputId(0)), Some(second));
    let events = drain(&mut engine);
    assert!(
        events.iter().any(|e| matches!(
            e,
            DisplayEvent::Dropped { submission, .. } if *submission == first
        )),
        "{events:?}"
    );
    assert!(!events
        .iter()
        .any(|e| matches!(e, DisplayEvent::Presented { .. })));
}

#[test]
fn pending_is_tracked_per_output() {
    // Busy on output 0 does not block output 1.
    let mut engine = engine(false, 2);
    let (la, lb) = (layers(A), layers(B));
    engine.present(&frame(0, &la)).unwrap();
    assert!(engine.present(&frame(0, &lb)).is_err());
    engine.present(&frame(1, &lb)).unwrap();
}

#[test]
fn a_latch_frees_the_output_for_the_next_commit() {
    let mut engine = engine(false, 1);
    let (la, lb) = (layers(A), layers(B));
    let first = engine.present(&frame(0, &la)).unwrap();
    engine.backend_mut().vsync();
    assert!(drain(&mut engine).contains(&DisplayEvent::Presented {
        output: OutputId(0),
        submission: first,
    }));
    engine.present(&frame(0, &lb)).unwrap();
}

#[test]
fn latch_timeout_reports_a_submission_that_never_latches() {
    let mut engine = engine(false, 1);
    engine.set_latch_timeout(Some(10));
    let la = layers(A);
    engine.advance_time(0);
    engine.present(&frame(0, &la)).unwrap();
    engine.advance_time(5);
    assert!(drain(&mut engine).is_empty());
    engine.advance_time(20);
    let events = drain(&mut engine);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, DisplayEvent::LatchTimeout { .. })),
        "{events:?}"
    );
}

#[test]
fn no_latch_timeout_by_default() {
    let mut engine = engine(false, 1);
    let la = layers(A);
    engine.advance_time(0);
    engine.present(&frame(0, &la)).unwrap();
    engine.advance_time(1_000_000);
    assert!(drain(&mut engine).is_empty());
}

// (c) not modelled

#[test]
#[ignore = "gap: in-flight depth per output is a bool (replace_pending), not a count; a queue of N pending commits cannot be described"]
fn gap_in_flight_depth_per_output() {
    unimplemented!("needs an owner decision on a capability field such as max_in_flight");
}

#[test]
#[ignore = "gap: replace_pending is global, not per output; outputs with different policies cannot be described"]
fn gap_commit_policy_per_output() {
    unimplemented!("needs an owner decision: move the policy into OutputCaps");
}

#[test]
#[ignore = "gap: no capability says whether a commit blocks until latch or returns at once (async vs blocking)"]
fn gap_blocking_versus_async_commit() {
    unimplemented!("needs an owner decision on the API shape");
}

#[test]
#[ignore = "gap: latch timing (vsync-aligned, mid-frame, tearing/async flip) is not a capability; refresh_mhz is informational only"]
fn gap_latch_timing_capability() {
    unimplemented!("needs an owner decision on a latch-timing field");
}

#[test]
#[ignore = "gap: no output enable/disable (modeset, DPMS) state in the capabilities or engine"]
fn gap_output_enable_state() {
    unimplemented!("needs an owner decision; see the reconfiguration items");
}

#[test]
#[ignore = "gap: no atomic multi-output commit; commits are per output, with no cross-output sync capability"]
fn gap_atomic_multi_output_commit() {
    unimplemented!("needs an owner decision on the API shape");
}
