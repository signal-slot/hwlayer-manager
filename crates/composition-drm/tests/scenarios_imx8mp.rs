//! Host prediction of the SoW §10 scenarios A1-A6 on the recorded
//! Armadillo-X2 (i.MX8M Plus, `imx-lcdifv3`), planned with
//! `DriverProfile::Imx8mpLcdifv3`.
//!
//! This is a prediction by the planner on recorded capabilities. It claims
//! no hardware result: whether the board commits these frames, and what the
//! picture shows, is for the board session.
//!
//! Capabilities: `tests/data/imx8mp-x2/probe-raw-2026-11-28.txt` (observed
//! 2026-11-28) through the recorded loader, then the profile. Only the
//! active HDMI output (CRTC 37, 1920x1080) loads, with one primary plane (35)
//! that reaches it. The profile sets `full_output_only` (from the TEST_ONLY
//! sweep, observed 2026-11-28) and no scaling.
//!
//! Scenes: every A1-A6 scene of `tools/drm-harness/src/scenarios.rs` that
//! the scenario rows run is the same two layers: a full-screen XRGB8888
//! bottom layer at z 0 and a smaller XRGB8888 top layer at z 1, placed
//! inside the screen, unscaled. `two-planes` (A1, A3), `move` and `rotate`
//! (A2: the top layer's x changes), `revoke` (A4), `modeset` (A5) and
//! `recovery` (A6) differ in how the frame is repeated, not in this shape.
//! A5 additionally changes the output mode; the recorded HDMI sink lists
//! other modes, but the loader does not carry them, so the mode change is
//! modelled only as the other output size the test builds by hand.
//!
//! What the planner predicts, per scenario: the scene cannot go on planes as
//! two layers (one primary, `full_output_only`); the advisory planner
//! composes both layers into one buffer, which goes on plane 35 full-screen.
//! A harness check that wants two distinct planes cannot be met, so no
//! scenario can be expressed as "two planes" here.

mod common;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    advise, AdviceError, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, Capabilities,
    ComposeTarget, Frame, Layer, Modifier, OutputId, PixelFormat, Placement, PlanError, Rect,
    RejectReasons, Size, Verdict, COMPOSE_LAYER,
};
use composition_drm::DriverProfile;

const PROBE: &str = include_str!("data/imx8mp-x2/probe-raw-2026-11-28.txt");
/// CRTC 37, the active output of the recording.
const OUT: OutputId = OutputId(37);
const PRIMARY: u32 = 35;

const BOTTOM: BufferId = BufferId(1);
const TOP: BufferId = BufferId(2);

fn x2_caps() -> Capabilities {
    let mut caps = recorded::load(PROBE).expect("fits the core limits").caps;
    DriverProfile::Imx8mpLcdifv3.apply(&mut caps);
    caps
}

/// The same capabilities with the output at another size (A5's mode change).
fn x2_caps_at(size: Size) -> Capabilities {
    let mut caps = x2_caps();
    caps.outputs.as_mut_slice()[0].size = size;
    caps
}

/// Buffers as the harness allocates them: XRGB8888 linear. The bottom one is
/// output-sized, the top one a half-size rectangle.
struct Scene {
    output: Size,
}

impl Scene {
    fn top_size(&self) -> Size {
        Size::new(self.output.width / 2, self.output.height / 2)
    }

    fn layers(&self, top_x: i32) -> [Layer; 2] {
        let whole = Rect::new(0, 0, self.output.width, self.output.height);
        let top = self.top_size();
        [
            Layer::new(BOTTOM, whole, whole, 0),
            Layer::new(
                TOP,
                Rect::new(0, 0, top.width, top.height),
                Rect::new(
                    top_x,
                    (self.output.height / 4) as i32,
                    top.width,
                    top.height,
                ),
                1,
            ),
        ]
    }
}

