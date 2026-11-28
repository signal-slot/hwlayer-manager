//! SoW §6.5 (backend final validation) and §7.5 (atomic commit failure),
//! at core level: `Engine` driving a scripted stub `DisplayBackend`, with no
//! dependency on `composition-fake`. Host test of the engine's bookkeeping;
//! it measures nothing and claims nothing about hardware.

use std::collections::VecDeque;

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayBackend, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind,
    PresentError, Rect, SearchLimits, Size, SubmissionId, Transform, Zpos,
};

const OUT: OutputId = OutputId(0);
const W: u32 = 64;
const H: u32 = 64;
const PLANES: u32 = 3;

/// Scripted backend: `check` and `commit` pop their next result from a
/// script, falling back to `Ok(())` when it is empty.
#[derive(Default)]
struct Stub {
    check_script: VecDeque<Result<(), BackendError>>,
    commit_script: VecDeque<Result<(), BackendError>>,
    checked_planes: Vec<PlaneId>,
    commits: u32,
    events: VecDeque<BackendEvent>,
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
        for i in 0..PLANES {
            let mut p = PlaneCaps {
                id: PlaneId(i + 1),
                kind: PlaneKind::Overlay,
                outputs: 1,
                blend_modes: BlendMode::Opaque.mask(),
                transforms: Transform::Normal.mask(),
                zpos: Zpos::Range { min: 0, max: 2 },
                ..PlaneCaps::default()
            };
            p.formats
                .push(FormatModifier::linear(PixelFormat::ARGB8888))
                .unwrap();
            caps.planes.push(p).unwrap();
        }
    }

    fn check(&mut self, _frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        self.checked_planes.push(plan.assignments()[0].plane);
        self.check_script.pop_front().unwrap_or(Ok(()))
    }

    fn commit(
        &mut self,
        _submission: SubmissionId,
        _frame: &Frame<'_>,
        _plan: &Plan,
    ) -> Result<(), BackendError> {
        let result = self.commit_script.pop_front().unwrap_or(Ok(()));
        if result.is_ok() {
            self.commits += 1;
        }
        result
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.events.pop_front()
    }
}

fn engine() -> Engine<Stub> {
    let mut e = Engine::new(Stub::default());
    for id in [1, 2] {
        e.register_buffer(
            BufferId(id),
            BufferInfo {
                size: Size::new(W, H),
                format: PixelFormat::ARGB8888,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
        e.finish_write(BufferId(id)).unwrap();
    }
    e
}

fn layers(buffer: u32) -> [Layer; 1] {
    [Layer::new(
        BufferId(buffer),
        Rect::new(0, 0, W, H),
        Rect::new(0, 0, W, H),
        0,
    )]
}

fn frame(l: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers: l,
    }
}

fn reject_all(e: &mut Engine<Stub>) {
    for _ in 0..16 {
        e.backend_mut()
            .check_script
            .push_back(Err(BackendError::Rejected));
    }
}

fn drain(e: &mut Engine<Stub>) -> Vec<DisplayEvent> {
    let mut out = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        out.push(ev);
    }
    out
}

/// Presents buffer `id` and latches it, so it is on screen.
fn show(e: &mut Engine<Stub>, id: u32) -> SubmissionId {
    let l = layers(id);
    let s = e.present(&frame(&l)).unwrap();
    e.backend_mut().events.push_back(BackendEvent::Latched {
        output: OUT,
        submission: s,
    });
    drain(e);
    s
}

/// SoW §6.5: `Ok(())` from the backend check is `Verdict::Accept`; the
/// first candidate becomes the plan and the check ran once.
#[test]
fn check_ok_is_accept_first_candidate() {
    let mut e = engine();
    let l = layers(1);
    let plan = e.validate(&frame(&l)).unwrap();
    assert_eq!(plan.assignments().len(), 1);
    assert_eq!(e.backend().checked_planes.len(), 1);
    assert_eq!(plan.assignments()[0].plane, e.backend().checked_planes[0]);
}

/// SoW §6.5: `Rejected` is `Verdict::TryNext`; the planner offers a
/// different assignment and the accepted one is the plan.
#[test]
fn check_rejected_is_try_next_then_accept() {
    let mut e = engine();
    e.backend_mut()
        .check_script
        .push_back(Err(BackendError::Rejected));
    let l = layers(1);
    let plan = e.validate(&frame(&l)).unwrap();
    let seen = &e.backend().checked_planes;
    assert_eq!(seen.len(), 2);
    assert_ne!(seen[0], seen[1], "the retry offers a different plane");
    assert_eq!(plan.assignments()[0].plane, seen[1]);
}

/// SoW §6.5: when the backend rejects every candidate the engine reports
/// `PlanError::BackendRejected` with the number tried; the display is
/// untouched.
#[test]
fn check_rejects_all_is_backend_rejected() {
    let mut e = engine();
    reject_all(&mut e);
    let l = layers(1);
    let err = e.validate(&frame(&l)).unwrap_err();
    let tried = e.backend().checked_planes.len() as u32;
    assert!(tried >= 1);
    assert_eq!(
        err,
        Error::Plan(PlanError::BackendRejected { candidates: tried })
    );
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Ready));
    assert_eq!(e.backend().commits, 0);
}

