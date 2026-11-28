//! SoW §1 Objective 3: expose capabilities and validate a proposed
//! composition before committing it, with no side effects.
//!
//! Host test on the fake backend: an engine-logic result only, not evidence
//! for any milestone or hardware claim.
//!
//! No commit without a Plan from validate: `Engine::commit` takes a `&Plan`
//! (crates/composition-core/src/engine.rs, `pub fn commit`), and `Plan` has
//! private fields and only a `pub(crate)` constructor
//! (crates/composition-core/src/planner.rs, `pub struct Plan` and
//! `Plan::EMPTY`), so code outside composition-core cannot build one; the
//! type system enforces it. This file compiles as an outside crate and so
//! shows it. `Engine::present` validates and commits in one call; it is not
//! a way around validation.
//! Stale-plan rejection is covered by sow3_plan_invalidation.rs, not here.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayBackend, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Rect, Size, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const P0: PlaneId = PlaneId(10);

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1280, 720),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: P0,
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::RGB565))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn engine() -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps()));
    for buffer in [A, B] {
        engine
            .register_buffer(
                buffer,
                BufferInfo {
                    size: Size::new(1280, 720),
                    format: PixelFormat::RGB565,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn layer(buffer: BufferId) -> Layer {
    Layer::new(buffer, FULL, FULL, 0)
}

fn drain(engine: &mut Engine<FakeBackend>) -> usize {
    let mut n = 0;
    while engine.poll_event().unwrap().is_some() {
        n += 1;
    }
    n
}

#[test]
fn validate_changes_no_committed_or_buffer_state() {
    let mut engine = engine();
    let layers = [layer(A)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    assert_eq!(plan.assignments().len(), 1);

    let backend = engine.backend();
    assert_eq!(backend.commit_count(), 0);
    assert!(backend.pending(OUT).is_none());
    assert!(backend.scanout(OUT).is_none());
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));
    assert_eq!(drain(&mut engine), 0, "validate queues no events");

    // Validating again is repeatable and equally effect free.
    let again = engine.validate(&frame).unwrap();
    assert_eq!(again, plan);
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(drain(&mut engine), 0);
}

#[test]
fn failed_validation_leaves_previous_frame_and_buffers_unchanged() {
    let mut engine = engine();
    let first_layers = [layer(A)];
    engine
        .present(&Frame {
            output: OUT,
            layers: &first_layers,
        })
        .unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), 1, "presented");
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));

    let shown = [PlaneState {
        plane: P0,
        buffer: A,
        zpos: 0,
    }];
    assert_eq!(engine.backend().scanout(OUT).unwrap(), shown);
    let commits = engine.backend().commit_count();

    // Reject the next proposal at the backend's final check.
    engine.backend_mut().set_check_hook(|_, _| false);
    let layers = [layer(B)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert!(engine.validate(&frame).is_err());
    // An unregistered buffer fails in the engine itself.
    let bad = [layer(BufferId(99))];
    assert!(engine
        .validate(&Frame {
            output: OUT,
            layers: &bad,
        })
        .is_err());

    assert_eq!(engine.backend().commit_count(), commits);
    assert!(engine.backend().pending(OUT).is_none());
    assert_eq!(engine.backend().scanout(OUT).unwrap(), shown);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Ready));
    assert_eq!(drain(&mut engine), 0, "a failed validate queues no events");

    // The failed attempts did not break the engine: with the hook accepting,
    // the same frame validates and commits.
    engine.backend_mut().set_check_hook(|_, _| true);
    let plan = engine.validate(&frame).unwrap();
    engine.commit(&frame, &plan).unwrap();
    assert_eq!(engine.buffer_state(B), Some(BufferState::Submitted));
}

#[test]
fn a_commit_needs_a_plan_from_validate() {
    let mut engine = engine();
    let layers = [layer(A)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    // The only way to obtain a Plan is validate (see the file head).
    let plan = engine.validate(&frame).unwrap();
    assert_eq!(engine.backend().commit_count(), 0);
    let submission = engine.commit(&frame, &plan).unwrap();
    assert_eq!(engine.backend().commit_count(), 1);
    assert_eq!(engine.backend().pending(OUT), Some(submission));
}

#[test]
fn capabilities_are_the_same_before_and_after_validate() {
    let mut engine = engine();
    let before = *engine.capabilities();
    assert_eq!(before, caps());

    let layers = [layer(A)];
    let ok = Frame {
        output: OUT,
        layers: &layers,
    };
    engine.validate(&ok).unwrap();
    assert_eq!(*engine.capabilities(), before);

    engine.backend_mut().set_check_hook(|_, _| false);
    let result: Result<_, Error> = engine.validate(&ok);
    assert!(result.is_err());
    assert_eq!(*engine.capabilities(), before);

    // What the backend reports is unchanged as well.
    let mut reported = Capabilities::default();
    engine.backend_mut().capabilities(&mut reported);
    assert_eq!(reported, before);
}
