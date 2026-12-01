//! A6 recovery (STM32MP257F-DK board run of 2026-11-28): what state do the
//! buffers end up in after the kernel refuses a commit?
//!
//! Host test, no hardware claim, not evidence toward M1, M2 or M3. The crate
//! has no mock DRM card (`tests/lost_master.rs` needs root and vkms), and the
//! engine keeps its buffer states in `composition-core`, not in the DRM
//! backend. So this drives the real `Engine` over a tiny local backend that
//! can be told to refuse the way the board's kernel did: `Platform(13)` (EACCES)
//! at validate after master was lost, `Rejected` at commit. The helpers are
//! copied here on purpose (no shared test code is edited).
//!
//! Result on the current code: the defect, as far as the engine is concerned,
//! is a CONTRACT, not a bug. `Engine::commit` documents "On failure the display
//! and all buffer states are unchanged", so after a successful commit and a
//! refused one the last latched pair stays `Scanning`, the refused pair stays
//! `Ready`, and no `Released` or `DeviceLost` event appears. That matches the
//! board record (`still_busy=5,6`, trace `device_lost` 0). See
//! `docs/stm32mp257-a6-fail-analysis.md` (path P1, defect D2) and
//! `docs/stm32mp257-a6-recovery-analysis.md`.
//!
//! The test named `..._defect_a6` records that known behaviour. If the owner
//! fixes it (for example by reporting `DeviceLost` when the CRTC is found off
//! after a refusal, option (c) of D2), that test must flip: the old pair must
//! then be `Ready` and a `Released` / `DeviceLost` event must be seen.

#![forbid(unsafe_code)]

use std::collections::VecDeque;

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayBackend, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, Rect, Size,
    SubmissionId, Zpos,
};

const OUT: OutputId = OutputId(0);
const SIZE: Size = Size::new(1280, 720);
const XR24: PixelFormat = PixelFormat::XRGB8888;

/// How the local backend refuses.
#[derive(Clone, Copy, PartialEq)]
enum Refuse {
    No,
    /// `validate` fails with `Platform(13)` (master lost, TEST_ONLY commit).
    CheckNotMaster,
    /// `commit` fails with `Rejected` (flip on an inactive CRTC).
    CommitRejected,
}

struct Backend {
    refuse: Refuse,
    events: VecDeque<BackendEvent>,
    pending: Option<SubmissionId>,
}

impl Backend {
    fn vsync(&mut self) {
        if let Some(submission) = self.pending.take() {
            self.events.push_back(BackendEvent::Latched {
                output: OUT,
                submission,
            });
        }
    }
}

impl DisplayBackend for Backend {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: SIZE,
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(34),
            kind: PlaneKind::Primary,
            outputs: 1,
            plane_alpha: false,
            blend_modes: BlendMode::Premultiplied.mask(),
            zpos: Zpos::Range { min: 0, max: 0 },
            ..PlaneCaps::default()
        };
        plane.formats.push(FormatModifier::linear(XR24)).unwrap();
        caps.planes.push(plane).unwrap();
    }

    fn check(&mut self, _frame: &Frame<'_>, _plan: &Plan) -> Result<(), BackendError> {
        match self.refuse {
            Refuse::CheckNotMaster => Err(BackendError::Platform(13)),
            _ => Ok(()),
        }
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        _frame: &Frame<'_>,
        _plan: &Plan,
    ) -> Result<(), BackendError> {
        if self.refuse == Refuse::CommitRejected {
            return Err(BackendError::Rejected);
        }
        self.pending = Some(submission);
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.events.pop_front()
    }
}

type Eng = Engine<Backend>;

fn engine() -> Eng {
    Engine::new(Backend {
        refuse: Refuse::No,
        events: VecDeque::new(),
        pending: None,
    })
}

