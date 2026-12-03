//! SoW §7: "Handle ... atomic commit failure, hotplug, modeset, lease
//! revocation, ... and backend reset", on the fake backend.
//!
//! `lifecycle.rs` already covers the common loss, recovery and modeset
//! paths. This file pins the exact event sequences and refusals around them:
//! what a commit between loss and restore returns, how plans made before a
//! loss or a change of outputs are refused, how a removed output is
//! reported, a loss that arrives while a commit is in flight, and a failed
//! atomic commit leaving everything as it was.
//!
//! Nothing here is a hardware result. The fake loses the device instantly
//! and totally, and models hotplug and modeset as `set_capabilities`.

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT0: OutputId = OutputId(0);
const OUT1: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 1280, 720);

const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

const PRIMARY: PlaneId = PlaneId(10);
const OVERLAY: PlaneId = PlaneId(11);

fn plane(id: PlaneId, kind: PlaneKind, zpos: i32) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id,
        kind,
        // Usable on both outputs.
        outputs: 0b11,
        zpos: Zpos::Fixed(zpos),
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    caps.formats
        .push(FormatModifier::linear(PixelFormat::ARGB8888))
        .unwrap();
    caps
}

fn caps(outputs: &[(OutputId, Size)]) -> Capabilities {
    let mut caps = Capabilities {
        // A new frame may replace one still pending.
        replace_pending: true,
        ..Capabilities::default()
    };
    for (id, size) in outputs {
        caps.outputs
            .push(OutputCaps {
                id: *id,
                size: *size,
                refresh_mhz: 60_000,
            })
            .unwrap();
    }
    caps.planes
        .push(plane(PRIMARY, PlaneKind::Primary, 0))
        .unwrap();
    caps.planes
        .push(plane(OVERLAY, PlaneKind::Overlay, 1))
        .unwrap();
    caps
}

fn hd() -> Size {
    Size::new(1280, 720)
}

fn two_outputs() -> Capabilities {
    caps(&[(OUT0, hd()), (OUT1, hd())])
}

fn one_output() -> Capabilities {
    caps(&[(OUT0, hd())])
}

