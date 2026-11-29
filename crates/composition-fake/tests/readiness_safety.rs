//! Readiness tokens (docs/sync-fences.md §3.1) on the AM62P safety scenario
//! of `am62p_safety.rs`: an application layer below, a safety bar on top.
//!
//! HOST SIMULATIONS ON THE FAKE BACKEND, NOT HARDWARE RESULTS. Nothing here
//! ran on a board, a DSS, an R5F or a Linux kernel; the topology is the
//! typed-in one of `am62p_safety.rs` (one output, `vidl1` primary and `vid`
//! overlay, zpos 0..=1). They never count toward M3.
//!
//! Documented behaviour asserted here:
//!
//! * Gating is per buffer, but a frame is submitted whole. A pending buffer
//!   in a frame refuses that frame (`BufferNotReady`) on a backend that
//!   cannot wait, and holds that commit on a backend that can. A frame
//!   without the pending buffer is not affected.
//! * An unready safety buffer is never scanned out (SoW §7). It is refused
//!   or its submission is dropped, and the previous frame stays on screen.
//! * After a failure or timeout the buffer is rewritten (`begin_write`,
//!   `finish_write`) and presentation returns to normal.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const PANEL: Size = Size::new(1024, 600);
const BAR: Size = Size::new(1024, 100);

const APP: BufferId = BufferId(1);
const SAFE: BufferId = BufferId(3);
const SAFE2: BufferId = BufferId(4);

const T_APP: ReadyToken = ReadyToken(10);
const T_SAFE: ReadyToken = ReadyToken(11);

type Eng = Engine<FakeBackend>;

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: PANEL,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind) in [
        (PlaneId(1), PlaneKind::Primary),
        (PlaneId(0), PlaneKind::Overlay),
    ] {
        let mut p = PlaneCaps {
            id,
            kind,
            outputs: 1,
            plane_alpha: true,
            blend_modes: BlendMode::Premultiplied.mask() | BlendMode::Opaque.mask(),
            zpos: Zpos::Range { min: 0, max: 1 },
            ..PlaneCaps::default()
        };
        p.formats
            .push(FormatModifier::linear(PixelFormat::ARGB8888))
            .unwrap();
        caps.planes.push(p).unwrap();
    }
    caps
}

