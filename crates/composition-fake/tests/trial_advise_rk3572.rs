// Fixture provenance: crates/composition-fake/tests/data/trial-scenes/
// rk3572-ok3572c.xcheck, whose origin, output, plane and format lines are
// copied unchanged from tools/liftoff-crosscheck/topologies/rk3572-ok3572-c.xcheck
// (read-only probe of 2026-12-13); transforms/scaling/max_source are read from
// source, not observed (docs/wp5-trial-scenes-ok3572.md §2). Model only; no
// hardware result, no TEST_ONLY and no timing.
//! Host test: pins the capability facts the RK3572 (OK3572-C) advice depends
//! on and the `trial_advise` §4 table for every rk3572-ok3572c-*.scene
//! (docs/wp5-trial-scenes-ok3572.md §4).

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/trial_advise.rs"]
mod trial_advise;

use composition_core::{Modifier, PixelFormat, PlaneKind, Size, Transform, Zpos};
use trial_advise::{parse_caps, parse_scene, render};

const CAPS: &str = include_str!("data/trial-scenes/rk3572-ok3572c.xcheck");
const TERMINAL: &str = include_str!("data/trial-scenes/rk3572-ok3572c-terminal.scene");
const GLMARK_WINDOW: &str = include_str!("data/trial-scenes/rk3572-ok3572c-glmark-window.scene");
const GLMARK_FULLSCREEN: &str =
    include_str!("data/trial-scenes/rk3572-ok3572c-glmark-fullscreen.scene");
const TERMINAL_GLMARK: &str =
    include_str!("data/trial-scenes/rk3572-ok3572c-terminal-glmark.scene");

/// AFBC modifier; the probe listed six pairs of it on the Cluster planes only
/// (its 32-pairs-per-plane cut; docs/wp5-trial-scenes-ok3572.md §2).
const AFBC_32X8: u64 = 0x800000000000022;

