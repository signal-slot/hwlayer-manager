//! WP0 "Later" scenarios planned on the observed BCM2712 topology, on the
//! fake backend.
//!
//! This is a MODEL, not a hardware result. The capabilities are built from the
//! recorded probe (`docs/platform-capabilities.md` (BCM2712 section) and
//! `docs/platform-capabilities.md` (BCM2712 section), observed 2026-11-28, kernel
//! 6.18.50+rpt-rpi-2712). The fake backend has no scanout, timing or driver,
//! so nothing here says what the Raspberry Pi 5 does with these frames.
//!
//! YUV planes: `docs/bcm2712-yuv-planes-source.md` (read from source, not
//! observed) says every vc4 plane advertises one format table, so NV12 is
//! listed on every plane, as in the recorded probe's 32-format list. The
//! "no YUV plane" cases below edit that model; they do not describe the board.
//!
//! * (a) Video + UI: NV12 on an overlay under an ARGB8888 UI layer; and the
//!   fallback when no plane takes NV12. The planner never composes or
//!   converts: the frame is refused (`NoPlane` with `FORMAT`).
//! * (b) Priority layer: the core has no priority flag (see `planner.rs`
//!   section 6.7); the priority layer is the top layer of the frame. It is held
//!   on its plane while application layers change, and a frame that cannot
//!   keep it is refused whole, leaving the display untouched.
//! * (c) Stale producer: one producer's buffer never becomes ready
//!   mid-rotation; the engine keeps the last good frame, never releases a
//!   buffer still on scanout, and the layer recovers with fresh buffers.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, RejectReasons, Size, SubmissionId, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
/// The overlay of the harness: 384x540 at 960,270.
const OVL_SRC: Rect = Rect::new(0, 0, 384, 540);
const OVL_DST: Rect = Rect::new(960, 270, 384, 540);
const NV12: PixelFormat = PixelFormat::fourcc(b"NV12");

const PRIMARY: PlaneId = PlaneId(83);

/// Shared overlay plane ids: 107, 118, ... (step 11).
fn overlay_id(n: u32) -> PlaneId {
    PlaneId(107 + 11 * n)
}

/// The 32 linear formats the engine's view recorded per plane (probe output,
/// `MAX_FORMATS` cut), in order.
const FORMATS: [&[u8; 4]; 32] = [
    b"XR24", b"AR24", b"AB24", b"XB24", b"RX24", b"RA24", b"BX24", b"BA24", b"RG16", b"BG16",
    b"AR15", b"XR15", b"RG24", b"BG24", b"YU16", b"YV16", b"YU24", b"YV24", b"YU12", b"YV12",
    b"NV12", b"NV21", b"NV16", b"NV61", b"XR30", b"AR30", b"AB30", b"XB30", b"RGB8", b"BGR8",
    b"XR12", b"AR12",
];

const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

