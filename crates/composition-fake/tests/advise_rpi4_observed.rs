//! `composition_core::advise` against `planner::plan` and `Engine::validate`
//! on the Raspberry Pi 4 (BCM2711, vc4) KMS topology.
//!
//! Topology observed 2026-12-03, from `docs/linux-board-scenarios-rpi4-2026-12-03.md`
//! (and its raw-log directory): vc4 on `/dev/dri/card1`, connector 33
//! `HDMI-A-1`, CRTC 100, 1080x1080, `refresh_mhz=60069`; the harness lists
//! 17 planes on CRTC 100: primary 89 (zpos `fixed:0`), overlays 125..268 in
//! steps of 11, cursor 686, each `zpos=1..17` except the primary, none
//! scaling, all with the same 32 formats. The table holds `MAX_PLANES` = 16:
//! primary 89, the 14 overlays 125..=268 and cursor 686.
//!
//! Synthetic (assumed, not observed) values, all marked:
//! - the cursor plane is modelled as `PlaneKind::Cursor` with the overlay
//!   zpos range 1..=17 (the page gives the zpos range, not the kind);
//! - plane alpha and the blend modes (opaque, premultiplied, coverage) are
//!   the model of the other BCM2711/BCM2712 tests, not read from the board;
//! - buffer sizes, the 640x400 overlay at 220,340 and every colour/format
//!   choice of a frame are synthetic.
//!
//! Where advise and the planner disagree the test asserts the disagreement
//! and a comment says which of these it is: expected by design (section of
//! `docs/advisory-planner-design.md`), a model gap, or a bug lead.
//!
//! A MODEL on the fake backend: no board, no DRM device, no vkms. Portability
//! evidence only; it never counts toward M1, M2 or M3.

use composition_core::planner::plan;
use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo,
    BufferLookup, Capabilities, ComposeTarget, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, Placement, PlanError, PlaneCaps, PlaneId,
    PlaneKind, Rect, RejectReasons, Size, Verdict, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1080, 1080);
const FULL: Rect = Rect::new(0, 0, 1080, 1080);
const PRIMARY: u32 = 89;
const CURSOR: u32 = 686;
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;
/// Overlays 125..=268 in steps of 11 (observed 2026-12-03).
fn overlays() -> Vec<u32> {
    (0..14).map(|i| 125 + 11 * i).collect()
}

/// The 32 formats on every plane (observed 2026-12-03; the code list is the
/// one of the BCM2711 reTerminal page, which the Pi 4 page says is the same).
const FORMATS: [&[u8; 4]; 32] = [
    b"XR24", b"AR24", b"AB24", b"XB24", b"RG16", b"BG16", b"AR15", b"XR15", b"RG24", b"BG24",
    b"YU16", b"YV16", b"YU24", b"YV24", b"YU12", b"YV12", b"NV12", b"NV21", b"NV16", b"NV61",
    b"XR30", b"AR30", b"AB30", b"XB30", b"RGB8", b"BGR8", b"XR12", b"AR12", b"XB12", b"AB12",
    b"BX12", b"BA12",
];

fn plane(id: u32, kind: PlaneKind) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        plane_alpha: true, // synthetic
        blend_modes: BlendMode::Opaque.mask()
            | BlendMode::Premultiplied.mask()
            | BlendMode::Coverage.mask(), // synthetic
        zpos: match kind {
            PlaneKind::Primary => Zpos::Fixed(0),
            _ => Zpos::Range { min: 1, max: 17 },
        },
        ..PlaneCaps::default()
    };
    for code in FORMATS {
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
            size: SCREEN,
            refresh_mhz: 60_069,
        })
        .unwrap();
    caps.planes
        .push(plane(PRIMARY, PlaneKind::Primary))
        .unwrap();
    for id in overlays() {
        caps.planes.push(plane(id, PlaneKind::Overlay)).unwrap();
    }
    caps.planes.push(plane(CURSOR, PlaneKind::Cursor)).unwrap();
    caps
}

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn info(size: Size, format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size,
        format,
        modifier: Modifier::LINEAR,
    }
}

/// A frame: layers and the buffer each one shows (id = 100 + index).
struct Scene {
    layers: Vec<Layer>,
    buffers: Buffers,
}

impl Scene {
    fn new() -> Self {
        Scene {
            layers: Vec::new(),
            buffers: Buffers(Vec::new()),
        }
    }
    /// Adds a layer showing the whole buffer of `size`/`format` at `dst`.
    fn add(mut self, size: Size, format: PixelFormat, dst: Rect) -> Self {
        let i = self.layers.len() as u32;
        let id = BufferId(100 + i);
        self.buffers.0.push((id, info(size, format)));
        self.layers.push(Layer::new(
            id,
            Rect::new(0, 0, size.width, size.height),
            dst,
            i as i32,
        ));
        self
    }
    fn last(mut self, f: impl FnOnce(&mut Layer)) -> Self {
        f(self.layers.last_mut().unwrap());
        self
    }
}

