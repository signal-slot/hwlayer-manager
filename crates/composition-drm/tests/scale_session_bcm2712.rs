// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2712/,
// observed 2026-11-28 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! `DriverProfile::Vc4Hvs6` `ScaleLimits` against the recorded Raspberry Pi 5
//! (BCM2712, HVS6) scale session of 2026-11-28 (HVS Q1).
//!
//! Data file: `data/bcm2712/scale-session-2026-11-28.txt`. It is the quoted
//! `scale_probe` output of `docs/vc4-hvs-session-rpi5-scale-2026-11-28.md`,
//! copied verbatim: two runs (`--max-factor 32` at destination 960x540, and
//! `--dst 1920x1080 --max-factor 4096`), each printing one `RESULT` line for
//! the primary plane 83 and the first overlay 107 (the doc says the other 15
//! overlays gave the same line), the `NOTE`, and a `VERDICT` line per run.
//! Evidence tags: *observed* = a `RESULT` line, TEST_ONLY on the board. A `+`
//! after a factor means no rejection up to that value (the ladder's end, not
//! a limit). `min_downscale=0.5` with `downscale=accepted` means 2x down was
//! accepted and nothing smaller was tried (`scale_probe`'s fixed ladder is
//! 0.5, 0.75, 0.9), so the downscale limit is *not found*, not 2.
//!
//! The profile's upscale claim (32x) is below what was measured (1080x both
//! axes, 1920x horizontally); that is tested in an `#[ignore]` test for
//! `profile-tighten`. The profile never claims more than was accepted.
//!
//! Follows `scaling_vc4.rs`. No dependencies are added.

use composition_core::{Capabilities, OutputCaps, OutputId, PlaneCaps, PlaneId, PlaneKind, Size};
use composition_drm::DriverProfile;
use std::collections::BTreeMap;

const DATA: &str = include_str!("data/bcm2712/scale-session-2026-11-28.txt");

/// Largest accepted factors of one plane, as 16.16 fixed point, over all runs.
#[derive(Default, Clone, Copy, Debug)]
struct Accepted {
    up_h: u32,
    up_v: u32,
    up_both: u32,
    /// Largest accepted downscale factor (source / destination): 1 / min_downscale.
    down: u32,
}

type Planes = BTreeMap<u32, (String, Accepted)>;

fn fixed(s: &str) -> u32 {
    let v: f64 = s.trim_end_matches('+').parse().expect("factor");
    (v * 65536.0).round() as u32
}

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    let k = format!("{key}=");
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(k.as_str()))
        .unwrap_or_else(|| panic!("no {key} in {line}"))
}

fn parse(text: &str) -> Planes {
    let mut planes = Planes::new();
    for line in text.lines().filter(|l| l.starts_with("RESULT ")) {
        let id: u32 = field(line, "plane").parse().unwrap();
        let kind = field(line, "kind").to_string();
        let e = &mut planes.entry(id).or_insert((kind, Accepted::default())).1;
        e.up_h = e.up_h.max(fixed(field(line, "max_upscale_h")));
        e.up_v = e.up_v.max(fixed(field(line, "max_upscale_v")));
        e.up_both = e.up_both.max(fixed(field(line, "max_upscale_both")));
        if field(line, "downscale") == "accepted" {
            let min = fixed(field(line, "min_downscale"));
            // 1 / min in 16.16: 2^32 / min.
            e.down = e.down.max(((1u64 << 32) / u64::from(min)) as u32);
        }
    }
    planes
}

fn profile_caps(planes: &Planes) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (&id, (kind, _)) in planes {
        let kind = match kind.as_str() {
            "Primary" => PlaneKind::Primary,
            "Overlay" => PlaneKind::Overlay,
            other => panic!("kind {other}"),
        };
        caps.planes
            .push(PlaneCaps {
                id: PlaneId(id),
                kind,
                outputs: 1,
                ..PlaneCaps::default()
            })
            .unwrap();
    }
    DriverProfile::Vc4Hvs6.apply(&mut caps);
    caps
}

#[test]
fn parser_reads_both_runs_for_both_planes() {
    let p = parse(DATA);
    assert_eq!(p.keys().copied().collect::<Vec<_>>(), [83, 107]);
    assert_eq!(p[&83].0, "Primary");
    assert_eq!(p[&107].0, "Overlay");
}

#[test]
fn largest_accepted_factors_per_plane() {
    for (id, (_, a)) in parse(DATA) {
        assert_eq!(a.up_h, 1920 << 16, "plane {id} up_h");
        assert_eq!(a.up_v, 1080 << 16, "plane {id} up_v");
        assert_eq!(a.up_both, 1080 << 16, "plane {id} up_both");
        // 2x down accepted; nothing smaller was tried.
        assert_eq!(a.down, 2 << 16, "plane {id} down");
    }
}

#[test]
fn hvs6_profile_never_claims_more_than_accepted() {
    let measured = parse(DATA);
    let caps = profile_caps(&measured);
    for plane in caps.planes.as_slice() {
        let acc = measured[&plane.id.0].1;
        let s = plane.scaling.expect("HVS6 profile claims scaling");
        assert!(
            s.max_upscale <= acc.up_h.min(acc.up_v).min(acc.up_both),
            "plane {}: upscale claim {} > accepted",
            plane.id.0,
            s.max_upscale
        );
        assert!(
            s.max_downscale <= acc.down,
            "plane {}: downscale claim {} > accepted {}",
            plane.id.0,
            s.max_downscale,
            acc.down
        );
    }
}

#[test]
fn hvs6_profile_downscale_equals_the_accepted_2x() {
    let caps = profile_caps(&parse(DATA));
    for plane in caps.planes.as_slice() {
        assert_eq!(plane.scaling.unwrap().max_downscale, 2 << 16);
    }
}

#[test]
#[ignore = "profile-tighten: the profile claims 32x up; the board accepted 1080x on both axes (1920x horizontally)"]
fn hvs6_profile_upscale_claim_equals_measured() {
    let measured = parse(DATA);
    let caps = profile_caps(&measured);
    for plane in caps.planes.as_slice() {
        let acc = measured[&plane.id.0].1;
        assert_eq!(
            plane.scaling.unwrap().max_upscale,
            acc.up_both,
            "plane {}",
            plane.id.0
        );
    }
}
