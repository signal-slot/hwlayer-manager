//! The three SoW WP0 "Later" scenes planned on a model of the i.MX95 DPU
//! (`dpu95`) display topology with the engine and the fake backend: video
//! under a UI, a priority layer over changing application layers, and a
//! producer that goes stale mid-rotation.
//!
//! This is a MODEL, not a hardware result. The fake backend has no scanout,
//! driver or timing; passing here says nothing about whether the kernel
//! accepts these frames or how they look on a panel.
//!
//! Where each modelled value comes from:
//!
//! * Planes, formats, zpos, blend modes, plane alpha, output size and
//!   refresh: the KMS probe recorded on the Verdin iMX95,
//!   `docs/observed/imx95-scenarios-2026-11-28/caps-2026-11-29-probe.txt`
//!   (observed 2026-11-29, kernel `6.6.157-7.8.0`). Plane ids and the plane
//!   list are also in `docs/observed/imx95-scenarios-2026-11-28.md` (DRM row).
//! * Scaling limits, `max_source` and the shared fetch-unit / scaler
//!   resource groups: `DriverProfile::Imx95Dpu` in
//!   `crates/composition-drm/src/profile.rs` (read from the 6.6 driver
//!   source, not observed; the groups are never visible through KMS). The
//!   values are copied, not imported, because this crate's tests take no
//!   new dependency on the DRM backend.
//! * Which fetch unit NV12 needs (FetchYUV, 4 of them): read from source in
//!   `docs/imx95-yuv-planes-source.md` §2 and matching the profile's
//!   `SCALED ∪ YUV` group of 4.
//!
//! Not modelled (left to `TEST_ONLY` on the board, as the profile says):
//! even NV12 source geometry, chroma alignment, BT.709 full range refusal,
//! the 2048 limit of a scaled source, the bottom plane being forced opaque,
//! and units bound to the second display stream.
//!
//! The core has no "priority" flag on a layer: a priority layer is an
//! ordinary layer the application keeps in every frame, and the planner is
//! all-or-nothing, so a frame that cannot keep it is refused whole
//! (`PlanError::NoPlane`) and the previous frame stays on screen.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat,
    PlanError, PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, ResourceGroup, ScaleLimits, Size,
    SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
// Probe: `output 0: crtc 39 1280x800 @ 59.993 Hz` (observed 2026-11-29);
// the LVDS panel offers this one mode (scenarios page, A5 mode list).
const W: u32 = 1280;
const H: u32 = 800;
const REFRESH_MHZ: u32 = 59_993;
const FULL: Rect = Rect::new(0, 0, W, H);

// Probe: `plane 31 Primary: outputs 0b1` (observed 2026-11-29).
const PRIMARY: PlaneId = PlaneId(31);
// Probe: overlays 51, 59, 67, 75, 83, each `outputs 0b1` (observed 2026-11-29).
const OVERLAYS: [PlaneId; 5] = [
    PlaneId(51),
    PlaneId(59),
    PlaneId(67),
    PlaneId(75),
    PlaneId(83),
];
// Probe: `plane 42 Primary: outputs 0b0`, the second stream's primary, not on
// output 0 (observed 2026-11-29).
const OTHER_PRIMARY: PlaneId = PlaneId(42);

// Probe: `formats (13): AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 YUYV
// UYVY NV12 NV21`, the same list on every plane (observed 2026-11-29; the
// same 13 are read from source in docs/imx95-yuv-planes-source.md §1).
// Linear modifier only: read from source (same note, §1); the probe line
// does not print modifiers.
const FORMATS: [&[u8; 4]; 13] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"YUYV",
    b"UYVY", b"NV12", b"NV21",
];

fn nv12() -> PixelFormat {
    PixelFormat::fourcc(b"NV12")
}