#[test]
fn rk3572_caps_facts() {
    let caps = parse_caps(CAPS).unwrap();
    assert!(
        caps.origin.starts_with("observed 2026-12-13"),
        "{}",
        caps.origin
    );
    assert!(
        caps.origin.contains("rk3572-display-source.md"),
        "{}",
        caps.origin
    );

    // Output 94 is HDMI-A-1, the output every scene names; 141 is DSI-1.
    assert_eq!(caps.caps.outputs.len(), 2);
    let (hdmi, dsi) = (&caps.caps.outputs[0], &caps.caps.outputs[1]);
    assert_eq!(hdmi.id.0, 94);
    assert_eq!((hdmi.size.width, hdmi.size.height), (1920, 1080));
    assert_eq!(hdmi.refresh_mhz, 60000);
    assert_eq!(dsi.id.0, 141);
    assert_eq!((dsi.size.width, dsi.size.height), (1024, 600));
    assert_eq!(dsi.refresh_mhz, 56059);

    let planes = caps.caps.planes.as_slice();
    let ids: Vec<u32> = planes.iter().map(|p| p.id.0).collect();
    assert_eq!(ids, [59, 106, 149, 167, 184, 203, 77, 124]);
    let ids_of = |kind: PlaneKind| -> Vec<u32> {
        planes
            .iter()
            .filter(|p| p.kind == kind)
            .map(|p| p.id.0)
            .collect()
    };
    assert_eq!(ids_of(PlaneKind::Primary), [59, 106]);
    assert_eq!(ids_of(PlaneKind::Overlay), [149, 167, 184, 203]);
    assert_eq!(ids_of(PlaneKind::Cursor), [77, 124]);

    for p in planes {
        // Output mask bit i selects outputs[i]: 94-only, 141-only, or both.
        let expected = match p.id.0 {
            59 | 184 | 77 => 0x1,
            106 | 203 | 124 => 0x2,
            149 | 167 => 0x3,
            other => panic!("unexpected plane {other}"),
        };
        assert_eq!(p.outputs, expected, "{p:?}");
        assert!(p.plane_alpha, "{p:?}");
        assert_eq!(p.zpos, Zpos::Range { min: 0, max: 9 }, "{p:?}");

        // Transforms (finding C3 fix, 2026-12-20): normal and flip_v only, on
        // every plane. The Cluster planes (149, 167) lost flip_h: REFLECT_X on
        // a linear Cluster buffer is refused -EINVAL ("Unsupported linear
        // rotation", docs/rk3572-vop2-atomic-check-source.md section 5, R2);
        // R2 accepts flip_h on an AFBC Cluster buffer, but the model has no
        // buffer-conditional transform rule, so the mask does not claim it.
        assert_eq!(
            p.transforms,
            Transform::Normal.mask() | Transform::FlipV.mask(),
            "{p:?}"
        );

        // Scaling and max_source: read from source (docs/rk3572-display-source.md
        // Q1), not observed; the planner needs them to allow the scene sizes.
        // The Cluster down limit was corrected 2026-12-20 (finding C1 of
        // docs/rk3572-vop2-atomic-check-source.md section 5): the atomic check
        // passes min 1/8, max 8 to every window with a scaler, and TEST_ONLY
        // accepted 1/8..8 on planes 149/167 (observed 2026-12-14,
        // docs/rk3572-vop2-session-2026-12-14.md section 3); the old down 4x
        // was the SCALE_RATE advice to userspace, not a check limit.
        // Fixture: crates/composition-fake/tests/data/trial-scenes/rk3572-ok3572c.xcheck
        let max_source = match p.id.0 {
            203 => Some(Size::new(2048, 4096)),    // Msmart1
            77 | 124 => Some(Size::new(256, 256)), // cursors
            _ => Some(Size::new(4096, 4096)),
        };
        assert_eq!(p.max_source, max_source, "{p:?}");
        match p.id.0 {
            77 | 124 => assert_eq!(p.scaling, None, "{p:?}: cursors do not scale"),
            149 | 167 => {
                let sc = p.scaling.expect("Cluster scales up 8 / down 8");
                assert_eq!(
                    (sc.max_upscale, sc.max_downscale),
                    (0x80000, 0x80000),
                    "{p:?}"
                );
            }
            _ => {
                let sc = p.scaling.expect("window planes scale 8x/8x");
                assert_eq!(
                    (sc.max_upscale, sc.max_downscale),
                    (0x80000, 0x80000),
                    "{p:?}"
                );
            }
        }

        // Format lists of the probe (docs/wp5-trial-scenes-ok3572.md §2):
        // linear pairs per plane kind, AFBC only on the Clusters.
        let linear = p
            .formats
            .iter()
            .filter(|f| f.modifier == Modifier::LINEAR)
            .count();
        let afbc = p
            .formats
            .iter()
            .filter(|f| f.modifier.0 == AFBC_32X8)
            .count();
        let expect = match p.id.0 {
            59 | 106 => (30, 0),
            149 | 167 => (26, 6),
            184 | 203 => (25, 0),
            _ => (14, 0),
        };
        assert_eq!((linear, afbc), expect, "{p:?}");
    }

    // Every view the advice places needs its buffer listed on its plane:
    // the scenes use XR24 (glmark) and AR24 (terminal), linear.
    for id in [59u32, 149] {
        let p = planes.iter().find(|p| p.id.0 == id).expect("plane present");
        for fcc in [b"XR24", b"AR24"] {
            let want = PixelFormat::fourcc(fcc);
            assert!(
                p.formats
                    .iter()
                    .any(|f| f.format == want && f.modifier == Modifier::LINEAR),
                "plane {id} lacks linear {fcc:?}"
            );
        }
    }
}

fn table(text: &str) -> String {
    let caps = parse_caps(CAPS).unwrap();
    let scene = parse_scene(text).unwrap();
    assert_eq!(scene.output, Some(94), "{}", scene.name);
    render(&caps, &scene, true).unwrap()
}

#[test]
fn single_view_scenes_use_primary_plane_59() {
    for (text, view) in [
        (TERMINAL, "terminal"),
        (GLMARK_WINDOW, "glmark"),
        (GLMARK_FULLSCREEN, "glmark"),
    ] {
        let out = table(text);
        assert!(out.contains("output: 94 1920x1080"), "{out}");
        assert!(
            out.contains(&format!(
                "| {view} | not recorded | plane 59 (zpos 0) | - | not measured |"
            )),
            "{out}"
        );
        assert!(out.contains("promoted: 1 of 1 views on planes"), "{out}");
        assert!(out.contains("compose run: none"), "{out}");
        assert!(out.contains("timing: not measured"), "{out}");
    }
}

#[test]
fn terminal_glmark_advice_uses_cluster_plane_149() {
    // The second view (terminal, z=1) is promoted to Cluster overlay plane 149
    // rather than composed: 149 reaches output 94 and lists AR24 linear.
    let out = table(TERMINAL_GLMARK);
    assert!(
        out.contains("| glmark | not recorded | plane 59 (zpos 0) | - | not measured |"),
        "{out}"
    );
    assert!(
        out.contains("| terminal | not recorded | plane 149 (zpos 1) | - | not measured |"),
        "{out}"
    );
    assert!(out.contains("promoted: 2 of 2 views on planes"), "{out}");
    assert!(out.contains("compose run: none"), "{out}");
    assert!(out.contains("observed 2026-12-13"), "{out}");
    assert!(out.contains("timing: not measured"), "{out}");
}
