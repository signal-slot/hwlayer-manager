// Fixture provenance: data/trial-scenes/imx8mp-x2.xcheck, from the recorded
// Armadillo-X2 probe of 2026-11-28 (header of that file); not re-probed.
// Expected values cross-checked with docs/wp5-trial-scenes-imx8mp-x2.md.
// Model only; no hardware result and no timing.
//! Host test: pins the capability facts the i.MX8MP (Armadillo-X2) advice
//! depends on and the `trial_advise` output for the imx8mp-x2-*.scene files,
//! and tests each rule `profile imx8mp` (`DriverProfile::Imx8mpLcdifv3`)
//! adds through the `trial_advise` reader. Rules: docs/imx8mp-x2-display-
//! atomic-check-source.md (full output at (0,0), no scaling),
//! docs/imx8mp-x2-gl-modifier-source.md (linear only) and
//! docs/weston-12.0.5-x2-state-propose-notes.md (two primaries, no overlay).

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

    // The profile line, not the plane lines, carries the driver rules.
    assert!(CAPS.lines().any(|l| l == "profile imx8mp"));
    assert!(
        !CAPS
            .lines()
            .filter(|l| l.starts_with("plane "))
            .any(|l| l.contains("full_output=") || l.contains("scaling=")),
        "plane lines must leave full_output and scaling to the profile"
    );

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

// ---- the rules of `profile imx8mp`, one test each ----

/// The X2 caps with `profile` and the extra plane-line fields replaced.
fn caps_text(profile: &str, plane_extra: &str) -> String {
    CAPS.lines()
        .map(|l| {
            if l.starts_with("profile ") {
                format!("profile {profile}")
            } else if l.starts_with("plane ") {
                format!("{l}{plane_extra}")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The advice cell rows of a one-off scene on output 37.
fn rows(caps: &str, layers: &[&str]) -> Vec<String> {
    let caps = parse_caps(caps).unwrap();
    let mut scene = String::from("scene rule\noutput 37\n");
    for l in layers {
        scene.push_str(l);
        scene.push('\n');
    }
    let out = render(&caps, &parse_scene(&scene).unwrap(), true).unwrap();
    out.lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| view "))
        .map(|l| {
            // The advice cell can itself hold ` | ` (`BLEND | FULL_OUTPUT`),
            // so take everything between the 2nd and the 2nd-to-last cell.
            let cells: Vec<&str> = l.split(" | ").collect();
            cells[2..cells.len() - 2].join(" | ")
        })
        .collect()
}

const FULL_XR24: &str = "layer v size=1920x1080 format=XR24 modifier=0x0 dst=0,0,1920,1080";

#[test]
fn rule_profile_sets_full_output_and_drops_scaling_on_every_plane() {
    // A scaling claim on the plane lines is removed by the profile.
    let text = caps_text("imx8mp", " scaling=up:0x40000/down:0x20000");
    let caps = parse_caps(&text).unwrap();
    for p in caps.caps.planes.as_slice() {
        assert!(p.full_output_only, "{p:?}");
        assert_eq!(p.scaling, None, "{p:?}");
    }
    // `generic` on the same lines keeps both as written: the profile is
    // what changes them, and generic behaviour is unchanged.
    let caps = parse_caps(&caps_text("generic", " scaling=up:0x40000/down:0x20000")).unwrap();
    for p in caps.caps.planes.as_slice() {
        assert!(!p.full_output_only, "{p:?}");
        assert!(p.scaling.is_some(), "{p:?}");
    }
}

/// S1/S4: a plane must cover the whole mode from (0,0), else `EINVAL`.
#[test]
fn rule_full_output_at_origin_only() {
    let caps = caps_text("imx8mp", "");
    assert_eq!(rows(&caps, &[FULL_XR24]), ["plane 35 (zpos 0)"]);
    for layer in [
        // full size, offset
        "layer v size=1920x1080 format=XR24 modifier=0x0 dst=100,100,1920,1080",
        // smaller than the mode at the origin
        "layer v size=960x540 format=XR24 modifier=0x0 dst=0,0,960,540",
        // smaller, inside the screen
        "layer v size=800x600 format=XR24 modifier=0x0 dst=560,240,800,600",
    ] {
        assert_eq!(
            rows(&caps, &[layer]),
            ["compose (blocker: static, FULL_OUTPUT)"],
            "{layer}"
        );
    }
    // The same offset window under `generic` gets the primary: the refusal
    // comes from the profile.
    assert_eq!(
        rows(
            &caps_text("generic", ""),
            &["layer v size=800x600 format=XR24 modifier=0x0 dst=560,240,800,600"]
        ),
        ["plane 35 (zpos 0)"]
    );
}

/// S2: any scaling is refused (`ERANGE` on the board), up and down.
#[test]
fn rule_no_scaling() {
    // Even with a scaling claim on the plane line.
    let caps = caps_text("imx8mp", " scaling=up:0x40000/down:0x20000");
    // Upscaled to the full mode: only scaling stands in the way.
    assert_eq!(
        rows(
            &caps,
            &["layer v size=960x540 format=XR24 modifier=0x0 dst=0,0,1920,1080"]
        ),
        ["compose (blocker: static, SCALING)"]
    );
    // Downscaled: smaller than the mode as well.
    let down = rows(
        &caps,
        &["layer v size=1920x1080 format=XR24 modifier=0x0 dst=0,0,960,540"],
    );
    assert!(down[0].contains("SCALING"), "{down:?}");
    assert!(down[0].contains("FULL_OUTPUT"), "{down:?}");
    // A cropped, unscaled full-screen source is not scaling.
    assert_eq!(
        rows(
            &caps,
            &["layer v size=2048x1200 format=XR24 modifier=0x0 src=0,0,1920,1080 dst=0,0,1920,1080"]
        ),
        ["plane 35 (zpos 0)"]
    );
}

/// Linear buffers only: no modifier other than 0x0 is listed.
#[test]
fn rule_linear_buffers_only() {
    let caps = caps_text("imx8mp", "");
    // Vivante super-tiled (DRM_FORMAT_MOD_VIVANTE_SUPER_TILED) and an AFBC
    // modifier at full screen: refused for the format/modifier pair alone.
    for modifier in ["0x0600000000000002", "0x0800000000000001"] {
        let layer =
            format!("layer v size=1920x1080 format=XR24 modifier={modifier} dst=0,0,1920,1080");
        assert_eq!(
            rows(&caps, &[&layer]),
            ["compose (blocker: static, FORMAT)"],
            "{modifier}"
        );
    }
}

/// Two primary planes, no overlay: plane 32 reaches no output here, so one
/// plane serves output 37 and a second layer is composed.
#[test]
fn rule_one_usable_primary_no_overlay() {
    let caps = caps_text("imx8mp", "");
    let two = [
        "layer bottom size=1920x1080 format=XR24 modifier=0x0 dst=0,0,1920,1080 z=0",
        "layer top size=1920x1080 format=AR24 modifier=0x0 dst=0,0,1920,1080 z=1 blend=premul",
    ];
    let got = rows(&caps, &two);
    assert_eq!(got.len(), 2);
    assert!(got.iter().all(|c| c.starts_with("compose")), "{got:?}");
    assert!(!got.iter().any(|c| c.contains("plane 32")), "{got:?}");
}
