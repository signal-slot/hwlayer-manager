// Fixture provenance: crates/composition-fake/tests/data/trial-scenes/
// bcm2712-rpi5.xcheck, whose plane and format lines come from
// tools/liftoff-crosscheck/topologies/bcm2712.xcheck (observed 2026-11-28);
// scaling, max_source and the SAND modifiers are not in it. Model only; no
// hardware result, no TEST_ONLY and no timing.
//! Host test: pins the `trial_advise` §4 table for every
//! bcm2712-rpi5-*.scene against bcm2712-rpi5.xcheck.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/trial_advise.rs"]
mod trial_advise;

use composition_core::{Modifier, PixelFormat, PlaneKind};
use trial_advise::{parse_caps, parse_scene, render};

const CAPS: &str = include_str!("data/trial-scenes/bcm2712-rpi5.xcheck");
const FULLSCREEN: &str = include_str!("data/trial-scenes/bcm2712-rpi5-fullscreen-linear.scene");
const GEARS_SINGLE: &str = include_str!("data/trial-scenes/bcm2712-rpi5-gears-single.scene");
const GEARS_TRIO: &str = include_str!("data/trial-scenes/bcm2712-rpi5-gears-trio.scene");
const SHM_WINDOW: &str = include_str!("data/trial-scenes/bcm2712-rpi5-shm-window.scene");
const TRANSLUCENT: &str = include_str!("data/trial-scenes/bcm2712-rpi5-translucent-panel.scene");
const VIDEO_NV12: &str = include_str!("data/trial-scenes/bcm2712-rpi5-video-nv12.scene");

#[test]
fn bcm2712_caps_facts() {
    let caps = parse_caps(CAPS).unwrap();
    assert!(
        caps.origin.starts_with("observed 2026-11-28"),
        "{}",
        caps.origin
    );
    assert_eq!(caps.caps.outputs.len(), 1);
    let out = &caps.caps.outputs[0];
    assert_eq!(out.id.0, 94);
    assert_eq!((out.size.width, out.size.height), (1920, 1080));
    assert_eq!(out.refresh_mhz, 60000);

    let planes = caps.caps.planes.as_slice();
    assert_eq!(planes.len(), 16);
    let ids = |kind: PlaneKind| -> Vec<u32> {
        planes
            .iter()
            .filter(|p| p.kind == kind)
            .map(|p| p.id.0)
            .collect()
    };
    assert_eq!(ids(PlaneKind::Primary), [48, 67, 83, 95]);
    assert_eq!(ids(PlaneKind::Overlay).len(), 12);
    assert!(ids(PlaneKind::Cursor).is_empty());

    // Only primary 83 and the overlays reach output 94.
    for p in planes {
        let expected = if matches!(p.id.0, 48 | 67 | 95) { 0 } else { 1 };
        assert_eq!(p.outputs, expected, "{p:?}");
        // Linear only: no SAND modifier is listed, no scaling limits.
        assert!(
            p.formats.iter().all(|f| f.modifier == Modifier::LINEAR),
            "{p:?}"
        );
        assert_eq!(p.scaling, None, "{p:?}");
        assert!(
            p.formats
                .iter()
                .any(|f| f.format == PixelFormat::fourcc(b"NV12")),
            "{p:?}"
        );
    }
}

fn table(text: &str) -> String {
    let caps = parse_caps(CAPS).unwrap();
    let scene = parse_scene(text).unwrap();
    assert_eq!(scene.output, Some(94), "{}", scene.name);
    render(&caps, &scene, true).unwrap()
}

fn row(view: &str, cell: &str) -> String {
    format!("| {view} | not recorded | {cell} | - | not measured |")
}

#[test]
fn single_view_scenes_use_primary_plane_83() {
    for (text, view) in [
        (FULLSCREEN, "full"),
        (GEARS_SINGLE, "gears"),
        (SHM_WINDOW, "shm"),
    ] {
        let out = table(text);
        assert!(out.contains("output: 94 1920x1080"), "{out}");
        assert!(out.contains(&row(view, "plane 83 (zpos 0)")), "{out}");
        assert!(out.contains("promoted: 1 of 1 views on planes"), "{out}");
        assert!(out.contains("compose run: none"), "{out}");
        assert!(out.contains("timing: not measured"), "{out}");
    }
}

#[test]
fn gears_trio_uses_primary_then_overlays() {
    let out = table(GEARS_TRIO);
    assert!(out.contains(&row("gearsa", "plane 83 (zpos 0)")), "{out}");
    assert!(out.contains(&row("gearsb", "plane 107 (zpos 1)")), "{out}");
    assert!(out.contains(&row("gearsc", "plane 118 (zpos 2)")), "{out}");
    assert!(out.contains("promoted: 3 of 3 views on planes"), "{out}");
    assert!(out.contains("compose run: none"), "{out}");
}

#[test]
fn translucent_panel_goes_to_overlay_107() {
    let out = table(TRANSLUCENT);
    assert!(out.contains(&row("desktop", "plane 83 (zpos 0)")), "{out}");
    assert!(out.contains(&row("panel", "plane 107 (zpos 1)")), "{out}");
    assert!(out.contains("promoted: 2 of 2 views on planes"), "{out}");
    assert!(out.contains("compose run: none"), "{out}");
}

#[test]
fn video_nv12_is_composed_for_lack_of_scaling_data() {
    // The NV12 view is scaled 640x360 -> 960x540. The xcheck has
    // scaling=none ("not known"), so advise refuses the scaled layer
    // (blocker SCALING) although HVS6 scales and lists NV12 linear on every
    // plane. Pinned as printed; the TEST_ONLY run may refute the advice.
    let out = table(VIDEO_NV12);
    assert!(out.contains(&row("desktop", "plane 83 (zpos 0)")), "{out}");
    assert!(
        out.contains(&row("video", "compose (blocker: static, SCALING)")),
        "{out}"
    );
    assert!(out.contains("promoted: 1 of 2 views on planes"), "{out}");
    assert!(
        out.contains("compose run: 1..1 (stack positions, inclusive), target on plane 107"),
        "{out}"
    );
    assert!(out.contains("timing: not measured"), "{out}");
}
