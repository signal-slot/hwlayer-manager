//! Q-07 (STM32MP257 open question, A6 recovery) edge cases at the
//! `composition-core` `Engine` level: what happens around a refused commit
//! after a lease or master loss, beyond the single refusal the main Q-07
//! host test (`q07_refused_commit_after_loss.rs`, a separate item) pins.
//!
//! Host test only: it makes no hardware, kernel or board claim, and it is
//! not evidence toward M1, M2 or M3. It pins the behaviour the Q-07
//! decision (keep the last latched buffers `Scanning` across a refused
//! commit, as `Engine::commit` documents -- "On failure the display and all
//! buffer states are unchanged") implies at the edges. The board record it
//! mirrors is the 2026-12-08 A6 run: validate refused with errno 13
//! (`NotMaster`), the commit after `master_back` `Rejected`, no
//! `DeviceLost`, and the last latched pair (buffers 7 and 8 there) staying
//! `Scanning`.
//!
//! The edges pinned here:
//!
//! * (a) several refused commits in a row -- `Platform(13)` at validate
//!   (`NotMaster`) and `Rejected` at commit, mixed and repeated -- change
//!   no buffer state and queue no event; once master is back, one good
//!   commit and its latch release each old latched buffer exactly once,
//!   and no later vsync releases anything a second time.
//! * (b) the refused frame's own buffers, left `Ready` by the refusal, are
//!   submitted again once master is back: they become `Scanning` at the
//!   latch and are never released by mistake; the old pair is released
//!   exactly once.
//! * (c) no `DeviceLost` (and no other device event) is emitted anywhere on
//!   this path: a refusal is an error return, not a device event.
//!
//! Each frame here has two layers on two planes, so the "old pair" on
//! screen is two buffers, as the A6 frame was. The helpers are copied from
//! `crates/composition-drm/tests/a6_refused_commit_state.rs` and the
//! `sow7_*` tests on purpose; no shared test code is edited. Only the
//! public API of `composition-core` is used.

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
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const XR24: PixelFormat = PixelFormat::XRGB8888;

/// How the local backend refuses.
#[derive(Clone, Copy, PartialEq)]
enum Refuse {
    No,
    /// `check` (validate) fails with `Platform(13)`: master was lost and the
    /// TEST_ONLY commit is not allowed (the board's errno 13, `NotMaster`).
    CheckNotMaster,
    /// `commit` fails with `Rejected`: the flip is refused on the inactive
    /// CRTC.
    CommitRejected,
}

/// A tiny two-plane backend that can be told to refuse the way the board's
/// kernel did, and latches only when told (`vsync`).
struct Backend {
    refuse: Refuse,
    events: VecDeque<BackendEvent>,
    pending: Option<SubmissionId>,
}

impl Backend {
    /// One vertical blank: the pending submission, if any, latches.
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
        // The two planes of one frame, bottom and top in a fixed order.
        let mut plane = PlaneCaps {
            id: PlaneId(34),
            kind: PlaneKind::Primary,
            outputs: 1,
            plane_alpha: false,
            blend_modes: BlendMode::Premultiplied.mask(),
            zpos: Zpos::Fixed(0),
            ..PlaneCaps::default()
        };
        plane.formats.push(FormatModifier::linear(XR24)).unwrap();
        caps.planes.push(plane).unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(42),
            kind: PlaneKind::Overlay,
            outputs: 1,
            plane_alpha: false,
            blend_modes: BlendMode::Premultiplied.mask(),
            zpos: Zpos::Fixed(1),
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

/// Registers `id` and finishes its write, so it starts out `Ready`.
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

/// Registers buffers 1 to 6, all `Ready`.
fn six_ready_buffers(e: &mut Eng) {
    for id in 1..=6u32 {
        buffer(e, id);
    }
}

/// One frame of two full-output layers, the way the A6 frame had two
/// buffers: `bottom` on the primary plane, `top` over it.
fn pair(bottom: BufferId, top: BufferId) -> [Layer; 2] {
    let mut lower = Layer::new(bottom, FULL, FULL, 0);
    lower.blend = BlendMode::Premultiplied;
    let mut upper = Layer::new(top, FULL, FULL, 1);
    upper.blend = BlendMode::Premultiplied;
    [lower, upper]
}

/// Takes every display event, failing the test on a backend inconsistency.
fn drain(e: &mut Eng) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = e.poll_event().unwrap() {
        events.push(event);
    }
    events
}

