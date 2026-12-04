// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Recorded `kms_sweep modifiers` runs (RK3588, BCM2711, BCM2712, observed
//! 2026-11-27) against what the `Rk3588Vop2`, `Vc4Hvs5` and `Vc4Hvs6`
//! profiles claim about formats and modifiers.
//!
//! Data (copied under `tests/data/`, public API only):
//! - `rk3588/sweep-modifiers-2026-11-27.txt`: NanoPC-T6, kernel
//!   6.18.55-current-rockchip64, `--modifier linear --modifier afbc-16x16
//!   --modifier sand128`, every format, planes 33 45 51 (Cluster, AFBC only
//!   listed) and 57 63 69 75 (Esmart, linear only listed).
//! - `bcm2711/...`: reTerminal CM4, 6.12.47+rpt-rpi-v8, planes 79 127 138.
//! - `bcm2712/...`: RPi5, 6.18.50+rpt-rpi-2712, planes 83 107 118.
//!
//! Line format (kms_sweep `modifiers`):
//! `MODIFIER plane=P format=F modifier=0xM listed=yes|no addfb=ok|EINVAL|
//! unsupported-format test_only=ok|EINVAL|not reached`. A pair is *accepted*
//! when both `addfb` and `test_only` are `ok`.
//!
//! Method: the pairs the sweep marked `listed=yes` are put into a `PlaneCaps`
//! (at most `MAX_FORMATS` at a time, the cap being a composition-core
//! decision), the profile is applied, and the surviving list is compared
//! with what the kernel accepted.
//!
//! Findings pinned here (none needs `#[ignore]` except the last test):
//! - RK3588 Cluster planes accept LINEAR (10 formats, `test_only=ok`) although
//!   linear is not in their `IN_FORMATS` (RK Q1); the profile does not claim
//!   it. `profile_claims_linear_on_cluster` states the wish and is ignored.
//! - Esmart accepts no AFBC; the profile adds none.
//! - HVS6 kernel refuses T-tiled and SAND64 pairs at `TEST_ONLY` although the
//!   blob lists them; `Vc4Hvs6` removes exactly those. HVS5 accepts them all
//!   and `Vc4Hvs5` keeps them.
//! - Observed, not inferred; the SAND128 and SAND256 rows are accepted on
//!   both SoCs and are kept.

use composition_core::limits::MAX_FORMATS;
use composition_core::{Capabilities, FormatModifier, Modifier, PixelFormat, PlaneCaps, PlaneId};
use composition_drm::DriverProfile;
use std::collections::BTreeMap;

const RK: &str = include_str!("data/rk3588/sweep-modifiers-2026-11-27.txt");
const HVS5: &str = include_str!("data/bcm2711/sweep-modifiers-2026-11-27.txt");
const HVS6: &str = include_str!("data/bcm2712/sweep-modifiers-2026-11-27.txt");

const LINEAR: u64 = 0;
const T_TILED: u64 = 0x0700_0000_0000_0001;
const SAND64: u64 = 0x0700_0000_0000_0003;
const SAND128: u64 = 0x0700_0000_0000_0004;
const SAND256: u64 = 0x0700_0000_0000_0005;
const AFBC_01: u64 = 0x0800_0000_0000_0001;

#[derive(Clone, Debug)]
struct Row {
    plane: u32,
    format: String,
    modifier: u64,
    listed: bool,
    addfb: String,
    test_only: String,
}

impl Row {
    fn accepted(&self) -> bool {
        self.addfb == "ok" && self.test_only == "ok"
    }
    fn pair(&self) -> FormatModifier {
        let b: [u8; 4] = self.format.as_bytes().try_into().expect("fourcc");
        FormatModifier {
            format: PixelFormat::fourcc(&b),
            modifier: Modifier(self.modifier),
        }
    }
}

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    // `test_only=` is last and may hold a space ("not reached").
    if key == "test_only" {
        return line
            .split_once(" test_only=")
            .expect("test_only")
            .1
            .trim_end();
    }
    let pre = format!("{key}=");
    line.split(' ')
        .find_map(|t| t.strip_prefix(pre.as_str()))
        .unwrap_or_else(|| panic!("no {key} in {line}"))
}

