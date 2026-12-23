//! STM32MP257 question Q-07 (docs/stm32mp257-open-questions.md,
//! 3ec4792b:docs/stm32mp257-a6-recovery-analysis.md C2), at core level.
//!
//! Host test, MODELLED: `Engine` drives a stub `DisplayBackend` whose check
//! and commit answers can be switched between `Platform(13)` (what
//! composition-drm returns for NotMaster at validate), `Rejected` and `Ok`.
//! It makes no hardware claim and never counts toward M1-M3.
//!
//! Pinned behaviour: after a loss of master, a refused validate and a refused
//! commit leave the display and all buffer states unchanged. The last latched
//! buffers (two layers, buffers 7 and 8, as in the A6 record) stay
//! `Scanning`; no `Released`, no `DeviceLost`. When master is back, the next
//! successful commit's latch releases the old buffers exactly once, and the
//! new ones reach `Scanning`. Contrast: a `BackendEvent::DeviceLost` resets
//! and releases them.

use std::collections::VecDeque;

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayBackend, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, Rect, Size,
    SubmissionId, Transform, Zpos,
};

const OUT: OutputId = OutputId(0);
const W: u32 = 64;
const H: u32 = 64;
const NOT_MASTER: BackendError = BackendError::Platform(13);

/// Backend whose answers are switched by the test; `Ok(())` when the script
/// is empty. `master` false makes `check` answer `Platform(13)` and `commit`
/// answer the configured refusal.
struct Stub {
    master: bool,
    commit_refusal: BackendError,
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
        for i in 0..3 {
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

    fn check(&mut self, _frame: &Frame<'_>, _plan: &Plan) -> Result<(), BackendError> {
        if self.master {
            Ok(())
        } else {
            Err(NOT_MASTER)
        }
    }

    fn commit(
        &mut self,
        _submission: SubmissionId,
        _frame: &Frame<'_>,
        _plan: &Plan,
    ) -> Result<(), BackendError> {
        if self.master {
            self.commits += 1;
            Ok(())
        } else {
            Err(self.commit_refusal)
        }
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.events.pop_front()
    }
}

fn engine() -> Engine<Stub> {
    let mut e = Engine::new(Stub {
        master: true,
        commit_refusal: BackendError::Rejected,
        commits: 0,
        events: VecDeque::new(),
    });
    for id in [7, 8, 9, 10] {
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

/// Two layers side by side showing `a` and `b`.
fn layers(a: u32, b: u32) -> [Layer; 2] {
    let half = W / 2;
    [
        Layer::new(
            BufferId(a),
            Rect::new(0, 0, half, H),
            Rect::new(0, 0, half, H),
            0,
        ),
        Layer::new(
            BufferId(b),
            Rect::new(0, 0, half, H),
            Rect::new(half as i32, 0, half, H),
            1,
        ),
    ]
}

fn frame(l: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers: l,
    }
}

fn drain(e: &mut Engine<Stub>) -> Vec<DisplayEvent> {
    let mut out = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        out.push(ev);
    }
    out
}

fn latch(e: &mut Engine<Stub>, s: SubmissionId) -> Vec<DisplayEvent> {
    e.backend_mut().events.push_back(BackendEvent::Latched {
        output: OUT,
        submission: s,
    });
    drain(e)
}

/// Buffers 7 and 8 latched and scanning; the stub then loses master.
fn scanning_7_8() -> Engine<Stub> {
    let mut e = engine();
    let l = layers(7, 8);
    let s = e.present(&frame(&l)).unwrap();
    latch(&mut e, s);
    assert_eq!(e.buffer_state(BufferId(7)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(8)), Some(BufferState::Scanning));
    e.backend_mut().master = false;
    e
}

fn assert_unchanged(e: &mut Engine<Stub>) {
    assert_eq!(e.buffer_state(BufferId(7)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(8)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(9)), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(BufferId(10)), Some(BufferState::Ready));
    assert_eq!(drain(e), vec![], "no Released, no DeviceLost, no Dropped");
}

/// A refused validate (NotMaster -> `Platform(13)`) changes nothing.
#[test]
fn refused_validate_after_loss_keeps_scanning() {
    let mut e = scanning_7_8();
    let l = layers(9, 10);
    let err = e.validate(&frame(&l)).unwrap_err();
    assert_eq!(err, Error::Backend(NOT_MASTER));
    assert_unchanged(&mut e);
}

/// A refused commit (`Rejected`, and `Platform(13)` too) changes nothing, and
/// `present` surfaces the backend's own error.
#[test]
fn refused_commit_after_loss_keeps_scanning() {
    for refusal in [BackendError::Rejected, NOT_MASTER] {
        let mut e = scanning_7_8();
        // Validate succeeded while master was still believed present; only
        // the commit is refused.
        e.backend_mut().master = true;
        let l = layers(9, 10);
        let plan = e.validate(&frame(&l)).unwrap();
        e.backend_mut().master = false;
        e.backend_mut().commit_refusal = refusal;
        let err = e.commit(&frame(&l), &plan).unwrap_err();
        assert_eq!(err, Error::Backend(refusal));
        assert_unchanged(&mut e);

        // And again through `present`, repeatedly: still nothing changes.
        for _ in 0..3 {
            let err = e.present(&frame(&l)).unwrap_err();
            assert_eq!(err, Error::Backend(NOT_MASTER));
            assert_unchanged(&mut e);
        }
        assert_eq!(e.backend().commits, 1, "only the first frame committed");
    }
}

/// Refused validate, refused commit, master back, next commit: the latch
/// releases 7 and 8 exactly once each; 9 and 10 reach `Scanning`.
#[test]
fn master_back_next_latch_releases_old_buffers_once() {
    let mut e = scanning_7_8();
    let l = layers(9, 10);
    assert!(e.validate(&frame(&l)).is_err());
    e.backend_mut().master = true;
    let plan = e.validate(&frame(&l)).unwrap();
    e.backend_mut().master = false;
    assert!(e.commit(&frame(&l), &plan).is_err());
    assert_unchanged(&mut e);

    e.backend_mut().master = true;
    let s = e.present(&frame(&l)).unwrap();
    assert_eq!(e.buffer_state(BufferId(9)), Some(BufferState::Submitted));
    assert_eq!(e.buffer_state(BufferId(7)), Some(BufferState::Scanning));
    assert_eq!(drain(&mut e), vec![], "nothing released before the latch");

    let events = latch(&mut e, s);
    for old in [7, 8] {
        let n = events
            .iter()
            .filter(|ev| {
                **ev == DisplayEvent::Released {
                    buffer: BufferId(old),
                }
            })
            .count();
        assert_eq!(n, 1, "buffer {old} released exactly once: {events:?}");
        assert_eq!(e.buffer_state(BufferId(old)), Some(BufferState::Ready));
    }
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: s
    }));
    assert!(!events.contains(&DisplayEvent::DeviceLost));
    for new in [9, 10] {
        assert_eq!(e.buffer_state(BufferId(new)), Some(BufferState::Scanning));
    }
    assert_eq!(drain(&mut e), vec![], "no second release");
}

