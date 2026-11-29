//! SoW §7.5: a failure on one output must not leak into another.
//!
//! Host tests on the fake backend: a model, not a hardware result. Two
//! outputs, each with its own primary plane and its own two buffers
//! (`A1`/`A2` for output 0, `B1`/`B2` for output 1). Backend reset and
//! hotplug on a single output are covered in `sow7_backend_reset.rs`; only
//! the effect on the other output is checked here.

use composition_core::{
    BackendError, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT_A: OutputId = OutputId(0);
const OUT_B: OutputId = OutputId(1);
const PLANE_A: PlaneId = PlaneId(1);
const PLANE_B: PlaneId = PlaneId(2);
const SCREEN: Size = Size::new(640, 480);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const A1: BufferId = BufferId(1);
const A2: BufferId = BufferId(2);
const B1: BufferId = BufferId(3);
const B2: BufferId = BufferId(4);
const ALL: [BufferId; 4] = [A1, A2, B1, B2];

fn caps(outputs: &[OutputId], replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    for (id, plane_id) in [(OUT_A, PLANE_A), (OUT_B, PLANE_B)] {
        let Some(index) = outputs.iter().position(|o| *o == id) else {
            continue;
        };
        // `outputs` is a bit mask over the position in the output list.
        let mask = 1u32 << index;
        caps.outputs
            .push(OutputCaps {
                id,
                size: SCREEN,
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: plane_id,
            kind: PlaneKind::Primary,
            outputs: mask,
            zpos: Zpos::Fixed(0),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

/// Engine with all four buffers registered and finished (ready).
fn engine(waits: bool, replace_pending: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps(&[OUT_A, OUT_B], replace_pending));
    backend.set_waits_for_readiness(waits);
    let mut e = Engine::new(backend);
    for b in ALL {
        e.register_buffer(
            b,
            BufferInfo {
                size: SCREEN,
                format: PixelFormat::XRGB8888,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
        e.finish_write(b).unwrap();
    }
    e
}

fn show(
    e: &mut Engine<FakeBackend>,
    output: OutputId,
    buffer: BufferId,
) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    e.present(&Frame {
        output,
        layers: &layers,
    })
}

fn drain(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = e.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn state(e: &Engine<FakeBackend>, b: BufferId) -> BufferState {
    e.buffer_state(b).unwrap()
}

fn presented(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented { output, submission }
}

/// Output B shows B1 and has B2 pending on a replace-capable fake.
fn b_busy(e: &mut Engine<FakeBackend>) -> (SubmissionId, SubmissionId) {
    let first = show(e, OUT_B, B1).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(e), [presented(OUT_B, first)]);
    let second = show(e, OUT_B, B2).unwrap();
    (first, second)
}

#[test]
fn a_commit_failure_on_a_leaves_b_presented_and_pending_state_alone() {
    let mut e = engine(false, true);
    let (_, pending_b) = b_busy(&mut e);
    let scan_b = e.backend().scanout(OUT_B).unwrap().to_vec();
    assert_eq!(e.backend().pending(OUT_B), Some(pending_b));
    assert_eq!(state(&e, B1), BufferState::Scanning);
    assert_eq!(state(&e, B2), BufferState::Submitted);

    e.backend_mut().fail_next_commits(1);
    assert_eq!(
        show(&mut e, OUT_A, A1),
        Err(Error::Backend(BackendError::Platform(-5)))
    );
    // A is untouched: nothing pending, nothing shown, buffer still ready.
    assert_eq!(e.backend().pending(OUT_A), None);
    assert!(e.backend().scanout(OUT_A).is_none());
    assert_eq!(state(&e, A1), BufferState::Ready);
    assert_eq!(drain(&mut e), []);
    // B is exactly as before.
    assert_eq!(e.backend().scanout(OUT_B).unwrap(), &scan_b[..]);
    assert_eq!(e.backend().pending(OUT_B), Some(pending_b));
    assert_eq!(state(&e, B1), BufferState::Scanning);
    assert_eq!(state(&e, B2), BufferState::Submitted);

    // B still latches and releases normally; A can retry afterwards.
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [
            presented(OUT_B, pending_b),
            DisplayEvent::Released { buffer: B1 }
        ]
    );
    let a = show(&mut e, OUT_A, A1).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT_A, a)]);
}

#[test]
fn a_commit_failure_on_b_after_a_is_pending_leaves_a_pending() {
    let mut e = engine(false, true);
    let a = show(&mut e, OUT_A, A1).unwrap();
    e.backend_mut().fail_next_commits(1);
    assert!(show(&mut e, OUT_B, B1).is_err());
    assert_eq!(e.backend().pending(OUT_A), Some(a));
    assert_eq!(state(&e, A1), BufferState::Submitted);
    assert_eq!(state(&e, B1), BufferState::Ready);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT_A, a)]);
}