fn buffer(e: &mut Eng, id: u32) -> BufferId {
    let id = BufferId(id);
    e.register_buffer(
        id,
        BufferInfo {
            size: SIZE,
            format: XR24,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.finish_write(id).unwrap();
    id
}

fn layer(b: BufferId) -> Layer {
    let mut l = Layer::new(b, Rect::new(0, 0, 1280, 720), Rect::new(0, 0, 1280, 720), 0);
    l.blend = BlendMode::Premultiplied;
    l
}

fn drain(e: &mut Eng) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        events.push(ev);
    }
    events
}

/// Buffer 1 is latched (Scanning); buffer 2 is ready for the next frame.
fn on_screen() -> (Eng, BufferId, BufferId) {
    let mut e = engine();
    let first = buffer(&mut e, 1);
    let next = buffer(&mut e, 2);
    let layers = [layer(first)];
    e.present(&Frame {
        output: OUT,
        layers: &layers,
    })
    .unwrap();
    e.backend_mut().vsync();
    drain(&mut e);
    assert_eq!(e.buffer_state(first), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(next), Some(BufferState::Ready));
    (e, first, next)
}

fn lost_or_released(events: &[DisplayEvent]) -> bool {
    events
        .iter()
        .any(|ev| matches!(ev, DisplayEvent::DeviceLost | DisplayEvent::Released { .. }))
}

/// KNOWN DEFECT A6 (recorded, not fixed): a successful commit, then a commit
/// the kernel refuses with `Rejected` (`--loss disable` on the board). The
/// engine reports the error, but the last latched buffer stays `Scanning`, the
/// refused one stays `Ready`, and no `Released` / `DeviceLost` is queued. The
/// engine promises this ("buffer states are unchanged"); the A6 check of
/// `e4fc84a` counted it as a failure. Sources:
/// `docs/stm32mp257-a6-fail-analysis.md` P1/D2 and
/// `docs/stm32mp257-a6-recovery-analysis.md`.
/// When the owner fixes this, this test must flip: expect `Ready` for buffer 1
/// and a `Released` or `DeviceLost` event.
#[test]
fn refused_commit_leaves_buffers_scanning_defect_a6() {
    let (mut e, first, next) = on_screen();
    e.backend_mut().refuse = Refuse::CommitRejected;
    let layers = [layer(next)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    // Repeat, as the harness does (a second attempt after the first).
    for _ in 0..2 {
        assert_eq!(
            e.present(&frame).map(|_| ()),
            Err(Error::Backend(BackendError::Rejected))
        );
        assert_eq!(e.buffer_state(first), Some(BufferState::Scanning));
        assert_eq!(e.buffer_state(next), Some(BufferState::Ready));
        assert!(!lost_or_released(&drain(&mut e)));
    }
}

/// Same defect through the `--loss master` route: the TEST_ONLY validate is
/// refused with `Platform(13)`; nothing changes, buffer 1 stays `Scanning`.
#[test]
fn refused_validate_leaves_buffers_scanning_defect_a6() {
    let (mut e, first, next) = on_screen();
    e.backend_mut().refuse = Refuse::CheckNotMaster;
    let layers = [layer(next)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert_eq!(
        e.validate(&frame).map(|_| ()),
        Err(Error::Backend(BackendError::Platform(13)))
    );
    assert_eq!(e.buffer_state(first), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(next), Some(BufferState::Ready));
    assert!(!lost_or_released(&drain(&mut e)));
}

/// Contrast, not a defect: once the backend accepts again, the next latch
/// releases the old buffer exactly once, so the state recovers by a good
/// commit (not by the refusal).
#[test]
fn good_commit_after_refusal_releases_old_buffer() {
    let (mut e, first, next) = on_screen();
    e.backend_mut().refuse = Refuse::CommitRejected;
    let layers = [layer(next)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert!(e.present(&frame).is_err());
    e.backend_mut().refuse = Refuse::No;
    e.present(&frame).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(events.contains(&DisplayEvent::Released { buffer: first }));
    assert_eq!(e.buffer_state(first), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(next), Some(BufferState::Scanning));
}
