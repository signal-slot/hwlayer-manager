//! Recorded NanoPC-T6 `scale_probe` runs (observed 2026-11-27, kernel
//! 6.18.55-current-rockchip64) against `DriverProfile::Rk3588Vop2`'s
//! `ScaleLimits` and `max_source`, per window class.
//!
//! Files (under `tests/data/rk3588/`): `scale-probe-2026-11-27.txt` (dst
//! 960x540, all probed planes), `scale-probe-classes-2026-11-27.txt` (four
//! runs: plane 33 and 57 at 960x540, then at 1920x1080) and
//! `scale-probe-modesize-2026-11-27.txt` (dst 1920x1080). Line format:
//! `SCALE plane=<id> axis=<h|v|both> src=<w>x<h> dst=<w>x<h> factor=<f>
//! test_only=<accepted|rejected> errno=<n>`. `factor` is dst/src on the
//! probed axis: above 1 is an upscale ratio, below 1 a downscale (source is
//! 1/factor times the destination).
//!
//! Window class: Cluster = plane ids 33/39/45/51, Esmart = 57/63/69/75
//! (`topology-2026-11-28.md`). The profile is reached through public API only:
//! a plane with an AFBC pair is Cluster, a linear-only plane is Esmart (as in
//! `scale_rk3588.rs`).
//!
//! Every recorded verdict is checked against the profile: accepted means the
//! ratio is within the limit and the source fits `max_source`; rejected means
//! the ratio is beyond the limit. The recordings tried downscale only down to
//! 1/2 and never saw a downscale refusal, so the profile's 8x downscale is
//! consistent with them but not measured (see the last test).

use composition_core::{
    Capabilities, FormatModifier, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, ScaleLimits, Size, Zpos,
};
use composition_drm::DriverProfile;

const AFBC: Modifier = Modifier(0x0800_0000_0000_0001);

const FILES: [(&str, &str); 3] = [
    (
        "scale-probe-2026-11-27.txt",
        include_str!("data/rk3588/scale-probe-2026-11-27.txt"),
    ),
    (
        "scale-probe-classes-2026-11-27.txt",
        include_str!("data/rk3588/scale-probe-classes-2026-11-27.txt"),
    ),
    (
        "scale-probe-modesize-2026-11-27.txt",
        include_str!("data/rk3588/scale-probe-modesize-2026-11-27.txt"),
    ),
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Class {
    Cluster,
    Esmart,
}

fn class_of(plane: u32) -> Class {
    match plane {
        33 | 39 | 45 | 51 => Class::Cluster,
        57 | 63 | 69 | 75 => Class::Esmart,
        other => panic!("plane {other} is not in the recorded topology"),
    }
}

struct Scale {
    file: &'static str,
    plane: u32,
    src: (f64, f64),
    factor: f64,
    accepted: bool,
    errno: i32,
}

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
        .unwrap_or_else(|| panic!("no {key} in {line}"))
}

fn parse_all() -> Vec<Scale> {
    let mut out = Vec::new();
    for (file, text) in FILES {
        for line in text.lines().filter(|l| l.starts_with("SCALE ")) {
            let (w, h) = field(line, "src").split_once('x').unwrap();
            out.push(Scale {
                file,
                plane: field(line, "plane").parse().unwrap(),
                src: (w.parse().unwrap(), h.parse().unwrap()),
                factor: field(line, "factor").parse().unwrap(),
                accepted: match field(line, "test_only") {
                    "accepted" => true,
                    "rejected" => false,
                    other => panic!("unknown verdict {other}"),
                },
                errno: field(line, "errno").parse().unwrap(),
            });
        }
    }
    out
}

fn profiled() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, modifier) in [(33, AFBC), (57, Modifier::LINEAR)] {
        let mut plane = PlaneCaps {
            id: PlaneId(id),
            kind: PlaneKind::Overlay,
            outputs: 1,
            zpos: Zpos::Range { min: 0, max: 7 },
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier {
                format: PixelFormat::XRGB8888,
                modifier,
            })
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
    DriverProfile::Rk3588Vop2.apply(&mut caps);
    caps
}

