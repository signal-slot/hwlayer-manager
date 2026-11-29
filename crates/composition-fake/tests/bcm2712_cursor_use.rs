//! Cursor-plane use by the planner on the recorded BCM2712 (Raspberry Pi 5,
//! HVS6) topology: when a layer lands on the extra per-CRTC plane and when it
//! does not.
//!
//! A MODEL, not a hardware result. The fixture below is copied (not shared)
//! from `bcm2712_hvs6.rs`: 56 kernel planes, 4 CRTCs, one primary per CRTC,
//! 16 shared overlays on CRTCs 1..=3, one extra plane per CRTC 1..=3 (646,
//! 657, 668) that the merged `bcm2712-plane-types` test pins as a cursor, and
//! the reachable-first cut of `keep_planes`. CRTC 2 (output 0 here) keeps
//! primary 83, overlays 107..=250 and the extra plane 657: 16 planes.
//! Whether the extra plane really is a cursor in the kernel is not shown
//! here; that is for the RPi5 session B (HVS Q5, remainder).
//!
//! Already covered elsewhere, not repeated: `bcm2712_hvs6.rs`
//! (`crtc2_reaches_18_planes_and_the_cut_keeps_16`, `plane_budget_on_crtc2`:
//! 15 layers on 15 distinct planes, never 657, the 16th is `LimitExceeded`),
//! `hvs_window_pressure.rs` (1..=16 windows on every topology, never a cursor
//! plane, commit count unchanged on refusal), `hvs5_extra_planes.rs` and
//! `bcm2711_hvs5.rs` (`cursor_plane_listed_last_does_not_take_the_first_layers`,
//! the HVS5 side).
//!
//! Pinned here, today's behaviour: the planner reads the plane's zpos, formats
//! and limits, not its kind. The recorded model gives the extra plane
//! `Zpos::Fixed(0)` like a primary, so small top layers, full-screen layers
//! and layers past the overlay budget never get it. Only when a what-if
//! variant gives the cursor plane an overlay-like zpos range does the planner
//! use it, and then it honours a `max_source` limit by assignment.

use composition_core::limits::MAX_PLANES;
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    ScaleLimits, Size, Zpos,
};
use composition_fake::FakeBackend;

const SCREEN: Size = Size::new(1920, 1080);

/// The 32 linear formats of the probe (`MAX_FORMATS` cut of the 45 listed).
const FORMATS: [&[u8; 4]; 32] = [
    b"XR24", b"AR24", b"AB24", b"XB24", b"RX24", b"RA24", b"BX24", b"BA24", b"RG16", b"BG16",
    b"AR15", b"XR15", b"RG24", b"BG24", b"YU16", b"YV16", b"YU24", b"YV24", b"YU12", b"YV12",
    b"NV12", b"NV21", b"NV16", b"NV61", b"XR30", b"AR30", b"AB30", b"XB30", b"RGB8", b"BGR8",
    b"XR12", b"AR12",
];

/// A kernel plane: id, kind, CRTC-index bit mask.
type Kernel = (u32, PlaneKind, u32);

/// The 56 kernel planes.
fn kernel_planes() -> Vec<Kernel> {
    let mut v: Vec<Kernel> = vec![(48, PlaneKind::Primary, 1 << 0)];
    v.push((67, PlaneKind::Primary, 1 << 1));
    v.push((83, PlaneKind::Primary, 1 << 2));
    v.push((95, PlaneKind::Primary, 1 << 3));
    v.extend((0..16).map(|n| (107 + 11 * n, PlaneKind::Overlay, 0b1110)));
    // 33 more CRTC-0-only planes (ids and types inferred), after the shared
    // overlays as the kernel lists by id.
    v.extend((0..33).map(|n| (283 + 11 * n, PlaneKind::Overlay, 1 << 0)));
    v.push((646, PlaneKind::Cursor, 1 << 1));
    v.push((657, PlaneKind::Cursor, 1 << 2));
    v.push((668, PlaneKind::Cursor, 1 << 3));
    v
}

/// Model of composition-drm `keep_planes`: reachable first, primaries, then
/// cursors, then overlays under the cut; survivors ordered reachable, primary,
/// overlay, cursor. Stable sorts.
fn keep(mut planes: Vec<Kernel>, reach: impl Fn(&Kernel) -> bool) -> Vec<Kernel> {
    let prio = |k: PlaneKind| match k {
        PlaneKind::Primary => 0,
        PlaneKind::Cursor => 1,
        PlaneKind::Overlay => 2,
    };
    planes.sort_by_key(|p| (!reach(p), prio(p.1)));
    planes.truncate(MAX_PLANES);
    let order = |k: PlaneKind| match k {
        PlaneKind::Primary => 0,
        PlaneKind::Overlay => 1,
        PlaneKind::Cursor => 2,
    };
    planes.sort_by_key(|p| (!reach(p), order(p.1)));
    planes
}