/// How many `Released` events for `buffer` are in `events`.
fn released(events: &[DisplayEvent], buffer: BufferId) -> usize {
    events
        .iter()
        .filter(|event| **event == DisplayEvent::Released { buffer })
        .count()
}

/// (c): on this path the only display events are `Presented` and
/// `Released`; in particular no `DeviceLost`, no `Dropped`, no
/// `CapabilitiesChanged` and no `LatchTimeout` ever appears.
fn assert_only_present_and_release(events: &[DisplayEvent]) {
    for event in events {
        assert!(
            matches!(
                event,
                DisplayEvent::Presented { .. } | DisplayEvent::Released { .. }
            ),
            "an event outside the Q-07 path appeared: {event:?}"
        );
    }
}

/// (a) Repeated refusals, then master back: the old latched pair is
/// released exactly once, by the first good latch, and never again.
#[test]
fn repeated_refusals_then_master_back_release_old_pair_once() {
    let mut e = engine();
    six_ready_buffers(&mut e);
    let mut seen: Vec<DisplayEvent> = Vec::new();

    // The first frame is on screen: buffers 1 and 2 are the old pair.
    let first = pair(BufferId(1), BufferId(2));
    let frame = Frame {
        output: OUT,
        layers: &first,
    };
    let s1 = e.present(&frame).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(
        events,
        vec![DisplayEvent::Presented {
            output: OUT,
            submission: s1
        }]
    );
    seen.extend(events);
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Scanning));

    // Refused validates, repeated: `NotMaster` (`Platform(13)`) at check,
    // through both the `validate` and the `present` route.
    e.backend_mut().refuse = Refuse::CheckNotMaster;
    let refused = pair(BufferId(3), BufferId(4));
    let refused_frame = Frame {
        output: OUT,
        layers: &refused,
    };
    for _ in 0..2 {
        assert_eq!(
            e.validate(&refused_frame).map(|_| ()),
            Err(Error::Backend(BackendError::Platform(13)))
        );
        assert_eq!(
            e.present(&refused_frame).map(|_| ()),
            Err(Error::Backend(BackendError::Platform(13)))
        );
        // "On failure the display and all buffer states are unchanged."
        assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));
        assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Scanning));
        assert_eq!(e.buffer_state(BufferId(3)), Some(BufferState::Ready));
        assert_eq!(e.buffer_state(BufferId(4)), Some(BufferState::Ready));
        let events = drain(&mut e);
        assert!(events.is_empty(), "a refusal queues no event: {events:?}");
        seen.extend(events);
    }

    // Then refused commits at the flip: `Rejected`, repeated.
    e.backend_mut().refuse = Refuse::CommitRejected;
    for _ in 0..2 {
        assert_eq!(
            e.present(&refused_frame).map(|_| ()),
            Err(Error::Backend(BackendError::Rejected))
        );
        assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));
        assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Scanning));
        assert_eq!(e.buffer_state(BufferId(3)), Some(BufferState::Ready));
        assert_eq!(e.buffer_state(BufferId(4)), Some(BufferState::Ready));
        let events = drain(&mut e);
        assert!(events.is_empty(), "a refusal queues no event: {events:?}");
        seen.extend(events);
    }
    assert_only_present_and_release(&seen);

    // Master back: one good commit of the refused frame, then the latch.
    e.backend_mut().refuse = Refuse::No;
    let s2 = e.present(&refused_frame).unwrap();
    assert_eq!(e.buffer_state(BufferId(3)), Some(BufferState::Submitted));
    assert_eq!(e.buffer_state(BufferId(4)), Some(BufferState::Submitted));
    e.backend_mut().vsync();
    let events = drain(&mut e);
    // The latch releases each old buffer exactly once, and nothing else.
    assert_eq!(events.len(), 3, "one latch, two releases: {events:?}");
    assert_eq!(
        events
            .iter()
            .filter(|event| **event
                == DisplayEvent::Presented {
                    output: OUT,
                    submission: s2
                })
            .count(),
        1
    );
    assert_eq!(released(&events, BufferId(1)), 1);
    assert_eq!(released(&events, BufferId(2)), 1);
    assert_eq!(released(&events, BufferId(3)), 0);
    assert_eq!(released(&events, BufferId(4)), 0);
    seen.extend(events);
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(BufferId(3)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(4)), Some(BufferState::Scanning));

    // No second release on later vsyncs: an idle vsync changes nothing, and
    // a later good frame releases only its own old pair.
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert!(
        events.is_empty(),
        "an idle vsync changes nothing: {events:?}"
    );
    seen.extend(events);

    let later = pair(BufferId(5), BufferId(6));
    let later_frame = Frame {
        output: OUT,
        layers: &later,
    };
    let s3 = e.present(&later_frame).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(events.len(), 3, "one latch, two releases: {events:?}");
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: s3
    }));
    assert_eq!(released(&events, BufferId(3)), 1);
    assert_eq!(released(&events, BufferId(4)), 1);
    seen.extend(events);

    // Over the whole run: each old buffer was released exactly once, and no
    // device event ever appeared (c).
    assert_eq!(released(&seen, BufferId(1)), 1);
    assert_eq!(released(&seen, BufferId(2)), 1);
    assert_only_present_and_release(&seen);
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(BufferId(5)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(6)), Some(BufferState::Scanning));
}