/// Contrast: a device loss reported by the backend resets the presentation
/// and releases the scanned buffers, with `DeviceLost`.
#[test]
fn device_lost_event_releases_scanning_buffers() {
    let mut e = scanning_7_8();
    e.backend_mut().events.push_back(BackendEvent::DeviceLost);
    let events = drain(&mut e);
    assert!(events.contains(&DisplayEvent::DeviceLost), "{events:?}");
    for old in [7, 8] {
        assert!(
            events.contains(&DisplayEvent::Released {
                buffer: BufferId(old)
            }),
            "buffer {old}: {events:?}"
        );
        assert_eq!(e.buffer_state(BufferId(old)), Some(BufferState::Ready));
    }
}

/// Contrast: a commit that meets a queued `DeviceLost` fails with
/// `BackendError::DeviceLost` and the buffers are released.
#[test]
fn commit_after_device_lost_event_fails_and_releases() {
    let mut e = scanning_7_8();
    e.backend_mut().master = true;
    let l = layers(9, 10);
    let plan = e.validate(&frame(&l)).unwrap();
    e.backend_mut().events.push_back(BackendEvent::DeviceLost);
    let err = e.commit(&frame(&l), &plan).unwrap_err();
    assert_eq!(err, Error::Backend(BackendError::DeviceLost));
    let events = drain(&mut e);
    assert!(events.contains(&DisplayEvent::DeviceLost));
    for old in [7, 8] {
        assert!(events.contains(&DisplayEvent::Released {
            buffer: BufferId(old)
        }));
    }
}