impl BufferLookup for Scene {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let size = match buffer {
            BOTTOM => self.output,
            TOP => self.top_size(),
            _ => return None,
        };
        Some(BufferInfo {
            size,
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

fn compose_options() -> AdviseOptions {
    AdviseOptions {
        compose: Some(ComposeTarget {
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    }
}

/// What the planner predicts for one frame of the scene.
fn predict(caps: &Capabilities, scene: &Scene, top_x: i32) {
    let layers = scene.layers(top_x);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };

    // As two layers on planes: refused. The first layer fits the primary; the
    // second finds no plane, because the only one is taken.
    match plan(&frame, caps, scene) {
        Err(PlanError::NoPlane { layer, reasons }) => {
            assert_eq!(layer, 1, "{reasons:?}");
            assert!(reasons.contains(RejectReasons::IN_USE), "{reasons:?}");
        }
        other => panic!("expected NoPlane on the top layer, got {other:?}"),
    }

    // Without composition the advice is not direct either: both layers are
    // reported as composed.
    let advice = advise(&frame, caps, scene, &AdviseOptions::default(), |_, _| {
        Verdict::Accept
    })
    .unwrap();
    assert!(!advice.is_direct());
    assert_eq!(advice.promoted(), 0);
    assert!(advice.compose().is_none());

    // With a composition target: both layers composed, the result on the
    // primary, full-screen.
    let advice = advise(&frame, caps, scene, &compose_options(), |_, _| {
        Verdict::Accept
    })
    .unwrap();
    assert!(!advice.is_direct());
    assert_eq!(advice.compose_run(), Some((0, 1)));
    assert_eq!(advice.promoted(), 0);
    assert!(advice
        .layers()
        .iter()
        .all(|l| l.placement == Placement::Compose));
    let target = advice.compose().expect("composition target assigned");
    assert_eq!(target.layer, COMPOSE_LAYER);
    assert_eq!(target.plane.0, PRIMARY);
    assert_eq!(
        target.destination,
        Rect::new(0, 0, scene.output.width, scene.output.height)
    );
    assert_eq!(
        target.source,
        Rect::new(0, 0, scene.output.width, scene.output.height)
    );
}

const FULL: Size = Size::new(1920, 1080);

#[test]
fn recorded_x2_has_one_primary_that_reaches_the_output() {
    let caps = x2_caps();
    assert_eq!(caps.outputs.len(), 1);
    let reaching: Vec<u32> = caps
        .planes
        .iter()
        .filter(|p| p.outputs & 1 != 0)
        .map(|p| p.id.0)
        .collect();
    assert_eq!(reaching, [PRIMARY]);
    assert!(caps
        .planes
        .iter()
        .all(|p| p.scaling.is_none() && p.full_output_only));
}

#[test]
fn a1_startup_composes_both_layers_onto_the_primary() {
    // `two-planes`.
    predict(&x2_caps(), &Scene { output: FULL }, 480);
}

#[test]
fn a2_steady_state_composes_at_every_position_of_the_moving_layer() {
    // `move` and `rotate`: the top layer's x changes frame by frame.
    let caps = x2_caps();
    let scene = Scene { output: FULL };
    for x in [0, 1, 480, 960, 1919 - 960] {
        predict(&caps, &scene, x);
    }
}

#[test]
fn a3_stop_restart_repeats_the_a1_prediction() {
    // The restarted run plans the same scene on the same capabilities.
    let first = x2_caps();
    let second = x2_caps();
    assert_eq!(first, second);
    predict(&second, &Scene { output: FULL }, 480);
}

#[test]
fn a4_lease_loss_scene_composes_like_a1() {
    // `revoke` rotates the same two layers; the lease itself is not planned.
    predict(&x2_caps(), &Scene { output: FULL }, 480);
}

#[test]
fn a5_modeset_composes_before_and_after_a_size_change() {
    // The recorded sink also lists 1280x720 (observed 2026-11-28). The
    // layers follow the output size, as the harness builds them.
    predict(&x2_caps_at(FULL), &Scene { output: FULL }, 480);
    let small = Size::new(1280, 720);
    predict(&x2_caps_at(small), &Scene { output: small }, 320);
}

#[test]
fn a6_recovery_composes_like_a1() {
    predict(&x2_caps(), &Scene { output: FULL }, 480);
}

#[test]
fn the_top_layer_alone_cannot_go_on_the_primary() {
    // Why the second layer is composed rather than promoted: a half-size
    // rectangle inside the screen is not accepted on a full-output-only plane.
    let caps = x2_caps();
    let scene = Scene { output: FULL };
    let layers = [scene.layers(480)[1]];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    match plan(&frame, &caps, &scene) {
        Err(PlanError::NoPlane { layer, reasons }) => {
            assert_eq!(layer, 0);
            assert!(reasons.contains(RejectReasons::FULL_OUTPUT), "{reasons:?}");
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }
    let advice = advise(&frame, &caps, &scene, &AdviseOptions::default(), |_, _| {
        Verdict::Accept
    })
    .unwrap();
    assert_eq!(advice.layers()[0].blocker, Blocker::Static);
    assert!(advice.layers()[0]
        .reasons
        .contains(RejectReasons::FULL_OUTPUT));
}

#[test]
fn the_bottom_layer_alone_goes_on_the_primary_full_screen() {
    // The one frame the driver can express as planes: a single full-screen layer.
    let caps = x2_caps();
    let scene = Scene { output: FULL };
    let layers = [scene.layers(480)[0]];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let planned = plan(&frame, &caps, &scene).expect("one full-screen layer fits the primary");
    assert_eq!(planned.assignments().len(), 1);
    assert_eq!(planned.assignments()[0].plane.0, PRIMARY);
    assert_eq!(
        planned.assignments()[0].destination,
        Rect::new(0, 0, FULL.width, FULL.height)
    );
}

#[test]
fn no_plane_without_a_composition_target_means_no_a1_a6_scene_runs_as_two_planes() {
    // The harness's two-planes check wants two distinct planes. Only one
    // plane reaches the output, so no scenario meets it.
    let caps = x2_caps();
    let scene = Scene { output: FULL };
    let layers = scene.layers(480);
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let advice = advise(&frame, &caps, &scene, &compose_options(), |_, _| {
        Verdict::Accept
    })
    .unwrap();
    let planes_used = usize::from(advice.compose().is_some()) + advice.promoted();
    assert_eq!(planes_used, 1);
    // The error type is reachable for callers that forbid composition.
    let _ = AdviceError::Aborted;
}
