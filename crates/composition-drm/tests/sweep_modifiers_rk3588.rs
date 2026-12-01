//! The recorded NanoPC-T6 (RK3588, VOP2) `kms_sweep modifiers` run against the
//! modifier claims of `DriverProfile::Rk3588Vop2`.
//!
//! Recording (observed 2026-11-27, kernel 6.18.55-current-rockchip64):
//! `tests/data/rk3588/sweep-modifiers-2026-11-27.txt`. Every `MODIFIER` line
//! is one (plane, format, modifier) pair with `listed=` (in IN_FORMATS),
//! `addfb=` and `test_only=`.
//!
//! The profile does not edit formats or modifiers: it keeps what KMS listed
//! (cut to `MAX_FORMATS` by the backend). So its claim for a plane is "the
//! listed pairs, first `MAX_FORMATS` of them". The checks:
//! - every claimed pair that reached `TEST_ONLY` was accepted;
//! - no pair the recording refused (`test_only=EINVAL`, or ADDFB2 failure of
//!   an unlisted pair) is claimed;
//! - AFBC is claimed on Cluster planes only, linear on Esmart planes only
//!   (the class rule of the profile), as recorded;
//! - the profile leaves the claimed pairs unchanged.
//!
//! Pairs listed but with `addfb=unsupported-format` (YU08, YU10: the sweep
//! cannot lay them out) never reached the kernel; they are neither accepted
//! nor refused and are skipped.

use composition_core::{
    BlendMode, Capabilities, FormatModifier, Modifier, OutputCaps, OutputId, PixelFormat,
    PlaneCaps, PlaneId, PlaneKind, Size, Zpos,
};
use composition_drm::DriverProfile;

const SWEEP: &str = include_str!("data/rk3588/sweep-modifiers-2026-11-27.txt");

#[derive(Clone, Debug)]
struct Line {
    plane: u32,
    format: [u8; 4],
    modifier: u64,
    listed: bool,
    addfb: String,
    test_only: String,
}

impl Line {
    fn accepted(&self) -> bool {
        self.addfb == "ok" && self.test_only == "ok"
    }
    fn reached(&self) -> bool {
        self.addfb != "unsupported-format"
    }
    fn refused(&self) -> bool {
        self.reached() && !self.accepted()
    }
}

fn lines() -> Vec<Line> {
    SWEEP
        .lines()
        .filter_map(|l| l.strip_prefix("MODIFIER "))
        .map(|rest| {
            let f: Vec<(&str, &str)> = rest.split(' ').filter_map(|w| w.split_once('=')).collect();
            let get = |k: &str| f.iter().find(|(n, _)| *n == k).expect(k).1;
            // `test_only=not reached` has a space; re-read it from the tail.
            let test_only = rest.split("test_only=").nth(1).expect("test_only").trim();
            let mut format = [0u8; 4];
            format.copy_from_slice(get("format").as_bytes());
            Line {
                plane: get("plane").parse().unwrap(),
                format,
                modifier: u64::from_str_radix(get("modifier").trim_start_matches("0x"), 16)
                    .unwrap(),
                listed: get("listed") == "yes",
                addfb: get("addfb").to_string(),
                test_only: test_only.to_string(),
            }
        })
        .collect()
}

/// `PLANE id N Kind possible_on_crtc B ...` -> (id, Primary?, on the CRTC).
fn planes() -> Vec<(u32, PlaneKind, bool)> {
    SWEEP
        .lines()
        .filter_map(|l| l.strip_prefix("PLANE id "))
        .map(|rest| {
            let w: Vec<&str> = rest.split(' ').collect();
            let kind = if w[1] == "Primary" {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            };
            (w[0].parse().unwrap(), kind, w[3] == "true")
        })
        .collect()
}

fn is_afbc(modifier: u64) -> bool {
    modifier >> 56 == 0x08
}

