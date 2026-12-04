//! Buffer release order across page flips on the modelled STM32MP257F-DK
//! (LTDC) planes 34, 42 and 49, including an NV12 layer on plane 42.
//!
//! MODEL, NOT A HARDWARE RESULT. The topology helpers are copied from
//! `stm32mp257_formats.rs` (typed in from `docs/platform-capabilities.md` (STM32MP257 section)).
//! Nothing here ran on the board and nothing counts toward M1, M2 or M3. The
//! tests pin what the engine does today with the fake backend: a buffer that
//! a new frame replaces stays `Scanning` until that frame's flip is latched,
//! and only then is it released; buffers of a layer dropped from the scene
//! are released after the next completed flip. The lease-loss case is covered
//! by `stm32mp257_recovery_a6.rs` and is not repeated.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SIZE: Size = Size::new(1920, 1080);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;
const NV12: PixelFormat = PixelFormat::NV12;

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn plane(id: u32, kind: PlaneKind, extra: &[&[u8; 4]]) -> PlaneCaps {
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
    for code in RGB_FORMATS.iter().copied().chain(extra.iter().copied()) {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut yuv42 = PACKED_YUV.to_vec();
    yuv42.extend_from_slice(&PLANAR_YUV);
    for p in [
        plane(34, PlaneKind::Primary, &PACKED_YUV),
        plane(42, PlaneKind::Overlay, &yuv42),
        plane(49, PlaneKind::Overlay, &[]),
    ] {
        caps.planes.push(p).unwrap();
    }
    caps
}

type Eng = Engine<FakeBackend>;

fn engine() -> Eng {
    Engine::new(FakeBackend::new(caps()))
}

fn register(engine: &mut Eng, id: u32, format: PixelFormat) -> BufferId {
    let id = BufferId(id);
    engine
        .register_buffer(
            id,
            BufferInfo {
                size: SIZE,
                format,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
    engine.finish_write(id).unwrap();
    id
}

fn layer(buffer: BufferId, z: i32) -> Layer {
    let full = Rect::new(0, 0, SIZE.width, SIZE.height);
    let mut l = Layer::new(buffer, full, full, z);
    l.blend = BlendMode::Premultiplied;
    l
}

fn present(engine: &mut Eng, layers: &[Layer]) -> SubmissionId {
    engine
        .present(&Frame {
            output: OUT,
            layers,
        })
        .unwrap()
}

fn drain(engine: &mut Eng) -> Vec<DisplayEvent> {
    let mut out = Vec::new();
    while let Some(e) = engine.poll_event().unwrap() {
        out.push(e);
    }
    out
}

fn released(events: &[DisplayEvent]) -> Vec<BufferId> {
    let mut v: Vec<BufferId> = events
        .iter()
        .filter_map(|e| match e {
            DisplayEvent::Released { buffer } => Some(*buffer),
            _ => None,
        })
        .collect();
    v.sort_by_key(|b| b.0);
    v
}

fn state(engine: &Eng, b: BufferId) -> BufferState {
    engine.buffer_state(b).unwrap()
}

/// Buffers: XR24 bottom (34), NV12 middle (42), AR24 top (49).
fn scene(e: &mut Eng) -> (BufferId, BufferId, BufferId) {
    (
        register(e, 1, XR24),
        register(e, 2, NV12),
        register(e, 3, AR24),
    )
}

/// Present the three-layer scene and complete its flip.
fn shown() -> (Eng, BufferId, BufferId, BufferId) {
    let mut e = engine();
    let (a, n, t) = scene(&mut e);
    present(&mut e, &[layer(a, 0), layer(n, 1), layer(t, 2)]);
    e.backend_mut().vsync();
    drain(&mut e);
    (e, a, n, t)
}

/// The first frame releases nothing; its buffers go Submitted, then Scanning.
#[test]
fn first_flip_releases_nothing() {
    let mut e = engine();
    let (a, n, t) = scene(&mut e);
    let s = present(&mut e, &[layer(a, 0), layer(n, 1), layer(t, 2)]);
    for b in [a, n, t] {
        assert_eq!(state(&e, b), BufferState::Submitted);
    }
    assert!(drain(&mut e).is_empty());
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [DisplayEvent::Presented {
            output: OUT,
            submission: s
        }]
    );
    for b in [a, n, t] {
        assert_eq!(state(&e, b), BufferState::Scanning);
    }
}

/// Replacing the NV12 buffer on plane 42: the old one stays Scanning (not
/// released) until the replacing flip completes; Presented precedes Released;
/// unreplaced buffers are untouched.
#[test]
fn replaced_nv12_buffer_released_only_after_its_flip() {
    let (mut e, a, n, t) = shown();
    let n2 = register(&mut e, 4, NV12);
    let s2 = present(&mut e, &[layer(a, 0), layer(n2, 1), layer(t, 2)]);
    assert_eq!(state(&e, n), BufferState::Scanning);
    assert_eq!(state(&e, n2), BufferState::Submitted);
    assert!(drain(&mut e).is_empty());
    assert!(e.backend().pending(OUT).is_some());

    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: s2
            },
            DisplayEvent::Released { buffer: n },
        ]
    );
    assert_eq!(state(&e, n), BufferState::Ready);
    assert_eq!(state(&e, n2), BufferState::Scanning);
    assert_eq!(state(&e, a), BufferState::Scanning);
    assert_eq!(state(&e, t), BufferState::Scanning);
    // Further flips with nothing new release nothing.
    e.backend_mut().vsync();
    assert!(drain(&mut e).is_empty());
}

