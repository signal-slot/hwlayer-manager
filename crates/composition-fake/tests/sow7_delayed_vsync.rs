//! SoW §7 bullet 5, the VSYNC part: delayed and irregular vertical blanks.
//!
//! A vertical blank that never comes is `sow7_missing_latch.rs`; it is not
//! repeated here. This file covers:
//!
//! * a late VSYNC latches only the newest frame the backend took; the frames
//!   it overtook are reported `Dropped` and their buffers `Released`, and no
//!   overtaken frame is ever `Presented`;
//! * a burst of VSYNCs with nothing new submitted gives no `Presented` and
//!   no `Released` event;
//! * under seeded random VSYNC jitter, each submission is
//!   submitted -> latched (`Presented`) -> its buffer `Released`, in that
//!   order, and latches come in submission order;
//! * a latch for a submission that was already superseded is reported as
//!   `UnexpectedLatch` by `poll_event` and changes nothing.

use composition_core::{
    BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps,
    PlaneId, PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 360);

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 360),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::ARGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn engine(replace_pending: bool, buffers: u32) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps(replace_pending)));
    for id in 1..=buffers {
        engine
            .register_buffer(
                BufferId(id),
                BufferInfo {
                    size: Size::new(640, 360),
                    format: PixelFormat::ARGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        make_ready(&mut engine, BufferId(id));
    }
    engine
}

fn make_ready(engine: &mut Engine<FakeBackend>, buffer: BufferId) {
    if engine.buffer_state(buffer) == Some(BufferState::Ready) {
        return;
    }
    engine.begin_write(buffer).unwrap();
    engine.finish_write(buffer).unwrap();
}

fn show(engine: &mut Engine<FakeBackend>, buffer: BufferId) -> Result<SubmissionId, Error> {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    engine.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn presented(events: &[DisplayEvent]) -> Vec<SubmissionId> {
    events
        .iter()
        .filter_map(|e| match e {
            DisplayEvent::Presented { submission, .. } => Some(*submission),
            _ => None,
        })
        .collect()
}

fn dropped(events: &[DisplayEvent]) -> Vec<SubmissionId> {
    events
        .iter()
        .filter_map(|e| match e {
            DisplayEvent::Dropped { submission, .. } => Some(*submission),
            _ => None,
        })
        .collect()
}

fn released(events: &[DisplayEvent]) -> Vec<BufferId> {
    events
        .iter()
        .filter_map(|e| match e {
            DisplayEvent::Released { buffer } => Some(*buffer),
            _ => None,
        })
        .collect()
}

/// (a) The VSYNC comes after two more submissions replaced the first.
#[test]
fn late_vsync_latches_only_the_newest_and_reports_overtaken_frames_dropped() {
    let mut engine = engine(true, 3);
    let s1 = show(&mut engine, BufferId(1)).unwrap();
    let s2 = show(&mut engine, BufferId(2)).unwrap();
    let s3 = show(&mut engine, BufferId(3)).unwrap();

    // Replacing a pending frame reports the overtaken ones at once, before
    // any VSYNC; nothing is on screen yet.
    let before = drain(&mut engine);
    assert_eq!(dropped(&before), vec![s1, s2]);
    assert!(presented(&before).is_empty());
    assert_eq!(released(&before), vec![BufferId(1), BufferId(2)]);
    assert_eq!(engine.backend().pending(OUT), Some(s3));
    assert_eq!(
        engine.buffer_state(BufferId(3)),
        Some(BufferState::Submitted)
    );

    // The late VSYNC takes the frame the backend holds, and only that one.
    engine.backend_mut().vsync();
    let after = drain(&mut engine);
    assert_eq!(
        after,
        vec![DisplayEvent::Presented {
            output: OUT,
            submission: s3
        }]
    );
    assert_eq!(
        engine.buffer_state(BufferId(3)),
        Some(BufferState::Scanning)
    );
    let shown = engine.backend().scanout(OUT).unwrap();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].buffer, BufferId(3));
    // The overtaken buffers are reusable.
    assert_eq!(engine.buffer_state(BufferId(1)), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(BufferId(2)), Some(BufferState::Ready));
}

