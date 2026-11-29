//! SoW §6: the planner's search is bounded ("The first planner can use
//! bounded exhaustive search or backtracking for small plane/layer counts",
//! `SoW.md` §6).
//!
//! This test pins down what "bounded" means in the core as implemented:
//!
//! - [`SearchLimits`] bounds two things: `steps`, the number of layer-to-plane
//!   attempts in the backtracking search, and `backend_checks`, the number of
//!   complete assignments handed to the backend check (`DisplayBackend::check`
//!   via [`Engine`], or the `accept` callback of `plan_with`). Both limits are
//!   checked *before* a unit is consumed, so the counters can never pass the
//!   configured value.
//! - Hitting a limit yields [`PlanError::LimitExceeded`] (at the engine level
//!   wrapped as [`Error::Plan`]). The search does not return a partial or
//!   otherwise weakened plan and does not hang; every assignment it *did*
//!   offer to the backend placed every visible layer (asserted on each
//!   candidate).
//! - [`Verdict::GiveUp`] ends the search at once with
//!   [`PlanError::Aborted`] (the engine surfaces a fatal backend error as
//!   [`Error::Backend`]), after exactly the checks that happened.
//! - `Verdict::TryNext` for every candidate exhausts the legal assignments
//!   and yields `PlanError::BackendRejected { candidates }` — again a finite
//!   result, and the candidate count equals the checks performed.
//! - The defaults (`steps: 20_000`, `backend_checks: 32`, as read from
//!   `planner.rs`) give a finite result on the worst case this crate can
//!   express: [`MAX_LAYERS`] layers, every one eligible for every one of
//!   [`MAX_PLANES`] planes, where legal assignments number 16! and the search
//!   can only finish by running into a limit.
//!
//! `planner::plan_into` is the entry the engine uses but is `pub(crate)`;
//! `plan_with` is its public wrapper with the same search, so the planner
//! tests drive it, and one engine test drives `plan_into` through
//! `Engine::validate` / `Engine::present` with a stub [`DisplayBackend`].
//!
//! Behaviour recorded *as found* (not specified by the SoW):
//!
//! - With `backend_checks: 0` the search reports `LimitExceeded` without
//!   asking the backend at all, even though a legal assignment exists; the
//!   frame is refused, never planned past the limit.
//! - `steps: 0` refuses the same way before the first attempt; an empty
//!   frame never consults the `steps` limit (it makes no attempts) and is
//!   judged by `backend_checks` alone.
//!
//! Every test asserts a finite backend-check count. The binary must stay
//! well under a second in debug mode (hard cap for this item: 10 s).

use composition_core::limits::{MAX_LAYERS, MAX_PLANES};
use composition_core::planner::{plan_with, PlanError, SearchLimits, Verdict};
use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    DisplayBackend, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, Rect, Size, SubmissionId, Zpos,
};

const OUT: OutputId = OutputId(0);
const W: u32 = 1920;
const H: u32 = 1080;
const FULL: Rect = Rect::new(0, 0, W, H);
const XRGB: PixelFormat = PixelFormat::XRGB8888;

/// Every buffer id except 0 exists and is one full-output XRGB buffer.
struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        (buffer.0 != 0).then_some(BufferInfo {
            size: Size::new(W, H),
            format: XRGB,
            modifier: Modifier::LINEAR,
        })
    }
}

/// One plane that takes every layer: XRGB, attachable to the output, and a
/// z range wide enough for `MAX_LAYERS` layers in any order.
fn plane(id: u32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        zpos: Zpos::Range { min: 0, max: 31 },
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    p.formats.push(FormatModifier::linear(XRGB)).unwrap();
    p
}

fn caps_with(planes: usize) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..planes {
        caps.planes.push(plane(i as u32 + 1)).unwrap();
    }
    caps
}

fn full_layer(z_order: i32) -> Layer {
    Layer::new(BufferId(1), FULL, FULL, z_order)
}

/// Two full-output layers, every one eligible for every plane. With four
/// planes this scene has 4 * 3 = 12 legal assignments.
fn two_layers() -> [Layer; 2] {
    [full_layer(0), full_layer(1)]
}

/// The worst case the core can express: every layer for every plane.
fn worst_case_layers() -> [Layer; MAX_LAYERS] {
    core::array::from_fn(|i| full_layer(i as i32))
}

