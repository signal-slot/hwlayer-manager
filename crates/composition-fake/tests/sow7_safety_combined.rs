//! SoW §7 safety paragraph under combined failures, on the fake backend.
//!
//! HOST SIMULATION, NOT A HARDWARE RESULT. `am62p_safety.rs` checks one
//! failure at a time. This file combines them: a commit failure in the same
//! frame as a stalled producer, a producer that times out across a modeset
//! or a device reset, and long seeded runs mixing every failure.
//!
//! The engine has no notion of "safety layer"; a safety layer is a role of
//! the test. It is the layer in `SAFE` buffers, always present in the
//! frames the test sends. The invariant after every step: either the call
//! returned an error (the frame was rejected, scanout is unchanged and
//! no commit happened), or the frame is on screen / pending with the safety
//! buffer in it. The engine is never seen to report success for a frame
//! while the screen holds none of the safety buffers.

#![forbid(unsafe_code)]

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps,
    PlaneId, PlaneKind, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const PANEL: Size = Size::new(1024, 600);
const BAR: Size = Size::new(1024, 100);
const TIMEOUT: u64 = 200;

type Eng = Engine<FakeBackend>;

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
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
            scaling: None,
            plane_alpha: true,
            blend_modes: BlendMode::Premultiplied.mask() | BlendMode::Opaque.mask(),
            transforms: 0,
            zpos: Zpos::Range { min: 0, max: 1 },
            ..PlaneCaps::default()
        };
        p.formats
            .push(FormatModifier::linear(PixelFormat::ARGB8888))
            .unwrap();
        caps.planes.push(p).unwrap();
    }
    caps.replace_pending = true;
    caps
}

const APP: [BufferId; 2] = [BufferId(10), BufferId(11)];
const SAFE: [BufferId; 2] = [BufferId(110), BufferId(111)];
/// Registered but never finished: a producer that stalled mid-draw.
const HALF: BufferId = BufferId(900);

fn register(e: &mut Eng, id: BufferId, size: Size, finish: bool) {
    e.register_buffer(
        id,
        BufferInfo {
            size,
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    if finish {
        e.finish_write(id).unwrap();
    }
}

fn engine() -> Eng {
    let mut e = Engine::new(FakeBackend::new(caps()));
    e.set_latch_timeout(Some(TIMEOUT));
    for b in APP {
        register(&mut e, b, PANEL, true);
    }
    for b in SAFE {
        register(&mut e, b, BAR, true);
    }
    register(&mut e, HALF, PANEL, false);
    e
}

fn scene(app: Option<BufferId>, safety: BufferId) -> Vec<Layer> {
    let mut layers = Vec::new();
    if let Some(app) = app {
        let mut l = Layer::new(app, full(PANEL), full(PANEL), 0);
        l.blend = BlendMode::Opaque;
        layers.push(l);
    }
    let z = layers.len() as i32;
    let mut l = Layer::new(
        safety,
        full(BAR),
        Rect::new(0, 500, BAR.width, BAR.height),
        z,
    );
    l.blend = BlendMode::Opaque;
    layers.push(l);
    layers
}

fn full(s: Size) -> Rect {
    Rect::new(0, 0, s.width, s.height)
}

fn present(e: &mut Eng, app: Option<BufferId>, safety: BufferId) -> Result<SubmissionId, Error> {
    let layers = scene(app, safety);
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

fn presented(s: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission: s,
    }
}

fn dropped(s: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped {
        output: OUT,
        submission: s,
    }
}

fn on_screen(e: &Eng) -> Vec<BufferId> {
    e.backend()
        .scanout(OUT)
        .map(|p| p.iter().map(|s| s.buffer).collect())
        .unwrap_or_default()
}

fn safety_on_screen(e: &Eng) -> bool {
    on_screen(e).iter().any(|b| SAFE.contains(b))
}

/// Safety on screen with the first frame latched.
fn start() -> (Eng, SubmissionId) {
    let mut e = engine();
    let s = present(&mut e, Some(APP[0]), SAFE[0]).unwrap();
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e)[0], presented(s));
    assert!(safety_on_screen(&e));
    (e, s)
}