/// (a) Without `replace_pending` a late VSYNC makes the engine refuse
/// further frames rather than drop the pending one; the refusal changes
/// nothing, and after the latch the next frame is accepted.
#[test]
fn late_vsync_without_replace_pending_refuses_then_recovers() {
    let mut engine = engine(false, 3);
    let s1 = show(&mut engine, BufferId(1)).unwrap();
    assert!(show(&mut engine, BufferId(2)).is_err());
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.backend().pending(OUT), Some(s1));
    assert_eq!(engine.buffer_state(BufferId(2)), Some(BufferState::Ready));

    engine.backend_mut().vsync();
    assert_eq!(presented(&drain(&mut engine)), vec![s1]);
    let s2 = show(&mut engine, BufferId(2)).unwrap();
    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert_eq!(presented(&events), vec![s2]);
    assert_eq!(released(&events), vec![BufferId(1)]);
    assert!(dropped(&events).is_empty());
}

/// (b) VSYNCs with nothing pending produce no events at all.
#[test]
fn vsync_burst_without_submission_produces_nothing() {
    let mut engine = engine(true, 2);
    for _ in 0..16 {
        engine.backend_mut().vsync();
    }
    assert!(drain(&mut engine).is_empty());

    let s1 = show(&mut engine, BufferId(1)).unwrap();
    for _ in 0..16 {
        engine.backend_mut().vsync();
    }
    // Exactly one latch comes out of the burst.
    assert_eq!(
        drain(&mut engine),
        vec![DisplayEvent::Presented {
            output: OUT,
            submission: s1
        }]
    );
    // Further blanks change nothing: no repeated Presented, no Released.
    for _ in 0..16 {
        engine.backend_mut().vsync();
    }
    assert!(drain(&mut engine).is_empty());
    assert_eq!(
        engine.buffer_state(BufferId(1)),
        Some(BufferState::Scanning)
    );
    assert_eq!(engine.backend().pending(OUT), None);
}

/// LCG with the Numerical Recipes constants; no dependencies.
struct Lcg(u32);

impl Lcg {
    fn below(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) % n
    }
}

/// (c) Per seed: frames are submitted while VSYNCs come irregularly
/// (missing, doubled, bursts). Checked: every `Presented` was submitted and
/// still open, `Presented` ids increase, a buffer is `Released` only after
/// the submission that held it left the screen or was dropped, never twice
/// per use, and `Dropped` and `Presented` never name the same submission.
#[test]
fn submitted_latched_released_order_holds_under_seeded_jitter() {
    for seed in 1..=64u32 {
        run_jitter(seed);
    }
}

