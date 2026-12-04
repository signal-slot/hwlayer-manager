// Fixture provenance: the topologies are tools/liftoff-crosscheck/topologies/*.xcheck,
// hand-written from the probe text recorded in docs/platform-capabilities.md
// (observed 2026-11-28); not hardware results and nothing is measured here.
//! Host tests of `examples/trial_advise.rs` on the fake backend only: the
//! example's reader and table, and its advice against `Engine::validate` on a
//! `FakeBackend` built from the same capability text. Models, not hardware
//! results; no timing is taken.

#[allow(dead_code)]
#[path = "../examples/trial_advise.rs"]
mod trial_advise;

use composition_core::{BufferId, Engine, Frame, Layer};
use composition_fake::FakeBackend;
use trial_advise::{parse_caps, parse_scene, render};

const IMX95: &str =
    include_str!("../../../tools/liftoff-crosscheck/topologies/imx95-observed.xcheck");
const BCM2712: &str = include_str!("../../../tools/liftoff-crosscheck/topologies/bcm2712.xcheck");
const M1: &str = include_str!("data/trial-scenes/m1-two-layer.scene");
const MIX: &str = include_str!("data/trial-scenes/ui-video-mix.scene");

#[test]
fn m1_scene_prints_table_and_matches_recorded_placement() {
    let caps = parse_caps(IMX95).unwrap();
    let out = render(&caps, &parse_scene(M1).unwrap(), true).unwrap();
    assert!(out.contains(
        "| view | compositor: plane or renderer | advise: plane or compose | same? | \
         kernel accepts advice (TEST_ONLY)? |"
    ));
    assert!(out.contains("| background | plane 31 | plane 31 (zpos 0) | yes | not measured |"));
    assert!(out.contains("| panel | plane 51 | plane 51 (zpos 1) | yes | not measured |"));
    assert!(out.contains("same placement: 2 of 2 compared views"));
    assert!(out.contains("timing: not measured"));
    assert!(out.contains("compose run: none"));
}

#[test]
fn mix_scene_reports_blocker_for_unlisted_modifier() {
    let caps = parse_caps(IMX95).unwrap();
    let out = render(&caps, &parse_scene(MIX).unwrap(), true).unwrap();
    let row = out.lines().find(|l| l.starts_with("| tiled")).unwrap();
    assert!(row.contains("not recorded"), "{row}");
    assert!(row.contains("compose (blocker: static, FORMAT)"), "{row}");
    assert!(out.contains("compose run: "));
}

#[test]
fn no_compose_flag_changes_the_heading() {
    let caps = parse_caps(IMX95).unwrap();
    let out = render(&caps, &parse_scene(MIX).unwrap(), false).unwrap();
    assert!(out.contains("composition forbidden"));
    assert!(out.contains("compose run: none"));
}

#[test]
fn advice_agrees_with_fake_backend_validation_when_direct() {
    let caps = parse_caps(IMX95).unwrap();
    let scene = parse_scene(M1).unwrap();
    let mut engine = Engine::new(FakeBackend::new(caps.caps));
    for (i, v) in scene.views.iter().enumerate() {
        let id = BufferId(i as u32);
        engine.register_buffer(id, v.info).unwrap();
        engine.begin_write(id).unwrap();
        engine.finish_write(id).unwrap();
    }
    let layers: Vec<Layer> = scene.views.iter().map(|v| v.layer).collect();
    let frame = Frame {
        output: engine.capabilities().outputs[0].id,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    let planes: Vec<u32> = plan.assignments().iter().map(|a| a.plane.0).collect();
    assert_eq!(planes, vec![31, 51]);
}

#[test]
fn other_topology_reads() {
    let caps = parse_caps(BCM2712).unwrap();
    let scene = parse_scene(&M1.replace("output 39", "output 94")).unwrap();
    let out = render(&caps, &scene, true).unwrap();
    assert!(out.contains("output: 94 1920x1080"));
}

#[test]
fn bad_inputs_are_refused_with_a_line() {
    assert!(parse_scene("layer a size=1x1")
        .unwrap_err()
        .contains("line 1"));
    assert!(parse_scene("scene s\nfoo").unwrap_err().contains("line 2"));
    assert!(parse_scene("").unwrap_err().contains("no layer"));
    assert!(
        parse_scene("layer a size=2x2 format=XR24 modifier=0 dst=0,0,2,2")
            .unwrap_err()
            .contains("modifier")
    );
    assert!(parse_caps("plane 1 kind=primary").is_err());
    let caps = parse_caps(IMX95).unwrap();
    let scene =
        parse_scene("output 7\nlayer a size=2x2 format=XR24 modifier=0x0 dst=0,0,2,2").unwrap();
    assert!(render(&caps, &scene, true)
        .unwrap_err()
        .contains("output 7"));
}