/// A non-safety producer stalls (its buffer is not finished) in the same
/// frame in which the atomic commit fails. Both are refused visibly, as
/// errors, and the screen keeps the safety layer.
#[test]
fn stalled_producer_and_commit_failure_in_one_frame() {
    let (mut e, _) = start();
    let before = on_screen(&e);
    let commits = e.backend().commit_count();
    e.backend_mut().fail_next_commits(1);

    // Frame with the stalled producer's buffer: refused before any commit,
    // so the armed commit failure is still waiting.
    let r = present(&mut e, Some(HALF), SAFE[1]);
    assert!(matches!(r, Err(Error::Present(_))), "{r:?}");
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(on_screen(&e), before);

    // The safety-only frame then meets the commit failure: rejected with an
    // error, nothing latched, nothing dropped silently.
    let r = present(&mut e, None, SAFE[1]);
    assert!(
        matches!(r, Err(Error::Backend(BackendError::Platform(_)))),
        "{r:?}"
    );
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(on_screen(&e), before);
    assert!(safety_on_screen(&e));
    assert!(drain(&mut e).is_empty(), "a rejected frame emits no event");
    assert_eq!(e.buffer_state(SAFE[1]), Some(BufferState::Ready));

    // Next frame works and the safety layer is presented.
    let s = present(&mut e, None, SAFE[1]).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(s)));
    assert_eq!(on_screen(&e), [SAFE[1]]);
}

/// The commit fails for a frame that carries both layers; the previous
/// frame, safety included, stays on screen; a retry with the same buffers
/// succeeds.
#[test]
fn commit_failure_of_a_full_frame_keeps_the_previous_safety_frame() {
    let (mut e, _) = start();
    let before = on_screen(&e);
    e.backend_mut().fail_next_commits(1);
    let r = present(&mut e, Some(APP[1]), SAFE[1]);
    assert!(
        matches!(r, Err(Error::Backend(BackendError::Platform(_)))),
        "{r:?}"
    );
    assert_eq!(on_screen(&e), before);
    assert_eq!(e.backend().pending(OUT), None);
    assert!(drain(&mut e).is_empty());
    let s = present(&mut e, Some(APP[1]), SAFE[1]).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(s)));
    assert!(on_screen(&e).contains(&SAFE[1]));
}

/// A frame is stuck (latch timeout) when the device is reset. The reset
/// drops it visibly, every present is refused while the device is gone, and
/// after restore the safety layer is presented again.
#[test]
fn timeout_then_device_reset_then_safety_returns() {
    let (mut e, _) = start();
    e.advance_time(1000);
    let stuck = present(&mut e, Some(APP[1]), SAFE[1]).unwrap();
    e.advance_time(1000 + TIMEOUT);
    let ev = drain(&mut e);
    assert!(
        ev.contains(&DisplayEvent::LatchTimeout {
            output: OUT,
            submission: stuck
        }),
        "{ev:?}"
    );

    e.backend_mut().lose_device();
    let ev = drain(&mut e);
    assert!(ev.contains(&DisplayEvent::DeviceLost), "{ev:?}");
    assert!(
        ev.contains(&dropped(stuck)),
        "the stuck frame is dropped visibly: {ev:?}"
    );

    // While lost: refused, never reported as success.
    let r = present(&mut e, None, SAFE[0]);
    assert!(r.is_err(), "{r:?}");
    assert!(on_screen(&e).is_empty());

    e.backend_mut().restore(caps());
    assert!(drain(&mut e).contains(&DisplayEvent::CapabilitiesChanged));
    for b in APP.iter().chain(SAFE.iter()) {
        assert_eq!(e.buffer_state(*b), Some(BufferState::Ready), "{b:?}");
    }
    let s = present(&mut e, None, SAFE[0]).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e).contains(&presented(s)));
    assert_eq!(on_screen(&e), [SAFE[0]]);
}

