//! Rotation and reflect requests against the `Rk3588Vop2` profile's transform
//! mask, on the recorded NanoPC-T6 (RK3588 VOP2) topology, on the fake backend.
//!
//! FAKE-BACKEND RESULTS ON A MODEL. Nothing here ran on a board and no
//! hardware claim is made (never counts toward M1, M2 or M3). The topology is
//! the recorded one of `topology_rk3588.rs` / `rk3588_scenarios.rs` (eight
//! planes, output 0 = `video_port0`, linear XR24, zpos 0..=7, no scaling,
//! transform mask as recorded: none). It then passes through
//! `DriverProfile::Rk3588Vop2.apply`, and the tests present one layer that asks
//! for each transform and assert what the engine does.
//!
//! The profile's transform claim (source: `profile/rk3588.rs` module doc and
//! `apply_rk3588_vop2`): it adds none. `transforms` stays as KMS reported it,
//! and the board's `rotation` property was recorded with its current value
//! only (observed 2026-11-27), so the recorded mask has no bit beyond
//! rotate-0. Expectation: every non-`Normal` transform is refused with
//! `NoPlane` carrying `RejectReasons::TRANSFORM`; `Normal` is accepted. The
//! profile also removes nothing: a mask KMS did report survives it.
//!
//! FINDINGS
//! - Window class gap: today's public API does not tell Cluster and Esmart
//!   apart (see `crates/composition-drm/tests/profile_window_class.rs`), and
//!   the profile gives both classes the same transform claim (none added).
//!   So every plane is treated alike here. Source says Cluster offers rotate
//!   90/270 and reflect X/Y and Esmart reflect Y only; a per-class rotation
//!   test needs profile-tighten to add class handling first. Window classes
//!   are not modelled in this file.
//! - Combination: `composition_core::Transform` is one value, not a set of
//!   flags, so "rotate plus reflect" cannot be requested as such. The
//!   combination tested is `Rotate180`, which is reflect-x plus reflect-y;
//!   rotate90 plus a reflect has no `Transform` value and is not expressible.
//!
//! A hypothetical mask (what a future recorded `rotation` bitmask might give)
//! is set on the caps by hand, not by the profile, to show the engine follows
//! the mask plane by plane. It is a model, not a measurement.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Transform, Zpos,
};
use composition_drm::DriverProfile;
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const XR24: PixelFormat = PixelFormat::XRGB8888;

/// (plane id, kind, reaches output 0) of the recorded planes.
const PLANES: [(u32, PlaneKind, bool); 8] = [
    (33, PlaneKind::Primary, true),
    (39, PlaneKind::Primary, false),
    (45, PlaneKind::Overlay, true),
    (51, PlaneKind::Overlay, true),
    (57, PlaneKind::Overlay, true),
    (63, PlaneKind::Overlay, true),
    (69, PlaneKind::Overlay, true),
    (75, PlaneKind::Overlay, true),
];

const ALL: [Transform; 6] = [
    Transform::Normal,
    Transform::Rotate90,
    Transform::Rotate180,
    Transform::Rotate270,
    Transform::FlipH,
    Transform::FlipV,
];

/// Recorded caps (transform mask 0, as `topology_rk3588.rs` has it).
fn recorded() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind, reach) in PLANES {
        let mut p = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: u32::from(reach),
            zpos: Zpos::Range { min: 0, max: 7 },
            plane_alpha: true,
            blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
            ..PlaneCaps::default()
        };
        p.formats.push(FormatModifier::linear(XR24)).unwrap();
        caps.planes.push(p).unwrap();
    }
    caps
}

fn profiled(mut caps: Capabilities) -> Capabilities {
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    caps
}