fn plane(id: PlaneId, kind: PlaneKind, outputs: u32) -> PlaneCaps {
    let mut plane = PlaneCaps {
        id,
        kind,
        outputs,
        // Probe: `zpos 0..=5` on every plane, primary included (observed
        // 2026-11-29).
        zpos: Zpos::Range { min: 0, max: 5 },
        // Probe: `plane alpha true` (observed 2026-11-29).
        plane_alpha: true,
        // Probe: `blend [none, premultiplied, coverage]` (observed
        // 2026-11-29); "none" is the core's `Opaque`.
        blend_modes: BlendMode::Opaque.mask()
            | BlendMode::Premultiplied.mask()
            | BlendMode::Coverage.mask(),
        // Probe: `scaling not claimed` (KMS shows none); the limits are the
        // profile's, read from source (`min_scale = 1/2048`, `max_scale =
        // NO_SCALING`): upscale up to 2048x, no downscale.
        scaling: Some(ScaleLimits {
            max_upscale: 2048 << 16,
            max_downscale: 1 << 16,
        }),
        // Profile: 8192x8192 for an unscaled layer, read from source. The
        // 2048 limit of a scaled source is not modelled (as in the profile).
        max_source: Some(Size::new(8192, 8192)),
        ..PlaneCaps::default()
    };
    for code in FORMATS {
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    plane
}

/// The recorded i.MX95 topology: primary 31 and overlays 51..83 on output 0,
/// primary 42 on no output, and the profile's shared resource groups.
fn imx95() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: REFRESH_MHZ,
        })
        .unwrap();
    caps.planes
        .push(plane(PRIMARY, PlaneKind::Primary, 0b1))
        .unwrap();
    for id in OVERLAYS {
        caps.planes
            .push(plane(id, PlaneKind::Overlay, 0b1))
            .unwrap();
    }
    caps.planes
        .push(plane(OTHER_PRIMARY, PlaneKind::Primary, 0b0))
        .unwrap();
    let all = ((1u64 << caps.planes.len()) - 1) as u32;
    // Copied from `DriverProfile::Imx95Dpu::apply` (profile.rs), all read
    // from source, none observed:
    // - ANY 6: six fetch units and six layer blends shared by both streams;
    // - SCALED ∪ YUV 4: the four FetchYUV units, the only ones that read
    //   YCbCr (NV12 needs FETCHECO, docs/imx95-yuv-planes-source.md §2) or
    //   feed a scaler;
    // - SCALED_H 1, SCALED_V 1: one shared horizontal and vertical scaler
    //   (the vertical one present because the SoC is revision 2.0, observed
    //   2026-11-28 per the profile doc).
    let groups = [
        (LayerTraits::ANY, 6),
        (LayerTraits::SCALED.union(LayerTraits::YUV), 4),
        (LayerTraits::SCALED_H, 1),
        (LayerTraits::SCALED_V, 1),
    ];
    for (consumers, capacity) in groups {
        caps.resource_groups
            .push(ResourceGroup {
                consumers,
                planes: all,
                capacity,
            })
            .unwrap();
    }
    caps
}