/// SoW §6.5: any non-`Rejected` backend error is `Verdict::GiveUp`: the
/// search stops after one check and the backend's own error is returned.
#[test]
fn check_fatal_error_is_give_up_with_backend_error() {
    for error in [
        BackendError::Busy,
        BackendError::DeviceLost,
        BackendError::UnknownBuffer(BufferId(1)),
        BackendError::Platform(-22),
    ] {
        let mut e = engine();
        e.backend_mut().check_script.push_back(Err(error));
        let l = layers(1);
        let err = e.validate(&frame(&l)).unwrap_err();
        assert_eq!(err, Error::Backend(error));
        assert_eq!(e.backend().checked_planes.len(), 1, "no further candidate");
    }
}

/// SoW §6.5: backend checks never exceed `SearchLimits::backend_checks`.
/// Behaviour as found: when the limit stops the search while untried
/// candidates remain (3 planes, limit below 3), the error is
/// `PlanError::LimitExceeded`, not `BackendRejected`.
#[test]
fn check_runs_at_most_backend_checks_limit() {
    for limit in [1u32, 2] {
        let mut e = engine();
        e.set_search_limits(SearchLimits {
            backend_checks: limit,
            ..SearchLimits::default()
        });
        reject_all(&mut e);
        let l = layers(1);
        let err = e.validate(&frame(&l)).unwrap_err();
        assert_eq!(e.backend().checked_planes.len() as u32, limit);
        assert_eq!(err, Error::Plan(PlanError::LimitExceeded));
    }
}

/// SoW §6.5: a limit at least as large as the candidate count lets the
/// search exhaust them: all 3 are checked, then `BackendRejected` names
/// the count.
#[test]
fn check_limit_above_candidates_exhausts_to_backend_rejected() {
    let mut e = engine();
    e.set_search_limits(SearchLimits {
        backend_checks: 100,
        ..SearchLimits::default()
    });
    reject_all(&mut e);
    let l = layers(1);
    let err = e.validate(&frame(&l)).unwrap_err();
    assert_eq!(e.backend().checked_planes.len(), PLANES as usize);
    assert_eq!(
        err,
        Error::Plan(PlanError::BackendRejected { candidates: PLANES })
    );
}

/// SoW §6.5: with a limit of zero checks the backend is never asked. The
/// resulting error is recorded as found, not prescribed.
#[test]
fn check_limit_zero_never_asks_backend() {
    let mut e = engine();
    e.set_search_limits(SearchLimits {
        backend_checks: 0,
        ..SearchLimits::default()
    });
    let l = layers(1);
    let result = e.validate(&frame(&l));
    assert!(e.backend().checked_planes.is_empty());
    eprintln!("backend_checks = 0 -> {result:?}");
}

/// SoW §7.5: a commit error leaves no buffer `Submitted`, emits no event
/// (so no `Presented`), and keeps the previous on-screen buffer scanning.
#[test]
fn commit_error_is_atomic_and_keeps_screen() {
    for error in [
        BackendError::Rejected,
        BackendError::Busy,
        BackendError::DeviceLost,
        BackendError::Platform(-5),
    ] {
        let mut e = engine();
        show(&mut e, 1);
        assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));

        e.backend_mut().commit_script.push_back(Err(error));
        let l = layers(2);
        let err = e.present(&frame(&l)).unwrap_err();
        assert_eq!(err, Error::Backend(error));

        assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));
        assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Ready));
        assert_eq!(drain(&mut e), vec![], "no Presented, Dropped or Released");
    }
}

/// SoW §7.5: a failed first commit, with nothing on screen yet, leaves the
/// buffer `Ready`, not `Submitted`.
#[test]
fn first_commit_error_leaves_buffer_ready() {
    let mut e = engine();
    e.backend_mut()
        .commit_script
        .push_back(Err(BackendError::Rejected));
    let l = layers(1);
    assert!(e.present(&frame(&l)).is_err());
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Ready));
    assert_eq!(drain(&mut e), vec![]);
}

/// SoW §7.5: after a commit failure the engine recovers on the next
/// successful present: the buffer was not consumed, and the old one is
/// released at the latch.
#[test]
fn engine_recovers_on_next_successful_present() {
    let mut e = engine();
    show(&mut e, 1);
    e.backend_mut()
        .commit_script
        .push_back(Err(BackendError::Rejected));
    let l = layers(2);
    assert!(e.present(&frame(&l)).is_err());

    let s = e.present(&frame(&l)).unwrap();
    assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Submitted));
    e.backend_mut().events.push_back(BackendEvent::Latched {
        output: OUT,
        submission: s,
    });
    let events = drain(&mut e);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: s
    }));
    assert!(events.contains(&DisplayEvent::Released {
        buffer: BufferId(1)
    }));
    assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Ready));
}

/// SoW §6.5/§7.5: a failed check inside `present` never reaches `commit`,
/// so nothing changes: no commit, no state change, no event.
#[test]
fn failed_check_in_present_does_not_commit() {
    let mut e = engine();
    show(&mut e, 1);
    e.backend_mut()
        .check_script
        .push_back(Err(BackendError::Platform(-1)));
    let l = layers(2);
    let err = e.present(&frame(&l)).unwrap_err();
    assert_eq!(err, Error::Backend(BackendError::Platform(-1)));
    assert_eq!(e.backend().commits, 1, "only the first frame committed");
    assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));
    assert_eq!(drain(&mut e), vec![]);

    // The engine's own lifecycle refusal is distinct from the backend's.
    e.begin_write(BufferId(2)).unwrap();
    let err = e.present(&frame(&l)).unwrap_err();
    assert!(matches!(
        err,
        Error::Present(PresentError::BufferNotReady { .. })
    ));
}