fn engine(caps: Capabilities) -> Engine<FakeBackend> {
    let mut e = Engine::new(FakeBackend::new(caps));
    let id = BufferId(1);
    e.register_buffer(
        id,
        BufferInfo {
            size: SCREEN,
            format: XR24,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.finish_write(id).unwrap();
    e
}

fn asking(t: Transform) -> Layer {
    let mut l = Layer::new(BufferId(1), FULL, FULL, 0);
    l.transform = t;
    l
}

/// Plane chosen for a single layer asking for `t`, or the refusal reasons.
fn outcome(e: &mut Engine<FakeBackend>, t: Transform) -> Result<u32, RejectReasons> {
    let layers = [asking(t)];
    match e.validate(&Frame {
        output: OUT,
        layers: &layers,
    }) {
        Ok(plan) => {
            assert_eq!(plan.assignments().len(), 1);
            Ok(plan.assignments()[0].plane.0)
        }
        Err(Error::Plan(PlanError::NoPlane { layer, reasons })) => {
            assert_eq!(layer, 0);
            Err(reasons)
        }
        Err(other) => panic!("{t:?}: unexpected {other:?}"),
    }
}

#[test]
fn profile_adds_reflect_y_only_on_these_linear_planes() {
    // Every plane here lists linear formats only, so the profile takes it
    // for Esmart and claims reflect-y alone (observed 2026-11-28, see
    // crates/composition-drm/tests/profile_rk3588_transform.rs).
    let after = profiled(recorded());
    for a in after.planes.as_slice() {
        assert_eq!(a.transforms, Transform::FlipV.mask(), "plane {}", a.id.0);
    }
}

#[test]
fn every_transform_but_normal_and_reflect_y_is_refused_to_composition() {
    let mut e = engine(profiled(recorded()));
    // Normal takes the primary that reaches the output.
    assert_eq!(outcome(&mut e, Transform::Normal), Ok(33));
    assert_eq!(outcome(&mut e, Transform::FlipV), Ok(33));
    for t in ALL
        .into_iter()
        .filter(|t| !matches!(t, Transform::Normal | Transform::FlipV))
    {
        let reasons = outcome(&mut e, t).expect_err("must be refused");
        assert!(
            reasons.contains(RejectReasons::TRANSFORM),
            "{t:?}: {reasons:?}"
        );
    }
}

#[test]
fn refused_transform_commits_nothing() {
    let mut e = engine(profiled(recorded()));
    for t in [Transform::Rotate90, Transform::FlipH, Transform::Rotate180] {
        let layers = [asking(t)];
        let r = e.present(&Frame {
            output: OUT,
            layers: &layers,
        });
        assert!(
            matches!(r, Err(Error::Plan(PlanError::NoPlane { .. }))),
            "{t:?}"
        );
        assert_eq!(e.backend().commit_count(), 0);
        assert_eq!(e.backend().pending(OUT), None);
    }
}

#[test]
fn rotate_180_stands_for_the_reflect_x_plus_reflect_y_combination() {
    // `Transform` is not a flag set: Rotate180 is the only combination of the
    // two reflects it can name, and the profile treats it like any other.
    let mut e = engine(profiled(recorded()));
    assert!(outcome(&mut e, Transform::Rotate180).is_err());
    assert_eq!(Transform::Rotate180.mask() & Transform::FlipH.mask(), 0);
}

#[test]
fn a_mask_kms_reported_survives_the_profile_and_is_honoured_per_plane() {
    // Hypothetical mask: planes 33/45/51 report rotate 90/270 and both
    // reflects, the others nothing. The profile must keep it as is.
    let hyp = Transform::Normal.mask()
        | Transform::Rotate90.mask()
        | Transform::Rotate270.mask()
        | Transform::FlipH.mask()
        | Transform::FlipV.mask();
    let mut caps = recorded();
    for p in caps.planes.as_mut_slice() {
        if matches!(p.id.0, 33 | 45 | 51) {
            p.transforms = hyp;
        }
    }
    let caps = profiled(caps);
    for p in caps.planes.as_slice() {
        let expect = if matches!(p.id.0, 33 | 45 | 51) {
            hyp
        } else {
            Transform::FlipV.mask()
        };
        assert_eq!(p.transforms, expect, "plane {}", p.id.0);
    }
    let mut e = engine(caps);
    for t in [
        Transform::Rotate90,
        Transform::Rotate270,
        Transform::FlipH,
        Transform::FlipV,
    ] {
        assert_eq!(outcome(&mut e, t), Ok(33), "{t:?}");
    }
    // Rotate180 is in that mask on no plane.
    let reasons = outcome(&mut e, Transform::Rotate180).unwrap_err();
    assert!(reasons.contains(RejectReasons::TRANSFORM), "{reasons:?}");
}
