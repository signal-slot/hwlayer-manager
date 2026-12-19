// Fixture provenance: data/trial-scenes/imx95-verdin.xcheck, a copy of
// tools/liftoff-crosscheck/topologies/imx95-observed.xcheck (probe of
// 2026-11-28, not re-probed). Model only; no hardware result and no timing.
//! Host test: pins the capability facts the i.MX95 advice depends on and the
//! `trial_advise` output for the imx95-*.scene files.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/trial_advise.rs"]
mod trial_advise;

use composition_core::{PlaneId, PlaneKind, Size, Zpos};
use trial_advise::{parse_caps, parse_scene, render};

const CAPS: &str = include_str!("data/trial-scenes/imx95-verdin.xcheck");
const A: &str = include_str!("data/trial-scenes/imx95-a-shm.scene");
const B: &str = include_str!("data/trial-scenes/imx95-b-egl-fullscreen.scene");
const C: &str = include_str!("data/trial-scenes/imx95-c-dmabuf.scene");
const D: &str = include_str!("data/trial-scenes/imx95-d-shm-terminal.scene");

#[test]
fn imx95_caps_facts() {
    let caps = parse_caps(CAPS).unwrap();
    assert!(
        caps.origin.starts_with("observed 2026-11-28"),
        "{}",
        caps.origin
    );
    assert!(caps.origin.contains("not re-probed"), "{}", caps.origin);
    assert_eq!(caps.caps.outputs.len(), 1);
    assert_eq!(caps.caps.outputs[0].id.0, 39);

    let planes = caps.caps.planes.as_slice();
    let ids: Vec<u32> = planes.iter().map(|p| p.id.0).collect();
    assert_eq!(ids, [31, 42, 51, 59, 67, 75, 83]);
    let primaries: Vec<u32> = planes
        .iter()
        .filter(|p| p.kind == PlaneKind::Primary)
        .map(|p| p.id.0)
        .collect();
    assert_eq!(primaries, [31, 42]);
    // Plane 42 reaches only the second, inactive CRTC (outputs=0x0).
    for p in planes {
        assert_eq!(p.outputs, if p.id == PlaneId(42) { 0 } else { 1 }, "{p:?}");
        // 13 formats per plane, identical on every plane.
        assert_eq!(p.formats.len(), 13, "{p:?}");
        assert_eq!(p.formats.as_slice(), planes[0].formats.as_slice());
        assert!(p.plane_alpha, "{p:?}");
        assert_eq!(p.zpos, Zpos::Range { min: 0, max: 5 }, "{p:?}");
    }
    // Scaling and source size come from the imx95dpu profile, not the file.
    for p in planes {
        let sc = p.scaling.expect("profile gives scale limits");
        assert_eq!((sc.max_upscale, sc.max_downscale), (134_217_728, 65_536));
        assert_eq!(p.max_source, Some(Size::new(8192, 8192)));
    }
}

fn table(scene: &str) -> String {
    let caps = parse_caps(CAPS).unwrap();
    render(&caps, &parse_scene(scene).unwrap(), true).unwrap()
}

#[test]
fn single_view_scenes_use_primary_plane_31() {
    for (scene, name) in [(A, "shm-window"), (B, "egl-full"), (C, "dmabuf-win")] {
        let out = table(scene);
        assert!(out.contains("output: 39 1280x800"), "{out}");
        assert!(
            out.contains(&format!("| {name} | not recorded | plane 31 (zpos 0) |")),
            "{out}"
        );
        assert!(out.contains("promoted: 1 of 1 views on planes"), "{out}");
        assert!(out.contains("compose run: none"), "{out}");
        assert!(out.contains("timing: not measured"), "{out}");
    }
}

#[test]
fn scene_d_advice_uses_an_overlay_plane() {
    // The data allows an overlay: planes 51..83 are overlays on output 39 with
    // the same formats as the primary, so the second view (z=1) is promoted to
    // overlay plane 51 rather than composed.
    let out = table(D);
    assert!(
        out.contains("| shm-window | not recorded | plane 31 (zpos 0) |"),
        "{out}"
    );
    assert!(
        out.contains("| terminal | not recorded | plane 51 (zpos 1) |"),
        "{out}"
    );
    assert!(out.contains("promoted: 2 of 2 views on planes"), "{out}");
    assert!(out.contains("compose run: none"), "{out}");
    assert!(out.contains("observed 2026-11-28"), "{out}");
    assert!(out.contains("not re-probed"), "{out}");
}
