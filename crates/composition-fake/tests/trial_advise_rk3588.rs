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

/// Expected advice per `rk3588-*.scene` (planner only; docs/wp5-trial-scenes-rk3588.md §3).
#[test]
fn rk3588_trial_scenes_advice_is_pinned() {
    let caps = parse_caps(RK3588).unwrap();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/trial-scenes");
    // (scene, [(view, plane cell)]) from docs/wp5-trial-nanopc-t6-2026-12-19.md §6.
    type Views = &'static [(&'static str, &'static str)];
    let expect: [(&str, Views); 7] = [
        ("fullscreen-afbc", &[("full", "plane 33 (zpos 0)")]),
        ("fullscreen-linear", &[("full", "plane 57 (zpos 0)")]),
        ("gears-single", &[("gears", "plane 57 (zpos 0)")]),
        (
            "gears-trio",
            &[
                ("es2gears", "plane 57 (zpos 0)"),
                ("eglgears", "plane 63 (zpos 1)"),
                ("egltri", "plane 69 (zpos 2)"),
            ],
        ),
        ("shm-window", &[("shm", "plane 57 (zpos 0)")]),
        (
            "translucent-panel",
            &[
                ("desktop", "plane 57 (zpos 0)"),
                ("panel", "plane 63 (zpos 1)"),
            ],
        ),
        (
            "video-nv12",
            &[
                ("desktop", "plane 57 (zpos 0)"),
                ("video", "plane 63 (zpos 1)"),
            ],
        ),
    ];
    for (name, views) in expect {
        let text = std::fs::read_to_string(dir.join(format!("rk3588-{name}.scene"))).unwrap();
        let scene = parse_scene(&text).unwrap();
        assert_eq!(scene.output, Some(81), "{name}");
        let out = render(&caps, &scene, true).unwrap();
        for (view, cell) in views {
            let row = out
                .lines()
                .find(|l| l.starts_with(&format!("| {view} |")))
                .unwrap_or_else(|| panic!("{name}: no row for {view}\n{out}"));
            assert!(row.contains(&format!("| {cell} |")), "{name}/{view}: {row}");
        }
        let n = views.len();
        assert!(
            out.contains(&format!("promoted: {n} of {n} views")),
            "{name}\n{out}"
        );
        // No renderer fallback: nothing is composed.
        assert!(out.contains("compose run: none"), "{name}\n{out}");
        let frames = dir.join(format!("rk3588-{name}.frames.xcheck"));
        let f = std::fs::read_to_string(frames).unwrap();
        let layers = text.lines().filter(|l| l.starts_with("layer ")).count();
        assert_eq!(f.matches("\n  layer buffer=").count(), layers, "{name}");
    }
}