fn engine() -> Engine<FakeBackend> {
    Engine::new(FakeBackend::new(imx95()))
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

fn released(events: &[DisplayEvent]) -> Vec<BufferId> {
    events
        .iter()
        .filter_map(|ev| match ev {
            DisplayEvent::Released { buffer } => Some(*buffer),
            _ => None,
        })
        .collect()
}

fn show(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Vec<DisplayEvent> {
    let s = present(engine, layers).unwrap();
    engine.backend_mut().vsync();
    let events = drain(engine);
    assert!(events
        .iter()
        .any(|ev| matches!(ev, DisplayEvent::Presented { submission, .. } if *submission == s)));
    events
}

fn on_screen(engine: &Engine<FakeBackend>) -> Vec<BufferId> {
    engine
        .backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|p| p.buffer)
        .collect()
}

fn premul(mut layer: Layer) -> Layer {
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn expect_no_plane(result: Result<SubmissionId, Error>) {
    match result {
        Err(Error::Plan(PlanError::NoPlane { reasons, .. })) => assert!(!reasons.is_empty()),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

// The UI rectangle of the harness scenes: (w/4, h/4), size (w/2, h/2).
const UI_SRC: Rect = Rect::new(0, 0, W / 2, H / 2);
const UI_DST: Rect = Rect::new(W as i32 / 4, H as i32 / 4, W / 2, H / 2);

#[test]
fn model_matches_the_recorded_probe() {
    let caps = imx95();
    let on_out0: Vec<_> = caps
        .planes
        .as_slice()
        .iter()
        .filter(|p| p.outputs & 1 != 0)
        .map(|p| p.id)
        .collect();
    assert_eq!(
        on_out0,
        [
            PRIMARY,
            OVERLAYS[0],
            OVERLAYS[1],
            OVERLAYS[2],
            OVERLAYS[3],
            OVERLAYS[4]
        ]
    );
    for p in caps.planes.as_slice() {
        assert_eq!(p.formats.as_slice().len(), 13);
        assert!(p
            .formats
            .as_slice()
            .contains(&FormatModifier::linear(nv12())));
    }
}

// ---- (a) video + UI ----

#[test]
fn nv12_video_under_an_argb_ui_is_placed_and_shown() {
    let mut e = engine();
    let video = register(&mut e, 1, Size::new(W, H), nv12());
    let ui = register(&mut e, 2, Size::new(W / 2, H / 2), PixelFormat::ARGB8888);
    let layers = [
        Layer::new(video, FULL, FULL, 0),
        premul(Layer::new(ui, UI_SRC, UI_DST, 1)),
    ];
    let plan = e
        .validate(&Frame {
            output: OUT,
            layers: &layers,
        })
        .unwrap();
    let a = plan.assignments();
    assert_eq!(a.len(), 2);
    let video_a = a.iter().find(|x| x.layer == 0).unwrap();
    let ui_a = a.iter().find(|x| x.layer == 1).unwrap();
    // Both land on output-0 planes, never on the other stream's primary.
    for x in [video_a, ui_a] {
        assert!(x.plane == PRIMARY || OVERLAYS.contains(&x.plane));
    }
    assert_ne!(video_a.plane, ui_a.plane);
    assert!(
        ui_a.zpos > video_a.zpos,
        "the UI must stack above the video"
    );
    assert_eq!(ui_a.destination, UI_DST);
    assert_eq!(video_a.destination, FULL);

    show(&mut e, &layers);
    let shown = on_screen(&e);
    assert_eq!(shown.len(), 2);
    assert!(shown.contains(&video) && shown.contains(&ui));
}

#[test]
fn four_nv12_layers_fill_the_fetchyuv_units_and_a_fifth_is_refused() {
    let mut e = engine();
    let tile = Size::new(W / 4, H / 4);
    let videos: Vec<_> = (0..5)
        .map(|n| register(&mut e, 1 + n, tile, nv12()))
        .collect();
    let ui = register(&mut e, 10, Size::new(W / 2, H / 2), PixelFormat::ARGB8888);
    let src = Rect::new(0, 0, W / 4, H / 4);
    let tile_at = |n: usize| Rect::new((n as u32 * W / 4) as i32, 0, W / 4, H / 4);
    let ui_layer = premul(Layer::new(ui, UI_SRC, UI_DST, 9));

    // Four NV12 layers plus the UI: four FetchYUV units, five planes.
    let mut four: Vec<_> = (0..4)
        .map(|n| Layer::new(videos[n], src, tile_at(n), n as i32))
        .collect();
    four.push(ui_layer);
    show(&mut e, &four);
    let shown = on_screen(&e);
    let commits = e.backend().commit_count();

    // A fifth NV12 layer: a plane is free (6 planes) but no FetchYUV unit is.
    let mut five: Vec<_> = (0..5)
        .map(|n| {
            let dst = Rect::new(
                (n as u32 % 4 * W / 4) as i32,
                (n as u32 / 4 * H / 2) as i32,
                W / 4,
                H / 4,
            );
            Layer::new(videos[n], src, dst, n as i32)
        })
        .collect();
    five.push(ui_layer);
    expect_no_plane(present(&mut e, &five));
    // Refused whole, not degraded: nothing committed, old frame stays.
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(on_screen(&e), shown);
}

#[test]
fn a_scaled_ui_takes_the_last_fetchyuv_unit_from_the_video() {
    // Three NV12 layers and an upscaled ARGB UI use all four FetchYUV units;
    // a fourth NV12 layer has none left.
    let mut e = engine();
    let tile = Size::new(W / 4, H / 4);
    let videos: Vec<_> = (0..4)
        .map(|n| register(&mut e, 1 + n, tile, nv12()))
        .collect();
    let ui = register(&mut e, 10, Size::new(W / 4, H / 4), PixelFormat::ARGB8888);
    let src = Rect::new(0, 0, W / 4, H / 4);
    let scaled_ui = premul(Layer::new(ui, src, UI_DST, 9));
    let tile_at = |n: usize| Rect::new((n as u32 * W / 4) as i32, 0, W / 4, H / 4);

    let mut three: Vec<_> = (0..3)
        .map(|n| Layer::new(videos[n], src, tile_at(n), n as i32))
        .collect();
    three.push(scaled_ui);
    show(&mut e, &three);

    let mut four: Vec<_> = (0..4)
        .map(|n| Layer::new(videos[n], src, tile_at(n), n as i32))
        .collect();
    four.push(scaled_ui);
    expect_no_plane(present(&mut e, &four));
}

#[test]
fn fallback_the_application_resubmits_the_extra_video_as_rgb() {
    // The core does not compose: after the refusal, the fallback is the
    // application's. Converting the fifth stream to XRGB8888 moves it to a
    // unit that does not need FetchYUV, and the frame is placed.
    let mut e = engine();
    let tile = Size::new(W / 4, H / 4);
    let videos: Vec<_> = (0..4)
        .map(|n| register(&mut e, 1 + n, tile, nv12()))
        .collect();
    let extra_nv12 = register(&mut e, 5, tile, nv12());
    let extra_rgb = register(&mut e, 6, tile, PixelFormat::XRGB8888);
    let src = Rect::new(0, 0, W / 4, H / 4);
    let tile_at = |n: usize| {
        Rect::new(
            (n as u32 % 4 * W / 4) as i32,
            (n as u32 / 4 * H / 2) as i32,
            W / 4,
            H / 4,
        )
    };
    let frame_with = |extra: BufferId| -> Vec<Layer> {
        let mut layers: Vec<_> = (0..4)
            .map(|n| Layer::new(videos[n], src, tile_at(n), n as i32))
            .collect();
        layers.push(Layer::new(extra, src, tile_at(4), 4));
        layers
    };
    expect_no_plane(present(&mut e, &frame_with(extra_nv12)));
    show(&mut e, &frame_with(extra_rgb));
    assert!(on_screen(&e).contains(&extra_rgb));
}

#[test]
fn a_full_hd_nv12_source_needs_a_downscale_and_is_refused() {
    // Profile, read from source: no downscale. A 1920x1080 video cannot be
    // shown full screen on the 1280x800 panel.
    let mut e = engine();
    let video = register(&mut e, 1, Size::new(1920, 1080), nv12());
    let commits = e.backend().commit_count();
    expect_no_plane(present(
        &mut e,
        &[Layer::new(video, Rect::new(0, 0, 1920, 1080), FULL, 0)],
    ));
    assert_eq!(e.backend().commit_count(), commits);
}

// ---- (b) priority layer over changing application layers ----

fn priority_band(buffer: BufferId) -> Layer {
    let band = Rect::new(0, 0, W, H / 8);
    premul(Layer::new(buffer, band, band, 100))
}

fn plane_of(e: &mut Engine<FakeBackend>, layers: &[Layer], layer: usize) -> (PlaneId, i32) {
    let plan = e
        .validate(&Frame {
            output: OUT,
            layers,
        })
        .unwrap();
    let a = plan
        .assignments()
        .iter()
        .find(|a| a.layer == layer)
        .copied()
        .unwrap();
    (a.plane, a.zpos)
}

#[test]
fn the_priority_band_stays_on_top_and_on_screen_while_the_application_changes() {
    let mut e = engine();
    let app = register(&mut e, 1, Size::new(W, H), PixelFormat::XRGB8888);
    let band = register(&mut e, 2, Size::new(W, H / 8), PixelFormat::ARGB8888);
    let video = register(&mut e, 3, Size::new(W / 2, H / 2), nv12());
    let movers: Vec<_> = (0..3)
        .map(|n| {
            register(
                &mut e,
                10 + n,
                Size::new(W / 8, H / 8),
                PixelFormat::ARGB8888,
            )
        })
        .collect();
    let msrc = Rect::new(0, 0, W / 8, H / 8);

    let mut band_planes = Vec::new();
    for n in 0..24u32 {
        // The application changes: its layer count (1..=5), positions and
        // formats (an NV12 video comes and goes).
        let mut layers = vec![Layer::new(app, FULL, FULL, 0)];
        if n % 2 == 0 {
            layers.push(Layer::new(video, UI_SRC, UI_DST, 1));
        }
        for (i, m) in movers.iter().enumerate().take((n % 4) as usize) {
            let dst = Rect::new(
                (n * 30 + i as u32 * 100) as i32,
                (H / 4 + n * 10) as i32,
                W / 8,
                H / 8,
            );
            layers.push(premul(Layer::new(*m, msrc, dst, 2 + i as i32)));
        }
        layers.push(priority_band(band));
        let band_idx = layers.len() - 1;
        let (band_plane, band_z) = plane_of(&mut e, &layers, band_idx);
        let plan = e
            .validate(&Frame {
                output: OUT,
                layers: &layers,
            })
            .unwrap();
        assert!(plan
            .assignments()
            .iter()
            .filter(|a| a.layer != band_idx)
            .all(|a| a.zpos < band_z));
        band_planes.push(band_plane);
        show(&mut e, &layers);
        assert!(on_screen(&e).contains(&band));
        assert_eq!(e.buffer_state(band), Some(BufferState::Scanning));
    }
    // Gap worth knowing: with every plane alike (zpos 0..=5) the core does not
    // pin the band to one plane id. When the application's layer count
    // changes the band moves between overlays (59 and 75 in this run); it is
    // on screen and on top in every frame, and the choice is deterministic:
    // the same application shape gives the same plane. Holding one plane id
    // across shape changes is shown only for a fixed shape (next test).
    for n in 4..band_planes.len() {
        assert_eq!(band_planes[n], band_planes[n - 4]);
    }
    assert!(band_planes.iter().all(|p| OVERLAYS.contains(p)));
}

#[test]
fn with_a_fixed_application_shape_the_band_keeps_the_same_plane() {
    let mut e = engine();
    let app = register(&mut e, 1, Size::new(W, H), PixelFormat::XRGB8888);
    let band = register(&mut e, 2, Size::new(W, H / 8), PixelFormat::ARGB8888);
    let mover = register(&mut e, 3, Size::new(W / 4, H / 4), PixelFormat::ARGB8888);
    let msrc = Rect::new(0, 0, W / 4, H / 4);
    let mut planes = Vec::new();
    for n in 0..30u32 {
        let dst = Rect::new((n * 30) as i32, (H / 4 + n * 10) as i32, W / 4, H / 4);
        let layers = [
            Layer::new(app, FULL, FULL, 0),
            premul(Layer::new(mover, msrc, dst, 1)),
            priority_band(band),
        ];
        planes.push(plane_of(&mut e, &layers, 2).0);
        show(&mut e, &layers);
    }
    assert!(planes.iter().all(|p| *p == planes[0]));
}

#[test]
fn a_frame_that_cannot_keep_the_priority_band_is_refused_not_degraded() {
    let mut e = engine();
    let app = register(&mut e, 1, Size::new(W, H), PixelFormat::XRGB8888);
    let band = register(&mut e, 2, Size::new(W, H / 8), PixelFormat::ARGB8888);
    let extras: Vec<_> = (0..5)
        .map(|n| {
            register(
                &mut e,
                10 + n,
                Size::new(W / 8, H / 8),
                PixelFormat::ARGB8888,
            )
        })
        .collect();
    let src = Rect::new(0, 0, W / 8, H / 8);
    let at = |i: usize| Rect::new((i as u32 * W / 6) as i32, (H / 2) as i32, W / 8, H / 8);

    // Application + 4 small layers + band = 6 layers on 6 planes.
    let mut ok = vec![Layer::new(app, FULL, FULL, 0)];
    ok.extend((0..4).map(|i| premul(Layer::new(extras[i], src, at(i), 1 + i as i32))));
    ok.push(priority_band(band));
    show(&mut e, &ok);
    let shown = e.backend().scanout(OUT).unwrap().to_vec();
    let commits = e.backend().commit_count();

    // One more application layer: 7 layers, 6 planes (and ANY capacity 6).
    // The band would have to go: the frame is refused instead.
    let mut too_many = ok.clone();
    too_many.insert(5, premul(Layer::new(extras[4], src, at(4), 5)));
    expect_no_plane(present(&mut e, &too_many));
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.backend().scanout(OUT).unwrap(), shown.as_slice());
    assert!(shown.iter().any(|p| p.buffer == band));
    assert_eq!(e.buffer_state(band), Some(BufferState::Scanning));

    // The same frame without the extra layer is accepted again.
    show(&mut e, &ok);
    assert!(on_screen(&e).contains(&band));
}

#[test]
fn a_priority_band_needing_a_busy_scaler_is_refused_not_dropped() {
    // The band is upscaled vertically (the one shared VScaler); an
    // application layer also scaled vertically takes the same unit.
    let mut e = engine();
    let app = register(&mut e, 1, Size::new(W, H), PixelFormat::XRGB8888);
    let band = register(&mut e, 2, Size::new(W, H / 16), PixelFormat::ARGB8888);
    let zoom = register(&mut e, 3, Size::new(W / 4, H / 8), PixelFormat::ARGB8888);
    let band_layer = premul(Layer::new(
        band,
        Rect::new(0, 0, W, H / 16),
        Rect::new(0, 0, W, H / 8),
        100,
    ));
    show(&mut e, &[Layer::new(app, FULL, FULL, 0), band_layer]);
    let commits = e.backend().commit_count();
    let zoomed = premul(Layer::new(
        zoom,
        Rect::new(0, 0, W / 4, H / 8),
        Rect::new(100, 200, W / 4, H / 4),
        1,
    ));
    expect_no_plane(present(
        &mut e,
        &[Layer::new(app, FULL, FULL, 0), zoomed, band_layer],
    ));
    assert_eq!(e.backend().commit_count(), commits);
    assert!(on_screen(&e).contains(&band));
}

// ---- (c) stale producer mid-rotation ----

#[test]
fn a_stale_video_producer_never_has_a_scanout_buffer_released_and_recovers() {
    let mut e = engine();
    let videos: Vec<_> = (0..3)
        .map(|n| register(&mut e, 1 + n, Size::new(W, H), nv12()))
        .collect();
    let ui = register(&mut e, 10, Size::new(W / 2, H / 2), PixelFormat::ARGB8888);
    let frame_of = |v: BufferId| {
        [
            Layer::new(v, FULL, FULL, 0),
            premul(Layer::new(ui, UI_SRC, UI_DST, 1)),
        ]
    };

    // Rotation over three NV12 buffers: every release is of a buffer that is
    // no longer on screen.
    let mut all_released = Vec::new();
    for n in 0..5usize {
        let events = show(&mut e, &frame_of(videos[n % 3]));
        let rel = released(&events);
        let shown = on_screen(&e);
        assert!(rel.iter().all(|b| !shown.contains(b)));
        all_released.extend(rel);
    }
    assert!(!all_released.is_empty());
    // Frame 4 used videos[1]: it and the UI are on screen.
    let scanning = videos[1];
    let shown = e.backend().scanout(OUT).unwrap().to_vec();
    assert_eq!(e.buffer_state(scanning), Some(BufferState::Scanning));

    // The producer takes the next buffer and is killed mid-write: the buffer
    // is stale (never finished). The application keeps asking for it.
    let stale = videos[2];
    e.begin_write(stale).unwrap();
    let commits = e.backend().commit_count();
    for _ in 0..5 {
        assert!(matches!(
            present(&mut e, &frame_of(stale)),
            Err(Error::Present(PresentError::BufferNotReady(b))) if b == stale
        ));
        e.backend_mut().vsync();
        assert!(released(&drain(&mut e)).is_empty());
    }
    // The last good frame stays; its buffers are not released.
    assert_eq!(e.backend().commit_count(), commits);
    assert_eq!(e.backend().scanout(OUT).unwrap(), shown.as_slice());
    assert_eq!(e.buffer_state(scanning), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(ui), Some(BufferState::Scanning));
    // Tearing down the dead producer's buffers cannot pull the one on screen.
    assert!(e.unregister_buffer(scanning).is_err());
    assert_eq!(e.buffer_state(scanning), Some(BufferState::Scanning));
    // Its stale, never-shown buffer can go.
    e.unregister_buffer(stale).unwrap();

    // The restarted producer brings a fresh buffer; the stream recovers and
    // only then is the old scanout buffer released.
    let fresh = register(&mut e, 20, Size::new(W, H), nv12());
    let events = show(&mut e, &frame_of(fresh));
    assert_eq!(released(&events), vec![scanning]);
    assert_eq!(e.buffer_state(fresh), Some(BufferState::Scanning));
    assert!(on_screen(&e).contains(&fresh));

    // And rotation continues on the restarted producer's buffers.
    let fresh2 = register(&mut e, 21, Size::new(W, H), nv12());
    let events = show(&mut e, &frame_of(fresh2));
    assert_eq!(released(&events), vec![fresh]);
}

#[test]
fn a_stale_buffer_never_shown_leaves_the_priority_band_and_ui_untouched() {
    // The stale producer is one of several layers: the rest of the scene
    // (including a priority band) is held, not dropped, while it is stale.
    let mut e = engine();
    let app = register(&mut e, 1, Size::new(W, H), PixelFormat::XRGB8888);
    let band = register(&mut e, 2, Size::new(W, H / 8), PixelFormat::ARGB8888);
    let v0 = register(&mut e, 3, Size::new(W / 2, H / 2), nv12());
    let v1 = register(&mut e, 4, Size::new(W / 2, H / 2), nv12());
    let frame_of = |v: BufferId| {
        [
            Layer::new(app, FULL, FULL, 0),
            Layer::new(v, UI_SRC, UI_DST, 1),
            priority_band(band),
        ]
    };
    show(&mut e, &frame_of(v0));
    e.begin_write(v1).unwrap();
    assert!(matches!(
        present(&mut e, &frame_of(v1)),
        Err(Error::Present(PresentError::BufferNotReady(b))) if b == v1
    ));
    let shown = on_screen(&e);
    assert!(shown.contains(&band) && shown.contains(&v0) && shown.contains(&app));
    // Recovery: the producer finishes the frame.
    e.finish_write(v1).unwrap();
    let events = show(&mut e, &frame_of(v1));
    assert_eq!(released(&events), vec![v0]);
    assert!(on_screen(&e).contains(&band));
}