fn engine(caps: Capabilities) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    for buffer in [A, B, C] {
        engine
            .register_buffer(
                buffer,
                BufferInfo {
                    size: hd(),
                    format: PixelFormat::ARGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn layer(buffer: BufferId, z: i32) -> Layer {
    Layer::new(buffer, FULL, FULL, z)
}

fn frame(output: OutputId, layers: &[Layer]) -> Frame<'_> {
    Frame { output, layers }
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn presented(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented { output, submission }
}

fn dropped(output: OutputId, submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped { output, submission }
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

/// A on screen (latched), B pending on OUT0. Returns both submissions.
fn on_screen_and_pending(engine: &mut Engine<FakeBackend>) -> (SubmissionId, SubmissionId) {
    let first = engine.present(&frame(OUT0, &[layer(A, 0)])).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(engine), [presented(OUT0, first)]);
    let second = engine.present(&frame(OUT0, &[layer(B, 0)])).unwrap();
    (first, second)
}

fn assert_all_writable_or_ready(engine: &mut Engine<FakeBackend>) {
    for buffer in [A, B, C] {
        assert_eq!(engine.buffer_state(buffer), Some(BufferState::Ready));
        // Released means the producer may draw again.
        engine.begin_write(buffer).unwrap();
        engine.finish_write(buffer).unwrap();
    }
}

// (1) Loss with one submission pending and another on screen.
#[test]
fn loss_releases_everything_and_presents_nothing() {
    let mut engine = engine(one_output());
    let (_first, second) = on_screen_and_pending(&mut engine);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Submitted));

    engine.backend_mut().lose_device();
    // Exact sequence: the pending submission is dropped, every buffer that
    // was in use is released (pending's first, then the one on screen), and
    // the loss comes last. Nothing is reported Presented.
    assert_eq!(
        drain(&mut engine),
        [
            dropped(OUT0, second),
            released(B),
            released(A),
            DisplayEvent::DeviceLost
        ]
    );
    assert_eq!(engine.backend().scanout(OUT0), None);
    assert_eq!(engine.backend().pending(OUT0), None);
    assert_all_writable_or_ready(&mut engine);
}

// (2) A commit after the loss, before restore.
#[test]
fn commit_between_loss_and_restore_is_refused_with_device_lost() {
    let mut engine = engine(one_output());
    let layers = [layer(A, 0)];
    let f = frame(OUT0, &layers);

    // Before the engine has seen the loss: commit takes the backend's
    // events first and refuses with DeviceLost; the plan is not stale yet
    // because the loss is collected before the generation check.
    let plan = engine.validate(&f).unwrap();
    engine.backend_mut().lose_device();
    assert_eq!(
        engine.commit(&f, &plan),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    assert_eq!(
        drain(&mut engine),
        [DisplayEvent::DeviceLost],
        "the loss is reported once"
    );

    // After the loss was processed the old plan is stale: the engine asked
    // the backend for capabilities again, which bumps the generation.
    assert_eq!(engine.commit(&f, &plan), Err(Error::StalePlan));

    // A fresh validate reaches the backend, which refuses.
    assert_eq!(
        engine.validate(&f),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    assert_eq!(
        engine.present(&f),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert!(drain(&mut engine).is_empty());
}

// (3) Restore, then fresh validate/commit; a plan from before is stale.
#[test]
fn restore_allows_a_fresh_plan_and_stales_the_old_one() {
    let mut engine = engine(one_output());
    let layers = [layer(A, 0)];
    let f = frame(OUT0, &layers);
    let old = engine.validate(&f).unwrap();

    engine.backend_mut().lose_device();
    engine.backend_mut().restore(one_output());
    // Loss and capability change, in this order.
    assert_eq!(
        drain(&mut engine),
        [DisplayEvent::DeviceLost, DisplayEvent::CapabilitiesChanged]
    );
    assert_eq!(engine.commit(&f, &old), Err(Error::StalePlan));

    let plan = engine.validate(&f).unwrap();
    let submission = engine.commit(&f, &plan).unwrap();
    // Identifiers are not reused after a reset, so the old plan's frame
    // can never be confused with this one.
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(OUT0, submission)]);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
}

#[test]
fn restore_polled_late_still_reports_loss_before_capabilities() {
    // Loss and restore happen back to back, before the engine looks.
    let mut engine = engine(one_output());
    let (_first, second) = on_screen_and_pending(&mut engine);
    engine.backend_mut().lose_device();
    engine.backend_mut().restore(one_output());
    assert_eq!(
        drain(&mut engine),
        [
            dropped(OUT0, second),
            released(B),
            released(A),
            DisplayEvent::DeviceLost,
            DisplayEvent::CapabilitiesChanged
        ]
    );
    assert!(engine.present(&frame(OUT0, &[layer(C, 0)])).is_ok());
}

// (4) Hotplug and modeset as capability changes.
#[test]
fn removed_output_gives_unknown_output_and_stales_plans() {
    let mut engine = engine(two_outputs());
    let layers = [layer(A, 0)];
    let on1 = frame(OUT1, &layers);
    let plan = engine.validate(&on1).unwrap();

    engine.backend_mut().set_capabilities(one_output());
    assert_eq!(drain(&mut engine), [DisplayEvent::CapabilitiesChanged]);

    assert_eq!(engine.commit(&on1, &plan), Err(Error::StalePlan));
    assert_eq!(
        engine.validate(&on1),
        Err(Error::Plan(PlanError::UnknownOutput(OUT1)))
    );
    assert_eq!(
        engine.present(&on1),
        Err(Error::Plan(PlanError::UnknownOutput(OUT1)))
    );
    // The remaining output still works, and A was never tied up.
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert!(engine.present(&frame(OUT0, &layers)).is_ok());
}

#[test]
fn added_output_is_unknown_until_announced_then_usable() {
    let mut engine = engine(one_output());
    let layers = [layer(A, 0)];
    let on1 = frame(OUT1, &layers);
    assert_eq!(
        engine.validate(&on1),
        Err(Error::Plan(PlanError::UnknownOutput(OUT1)))
    );

    let old = engine.validate(&frame(OUT0, &layers)).unwrap();
    engine.backend_mut().set_capabilities(two_outputs());
    assert_eq!(drain(&mut engine), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(
        engine.commit(&frame(OUT0, &layers), &old),
        Err(Error::StalePlan)
    );
    assert!(engine.present(&on1).is_ok());
}

#[test]
fn output_removed_with_a_frame_pending_drops_it_and_releases_its_buffers() {
    // Removing an output through set_capabilities drops its pending
    // submission and returns its buffers before the change is reported.
    // The fake keeps the pending commit, so a vsync still latches it; the
    // engine ignores that latch and A stays free.
    let mut engine = engine(two_outputs());
    let sub = engine.present(&frame(OUT1, &[layer(A, 0)])).unwrap();
    engine.backend_mut().set_capabilities(one_output());
    assert_eq!(
        drain(&mut engine),
        [
            dropped(OUT1, sub),
            released(A),
            DisplayEvent::CapabilitiesChanged
        ]
    );
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), []);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
    assert!(engine.present(&frame(OUT0, &[layer(A, 0)])).is_ok());
}

#[test]
fn mode_change_stales_old_plans_and_replans_for_the_new_size() {
    let mut engine = engine(one_output());
    let layers = [layer(A, 0)];
    let f = frame(OUT0, &layers);
    let old = engine.validate(&f).unwrap();

    engine
        .backend_mut()
        .set_capabilities(caps(&[(OUT0, Size::new(640, 360))]));
    assert_eq!(drain(&mut engine), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(engine.capabilities().outputs[0].size, Size::new(640, 360));
    assert_eq!(engine.commit(&f, &old), Err(Error::StalePlan));
    // A layer whose destination is now partly off the output is still
    // planned; the result is whatever the planner decides, but never a
    // stale or mismatched plan.
    let plan = engine.validate(&f).unwrap();
    assert!(engine.commit(&f, &plan).is_ok());
}

// (5) Lease revocation while a commit is in flight.
#[test]
fn loss_injected_during_a_commit_fails_it_and_releases_everything() {
    let mut engine = engine(one_output());
    let (_first, second) = on_screen_and_pending(&mut engine);
    let layers = [layer(C, 0)];
    let f = frame(OUT0, &layers);
    let plan = engine.validate(&f).unwrap();

    engine
        .backend_mut()
        .inject_event_in_next_commit(BackendEvent::DeviceLost);
    assert_eq!(
        engine.commit(&f, &plan),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    // The backend took the frame, the engine did not record it: C is not
    // submitted, and the others are released by the loss.
    assert_eq!(
        drain(&mut engine),
        [
            dropped(OUT0, second),
            released(B),
            released(A),
            DisplayEvent::DeviceLost
        ]
    );
    assert_all_writable_or_ready(&mut engine);
    assert_eq!(engine.buffer_state(C), Some(BufferState::Ready));
}

#[test]
fn loss_queued_before_a_commit_refuses_it_without_calling_the_backend() {
    let mut engine = engine(one_output());
    let layers = [layer(A, 0)];
    let f = frame(OUT0, &layers);
    let plan = engine.validate(&f).unwrap();
    engine.backend_mut().inject_event(BackendEvent::DeviceLost);
    assert_eq!(
        engine.commit(&f, &plan),
        Err(Error::Backend(BackendError::DeviceLost))
    );
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(drain(&mut engine), [DisplayEvent::DeviceLost]);
    assert_eq!(engine.buffer_state(A), Some(BufferState::Ready));
}

// (6) Atomic commit failure.
#[test]
fn failed_commit_changes_nothing_and_the_next_one_succeeds() {
    let mut engine = engine(one_output());
    let (first, second) = on_screen_and_pending(&mut engine);
    let layers = [layer(C, 0)];
    let f = frame(OUT0, &layers);
    let plan = engine.validate(&f).unwrap();
    let commits = engine.backend().commit_count();

    engine.backend_mut().fail_next_commits(1);
    assert_eq!(
        engine.commit(&f, &plan),
        Err(Error::Backend(BackendError::Platform(-5)))
    );
    // No submission was created and no event was queued; the buffers keep
    // the state they had.
    assert_eq!(engine.backend().commit_count(), commits);
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.buffer_state(A), Some(BufferState::Scanning));
    assert_eq!(engine.buffer_state(B), Some(BufferState::Submitted));
    assert_eq!(engine.buffer_state(C), Some(BufferState::Ready));
    assert_eq!(engine.backend().pending(OUT0), Some(second));
    assert_eq!(engine.backend().scanout(OUT0).map(|s| s[0].buffer), Some(A));

    // The same plan is still valid, and the failed attempt used no id.
    let third = engine.commit(&f, &plan).unwrap();
    assert!(third > second && second > first);
    assert_eq!(third.0, second.0 + 1, "the failed commit consumed no id");
    // The pending B was replaced by C.
    assert_eq!(drain(&mut engine), [dropped(OUT0, second), released(B)]);
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(OUT0, third), released(A)]);
}
