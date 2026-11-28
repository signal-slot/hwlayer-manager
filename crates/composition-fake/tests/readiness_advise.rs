//! `advise` and readiness (docs/sync-fences.md §3.1).
//!
//! Readiness is a submit-time matter. `composition_core::advise` is a free
//! function of the frame, the capabilities and buffer metadata: it takes no
//! readiness input and `Engine` has no advise method, so the advice cannot
//! depend on a buffer's readiness. These host tests pin that down: the same
//! scenes get identical advice with buffers pending, signalled, failed, timed
//! out, and with no token at all. Nothing here reaches a kernel or hardware.

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, BufferState,
    Capabilities, ComposeTarget, Engine, FormatModifier, Frame, Layer, Modifier, OutputCaps,
    OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, ReadinessState, ReadyToken, Rect, Size,
    Verdict, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SIZE: Size = Size::new(640, 480);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);
const T: ReadyToken = ReadyToken(17);

/// Two planes: three layers do not fit, one or two do.
fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind) in [(1, PlaneKind::Primary), (2, PlaneKind::Overlay)] {
        let mut p = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: 1,
            zpos: Zpos::Range { min: 0, max: 1 },
            blend_modes: BlendMode::Opaque.mask(),
            ..PlaneCaps::default()
        };
        p.formats.push(FormatModifier::linear(XR24)).unwrap();
        caps.planes.push(p).unwrap();
    }
    caps
}

fn info() -> BufferInfo {
    BufferInfo {
        size: SIZE,
        format: XR24,
        modifier: Modifier::LINEAR,
    }
}

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        [A, B, C].contains(&buffer).then(info)
    }
}

fn options() -> AdviseOptions {
    AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    }
}

fn layers(buffers: &[BufferId]) -> Vec<Layer> {
    buffers
        .iter()
        .enumerate()
        .map(|(i, b)| Layer::new(*b, FULL, FULL, i as i32))
        .collect()
}

fn advice_for(caps: &Capabilities, buffers: &[BufferId], opts: &AdviseOptions) -> Advice {
    let layers = layers(buffers);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    advise(&frame, caps, &Buffers, opts, |_, _| Verdict::Accept).expect("advice")
}

#[derive(Clone, Copy, Debug)]
enum Case {
    NoToken,
    Pending,
    Signalled,
    Failed,
    TimedOut,
}

const CASES: [Case; 5] = [
    Case::NoToken,
    Case::Pending,
    Case::Signalled,
    Case::Failed,
    Case::TimedOut,
];

/// An engine whose buffer A is in the readiness state of `case`; B and C are
/// finished without a token. `waits` selects a backend that waits for tokens.
fn engine(case: Case, waits: bool) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps());
    backend.set_waits_for_readiness(waits);
    let mut engine = Engine::new(backend);
    engine.set_readiness_timeout(Some(5));
    engine.advance_time(0);
    for b in [A, B, C] {
        engine.register_buffer(b, info()).unwrap();
        engine.begin_write(b).unwrap();
    }
    engine.finish_write(B).unwrap();
    engine.finish_write(C).unwrap();
    match case {
        Case::NoToken => engine.finish_write(A).unwrap(),
        _ => engine.finish_write_pending(A, T).unwrap(),
    }
    match case {
        Case::NoToken | Case::Pending => {}
        Case::Signalled => assert_eq!(engine.readiness_signalled(T), 1),
        Case::Failed => assert_eq!(engine.readiness_failed(T).unwrap(), 1),
        Case::TimedOut => engine.advance_time(10),
    }
    engine
}

/// The readiness state each case must really be in, so a scenario that
/// silently stayed pending cannot pass for a failed one.
fn check_state(case: Case, engine: &Engine<FakeBackend>) {
    let state = engine.readiness(A);
    match case {
        Case::NoToken | Case::Signalled => assert_eq!(state, None, "{case:?}"),
        Case::Pending => assert_eq!(state, Some(ReadinessState::Pending(T))),
        Case::Failed => assert_eq!(state, Some(ReadinessState::Failed(T))),
        Case::TimedOut => assert_eq!(state, Some(ReadinessState::TimedOut(T))),
    }
}

#[test]
fn advice_is_identical_in_every_readiness_state() {
    // Fits (direct), and exceeds the two planes (composed run).
    let scenes: [&[BufferId]; 3] = [&[A], &[A, B], &[A, B, C]];
    let reference_caps = caps();
    for waits in [false, true] {
        for opts in [options(), AdviseOptions::default()] {
            for scene in scenes {
                let reference = advice_for(&reference_caps, scene, &opts);
                for case in CASES {
                    let engine = engine(case, waits);
                    check_state(case, &engine);
                    let advice = advice_for(engine.capabilities(), scene, &opts);
                    assert_eq!(advice, reference, "{case:?} waits={waits} {scene:?}");
                }
            }
        }
    }
}

#[test]
fn the_scenes_cover_a_direct_and_a_composed_answer() {
    let c = caps();
    assert!(advice_for(&c, &[A, B], &options()).is_direct());
    assert!(!advice_for(&c, &[A, B, C], &options()).is_direct());
}

#[test]
fn advising_does_not_change_readiness_or_buffer_state() {
    for case in CASES {
        let engine = engine(case, true);
        let readiness = engine.readiness(A);
        let states: Vec<_> = [A, B, C].iter().map(|b| engine.buffer_state(*b)).collect();
        let _ = advice_for(engine.capabilities(), &[A, B, C], &options());
        assert_eq!(engine.readiness(A), readiness, "{case:?}");
        let after: Vec<_> = [A, B, C].iter().map(|b| engine.buffer_state(*b)).collect();
        assert_eq!(after, states, "{case:?}");
        assert_eq!(states[1], Some(BufferState::Ready));
    }
}

#[test]
fn advice_follows_the_frame_and_not_the_token() {
    // The same advice is not an artefact of ignoring all input: a different
    // layer count changes it, in every readiness state.
    for case in CASES {
        let engine = engine(case, false);
        let direct = advice_for(engine.capabilities(), &[A, B], &options());
        let composed = advice_for(engine.capabilities(), &[A, B, C], &options());
        assert_ne!(direct, composed, "{case:?}");
    }
}
