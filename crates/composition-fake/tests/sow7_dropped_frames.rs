//! SoW §7.4: dropped or overwritten pending frames are observable; a
//! submission is never implied to reach the screen.
//!
//! Recorded as found: with `replace_pending` a later submit replaces the
//! pending one, which is reported as `Dropped` (its submission id) followed by
//! `Released` for its buffers. Without it the later submit is refused with a
//! `Busy` error and the pending one is untouched. Latch-timeout and
//! failed-readiness drops are covered in `sow7_missing_latch.rs` and
//! `sow7_stale_producer.rs`.

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps,
    PlaneId, PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 64, 64);

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(64, 64),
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
        let buffer = BufferId(id);
        engine
            .register_buffer(
                buffer,
                BufferInfo {
                    size: Size::new(64, 64),
                    format: PixelFormat::ARGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn present(engine: &mut Engine<FakeBackend>, buffer: BufferId) -> Result<SubmissionId, Error> {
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

fn is_busy(error: &Error) -> bool {
    matches!(
        error,
        Error::Present(PresentError::Busy(OUT)) | Error::Backend(BackendError::Busy)
    )
}

#[test]
fn n_submissions_before_one_latch_drop_n_minus_one() {
    const N: u32 = 5;
    let mut engine = engine(true, N);
    let ids: Vec<SubmissionId> = (1..=N)
        .map(|b| present(&mut engine, BufferId(b)).unwrap())
        .collect();
    engine.backend_mut().vsync();
    let events = drain(&mut engine);

    let dropped: Vec<SubmissionId> = events
        .iter()
        .filter_map(|e| match e {
            DisplayEvent::Dropped { submission, .. } => Some(*submission),
            _ => None,
        })
        .collect();
    let presented: Vec<SubmissionId> = events
        .iter()
        .filter_map(|e| match e {
            DisplayEvent::Presented { submission, .. } => Some(*submission),
            _ => None,
        })
        .collect();
    // Exactly the first N-1 are dropped, in order; only the last is shown.
    assert_eq!(dropped, ids[..ids.len() - 1]);
    assert_eq!(presented, [ids[ids.len() - 1]]);

    // Every buffer of a dropped frame is released; the shown one is not.
    for b in 1..N {
        assert!(
            events.contains(&DisplayEvent::Released {
                buffer: BufferId(b)
            }),
            "buffer {b} of a dropped frame must be released"
        );
        assert_eq!(engine.buffer_state(BufferId(b)), Some(BufferState::Ready));
    }
    assert!(!events.contains(&DisplayEvent::Released {
        buffer: BufferId(N)
    }));
    assert_eq!(
        engine.buffer_state(BufferId(N)),
        Some(BufferState::Scanning)
    );
}

#[test]
fn dropped_event_names_the_frame_that_was_replaced() {
    let mut engine = engine(true, 2);
    let first = present(&mut engine, BufferId(1)).unwrap();
    let second = present(&mut engine, BufferId(2)).unwrap();
    assert_ne!(first, second);
    // Observable right at the replacing submit, before any latch.
    assert_eq!(
        drain(&mut engine),
        [
            DisplayEvent::Dropped {
                output: OUT,
                submission: first
            },
            DisplayEvent::Released {
                buffer: BufferId(1)
            },
        ]
    );
    assert_eq!(engine.backend().pending(OUT), Some(second));
}

#[test]
fn refused_submit_is_reported_and_leaves_the_pending_frame_alone() {
    let mut engine = engine(false, 2);
    let first = present(&mut engine, BufferId(1)).unwrap();
    let refused = present(&mut engine, BufferId(2)).unwrap_err();
    assert!(is_busy(&refused), "found: {refused:?}");

    // Nothing was dropped or presented silently.
    assert!(drain(&mut engine).is_empty());
    assert_eq!(engine.backend().pending(OUT), Some(first));
    assert_eq!(
        engine.buffer_state(BufferId(1)),
        Some(BufferState::Submitted)
    );
    assert_eq!(engine.buffer_state(BufferId(2)), Some(BufferState::Ready));

    // The first still reaches the screen; the caller may then retry.
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [DisplayEvent::Presented {
            output: OUT,
            submission: first
        }]
    );
    present(&mut engine, BufferId(2)).unwrap();
}

/// Every accepted submission ends up exactly once as presented, dropped, or
/// still pending; every refused one is returned as an error.
fn accounting(replace_pending: bool, seed: u64) {
    const POOL: u32 = 4;
    let mut engine = engine(replace_pending, POOL);
    let mut state = seed;
    let mut next = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as u32
    };
    let (mut submitted, mut accepted, mut refused) = (0u32, 0u32, 0u32);
    let (mut presented, mut dropped) = (0u32, 0u32);
    let mut seen: Vec<SubmissionId> = Vec::new();

    for _ in 0..400 {
        if next() % 3 == 0 {
            engine.backend_mut().vsync();
        } else {
            // Only a buffer the client may legally reuse is submitted, so
            // every refusal is a pending-commit refusal.
            let buffer = BufferId(1 + next() % POOL);
            if engine.buffer_state(buffer) == Some(BufferState::Ready) {
                submitted += 1;
                match present(&mut engine, buffer) {
                    Ok(_) => accepted += 1,
                    Err(e) => {
                        assert!(is_busy(&e), "unexpected refusal {e:?}");
                        refused += 1;
                    }
                }
            }
        }
        for event in drain(&mut engine) {
            match event {
                DisplayEvent::Presented { submission, .. } => {
                    presented += 1;
                    assert!(!seen.contains(&submission), "double fate {submission:?}");
                    seen.push(submission);
                }
                DisplayEvent::Dropped { submission, .. } => {
                    dropped += 1;
                    assert!(!seen.contains(&submission), "double fate {submission:?}");
                    seen.push(submission);
                }
                _ => {}
            }
        }
    }
    let pending = u32::from(engine.backend().pending(OUT).is_some());
    assert!(submitted > 20, "sequence too tame: {submitted}");
    assert_eq!(accepted + refused, submitted);
    assert_eq!(submitted, presented + dropped + refused + pending);
    if replace_pending {
        assert_eq!(refused, 0);
    } else {
        assert_eq!(dropped, 0);
    }
}

#[test]
fn seeded_sequences_account_for_every_submission() {
    for seed in [1, 7, 42, 1234, 0xdead_beef] {
        accounting(true, seed);
        accounting(false, seed);
    }
}
