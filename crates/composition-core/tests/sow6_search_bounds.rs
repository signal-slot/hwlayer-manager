//! SoW §6: the planner search is bounded (`SearchLimits`) and fails cleanly.
//! Host test through the public API only; nothing here ran on a board.
//!
//! What is counted is read from `planner.rs` only loosely (behaviour as
//! found): `steps` bounds layer-to-plane attempts and `backend_checks` bounds
//! assignments offered to the backend check. Exact counts are not asserted
//! except the boundary found by probing in `steps_boundary_is_sharp`.

#![forbid(unsafe_code)]

use composition_core::planner::{plan_with, SearchLimits, Verdict};
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    Size, Transform, Zpos,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FORMAT: PixelFormat = PixelFormat::XRGB8888;

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, _buffer: BufferId) -> Option<BufferInfo> {
        Some(BufferInfo {
            size: SCREEN,
            format: FORMAT,
            modifier: Modifier::LINEAR,
        })
    }
}

/// One output and three planes that each take XRGB with zpos 0..=2.
fn caps() -> Capabilities {
    let mut c = Capabilities::default();
    c.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for id in 0..3 {
        let mut p = PlaneCaps {
            id: PlaneId(id),
            kind: if id == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            blend_modes: BlendMode::Opaque.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Range { min: 0, max: 2 },
            ..PlaneCaps::default()
        };
        p.formats.push(FormatModifier::linear(FORMAT)).unwrap();
        c.planes.push(p).unwrap();
    }
    c
}

fn layers() -> [Layer; 3] {
    let full = Rect::new(0, 0, 1920, 1080);
    [0, 1, 2].map(|z| Layer::new(BufferId(1), full, full, z))
}

fn run(limits: SearchLimits, verdict: Verdict) -> Result<Vec<(usize, PlaneId)>, PlanError> {
    let layers = layers();
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    plan_with(&frame, &caps(), &Buffers, limits, |_| verdict)
        .map(|p| p.assignments().iter().map(|a| (a.layer, a.plane)).collect())
}

fn steps(n: u32) -> SearchLimits {
    SearchLimits {
        steps: n,
        ..SearchLimits::default()
    }
}

fn one_check() -> SearchLimits {
    SearchLimits {
        backend_checks: 1,
        ..SearchLimits::default()
    }
}

#[test]
fn default_limits_plan_succeeds() {
    let placed = run(SearchLimits::default(), Verdict::Accept).unwrap();
    assert_eq!(placed.len(), 3);
}

#[test]
fn exhausted_limit_reports_limit_exceeded_without_assignment() {
    // Zero steps cannot place anything: a clean error, no partial plan.
    assert_eq!(
        run(steps(0), Verdict::Accept),
        Err(PlanError::LimitExceeded)
    );
    // The backend refuses every candidate and may be asked only once.
    assert_eq!(
        run(one_check(), Verdict::TryNext),
        Err(PlanError::LimitExceeded)
    );
}

#[test]
fn limited_search_is_deterministic() {
    assert_eq!(
        run(steps(0), Verdict::Accept),
        run(steps(0), Verdict::Accept)
    );
    assert_eq!(
        run(one_check(), Verdict::TryNext),
        run(one_check(), Verdict::TryNext)
    );
    // Same for a limit that lets the plan through.
    assert_eq!(
        run(steps(50), Verdict::Accept),
        run(steps(50), Verdict::Accept)
    );
}

#[test]
fn steps_boundary_is_sharp() {
    // Behaviour as found: find the smallest step budget that succeeds by
    // probing a small range, then check one less fails and more succeeds
    // with the same plan.
    let full = run(SearchLimits::default(), Verdict::Accept).unwrap();
    let min = (0..=64)
        .find(|&n| run(steps(n), Verdict::Accept).is_ok())
        .expect("a plan needs at most 64 steps");
    assert!(min > 0);
    assert_eq!(
        run(steps(min - 1), Verdict::Accept),
        Err(PlanError::LimitExceeded)
    );
    assert_eq!(run(steps(min), Verdict::Accept), Ok(full.clone()));
    assert_eq!(run(steps(min + 1), Verdict::Accept), Ok(full));
}
