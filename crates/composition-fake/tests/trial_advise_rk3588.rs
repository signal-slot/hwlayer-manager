// Fixture provenance: crates/composition-fake/tests/data/trial-scenes/
// rk3588-nanopc-t6.xcheck, taken from the recorded NanoPC-T6 probe of
// 2026-12-13 (header of that file). Model only; no hardware result and no
// timing.
//! Host test: the `trial_advise` reader accepts the RK3588 capability file and
//! gives the §4 table for the sample scenes.

#[allow(dead_code)]
#[path = "../examples/trial_advise.rs"]
mod trial_advise;

use trial_advise::{parse_caps, parse_scene, render};

const RK3588: &str = include_str!("data/trial-scenes/rk3588-nanopc-t6.xcheck");
const M1: &str = include_str!("data/trial-scenes/m1-two-layer.scene");
const MIX: &str = include_str!("data/trial-scenes/ui-video-mix.scene");

const HEADER: &str = "| view | compositor: plane or renderer | advise: plane or compose | same? | \
                      kernel accepts advice (TEST_ONLY)? |";

#[test]
fn rk3588_caps_parse() {
    let caps = parse_caps(RK3588).unwrap();
    assert_eq!(caps.caps.outputs.len(), 1);
    assert_eq!(caps.caps.planes.len(), 8);
    assert!(caps.origin.contains("2026-12-13"));
}

#[test]
fn rk3588_gives_a_table_for_both_scenes() {
    let caps = parse_caps(RK3588).unwrap();
    // The scenes name output 39 (i.MX95); retarget them to the RK3588 CRTC 81.
    for scene in [M1, MIX] {
        let scene = parse_scene(&scene.replace("output 39", "output 81")).unwrap();
        let out = render(&caps, &scene, true).unwrap();
        assert!(out.contains("output: 81 1920x1080"), "{out}");
        assert!(out.contains(HEADER), "{out}");
        assert!(out.contains("timing: not measured"), "{out}");
        assert!(out.contains("not measured |"), "{out}");
    }
}
