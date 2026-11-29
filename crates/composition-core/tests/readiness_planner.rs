//! Planner and submit path of `composition-core` with readiness tokens
//! (docs/sync-fences.md §3.1, status: host-tested only).
//!
//! The engine is driven through its public API with a stub backend defined
//! here; `composition-fake` is not used. Nothing here touches a board, vkms
//! or DRM, so nothing is claimed beyond host behaviour of the core.
//!
//! Rules under test, from the `composition_core::readiness` module docs and
//! `DisplayBackend::waits_for_readiness`:
//!
//! - a buffer finished with a token (`Engine::finish_write_pending`) is
//!   refused with `PresentError::BufferNotReady` while the token is pending,
//!   unless the backend waits for readiness itself;
//! - `readiness_signalled` makes it plainly ready;
//! - `readiness_failed` / the readiness timeout refuse it until it is
//!   written again, and drop a submission a waiting backend still holds;
//! - a buffer finished with `finish_write` has no token and is unaffected.

#![forbid(unsafe_code)]

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayBackend, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, PresentError,
    ReadinessState, ReadyToken, Rect, Size, SubmissionId, Transform, Zpos,
};

const W: u32 = 640;
const H: u32 = 360;
const OUT: OutputId = OutputId(0);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const T: ReadyToken = ReadyToken(7);
const U: ReadyToken = ReadyToken(8);

/// What the stub saw, to prove what did or did not reach the backend.
#[derive(Default)]
struct Log {
    checks: usize,
    commits: usize,
    set_readiness: Vec<(BufferId, ReadyToken)>,
    cleared: Vec<BufferId>,
    failed: Vec<ReadyToken>,
}

struct Stub {
    waits: bool,
    log: Log,
    events: Vec<BackendEvent>,
    /// Report a latch right after each commit.
    latch: bool,
}

impl Stub {
    fn new(waits: bool) -> Self {
        Stub {
            waits,
            log: Log::default(),
            events: Vec::new(),
            latch: false,
        }
    }
}

impl DisplayBackend for Stub {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: Size::new(W, H),
                refresh_mhz: 60_000,
            })
            .unwrap();
        for (id, kind, z) in [(1, PlaneKind::Primary, 0), (2, PlaneKind::Overlay, 1)] {
            let mut plane = PlaneCaps {
                id: PlaneId(id),
                kind,
                outputs: 1,
                scaling: None,
                plane_alpha: false,
                blend_modes: BlendMode::Opaque.mask(),
                transforms: Transform::Normal.mask(),
                zpos: Zpos::Fixed(z),
                full_output_only: false,
                ..PlaneCaps::default()
            };
            plane
                .formats
                .push(FormatModifier::linear(PixelFormat::XRGB8888))
                .unwrap();
            caps.planes.push(plane).unwrap();
        }
    }

    fn check(&mut self, _frame: &Frame<'_>, _plan: &Plan) -> Result<(), BackendError> {
        self.log.checks += 1;
        Ok(())
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        _plan: &Plan,
    ) -> Result<(), BackendError> {
        self.log.commits += 1;
        if self.latch {
            self.events.push(BackendEvent::Latched {
                output: frame.output,
                submission,
            });
        }
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        if self.events.is_empty() {
            None
        } else {
            Some(self.events.remove(0))
        }
    }

    fn waits_for_readiness(&self) -> bool {
        self.waits
    }

    fn set_readiness(&mut self, buffer: BufferId, token: ReadyToken) -> Result<(), BackendError> {
        self.log.set_readiness.push((buffer, token));
        Ok(())
    }

    fn clear_readiness(&mut self, buffer: BufferId) {
        self.log.cleared.push(buffer);
    }

    fn readiness_failed(&mut self, token: ReadyToken) {
        self.log.failed.push(token);
    }
}

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(W, H),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

fn layer(buffer: BufferId, z: i32) -> Layer {
    Layer::new(buffer, Rect::new(0, 0, W, H), Rect::new(0, 0, W, H), z)
}

/// An engine with buffers A and B registered (both writable).
fn engine(waits: bool) -> Engine<Stub> {
    let mut e = Engine::new(Stub::new(waits));
    e.register_buffer(A, info()).unwrap();
    e.register_buffer(B, info()).unwrap();
    e
}

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

fn drain(e: &mut Engine<Stub>) -> Vec<DisplayEvent> {
    let mut out = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        out.push(ev);
    }
    out
}