/// Capabilities built from the listed pairs of the recording, profile applied.
fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let all = lines();
    for (id, kind, on_crtc) in planes() {
        // Plane 39 cannot reach the swept CRTC and has no MODIFIER lines.
        if !all.iter().any(|l| l.plane == id) {
            continue;
        }
        let mut plane = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: u32::from(on_crtc),
            plane_alpha: true,
            blend_modes: BlendMode::Opaque.mask(),
            zpos: Zpos::Range { min: 0, max: 7 },
            ..PlaneCaps::default()
        };
        for l in all.iter().filter(|l| l.plane == id && l.listed) {
            // Beyond MAX_FORMATS the backend drops pairs.
            let _ = plane.formats.push(FormatModifier {
                format: PixelFormat::fourcc(&l.format),
                modifier: Modifier(l.modifier),
            });
        }
        caps.planes.push(plane).unwrap();
    }
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    caps
}

fn recorded(plane: u32, fm: &FormatModifier) -> Option<Line> {
    lines().into_iter().find(|l| {
        l.plane == plane
            && l.modifier == fm.modifier.0
            && PixelFormat::fourcc(&l.format) == fm.format
    })
}

#[test]
fn recording_covers_eight_planes_seven_swept() {
    assert_eq!(planes().len(), 8);
    assert_eq!(caps().planes.len(), 7);
    assert!(!lines().is_empty());
}

#[test]
fn every_claimed_pair_was_accepted() {
    let caps = caps();
    let mut checked = 0;
    for plane in caps.planes.iter() {
        assert!(!plane.formats.is_empty(), "plane {}", plane.id.0);
        for fm in plane.formats.iter() {
            let l = recorded(plane.id.0, fm)
                .unwrap_or_else(|| panic!("plane {}: claimed pair not recorded", plane.id.0));
            assert!(l.listed);
            if l.reached() {
                assert!(l.accepted(), "plane {} refused: {l:?}", plane.id.0);
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
}

#[test]
fn nothing_the_recording_refused_is_claimed() {
    let caps = caps();
    for plane in caps.planes.iter() {
        for fm in plane.formats.iter() {
            let l = recorded(plane.id.0, fm).unwrap();
            assert!(!l.refused(), "plane {}: {l:?}", plane.id.0);
        }
    }
    // Unlisted refusals exist in the recording (AFBC on Esmart, SAND128,
    // linear XR30/XB30 on Cluster) and none of them is claimed.
    let refused_unlisted = lines()
        .into_iter()
        .filter(|l| !l.listed && l.refused())
        .count();
    assert!(refused_unlisted > 0);
    for l in lines().into_iter().filter(|l| !l.listed && l.refused()) {
        let plane = caps.planes.iter().find(|p| p.id.0 == l.plane).unwrap();
        assert!(
            !plane
                .formats
                .iter()
                .any(|f| f.modifier.0 == l.modifier && f.format == PixelFormat::fourcc(&l.format)),
            "refused pair claimed: {l:?}"
        );
    }
}

#[test]
fn afbc_only_on_cluster_linear_only_on_esmart() {
    let caps = caps();
    for plane in caps.planes.iter() {
        let afbc = plane.formats.iter().any(|f| is_afbc(f.modifier.0));
        let linear = plane.formats.iter().any(|f| f.modifier == Modifier::LINEAR);
        // Window class by the profile's rule: an AFBC modifier means Cluster.
        assert_ne!(afbc, linear, "plane {} mixes classes", plane.id.0);
        let esmart = plane.id.0 >= 57;
        assert_eq!(linear, esmart, "plane {}", plane.id.0);
    }
    // The recording refused AFBC on every Esmart plane at TEST_ONLY.
    for l in lines()
        .into_iter()
        .filter(|l| l.plane >= 57 && is_afbc(l.modifier))
    {
        assert!(!l.accepted(), "{l:?}");
    }
}

#[test]
fn profile_keeps_the_listed_pairs_unchanged() {
    let mut before = caps();
    let snapshot: Vec<Vec<FormatModifier>> = before
        .planes
        .iter()
        .map(|p| p.formats.iter().copied().collect())
        .collect();
    DriverProfile::Rk3588Vop2.apply(&mut before);
    let after: Vec<Vec<FormatModifier>> = before
        .planes
        .iter()
        .map(|p| p.formats.iter().copied().collect())
        .collect();
    assert_eq!(snapshot, after);
}