/// Runs `plan_with` over a `layer_count`-layer scene on `planes` planes,
/// counting the backend checks and recording the size of every offered
/// assignment.
fn search(
    planes: usize,
    layers: &[Layer],
    limits: SearchLimits,
    verdict: impl FnMut(u32) -> Verdict,
) -> (Result<Plan, PlanError>, u32, Vec<usize>) {
    let mut checks = 0u32;
    let mut offered = Vec::new();
    let mut verdict = verdict;
    let result = plan_with(
        &Frame {
            output: OUT,
            layers,
        },
        &caps_with(planes),
        &Buffers,
        limits,
        |candidate| {
            checks += 1;
            offered.push(candidate.assignments().len());
            verdict(checks)
        },
    );
    (result, checks, offered)
}

fn always(verdict: Verdict) -> impl FnMut(u32) -> Verdict {
    move |_| verdict
}

/// No backend check limit can be exceeded, and once it is used up the search
/// stops with `LimitExceeded` instead of finding more assignments or falling
/// back to anything.
#[test]
fn backend_check_limit_bounds_search() {
    let layers = two_layers();
    // 12 legal assignments exist; a limit below that must end the search
    // exactly at the limit, a limit at or above it must let the search
    // exhaust the scene instead.
    for cap in [1u32, 3, 5, 12] {
        let limits = SearchLimits {
            // High enough not to bind before the backend check limit does.
            steps: 100_000,
            backend_checks: cap,
        };
        let (result, checks, offered) = search(4, &layers, limits, always(Verdict::TryNext));
        assert!(checks <= cap, "cap {cap}: asked the backend {checks} times");
        assert!(
            offered.iter().all(|&n| n == layers.len()),
            "cap {cap}: an assignment was offered that placed fewer than all layers"
        );
        if cap < 12 {
            assert_eq!(result, Err(PlanError::LimitExceeded), "cap {cap}");
            assert_eq!(checks, cap, "cap {cap}");
        } else {
            assert_eq!(
                result,
                Err(PlanError::BackendRejected { candidates: 12 }),
                "cap {cap}"
            );
            assert_eq!(checks, 12, "cap {cap}");
        }
    }
}

/// The `steps` limit bounds the internal work as well: a scene with plenty
/// of legal assignments stops at `LimitExceeded` after at most `steps`
/// layer-to-plane attempts, before any backend check limit is reached.
#[test]
fn steps_limit_bounds_internal_work() {
    let layers = two_layers();
    // The first complete assignment costs three attempts (layer 0 -> plane 1,
    // plane 1 is in use for layer 1, plane 2 fits). Recorded as found:
    // steps 0/1 end before the first check, steps 3 end right after it.
    for (steps, expected_checks) in [(0u32, 0u32), (1, 0), (3, 1)] {
        let limits = SearchLimits {
            steps,
            backend_checks: 1_000,
        };
        let (result, checks, _) = search(4, &layers, limits, always(Verdict::TryNext));
        assert_eq!(result, Err(PlanError::LimitExceeded), "steps {steps}");
        assert!(checks <= 32, "steps {steps}: {checks} backend checks");
        assert_eq!(checks, expected_checks, "steps {steps}");
    }
}

/// With `backend_checks: 0` the search finds a legal assignment and still
/// refuses the frame with the documented `LimitExceeded`, without ever
/// asking the backend — an explicit refusal, not a silently accepted
/// weakening. Recorded as found.
#[test]
fn zero_backend_checks_refuses_without_asking() {
    let layers = [full_layer(0)];
    // The scene is legal with any budget that asks at least once.
    let limits = SearchLimits {
        steps: 100,
        backend_checks: 1,
    };
    let (result, checks, _) = search(1, &layers, limits, always(Verdict::Accept));
    assert!(result.is_ok());
    assert_eq!(checks, 1);

    let limits = SearchLimits {
        steps: 100,
        backend_checks: 0,
    };
    let (result, checks, _) = search(1, &layers, limits, always(Verdict::Accept));
    assert_eq!(result, Err(PlanError::LimitExceeded));
    assert_eq!(checks, 0, "the backend was asked despite a limit of 0");
}