// (a) --------------------------------------------------------------------

#[test]
fn a_pending_only_layer_is_refused_and_nothing_reaches_the_backend() {
    let mut e = engine(false);
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, T).unwrap();
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));

    let layers = [layer(A, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    // Refusal comes from the submit path (`Presentation::check_submit_with`),
    // after planning: the plan itself is made, a non-waiting backend is not
    // given the token.
    assert_eq!(e.present(&frame), not_ready(A));
    assert_eq!(e.backend().log.commits, 0);
    assert!(e.backend().log.set_readiness.is_empty());
    assert!(drain(&mut e).is_empty());
    // Nothing changed for the caller: the buffer is still not on the display.
    assert_ne!(e.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
}

// (b) --------------------------------------------------------------------

#[test]
fn b_the_same_frame_is_accepted_once_the_token_signals() {
    let mut e = engine(false);
    e.backend_mut().latch = true;
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, T).unwrap();
    let layers = [layer(A, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert_eq!(e.present(&frame), not_ready(A));

    // A token that matches nothing changes nothing.
    assert_eq!(e.readiness_signalled(U), 0);
    assert_eq!(e.present(&frame), not_ready(A));

    assert_eq!(e.readiness_signalled(T), 1);
    assert_eq!(e.readiness(A), None);
    // The non-waiting backend never hears of readiness.
    assert!(e.backend().log.cleared.is_empty());
    let submission = e.present(&frame).expect("ready frame is accepted");
    assert_eq!(e.backend().log.commits, 1);
    assert_eq!(
        drain(&mut e),
        vec![DisplayEvent::Presented {
            output: OUT,
            submission
        }]
    );
    assert_eq!(e.buffer_state(A), Some(BufferState::Scanning));
}

#[test]
fn b_a_waiting_backend_accepts_the_pending_frame_with_the_token() {
    // §3.1: a backend that waits itself is given the token with the frame.
    let mut e = engine(true);
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, T).unwrap();
    let layers = [layer(A, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let submission = e.present(&frame).expect("waiting backend takes it");
    assert_eq!(e.backend().log.commits, 1);
    assert!(e
        .backend()
        .log
        .set_readiness
        .iter()
        .all(|&(b, t)| (b, t) == (A, T)));
    assert!(!e.backend().log.set_readiness.is_empty());
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert!(
        drain(&mut e).is_empty(),
        "{submission:?} is not latched yet"
    );
}

// (c) --------------------------------------------------------------------

#[test]
fn c_one_pending_layer_refuses_the_whole_mixed_frame() {
    // Rule (readiness module docs; §3.1 "BufferNotReady keeps its meaning"):
    // readiness is per buffer, and `check_submit_with` refuses the frame as
    // a whole. The ready layer is not shown on its own.
    let mut e = engine(false);
    e.begin_write(A).unwrap();
    e.finish_write(A).unwrap();
    e.begin_write(B).unwrap();
    e.finish_write_pending(B, T).unwrap();
    let layers = [layer(A, 0), layer(B, 1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert_eq!(e.present(&frame), not_ready(B));
    assert_eq!(e.backend().log.commits, 0);
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert!(drain(&mut e).is_empty());

    e.backend_mut().latch = true;
    assert_eq!(e.readiness_signalled(T), 1);
    e.present(&frame).expect("both ready now");
    assert_eq!(e.backend().log.commits, 1);
}

#[test]
fn c_a_waiting_backend_is_given_only_the_pending_layers_token() {
    let mut e = engine(true);
    e.begin_write(A).unwrap();
    e.finish_write(A).unwrap();
    e.begin_write(B).unwrap();
    e.finish_write_pending(B, T).unwrap();
    let layers = [layer(A, 0), layer(B, 1)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    e.present(&frame).expect("waiting backend takes the mix");
    assert_eq!(e.backend().log.commits, 1);
    let log = &e.backend().log;
    assert!(!log.set_readiness.is_empty());
    assert!(log.set_readiness.iter().all(|&(b, t)| (b, t) == (B, T)));
}

// (d) --------------------------------------------------------------------

#[test]
fn d_a_failed_token_refuses_the_buffer_until_it_is_written_again() {
    let mut e = engine(false);
    e.backend_mut().latch = true;
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, T).unwrap();
    let layers = [layer(A, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    // Nothing was submitted, so no drop event; the buffer is back with the
    // caller (Ready, idle) but refused for display.
    assert!(drain(&mut e).is_empty());
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(e.present(&frame), not_ready(A));
    // A late signal changes nothing.
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.present(&frame), not_ready(A));
    assert_eq!(e.backend().log.commits, 0);

    // Only a new write clears it.
    e.begin_write(A).unwrap();
    assert_eq!(e.readiness(A), None);
    assert_eq!(e.buffer_state(A), Some(BufferState::Writable));
    e.finish_write(A).unwrap();
    e.present(&frame).expect("rewritten buffer is shown");
}

#[test]
fn d_a_timed_out_token_is_refused_like_a_failed_one() {
    let mut e = engine(false);
    e.set_readiness_timeout(Some(10));
    e.advance_time(100);
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, T).unwrap();
    e.advance_time(109);
    assert_eq!(e.readiness(A), Some(ReadinessState::Pending(T)));
    e.advance_time(110);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    let layers = [layer(A, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert_eq!(e.present(&frame), not_ready(A));
    assert_eq!(e.readiness_signalled(T), 0);
    assert_eq!(e.present(&frame), not_ready(A));
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(e.backend().log.commits, 0);
}

#[test]
fn d_a_failed_token_drops_the_submission_a_waiting_backend_holds() {
    let mut e = engine(true);
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, T).unwrap();
    let layers = [layer(A, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let submission = e.present(&frame).unwrap();
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));

    assert_eq!(e.readiness_failed(T), Ok(1));
    assert_eq!(e.backend().log.failed, vec![T]);
    // Observable drop, then the buffer is released to the caller.
    assert_eq!(
        drain(&mut e),
        vec![
            DisplayEvent::Dropped {
                output: OUT,
                submission
            },
            DisplayEvent::Released { buffer: A },
        ]
    );
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    assert_eq!(e.readiness(A), Some(ReadinessState::Failed(T)));
    // Refused for display until written again.
    assert_eq!(e.readiness_signalled(T), 0);
    e.begin_write(A).unwrap();
    assert_eq!(e.readiness(A), None);
}

#[test]
fn d_a_timeout_drops_the_submission_a_waiting_backend_holds() {
    let mut e = engine(true);
    e.set_readiness_timeout(Some(5));
    e.advance_time(0);
    e.begin_write(A).unwrap();
    e.finish_write_pending(A, T).unwrap();
    let layers = [layer(A, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let submission = e.present(&frame).unwrap();
    e.advance_time(5);
    assert_eq!(e.readiness(A), Some(ReadinessState::TimedOut(T)));
    assert_eq!(e.backend().log.failed, vec![T]);
    assert_eq!(
        drain(&mut e),
        vec![
            DisplayEvent::Dropped {
                output: OUT,
                submission
            },
            DisplayEvent::Released { buffer: A },
        ]
    );
}

// (e) --------------------------------------------------------------------

#[test]
fn e_a_frame_without_tokens_is_unaffected() {
    for waits in [false, true] {
        let mut e = engine(waits);
        e.backend_mut().latch = true;
        // Readiness calls on tokenless buffers match nothing.
        e.set_readiness_timeout(Some(1));
        e.begin_write(A).unwrap();
        e.finish_write(A).unwrap();
        e.begin_write(B).unwrap();
        e.finish_write(B).unwrap();
        assert_eq!(e.readiness(A), None);
        e.advance_time(1_000);
        assert_eq!(e.readiness_signalled(T), 0);
        assert_eq!(e.readiness_failed(T), Ok(0));

        let layers = [layer(A, 0), layer(B, 1)];
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        let submission = e.present(&frame).unwrap();
        let log = &e.backend().log;
        assert_eq!(log.commits, 1);
        assert!(log.set_readiness.is_empty(), "no token, nothing given");
        assert!(log.cleared.is_empty() && log.failed.is_empty());
        assert_eq!(
            drain(&mut e),
            vec![DisplayEvent::Presented {
                output: OUT,
                submission
            }]
        );
    }
}

#[test]
fn e_a_buffer_still_being_written_is_refused_as_before() {
    let mut e = engine(true);
    let layers = [layer(A, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    // Writable, never finished: refused even by a waiting backend.
    assert_eq!(e.present(&frame), not_ready(A));
    assert_eq!(e.backend().log.commits, 0);
}
