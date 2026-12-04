#![forbid(unsafe_code)]
//! Pins what `DriverProfile::Stm32Ltdc` claims about zpos on the three planes
//! of the STM32MP257F-DK (34 primary, 42 and 49 overlays): the range, whether
//! it is mutable, and the default order. Public API only.
//!
//! Every claim below carries one of two tags:
//!
//! - **read from source**: what `crates/composition-drm/src/profile.rs` does
//!   (the `Stm32Ltdc` arm of `DriverProfile::apply` and its doc comment) and
//!   what `crates/composition-core/src/planner.rs` does with a zpos range.
//!   The profile code never touches `zpos`; the planner picks the lowest
//!   position above the layer below (`descend`, "lowest position above
//!   everything already placed").
//! - **profile claim, not measured**: that the input range 0..=2 is mutable
//!   and that the order 34 < 42 < 49 is the stacking order on screen. The
//!   range and the defaults 0, 1, 2 were *reported by KMS* on 2026-11-27
//!   (`docs/platform-capabilities.md` (STM32MP257 section), row "zpos"), but plan 464's session C
//!   swapped zpos (`--swap-z`) without any picture
//!   (`docs/stm32mp257-ltdc-session-c-2026-11-28.md`, "not run"). No test
//!   here is evidence that crossed zpos values stack as claimed on the
//!   hardware.

use composition_core::planner::plan;
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    Size, Transform, Zpos,
};
use composition_drm::DriverProfile;

const PLANES: [u32; 3] = [34, 42, 49];