fn full(format: PixelFormat) -> Scene {
    Scene::new().add(SCREEN, format, FULL)
}

fn overlay_rect() -> Rect {
    Rect::new(220, 340, 640, 400)
}

fn compose_options() -> AdviseOptions {
    AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    }
}

struct Outcome {
    plan: Result<usize, PlanError>,
    validate: Result<usize, PlanError>,
    direct: Result<Advice, AdviceError>,
    composed: Result<Advice, AdviceError>,
}

fn run(s: &Scene) -> Outcome {
    let frame = Frame {
        output: OUT,
        layers: &s.layers,
    };
    let c = caps();
    let plan = plan(&frame, &c, &s.buffers).map(|p| p.assignments().len());
    let mut eng = Engine::new(FakeBackend::new(c));
    for (id, i) in &s.buffers.0 {
        eng.register_buffer(*id, *i).unwrap();
        eng.finish_write(*id).unwrap();
    }
    let validate = match eng.validate(&frame) {
        Ok(p) => Ok(p.assignments().len()),
        Err(Error::Plan(e)) => Err(e),
        Err(other) => panic!("unexpected error {other:?}"),
    };
    let direct = advise(&frame, &c, &s.buffers, &AdviseOptions::default(), |_, _| {
        Verdict::Accept
    });
    let composed = advise(&frame, &c, &s.buffers, &compose_options(), |_, _| {
        Verdict::Accept
    });
    Outcome {
        plan,
        validate,
        direct,
        composed,
    }
}

fn plane_ids(a: &Advice) -> Vec<Option<u32>> {
    a.layers()
        .iter()
        .map(|l| match l.placement {
            Placement::Plane(x) => Some(x.plane.0),
            _ => None,
        })
        .collect()
}

/// Both planners accept: same placement count, advice is direct with no
/// blocker, and advice and plan agree on the plane of every layer.
fn assert_accepted(s: &Scene, count: usize) -> Vec<Option<u32>> {
    let o = run(s);
    assert_eq!(o.plan, Ok(count));
    assert_eq!(o.validate, Ok(count));
    for adv in [&o.direct, &o.composed] {
        let a = adv.as_ref().unwrap();
        assert!(a.is_direct());
        assert_eq!(a.promoted(), count);
        assert!(a
            .layers()
            .iter()
            .all(|l| l.blocker == Blocker::None && l.reasons == RejectReasons::NONE));
    }
    let ids = plane_ids(o.direct.as_ref().unwrap());
    assert_eq!(ids, plane_ids(o.composed.as_ref().unwrap()));
    // The plan the planner makes uses the same planes.
    let frame = Frame {
        output: OUT,
        layers: &s.layers,
    };
    let p = plan(&frame, &caps(), &s.buffers).unwrap();
    let planned: Vec<Option<u32>> = p.assignments().iter().map(|a| Some(a.plane.0)).collect();
    assert_eq!(planned, ids);
    ids
}

/// The planner (and `Engine::validate`) refuse with `err`.
fn assert_refused(o: &Outcome, err: PlanError) {
    assert_eq!(o.plan, Err(err));
    assert_eq!(o.validate, Err(err));
}

#[test]
fn one_full_screen_xrgb_goes_to_the_primary() {
    assert_eq!(assert_accepted(&full(XR24), 1), vec![Some(PRIMARY)]);
}

#[test]
fn full_screen_plus_overlay_uses_primary_then_first_overlay() {
    let s = full(XR24).add(Size::new(640, 400), XR24, overlay_rect());
    assert_eq!(assert_accepted(&s, 2), vec![Some(PRIMARY), Some(125)]);
}

// Alpha on the top layer: a plane alpha of 50 % on an XRGB8888 overlay, and a
// premultiplied ARGB8888 overlay. The planes model both (synthetic: the
// board run did not exercise alpha). No disagreement.
#[test]
fn alpha_on_the_top_layer_is_taken_by_an_overlay() {
    let plane_alpha = full(XR24)
        .add(Size::new(640, 400), XR24, overlay_rect())
        .last(|l| l.alpha = 0x8000);
    assert_eq!(
        assert_accepted(&plane_alpha, 2),
        vec![Some(PRIMARY), Some(125)]
    );
    let premul = full(XR24)
        .add(Size::new(640, 400), AR24, overlay_rect())
        .last(|l| l.blend = BlendMode::Premultiplied);
    assert_eq!(assert_accepted(&premul, 2), vec![Some(PRIMARY), Some(125)]);
    let both = full(XR24)
        .add(Size::new(640, 400), AR24, overlay_rect())
        .last(|l| {
            l.blend = BlendMode::Premultiplied;
            l.alpha = 0x4000;
        });
    assert_eq!(assert_accepted(&both, 2), vec![Some(PRIMARY), Some(125)]);
}

