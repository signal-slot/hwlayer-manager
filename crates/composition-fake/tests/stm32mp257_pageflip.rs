//! Commit pacing while a flip is pending, on the modelled STM32MP257F-DK
//! (LTDC) planes 34, 42 and 49.
//!
//! MODEL, NOT A HARDWARE RESULT. The topology is typed in from
//! `docs/platform-capabilities.md` (STM32MP257 section) (same shape as
//! `stm32mp257_formats.rs`). Nothing here ran on the board, nothing counts
//! toward M1, M2 or M3, and no timing is claimed: the fake's `vsync()` is a
//! manual flip event, not a clock.
//!
//! Pinned, using only the existing API and the fake's existing behaviour:
//!
//! * `replace_pending` false: a frame submitted while a flip is pending is
//!   refused with `PresentError::Busy`, nothing is queued, and the retry goes
//!   through once the flip event has arrived;
//! * `replace_pending` true: the new frame replaces the pending one, the
//!   replaced submission is reported `Dropped` and never `Presented`;
//! * one frame per flip event presents every frame, in order.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayBackend, DisplayEvent,
    Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SIZE: Size = Size::new(1920, 1080);
const FORMATS: [&[u8; 4]; 2] = [b"AR24", b"XR24"];

fn plane(id: u32, kind: PlaneKind) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        scaling: None,
        plane_alpha: true,
        blend_modes: BlendMode::Premultiplied.mask(),
        transforms: 0,
        zpos: Zpos::Range { min: 0, max: 2 },
        ..PlaneCaps::default()
    };
    for code in FORMATS {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities {
        replace_pending,
        ..Capabilities::default()
    };
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in [
        plane(34, PlaneKind::Primary),
        plane(42, PlaneKind::Overlay),
        plane(49, PlaneKind::Overlay),
    ] {
        caps.planes.push(p).unwrap();
    }
    caps
}

type Eng = Engine<FakeBackend>;

/// Registers three ready buffers: ids `base`, `base + 1`, `base + 2`.
fn register_set(engine: &mut Eng, base: u32) -> [BufferId; 3] {
    let ids = [BufferId(base), BufferId(base + 1), BufferId(base + 2)];
    for id in ids {
        engine
            .register_buffer(
                id,
                BufferInfo {
                    size: SIZE,
                    format: PixelFormat::XRGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(id).unwrap();
    }
    ids
}

fn layers(set: [BufferId; 3]) -> [Layer; 3] {
    let full = Rect::new(0, 0, SIZE.width, SIZE.height);
    let mut out = [0usize, 1, 2].map(|i| {
        let mut l = Layer::new(set[i], full, full, i as i32);
        l.blend = BlendMode::Premultiplied;
        l
    });
    out[0].blend = BlendMode::Opaque;
    out
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn drain<B: DisplayBackend>(engine: &mut Engine<B>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn is_presented(events: &[DisplayEvent], s: SubmissionId) -> bool {
    events
        .iter()
        .any(|e| matches!(e, DisplayEvent::Presented { submission, .. } if *submission == s))
}

fn is_dropped(events: &[DisplayEvent], s: SubmissionId) -> bool {
    events
        .iter()
        .any(|e| matches!(e, DisplayEvent::Dropped { submission, .. } if *submission == s))
}

#[test]
fn busy_when_replace_is_not_allowed_then_retry_after_the_flip() {
    let mut engine = Engine::new(FakeBackend::new(caps(false)));
    let (sa, sb) = (register_set(&mut engine, 10), register_set(&mut engine, 20));
    let (la, lb) = (layers(sa), layers(sb));

    let first = engine.present(&frame(&la)).unwrap();
    assert_eq!(engine.backend().commit_count(), 1);

    // Submitted while the flip is pending: refused, not queued.
    assert_eq!(
        engine.present(&frame(&lb)),
        Err(Error::Present(PresentError::Busy(OUT)))
    );
    assert_eq!(engine.backend().commit_count(), 1);
    assert_eq!(engine.backend().pending(OUT), Some(first));
    for b in sb {
        assert_eq!(engine.buffer_state(b), Some(BufferState::Ready));
    }
    assert!(drain(&mut engine).is_empty());

    // The flip event arrives: the first frame is reported.
    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert!(is_presented(&events, first), "{events:?}");
    assert_eq!(engine.backend().pending(OUT), None);

    // The retry now goes through and is pending until its own flip.
    let second = engine.present(&frame(&lb)).unwrap();
    assert_ne!(first, second);
    assert_eq!(engine.backend().commit_count(), 2);
    assert!(drain(&mut engine).is_empty());
    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert!(is_presented(&events, second), "{events:?}");
    // The first frame's buffers are released by the second flip.
    for b in sa {
        assert!(
            events
                .iter()
                .any(|e| matches!(e, DisplayEvent::Released { buffer } if *buffer == b)),
            "{b:?} not released: {events:?}"
        );
    }
}

#[test]
fn replace_when_allowed_drops_the_pending_frame() {
    let mut engine = Engine::new(FakeBackend::new(caps(true)));
    let (sa, sb) = (register_set(&mut engine, 10), register_set(&mut engine, 20));
    let (la, lb) = (layers(sa), layers(sb));

    let first = engine.present(&frame(&la)).unwrap();
    let second = engine.present(&frame(&lb)).unwrap();
    assert_ne!(first, second);
    assert_eq!(engine.backend().pending(OUT), Some(second));

    let events = drain(&mut engine);
    assert!(is_dropped(&events, first), "{events:?}");
    assert!(!is_presented(&events, first), "{events:?}");

    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert!(is_presented(&events, second), "{events:?}");
    assert!(!is_presented(&events, first), "{events:?}");
    assert_eq!(engine.buffer_state(sb[0]), Some(BufferState::Scanning));

    // The next commit after that flip is accepted again.
    let third = engine.present(&frame(&la)).unwrap();
    assert_ne!(second, third);
}

#[test]
fn one_frame_per_flip_presents_every_frame_in_order() {
    let mut engine = Engine::new(FakeBackend::new(caps(false)));
    let sets = [
        register_set(&mut engine, 10),
        register_set(&mut engine, 20),
        register_set(&mut engine, 30),
    ];
    let mut submitted = Vec::new();
    let mut presented = Vec::new();
    for round in 0..6 {
        let l = layers(sets[round % 3]);
        submitted.push(engine.present(&frame(&l)).unwrap());
        // A second attempt in the same flip interval is always refused.
        assert_eq!(
            engine.present(&frame(&l)),
            Err(Error::Present(PresentError::Busy(OUT)))
        );
        engine.backend_mut().vsync();
        for e in drain(&mut engine) {
            if let DisplayEvent::Presented { submission, .. } = e {
                presented.push(submission);
            }
        }
    }
    assert_eq!(presented, submitted);
    assert_eq!(engine.backend().commit_count(), 6);
}
