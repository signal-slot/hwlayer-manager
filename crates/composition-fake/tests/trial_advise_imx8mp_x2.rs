// Fixture provenance: data/trial-scenes/imx8mp-x2.xcheck, from the recorded
// Armadillo-X2 probe of 2026-11-28 (header of that file); not re-probed.
// Expected values cross-checked with docs/wp5-trial-scenes-imx8mp-x2.md.
// Model only; no hardware result and no timing.
//! Host test: pins the capability facts the i.MX8MP (Armadillo-X2) advice
//! depends on and the `trial_advise` output for the imx8mp-x2-*.scene files.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/trial_advise.rs"]
mod trial_advise;

use composition_core::{PixelFormat, PlaneKind, Zpos};
use trial_advise::{parse_caps, parse_scene, render};

const CAPS: &str = include_str!("data/trial-scenes/imx8mp-x2.xcheck");
const A: &str = include_str!("data/trial-scenes/imx8mp-x2-a-shm.scene");
const B: &str = include_str!("data/trial-scenes/imx8mp-x2-b-egl-fullscreen.scene");
const C: &str = include_str!("data/trial-scenes/imx8mp-x2-c-dmabuf.scene");
const D: &str = include_str!("data/trial-scenes/imx8mp-x2-d-shm-terminal.scene");
const E: &str = include_str!("data/trial-scenes/imx8mp-x2-e-two-windows.scene");
const F: &str = include_str!("data/trial-scenes/imx8mp-x2-f-fullscreen-window.scene");

#[test]
fn imx8mp_x2_caps_facts() {
    let caps = parse_caps(CAPS).unwrap();
    assert!(
        caps.origin.starts_with("observed 2026-11-28"),
        "{}",
        caps.origin
    );
    assert!(caps.origin.contains("not re-probed"), "{}", caps.origin);
    assert_eq!(caps.caps.outputs.len(), 1);
    assert_eq!(caps.caps.outputs[0].id.0, 37);

    let planes = caps.caps.planes.as_slice();
    let ids: Vec<u32> = planes.iter().map(|p| p.id.0).collect();
    assert_eq!(ids, [35, 32]);
    // Two primary planes, no overlay and no cursor plane.
    assert!(planes.iter().all(|p| p.kind == PlaneKind::Primary));
    // Plane 32 reaches only the second CRTC, which has no output line.
    assert_eq!(planes[0].outputs, 1);
    assert_eq!(planes[1].outputs, 0);

    let want: Vec<PixelFormat> = [
        b"XR24", b"AR24", b"RG16", b"XB24", b"AB24", b"AR15", b"XR15",
    ]
    .iter()
    .map(|c| PixelFormat::fourcc(c))
    .collect();
    for p in planes {
        // Seven formats per plane, identical on both, all at modifier 0.
        let got: Vec<PixelFormat> = p.formats.as_slice().iter().map(|f| f.format).collect();
        assert_eq!(got, want, "{p:?}");
        assert!(p.formats.as_slice().iter().all(|f| f.modifier.0 == 0));
        assert_eq!(p.zpos, Zpos::Fixed(0), "{p:?}");
        assert!(!p.plane_alpha, "{p:?}");
        assert!(p.full_output_only, "{p:?}");
        assert_eq!(p.scaling, None, "{p:?}");
        assert_eq!(p.max_source, None, "{p:?}");
    }
}

fn table(scene: &str) -> String {
    let caps = parse_caps(CAPS).unwrap();
    render(&caps, &parse_scene(scene).unwrap(), true).unwrap()
}

fn common(out: &str, scene: &str) {
    assert!(out.contains(&format!("scene: {scene}\n")), "{out}");
    assert!(out.contains("output: 37 1920x1080"), "{out}");
    assert!(
        out.contains("advice: planner only, composition allowed"),
        "{out}"
    );
    assert!(out.contains("timing: not measured"), "{out}");
    assert!(out.contains("observed 2026-11-28"), "{out}");
    assert!(out.contains("not re-probed"), "{out}");
}

#[test]
fn scene_a_composes_a_window() {
    let out = table(A);
    common(&out, "imx8mp-x2-a-shm");
    assert!(
        out.contains(
            "| shm-window | not recorded | compose (blocker: static, FULL_OUTPUT) | - | not measured |"
        ),
        "{out}"
    );
    assert!(out.contains("promoted: 0 of 1 views on planes"), "{out}");
    assert!(
        out.contains("compose run: 0..0 (stack positions, inclusive), target on plane 35"),
        "{out}"
    );
    assert!(out.contains("candidates: 1"), "{out}");
}

#[test]
fn scene_b_fullscreen_takes_plane_35() {
    let out = table(B);
    common(&out, "imx8mp-x2-b-egl-fullscreen");
    assert!(
        out.contains("| egl-full | not recorded | plane 35 (zpos 0) | - | not measured |"),
        "{out}"
    );
    assert!(out.contains("promoted: 1 of 1 views on planes"), "{out}");
    assert!(out.contains("compose run: none"), "{out}");
}

#[test]
fn scene_c_composes_a_dmabuf_window() {
    let out = table(C);
    common(&out, "imx8mp-x2-c-dmabuf");
    assert!(
        out.contains(
            "| dmabuf-win | not recorded | compose (blocker: static, FULL_OUTPUT) | - | not measured |"
        ),
        "{out}"
    );
    assert!(out.contains("promoted: 0 of 1 views on planes"), "{out}");
    assert!(
        out.contains("compose run: 0..0 (stack positions, inclusive), target on plane 35"),
        "{out}"
    );
}

#[test]
fn scenes_d_and_e_compose_both_views() {
    for (scene, name, top, row) in [
        (
            D,
            "imx8mp-x2-d-shm-terminal",
            "terminal",
            "| terminal | not recorded | compose (blocker: static, BLEND | FULL_OUTPUT) | - | not measured |",
        ),
        (
            E,
            "imx8mp-x2-e-two-windows",
            "egl-window",
            "| egl-window | not recorded | compose (blocker: static, BLEND | FULL_OUTPUT) | - | not measured |",
        ),
    ] {
        let out = table(scene);
        common(&out, name);
        assert!(out.contains(top), "{out}");
        assert!(out.contains(row), "{out}");
        assert!(
            out.contains(
                "| shm-window | not recorded | compose (blocker: static, FULL_OUTPUT) | - | not measured |"
            ),
            "{out}"
        );
        assert!(out.contains("promoted: 0 of 2 views on planes"), "{out}");
        assert!(
            out.contains("compose run: 0..1 (stack positions, inclusive), target on plane 35"),
            "{out}"
        );
        assert!(out.contains("candidates: 1"), "{out}");
    }
}

#[test]
fn scene_f_fullscreen_loses_to_the_composition_target() {
    // The full-screen layer alone would take plane 35, but the composition
    // target of the window needs the same plane: the whole run is composed.
    let out = table(F);
    common(&out, "imx8mp-x2-f-fullscreen-window");
    assert!(
        out.contains(
            "| egl-full | not recorded | compose (blocker: combination) | - | not measured |"
        ),
        "{out}"
    );
    assert!(
        out.contains(
            "| shm-window | not recorded | compose (blocker: static, FULL_OUTPUT) | - | not measured |"
        ),
        "{out}"
    );
    assert!(out.contains("promoted: 0 of 2 views on planes"), "{out}");
    assert!(
        out.contains("compose run: 0..1 (stack positions, inclusive), target on plane 35"),
        "{out}"
    );
    assert!(out.contains("candidates: 2"), "{out}");
}