fn plane_caps(id: u32, kind: PlaneKind, outputs: u32) -> PlaneCaps {
    let mut plane = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs,
        zpos: match kind {
            PlaneKind::Overlay => Zpos::Range { min: 1, max: 17 },
            _ => Zpos::Fixed(0),
        },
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

/// Engine view with the given CRTC indices probed as outputs 0.. in order.
fn view(crtcs: &[u32], scaling: Option<ScaleLimits>) -> Capabilities {
    let mask_of = |p: &Kernel| {
        crtcs
            .iter()
            .enumerate()
            .filter(|(_, c)| p.2 & (1 << **c) != 0)
            .fold(0u32, |m, (i, _)| m | 1 << i)
    };
    let kept = keep(kernel_planes(), |p| mask_of(p) != 0);
    let mut caps = Capabilities::default();
    for i in 0..crtcs.len() {
        caps.outputs
            .push(OutputCaps {
                id: OutputId(i as u32),
                size: SCREEN,
                refresh_mhz: 60_000,
            })
            .unwrap();
    }
    for p in &kept {
        let mut plane = plane_caps(p.0, p.1, mask_of(p));
        plane.scaling = scaling;
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn engine(caps: Capabilities) -> Engine<FakeBackend> {
    Engine::new(FakeBackend::new(caps))
}

fn register(e: &mut Engine<FakeBackend>, n: u32, size: Size, format: PixelFormat) -> BufferId {
    let id = BufferId(n);
    e.register_buffer(
        id,
        BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.finish_write(id).unwrap();
    id
}

fn small(e: &mut Engine<FakeBackend>, n: u32) -> BufferId {
    register(e, n, Size::new(64, 64), PixelFormat::XRGB8888)
}

fn tile(b: BufferId, n: i32) -> Layer {
    Layer::new(
        b,
        Rect::new(0, 0, 64, 64),
        Rect::new(20 * n, 20 * n, 64, 64),
        n,
    )
}

fn tiles(e: &mut Engine<FakeBackend>, count: u32) -> Vec<Layer> {
    (0..count)
        .map(|n| {
            let b = small(e, 1 + n);
            tile(b, n as i32)
        })
        .collect()
}

const CURSOR: u32 = 657;
const RANGE: Zpos = Zpos::Range { min: 1, max: 17 };

/// The recorded view of CRTC 2, with the extra plane changed by `f` (a
/// what-if; the recorded model is `|_| {}`).
fn view_with(f: impl Fn(&mut PlaneCaps)) -> Capabilities {
    let base = view(&[2], None);
    let mut caps = Capabilities::default();
    for o in base.outputs.iter() {
        caps.outputs.push(*o).unwrap();
    }
    for p in base.planes.iter() {
        let mut p = *p;
        if p.id.0 == CURSOR {
            f(&mut p);
        }
        caps.planes.push(p).unwrap();
    }
    caps
}

fn layer_of(e: &mut Engine<FakeBackend>, n: u32, side: u32, dst: Rect, z: i32) -> Layer {
    let b = register(e, n, Size::new(side, side), PixelFormat::ARGB8888);
    Layer::new(b, Rect::new(0, 0, side, side), dst, z)
}

fn background(e: &mut Engine<FakeBackend>) -> Layer {
    let b = register(e, 1, SCREEN, PixelFormat::XRGB8888);
    Layer::new(
        b,
        Rect::new(0, 0, 1920, 1080),
        Rect::new(0, 0, 1920, 1080),
        0,
    )
}

fn full_screen_top(e: &mut Engine<FakeBackend>, z: i32) -> Layer {
    let b = register(e, 99, SCREEN, PixelFormat::ARGB8888);
    Layer::new(
        b,
        Rect::new(0, 0, 1920, 1080),
        Rect::new(0, 0, 1920, 1080),
        z,
    )
}

fn validate(e: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<Vec<u32>, Error> {
    e.validate(&Frame {
        output: OutputId(0),
        layers,
    })
    .map(|p| p.assignments().iter().map(|a| a.plane.0).collect())
}

#[test]
fn the_view_keeps_the_extra_plane_as_a_cursor_on_crtc2() {
    let caps = view(&[2], None);
    let c = caps.planes.iter().find(|p| p.id.0 == CURSOR).unwrap();
    assert_eq!(c.kind, PlaneKind::Cursor);
    assert_eq!(c.outputs, 1);
    assert_eq!(c.zpos, Zpos::Fixed(0));
    assert_eq!(caps.planes.len(), MAX_PLANES);
}

// A 64x64 or 128x128 top layer with free overlays goes to the first free
// overlay, not to the cursor plane.
#[test]
fn small_top_layer_with_free_overlays_does_not_get_the_cursor_plane() {
    for side in [64, 128] {
        let mut e = engine(view(&[2], None));
        let bg = background(&mut e);
        let top = layer_of(&mut e, 2, side, Rect::new(800, 400, side, side), 1);
        assert_eq!(validate(&mut e, &[bg, top]).unwrap(), [83, 107], "{side}");
    }
}

// What-if: the extra plane with an overlay-like zpos range. The planner does
// not look at the plane kind: the plane is last in the view, so it is used
// only when every earlier plane is taken.
#[test]
fn what_if_overlay_like_cursor_is_only_the_last_resort() {
    let mut e = engine(view_with(|p| p.zpos = RANGE));
    let bg = background(&mut e);
    let top = layer_of(&mut e, 2, 64, Rect::new(800, 400, 64, 64), 1);
    assert_eq!(validate(&mut e, &[bg, top]).unwrap(), [83, 107]);

    let mut e = engine(view_with(|p| p.zpos = RANGE));
    let layers = tiles(&mut e, 16);
    let ids = validate(&mut e, &layers).unwrap();
    assert_eq!(ids.len(), 16);
    assert_eq!(ids[15], CURSOR);
}

// A full-screen layer is not placed on the cursor plane when its caps refuse
// it. Recorded model: the cursor plane has fixed zpos 0, which cannot stack
// above the layers already placed.
#[test]
fn full_screen_top_layer_is_not_placed_on_the_cursor_plane() {
    let mut e = engine(view(&[2], None));
    let mut layers = tiles(&mut e, 15);
    assert!(!validate(&mut e, &layers).unwrap().contains(&CURSOR));
    layers.push(full_screen_top(&mut e, 15));
    let r = validate(&mut e, &layers);
    assert!(
        matches!(
            r,
            Err(Error::Plan(
                PlanError::LimitExceeded | PlanError::NoPlane { .. }
            ))
        ),
        "{r:?}"
    );
}

// What-if: an overlay-like extra plane that carries a source-size limit (as a
// cursor plane does). With 16 layers the planner puts a 64x64 layer on the
// cursor plane and moves the full-screen layer to the last overlay, so the
// limit is honoured by assignment, not by refusal.
#[test]
fn what_if_source_limited_cursor_never_takes_the_full_screen_layer() {
    let mut e = engine(view_with(|p| {
        p.zpos = RANGE;
        p.max_source = Some(Size::new(256, 256));
    }));
    let mut layers = tiles(&mut e, 15);
    layers.push(full_screen_top(&mut e, 15));
    let plan = e
        .validate(&Frame {
            output: OutputId(0),
            layers: &layers,
        })
        .unwrap();
    let on = |layer: usize| {
        plan.assignments()
            .iter()
            .find(|a| a.layer == layer)
            .unwrap()
            .plane
            .0
    };
    assert_eq!(on(15), 250, "the full-screen layer takes the last overlay");
    assert_eq!(on(14), CURSOR, "a 64x64 layer takes the cursor plane");
}

// Past the overlay budget, recorded model: the extra layer does not take the
// cursor plane. The planner refuses the frame and commits nothing; the caller
// composes the overflow (as in hvs_window_pressure.rs) and the fitting frame
// commits.
#[test]
fn past_the_overlay_budget_the_layer_falls_back_to_composition() {
    let mut e = engine(view(&[2], None));
    let layers = tiles(&mut e, 16);
    let r = e.present(&Frame {
        output: OutputId(0),
        layers: &layers,
    });
    assert!(matches!(r, Err(Error::Plan(_))), "{r:?}");
    assert_eq!(e.backend().commit_count(), 0);
    assert!(!validate(&mut e, &layers[..15]).unwrap().contains(&CURSOR));
    e.present(&Frame {
        output: OutputId(0),
        layers: &layers[..15],
    })
    .unwrap();
    assert_eq!(e.backend().commit_count(), 1);
}
