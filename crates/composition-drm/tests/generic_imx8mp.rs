//! Baseline: `DriverProfile::Generic` on the recorded Armadillo-X2
//! (i.MX8M Plus, `imx-lcdifv3`), before a dedicated i.MX8M Plus profile.
//!
//! These tests pin what the planner does today with the recorded caps and no
//! profile effect. Fixture: `tests/data/imx8mp-x2/probe-raw-2026-11-28.txt`
//! (observed 2026-11-28). The device has one primary plane per CRTC and no
//! overlay or cursor plane; only plane 35 reaches the active output (CRTC 37,
//! 1920x1080).
//!
//! Gap the dedicated profile closes (observed in the board's TEST_ONLY sweep,
//! `docs/imx8mp-x2-board.md`): the board accepts the primary only full-screen at
//! (0,0). Generic does not know that, so it plans a small or offset layer onto
//! plane 35 as if that were possible. (Scaling is not a gap: the recorded caps
//! carry none, so Generic refuses it, as the board does.) Tests marked
//! "GAP" assert the planner's output, not what the hardware accepts.

mod common;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId, PixelFormat, PlanError,
    Rect, RejectReasons, Size,
};
use composition_drm::DriverProfile;

const PROBE: &str = include_str!("data/imx8mp-x2/probe-raw-2026-11-28.txt");
const OUT: OutputId = OutputId(37);
const PRIMARY: u32 = 35;
const SCREEN: Size = Size::new(1920, 1080);

const RGB: BufferId = BufferId(1);
const SMALL: BufferId = BufferId(2);

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let size = match buffer {
            RGB => SCREEN,
            SMALL => Size::new(64, 64),
            _ => return None,
        };
        Some(BufferInfo {
            size,
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

fn caps() -> Capabilities {
    let mut caps = recorded::load(PROBE).unwrap().caps;
    DriverProfile::Generic.apply(&mut caps);
    caps
}

fn assignments(layers: &[Layer]) -> Result<Vec<(usize, u32, i32)>, PlanError> {
    let frame = Frame {
        output: OUT,
        layers,
    };
    plan(&frame, &caps(), &Buffers).map(|p| {
        p.assignments()
            .iter()
            .map(|a| (a.layer, a.plane.0, a.zpos))
            .collect()
    })
}

fn full_layer(z: i32) -> Layer {
    Layer::new(
        RGB,
        Rect::new(0, 0, 1920, 1080),
        Rect::new(0, 0, 1920, 1080),
        z,
    )
}

fn small_layer(dst: Rect, z: i32) -> Layer {
    Layer::new(SMALL, Rect::new(0, 0, 64, 64), dst, z)
}

#[test]
fn generic_leaves_the_recorded_caps_unchanged() {
    let mut caps = recorded::load(PROBE).unwrap().caps;
    let before = caps;
    DriverProfile::Generic.apply(&mut caps);
    assert_eq!(caps, before);
}

#[test]
fn one_full_screen_layer_goes_to_the_primary() {
    // Matches the board: full-screen at (0,0) on plane 35 is accepted.
    assert_eq!(assignments(&[full_layer(0)]), Ok(vec![(0, PRIMARY, 0)]));
}

#[test]
fn second_layer_has_no_plane() {
    // No overlay plane: the second layer gets no plane, so the caller has to
    // compose it (the fallback itself is outside the planner).
    let result = assignments(&[full_layer(0), full_layer(1)]);
    assert!(
        matches!(result, Err(PlanError::NoPlane { layer: 1, .. })),
        "{result:?}"
    );
}

#[test]
fn small_cursor_like_layer_alone_is_placed_on_the_primary() {
    // GAP: a 64x64 layer at (100,50) goes to the primary. The board accepts
    // the primary only full-screen at (0,0), so TEST_ONLY would refuse this.
    let layer = small_layer(Rect::new(100, 50, 64, 64), 0);
    assert_eq!(assignments(&[layer]), Ok(vec![(0, PRIMARY, 0)]));
}

#[test]
fn small_layer_over_full_screen_layer_has_no_plane() {
    // A cursor-like layer on top of a full-screen one needs a second plane.
    let top = small_layer(Rect::new(10, 10, 64, 64), 1);
    let result = assignments(&[full_layer(0), top]);
    assert!(
        matches!(result, Err(PlanError::NoPlane { layer: 1, .. })),
        "{result:?}"
    );
}

#[test]
fn scaled_layer_is_refused() {
    // Agrees with the board: the recorded caps carry no scaling, so Generic
    // already refuses a 64x64 -> full-screen layer (the board gives ERANGE).
    // Not a gap. The OUTPUT bit is also set; its cause is not examined here.
    let layer = small_layer(Rect::new(0, 0, 1920, 1080), 0);
    let result = assignments(&[layer]);
    match result {
        Err(PlanError::NoPlane { layer: 0, reasons }) => {
            assert!(reasons.contains(RejectReasons::SCALING), "{reasons:?}");
        }
        other => panic!("{other:?}"),
    }
}