fn parse(text: &str) -> Vec<Row> {
    let rows: Vec<Row> = text
        .lines()
        .filter(|l| l.starts_with("MODIFIER "))
        .map(|l| {
            let m = field(l, "modifier");
            Row {
                plane: field(l, "plane").parse().unwrap(),
                format: field(l, "format").to_string(),
                modifier: u64::from_str_radix(m.trim_start_matches("0x"), 16).unwrap(),
                listed: match field(l, "listed") {
                    "yes" => true,
                    "no" => false,
                    other => panic!("listed={other}"),
                },
                addfb: field(l, "addfb").to_string(),
                test_only: field(l, "test_only").to_string(),
            }
        })
        .collect();
    assert!(!rows.is_empty());
    rows
}

fn of_plane(rows: &[Row], plane: u32) -> Vec<Row> {
    rows.iter().filter(|r| r.plane == plane).cloned().collect()
}

fn planes(rows: &[Row]) -> Vec<u32> {
    let mut p: Vec<u32> = rows.iter().map(|r| r.plane).collect();
    p.dedup();
    p.sort();
    p.dedup();
    p
}

/// The pairs left on one plane after the profile, from the given pairs.
fn after(profile: DriverProfile, pairs: &[FormatModifier]) -> Vec<FormatModifier> {
    assert!(pairs.len() <= MAX_FORMATS);
    let mut caps = Capabilities::default();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        ..PlaneCaps::default()
    };
    for p in pairs {
        plane.formats.push(*p).unwrap();
    }
    caps.planes.push(plane).unwrap();
    profile.apply(&mut caps);
    caps.planes.as_slice()[0].formats.as_slice().to_vec()
}

/// Profile survivors over all listed pairs of a plane, in chunks of the cap.
fn survivors(profile: DriverProfile, rows: &[Row]) -> Vec<FormatModifier> {
    let listed: Vec<FormatModifier> = rows.iter().filter(|r| r.listed).map(Row::pair).collect();
    listed
        .chunks(MAX_FORMATS)
        .flat_map(|c| after(profile, c))
        .collect()
}

fn count(rows: &[Row], modifier: u64, f: impl Fn(&Row) -> bool) -> usize {
    rows.iter()
        .filter(|r| r.modifier == modifier && f(r))
        .count()
}

#[test]
fn parser_reads_every_line_of_each_recording() {
    // Three runs for bcm2711/bcm2712 (three planes), one for RK (seven).
    assert_eq!(planes(&parse(RK)), vec![33, 45, 51, 57, 63, 69, 75]);
    assert_eq!(planes(&parse(HVS5)), vec![79, 127, 138]);
    assert_eq!(planes(&parse(HVS6)), vec![83, 107, 118]);
    for text in [RK, HVS5, HVS6] {
        for r in parse(text) {
            assert!(matches!(
                r.addfb.as_str(),
                "ok" | "EINVAL" | "unsupported-format"
            ));
            assert!(matches!(
                r.test_only.as_str(),
                "ok" | "EINVAL" | "not reached"
            ));
        }
    }
}

// ---- RK3588 ---------------------------------------------------------------

const RK_CLUSTER: [u32; 3] = [33, 45, 51];
const RK_ESMART: [u32; 4] = [57, 63, 69, 75];

#[test]
fn rk_cluster_accepts_linear_although_not_listed() {
    let rows = parse(RK);
    for p in RK_CLUSTER {
        let r = of_plane(&rows, p);
        // RK Q1 fact: not listed, yet accepted for 10 of the 14 formats; the
        // other four are refused by ADDFB2 before TEST_ONLY.
        assert_eq!(count(&r, LINEAR, |x| x.listed), 0, "plane {p}");
        assert_eq!(count(&r, LINEAR, Row::accepted), 10, "plane {p}");
        assert_eq!(count(&r, LINEAR, |x| x.addfb == "EINVAL"), 2, "plane {p}");
        assert_eq!(
            count(&r, LINEAR, |x| x.addfb == "unsupported-format"),
            2,
            "plane {p}"
        );
    }
}