fn run_jitter(seed: u32) {
    const POOL: u32 = 4;
    let mut rng = Lcg(seed);
    let mut engine = engine(true, POOL);
    // Submissions neither presented nor dropped yet, with their buffers.
    let mut open: Vec<(SubmissionId, BufferId)> = Vec::new();
    let mut on_screen: Option<BufferId> = None;
    let mut last_presented: Option<SubmissionId> = None;
    let mut resolved: Vec<SubmissionId> = Vec::new();
    // Whether the engine owes a release for the buffer.
    let mut held = [false; POOL as usize + 1];
    let fail = |msg: &str| -> ! { panic!("seed {seed}: {msg}") };

    for step in 0..200 {
        if rng.below(10) < 7 {
            let free = (1..=POOL).map(BufferId).find(|b| !held[b.0 as usize]);
            if let Some(buffer) = free {
                make_ready(&mut engine, buffer);
                let id = show(&mut engine, buffer)
                    .unwrap_or_else(|e| fail(&format!("step {step}: present {e:?}")));
                held[buffer.0 as usize] = true;
                open.push((id, buffer));
            }
        }
        // Jitter: 0..=3 blanks, 0 being a late one.
        for _ in 0..rng.below(4) {
            engine.backend_mut().vsync();
        }
        for event in drain(&mut engine) {
            match event {
                DisplayEvent::Presented { submission, .. } => {
                    if resolved.contains(&submission) {
                        fail(&format!("{submission:?} presented after it was resolved"));
                    }
                    if last_presented.is_some_and(|l| l >= submission) {
                        fail(&format!("{submission:?} presented out of order"));
                    }
                    let Some(pos) = open.iter().position(|(s, _)| *s == submission) else {
                        fail(&format!("{submission:?} presented but never submitted"));
                    };
                    let (_, buffer) = open.remove(pos);
                    last_presented = Some(submission);
                    resolved.push(submission);
                    on_screen = Some(buffer);
                    if engine.buffer_state(buffer) != Some(BufferState::Scanning) {
                        fail("presented buffer is not Scanning");
                    }
                }
                DisplayEvent::Dropped { submission, .. } => {
                    if resolved.contains(&submission) {
                        fail(&format!("{submission:?} dropped after it was resolved"));
                    }
                    if !open.iter().any(|(s, _)| *s == submission) {
                        fail(&format!("{submission:?} dropped but not open"));
                    }
                    resolved.push(submission);
                }
                DisplayEvent::Released { buffer } => {
                    if !held[buffer.0 as usize] {
                        fail(&format!("{buffer:?} released twice or never held"));
                    }
                    let still_open = open
                        .iter()
                        .any(|(s, b)| *b == buffer && !resolved.contains(s));
                    // The newly presented frame took the old one off screen
                    // before this release, so `on_screen` is the new one.
                    if still_open || on_screen == Some(buffer) {
                        fail(&format!("{buffer:?} released while still in use"));
                    }
                    held[buffer.0 as usize] = false;
                    open.retain(|(_, b)| *b != buffer);
                }
                other => fail(&format!("unexpected event {other:?}")),
            }
        }
        for id in 1..=POOL {
            let state = engine.buffer_state(BufferId(id)).unwrap();
            let in_use = matches!(state, BufferState::Submitted | BufferState::Scanning);
            if in_use != held[id as usize] {
                fail(&format!(
                    "step {step}: buffer {id} state {state:?}, held {}",
                    held[id as usize]
                ));
            }
        }
    }
}

/// (d) A latch for a submission that was already superseded: the engine
/// reports `UnexpectedLatch` from `poll_event`, queues no `Presented` for
/// it, and the frame that replaced it stays pending and latches normally.
#[test]
fn latch_for_superseded_submission_is_unexpected_and_changes_nothing() {
    let mut engine = engine(true, 2);
    let s1 = show(&mut engine, BufferId(1)).unwrap();
    let s2 = show(&mut engine, BufferId(2)).unwrap();
    assert_eq!(dropped(&drain(&mut engine)), vec![s1]);

    engine.backend_mut().inject_event(BackendEvent::Latched {
        output: OUT,
        submission: s1,
    });
    assert_eq!(
        engine.poll_event(),
        Err(Error::Present(PresentError::UnexpectedLatch {
            output: OUT,
            submission: s1
        }))
    );
    assert_eq!(engine.poll_event(), Ok(None));
    assert_eq!(
        engine.buffer_state(BufferId(2)),
        Some(BufferState::Submitted)
    );
    assert_eq!(engine.buffer_state(BufferId(1)), Some(BufferState::Ready));
    assert_eq!(engine.backend().pending(OUT), Some(s2));

    engine.backend_mut().vsync();
    assert_eq!(presented(&drain(&mut engine)), vec![s2]);
    assert_eq!(
        engine.buffer_state(BufferId(2)),
        Some(BufferState::Scanning)
    );
}
