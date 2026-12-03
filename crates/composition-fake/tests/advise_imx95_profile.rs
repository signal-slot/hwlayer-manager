//! `composition_core::advise` on i.MX95 scenes, compared with the planner
//! where `advise_vs_plan.rs` relations allow. MODEL results on the host, not
//! hardware results: nothing here was run on a board.
//!
//! Sources of the data (nothing new is recorded; no fixture is added):
//! * plane ids, kinds, 13 formats (linear), zpos 0..5, plane alpha, three
//!   blend modes, no rotation, output 1280x800 @ 59.993 Hz, plane 42 reaching
//!   no output: observed on the board 2026-11-28 in
//!   `docs/imx95-probe-2026-11-28.txt` (also written out in
//!   `tools/liftoff-crosscheck/topologies/imx95-observed.xcheck`);
//! * scaling (upscale 2048x, no downscale), `max_source` 8192x8192 and the
//!   resource groups ANY=6, SCALED|YUV=4, SCALED_H=1, SCALED_V=1: copied by
//!   hand from `DriverProfile::Imx95Dpu::apply` (crates/composition-drm
//!   `src/profile.rs`), which is read from source (NXP linux-imx dpu95,
//!   `docs/imx95-dpu-planes-source.md`), not observed. `composition-fake` has
//!   `composition-drm` only as a dev-dependency for an example, and this test
//!   does not use it (as `advise_random_scenes.rs`), so a change there is not
//!   followed here;
//! * the two-plane scene (full-screen layer on plane 31, 640x400 layer at
//!   320,200 on plane 51): the layout the M1 harness reported on the board
//!   2026-11-27 (`docs/m1-imx95/logs/two-planes.log`). Here the board's
//!   result is not reproduced; only the planner/advice relation is checked.
//!
//! Where the planner and `advise` are compared, the relations are those of
//! `advise_vs_plan.rs`: an accepted frame gives direct advice; a refused
//! layer is composed with a matching blocker.

use composition_core::planner::plan;
use composition_core::{
    advise, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, FormatModifier, Frame, Layer, LayerTraits, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, ResourceGroup,
    ScaleLimits, Size, Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1280, 800);
const XR24: PixelFormat = PixelFormat::XRGB8888;
/// Planes of CRTC 39 in probe order: primary 31, overlays 51..83.
const REACHABLE: [u32; 6] = [31, 51, 59, 67, 75, 83];

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 59_993,
        })
        .unwrap();
    let codes: [&[u8; 4]; 13] = [
        b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"YUYV",
        b"UYVY", b"NV12", b"NV21",
    ];
    // Probe: plane 42 is the second CRTC's primary and reaches no output.
    for (id, kind, outputs) in [
        (31, PlaneKind::Primary, 1),
        (42, PlaneKind::Primary, 0),
        (51, PlaneKind::Overlay, 1),
        (59, PlaneKind::Overlay, 1),
        (67, PlaneKind::Overlay, 1),
        (75, PlaneKind::Overlay, 1),
        (83, PlaneKind::Overlay, 1),
    ] {
        let mut p = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs,
            zpos: Zpos::Range { min: 0, max: 5 },
            plane_alpha: true,
            blend_modes: BlendMode::Opaque.mask()
                | BlendMode::Premultiplied.mask()
                | BlendMode::Coverage.mask(),
            // Profile (read from source).
            scaling: Some(ScaleLimits {
                max_upscale: 2048 << 16,
                max_downscale: 1 << 16,
            }),
            max_source: Some(Size::new(8192, 8192)),
            ..PlaneCaps::default()
        };
        for c in codes {
            p.formats
                .push(FormatModifier::linear(PixelFormat::fourcc(c)))
                .unwrap();
        }
        caps.planes.push(p).unwrap();
    }
    let all = (1u32 << caps.planes.len()) - 1;
    for (consumers, capacity) in [
        (LayerTraits::ANY, 6),
        (LayerTraits::SCALED.union(LayerTraits::YUV), 4),
        (LayerTraits::SCALED_H, 1),
        (LayerTraits::SCALED_V, 1),
    ] {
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

fn info(size: Size, format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size,
        format,
        modifier: Modifier::LINEAR,
    }
}

fn opts() -> AdviseOptions {
    AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    }
}

/// Planner verdict and advice for one frame, with the shared relations
/// checked. Returns (planner accepted, advice).
fn run(layers: &[Layer], buffers: &Buffers) -> (bool, composition_core::Advice) {
    let c = caps();
    let frame = Frame {
        output: OUT,
        layers,
    };
    let verdict = plan(&frame, &c, buffers);
    let advice = advise(&frame, &c, buffers, &opts(), |_, _| Verdict::Accept).unwrap();
    assert_eq!(advice.layers().len(), layers.len());
    let mut used = Vec::new();
    for l in advice.layers() {
        if let Placement::Plane(a) = l.placement {
            assert!(
                REACHABLE.contains(&a.plane.0),
                "plane {} unreachable",
                a.plane.0
            );
            used.push(a.plane.0);
        }
    }
    let n = used.len();
    used.sort_unstable();
    used.dedup();
    assert_eq!(used.len(), n, "a plane is used twice");
    match &verdict {
        Ok(p) => {
            assert!(advice.is_direct());
            assert_eq!(advice.promoted(), p.assignments().len());
            assert!(advice.layers().iter().all(|l| l.blocker == Blocker::None));
        }
        Err(_) => assert!(!advice.is_direct()),
    }
    (verdict.is_ok(), advice)
}

