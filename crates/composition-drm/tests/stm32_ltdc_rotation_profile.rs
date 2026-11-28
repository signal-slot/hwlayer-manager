#![forbid(unsafe_code)]
//! Host test of how `DriverProfile::Stm32Ltdc` treats the transform
//! property of plane 34 (the LTDC primary). Host only: no board access, no
//! hardware claim.
//!
//! Tags: *read from source* = `docs/stm32mp257-ltdc-transform-source.md`
//! (`ltdc.c` of the ST `v6.6-stm32mp` tree); *inferred* = concluded.
//! Defect note: `docs/stm32mp257-plane34-rotation-defect.md`.
//!
//! Fixture: the KMS description as discovery would report it for the
//! `ltdc.c:2263-2276` and `2311-2314` masks (read from source): plane 34
//! advertises 0/90/180/270 plus reflect-x and reflect-y, planes 42 and 49
//! only 0 plus the reflections.
//!
//! Disagreement with the source baseline (read from source, section 3 of the
//! baseline): on this board the primary offers 90/270 but a committed
//! 90/270 reaches the rotator code (`ltdc.c:1738-1753`) with no
//! `rotation-memory` (null `rot_mem`, inferred). The profile does not strip
//! them (`profile.rs`, the `Stm32Ltdc` arm of `apply` never writes
//! `transforms`), so the planner may place a 90/270 layer on plane 34. The
//! ignored test below states the baseline-correct behaviour.

use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Transform, Zpos,
};
use composition_drm::DriverProfile;

const OUT: OutputId = OutputId(0);
const BUF: BufferId = BufferId(1);
const SIDE: Rect = Rect::new(0, 0, 1080, 1080);

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        (buffer == BUF).then(|| BufferInfo {
            size: Size::new(1080, 1080),
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

const ALL: [Transform; 6] = [
    Transform::Normal,
    Transform::Rotate90,
    Transform::Rotate180,
    Transform::Rotate270,
    Transform::FlipH,
    Transform::FlipV,
];

fn mask(list: &[Transform]) -> u8 {
    list.iter().fold(0, |m, t| m | t.mask())
}

fn board() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind, transforms) in [
        (34, PlaneKind::Primary, mask(&ALL)),
        (
            42,
            PlaneKind::Overlay,
            mask(&[Transform::Normal, Transform::FlipH, Transform::FlipV]),
        ),
        (
            49,
            PlaneKind::Overlay,
            mask(&[Transform::Normal, Transform::FlipH, Transform::FlipV]),
        ),
    ] {
        let mut plane = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: 1,
            plane_alpha: true,
            blend_modes: BlendMode::Premultiplied.mask(),
            transforms,
            zpos: Zpos::Range { min: 0, max: 2 },
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::ARGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn profiled() -> Capabilities {
    let mut caps = board();
    DriverProfile::Stm32Ltdc.apply(&mut caps);
    caps
}

/// Which plane a single full-output layer with `transform` lands on, or
/// `None` if the planner refuses it.
fn placed_on(caps: &Capabilities, transform: Transform) -> Option<u32> {
    let mut layer = Layer::new(BUF, SIDE, SIDE, 0);
    layer.transform = transform;
    layer.blend = BlendMode::Coverage;
    let frame = Frame {
        output: OUT,
        layers: &[layer],
    };
    let plan = plan(&frame, caps, &Buffers).ok()?;
    plan.assignments().first().map(|a| a.plane.0)
}

/// Today: the profile leaves every plane's transform mask as KMS reported
/// it, so plane 34 keeps 90 and 270 (inferred from the profile code).
#[test]
fn profile_keeps_plane_34_mask_as_reported() {
    let before = board();
    let after = profiled();
    for (a, b) in before.planes.as_slice().iter().zip(after.planes.as_slice()) {
        assert_eq!(a.transforms, b.transforms, "{:?}", a.id);
    }
    let plane34 = after.planes.as_slice()[0];
    assert_eq!(plane34.id, PlaneId(34));
    for t in ALL {
        assert_ne!(plane34.transforms & t.mask(), 0, "{t:?}");
    }
}

/// Today: every transform the primary advertises is accepted and, being the
/// only plane that advertises 90/180/270, plane 34 takes those layers.
#[test]
fn rotations_land_on_plane_34_today() {
    let caps = profiled();
    assert_eq!(placed_on(&caps, Transform::Rotate90), Some(34));
    assert_eq!(placed_on(&caps, Transform::Rotate180), Some(34));
    assert_eq!(placed_on(&caps, Transform::Rotate270), Some(34));
}

/// Today: reflections are accepted on a plane (overlays advertise them too,
/// so the plane chosen is not pinned), and no transform is refused.
#[test]
fn reflections_and_normal_are_accepted_today() {
    let caps = profiled();
    for t in [Transform::Normal, Transform::FlipH, Transform::FlipV] {
        assert!(placed_on(&caps, t).is_some(), "{t:?}");
    }
}

/// Today: with plane 34 not advertising 90/270 (a KMS that omitted them) the
/// profile adds nothing back, so those layers are refused.
#[test]
fn profile_does_not_add_rotations_back() {
    let mut caps = board();
    caps.planes.as_mut_slice()[0].transforms = mask(&[
        Transform::Normal,
        Transform::Rotate180,
        Transform::FlipH,
        Transform::FlipV,
    ]);
    DriverProfile::Stm32Ltdc.apply(&mut caps);
    assert_eq!(placed_on(&caps, Transform::Rotate90), None);
    assert_eq!(placed_on(&caps, Transform::Rotate270), None);
    assert!(placed_on(&caps, Transform::Rotate180).is_some());
}

/// Baseline-correct behaviour (read from source, baseline section 3: no
/// `rotation-memory` on this board, 90/270 hit `ltdc.c:1753`): the profile
/// should not let a 90/270 layer onto plane 34. Fails today.
#[test]
#[ignore = "awaits session-c-pictures"]
fn baseline_correct_plane_34_refuses_90_and_270() {
    let caps = profiled();
    let plane34 = caps.planes.as_slice()[0];
    assert_eq!(plane34.transforms & Transform::Rotate90.mask(), 0);
    assert_eq!(plane34.transforms & Transform::Rotate270.mask(), 0);
    assert_eq!(placed_on(&caps, Transform::Rotate90), None);
    assert_eq!(placed_on(&caps, Transform::Rotate270), None);
    // 180 is reflect-x + reflect-y, no rotator (baseline section 2).
    assert_ne!(plane34.transforms & Transform::Rotate180.mask(), 0);
}
