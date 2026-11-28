#![forbid(unsafe_code)]
//! The RK3588 (NanoPC-T6, VOP2) zpos session of 2026-11-28 against the
//! `Rk3588Vop2` profile's zpos claims.
//!
//! Data file `tests/data/rk3588/zpos-probe-2026-11-28.txt`: the `zpos_probe`
//! example's output, copied verbatim from the session record (observed
//! 2026-11-28 12:30Z, kernel 6.18.55-current-rockchip64), every request
//! `TEST_ONLY | ALLOW_MODESET`, nothing committed. It holds one `CRTC` line,
//! eight `PLANE` lines (`zpos 0..7` on each) and two `ZPOS case=` lines:
//! `distinct` (planes 33,45 zpos 0,1) and `equal` (zpos 0,0), both `ok`. No
//! `cross_equal` line was printed: only one display was connected.
//!
//! The tests assert what was observed and that the profile agrees: the
//! profile leaves the KMS-reported zpos range alone and sets no zpos claim,
//! so equal zpos is left to the kernel's `TEST_ONLY`, as the session found it.
//! What the hardware does on equal zpos, and whether zpos is global or per
//! CRTC, was not measured; nothing here claims either.

use composition_core::{
    BlendMode, Capabilities, FormatModifier, Modifier, OutputCaps, OutputId, PixelFormat,
    PlaneCaps, PlaneId, PlaneKind, Size, Zpos,
};
use composition_drm::DriverProfile;

const LOG: &str = include_str!("data/rk3588/zpos-probe-2026-11-28.txt");

#[derive(Debug, PartialEq)]
struct PlaneLine {
    id: u32,
    kind: String,
    crtcs: String,
    zpos: (i32, i32),
}

#[derive(Debug, PartialEq)]
struct ZposCase {
    name: String,
    planes: Vec<u32>,
    zpos: Vec<i32>,
    result: String,
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(key)?.strip_prefix('='))
}

fn list<T: std::str::FromStr>(s: &str) -> Vec<T> {
    s.split(',').map(|v| v.parse().ok().unwrap()).collect()
}

fn planes() -> Vec<PlaneLine> {
    LOG.lines()
        .filter_map(|l| {
            let w: Vec<&str> = l.strip_prefix("PLANE id ")?.split_whitespace().collect();
            // <id> <kind> crtcs <mask> zpos <a>..<b>
            let (a, b) = w[5].split_once("..")?;
            Some(PlaneLine {
                id: w[0].parse().ok()?,
                kind: w[1].to_string(),
                crtcs: w[3].to_string(),
                zpos: (a.parse().ok()?, b.parse().ok()?),
            })
        })
        .collect()
}

fn cases() -> Vec<ZposCase> {
    LOG.lines()
        .filter(|l| l.starts_with("ZPOS "))
        .map(|l| ZposCase {
            name: field(l, "case").unwrap().to_string(),
            planes: list(field(l, "planes").unwrap()),
            zpos: list(field(l, "zpos").unwrap()),
            result: field(l, "result").unwrap().to_string(),
        })
        .collect()
}

#[test]
fn log_has_one_crtc_and_eight_planes() {
    assert_eq!(LOG.lines().filter(|l| l.starts_with("CRTC ")).count(), 1);
    let p = planes();
    assert_eq!(p.len(), 8);
    assert!(p.iter().all(|p| p.zpos == (0, 7)));
    // Plane 39 cannot reach the one CRTC; the rest can.
    assert_eq!(p.iter().filter(|p| p.crtcs == "none").count(), 1);
    assert_eq!(p.iter().find(|p| p.crtcs == "none").unwrap().id, 39);
    assert_eq!(p.iter().filter(|p| p.kind == "Primary").count(), 2);
}

#[test]
fn distinct_and_equal_zpos_on_one_crtc_were_accepted() {
    let c = cases();
    let distinct = c.iter().find(|c| c.name == "distinct").unwrap();
    assert_eq!(distinct.planes, [33, 45]);
    assert_eq!(distinct.zpos, [0, 1]);
    assert_eq!(distinct.result, "ok");
    let equal = c.iter().find(|c| c.name == "equal").unwrap();
    assert_eq!(equal.planes, [33, 45]);
    assert_eq!(equal.zpos, [0, 0]);
    assert_eq!(equal.result, "ok");
}

#[test]
fn cross_crtc_case_was_not_run() {
    assert!(cases().iter().all(|c| c.name != "cross_equal"));
    assert_eq!(cases().len(), 2);
    assert!(LOG.contains("VERDICT zpos_probe: DONE"));
}

/// Caps shaped like the log: eight planes, KMS zpos range as printed.
fn log_caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes() {
        let mut pc = PlaneCaps {
            id: PlaneId(p.id),
            kind: if p.kind == "Primary" {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: if p.crtcs == "none" { 0 } else { 1 },
            plane_alpha: true,
            blend_modes: BlendMode::Opaque.mask(),
            zpos: Zpos::Range {
                min: p.zpos.0,
                max: p.zpos.1,
            },
            ..PlaneCaps::default()
        };
        pc.formats
            .push(FormatModifier {
                format: PixelFormat::XRGB8888,
                modifier: Modifier::LINEAR,
            })
            .unwrap();
        caps.planes.push(pc).unwrap();
    }
    caps
}

#[test]
fn profile_keeps_the_observed_zpos_range_on_every_plane() {
    let mut caps = log_caps();
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    assert_eq!(caps.planes.len(), 8);
    for p in caps.planes.as_slice() {
        assert_eq!(p.zpos, Zpos::Range { min: 0, max: 7 }, "plane {:?}", p.id);
    }
}

#[test]
fn profile_adds_no_zpos_claim_beyond_what_was_observed() {
    // Applying twice leaves zpos alone, and the profile does not narrow the
    // range to make equal values unreachable: the kernel accepted them.
    let mut once = log_caps();
    DriverProfile::Rk3588Vop2.apply(&mut once);
    let mut twice = once;
    DriverProfile::Rk3588Vop2.apply(&mut twice);
    for (a, b) in once.planes.as_slice().iter().zip(twice.planes.as_slice()) {
        assert_eq!(a.zpos, b.zpos);
    }
}
