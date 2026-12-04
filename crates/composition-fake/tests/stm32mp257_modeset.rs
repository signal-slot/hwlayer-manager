//! Output mode change (A5-like) on the modelled STM32MP257F-DK (LTDC)
//! topology, on the fake backend (SoW §10, X-02).
//!
//! INFERRED MODEL, not a hardware result. The topology is typed in from
//! `docs/platform-capabilities.md` (STM32MP257 section) (planes 34 Primary, 42 and 49
//! Overlay, zpos 0..=2, one CRTC, LINEAR only, no scaling claimed) and the
//! helpers are copied from `topology_stm32mp257.rs` and
//! `stm32mp257_scenarios.rs`, not imported. Nothing here ran on the board;
//! it never counts toward M1, M2 or M3. It shows only how the shared advisor
//! and engine react to a changed output size on this model.
//!
//! The fake backend has no modeset API. The closest supported behaviour is
//! used: `set_capabilities` with the same output at another size
//! (1920x1080 to 1280x720 and back), which raises `CapabilitiesChanged`. No
//! EDID, link training or ADV7535 behaviour is modelled.

#![forbid(unsafe_code)]

use composition_core::{
    advise, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, BufferState,
    Capabilities, DisplayEvent, Engine, FormatModifier, Frame, Layer, Modifier, OutputCaps,
    OutputId, PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, Size, SubmissionId,
    Trace, TraceEvent, Verdict, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const FULL_HD: Size = Size::new(1920, 1080);
const HD: Size = Size::new(1280, 720);
const WIN: Size = Size::new(384, 540);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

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

/// The observed planes with the one CRTC running `size`.
fn caps_for(size: Size) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size,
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

#[derive(Default)]
struct Recorder {
    released: Vec<BufferId>,
}

impl Trace for Recorder {
    fn record(&mut self, _at: u64, event: TraceEvent<'_>) {
        if let TraceEvent::Released { buffer, .. } = event {
            self.released.push(buffer);
        }
    }
}

type Eng = Engine<FakeBackend, Recorder>;

fn engine() -> Eng {
    Engine::new(FakeBackend::new(caps_for(FULL_HD))).with_trace(Recorder::default())
}

fn info(size: Size, format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size,
        format,
        modifier: Modifier::LINEAR,
    }
}

fn register(e: &mut Eng, id: u32, size: Size, format: PixelFormat) -> BufferId {
    let id = BufferId(id);
    e.register_buffer(id, info(size, format)).unwrap();
    e.finish_write(id).unwrap();
    id
}

fn full(size: Size) -> Rect {
    Rect::new(0, 0, size.width, size.height)
}

fn layer(buffer: BufferId, size: Size, dst: Rect, z: i32) -> Layer {
    let mut l = Layer::new(buffer, full(size), dst, z);
    l.blend = BlendMode::Premultiplied;
    l
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn drain(e: &mut Eng) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        events.push(ev);
    }
    events
}

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

/// The advice for `layers` under the engine's current capabilities, as
/// `(plane, destination)` per layer, `None` for a hidden layer. Asserts that
/// nothing is composed: this scene must stay direct.
fn advised(e: &Eng, layers: &[Layer], bufs: &Buffers) -> Vec<Option<(u32, Rect)>> {
    let advice = advise(
        &frame(layers),
        e.capabilities(),
        bufs,
        &AdviseOptions::default(),
        |_, _| Verdict::Accept,
    )
    .unwrap();
    assert!(advice.is_direct(), "{advice:?}");
    advice
        .layers()
        .iter()
        .map(|l| match l.placement {
            Placement::Plane(a) => Some((a.plane.0, a.destination)),
            Placement::Hidden => None,
            Placement::Compose => unreachable!("direct advice"),
        })
        .collect()
}

fn inside(output: Size, r: Rect) -> bool {
    r.x >= 0
        && r.y >= 0
        && r.x as i64 + r.width as i64 <= output.width as i64
        && r.y as i64 + r.height as i64 <= output.height as i64
}

fn present_and_latch(e: &mut Eng, layers: &[Layer]) -> SubmissionId {
    let s = e.present(&frame(layers)).unwrap();
    e.backend_mut().vsync();
    drain(e);
    s
}