/// Three buffers registered and writable (not finished): the test decides
/// which ones are plainly ready and which ones carry a token.
fn engine(waits: bool, replace_pending: bool) -> Eng {
    let mut backend = FakeBackend::new(caps(replace_pending));
    backend.set_waits_for_readiness(waits);
    let mut e = Engine::new(backend);
    for (id, size) in [(APP, PANEL), (SAFE, BAR), (SAFE2, BAR)] {
        e.register_buffer(
            id,
            BufferInfo {
                size,
                format: PixelFormat::ARGB8888,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
    }
    e
}

fn rect(s: Size) -> Rect {
    Rect::new(0, 0, s.width, s.height)
}

fn bar_layer(buffer: BufferId, z: i32) -> Layer {
    let mut l = Layer::new(
        buffer,
        rect(BAR),
        Rect::new(0, 500, BAR.width, BAR.height),
        z,
    );
    l.blend = BlendMode::Opaque;
    l
}

/// Safety bar alone.
fn safety_only(e: &mut Eng, safety: BufferId) -> Result<SubmissionId, Error> {
    let layers = [bar_layer(safety, 0)];
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

/// Application below, safety bar on top.
fn both(e: &mut Eng, safety: BufferId) -> Result<SubmissionId, Error> {
    let mut a = Layer::new(APP, rect(PANEL), rect(PANEL), 0);
    a.blend = BlendMode::Opaque;
    let layers = [a, bar_layer(safety, 1)];
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn drain(e: &mut Eng) -> Vec<DisplayEvent> {
    let mut v = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        v.push(ev);
    }
    v
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

fn dropped(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped {
        output: OUT,
        submission,
    }
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

/// True if a scanned-out layer of the output shows `buffer`.
fn on_screen(e: &Eng, buffer: BufferId) -> bool {
    e.backend()
        .scanout(OUT)
        .is_some_and(|s| s.iter().any(|p| p.buffer == buffer))
}

/// SAFE is plainly ready, shown alone and latched.
fn with_safety_on_screen(e: &mut Eng) {
    e.finish_write(SAFE).unwrap();
    let s = safety_only(e, SAFE).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(e), [presented(s)]);
    assert!(on_screen(e, SAFE));
}

// ---- a pending token on the application layer ----

#[test]
fn pending_app_buffer_outside_the_frame_does_not_delay_the_safety_frame() {
    for waits in [false, true] {
        let mut e = engine(waits, false);
        e.finish_write_pending(APP, T_APP).unwrap();
        with_safety_on_screen(&mut e);

        // The safety layer keeps presenting frames while APP is pending.
        e.finish_write(SAFE2).unwrap();
        let next = safety_only(&mut e, SAFE2).unwrap();
        e.backend_mut().vsync();
        assert_eq!(
            drain(&mut e),
            [presented(next), released(SAFE)],
            "waits={waits}"
        );
        assert!(on_screen(&e, SAFE2));
        assert_eq!(e.readiness(APP), Some(ReadinessState::Pending(T_APP)));
        assert!(e.backend().waiting_tokens(OUT).is_empty());
    }
}

#[test]
fn pending_app_buffer_in_the_frame_refuses_the_whole_frame_and_keeps_the_screen() {
    // Documented per-buffer gating: the frame is submitted whole, so a
    // pending app layer also refuses the safety layer's update in that
    // frame. The engine does not drop the app layer for the caller. The old
    // frame stays and nothing is committed.
    let mut e = engine(false, false);
    with_safety_on_screen(&mut e);
    e.finish_write_pending(APP, T_APP).unwrap();
    e.finish_write(SAFE2).unwrap();
    let commits = e.backend().commit_count();

    assert_eq!(both(&mut e, SAFE2), not_ready(APP));
    assert_eq!(e.backend().commit_count(), commits);
    assert!(on_screen(&e, SAFE));
    assert_eq!(e.buffer_state(SAFE2), Some(BufferState::Ready));
    assert!(drain(&mut e).is_empty());

    // The caller's recourse: the same safety buffer in a frame without APP.
    let next = safety_only(&mut e, SAFE2).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(next), released(SAFE)]);
    assert!(on_screen(&e, SAFE2));
}

#[test]
fn waiting_backend_holds_a_commit_with_a_pending_app_layer_and_a_safety_only_frame_replaces_it() {
    let mut e = engine(true, true);
    with_safety_on_screen(&mut e);
    e.finish_write_pending(APP, T_APP).unwrap();
    e.finish_write(SAFE2).unwrap();

    let held = both(&mut e, SAFE2).unwrap();
    e.backend_mut().vsync();
    // Nothing of the held frame reaches the screen, safety bar included.
    assert!(drain(&mut e).is_empty());
    assert!(on_screen(&e, SAFE));
    assert!(!on_screen(&e, SAFE2) && !on_screen(&e, APP));
    assert_eq!(e.backend().waiting_tokens(OUT), [T_APP]);

    // The safety layer is not stuck behind it: a frame without APP replaces
    // the held commit, which is dropped observably.
    let next = safety_only(&mut e, SAFE2).unwrap();
    assert_eq!(drain(&mut e), [dropped(held), released(APP)]);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(next), released(SAFE)]);
    assert!(on_screen(&e, SAFE2));
    // APP still waits on its token and was not damaged.
    assert_eq!(e.readiness(APP), Some(ReadinessState::Pending(T_APP)));
}

#[test]
fn app_readiness_failure_leaves_the_safety_frame_on_screen_and_recovers() {
    let mut e = engine(true, true);
    with_safety_on_screen(&mut e);
    e.finish_write_pending(APP, T_APP).unwrap();
    e.finish_write(SAFE2).unwrap();
    let held = both(&mut e, SAFE2).unwrap();

    assert_eq!(e.readiness_failed(T_APP), Ok(1));
    // The whole submission is dropped: every buffer it held is released,
    // SAFE2 included (it was not at fault and stays Ready).
    assert_eq!(
        drain(&mut e),
        [dropped(held), released(APP), released(SAFE2)]
    );
    assert_eq!(e.buffer_state(SAFE2), Some(BufferState::Ready));
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert!(on_screen(&e, SAFE));
    assert_eq!(e.readiness(APP), Some(ReadinessState::Failed(T_APP)));

    // Recovery: APP rewritten, the two-layer frame presents normally.
    e.begin_write(APP).unwrap();
    e.finish_write(APP).unwrap();
    let good = both(&mut e, SAFE2).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(events.contains(&presented(good)), "{events:?}");
    assert!(on_screen(&e, APP) && on_screen(&e, SAFE2));
    assert_eq!(e.readiness(APP), None);
}

// ---- a pending or failed token on the safety layer ----

#[test]
fn pending_safety_buffer_is_refused_and_never_scanned_out() {
    let mut e = engine(false, false);
    e.finish_write(APP).unwrap();
    e.finish_write_pending(SAFE, T_SAFE).unwrap();
    let commits = e.backend().commit_count();

    assert_eq!(both(&mut e, SAFE), not_ready(SAFE));
    assert_eq!(safety_only(&mut e, SAFE), not_ready(SAFE));
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.backend().scanout(OUT), None);
    assert!(drain(&mut e).is_empty());
}

