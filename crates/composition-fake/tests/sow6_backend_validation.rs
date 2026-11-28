//! SoW §6 item 5: "Run backend-specific final validation (e.g., atomic
//! TEST_ONLY on Linux)".
//!
//! The engine asks the backend to `check` every candidate assignment the
//! planner proposes, and commits only a plan some check accepted. The cases
//! here pin that contract through `FakeBackend::set_check_hook`,
//! `check_count` and `commit_count`. Plan/frame/generation binding is also
//! touched in `engine.rs`; here it is stated from the point of view of the
//! backend check.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Trace,
    TraceEvent, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const XRGB: PixelFormat = PixelFormat::XRGB8888;

/// Three interchangeable full-screen planes, so that one layer has three
/// legal assignments.
fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for id in [10, 11, 12] {
        let mut plane = PlaneCaps {
            id: PlaneId(id),
            kind: PlaneKind::Overlay,
            outputs: 1,
            zpos: Zpos::Fixed(id as i32 - 10),
            blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
            ..PlaneCaps::default()
        };
        plane.formats.push(FormatModifier::linear(XRGB)).unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn engine() -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps()));
    for id in [1, 2] {
        engine
            .register_buffer(
                BufferId(id),
                BufferInfo {
                    size: SCREEN,
                    format: XRGB,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

fn layer(buffer: u32) -> Layer {
    Layer::new(BufferId(buffer), FULL, FULL, 0)
}

fn planes_of(plan: &composition_core::Plan) -> Vec<PlaneId> {
    plan.assignments().iter().map(|a| a.plane).collect()
}

/// Every candidate the hook saw, in order.
type Seen = Rc<RefCell<Vec<Vec<PlaneId>>>>;

/// Installs a hook that records the planes of every candidate it sees and
/// accepts those for which `accept` holds.
fn record(engine: &mut Engine<FakeBackend>, accept: impl Fn(&[PlaneId]) -> bool + 'static) -> Seen {
    let seen: Seen = Rc::default();
    let log = Rc::clone(&seen);
    engine.backend_mut().set_check_hook(move |_, plan| {
        let planes = planes_of(plan);
        let ok = accept(&planes);
        log.borrow_mut().push(planes);
        ok
    });
    seen
}

// (1) Every plan from validate passed a check, and commit never programs an
// assignment the check refused.
#[test]
fn a_validated_plan_has_passed_the_backend_check_and_commit_uses_that_plan() {
    let mut engine = engine();
    // The backend refuses planes 10 and 11 for a reason the model lacks.
    let seen = record(&mut engine, |planes| planes == [PlaneId(12)]);
    let layers = [layer(1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    assert!(engine.backend().check_count() >= 1);
    assert_eq!(
        engine.backend().commit_count(),
        0,
        "validate does not commit"
    );

    let accepted = planes_of(&plan);
    assert_eq!(accepted, [PlaneId(12)]);
    // Nothing was checked after the winner.
    assert_eq!(seen.borrow().last().unwrap(), &accepted);

    engine.commit(&frame, &plan).unwrap();
    engine.backend_mut().vsync();
    let shown: Vec<PlaneId> = engine
        .backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|p| p.plane)
        .collect();
    assert_eq!(shown, accepted);
    assert!(
        seen.borrow().contains(&shown),
        "the hook saw what was shown"
    );
}

#[test]
fn every_candidate_refused_means_no_plan_and_no_commit() {
    let mut engine = engine();
    let seen = record(&mut engine, |_| false);
    let layers = [layer(1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert!(engine.validate(&frame).is_err());
    assert!(engine.present(&frame).is_err());
    assert_eq!(engine.backend().commit_count(), 0);
    assert!(engine.backend().check_count() >= 1);
    assert_eq!(engine.backend().check_count() as usize, seen.borrow().len());
    assert_eq!(engine.backend().scanout(OUT), None);
    assert_eq!(engine.backend().pending(OUT), None);
}

// (2) TryNext, TryNext, Accept: the third candidate wins after three checks.
#[test]
fn two_refusals_then_acceptance_uses_the_third_candidate() {
    let mut engine = engine();
    let calls = Rc::new(Cell::new(0u32));
    let counter = Rc::clone(&calls);
    let seen: Seen = Rc::default();
    let log = Rc::clone(&seen);
    engine.backend_mut().set_check_hook(move |_, plan| {
        counter.set(counter.get() + 1);
        log.borrow_mut().push(planes_of(plan));
        counter.get() >= 3
    });
    let layers = [layer(1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    assert_eq!(engine.backend().check_count(), 3);
    assert_eq!(calls.get(), 3);
    let seen = seen.borrow();
    assert_eq!(seen.len(), 3);
    assert_eq!(planes_of(&plan), seen[2], "the plan is the third candidate");
    assert_ne!(seen[0], seen[1]);
    assert_ne!(seen[1], seen[2]);
    assert_ne!(seen[0], seen[2]);
}

// (3) A plan for another frame is refused, and nothing reaches the backend.
#[test]
fn committing_a_plan_of_another_frame_is_a_mismatch() {
    let mut engine = engine();
    let a = [layer(1)];
    let b = [layer(2)];
    let frame_a = Frame {
        output: OUT,
        layers: &a,
    };
    let frame_b = Frame {
        output: OUT,
        layers: &b,
    };
    let plan = engine.validate(&frame_a).unwrap();
    assert_eq!(engine.commit(&frame_b, &plan), Err(Error::PlanMismatch));
    assert_eq!(engine.backend().commit_count(), 0);
    // The plan is still good for its own frame.
    engine.commit(&frame_a, &plan).unwrap();
    assert_eq!(engine.backend().commit_count(), 1);
}

// (4) A plan made before set_capabilities is stale.
#[test]
fn committing_a_plan_made_before_a_capability_change_is_stale() {
    let mut engine = engine();
    let layers = [layer(1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    engine.backend_mut().set_capabilities(caps());
    assert_eq!(engine.commit(&frame, &plan), Err(Error::StalePlan));
    assert_eq!(engine.backend().commit_count(), 0);

    // A fresh validation works again.
    let plan = engine.validate(&frame).unwrap();
    engine.commit(&frame, &plan).unwrap();
}

// (5) present() runs the check before it commits. One log is shared by the
// check hook (what the backend sees) and the engine's trace sink (what the
// engine did): the hook runs first, then the engine's entries for the check
// and the validation, and the commit entry is last.
struct Sink(Rc<RefCell<Vec<&'static str>>>);

impl Trace for Sink {
    fn record(&mut self, _at: u64, event: TraceEvent<'_>) {
        let name = match event {
            TraceEvent::Check { .. } => "trace:check",
            TraceEvent::Validate { .. } => "trace:validate",
            TraceEvent::Commit { .. } => "trace:commit",
            _ => return,
        };
        self.0.borrow_mut().push(name);
    }
}

#[test]
fn present_runs_the_check_before_the_commit() {
    let order: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let mut engine = engine().with_trace(Sink(Rc::clone(&order)));
    let log = Rc::clone(&order);
    engine.backend_mut().set_check_hook(move |_, _| {
        log.borrow_mut().push("hook");
        true
    });
    let layers = [layer(1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };

    assert_eq!(engine.backend().commit_count(), 0);
    engine.present(&frame).unwrap();
    assert_eq!(
        *order.borrow(),
        ["hook", "trace:check", "trace:validate", "trace:commit"]
    );
    assert_eq!(engine.backend().check_count(), 1);
    assert_eq!(engine.backend().commit_count(), 1);
}

#[test]
fn present_of_a_refused_frame_never_commits() {
    // Order from the other side: a check that refuses stops present before
    // any commit, whatever the number of checks.
    let mut engine = engine();
    engine.backend_mut().set_check_hook(|_, _| false);
    let layers = [layer(1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert!(engine.present(&frame).is_err());
    assert!(engine.backend().check_count() >= 1);
    assert_eq!(engine.backend().commit_count(), 0);
}

// (6) Behaviour as found: commit does not re-run the backend check.
//
// On Linux the check is an atomic TEST_ONLY commit; state can change between
// test and commit (another client, a hotplug), and only the real commit
// failing would then catch it. The engine does not re-check; a refusal at
// commit comes from the backend's `commit` and leaves the engine unchanged.
#[test]
fn commit_does_not_recheck_a_validated_plan() {
    let mut engine = engine();
    let layers = [layer(1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let accept = Rc::new(Cell::new(true));
    let flag = Rc::clone(&accept);
    engine.backend_mut().set_check_hook(move |_, _| flag.get());
    let plan = engine.validate(&frame).unwrap();
    assert_eq!(engine.backend().check_count(), 1);

    // The hardware would now refuse the same plan...
    accept.set(false);
    // ...but commit does not ask: it goes through, with no further check.
    engine.commit(&frame, &plan).unwrap();
    assert_eq!(engine.backend().check_count(), 1);
    assert_eq!(engine.backend().commit_count(), 1);
}

#[test]
fn a_commit_the_hardware_refuses_after_a_good_check_leaves_the_engine_unchanged() {
    let mut engine = engine();
    let layers = [layer(1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    engine.backend_mut().fail_next_commits(1);
    assert!(matches!(
        engine.commit(&frame, &plan),
        Err(Error::Backend(_))
    ));
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.backend().pending(OUT), None);
    // The same plan can be committed once the hardware takes it.
    engine.commit(&frame, &plan).unwrap();
    assert_eq!(engine.backend().commit_count(), 1);
}