/// `Verdict::GiveUp` stops the search at once: the error is
/// `PlanError::Aborted` and no further assignment is tried, whatever the
/// limits still allow.
#[test]
fn giveup_stops_the_search_at_once() {
    let layers = two_layers();
    let limits = SearchLimits::default();

    let (result, checks, _) = search(4, &layers, limits, always(Verdict::GiveUp));
    assert_eq!(result, Err(PlanError::Aborted));
    assert_eq!(checks, 1, "the search continued past GiveUp");

    // Giving up on the second candidate: exactly two checks, and the error
    // is Aborted, not the BackendRejected an exhausted search would give.
    let (result, checks, _) = search(4, &layers, limits, |n| {
        if n == 2 {
            Verdict::GiveUp
        } else {
            Verdict::TryNext
        }
    });
    assert_eq!(result, Err(PlanError::Aborted));
    assert_eq!(checks, 2, "the search continued past GiveUp");
}

/// The default limits give a finite result on the worst-case small scene:
/// [`MAX_LAYERS`] layers, every one eligible for every one of [`MAX_PLANES`]
/// planes. Legal assignments number 16! (about 2 * 10^13); the search can
/// only finish by running into a limit, and must do so quickly. As found:
/// it reaches `LimitExceeded` at the `backend_checks` limit (32 checks) long
/// before exhausting the scene or the step limit.
#[test]
fn default_limits_are_finite_on_worst_case_scene() {
    let layers = worst_case_layers();
    let limits = SearchLimits::default();
    let start = std::time::Instant::now();
    let (result, checks, offered) = search(MAX_PLANES, &layers, limits, always(Verdict::TryNext));
    let elapsed = start.elapsed();

    assert_eq!(result, Err(PlanError::LimitExceeded));
    assert!(
        checks <= limits.backend_checks,
        "{checks} backend checks with a limit of {}",
        limits.backend_checks
    );
    assert_eq!(checks, limits.backend_checks);
    assert!(
        offered.iter().all(|&n| n == layers.len()),
        "an assignment was offered that placed fewer than all layers"
    );
    // The limit is 10 s for the whole binary; this search alone must not
    // come close to it.
    assert!(
        elapsed.as_secs() < 5,
        "worst-case search took {elapsed:?} in debug mode"
    );
}

// ---------------------------------------------------------------------------
// The engine path (`Engine::set_search_limits` driving `plan_into`, with the
// stub `DisplayBackend` from SoW §6.5 taking the place of the backend check).
// ---------------------------------------------------------------------------

/// A backend that counts checks and always answers the same way:
/// `Err(Rejected)` maps to `Verdict::TryNext`, any other error is fatal and
/// maps to `Verdict::GiveUp` (see `engine.rs`).
struct StubBackend {
    planes: usize,
    verdict: Result<(), BackendError>,
    checks: u32,
    commits: u32,
}

impl StubBackend {
    fn new(planes: usize, verdict: Result<(), BackendError>) -> Self {
        Self {
            planes,
            verdict,
            checks: 0,
            commits: 0,
        }
    }
}

impl DisplayBackend for StubBackend {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        *caps = caps_with(self.planes);
    }

    fn check(&mut self, _frame: &Frame<'_>, _plan: &Plan) -> Result<(), BackendError> {
        self.checks += 1;
        self.verdict
    }

    fn commit(
        &mut self,
        _submission: SubmissionId,
        _frame: &Frame<'_>,
        _plan: &Plan,
    ) -> Result<(), BackendError> {
        self.commits += 1;
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        None
    }
}