/// A frame times out and the outputs change (modeset) while it is pending.
/// Whatever the engine does with the stuck frame, it is visible: it is
/// either latched or dropped, never lost. A new safety frame latches.
#[test]
fn timeout_then_modeset_is_visible_and_safety_returns() {
    let (mut e, _) = start();
    e.advance_time(1000);
    let stuck = present(&mut e, Some(APP[1]), SAFE[1]).unwrap();
    e.advance_time(1000 + TIMEOUT);
    assert!(drain(&mut e).contains(&DisplayEvent::LatchTimeout {
        output: OUT,
        submission: stuck
    }));

    e.backend_mut().set_capabilities(caps());
    let ev = drain(&mut e);
    assert!(ev.contains(&DisplayEvent::CapabilitiesChanged), "{ev:?}");

    let s = present(&mut e, None, SAFE[0]).unwrap();
    e.backend_mut().vsync();
    let ev = drain(&mut e);
    assert!(ev.contains(&presented(s)), "{ev:?}");
    let stuck_events = ev
        .iter()
        .filter(|x| **x == dropped(stuck) || **x == presented(stuck))
        .count();
    assert!(stuck_events <= 1, "{ev:?}");
    assert!(safety_on_screen(&e));
    assert_eq!(e.backend().pending(OUT), None);
}

/// Many frames, seeded: commit failures, stalled producers, silent
/// vsyncs, timeouts and resets mixed. After every step the invariant holds
/// and the run ends with the safety layer on screen.
#[test]
fn seeded_repeated_failures_never_present_without_safety() {
    for seed in 1..=8u64 {
        let (mut e, _) = start();
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        let mut now = 0u64;
        let mut lost = false;
        let mut accepted = 0u32;
        let mut rejected = 0u32;
        for step in 0..400u32 {
            now += 50 + next() % 300;
            e.advance_time(now);
            let r = next() % 10;
            if r == 0 && !lost {
                e.backend_mut().lose_device();
                lost = true;
            } else if r < 3 && lost {
                e.backend_mut().restore(caps());
                lost = false;
            }
            if next() % 3 == 0 {
                e.backend_mut().fail_next_commits(1);
            }
            let app = match next() % 3 {
                0 => None,
                1 => Some(HALF),
                _ => Some(APP[(next() % 2) as usize]),
            };
            let safe = SAFE[(next() % 2) as usize];
            let screen_before = on_screen(&e);
            let commits = e.backend().commit_count();
            match present(&mut e, app, safe) {
                Ok(s) => {
                    accepted += 1;
                    assert!(!lost, "seed {seed} step {step}: success while lost");
                    assert_eq!(e.backend().commit_count(), commits + 1);
                    assert!(e.backend().pending(OUT) == Some(s) || safety_on_screen(&e));
                    assert!(app != Some(HALF), "half-drawn buffer accepted");
                }
                Err(_) => {
                    rejected += 1;
                    assert_eq!(e.backend().commit_count(), commits);
                    assert_eq!(on_screen(&e), screen_before, "seed {seed} step {step}");
                }
            }
            if next() % 4 != 0 {
                e.backend_mut().vsync();
            }
            for ev in drain(&mut e) {
                if let DisplayEvent::DeviceLost = ev {
                    assert!(on_screen(&e).is_empty());
                }
            }
            // Whenever something is on screen, it contains a safety buffer.
            if !on_screen(&e).is_empty() {
                assert!(safety_on_screen(&e), "seed {seed} step {step}");
            }
        }
        if lost {
            e.backend_mut().restore(caps());
            drain(&mut e);
        }
        e.backend_mut().vsync();
        drain(&mut e);
        // A commit failure armed by the last step may still be waiting; it
        // rejects one frame visibly, and the retry succeeds.
        let s = present(&mut e, None, SAFE[0])
            .or_else(|_| present(&mut e, None, SAFE[0]))
            .unwrap();
        e.backend_mut().vsync();
        assert!(drain(&mut e).contains(&presented(s)), "seed {seed}");
        assert_eq!(on_screen(&e), [SAFE[0]]);
        assert!(accepted > 0 && rejected > 0, "seed {seed} mixes outcomes");
    }
}