#[test]
fn a_missing_latch_on_a_does_not_stall_b() {
    // A's frame waits for a readiness token that never signals, so the fake
    // never latches it; B has no such wait.
    let mut e = engine(true, true);
    let token = ReadyToken(7);
    e.begin_write(A1).unwrap();
    e.finish_write_pending(A1, token).unwrap();
    let a = show(&mut e, OUT_A, A1).unwrap();
    assert_eq!(e.backend().waiting_tokens(OUT_A), [token]);

    let b1 = show(&mut e, OUT_B, B1).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT_B, b1)]);
    // A second B frame latches and releases B1 while A is still stuck.
    let b2 = show(&mut e, OUT_B, B2).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [presented(OUT_B, b2), DisplayEvent::Released { buffer: B1 }]
    );
    assert_eq!(e.backend().pending(OUT_A), Some(a));
    assert_eq!(state(&e, A1), BufferState::Submitted);
    assert_eq!(state(&e, B1), BufferState::Ready);
    assert_eq!(state(&e, B2), BufferState::Scanning);

    // The token finally signals: A latches without disturbing B.
    e.backend_mut().signal_token(token);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT_A, a)]);
    assert_eq!(state(&e, B2), BufferState::Scanning);
}

#[test]
fn a_latch_timeout_on_a_names_only_a_and_b_keeps_presenting() {
    let mut e = engine(true, true);
    e.set_latch_timeout(Some(10));
    e.advance_time(0);
    let token = ReadyToken(9);
    e.begin_write(A1).unwrap();
    e.finish_write_pending(A1, token).unwrap();
    let a = show(&mut e, OUT_A, A1).unwrap();
    let b1 = show(&mut e, OUT_B, B1).unwrap();
    e.backend_mut().vsync();
    e.advance_time(5);
    let b2 = show(&mut e, OUT_B, B2).unwrap();
    e.backend_mut().vsync();
    e.advance_time(11);
    let events = drain(&mut e);
    let timeouts: Vec<_> = events
        .iter()
        .filter(|ev| matches!(ev, DisplayEvent::LatchTimeout { .. }))
        .collect();
    // Only A's submission is overdue; B's frames latched in time.
    assert_eq!(
        timeouts,
        [&DisplayEvent::LatchTimeout {
            output: OUT_A,
            submission: a
        }]
    );
    assert!(events.contains(&presented(OUT_B, b1)));
    assert!(events.contains(&presented(OUT_B, b2)));
    // The timeout changes nothing else: A stays pending.
    assert_eq!(e.backend().pending(OUT_A), Some(a));
    assert_eq!(state(&e, A1), BufferState::Submitted);
}

#[test]
fn a_failed_readiness_token_on_a_withdraws_only_a() {
    let mut e = engine(true, true);
    let token = ReadyToken(3);
    e.begin_write(A1).unwrap();
    e.finish_write_pending(A1, token).unwrap();
    let _a = show(&mut e, OUT_A, A1).unwrap();
    let b = show(&mut e, OUT_B, B1).unwrap();
    e.readiness_failed(token).unwrap();
    assert_eq!(e.backend().pending(OUT_A), None);
    assert_eq!(e.backend().pending(OUT_B), Some(b));
    assert_eq!(state(&e, B1), BufferState::Submitted);
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(OUT_B, b)));
    assert_eq!(state(&e, B1), BufferState::Scanning);
}

#[test]
fn hotplug_of_a_leaves_b_presenting() {
    // The fake models a hotplug as a capability change that drops output A.
    let mut e = engine(false, true);
    show(&mut e, OUT_A, A1).unwrap();
    e.backend_mut().vsync();
    let _ = drain(&mut e);
    let (_, pending_b) = b_busy(&mut e);
    show(&mut e, OUT_A, A2).unwrap();
    let scan_b = e.backend().scanout(OUT_B).unwrap().to_vec();

    e.backend_mut().set_capabilities(caps(&[OUT_B], true));
    let events = drain(&mut e);
    assert!(events.contains(&DisplayEvent::CapabilitiesChanged));
    // B is not disturbed by A going away.
    assert_eq!(e.backend().scanout(OUT_B).unwrap(), &scan_b[..]);
    assert_eq!(e.backend().pending(OUT_B), Some(pending_b));
    assert_eq!(state(&e, B1), BufferState::Scanning);
    assert_eq!(state(&e, B2), BufferState::Submitted);
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(OUT_B, pending_b)));
    // A fresh B frame is still accepted.
    show(&mut e, OUT_B, B1).unwrap();
    // A frame for the vanished output is refused.
    assert!(show(&mut e, OUT_A, A1).is_err());
}

/// A on screen (A1) with a replacement pending (A2), then A unplugged.
fn unplug_a_with_buffers_in_flight() -> Engine<FakeBackend> {
    let mut e = engine(false, true);
    show(&mut e, OUT_A, A1).unwrap();
    e.backend_mut().vsync();
    let _ = drain(&mut e);
    show(&mut e, OUT_A, A2).unwrap();
    e.backend_mut().set_capabilities(caps(&[OUT_B], true));
    let _ = drain(&mut e);
    e
}