fn plane_for(class: Class) -> PlaneCaps {
    let i = match class {
        Class::Cluster => 0,
        Class::Esmart => 1,
    };
    profiled().planes.as_slice()[i]
}

fn limits(class: Class) -> ScaleLimits {
    plane_for(class).scaling.expect("profile sets scaling")
}

/// Ratios in 16.16 fixed point, rounded to the 4 decimals the log prints.
fn fixed(r: f64) -> i64 {
    (r * 65536.0).round() as i64
}

#[test]
fn fixtures_have_the_expected_shape() {
    let all = parse_all();
    // 462 + 264 + 462 lines, as counted in the files.
    assert_eq!(all.len(), 462 + 264 + 462);
    assert!(all.iter().any(|s| !s.accepted));
    assert!(all.iter().all(|s| s.accepted == (s.errno == 0)));
    // Plane 39 cannot reach the probed CRTC: never probed.
    assert!(all.iter().all(|s| s.plane != 39));
    for class in [Class::Cluster, Class::Esmart] {
        assert!(all.iter().any(|s| class_of(s.plane) == class));
    }
    assert!(all.iter().any(|s| s.file.contains("classes")));
}

/// Upscale: accepted exactly up to the profile's `max_upscale`, refused above
/// it, on every probed axis of every probed plane of both classes.
#[test]
fn upscale_verdicts_match_profile() {
    for s in parse_all().iter().filter(|s| s.factor >= 1.0) {
        let class = class_of(s.plane);
        let within = fixed(s.factor) <= i64::from(limits(class).max_upscale);
        assert_eq!(
            s.accepted, within,
            "{} plane {} ({class:?}) factor {}",
            s.file, s.plane, s.factor
        );
    }
}

/// Downscale: everything recorded (down to 1/2) is accepted and inside the
/// profile's `max_downscale`.
#[test]
fn downscale_accepted_within_profile() {
    let down: Vec<_> = parse_all().into_iter().filter(|s| s.factor < 1.0).collect();
    assert!(!down.is_empty());
    for s in down {
        let class = class_of(s.plane);
        assert!(
            s.accepted,
            "{} plane {} factor {}",
            s.file, s.plane, s.factor
        );
        assert!(
            fixed(1.0 / s.factor) <= i64::from(limits(class).max_downscale),
            "{} plane {} factor {}",
            s.file,
            s.plane,
            s.factor
        );
    }
}

/// Every accepted source fits the profile's `max_source` of its class.
#[test]
fn accepted_sources_fit_max_source() {
    for s in parse_all().iter().filter(|s| s.accepted) {
        let max = plane_for(class_of(s.plane))
            .max_source
            .expect("profile sets max_source");
        assert!(
            s.src.0 <= f64::from(max.width) && s.src.1 <= f64::from(max.height),
            "{} plane {} src {:?}",
            s.file,
            s.plane,
            s.src
        );
    }
}

/// The recordings measured the same threshold for both classes, so the
/// profile must give both the same limits.
#[test]
fn classes_share_measured_limits() {
    let (c, e) = (limits(Class::Cluster), limits(Class::Esmart));
    assert_eq!(c.max_upscale, e.max_upscale);
    assert_eq!(c.max_downscale, e.max_downscale);
    // The measured upscale edge: 8.0 accepted, 8.0039 refused (errno 34).
    assert_eq!(c.max_upscale, 8 << 16);
}

/// The recordings never refused a downscale (only 1/2 and milder were
/// tried), so the profile's 8x downscale limit is not measured. Ignored until
/// a ladder past 1/2 is recorded.
#[test]
#[ignore = "no downscale refusal recorded: only ratios down to 1/2 were tried, so the profile's 8x downscale limit is unmeasured"]
fn downscale_limit_is_measured() {
    let refused = parse_all().iter().any(|s| s.factor < 1.0 && !s.accepted);
    assert!(refused);
}
