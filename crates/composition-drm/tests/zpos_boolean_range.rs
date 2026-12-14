#![forbid(unsafe_code)]
//! `classify_zpos`: a mutable `ValueType::Boolean` zpos is the range 0..=1.
//!
//! The `drm` crate (0.15) types a range property with min 0 and max 1 as
//! `ValueType::Boolean`. tidss on the Verdin AM62P has two planes (31
//! primary, 41 overlay) with a mutable zpos range 0..1; the raw dump printed
//! `zpos: mutable boolean value 0` (plane 31) and `value 1` (plane 41),
//! observed 2026-12-14 (`tests/data/am62p-verdin/probe-raw-2026-12-14.dump`,
//! probe text in `probe-2026-12-14.txt`). Before the fix both planes read as
//! fixed 0 and 1, so core never wrote zpos and refused crossed orders.
//!
//! No board is used. The raw value written for a Boolean property is the
//! same u64 (0 or 1) as `Value::UnsignedRange(z)` carries.
//!
//! The request itself is built inside `DrmBackend` (needs a device; covered
//! by `scripts/vkms-vm-test.sh`). Here "the request writes zpos" is pinned
//! as: the helper reports the property writable, and the plan assigns a zpos
//! to both planes.

mod common;

use common::recorded::load;
use composition_core::planner::plan;
use composition_core::{
    BufferId, BufferInfo, BufferLookup, Frame, Layer, Modifier, PixelFormat, PlanError, PlaneId,
    Rect, ScaleLimits, Size, Zpos,
};
use composition_drm::classify_zpos;
use drm::control::property::ValueType;

const AM62P_PROBE: &str = include_str!("data/am62p-verdin/probe-2026-12-14.txt");
const AM62P_RAW: &str = include_str!("data/am62p-verdin/probe-raw-2026-12-14.dump");
const RAW: [(&str, &str); 4] = [
    (
        "rk3588",
        include_str!("data/rk3588/probe-raw-2026-11-27.txt"),
    ),
    (
        "imx8mp",
        include_str!("data/imx8mp-x2/probe-raw-2026-11-28.txt"),
    ),
    (
        "bcm2711",
        include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
    ),
    (
        "bcm2712",
        include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
    ),
];

/// The classification before the fix, kept here as the reference.
fn before(value_type: &ValueType, mutable: bool, value: u64) -> (Zpos, bool) {
    match value_type {
        ValueType::UnsignedRange(min, max) if mutable => (
            Zpos::Range {
                min: *min as i32,
                max: *max as i32,
            },
            true,
        ),
        _ => (Zpos::Fixed(value as i32), false),
    }
}

/// `(mutable, type, value)` of every `zpos:` line of a raw dump.
fn zpos_lines(text: &str) -> Vec<(bool, ValueType, u64)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("zpos: ") else {
            continue;
        };
        let (mutability, rest) = rest.split_once(' ').unwrap();
        let (kind, value) = rest.rsplit_once(" value ").unwrap();
        let value_type = if kind == "boolean" {
            ValueType::Boolean
        } else {
            let range = kind.strip_prefix("range ").unwrap();
            let (min, max) = range.split_once("..=").unwrap();
            ValueType::UnsignedRange(min.parse().unwrap(), max.parse().unwrap())
        };
        out.push((mutability == "mutable", value_type, value.parse().unwrap()));
    }
    out
}

#[test]
fn tidss_raw_planes_are_mutable_booleans_with_values_0_and_1() {
    let lines = zpos_lines(AM62P_RAW);
    assert_eq!(
        lines,
        vec![(true, ValueType::Boolean, 0), (true, ValueType::Boolean, 1)]
    );
}

#[test]
fn tidss_planes_31_and_41_become_a_writable_range_0_1() {
    for (mutable, value_type, value) in zpos_lines(AM62P_RAW) {
        assert_eq!(
            classify_zpos(&value_type, mutable, value),
            (Zpos::Range { min: 0, max: 1 }, true)
        );
        // Before the fix: fixed at the current value, not writable.
        assert_eq!(
            before(&value_type, mutable, value),
            (Zpos::Fixed(value as i32), false)
        );
    }
}

#[test]
fn immutable_boolean_stays_fixed() {
    for value in [0, 1] {
        assert_eq!(
            classify_zpos(&ValueType::Boolean, false, value),
            (Zpos::Fixed(value as i32), false)
        );
    }
}