/// 1920x1080 to 1280x720 and back. The scene has a background, a window
/// that sticks out of the smaller output and a window that lies fully
/// outside it. Placement is advised again after each change, no layer is on
/// a plane outside the current mode, and the buffers of replaced frames are
/// released and can be unregistered.
#[test]
fn mode_change_down_and_back_readvises_clips_and_releases() {
    let mut e = engine();
    let big_a = register(&mut e, 1, FULL_HD, XR24);
    let edge = register(&mut e, 2, WIN, AR24);
    let far = register(&mut e, 3, WIN, AR24);
    let mut known = vec![
        (big_a, info(FULL_HD, XR24)),
        (edge, info(WIN, AR24)),
        (far, info(WIN, AR24)),
    ];
    // `edge` sticks out of 1280x720 by 104 px; `far` starts right of it.
    let edge_dst = Rect::new(1000, 100, 384, 540);
    let far_dst = Rect::new(1400, 100, 384, 540);

    let scene_a = [
        layer(big_a, FULL_HD, full(FULL_HD), 0),
        layer(edge, WIN, edge_dst, 1),
        layer(far, WIN, far_dst, 2),
    ];
    let before = advised(&e, &scene_a, &Buffers(known.clone()));
    assert_eq!(
        before,
        [
            Some((34, full(FULL_HD))),
            Some((42, edge_dst)),
            Some((49, far_dst)),
        ]
    );
    let s1 = present_and_latch(&mut e, &scene_a);
    assert_eq!(e.backend().scanout(OUT).unwrap().len(), 3);

    // ---- down to 1280x720
    e.backend_mut().set_capabilities(caps_for(HD));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.capabilities().outputs[0].size, HD);

    // The old background no longer fits; the planner re-advises the scene
    // for the new size.
    let big_b = register(&mut e, 4, HD, XR24);
    known.push((big_b, info(HD, XR24)));
    let scene_b = [
        layer(big_b, HD, full(HD), 0),
        layer(edge, WIN, edge_dst, 1),
        layer(far, WIN, far_dst, 2),
    ];
    let clipped = Rect::new(1000, 100, 280, 540);
    let down = advised(&e, &scene_b, &Buffers(known.clone()));
    assert_eq!(
        down,
        [Some((34, full(HD))), Some((42, clipped)), None],
        "background on 34, edge clipped on 42, far hidden"
    );
    assert_ne!(before, down, "placement was re-advised, not kept");
    for (placed, what) in down.iter().zip(["bg", "edge", "far"]) {
        if let Some((_, dst)) = placed {
            assert!(inside(HD, *dst), "{what} {dst:?} is outside {HD:?}");
        }
    }

    let s2 = present_and_latch(&mut e, &scene_b);
    assert!(s2 > s1);
    assert_eq!(
        e.backend().scanout(OUT).unwrap(),
        [
            PlaneState {
                plane: PlaneId(34),
                buffer: big_b,
                zpos: 0
            },
            PlaneState {
                plane: PlaneId(42),
                buffer: edge,
                zpos: 1
            },
        ],
        "the hidden layer holds no plane"
    );

    // The previous frame's full-HD background is released, and so can go.
    assert!(e.trace().released.contains(&big_a));
    assert_eq!(e.buffer_state(big_a), Some(BufferState::Ready));
    e.unregister_buffer(big_a).unwrap();
    assert_eq!(e.buffer_state(far), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(edge), Some(BufferState::Scanning));

    // ---- back to 1920x1080
    e.backend_mut().set_capabilities(caps_for(FULL_HD));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    let big_c = register(&mut e, 5, FULL_HD, XR24);
    known.push((big_c, info(FULL_HD, XR24)));
    let scene_c = [
        layer(big_c, FULL_HD, full(FULL_HD), 0),
        layer(edge, WIN, edge_dst, 1),
        layer(far, WIN, far_dst, 2),
    ];
    let up = advised(&e, &scene_c, &Buffers(known.clone()));
    assert_eq!(up, before, "back at 1920x1080 the first placement returns");
    let s3 = present_and_latch(&mut e, &scene_c);
    assert!(s3 > s2);
    assert_eq!(e.backend().scanout(OUT).unwrap().len(), 3);

    assert!(e.trace().released.contains(&big_b));
    assert_eq!(e.buffer_state(big_b), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(big_c), Some(BufferState::Scanning));
    e.unregister_buffer(big_b).unwrap();

    // No buffer was released twice across the whole sequence.
    let mut rel: Vec<u32> = e.trace().released.iter().map(|b| b.0).collect();
    let n = rel.len();
    rel.sort_unstable();
    rel.dedup();
    assert_eq!(rel.len(), n, "{:?}", e.trace().released);
}