#[test]
fn waiting_backend_never_scans_out_a_pending_safety_buffer() {
    let mut e = engine(true, false);
    e.finish_write(APP).unwrap();
    e.finish_write_pending(SAFE, T_SAFE).unwrap();
    let held = both(&mut e, SAFE).unwrap();
    for _ in 0..5 {
        e.backend_mut().vsync();
    }
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.backend().scanout(OUT), None);
    assert_eq!(e.backend().waiting_tokens(OUT), [T_SAFE]);

    // Once the token signals, it latches, and only then.
    e.backend_mut().signal_token(T_SAFE);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(held)]);
    assert!(on_screen(&e, SAFE) && on_screen(&e, APP));
}

#[test]
fn failed_safety_buffer_is_dropped_and_the_previous_safety_frame_stays() {
    let mut e = engine(true, false);
    with_safety_on_screen(&mut e);
    e.finish_write_pending(SAFE2, T_SAFE).unwrap();
    let held = safety_only(&mut e, SAFE2).unwrap();

    assert_eq!(e.readiness_failed(T_SAFE), Ok(1));
    assert_eq!(drain(&mut e), [dropped(held), released(SAFE2)]);
    // A late signal cannot bring the failed content onto the screen.
    e.backend_mut().signal_token(T_SAFE);
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
    assert!(on_screen(&e, SAFE) && !on_screen(&e, SAFE2));
    assert_eq!(e.buffer_state(SAFE), Some(BufferState::Scanning));
    assert_eq!(safety_only(&mut e, SAFE2), not_ready(SAFE2));
}

#[test]
fn timed_out_safety_buffer_is_dropped_and_recovery_presents_normally() {
    let mut e = engine(true, false);
    e.set_readiness_timeout(Some(100));
    e.advance_time(1000);
    with_safety_on_screen(&mut e);
    e.finish_write_pending(SAFE2, T_SAFE).unwrap();
    let held = safety_only(&mut e, SAFE2).unwrap();

    e.advance_time(1099);
    assert!(drain(&mut e).is_empty());
    e.advance_time(1100);
    assert_eq!(e.readiness(SAFE2), Some(ReadinessState::TimedOut(T_SAFE)));
    assert_eq!(drain(&mut e), [dropped(held), released(SAFE2)]);
    assert!(on_screen(&e, SAFE));
    assert_eq!(safety_only(&mut e, SAFE2), not_ready(SAFE2));

    // Recovery: rewrite, present, latch; the old frame is released once.
    e.begin_write(SAFE2).unwrap();
    e.finish_write(SAFE2).unwrap();
    let good = safety_only(&mut e, SAFE2).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(good), released(SAFE)]);
    assert!(on_screen(&e, SAFE2));
    assert_eq!(e.readiness(SAFE2), None);
}

#[test]
fn failure_of_one_token_does_not_touch_the_other_layers_token() {
    let mut e = engine(false, false);
    e.finish_write_pending(APP, T_APP).unwrap();
    e.finish_write_pending(SAFE, T_SAFE).unwrap();

    assert_eq!(e.readiness_failed(T_APP), Ok(1));
    assert_eq!(e.readiness(APP), Some(ReadinessState::Failed(T_APP)));
    assert_eq!(e.readiness(SAFE), Some(ReadinessState::Pending(T_SAFE)));

    // The safety token signals: SAFE alone is presentable, APP is not.
    assert_eq!(e.readiness_signalled(T_SAFE), 1);
    assert_eq!(both(&mut e, SAFE), not_ready(APP));
    let s = safety_only(&mut e, SAFE).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), [presented(s)]);
}

#[test]
fn repeated_failures_and_recoveries_release_each_frame_once() {
    let mut e = engine(true, false);
    with_safety_on_screen(&mut e);
    let (mut shown, mut next) = (SAFE, SAFE2);
    for round in 0..4u64 {
        // A failed frame: never shown, the screen keeps `shown`.
        let token = ReadyToken(100 + round);
        e.finish_write_pending(next, token).unwrap();
        let held = safety_only(&mut e, next).unwrap();
        e.readiness_failed(token).unwrap();
        assert_eq!(drain(&mut e), [dropped(held), released(next)]);
        e.backend_mut().vsync();
        assert!(drain(&mut e).is_empty());
        assert!(
            on_screen(&e, shown) && !on_screen(&e, next),
            "round {round}"
        );

        // Recovery: rewrite and present; the old frame is released once.
        e.begin_write(next).unwrap();
        e.finish_write(next).unwrap();
        let good = safety_only(&mut e, next).unwrap();
        e.backend_mut().vsync();
        assert_eq!(drain(&mut e), [presented(good), released(shown)]);
        assert!(on_screen(&e, next), "round {round}");
        assert_eq!(e.buffer_state(shown), Some(BufferState::Ready));
        core::mem::swap(&mut shown, &mut next);
        e.begin_write(next).unwrap();
    }
}