#[test]
fn other_types_stay_as_before() {
    let types = [
        ValueType::Unknown,
        ValueType::Bitmask,
        ValueType::Blob,
        ValueType::SignedRange(0, 1),
        ValueType::UnsignedRange(0, 0),
        ValueType::UnsignedRange(0, 7),
        ValueType::UnsignedRange(1, 17),
    ];
    for t in &types {
        for mutable in [false, true] {
            assert_eq!(
                classify_zpos(t, mutable, 3),
                before(t, mutable, 3),
                "{t:?} mutable={mutable}"
            );
        }
    }
    assert_eq!(
        classify_zpos(&ValueType::UnsignedRange(0, 7), true, 3),
        (Zpos::Range { min: 0, max: 7 }, true)
    );
    assert_eq!(
        classify_zpos(&ValueType::UnsignedRange(0, 1), false, 1),
        (Zpos::Fixed(1), false)
    );
}

#[test]
fn recorded_rk3588_imx8mp_and_bcm_zpos_are_unchanged() {
    let mut seen = [0usize; 4];
    for (i, (name, text)) in RAW.iter().enumerate() {
        for (mutable, value_type, value) in zpos_lines(text) {
            assert_ne!(value_type, ValueType::Boolean, "{name}");
            assert_eq!(
                classify_zpos(&value_type, mutable, value),
                before(&value_type, mutable, value),
                "{name}"
            );
            seen[i] += 1;
        }
    }
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
    let rk = zpos_lines(RAW[0].1);
    assert!(rk
        .iter()
        .all(|(m, t, v)| classify_zpos(t, *m, *v) == (Zpos::Range { min: 0, max: 7 }, true)));
    let imx = zpos_lines(RAW[1].1);
    assert!(imx
        .iter()
        .all(|(m, t, v)| classify_zpos(t, *m, *v) == (Zpos::Fixed(0), false)));
}

// ---- planning on the recorded tidss topology ----

const BOTTOM: BufferId = BufferId(1);
const TOP: BufferId = BufferId(2);

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, _buffer: BufferId) -> Option<BufferInfo> {
        Some(BufferInfo {
            size: Size::new(64, 64),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

/// Planes of the recorded probe with the zpos each reading gives. Plane 41
/// alone is given a scaler: the probe records "scaling not claimed" for both,
/// so this is a constructed case that makes only 41 able to take a scaled
/// layer.
fn caps(zpos: [Zpos; 2]) -> composition_core::Capabilities {
    let loaded = load(AM62P_PROBE).unwrap().caps;
    assert_eq!(loaded.planes.len(), 2);
    let mut caps = loaded;
    caps.planes = Default::default();
    for (plane, z) in loaded.planes.iter().zip(zpos) {
        let mut plane = *plane;
        plane.zpos = z;
        if plane.id == PlaneId(41) {
            plane.scaling = Some(ScaleLimits {
                max_upscale: 4 << 16,
                max_downscale: 4 << 16,
            });
        }
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn crossed_frame() -> [Layer; 2] {
    [
        // Scaled 2x: only plane 41 can take it.
        Layer::new(
            BOTTOM,
            Rect::new(0, 0, 64, 64),
            Rect::new(0, 0, 128, 128),
            0,
        ),
        Layer::new(TOP, Rect::new(0, 0, 64, 64), Rect::new(200, 0, 64, 64), 1),
    ]
}

fn place(caps: &composition_core::Capabilities) -> Result<Vec<(u32, i32)>, PlanError> {
    let layers = crossed_frame();
    let frame = Frame {
        output: caps.outputs[0].id,
        layers: &layers,
    };
    plan(&frame, caps, &Buffers).map(|p| {
        let mut v: Vec<_> = p
            .assignments()
            .iter()
            .map(|a| (a.plane.0, a.zpos))
            .collect();
        v.sort();
        v
    })
}

#[test]
fn crossed_order_is_refused_with_fixed_zpos_and_planned_with_the_range() {
    let fixed = caps([Zpos::Fixed(0), Zpos::Fixed(1)]);
    let refused = place(&fixed).unwrap_err();
    assert!(
        !matches!(refused, PlanError::UnknownOutput(_)),
        "refused for the wrong reason: {refused:?}"
    );

    let (z31, w31) = classify_zpos(&ValueType::Boolean, true, 0);
    let (z41, w41) = classify_zpos(&ValueType::Boolean, true, 1);
    assert!(w31 && w41, "both planes get a zpos handle");
    let ranged = caps([z31, z41]);
    // 41 below 31: zpos 0 on plane 41, 1 on plane 31; both planes get a zpos.
    assert_eq!(place(&ranged).unwrap(), vec![(31, 1), (41, 0)]);
}