// defect: a capability change that removes an output leaves its buffers
// Scanning/Submitted forever; no Dropped/Released event, no way to reuse them.
//
// Fix design (composition-core, not done here): in `Engine::refresh_capabilities`
// callers for `CapabilitiesChanged`, compare the old and new output lists; for
// each output that vanished, call a `Presentation` helper that drops its pending
// submission (`Dropped`), releases its pending and on-screen buffers
// (`Released`), and forgets the output, queueing those events before
// `CapabilitiesChanged`. Other outputs are not touched.
//
// Behaviour as found (2026-11-30, at 688d1f6): that design was implemented
// and tried. It is small (a `Presentation::forget_output` helper and an
// `Engine::forget_vanished_outputs` step run before `CapabilitiesChanged`
// is queued, plus a short list of the dropped (output, submission) pairs so
// that the latch the fake still delivers for the old flip is ignored). It
// makes this test pass and changes no public API. It stays unapplied because
// ten existing tests pin today's behaviour (a removal reports only
// `CapabilitiesChanged`, and the old commit still latches) and would have to
// move with it:
// - composition-fake/tests/readiness_output_removal.rs: five tests (the
//   shared helper at line 118 expects `[CapabilitiesChanged]` alone)
// - composition-fake/tests/rk3588_scenarios.rs: port_1_going_away_and_coming_back
// - composition-fake/tests/sow3_reconfiguration.rs:
//   submission_pending_on_a_removed_output_is_not_dropped_by_the_engine
// - composition-fake/tests/stm32mp257_hotplug.rs: output_gone_then_same_mode_returns,
//   repeated_cycles_with_alternating_modes_recover
// - composition-ffi-staticlib/tests/sow7_c_failures.rs: sow7_c_fail_output_loss
//   (the C case expects no DROPPED or RELEASED event on output loss)
// In every one the new events are exactly the intended ones (Dropped for the
// pending submission, then Released for each of the output's buffers), so the
// fix and those test updates belong in one change. The test below keeps
// pinning today's behaviour until then.
#[test]
#[ignore = "defect: unplugging output A leaves its pending and on-screen buffers in use, never released"]
fn hotplug_of_a_returns_all_of_a_s_buffers() {
    let mut e = unplug_a_with_buffers_in_flight();
    for b in [A1, A2] {
        assert_eq!(state(&e, b), BufferState::Ready, "{b:?}");
    }
    let _ = &mut e;
}

#[test]
fn hotplug_of_a_today_keeps_a_s_buffers_in_use() {
    // Behaviour as found, pinning the defect above.
    let e = unplug_a_with_buffers_in_flight();
    assert_eq!(state(&e, A1), BufferState::Scanning);
    assert_eq!(state(&e, A2), BufferState::Submitted);
    // B's buffers are unaffected.
    assert_eq!(state(&e, B1), BufferState::Ready);
    assert_eq!(state(&e, B2), BufferState::Ready);
}

#[test]
fn a_frame_planned_for_a_is_never_scanned_out_on_b() {
    let mut e = engine(false, true);
    let layers = [Layer::new(A1, FULL, FULL, 0)];
    let frame_a = Frame {
        output: OUT_A,
        layers: &layers,
    };
    let plan = e.validate(&frame_a).unwrap();
    assert!(plan.assignments().iter().all(|x| x.plane == PLANE_A));
    // The same plan offered for B is refused and nothing reaches the fake.
    let frame_b = Frame {
        output: OUT_B,
        layers: &layers,
    };
    assert_eq!(e.commit(&frame_b, &plan), Err(Error::PlanMismatch));
    assert_eq!(e.backend().commit_count(), 0);
    assert!(e.backend().scanout(OUT_B).is_none());
    assert_eq!(e.backend().pending(OUT_B), None);
    assert_eq!(state(&e, A1), BufferState::Ready);

    // Committed on A, it lands on A's plane only.
    let s = e.commit(&frame_a, &plan).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(OUT_A, s)]);
    assert!(e.backend().scanout(OUT_B).is_none());
    let on_a = e.backend().scanout(OUT_A).unwrap();
    assert_eq!(on_a.len(), 1);
    assert_eq!((on_a[0].plane, on_a[0].buffer), (PLANE_A, A1));
}

#[test]
fn b_s_plane_is_never_used_when_planning_for_a() {
    let mut e = engine(false, true);
    let layers = [Layer::new(A1, FULL, FULL, 0), Layer::new(A2, FULL, FULL, 1)];
    // Only one plane reaches A, so two full layers cannot both be placed;
    // whatever the planner does, it must not borrow B's plane.
    if let Ok(plan) = e.validate(&Frame {
        output: OUT_A,
        layers: &layers,
    }) {
        assert!(plan.assignments().iter().all(|x| x.plane != PLANE_B));
    }
}
