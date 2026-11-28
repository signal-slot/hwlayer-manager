//! SoW §3.3 / §1 Objective 5 on the DRM backend's capability and validation
//! path, from a recorded profile, with no device.
//!
//! Evidence class: host test on recorded data (NanoPC-T6 probe, observed
//! 2026-11-27, `tests/data/rk3588/probe-raw-2026-11-27.txt`). It is not
//! milestone or hardware evidence.
//!
//! Scope. `DrmBackend` cannot be built without a DRM fd, so `capabilities()`
//! and the commit and event paths (`commit`, `poll_event`, latch events,
//! device loss, `TEST_ONLY` final check) are not run here. What the recorded
//! path allows is tested: the loader's `Capabilities` (what the backend's
//! `capabilities()` returns after `DriverProfile::apply`) and the core
//! planner, which is the validation the backend runs before any commit.
//! Validation is a pure function of (frame, caps, buffer lookup): there is
//! no backend handle in it, so "no commit before validation succeeds" holds
//! structurally; the side-effect test checks the inputs are unchanged and
//! the result repeatable.

mod common;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId, PixelFormat, PlanError,
    PlaneKind, Rect, RejectReasons, Size, Zpos,
};
use composition_drm::DriverProfile;

const PROBE: &str = include_str!("data/rk3588/probe-raw-2026-11-27.txt");
const SCREEN: Rect = Rect::new(0, 0, 1920, 1080);
const OUT: OutputId = OutputId(81);

const LINEAR_XR24: BufferId = BufferId(1);
const LINEAR_NV12: BufferId = BufferId(2);
const UNLISTED: BufferId = BufferId(3);

#[derive(Clone, Copy)]
struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let format = match buffer {
            LINEAR_XR24 => PixelFormat::XRGB8888,
            LINEAR_NV12 => PixelFormat::NV12,
            // Listed by no plane of the recording.
            UNLISTED => PixelFormat::fourcc(b"ZZZZ"),
            _ => return None,
        };
        Some(BufferInfo {
            size: Size::new(1920, 1080),
            format,
            modifier: Modifier::LINEAR,
        })
    }
}

fn caps() -> Capabilities {
    let mut caps = recorded::load(PROBE).expect("probe loads").caps;
    DriverProfile::Generic.apply(&mut caps);
    caps
}

fn run(caps: &Capabilities, layers: &[Layer]) -> Result<composition_core::Plan, PlanError> {
    plan(
        &Frame {
            output: OUT,
            layers,
        },
        caps,
        &Buffers,
    )
}

fn no_plane(result: Result<composition_core::Plan, PlanError>) -> RejectReasons {
    match result {
        Err(PlanError::NoPlane { reasons, .. }) => reasons,
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

#[test]
fn capabilities_describe_the_recorded_planes_and_output() {
    let caps = caps();
    assert_eq!(caps.outputs.len(), 1);
    let out = caps.outputs.as_slice()[0];
    assert_eq!(out.id, OUT);
    assert_eq!(out.size, Size::new(1920, 1080));
    assert_eq!(out.refresh_mhz, 60_000);

    let mut ids: Vec<u32> = caps.planes.iter().map(|p| p.id.0).collect();
    ids.sort_unstable();
    assert_eq!(ids, [33, 39, 45, 51, 57, 63, 69, 75]);
    let primaries = caps
        .planes
        .iter()
        .filter(|p| p.kind == PlaneKind::Primary)
        .count();
    assert_eq!(primaries, 2);
    for p in caps.planes.iter() {
        assert_eq!(p.zpos, Zpos::Range { min: 0, max: 7 });
        assert!(!p.formats.is_empty());
        // Plane 39 reaches no output (recorded mask 0b0).
        assert_eq!(p.outputs != 0, p.id.0 != 39, "plane {}", p.id.0);
    }
}

#[test]
fn supported_frame_validates_to_a_plan() {
    let caps = caps();
    let small = Rect::new(0, 0, 640, 360);
    let layers = [
        Layer::new(LINEAR_XR24, SCREEN, SCREEN, 0),
        Layer::new(LINEAR_NV12, small, small, 1),
    ];
    let p = run(&caps, &layers).expect("recorded caps accept this frame");
    assert_eq!(p.assignments().len(), 2);
    for a in p.assignments() {
        let plane = caps.planes.iter().find(|pl| pl.id == a.plane).unwrap();
        assert_ne!(plane.outputs & 1, 0, "assigned plane reaches the output");
        assert!(matches!(plane.zpos, Zpos::Range { min, max } if (min..=max).contains(&a.zpos)));
    }
}

#[test]
fn unsupported_format_is_rejected() {
    let reasons = no_plane(run(&caps(), &[Layer::new(UNLISTED, SCREEN, SCREEN, 0)]));
    assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
}

#[test]
fn unsupported_scaling_is_rejected() {
    // The recorded planes claim no scaling: a 2x upscale has no plane.
    let half = Rect::new(0, 0, 960, 540);
    let reasons = no_plane(run(&caps(), &[Layer::new(LINEAR_XR24, half, SCREEN, 0)]));
    assert!(reasons.contains(RejectReasons::SCALING), "{reasons:?}");
}

#[test]
fn zpos_outside_the_recorded_range_is_rejected() {
    // Narrow every plane to one fixed position: two layers cannot be
    // stacked (a tightened copy of the recorded caps, not a recording).
    let mut caps = caps();
    for p in caps.planes.as_mut_slice() {
        p.zpos = Zpos::Fixed(0);
    }
    let layers = [
        Layer::new(LINEAR_XR24, SCREEN, SCREEN, 0),
        Layer::new(LINEAR_XR24, SCREEN, SCREEN, 1),
    ];
    assert!(matches!(
        run(&caps, &layers),
        Err(PlanError::NoPlane { layer: 1, .. })
    ));
    // One layer still fits, so the rejection is the stacking, not the data.
    assert!(run(&caps, &layers[..1]).is_ok());
}

#[test]
fn validation_leaves_no_side_effects() {
    let caps = caps();
    let before = caps;
    let layers = [Layer::new(LINEAR_XR24, SCREEN, SCREEN, 0)];
    let first = run(&caps, &layers).unwrap();
    let second = run(&caps, &layers).unwrap();
    assert_eq!(caps.planes.as_slice(), before.planes.as_slice());
    assert_eq!(caps.outputs.as_slice(), before.outputs.as_slice());
    assert_eq!(first.assignments(), second.assignments());
    // A rejected frame in between changes nothing either.
    let _ = run(&caps, &[Layer::new(UNLISTED, SCREEN, SCREEN, 0)]);
    assert_eq!(
        run(&caps, &layers).unwrap().assignments(),
        first.assignments()
    );
}
