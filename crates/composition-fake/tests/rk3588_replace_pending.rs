//! Engine-side model of `replace_pending == true` on the recorded NanoPC-T6
//! RK3588 (Rockchip VOP2) topology: commit B replaces a commit A that has not
//! latched yet.
//!
//! This is an ENGINE-SIDE MODEL, NOT a board result and no claim about
//! hardware. `FakeBackend` keeps one pending slot per output: B overwrites A
//! and the next `vsync()` produces one `Latched` event, which the engine
//! attributes to B. Whether VOP2 on the board accepts a second nonblocking
//! commit before the flip, and what events it delivers, is for the board
//! session (t6-commit-session). Every profile leaves `replace_pending` false,
//! so this is a what-if; the default path is in `rk3588_flip_latch.rs`.
//!
//! Topology as in that file (observed 2026-11-27, kernel
//! 6.18.55-current-rockchip64): Cluster primary 33 (AFBC), Esmart overlay 57
//! (linear), zpos 0..=7, no scaling.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect,
    Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const AFBC_1: Modifier = Modifier(0x800_0000_0000_0001);
const PRIMARY: u32 = 33;
const OVERLAY: u32 = 57;

fn plane(id: u32, kind: PlaneKind, format: FormatModifier) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        zpos: Zpos::Range { min: 0, max: 7 },
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        scaling: None,
        transforms: 0,
        ..PlaneCaps::default()
    };
    caps.formats.push(format).unwrap();
    caps
}

fn engine() -> Engine<FakeBackend> {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(plane(
            PRIMARY,
            PlaneKind::Primary,
            FormatModifier {
                format: PixelFormat::XRGB8888,
                modifier: AFBC_1,
            },
        ))
        .unwrap();
    caps.planes
        .push(plane(
            OVERLAY,
            PlaneKind::Overlay,
            FormatModifier::linear(PixelFormat::ARGB8888),
        ))
        .unwrap();
    // Not the profiles' value (every profile leaves it false): a what-if.
    caps.replace_pending = true;
    let mut engine = Engine::new(FakeBackend::new(caps));
    // Two sets of (primary, overlay) buffers: frame n uses set n % 2.
    for (id, format, modifier) in [
        (1, PixelFormat::XRGB8888, AFBC_1),
        (2, PixelFormat::ARGB8888, Modifier::LINEAR),
        (3, PixelFormat::XRGB8888, AFBC_1),
        (4, PixelFormat::ARGB8888, Modifier::LINEAR),
    ] {
        engine
            .register_buffer(
                BufferId(id),
                BufferInfo {
                    size: SCREEN,
                    format,
                    modifier,
                },
            )
            .unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

fn present(engine: &mut Engine<FakeBackend>, set: u32) -> Result<SubmissionId, Error> {
    let full = Rect::new(0, 0, 1920, 1080);
    let overlay = Rect::new(100, 100, 400, 300);
    let layers = [
        Layer::new(BufferId(set * 2 + 1), full, full, 0),
        Layer::new(BufferId(set * 2 + 2), overlay, overlay, 1),
    ];
    engine.present(&Frame {
        output: OUT,
        layers: &layers,
    })
}

/// Drains the engine's events.
fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut out = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        out.push(event);
    }
    out
}

fn released(buffers: &[u32]) -> Vec<DisplayEvent> {
    buffers
        .iter()
        .map(|b| DisplayEvent::Released {
            buffer: BufferId(*b),
        })
        .collect()
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

#[test]
fn b_replaces_a_before_the_event_a_is_dropped_and_one_event_latches_b() {
    let mut engine = engine();
    let a = present(&mut engine, 0).unwrap();
    let b = present(&mut engine, 1).expect("replace_pending accepts B");
    assert_ne!(a, b);
    // Two commits reached the backend; its one slot holds B.
    assert_eq!(engine.backend().commit_count(), 2);
    assert_eq!(engine.backend().pending(OUT), Some(b));
    // A is Dropped and its buffers Released; nothing is Latched yet.
    let mut expected = vec![DisplayEvent::Dropped {
        output: OUT,
        submission: a,
    }];
    expected.extend(released(&[1, 2]));
    assert_eq!(drain(&mut engine), expected);

    // A's flip event latches B: exactly one Presented, for B, none for A.
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(b)]);
    assert_eq!(engine.backend().pending(OUT), None);
    // A further event has nothing to latch.
    engine.backend_mut().vsync();
    assert!(drain(&mut engine).is_empty());
}

#[test]
fn a_chain_of_replacements_gives_one_latched_and_n_minus_one_dropped() {
    const N: usize = 5;
    let mut engine = engine();
    let ids: Vec<SubmissionId> = (0..N)
        .map(|n| present(&mut engine, (n % 2) as u32).unwrap())
        .collect();
    assert_eq!(engine.backend().commit_count(), N as u32);
    let events = drain(&mut engine);
    let dropped: Vec<SubmissionId> = events
        .iter()
        .filter_map(|e| match e {
            DisplayEvent::Dropped { submission, .. } => Some(*submission),
            _ => None,
        })
        .collect();
    assert_eq!(dropped, ids[..N - 1]);
    assert!(!events
        .iter()
        .any(|e| matches!(e, DisplayEvent::Presented { .. })));
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(ids[N - 1])]);
}

#[test]
fn an_event_during_b_commit_latches_a_and_b_replaces_nothing() {
    // vsync_in_next_commit: the flip lands while B is being committed, before
    // the backend stores B. A is Latched and B becomes the new pending:
    // nothing is Dropped.
    let mut engine = engine();
    let a = present(&mut engine, 0).unwrap();
    engine.backend_mut().vsync_in_next_commit();
    let b = present(&mut engine, 1).unwrap();
    assert_eq!(drain(&mut engine), [presented(a)]);
    assert_eq!(engine.backend().pending(OUT), Some(b));
    engine.backend_mut().vsync();
    // B latches; A is no longer on screen, so its buffers are Released.
    let mut expected = vec![presented(b)];
    expected.extend(released(&[1, 2]));
    assert_eq!(drain(&mut engine), expected);
    assert_eq!(engine.backend().commit_count(), 2);
}

#[test]
fn replacing_while_a_frame_is_on_screen_keeps_it_until_the_replacement_latches() {
    let mut engine = engine();
    let a = present(&mut engine, 0).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(drain(&mut engine), [presented(a)]);
    // C (set 0 again) replaces B (set 1) before the event. A is on screen.
    let b = present(&mut engine, 1).unwrap();
    let c = present(&mut engine, 0).unwrap();
    let mut expected = vec![DisplayEvent::Dropped {
        output: OUT,
        submission: b,
    }];
    expected.extend(released(&[3, 4]));
    assert_eq!(drain(&mut engine), expected);
    engine.backend_mut().vsync();
    // C shares A's buffers, so nothing of A's set is released.
    assert_eq!(drain(&mut engine), [presented(c)]);
}
