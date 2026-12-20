// Fixture provenance: data/trial-scenes/stm32mp257-dk.xcheck, from the
// STM32MP257F-DK probe of 2026-12-13 (header of that file); constraints read
// from source. Expected values cross-checked with docs/wp5-trial-scenes-
// stm32mp257.md and docs/platform-capabilities.md (STM32MP257 (LTDC)).
// Model only; no hardware result and no timing.
//! Host test: pins the LTDC capability facts the STM32MP257F-DK advice depends
//! on and the `trial_advise` output for the stm32mp257-dk-*.scene files.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/trial_advise.rs"]
mod trial_advise;

use composition_core::{PixelFormat, PlaneKind, Zpos};
use trial_advise::{parse_caps, parse_scene, render};

const CAPS: &str = include_str!("data/trial-scenes/stm32mp257-dk.xcheck");

fn has_format(p: &composition_core::PlaneCaps, code: &[u8; 4]) -> bool {
    let f = PixelFormat::fourcc(code);
    p.formats.as_slice().iter().any(|x| x.format == f)
}

#[test]
fn stm32mp257_caps_facts() {
    let caps = parse_caps(CAPS).unwrap();
    assert!(
        caps.origin.starts_with("observed 2026-12-13"),
        "{}",
        caps.origin
    );
    assert!(caps.origin.contains("not re-probed"), "{}", caps.origin);
    // One CRTC (41) at 1920x1080, three planes, no cursor plane.
    assert_eq!(caps.caps.outputs.len(), 1);
    assert_eq!(caps.caps.outputs[0].id.0, 41);
    let planes = caps.caps.planes.as_slice();
    let ids: Vec<u32> = planes.iter().map(|p| p.id.0).collect();
    assert_eq!(ids, [34, 42, 49]);
    let kinds: Vec<PlaneKind> = planes.iter().map(|p| p.kind).collect();
    assert_eq!(
        kinds,
        [PlaneKind::Primary, PlaneKind::Overlay, PlaneKind::Overlay]
    );
    for p in planes {
        assert_eq!(p.outputs, 1, "{p:?}");
        assert!(p.plane_alpha, "{p:?}");
        // Linear only, on every format of every plane.
        assert!(p.formats.as_slice().iter().all(|f| f.modifier.0 == 0));
        assert_eq!(p.max_source, None, "{p:?}");
        assert!(!p.full_output_only, "{p:?}");
        assert!(has_format(p, b"XR24") && has_format(p, b"AR24"), "{p:?}");
        // Writable zpos 0..2 on all three planes, primary included.
        assert_eq!(p.zpos, Zpos::Range { min: 0, max: 2 }, "{p:?}");
    }
    // Format counts without C8: 20, 24 and 16 (platform-capabilities.md: 21, 25
    // and 17 with C8, which the topology does not carry).
    let counts: Vec<usize> = planes.iter().map(|p| p.formats.as_slice().len()).collect();
    assert_eq!(counts, [20, 24, 16]);
    // YUV 4:2:0 only on plane 42; packed YUV on 34 and 42; none on 49.
    for code in [b"NV12", b"NV21", b"YU12", b"YV12"] {
        assert!(!has_format(&planes[0], code));
        assert!(has_format(&planes[1], code));
        assert!(!has_format(&planes[2], code));
    }
    assert!(has_format(&planes[0], b"YUYV") && has_format(&planes[1], b"YUYV"));
    assert!(!has_format(&planes[2], b"YUYV"));
    // Scaling: planes 34 and 42 scale (up to 1080x, no downscale), plane 49
    // accepts only 1:1 (DriverProfile::Stm32Ltdc, observed 2026-11-27 per
    // profile.rs).
    for p in &planes[..2] {
        let s = p.scaling.expect("scaler on layers 0 and 1");
        assert_eq!(s.max_upscale, 1080 << 16, "{p:?}");
        assert_eq!(s.max_downscale, 1 << 16, "{p:?}");
    }
    assert_eq!(planes[2].scaling, None);
}

/// Expected advice per `stm32mp257-dk-*.scene` (planner only;
/// docs/wp5-trial-scenes-stm32mp257.md section 3).
#[test]
fn stm32mp257_trial_scenes_advice_is_pinned() {
    let caps = parse_caps(CAPS).unwrap();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/trial-scenes");
    type Views = &'static [(&'static str, &'static str)];
    let expect: [(&str, Views); 6] = [
        ("a-egl-fullscreen", &[("full", "plane 34 (zpos 0)")]),
        ("b-shm-window", &[("shm", "plane 34 (zpos 0)")]),
        (
            "c-shm-terminal",
            &[
                ("shm-window", "plane 34 (zpos 0)"),
                ("terminal", "plane 42 (zpos 1)"),
            ],
        ),
        (
            "d-translucent-panel",
            &[
                ("desktop", "plane 34 (zpos 0)"),
                ("panel", "plane 42 (zpos 1)"),
            ],
        ),
        (
            "e-two-windows",
            &[
                ("window-a", "plane 34 (zpos 0)"),
                ("window-b", "plane 42 (zpos 1)"),
            ],
        ),
        (
            "f-video-nv12",
            &[
                ("desktop", "plane 34 (zpos 0)"),
                ("video", "plane 42 (zpos 1)"),
            ],
        ),
    ];
    for (name, views) in expect {
        let text =
            std::fs::read_to_string(dir.join(format!("stm32mp257-dk-{name}.scene"))).unwrap();
        let scene = parse_scene(&text).unwrap();
        assert_eq!(scene.output, Some(41), "{name}");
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
        assert!(out.contains("compose run: none"), "{name}\n{out}");
        assert!(out.contains("timing: not measured"), "{name}\n{out}");
        let f = std::fs::read_to_string(dir.join(format!("stm32mp257-dk-{name}.frames.xcheck")))
            .unwrap();
        let layers = text.lines().filter(|l| l.starts_with("layer ")).count();
        assert_eq!(f.matches("\n  layer buffer=").count(), layers, "{name}");
        assert!(f.lines().any(|l| l == "profile generic"), "{name}");
    }
}

/// The engine profile (`DriverProfile::Stm32Ltdc`) leaves only straight alpha
/// (`Coverage`) on every plane. The reader has no STM32 profile, so the same
/// effect is built by rewriting the plane lines: a scene with an AR24
/// premultiplied view then has no plane for the layer or for advise's
/// premultiplied composition target (`NoComposePlane`, BLEND), while a scene
/// with opaque views still gets its planes.
#[test]
fn stm32mp257_profile_blend_difference_is_pinned() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/trial-scenes");
    let coverage = parse_caps(&CAPS.replace("blend=premul", "blend=coverage")).unwrap();
    let panel =
        std::fs::read_to_string(dir.join("stm32mp257-dk-d-translucent-panel.scene")).unwrap();
    let err = render(&coverage, &parse_scene(&panel).unwrap(), true).unwrap_err();
    assert!(err.contains("NoComposePlane"), "{err}");
    assert!(err.contains("BLEND"), "{err}");
    let shm = std::fs::read_to_string(dir.join("stm32mp257-dk-b-shm-window.scene")).unwrap();
    let out = render(&coverage, &parse_scene(&shm).unwrap(), true).unwrap();
    assert!(out.contains("plane 34 (zpos 0)"), "{out}");
}