fn engine_with(verdict: Result<(), BackendError>) -> Engine<StubBackend> {
    let mut engine = Engine::new(StubBackend::new(4, verdict));
    for buffer in 1..=2u32 {
        engine
            .register_buffer(
                BufferId(buffer),
                BufferInfo {
                    size: Size::new(W, H),
                    format: XRGB,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
    }
    engine
}

/// The engine honours `set_search_limits`: the backend is never asked more
/// often than the limit, and `present` refuses the frame with
/// `LimitExceeded` — nothing is committed, no weakened plan is submitted.
#[test]
fn engine_search_limits_cap_backend_checks() {
    let mut engine = engine_with(Err(BackendError::Rejected));
    engine.set_search_limits(SearchLimits {
        steps: 1_000,
        backend_checks: 5,
    });
    let layers = two_layers();
    let result = engine.present(&Frame {
        output: OUT,
        layers: &layers,
    });
    assert_eq!(result, Err(Error::Plan(PlanError::LimitExceeded)));
    assert_eq!(engine.backend().checks, 5);
    assert_eq!(engine.backend().commits, 0);
}

/// A fatal backend error (`GiveUp`) stops the engine's search at once and
/// surfaces as `Error::Backend`, not as a `BackendRejected` after all
/// candidates were tried.
#[test]
fn engine_fatal_backend_error_stops_at_once() {
    let mut engine = engine_with(Err(BackendError::DeviceLost));
    let layers = two_layers();
    let result = engine.validate(&Frame {
        output: OUT,
        layers: &layers,
    });
    assert_eq!(result, Err(Error::Backend(BackendError::DeviceLost)));
    assert_eq!(
        engine.backend().checks,
        1,
        "the search continued past GiveUp"
    );
    assert_eq!(engine.backend().commits, 0);
}

/// With default limits a backend that rejects every candidate still gets a
/// finite answer: every legal assignment is tried once and the engine
/// reports `BackendRejected` with the number of candidates checked.
#[test]
fn engine_default_limits_exhaust() {
    let mut engine = engine_with(Err(BackendError::Rejected));
    let layers = two_layers();
    let result = engine.validate(&Frame {
        output: OUT,
        layers: &layers,
    });
    assert_eq!(
        result,
        Err(Error::Plan(PlanError::BackendRejected { candidates: 12 }))
    );
    assert_eq!(engine.backend().checks, 12);
    assert_eq!(engine.backend().commits, 0);
}

// ---------------------------------------------------------------------------
// Success under limits, determinism and the exact boundary.
// ---------------------------------------------------------------------------

/// Under the default limits a legal scene is planned: the first candidate is
/// accepted after one backend check and places every layer.
#[test]
fn default_limits_plan_a_legal_scene() {
    let layers = two_layers();
    let (result, checks, _) = search(4, &layers, SearchLimits::default(), always(Verdict::Accept));
    let plan = result.expect("a legal two-layer scene must plan under default limits");
    assert_eq!(checks, 1);
    assert_eq!(plan.assignments().len(), layers.len());
    // Behaviour as found: the first candidate puts layer 0 on the first
    // plane and layer 1 on the second.
    let placed: Vec<(usize, PlaneId)> = plan
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane))
        .collect();
    assert_eq!(placed, [(0, PlaneId(1)), (1, PlaneId(2))]);
}

/// Accepts the third candidate and rejects the others.
fn accept_third(n: u32) -> Verdict {
    if n == 3 {
        Verdict::Accept
    } else {
        Verdict::TryNext
    }
}

/// The same input under the same tight limits gives the identical outcome
/// every time: the same error, the same number of backend checks and the
/// same sequence of offered candidates. Likewise for an accepted plan.
#[test]
fn limited_search_is_deterministic() {
    let layers = two_layers();
    let tight = SearchLimits {
        steps: 100_000,
        backend_checks: 3,
    };
    let first = search(4, &layers, tight, always(Verdict::TryNext));
    let second = search(4, &layers, tight, always(Verdict::TryNext));
    assert_eq!(first.0, Err(PlanError::LimitExceeded));
    assert_eq!(first, second);

    let first = search(4, &layers, tight, accept_third);
    let second = search(4, &layers, tight, accept_third);
    assert!(first.0.is_ok());
    assert_eq!(first, second);
}

/// The `steps` limit at the boundary: the first complete assignment of the
/// two-layer scene costs three layer-to-plane attempts (see
/// `steps_limit_bounds_internal_work`), so `steps: 3` plans the frame and
/// `steps: 2` refuses it with `LimitExceeded` and no plan, without asking
/// the backend. Behaviour as found.
#[test]
fn steps_limit_exact_boundary() {
    let layers = two_layers();
    let at = SearchLimits {
        steps: 3,
        backend_checks: 32,
    };
    let (result, checks, _) = search(4, &layers, at, always(Verdict::Accept));
    assert_eq!(result.map(|p| p.assignments().len()), Ok(layers.len()));
    assert_eq!(checks, 1);

    let below = SearchLimits { steps: 2, ..at };
    let (result, checks, _) = search(4, &layers, below, always(Verdict::Accept));
    assert_eq!(result, Err(PlanError::LimitExceeded));
    assert_eq!(checks, 0);
}
