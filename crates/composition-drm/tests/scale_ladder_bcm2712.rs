// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2712/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! `DriverProfile::Vc4Hvs6` `ScaleLimits` against the recorded Raspberry Pi 5
//! (BCM2712, HVS6) `scale_probe` ladder and mode-size runs of 2026-11-27
//! (HVS Q1). Evidence tag: *observed* (TEST_ONLY on the board).
//!
//! Data: `data/bcm2712/scale-probe-ladder-2026-11-27.txt` (`--max-factor 64`,
//! planes 83 primary and 107 overlay, dst 960x540; one `SCALE` line per rung)
//! and `data/bcm2712/scale-probe-modesize-2026-11-27.txt` (`--max-factor 32`,
//! dst = mode size 1920x1080, 17 planes, one `RESULT` line each).
//! A `+` after a factor means no rejection up to the ladder's end, not a
//! limit. The downscale ladder only went to 0.5 (2x down), so 2x is the
//! largest accepted downscale, not a found limit. The parser is local.

use composition_core::{Capabilities, OutputCaps, OutputId, PlaneCaps, PlaneId, PlaneKind, Size};
use composition_drm::DriverProfile;
use std::collections::BTreeMap;

const LADDER: &str = include_str!("data/bcm2712/scale-probe-ladder-2026-11-27.txt");
const MODESIZE: &str = include_str!("data/bcm2712/scale-probe-modesize-2026-11-27.txt");

/// One rung: (plane, axis, factor in 16.16, accepted).
type Rung = (u32, String, u32, bool);

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    let k = format!("{key}=");
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(k.as_str()))
        .unwrap_or_else(|| panic!("no {key} in {line}"))
}

fn fixed(s: &str) -> u32 {
    let v: f64 = s.trim_end_matches('+').parse().expect("factor");
    (v * 65536.0).round() as u32
}

fn rungs(text: &str) -> Vec<Rung> {
    text.lines()
        .filter(|l| l.starts_with("SCALE "))
        .map(|l| {
            (
                field(l, "plane").parse().unwrap(),
                field(l, "axis").to_string(),
                fixed(field(l, "factor")),
                field(l, "test_only") == "accepted",
            )
        })
        .collect()
}

/// Per plane: (kind, largest accepted upscale over all axes, largest accepted
/// downscale = 1 / smallest accepted factor), all 16.16.
fn limits(text: &str) -> BTreeMap<u32, (String, u32, u32)> {
    let mut m: BTreeMap<u32, (String, u32, u32)> = BTreeMap::new();
    // kind comes from the RESULT lines.
    for l in text.lines().filter(|l| l.starts_with("RESULT ")) {
        m.entry(field(l, "plane").parse().unwrap())
            .or_insert((field(l, "kind").to_string(), 0, 0));
    }
    // Per axis, the largest factor accepted; the plane's value is the min over
    // axes (a claim must hold on every axis).
    let mut up: BTreeMap<(u32, String), u32> = BTreeMap::new();
    for (p, axis, f, ok) in rungs(text) {
        if !ok {
            continue;
        }
        if f >= 1 << 16 {
            let e = up.entry((p, axis)).or_default();
            *e = (*e).max(f);
        } else if let Some(e) = m.get_mut(&p) {
            let d = ((1u64 << 32) / u64::from(f)) as u32;
            e.2 = e.2.max(d);
        }
    }
    for ((p, _), f) in up {
        let e = m.get_mut(&p).expect("RESULT line for plane");
        e.1 = if e.1 == 0 { f } else { e.1.min(f) };
    }
    m
}

/// Mode-size run: per plane (kind, max_upscale_* min, downscale as 16.16).
fn modesize(text: &str) -> BTreeMap<u32, (String, u32, u32)> {
    text.lines()
        .filter(|l| l.starts_with("RESULT "))
        .map(|l| {
            let up = ["max_upscale_h", "max_upscale_v", "max_upscale_both"]
                .iter()
                .map(|k| fixed(field(l, k)))
                .min()
                .unwrap();
            assert_eq!(field(l, "downscale"), "accepted", "{l}");
            let down = ((1u64 << 32) / u64::from(fixed(field(l, "min_downscale")))) as u32;
            (
                field(l, "plane").parse().unwrap(),
                (field(l, "kind").to_string(), up, down),
            )
        })
        .collect()
}

fn profile_scale(planes: &BTreeMap<u32, (String, u32, u32)>) -> BTreeMap<u32, (u32, u32)> {
    // The profile claim is per plane; apply it in chunks that fit the
    // composition-core plane cap (the mode-size run has 17 planes).
    let ids: Vec<_> = planes.iter().collect();
    let mut out = BTreeMap::new();
    for chunk in ids.chunks(8) {
        let mut caps = Capabilities::default();
        caps.outputs
            .push(OutputCaps {
                id: OutputId(0),
                size: Size::new(1920, 1080),
                refresh_mhz: 60_000,
            })
            .unwrap();
        for (&id, (kind, ..)) in chunk {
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
        for p in caps.planes.as_slice() {
            let s = p.scaling.expect("HVS6 profile claims scaling");
            out.insert(p.id.0, (s.max_upscale, s.max_downscale));
        }
    }
    out
}

#[test]
fn ladder_parser_reads_both_planes() {
    let l = limits(LADDER);
    assert_eq!(l.keys().copied().collect::<Vec<_>>(), [83, 107]);
    assert_eq!(l[&83].0, "Primary");
    assert_eq!(l[&107].0, "Overlay");
    assert_eq!(rungs(LADDER).len(), 90);
    // Largest accepted: 64x up on every axis, 2x down.
    for (id, (_, up, down)) in &l {
        assert_eq!(*up, 64 << 16, "plane {id}");
        assert_eq!(*down, 2 << 16, "plane {id}");
    }
}

#[test]
fn modesize_parser_reads_all_seventeen_planes() {
    let m = modesize(MODESIZE);
    assert_eq!(m.len(), 17);
    for (id, (_, up, down)) in &m {
        assert_eq!(*up, 32 << 16, "plane {id}");
        assert_eq!(*down, 2 << 16, "plane {id}");
    }
}

#[test]
fn no_rung_of_the_ladder_was_refused() {
    assert!(rungs(LADDER).iter().all(|r| r.3), "a rung was refused");
}

#[test]
fn hvs6_claims_lie_within_the_ladder() {
    let l = limits(LADDER);
    for (id, (up, down)) in profile_scale(&l) {
        assert!(up <= l[&id].1, "plane {id}: upscale claim {up}");
        assert!(down <= l[&id].2, "plane {id}: downscale claim {down}");
    }
}

#[test]
fn hvs6_claims_lie_within_the_mode_size_run() {
    let m = modesize(MODESIZE);
    for (id, (up, down)) in profile_scale(&m) {
        assert!(up <= m[&id].1, "plane {id}: upscale claim {up}");
        assert!(down <= m[&id].2, "plane {id}: downscale claim {down}");
    }
}

#[test]
fn no_claimed_ratio_was_refused() {
    let claims = profile_scale(&limits(LADDER));
    for (p, axis, f, ok) in rungs(LADDER) {
        let (up, down) = claims[&p];
        let claimed = if f >= 1 << 16 {
            f <= up
        } else {
            ((1u64 << 32) / u64::from(f)) as u32 <= down
        };
        assert!(!claimed || ok, "plane {p} axis {axis} factor {f} refused");
    }
}
