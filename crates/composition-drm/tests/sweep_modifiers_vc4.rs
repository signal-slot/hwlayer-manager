//! The recorded `kms_sweep modifiers` TEST_ONLY runs of the Raspberry Pi
//! boards against the modifier claims of `Vc4Hvs5` and `Vc4Hvs6`.
//!
//! Data (observed 2026-11-27, host UTC, `kms_sweep modifiers --modifier
//! vc4-t-tiled --modifier sand64 --modifier sand128 --modifier sand256`):
//! - `tests/data/bcm2711/sweep-modifiers-2026-11-27.txt`: reTerminal CM4,
//!   BCM2711 HVS5, kernel 6.12.47+rpt-rpi-v8, planes 79, 127, 138.
//! - `tests/data/bcm2712/sweep-modifiers-2026-11-27.txt`: Raspberry Pi 5,
//!   BCM2712 HVS6, kernel 6.18.50+rpt-rpi-2712, planes 83, 107, 118.
//!
//! Each `MODIFIER` line is one (format, modifier) pair on one plane. A pair
//! the blob lists (`listed=yes`) whose ADDFB2 worked (`addfb=ok`) has a
//! TEST_ONLY result; those are the pairs judged here. Pairs that fail ADDFB2
//! (`unsupported-format`, or `EINVAL` for `listed=no`) never reach TEST_ONLY.
//!
//! Rule: the pairs a profile keeps after `apply` were all accepted by
//! TEST_ONLY, and nothing the profile drops was accepted (HVS6 drops what
//! the recording refused; HVS5 drops nothing). The parser is local.

use composition_core::{
    Capabilities, FormatModifier, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Size,
};
use composition_drm::DriverProfile;

const BCM2711: &str = include_str!("data/bcm2711/sweep-modifiers-2026-11-27.txt");
const BCM2712: &str = include_str!("data/bcm2712/sweep-modifiers-2026-11-27.txt");

#[derive(Debug)]
struct Row {
    plane: u32,
    format: PixelFormat,
    modifier: u64,
    listed: bool,
    addfb: String,
    test_only: String,
}

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(key)?.strip_prefix('='))
        .unwrap_or_else(|| panic!("no {key} in {line}"))
}

fn parse(text: &str) -> Vec<Row> {
    text.lines()
        .filter(|l| l.starts_with("MODIFIER "))
        .map(|l| {
            let name: [u8; 4] = field(l, "format").as_bytes().try_into().unwrap();
            let hex = field(l, "modifier").trim_start_matches("0x");
            // `test_only` may hold a space ("not reached"): take the rest.
            let t = l.split("test_only=").nth(1).unwrap().trim();
            Row {
                plane: field(l, "plane").parse().unwrap(),
                format: PixelFormat::fourcc(&name),
                modifier: u64::from_str_radix(hex, 16).unwrap(),
                listed: field(l, "listed") == "yes",
                addfb: field(l, "addfb").to_string(),
                test_only: t.to_string(),
            }
        })
        .collect()
}

/// Rows that reached TEST_ONLY.
fn judged(rows: &[Row]) -> Vec<&Row> {
    rows.iter()
        .filter(|r| r.listed && r.addfb == "ok")
        .inspect(|r| assert!(r.test_only == "ok" || r.test_only == "EINVAL", "{r:?}"))
        .collect()
}

/// The pairs of `rows` that survive `profile` on one plane (at most
/// `MAX_FORMATS` rows are fed per call, so callers pass chunks).
fn kept(profile: DriverProfile, rows: &[&Row]) -> Vec<(PixelFormat, u64)> {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Overlay,
        outputs: 1,
        ..PlaneCaps::default()
    };
    for r in rows {
        plane
            .formats
            .push(FormatModifier {
                format: r.format,
                modifier: Modifier(r.modifier),
            })
            .unwrap();
    }
    caps.planes.push(plane).unwrap();
    profile.apply(&mut caps);
    caps.planes[0]
        .formats
        .as_slice()
        .iter()
        .map(|p| (p.format, p.modifier.0))
        .collect()
}

fn check(text: &str, planes: [u32; 3], profile: DriverProfile, drops_refused: bool) {
    let rows = parse(text);
    // Unlisted pairs never reach TEST_ONLY: ADDFB2 refuses them.
    for r in rows.iter().filter(|r| !r.listed) {
        assert!(
            r.addfb == "EINVAL" || r.addfb == "unsupported-format",
            "{r:?}"
        );
        assert_eq!(r.test_only, "not reached", "{r:?}");
    }
    for plane in planes {
        let on_plane: Vec<&Row> = judged(&rows)
            .into_iter()
            .filter(|r| r.plane == plane)
            .collect();
        assert!(!on_plane.is_empty(), "plane {plane}");
        for chunk in on_plane.chunks(composition_core::limits::MAX_FORMATS) {
            let survivors = kept(profile, chunk);
            for r in chunk {
                let claimed = survivors.contains(&(r.format, r.modifier));
                let accepted = r.test_only == "ok";
                if claimed {
                    assert!(accepted, "claimed but refused: {r:?}");
                } else if drops_refused {
                    assert!(!accepted, "dropped but accepted: {r:?}");
                }
            }
            // The profile never invents a pair.
            assert!(survivors.len() <= chunk.len());
        }
    }
    // Same result on every recorded plane.
    let sig = |p: u32| -> Vec<(PixelFormat, u64, String)> {
        judged(&rows)
            .into_iter()
            .filter(|r| r.plane == p)
            .map(|r| (r.format, r.modifier, r.test_only.clone()))
            .collect()
    };
    assert_eq!(sig(planes[0]), sig(planes[1]));
    assert_eq!(sig(planes[0]), sig(planes[2]));
}

#[test]
fn bcm2711_modifiers_claimed_by_hvs5_were_accepted() {
    let rows = parse(BCM2711);
    // Every pair that reached TEST_ONLY was accepted, vendor modifiers too.
    assert!(judged(&rows).iter().all(|r| r.test_only == "ok"));
    assert!(judged(&rows)
        .iter()
        .any(|r| r.modifier == 0x0700_0000_0000_0003));
    check(BCM2711, [79, 127, 138], DriverProfile::Vc4Hvs5, true);
}

#[test]
fn bcm2712_modifiers_claimed_by_hvs6_were_accepted() {
    let rows = parse(BCM2712);
    // T-tiled and SAND64 were refused by TEST_ONLY; SAND128/256 and linear
    // were accepted. This is what Vc4Hvs6 drops and keeps.
    for r in judged(&rows) {
        let refused = r.modifier == 0x0700_0000_0000_0001 || r.modifier == 0x0700_0000_0000_0003;
        assert_eq!(r.test_only == "EINVAL", refused, "{r:?}");
    }
    check(BCM2712, [83, 107, 118], DriverProfile::Vc4Hvs6, true);
}