fn full(n: u32) -> Layer {
    Layer::new(
        BufferId(n),
        Rect::new(0, 0, 1280, 800),
        Rect::new(0, 0, 1280, 800),
        n as i32,
    )
}

fn bufs(n: u32, size: Size, format: PixelFormat) -> Buffers {
    Buffers((1..=n).map(|i| (BufferId(i), info(size, format))).collect())
}

#[test]
fn m1_two_plane_scene() {
    let mut top = Layer::new(
        BufferId(2),
        Rect::new(0, 0, 640, 400),
        Rect::new(320, 200, 640, 400),
        1,
    );
    top.blend = BlendMode::Opaque;
    let layers = [full(1), top];
    let buffers = Buffers(vec![
        (BufferId(1), info(SCREEN, XR24)),
        (BufferId(2), info(Size::new(640, 400), XR24)),
    ]);
    let (accepted, advice) = run(&layers, &buffers);
    assert!(accepted);
    assert!(advice.is_direct() && advice.compose().is_none());
    assert_eq!(advice.promoted(), 2);
    // Two distinct planes; z-order is kept (bottom layer's zpos below top's).
    let z: Vec<i32> = advice
        .layers()
        .iter()
        .map(|l| match l.placement {
            Placement::Plane(a) => a.zpos,
            other => panic!("not on a plane: {other:?}"),
        })
        .collect();
    assert!(z[0] < z[1], "zpos {z:?}");
}

#[test]
fn more_layers_than_planes() {
    // Six planes reach the output (ANY=6); seven layers cannot all be direct.
    let layers: Vec<Layer> = (1..=7).map(full).collect();
    let buffers = bufs(7, SCREEN, XR24);
    let (accepted, advice) = run(&layers, &buffers);
    assert!(!accepted);
    assert!(advice.compose().is_some());
    assert!(advice.promoted() <= 6);
    // The composition target takes a plane, so at most five layers stay direct.
    assert!(advice.promoted() <= 5, "promoted {}", advice.promoted());
    // Six layers are accepted by the planner and give direct advice.
    let (accepted6, advice6) = run(&layers[..6], &bufs(6, SCREEN, XR24));
    assert!(accepted6 && advice6.is_direct());
}

#[test]
fn unsupported_format() {
    let mut buffers = bufs(3, SCREEN, XR24);
    buffers.0[1].1.format = PixelFormat::fourcc(b"HWL0");
    let layers: Vec<Layer> = (1..=3).map(full).collect();
    let (accepted, advice) = run(&layers, &buffers);
    assert!(!accepted);
    let l = advice.layers();
    assert_eq!(l[1].placement, Placement::Compose);
    assert_eq!(l[1].blocker, Blocker::Static);
    assert!(matches!(
        plan(
            &Frame {
                output: OUT,
                layers: &layers[1..2]
            },
            &caps(),
            &Buffers(vec![(BufferId(2), buffers.0[1].1)])
        ),
        Err(PlanError::NoPlane { .. })
    ));
}

#[test]
fn scaling_up_down_and_resource_groups() {
    // 2x upscale: the profile allows it.
    let mut up = full(1);
    up.source = Rect::new(0, 0, 640, 400);
    let (accepted, advice) = run(&[up], &bufs(1, Size::new(640, 400), XR24));
    assert!(accepted && advice.is_direct());

    // 2x downscale: the profile has no downscale (max_downscale = 1x).
    let mut down = full(1);
    down.source = Rect::new(0, 0, 2560, 1600);
    let buffers = bufs(1, Size::new(2560, 1600), XR24);
    let (accepted, advice) = run(&[down], &buffers);
    assert!(!accepted);
    assert_eq!(advice.layers()[0].placement, Placement::Compose);
    assert_eq!(advice.layers()[0].blocker, Blocker::Static);

    // Both scalers are single (SCALED_H, SCALED_V capacity 1): two scaled
    // layers cannot both be direct. Whether the planner agrees is what
    // `run` asserts; the advice must not promote both.
    let mut a = full(1);
    a.source = Rect::new(0, 0, 640, 400);
    let mut b = full(2);
    b.source = Rect::new(0, 0, 640, 400);
    let buffers = bufs(2, Size::new(640, 400), XR24);
    let (accepted, advice) = run(&[a, b], &buffers);
    assert!(!accepted);
    assert!(advice.promoted() < 2);
}

#[test]
fn layer_partly_off_screen() {
    // Layer 1 extends past the right and bottom edge; the board's M1 `combos`
    // run accepted a partly off-screen layer (docs/m1-imx95-report.md), which
    // is not asserted here: only that advise and the planner agree and what the
    // clip looks like.
    let mut l = Layer::new(
        BufferId(1),
        Rect::new(0, 0, 640, 400),
        Rect::new(960, 600, 640, 400),
        0,
    );
    l.blend = BlendMode::Opaque;
    let buffers = bufs(1, Size::new(640, 400), XR24);
    let (accepted, advice) = run(&[l], &buffers);
    // The planner clips the layer to the output exactly (1:1 here), so it
    // stays on a plane with the visible part only.
    assert!(accepted);
    match advice.layers()[0].placement {
        Placement::Plane(a) => {
            assert_eq!(a.destination, Rect::new(960, 600, 320, 200));
            assert_eq!(a.source, Rect::new(0, 0, 320, 200));
        }
        other => panic!("not on a plane: {other:?}"),
    }
}