/// Plane as the probe recorded it: plane alpha, none/premultiplied/coverage
/// blend, no scaling claimed, no transforms read.
fn base_plane(id: PlaneId, kind: PlaneKind, zpos: Zpos, outputs: u32) -> PlaneCaps {
    let mut plane = PlaneCaps {
        id,
        kind,
        outputs,
        zpos,
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask()
            | BlendMode::Premultiplied.mask()
            | BlendMode::Coverage.mask(),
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

/// Primaries: `zpos` immutable 0.
fn primary(id: PlaneId, outputs: u32) -> PlaneCaps {
    base_plane(id, PlaneKind::Primary, Zpos::Fixed(0), outputs)
}

/// Shared overlays: `zpos` mutable 1..=17.
fn overlay(id: PlaneId) -> PlaneCaps {
    base_plane(id, PlaneKind::Overlay, Zpos::Range { min: 1, max: 17 }, 1)
}

fn caps_of(planes: impl IntoIterator<Item = PlaneCaps>) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for plane in planes {
        caps.planes.push(plane).unwrap();
    }
    caps
}

/// The CRTC's own planes: primary 83 plus `overlays` shared overlays (at most
/// 15 fit).
fn crtc_model(overlays: u32) -> Capabilities {
    caps_of(
        std::iter::once(primary(PRIMARY, 1)).chain((0..overlays).map(|n| overlay(overlay_id(n)))),
    )
}

/// Row "Planes the engine can use on HDMI-A-1: 13": the four primaries (three
/// with mask 0b0) first, then overlays 107..=228.
fn observed_engine_view() -> Capabilities {
    caps_of(
        [
            primary(PlaneId(48), 0),
            primary(PlaneId(67), 0),
            primary(PRIMARY, 1),
            primary(PlaneId(95), 0),
        ]
        .into_iter()
        .chain((0..12).map(|n| overlay(overlay_id(n)))),
    )
}

fn info(size: Size, format: PixelFormat, modifier: Modifier) -> BufferInfo {
    BufferInfo {
        size,
        format,
        modifier,
    }
}

fn engine(caps: Capabilities) -> Engine<FakeBackend> {
    Engine::new(FakeBackend::new(caps))
}

fn register(engine: &mut Engine<FakeBackend>, buffer: u32, info: BufferInfo) -> BufferId {
    let id = BufferId(buffer);
    engine.register_buffer(id, info).unwrap();
    engine.finish_write(id).unwrap();
    id
}

fn bg_info() -> BufferInfo {
    info(SCREEN, XR24, Modifier::LINEAR)
}

fn ovl_info() -> BufferInfo {
    info(Size::new(384, 540), AR24, Modifier::LINEAR)
}

fn bg_layer(buffer: BufferId) -> Layer {
    Layer::new(buffer, FULL, FULL, 0)
}

fn ovl_layer(buffer: BufferId) -> Layer {
    let mut layer = Layer::new(buffer, OVL_SRC, OVL_DST, 1);
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn present(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<SubmissionId, Error> {
    engine.present(&frame(layers))
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn no_plane(result: Result<SubmissionId, Error>) -> (usize, RejectReasons) {
    match result {
        Err(Error::Plan(PlanError::NoPlane { layer, reasons })) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

fn with_z(mut layer: Layer, z_order: i32) -> Layer {
    layer.z_order = z_order;
    layer
}

fn video_info() -> BufferInfo {
    info(Size::new(1280, 720), NV12, Modifier::LINEAR)
}

const VIDEO_SRC: Rect = Rect::new(0, 0, 1280, 720);
const VIDEO_DST: Rect = Rect::new(320, 180, 1280, 720);

/// The model with NV12 removed from the planes for which `drop` is true.
fn without_nv12(caps: Capabilities, drop: impl Fn(&PlaneCaps) -> bool) -> Capabilities {
    caps_of(caps.planes.iter().map(|plane| {
        let mut plane = *plane;
        if drop(&plane) {
            let kept: Vec<_> = plane
                .formats
                .iter()
                .copied()
                .filter(|f| f.format != NV12)
                .collect();
            plane.formats.clear();
            for f in kept {
                plane.formats.push(f).unwrap();
            }
        }
        plane
    }))
}

fn scanout(engine: &Engine<FakeBackend>) -> Vec<PlaneState> {
    engine.backend().scanout(OUT).unwrap_or(&[]).to_vec()
}

fn latch(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    engine.backend_mut().vsync();
    drain(engine)
}

// ---- (a) Video + UI ----

// NV12 video on an overlay, ARGB8888 UI above it, background on the primary.
#[test]
fn video_and_ui_nv12_overlay_under_argb_ui() {
    let mut engine = engine(crtc_model(15));
    let bg = register(&mut engine, 1, bg_info());
    let video = register(&mut engine, 2, video_info());
    let ui = register(&mut engine, 3, ovl_info());
    let layers = [
        bg_layer(bg),
        Layer::new(video, VIDEO_SRC, VIDEO_DST, 1),
        with_z(ovl_layer(ui), 2),
    ];
    let plan = engine.validate(&frame(&layers)).unwrap();
    let a = plan.assignments();
    assert_eq!(a.len(), 3);
    assert_eq!((a[0].plane, a[0].zpos), (PRIMARY, 0));
    assert_eq!((a[1].plane, a[1].zpos), (overlay_id(0), 1));
    assert_eq!((a[2].plane, a[2].zpos), (overlay_id(1), 2));
    assert_eq!(a[1].layer, 1, "the video sits below the UI");

    present(&mut engine, &layers).unwrap();
    let events = latch(&mut engine);
    assert!(events
        .iter()
        .any(|e| matches!(e, DisplayEvent::Presented { .. })));
    assert_eq!(
        scanout(&engine),
        [
            PlaneState {
                plane: PRIMARY,
                buffer: bg,
                zpos: 0
            },
            PlaneState {
                plane: overlay_id(0),
                buffer: video,
                zpos: 1
            },
            PlaneState {
                plane: overlay_id(1),
                buffer: ui,
                zpos: 2
            },
        ]
    );
}

// With no plane taking NV12 the planner does not compose or convert: the
// frame is refused with FORMAT for the video layer and nothing is committed.
#[test]
fn video_and_ui_without_a_yuv_plane_is_refused_not_composed() {
    let mut engine = engine(without_nv12(crtc_model(15), |_| true));
    let bg = register(&mut engine, 1, bg_info());
    let video = register(&mut engine, 2, video_info());
    let ui = register(&mut engine, 3, ovl_info());
    let layers = [
        bg_layer(bg),
        Layer::new(video, VIDEO_SRC, VIDEO_DST, 1),
        with_z(ovl_layer(ui), 2),
    ];
    let (index, reasons) = no_plane(present(&mut engine, &layers));
    assert_eq!(index, 1);
    assert!(reasons.contains(RejectReasons::FORMAT));
    assert_eq!(engine.backend().commit_count(), 0);
    assert!(scanout(&engine).is_empty());
}

// Only the primary takes NV12 (model edit): the video goes to the primary as
// the lowest layer and the UI to an overlay; with a background below the
// video there is no YUV plane left for it, so the frame is refused.
#[test]
fn video_needs_a_yuv_plane_at_its_stacking_position() {
    let caps = without_nv12(crtc_model(15), |p| p.kind != PlaneKind::Primary);
    let mut engine = engine(caps);
    let bg = register(&mut engine, 1, bg_info());
    let video = register(&mut engine, 2, video_info());
    let ui = register(&mut engine, 3, ovl_info());

    let bottom = [
        Layer::new(video, VIDEO_SRC, FULL_FOR_VIDEO, 0),
        with_z(ovl_layer(ui), 1),
    ];
    let plan = engine.validate(&frame(&bottom)).unwrap();
    let a = plan.assignments();
    assert_eq!((a[0].plane, a[0].layer), (PRIMARY, 0));
    assert_eq!(a[1].plane, overlay_id(0));

    let above_bg = [
        bg_layer(bg),
        Layer::new(video, VIDEO_SRC, VIDEO_DST, 1),
        with_z(ovl_layer(ui), 2),
    ];
    let (index, reasons) = no_plane(present(&mut engine, &above_bg));
    assert_eq!(index, 1);
    assert!(reasons.contains(RejectReasons::FORMAT));
}

const FULL_FOR_VIDEO: Rect = Rect::new(0, 0, 1280, 720);

// ---- (b) priority layer ----

const PRIO_DST: Rect = Rect::new(1500, 20, 384, 540);

fn prio_layer(buffer: BufferId) -> Layer {
    let mut layer = Layer::new(buffer, OVL_SRC, PRIO_DST, 100);
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn app_layer(buffer: BufferId, n: u32) -> Layer {
    Layer::new(
        buffer,
        Rect::new(0, 0, 64, 64),
        Rect::new(20 * n as i32, 20 * n as i32, 64, 64),
        n as i32,
    )
}

fn app_info() -> BufferInfo {
    info(Size::new(64, 64), XR24, Modifier::LINEAR)
}

// The priority layer is shown on every frame, always the topmost plane, while
// the number and buffers of the application layers change. The planner picks
// planes bottom up, so the plane id follows the layer count; what is held is
// the priority layer's presence and top stacking, not one plane id.
#[test]
fn priority_layer_stays_on_top_while_application_layers_change() {
    let mut engine = engine(observed_engine_view());
    let prio = register(&mut engine, 100, ovl_info());
    let apps: Vec<_> = (0..4u32)
        .map(|n| register(&mut engine, 1 + n, app_info()))
        .collect();

    for frame_no in 0..24usize {
        // 1 to 4 application layers on distinct buffers, rotating.
        let count = 1 + frame_no % 4;
        let mut layers: Vec<Layer> = (0..count)
            .map(|n| app_layer(apps[(n + frame_no) % 4], n as u32))
            .collect();
        layers.push(prio_layer(prio));
        present(&mut engine, &layers).unwrap();
        latch(&mut engine);
        let state = scanout(&engine);
        assert_eq!(state.len(), count + 1);
        let top = state.iter().max_by_key(|p| p.zpos).unwrap();
        assert_eq!(top.buffer, prio, "frame {frame_no}");
        assert_eq!(state.iter().filter(|p| p.buffer == prio).count(), 1);
    }
}

// Refusal: one application layer too many for the planes of the output. The
// frame is refused whole (the priority layer, last, is the one with no plane),
// the display keeps the previous frame, nothing is committed.
#[test]
fn a_frame_that_cannot_keep_the_priority_layer_is_rejected_not_degraded() {
    let mut engine = engine(observed_engine_view());
    let prio = register(&mut engine, 100, ovl_info());
    let apps: Vec<_> = (0..13u32)
        .map(|n| register(&mut engine, 1 + n, app_info()))
        .collect();

    // 12 application layers plus the priority layer fill the 13 usable planes.
    let mut good: Vec<Layer> = (0..12).map(|n| app_layer(apps[n], n as u32)).collect();
    good.push(prio_layer(prio));
    present(&mut engine, &good).unwrap();
    latch(&mut engine);
    let before = scanout(&engine);
    let commits = engine.backend().commit_count();
    assert_eq!(before.len(), 13);
    let held = before.iter().find(|p| p.buffer == prio).copied().unwrap();

    // A 13th application layer: 14 layers for 13 planes.
    let mut bad: Vec<Layer> = (0..13).map(|n| app_layer(apps[n], n as u32)).collect();
    bad.push(prio_layer(prio));
    let (index, reasons) = no_plane(present(&mut engine, &bad));
    assert_eq!(
        index, 13,
        "the priority layer is the one left without a plane"
    );
    assert_eq!(reasons, RejectReasons::OUTPUT | RejectReasons::IN_USE);
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(scanout(&engine), before);
    assert!(drain(&mut engine).is_empty());

    // The same frame without the extra layer is accepted and the priority
    // layer is still on the plane it held.
    present(&mut engine, &good).unwrap();
    latch(&mut engine);
    let after = scanout(&engine);
    assert_eq!(after.iter().find(|p| p.buffer == prio), Some(&held));
}

// A priority layer in a format no plane lists: refused, not left out.
#[test]
fn a_priority_layer_no_plane_can_show_rejects_the_frame() {
    let mut engine = engine(observed_engine_view());
    let bg = register(&mut engine, 1, bg_info());
    let prio = register(&mut engine, 100, ovl_info());
    present(&mut engine, &[bg_layer(bg), prio_layer(prio)]).unwrap();
    latch(&mut engine);
    let before = scanout(&engine);
    let commits = engine.backend().commit_count();

    let odd = register(
        &mut engine,
        101,
        info(
            Size::new(384, 540),
            PixelFormat::fourcc(b"HWL0"),
            Modifier::LINEAR,
        ),
    );
    let (index, reasons) = no_plane(present(&mut engine, &[bg_layer(bg), prio_layer(odd)]));
    assert_eq!(index, 1);
    assert!(reasons.contains(RejectReasons::FORMAT));
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(scanout(&engine), before);
}

// ---- (c) stale producer ----

/// Every `Released` event of `events` must name a buffer that is not on
/// scanout now.
fn assert_no_scanout_release(engine: &Engine<FakeBackend>, events: &[DisplayEvent]) {
    let on = scanout(engine);
    for event in events {
        if let DisplayEvent::Released { buffer } = event {
            assert!(
                on.iter().all(|p| p.buffer != *buffer),
                "{buffer:?} released while on scanout"
            );
        }
    }
}

#[test]
fn a_stale_overlay_producer_never_loses_a_scanout_buffer_and_recovers() {
    let mut engine = engine(crtc_model(15));
    let bgs: Vec<_> = (0..3)
        .map(|n| register(&mut engine, 1 + n, bg_info()))
        .collect();
    let ovls: Vec<_> = (0..3)
        .map(|n| register(&mut engine, 10 + n, ovl_info()))
        .collect();
    let spare: Vec<_> = (0..3)
        .map(|n| register(&mut engine, 20 + n, ovl_info()))
        .collect();

    // Healthy rotation for six frames.
    for n in 0..6usize {
        let i = n % 3;
        present(&mut engine, &[bg_layer(bgs[i]), ovl_layer(ovls[i])]).unwrap();
        let events = latch(&mut engine);
        assert_no_scanout_release(&engine, &events);
    }
    let good = scanout(&engine);
    assert_eq!(good.len(), 2);
    let on_screen = good[1].buffer;
    assert_eq!(on_screen, ovls[2]);

    // The overlay producer takes the next buffer and stalls (never finishes):
    // the background producer keeps going.
    let stalled = ovls[0];
    engine.begin_write(stalled).unwrap();
    assert_eq!(engine.buffer_state(stalled), Some(BufferState::Writable));
    let commits = engine.backend().commit_count();
    for n in 0..4usize {
        let i = (6 + n) % 3;
        let result = present(&mut engine, &[bg_layer(bgs[i]), ovl_layer(stalled)]);
        assert_eq!(
            result,
            Err(Error::Present(PresentError::BufferNotReady(stalled)))
        );
        let events = latch(&mut engine);
        assert!(events.is_empty());
    }
    // Nothing was committed, the last good frame stays, the buffer on it was
    // not released.
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(scanout(&engine), good);
    assert_eq!(engine.buffer_state(on_screen), Some(BufferState::Scanning));

    // Recovery: the producer comes back with fresh buffers; the layer shows
    // them and the old buffer is released only once it left the screen.
    let mut released = Vec::new();
    for (n, fresh) in spare.iter().enumerate() {
        present(&mut engine, &[bg_layer(bgs[n % 3]), ovl_layer(*fresh)]).unwrap();
        let events = latch(&mut engine);
        assert_no_scanout_release(&engine, &events);
        for event in &events {
            if let DisplayEvent::Released { buffer } = event {
                released.push(*buffer);
            }
        }
        assert_eq!(scanout(&engine)[1].buffer, *fresh);
    }
    assert!(released.contains(&on_screen));
    assert!(!released.contains(&spare[2]));
}
