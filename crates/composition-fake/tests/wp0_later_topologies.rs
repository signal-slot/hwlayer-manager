//! The three SoW WP0 "Later" scenes planned on the recorded BCM2712
//! (Raspberry Pi 5, VC4/HVS "vc6") topology with the engine and the fake
//! backend: video under a UI, a priority layer over an application, and a
//! producer that stops.
//!
//! This is a MODEL of the observed topology (`docs/platform-capabilities.md` (BCM2712 section),
//! observed 2026-11-28, kernel 6.18.50+rpt-rpi-2712), not a hardware result:
//! the fake backend has no scanout or driver, and says nothing about whether
//! the kernel accepts NV12 on these planes.
//!
//! The repository has no recorded i.MX95 plane fixture (only the
//! `DriverProfile::Imx95Dpu` profile with no recorded plane list), so only
//! BCM2712 is modelled. The core has no "priority" flag: a priority layer is
//! an ordinary layer the application keeps in every frame, and a frame that
//! cannot keep it is refused whole (`PlanError::NoPlane`).

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const W: u32 = 1920;
const H: u32 = 1080;
const PRIMARY: PlaneId = PlaneId(83);
const FULL: Rect = Rect::new(0, 0, W, H);

fn overlay_id(n: u32) -> PlaneId {
    PlaneId(107 + 11 * n)
}

const FORMATS: [&[u8; 4]; 12] = [
    b"XR24", b"AR24", b"AB24", b"XB24", b"RG16", b"RG24", b"YU12", b"YV12", b"NV12", b"NV21",
    b"NV16", b"NV61",
];

fn rgb_only() -> Vec<&'static [u8; 4]> {
    FORMATS.iter().copied().filter(|f| f[0] != b'N').collect()
}

fn plane(id: PlaneId, kind: PlaneKind, zpos: Zpos, formats: &[&[u8; 4]]) -> PlaneCaps {
    let mut plane = PlaneCaps {
        id,
        kind,
        outputs: 1,
        zpos,
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask()
            | BlendMode::Premultiplied.mask()
            | BlendMode::Coverage.mask(),
        ..PlaneCaps::default()
    };
    for code in formats {
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    plane
}

fn overlay(n: u32, formats: &[&[u8; 4]]) -> PlaneCaps {
    plane(
        overlay_id(n),
        PlaneKind::Overlay,
        Zpos::Range { min: 1, max: 17 },
        formats,
    )
}

/// `planes` as one output of 1920x1080.
fn caps_of(planes: impl IntoIterator<Item = PlaneCaps>) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        caps.planes.push(p).unwrap();
    }
    caps
}

/// Primary 83 (zpos fixed 0) plus `overlays` shared overlays (zpos 1..=17),
/// every plane listing `formats`.
fn model(overlays: u32, formats: &[&[u8; 4]]) -> Capabilities {
    caps_of(
        std::iter::once(plane(PRIMARY, PlaneKind::Primary, Zpos::Fixed(0), formats))
            .chain((0..overlays).map(|n| overlay(n, formats))),
    )
}