#[test]
fn rk_cluster_accepts_every_listed_afbc_pair_that_addfb_allows() {
    let rows = parse(RK);
    for p in RK_CLUSTER {
        let r = of_plane(&rows, p);
        let afbc: Vec<&Row> = r.iter().filter(|x| x.modifier >> 56 == 0x08).collect();
        assert_eq!(afbc.len(), 9 * 14, "plane {p}");
        assert!(afbc.iter().all(|x| x.listed));
        assert_eq!(afbc.iter().filter(|x| x.accepted()).count(), 9 * 12);
        // Never a listed pair refused by TEST_ONLY.
        assert!(afbc
            .iter()
            .all(|x| x.accepted() || x.addfb == "unsupported-format"));
        // Not accepted: SAND128 (not listed, EINVAL or unsupported at ADDFB2).
        assert_eq!(count(&r, SAND128, Row::accepted), 0);
    }
}

#[test]
fn rk_esmart_accepts_linear_only() {
    let rows = parse(RK);
    for p in RK_ESMART {
        let r = of_plane(&rows, p);
        assert_eq!(count(&r, LINEAR, |x| x.listed), 21, "plane {p}");
        assert_eq!(count(&r, LINEAR, Row::accepted), 19);
        // AFBC passes ADDFB2 for 9 formats but TEST_ONLY refuses it: not listed.
        assert_eq!(count(&r, AFBC_01, |x| x.listed), 0);
        assert_eq!(count(&r, AFBC_01, Row::accepted), 0);
        assert_eq!(
            count(&r, AFBC_01, |x| x.addfb == "ok" && x.test_only == "EINVAL"),
            9
        );
        assert_eq!(count(&r, SAND128, Row::accepted), 0);
    }
}

#[test]
fn rk_profile_keeps_every_listed_accepted_pair_and_adds_nothing() {
    let rows = parse(RK);
    for p in RK_CLUSTER.iter().chain(RK_ESMART.iter()) {
        let r = of_plane(&rows, *p);
        let listed: Vec<FormatModifier> = r.iter().filter(|x| x.listed).map(Row::pair).collect();
        let kept = survivors(DriverProfile::Rk3588Vop2, &r);
        assert_eq!(
            kept, listed,
            "plane {p}: the profile leaves formats as KMS listed"
        );
        // Every listed pair the kernel accepted is still claimed.
        for x in r.iter().filter(|x| x.listed && x.accepted()) {
            assert!(kept.contains(&x.pair()));
        }
        // No claim of a pair the kernel refused at TEST_ONLY.
        for x in r
            .iter()
            .filter(|x| x.addfb == "ok" && x.test_only == "EINVAL")
        {
            assert!(
                !kept.contains(&x.pair()),
                "plane {p} {} {:#x}",
                x.format,
                x.modifier
            );
        }
    }
}

#[test]
fn rk_profile_does_not_claim_linear_on_cluster() {
    // Pins today's behaviour next to the recorded acceptance.
    let rows = parse(RK);
    for p in RK_CLUSTER {
        let kept = survivors(DriverProfile::Rk3588Vop2, &of_plane(&rows, p));
        assert!(kept.iter().all(|f| f.modifier != Modifier::LINEAR));
    }
}

#[test]
#[ignore = "RK Q1: the kernel accepts linear on Cluster planes (observed 2026-11-27) but \
IN_FORMATS does not list it and Rk3588Vop2 adds no linear pair; a profile or core decision"]
fn profile_claims_linear_on_cluster() {
    let rows = parse(RK);
    for p in RK_CLUSTER {
        let r = of_plane(&rows, p);
        let kept = survivors(DriverProfile::Rk3588Vop2, &r);
        for x in r.iter().filter(|x| x.modifier == LINEAR && x.accepted()) {
            assert!(kept.contains(&x.pair()), "plane {p} {}", x.format);
        }
    }
}

// ---- BCM2711 (HVS5) and BCM2712 (HVS6) -------------------------------------

#[test]
fn hvs5_kernel_accepts_every_listed_pair_addfb_allows() {
    let rows = parse(HVS5);
    for p in planes(&rows) {
        let r = of_plane(&rows, p);
        for m in [LINEAR, T_TILED, SAND64, SAND128, SAND256] {
            assert!(
                r.iter()
                    .filter(|x| x.modifier == m && x.listed)
                    .all(|x| x.accepted() || x.addfb == "unsupported-format"),
                "plane {p} modifier {m:#x}"
            );
        }
        assert_eq!(count(&r, T_TILED, |x| x.listed && x.accepted()), 8);
        assert_eq!(count(&r, SAND64, |x| x.listed && x.accepted()), 2);
        assert_eq!(count(&r, SAND128, |x| x.listed && x.accepted()), 2);
        assert_eq!(count(&r, SAND256, |x| x.listed && x.accepted()), 2);
        // Unlisted modifiers never get past ADDFB2 (EINVAL / unsupported).
        assert!(r.iter().filter(|x| !x.listed).all(|x| !x.accepted()));
    }
}