fn board(zpos: Zpos) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OutputId(0),
            size: Size::new(1920, 1080),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (index, kind) in [PlaneKind::Primary, PlaneKind::Overlay, PlaneKind::Overlay]
        .into_iter()
        .enumerate()
    {
        let mut plane = PlaneCaps {
            id: PlaneId(PLANES[index]),
            kind,
            outputs: 1,
            plane_alpha: true,
            blend_modes: BlendMode::Premultiplied.mask(),
            transforms: Transform::Normal.mask(),
            zpos,
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn profiled(zpos: Zpos) -> Capabilities {
    let mut caps = board(zpos);
    DriverProfile::Stm32Ltdc.apply(&mut caps);
    caps
}

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, _buffer: BufferId) -> Option<BufferInfo> {
        Some(BufferInfo {
            size: Size::new(1920, 1080),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

const FULL: Rect = Rect::new(0, 0, 1920, 1080);

/// Plans `count` full-screen layers with z_order 0..count and returns
/// (layer, plane id, zpos) bottom to top.
fn assign(caps: &Capabilities, count: u32) -> Result<Vec<(usize, u32, i32)>, PlanError> {
    let layers: Vec<Layer> = (0..count)
        .map(|n| Layer::new(BufferId(n + 1), FULL, FULL, n as i32))
        .collect();
    let frame = Frame {
        output: OutputId(0),
        layers: &layers,
    };
    plan(&frame, caps, &Buffers).map(|p| {
        p.assignments()
            .iter()
            .map(|a| (a.layer, a.plane.0, a.zpos))
            .collect()
    })
}

/// Read from source (`profile.rs`, `Stm32Ltdc` arm): the profile sets scaling
/// and blend modes only and never writes `zpos`. The range 0..=2 itself is
/// what KMS reported on 2026-11-27 (`docs/platform-capabilities.md` (STM32MP257 section)); that is
/// the input here, not a result.
#[test]
fn profile_keeps_the_zpos_range_on_all_three_planes() {
    let caps = profiled(Zpos::Range { min: 0, max: 2 });
    let ids: Vec<u32> = caps.planes.as_slice().iter().map(|p| p.id.0).collect();
    assert_eq!(ids, PLANES);
    for plane in caps.planes.as_slice() {
        assert_eq!(plane.zpos, Zpos::Range { min: 0, max: 2 }, "{:?}", plane.id);
    }
}

/// Read from source (`profile.rs`): the profile does not decide whether zpos
/// is mutable. A fixed value, or another range, passes through unchanged, so
/// the "mutable 0..=2" claim lives only in the discovered caps. Profile claim,
/// not measured: that the hardware honours crossed zpos writes (session C
/// had no picture).
#[test]
fn profile_passes_any_zpos_through_unchanged() {
    for zpos in [
        Zpos::Fixed(0),
        Zpos::Fixed(1),
        Zpos::Range { min: 0, max: 1 },
        Zpos::Range { min: 1, max: 3 },
    ] {
        let caps = profiled(zpos);
        for plane in caps.planes.as_slice() {
            assert_eq!(plane.zpos, zpos, "{:?}", plane.id);
        }
    }
}

/// Read from source (`profile.rs`): applying the profile a second time
/// leaves zpos alone.
#[test]
fn applying_twice_leaves_zpos_alone() {
    let once = profiled(Zpos::Range { min: 0, max: 2 });
    let mut twice = once;
    DriverProfile::Stm32Ltdc.apply(&mut twice);
    assert_eq!(once, twice);
}

/// Default order, read from source (`planner.rs`, `descend`): with mutable
/// 0..=2 on every plane, one layer goes to the first plane in plane order
/// (34) at the lowest position (0). Profile claim, not measured: that plane
/// 34 at zpos 0 is the bottom of the screen (KMS defaults 0, 1, 2 for 34, 42,
/// 49 are observed 2026-11-27; the stacking itself is not).
#[test]
fn one_layer_takes_plane_34_at_zpos_0() {
    let caps = profiled(Zpos::Range { min: 0, max: 2 });
    assert_eq!(assign(&caps, 1).unwrap(), vec![(0, 34, 0)]);
}

/// Default order, read from source (`planner.rs`): layers bottom to top take
/// planes in plane order 34, 42, 49 with zpos 0, 1, 2, which equals the KMS
/// defaults (`docs/platform-capabilities.md` (STM32MP257 section), observed). Profile claim, not
/// measured: that the on-screen stack matches (no picture,
/// `docs/stm32mp257-ltdc-session-c-2026-11-28.md`).
#[test]
fn three_layers_get_zpos_0_1_2_on_planes_34_42_49() {
    let caps = profiled(Zpos::Range { min: 0, max: 2 });
    assert_eq!(
        assign(&caps, 3).unwrap(),
        vec![(0, 34, 0), (1, 42, 1), (2, 49, 2)]
    );
}

/// Read from source (`planner.rs`): the range and the plane count are hard
/// bounds. A fourth layer has neither a plane nor a position, so the frame is
/// refused. Profile claim, not measured: that the board has no further plane
/// or position.
#[test]
fn four_layers_do_not_fit_zpos_0_to_2() {
    let caps = profiled(Zpos::Range { min: 0, max: 2 });
    assert!(assign(&caps, 4).is_err());
}

/// Read from source (`planner.rs`): the planner follows the claimed range. If
/// the range were only 0..=1 on every plane, the third layer would not fit
/// although three planes exist, so the zpos range, not only the plane count,
/// limits the stack.
#[test]
fn a_narrower_range_limits_the_stack() {
    let caps = profiled(Zpos::Range { min: 0, max: 1 });
    assert_eq!(assign(&caps, 2).unwrap(), vec![(0, 34, 0), (1, 42, 1)]);
    assert!(assign(&caps, 3).is_err());
}

/// Read from source (`planner.rs`): if zpos were fixed and equal on all
/// planes (it is not: KMS reported it mutable), only one layer could be
/// stacked. Contrast case for the mutable claim.
#[test]
fn fixed_equal_zpos_allows_one_layer_only() {
    let caps = profiled(Zpos::Fixed(0));
    assert_eq!(assign(&caps, 1).unwrap(), vec![(0, 34, 0)]);
    assert!(assign(&caps, 2).is_err());
}