// 1..=6 layers, one format per layer (XR24, AR24, RG16, NV12, AB24, XR30; all
// in the observed list): every frame is accepted and placed on the primary
// and then the overlays in order. No disagreement.
#[test]
fn one_to_six_layers_with_mixed_formats() {
    let fmts = [
        XR24,
        AR24,
        PixelFormat::fourcc(b"RG16"),
        PixelFormat::NV12,
        PixelFormat::fourcc(b"AB24"),
        PixelFormat::fourcc(b"XR30"),
    ];
    let want = [PRIMARY, 125, 136, 147, 158, 169];
    for n in 1..=6usize {
        let mut s = full(fmts[0]);
        for (k, f) in fmts.iter().enumerate().take(n).skip(1) {
            let k32 = k as i32;
            s = s.add(
                Size::new(200, 120),
                *f,
                Rect::new(40 * k32, 60 * k32, 200, 120),
            );
        }
        let ids = assert_accepted(&s, n);
        let want: Vec<Option<u32>> = want[..n].iter().map(|id| Some(*id)).collect();
        assert_eq!(ids, want, "{n} layers");
    }
}

// A layer partly off screen (-100,800 640x400 on 1080x1080): the planner clips
// it exactly (source 100,0 540x280 at 0,800) and advice carries the same
// assignment. No disagreement.
#[test]
fn layer_partly_off_screen_is_clipped_on_a_plane() {
    let s = full(XR24).add(Size::new(640, 400), XR24, Rect::new(-100, 800, 640, 400));
    assert_accepted(&s, 2);
    let frame = Frame {
        output: OUT,
        layers: &s.layers,
    };
    let p = plan(&frame, &caps(), &s.buffers).unwrap();
    let a = p.assignments()[1];
    assert_eq!(a.source, Rect::new(100, 0, 540, 280));
    assert_eq!(a.destination, Rect::new(0, 800, 540, 280));
    let adv = run(&s).direct.unwrap();
    match adv.layers()[1].placement {
        Placement::Plane(x) => assert_eq!((x.source, x.destination), (a.source, a.destination)),
        other => panic!("{other:?}"),
    }
}

// Scaling: no plane of the observed topology scales (`scaling=false`), so an
// upscaled overlay (320x200 into 640x400) and a downscaled one (1280x800 into
// 640x400) are refused by the planner and `Engine::validate` with
// `NoPlane { layer: 1, reasons: SCALING }`.
//
// DISAGREEMENT, triage: expected by design. `advise` does not refuse a frame;
// it reports what it would compose (docs/advisory-planner-design.md §2.1 and
// §3.2): with a composition target the scaled layer is `Compose` with
// `Blocker::Static` and the `SCALING` reason, the primary layer stays on
// plane 89; without a target every layer is reported `Compose` and the
// unscaled layer 0 is `Blocker::Combination` ("some plane can take it
// alone"), which the planner confirms (the full-screen layer alone is
// accepted).
#[test]
fn scaled_layers_are_refused_by_plan_and_composed_by_advice() {
    for src in [Size::new(320, 200), Size::new(1280, 800)] {
        let s = full(XR24).add(src, XR24, overlay_rect());
        let o = run(&s);
        assert_refused(
            &o,
            PlanError::NoPlane {
                layer: 1,
                reasons: RejectReasons::SCALING,
            },
        );
        let direct = o.direct.unwrap();
        assert!(!direct.is_direct());
        assert_eq!(direct.compose_run(), None);
        assert_eq!(direct.promoted(), 0);
        let l = direct.layers();
        assert_eq!(
            (l[0].placement, l[0].blocker),
            (Placement::Compose, Blocker::Combination)
        );
        assert_eq!(l[0].reasons, RejectReasons::NONE);
        assert_eq!(
            (l[1].placement, l[1].blocker),
            (Placement::Compose, Blocker::Static)
        );
        assert_eq!(l[1].reasons, RejectReasons::SCALING);
        let composed = o.composed.unwrap();
        assert_eq!(composed.compose_run(), Some((1, 1)));
        assert_eq!(composed.promoted(), 1);
        assert_eq!(plane_ids(&composed), vec![Some(PRIMARY), None]);
        assert_eq!(composed.layers()[1].blocker, Blocker::Static);
        assert_eq!(composed.layers()[1].reasons, RejectReasons::SCALING);
    }
}