#[test]
fn hvs5_profile_keeps_what_the_kernel_accepts() {
    let rows = parse(HVS5);
    for p in planes(&rows) {
        let r = of_plane(&rows, p);
        // The non-linear listed pairs plus a few linear ones fit under the cap.
        let mut pairs: Vec<FormatModifier> = r
            .iter()
            .filter(|x| x.listed && x.modifier != LINEAR)
            .map(Row::pair)
            .collect();
        pairs.extend(
            r.iter()
                .filter(|x| x.listed && x.modifier == LINEAR)
                .take(8)
                .map(Row::pair),
        );
        assert!(pairs.len() <= MAX_FORMATS);
        let kept = after(DriverProfile::Vc4Hvs5, &pairs);
        assert_eq!(kept, pairs, "plane {p}: HVS5 keeps the KMS list");
    }
}

#[test]
fn hvs6_kernel_refuses_t_tiled_and_sand64_at_test_only() {
    let rows = parse(HVS6);
    for p in planes(&rows) {
        let r = of_plane(&rows, p);
        // Listed and past ADDFB2, but TEST_ONLY says EINVAL.
        assert_eq!(
            count(&r, T_TILED, |x| x.listed
                && x.addfb == "ok"
                && x.test_only == "EINVAL"),
            8
        );
        assert_eq!(
            count(&r, SAND64, |x| x.listed
                && x.addfb == "ok"
                && x.test_only == "EINVAL"),
            2
        );
        assert_eq!(
            count(&r, T_TILED, Row::accepted) + count(&r, SAND64, Row::accepted),
            0
        );
        // SAND128 and SAND256 and linear are accepted.
        assert_eq!(count(&r, SAND128, |x| x.listed && x.accepted()), 2);
        assert_eq!(count(&r, SAND256, |x| x.listed && x.accepted()), 2);
        assert_eq!(count(&r, LINEAR, |x| x.listed && x.accepted()), 39);
    }
}

#[test]
fn hvs6_profile_removes_exactly_the_pairs_the_kernel_refused() {
    let rows = parse(HVS6);
    for p in planes(&rows) {
        let r = of_plane(&rows, p);
        let mut pairs: Vec<FormatModifier> = r
            .iter()
            .filter(|x| x.listed && x.modifier != LINEAR)
            .map(Row::pair)
            .collect();
        pairs.extend(
            r.iter()
                .filter(|x| x.listed && x.modifier == LINEAR)
                .take(8)
                .map(Row::pair),
        );
        assert!(pairs.len() <= MAX_FORMATS);
        let kept = after(DriverProfile::Vc4Hvs6, &pairs);
        // Every accepted pair survives; no refused pair survives.
        for x in r.iter().filter(|x| x.listed) {
            if x.accepted() && pairs.contains(&x.pair()) {
                assert!(
                    kept.contains(&x.pair()),
                    "plane {p} {} {:#x}",
                    x.format,
                    x.modifier
                );
            }
            if x.addfb == "ok" && x.test_only == "EINVAL" {
                assert!(
                    !kept.contains(&x.pair()),
                    "plane {p} {} {:#x}",
                    x.format,
                    x.modifier
                );
            }
        }
        let by_mod: BTreeMap<u64, usize> = kept.iter().fold(BTreeMap::new(), |mut m, f| {
            *m.entry(f.modifier.0).or_default() += 1;
            m
        });
        assert_eq!(by_mod.get(&T_TILED), None);
        assert_eq!(by_mod.get(&SAND64), None);
        // Three listed (NV12, NV21, P030); P030 has no ADDFB2 support in the tool.
        assert_eq!(by_mod.get(&SAND128), Some(&3));
        assert_eq!(by_mod.get(&SAND256), Some(&2));
    }
}