/// (b) The refused frame's own buffers, left `Ready` by the refusal, are
/// submitted again once master is back: they become `Scanning` at the latch
/// and are never released by mistake; the old pair is released exactly once.
#[test]
fn refused_frame_buffers_reused_after_master_back_are_never_released_by_mistake() {
    let mut e = engine();
    six_ready_buffers(&mut e);
    let mut seen: Vec<DisplayEvent> = Vec::new();

    // The first frame is on screen: buffers 1 and 2 are the old pair.
    let first = pair(BufferId(1), BufferId(2));
    let frame = Frame {
        output: OUT,
        layers: &first,
    };
    let s1 = e.present(&frame).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(
        events,
        vec![DisplayEvent::Presented {
            output: OUT,
            submission: s1
        }]
    );
    seen.extend(events);

    // The refusal, on both routes, leaves the frame's own buffers `Ready`.
    let refused = pair(BufferId(3), BufferId(4));
    let refused_frame = Frame {
        output: OUT,
        layers: &refused,
    };
    e.backend_mut().refuse = Refuse::CheckNotMaster;
    assert_eq!(
        e.present(&refused_frame).map(|_| ()),
        Err(Error::Backend(BackendError::Platform(13)))
    );
    e.backend_mut().refuse = Refuse::CommitRejected;
    assert_eq!(
        e.present(&refused_frame).map(|_| ()),
        Err(Error::Backend(BackendError::Rejected))
    );
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(3)), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(BufferId(4)), Some(BufferState::Ready));
    let events = drain(&mut e);
    assert!(events.is_empty(), "a refusal queues no event: {events:?}");
    seen.extend(events);
    assert_only_present_and_release(&seen);

    // Master back: the same frame, with its own buffers, is submitted again.
    e.backend_mut().refuse = Refuse::No;
    let s2 = e.present(&refused_frame).unwrap();
    assert_eq!(e.buffer_state(BufferId(3)), Some(BufferState::Submitted));
    assert_eq!(e.buffer_state(BufferId(4)), Some(BufferState::Submitted));
    e.backend_mut().vsync();
    let events = drain(&mut e);
    // The latch presents the reused frame and releases the old pair, once
    // each; the reused buffers are the new on-screen pair, not released.
    assert_eq!(events.len(), 3, "one latch, two releases: {events:?}");
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: s2
    }));
    assert_eq!(released(&events, BufferId(1)), 1);
    assert_eq!(released(&events, BufferId(2)), 1);
    assert_eq!(released(&events, BufferId(3)), 0);
    assert_eq!(released(&events, BufferId(4)), 0);
    seen.extend(events);
    assert_eq!(e.buffer_state(BufferId(3)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(4)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(1)), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(BufferId(2)), Some(BufferState::Ready));

    // The old pair is really free: the producer may write into it again.
    e.begin_write(BufferId(1)).unwrap();
    e.begin_write(BufferId(2)).unwrap();

    // A later good frame releases the reused pair once, and touches nothing
    // else: no buffer of this run is released a second time.
    let later = pair(BufferId(5), BufferId(6));
    let later_frame = Frame {
        output: OUT,
        layers: &later,
    };
    let s3 = e.present(&later_frame).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(events.len(), 3, "one latch, two releases: {events:?}");
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: s3
    }));
    assert_eq!(released(&events, BufferId(3)), 1);
    assert_eq!(released(&events, BufferId(4)), 1);
    seen.extend(events);

    assert_eq!(released(&seen, BufferId(1)), 1);
    assert_eq!(released(&seen, BufferId(2)), 1);
    assert_eq!(released(&seen, BufferId(3)), 1);
    assert_eq!(released(&seen, BufferId(4)), 1);
    assert_only_present_and_release(&seen);
    assert_eq!(e.buffer_state(BufferId(5)), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(BufferId(6)), Some(BufferState::Scanning));
}