// More layers than planes. The table holds 16 planes (primary, 14 overlays,
// cursor 686) and `MAX_LAYERS` is 16, so 16 layers fill every plane, 17 and
// 18 hit the layer limit before any plane is looked at.
//
// Triage of the 16-layer frame: MODEL GAP, not a disagreement between advise
// and plan (both put the 16th layer on cursor 686). The planner reads a
// plane's zpos, formats and limits, not its kind (`bcm2712_cursor_use.rs`);
// the cursor model here has the overlay zpos range 1..=17 (synthetic), so it
// takes a 64x64 layer. A real vc4 cursor plane is limited in size and the
// board was not asked; a `TEST_ONLY` run decides.
//
// 17 and 18 layers: advise and plan agree (`TooManyLayers`, the same count);
// advice is an error, not a composition proposal, so no frame of this size
// can be reduced by composing (`AdviceError::TooManyLayers`, docs/advisory-planner-design.md §3.1).
#[test]
fn more_layers_than_planes() {
    let many = |n: usize| {
        let mut s = full(XR24);
        for k in 1..n {
            let k32 = k as i32;
            s = s.add(Size::new(64, 64), XR24, Rect::new(8 * k32, 8 * k32, 64, 64));
        }
        s
    };
    let ids = assert_accepted(&many(15), 15);
    assert_eq!(ids.last(), Some(&Some(268)));
    let ids = assert_accepted(&many(16), 16);
    assert_eq!(ids.last(), Some(&Some(CURSOR)));
    for n in [17usize, 18] {
        let o = run(&many(n));
        assert_refused(&o, PlanError::TooManyLayers { count: n });
        assert_eq!(
            o.direct.unwrap_err(),
            AdviceError::TooManyLayers { count: n }
        );
        assert_eq!(
            o.composed.unwrap_err(),
            AdviceError::TooManyLayers { count: n }
        );
    }
}

// A format no plane offers (fourcc `HWL0`, synthetic), on the top layer and on
// the bottom layer. The planner refuses with `NoPlane { reasons: FORMAT }` for
// the layer it cannot place.
//
// DISAGREEMENT, triage: expected by design (design §2.1, §3.2), as for
// scaling: advise returns a composition for the bad layer
// (`Blocker::Static`, `FORMAT`) and keeps the others on planes. On the
// bottom layer the surviving overlay layer moves to plane 125 (not the
// primary): the composition buffer takes the primary, so this is the
// advisory model, not a planner result.
#[test]
fn a_format_no_plane_offers() {
    let bad = PixelFormat::fourcc(b"HWL0");
    let top = full(XR24).add(Size::new(640, 400), bad, overlay_rect());
    let o = run(&top);
    let err = PlanError::NoPlane {
        layer: 1,
        reasons: RejectReasons::FORMAT,
    };
    assert_refused(&o, err);
    let direct = o.direct.unwrap();
    assert_eq!(
        direct
            .layers()
            .iter()
            .map(|l| l.blocker)
            .collect::<Vec<_>>(),
        vec![Blocker::Combination, Blocker::Static]
    );
    let composed = o.composed.unwrap();
    assert_eq!(composed.compose_run(), Some((1, 1)));
    assert_eq!(plane_ids(&composed), vec![Some(PRIMARY), None]);
    assert_eq!(composed.layers()[1].reasons, RejectReasons::FORMAT);

    let bottom = Scene::new()
        .add(SCREEN, bad, FULL)
        .add(Size::new(640, 400), XR24, overlay_rect());
    let o = run(&bottom);
    assert_refused(
        &o,
        PlanError::NoPlane {
            layer: 0,
            reasons: RejectReasons::FORMAT,
        },
    );
    let composed = o.composed.unwrap();
    assert_eq!(composed.compose_run(), Some((0, 0)));
    assert_eq!(plane_ids(&composed), vec![None, Some(125)]);
    assert_eq!(composed.layers()[0].blocker, Blocker::Static);
    assert_eq!(composed.layers()[0].reasons, RejectReasons::FORMAT);
    let direct = o.direct.unwrap();
    assert_eq!(
        direct
            .layers()
            .iter()
            .map(|l| l.blocker)
            .collect::<Vec<_>>(),
        vec![Blocker::Static, Blocker::Combination]
    );
}

// The capability table is the observed one: 16 planes, primary first with
// zpos fixed 0, overlays 125..=268, cursor last.
#[test]
fn the_table_matches_the_observed_topology() {
    let c = caps();
    assert_eq!(c.planes.len(), 16);
    let ids: Vec<u32> = c.planes.iter().map(|p| p.id.0).collect();
    assert_eq!(ids[0], PRIMARY);
    assert_eq!(ids[1..15], overlays()[..]);
    assert_eq!(ids[15], CURSOR);
    assert_eq!(c.planes[0].zpos, Zpos::Fixed(0));
    assert!(c.planes[1..]
        .iter()
        .all(|p| p.zpos == Zpos::Range { min: 1, max: 17 }));
    assert!(c
        .planes
        .iter()
        .all(|p| p.formats.len() == 32 && p.outputs == 1));
}