fn register(
    engine: &mut Engine<FakeBackend>,
    id: u32,
    size: Size,
    format: PixelFormat,
) -> BufferId {
    let buffer = BufferId(id);
    engine
        .register_buffer(
            buffer,
            BufferInfo {
                size,
                format,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
    engine.finish_write(buffer).unwrap();
    buffer
}

fn present(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<SubmissionId, Error> {
    engine.present(&Frame {
        output: OUT,
        layers,
    })
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn released(events: Vec<DisplayEvent>) -> Vec<BufferId> {
    events
        .into_iter()
        .filter_map(|ev| match ev {
            DisplayEvent::Released { buffer } => Some(buffer),
            _ => None,
        })
        .collect()
}

fn premul(mut layer: Layer) -> Layer {
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn nv12() -> PixelFormat {
    PixelFormat::fourcc(b"NV12")
}

// ---- (1) video + UI ----

#[test]
fn nv12_full_screen_under_an_argb_ui_lands_on_the_primary_and_ui_on_an_overlay() {
    let mut e = Engine::new(FakeBackend::new(model(15, &FORMATS)));
    let video = register(&mut e, 1, Size::new(W, H), nv12());
    let ui_dst = Rect::new(W as i32 / 4, H as i32 / 4, W / 2, H / 2);
    let ui_src = Rect::new(0, 0, W / 2, H / 2);
    let ui = register(&mut e, 2, Size::new(W / 2, H / 2), PixelFormat::ARGB8888);
    let layers = [
        Layer::new(video, FULL, FULL, 0),
        premul(Layer::new(ui, ui_src, ui_dst, 1)),
    ];
    let plan = e
        .validate(&Frame {
            output: OUT,
            layers: &layers,
        })
        .unwrap();
    let a = plan.assignments();
    assert_eq!(a.len(), 2);
    assert_eq!((a[0].plane, a[0].zpos, a[0].layer), (PRIMARY, 0, 0));
    assert_eq!((a[1].plane, a[1].layer), (overlay_id(0), 1));
    assert_eq!(a[1].destination, ui_dst);
    assert!(a[1].zpos > a[0].zpos);

    let s = present(&mut e, &layers).unwrap();
    e.backend_mut().vsync();
    assert!(drain(&mut e)
        .iter()
        .any(|ev| matches!(ev, DisplayEvent::Presented { submission, .. } if *submission == s)));
}

#[test]
fn nv12_without_a_yuv_plane_is_reported_not_degraded() {
    let mut e = Engine::new(FakeBackend::new(model(15, &rgb_only())));
    let video = register(&mut e, 1, Size::new(W, H), nv12());
    let commits = e.backend().commit_count();
    match present(&mut e, &[Layer::new(video, FULL, FULL, 0)]) {
        Err(Error::Plan(PlanError::NoPlane { layer, reasons })) => {
            assert_eq!(layer, 0);
            assert!(!reasons.is_empty());
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
    assert_eq!(e.backend().commit_count(), commits);
}

#[test]
fn nv12_goes_to_an_overlay_when_only_overlays_take_yuv() {
    // The primary is RGB only, overlays list NV12.
    let caps = caps_of(
        std::iter::once(plane(
            PRIMARY,
            PlaneKind::Primary,
            Zpos::Fixed(0),
            &rgb_only(),
        ))
        .chain((0..15).map(|n| overlay(n, &FORMATS))),
    );
    let mut e = Engine::new(FakeBackend::new(caps));
    let video = register(&mut e, 1, Size::new(W, H), nv12());
    let ui = register(&mut e, 2, Size::new(W / 2, H / 2), PixelFormat::ARGB8888);
    let layers = [
        Layer::new(video, FULL, FULL, 0),
        premul(Layer::new(
            ui,
            Rect::new(0, 0, W / 2, H / 2),
            Rect::new(480, 270, W / 2, H / 2),
            1,
        )),
    ];
    // Gap worth knowing: the planner does not insist that the lowest layer
    // takes the fixed-zpos primary. The video goes to an NV12 overlay and the
    // primary stays unused, so the frame is placed, not refused.
    let plan = e
        .validate(&Frame {
            output: OUT,
            layers: &layers,
        })
        .unwrap();
    let a = plan.assignments();
    assert_eq!(a.len(), 2);
    assert!(a.iter().all(|x| x.plane != PRIMARY));
    assert_eq!((a[0].layer, a[0].plane), (0, overlay_id(0)));
    assert!(a[1].zpos > a[0].zpos);
}

// ---- (2) priority layer over application layers ----

fn priority_band(buffer: BufferId) -> Layer {
    let band = Rect::new(0, 0, W, H / 8);
    premul(Layer::new(buffer, band, band, 9))
}

#[test]
fn the_priority_band_keeps_its_plane_while_the_application_layer_moves() {
    let mut e = Engine::new(FakeBackend::new(model(15, &FORMATS)));
    let app = register(&mut e, 1, Size::new(W, H), PixelFormat::XRGB8888);
    let band = register(&mut e, 2, Size::new(W, H / 8), PixelFormat::ARGB8888);
    let mover = register(&mut e, 3, Size::new(W / 4, H / 4), PixelFormat::ARGB8888);

    let mut band_planes = Vec::new();
    let mut app_planes = Vec::new();
    for n in 0..30u32 {
        let dst = Rect::new((n * 40) as i32, (n * 20) as i32, W / 4, H / 4);
        let layers = [
            Layer::new(app, FULL, FULL, 0),
            premul(Layer::new(mover, Rect::new(0, 0, W / 4, H / 4), dst, 1)),
            priority_band(band),
        ];
        let plan = e
            .validate(&Frame {
                output: OUT,
                layers: &layers,
            })
            .unwrap();
        let of = |layer: usize| {
            *plan
                .assignments()
                .iter()
                .find(|a| a.layer == layer)
                .unwrap()
        };
        band_planes.push(of(2).plane);
        app_planes.push(of(0).plane);
        assert!(of(2).zpos > of(1).zpos && of(1).zpos > of(0).zpos);
        assert_eq!(of(1).destination, dst);
        present(&mut e, &layers).unwrap();
        e.backend_mut().vsync();
        drain(&mut e);
    }
    assert!(band_planes.iter().all(|p| *p == band_planes[0]));
    assert!(app_planes.iter().all(|p| *p == PRIMARY));
    assert_ne!(band_planes[0], PRIMARY);
}

#[test]
fn a_frame_with_more_layers_than_planes_is_refused_and_the_old_frame_stays() {
    // Primary + 2 overlays = 3 planes.
    let mut e = Engine::new(FakeBackend::new(model(2, &FORMATS)));
    let app = register(&mut e, 1, Size::new(W, H), PixelFormat::XRGB8888);
    let band = register(&mut e, 2, Size::new(W, H / 8), PixelFormat::ARGB8888);
    let mover = register(&mut e, 3, Size::new(W / 4, H / 4), PixelFormat::ARGB8888);
    let extra = register(&mut e, 4, Size::new(W / 4, H / 4), PixelFormat::ARGB8888);
    let sq = Rect::new(0, 0, W / 4, H / 4);
    let ok = [
        Layer::new(app, FULL, FULL, 0),
        premul(Layer::new(mover, sq, Rect::new(100, 100, W / 4, H / 4), 1)),
        priority_band(band),
    ];
    present(&mut e, &ok).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);
    let shown = e.backend().scanout(OUT).unwrap().to_vec();
    let commits = e.backend().commit_count();

    let too_many = [
        ok[0],
        ok[1],
        premul(Layer::new(extra, sq, Rect::new(500, 500, W / 4, H / 4), 2)),
        ok[2],
    ];
    match present(&mut e, &too_many) {
        Err(Error::Plan(PlanError::NoPlane { reasons, .. })) => assert!(!reasons.is_empty()),
        other => panic!("expected NoPlane, got {other:?}"),
    }
    // Rejected whole: nothing committed, scanout and the priority layer unchanged.
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.backend().scanout(OUT).unwrap(), shown.as_slice());
    assert!(shown.iter().any(|p| p.buffer == band));
}

// ---- (3) producer stops ----

#[test]
fn a_stalled_producer_keeps_the_last_frame_and_releases_nothing_early() {
    let mut e = Engine::new(FakeBackend::new(model(15, &FORMATS)));
    let bgs: Vec<_> = (0..3)
        .map(|n| register(&mut e, 1 + n, Size::new(W, H), PixelFormat::XRGB8888))
        .collect();
    let ovs: Vec<_> = (0..3)
        .map(|n| {
            register(
                &mut e,
                10 + n,
                Size::new(W / 4, H / 4),
                PixelFormat::ARGB8888,
            )
        })
        .collect();
    let sq = Rect::new(0, 0, W / 4, H / 4);
    let frame_of = |i: usize| {
        [
            Layer::new(bgs[i], FULL, FULL, 0),
            premul(Layer::new(ovs[i], sq, Rect::new(300, 200, W / 4, H / 4), 1)),
        ]
    };

    let mut all_released = Vec::new();
    for n in 0..4usize {
        present(&mut e, &frame_of(n % 3)).unwrap();
        e.backend_mut().vsync();
        let rel = released(drain(&mut e));
        let on_screen: Vec<_> = e
            .backend()
            .scanout(OUT)
            .unwrap()
            .iter()
            .map(|p| p.buffer)
            .collect();
        assert!(rel.iter().all(|b| !on_screen.contains(b)));
        all_released.extend(rel);
    }
    assert!(!all_released.is_empty());
    // The last frame used index 0 again: bgs[0] and ovs[0] are on screen.
    let shown = e.backend().scanout(OUT).unwrap().to_vec();
    assert_eq!(shown.len(), 2);
    let scanning = [bgs[0], ovs[0]];

    // The overlay producer takes its next buffer and dies mid-write; the
    // application keeps submitting frames that use it.
    e.begin_write(ovs[1]).unwrap();
    let commits = e.backend().commit_count();
    for _ in 0..5 {
        assert!(matches!(
            present(&mut e, &frame_of(1)),
            Err(Error::Present(PresentError::BufferNotReady(b))) if b == ovs[1]
        ));
        e.backend_mut().vsync();
        assert!(drain(&mut e).is_empty());
    }
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.backend().scanout(OUT).unwrap(), shown.as_slice());
    for b in scanning {
        assert_eq!(e.buffer_state(b), Some(BufferState::Scanning));
    }

    // The restarted producer finishes its frame; the stream recovers and only
    // then are the replaced buffers released.
    e.finish_write(ovs[1]).unwrap();
    present(&mut e, &frame_of(1)).unwrap();
    e.backend_mut().vsync();
    let rel = released(drain(&mut e));
    assert!(rel.contains(&ovs[0]) && rel.contains(&bgs[0]));
    assert_eq!(e.buffer_state(ovs[1]), Some(BufferState::Scanning));
}