/// Replacing buffers on all three planes in one frame: the one flip releases
/// all three old buffers, none before it.
#[test]
fn all_three_replaced_are_released_by_the_one_flip() {
    let (mut e, a, n, t) = shown();
    let a2 = register(&mut e, 5, XR24);
    let n2 = register(&mut e, 6, NV12);
    let t2 = register(&mut e, 7, AR24);
    present(&mut e, &[layer(a2, 0), layer(n2, 1), layer(t2, 2)]);
    assert!(drain(&mut e).is_empty());
    for b in [a, n, t] {
        assert_eq!(state(&e, b), BufferState::Scanning);
    }
    e.backend_mut().vsync();
    let ev = drain(&mut e);
    assert!(matches!(ev[0], DisplayEvent::Presented { .. }), "{ev:?}");
    assert_eq!(released(&ev), [a, n, t]);
    for b in [a, n, t] {
        assert_eq!(state(&e, b), BufferState::Ready);
    }
    for b in [a2, n2, t2] {
        assert_eq!(state(&e, b), BufferState::Scanning);
    }
}

/// A layer removed from the scene (NV12 on plane 42): its buffer is held
/// until the next completed flip, then released.
#[test]
fn removed_layer_buffer_released_after_next_flip() {
    let (mut e, a, n, t) = shown();
    let s2 = present(&mut e, &[layer(a, 0), layer(t, 1)]);
    assert_eq!(state(&e, n), BufferState::Scanning);
    assert!(drain(&mut e).is_empty());
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: s2
            },
            DisplayEvent::Released { buffer: n },
        ]
    );
    assert_eq!(state(&e, n), BufferState::Ready);
    assert_eq!(state(&e, a), BufferState::Scanning);
    assert_eq!(state(&e, t), BufferState::Scanning);
}

/// Removing two layers releases both on the same flip.
#[test]
fn removing_several_layers_releases_all_on_one_flip() {
    let (mut e, a, n, t) = shown();
    present(&mut e, &[layer(a, 0)]);
    assert!(drain(&mut e).is_empty());
    e.backend_mut().vsync();
    let ev = drain(&mut e);
    assert_eq!(released(&ev), [n, t]);
    assert_eq!(state(&e, a), BufferState::Scanning);
}

/// A released buffer can be shown again, and is not released by that flip.
#[test]
fn released_buffer_can_be_shown_again() {
    let (mut e, a, n, t) = shown();
    present(&mut e, &[layer(a, 0), layer(t, 1)]);
    e.backend_mut().vsync();
    drain(&mut e);
    assert_eq!(state(&e, n), BufferState::Ready);
    present(&mut e, &[layer(a, 0), layer(n, 1), layer(t, 2)]);
    e.backend_mut().vsync();
    let ev = drain(&mut e);
    assert!(released(&ev).is_empty(), "{ev:?}");
    assert_eq!(state(&e, n), BufferState::Scanning);
}

/// Without a vsync nothing is released, however often the engine is polled.
#[test]
fn no_release_without_a_flip() {
    let (mut e, a, n, t) = shown();
    present(&mut e, &[layer(a, 0)]);
    for _ in 0..5 {
        assert!(drain(&mut e).is_empty());
    }
    for b in [n, t] {
        assert_eq!(state(&e, b), BufferState::Scanning);
    }
}
