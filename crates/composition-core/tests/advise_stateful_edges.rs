//! Boundary cases of `advise_with_memory`, `report_outcome` and `reset`,
//! through the public API only.
//!
//! `tests/advise_stateful.rs` holds the §6 scenario tests (hysteresis,
//! refusal skip, ring overflow, epoch, errors, determinism). This file does
//! not repeat them; it covers the edges of the settings and of the memory's
//! life cycle:
//!
//! * `hold_frames` and `refusal_ttl_frames` at 1 and at `u16::MAX`, over
//!   thousands of calls (no overflow, no panic);
//! * `report_outcome` when the last advice is not the one the caller means,
//!   repeated reports, and the refusal ring filled through `report_outcome`;
//! * `reset` and an epoch change in the middle of a hold window;
//! * a memory reused across another output and across a changed capability
//!   set;
//! * an empty frame after a non-empty one, and the reverse.
//!
//! Each test says in its comment which rule of the source (the module docs
//! of `src/advise_stateful.rs`, "read from source") it pins. Host results of
//! the planner on fixtures only; nothing here is measured on hardware.

use composition_core::advise_stateful::{report_outcome, reset};
use composition_core::{
    advise, advise_with_memory, AdviceError, AdviseMemory, AdviseOptions, BlendMode, Blocker,
    BufferId, BufferInfo, BufferLookup, Capabilities, ComposeTarget, FormatModifier, Frame, Layer,
    Modifier, Outcome, OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind,
    Rect, Size, StatefulAdvice, StatefulError, StatefulOptions, Transform, Verdict, Zpos,
    MAX_REFUSALS,
};

const OUT: OutputId = OutputId(0);
const OTHER: OutputId = OutputId(1);
const W: u32 = 64;

struct Buffers;
impl BufferLookup for Buffers {
    fn buffer_info(&self, _: BufferId) -> Option<BufferInfo> {
        Some(BufferInfo {
            size: Size::new(W, W),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

/// Two outputs sharing one pool: a full-output primary plane and `overlays`
/// overlays.
fn caps(overlays: u32) -> Capabilities {
    let mut caps = Capabilities::default();
    for id in [OUT, OTHER] {
        caps.outputs
            .push(OutputCaps {
                id,
                size: Size::new(W, W),
                refresh_mhz: 60_000,
            })
            .unwrap();
    }
    for i in 0..=overlays {
        let mut plane = PlaneCaps {
            id: PlaneId(i + 1),
            kind: if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 0b11,
            blend_modes: BlendMode::Opaque.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Fixed(i as i32),
            full_output_only: i == 0,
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

/// A full-output background plus `small` 16x16 layers, the `i`-th at
/// `x + 16 * i`.
fn scene(small: usize, x: i32) -> Vec<Layer> {
    let full = Rect::new(0, 0, W, W);
    let mut out = vec![Layer::new(BufferId(1), full, full, 0)];
    for i in 1..=small {
        out.push(Layer::new(
            BufferId(i as u32 + 1),
            Rect::new(0, 0, 16, 16),
            Rect::new(x + 16 * i as i32, 0, 16, 16),
            i as i32,
        ));
    }
    out
}

fn options(hold: u16, ttl: u16) -> StatefulOptions<'static> {
    StatefulOptions {
        advise: AdviseOptions {
            compose: Some(ComposeTarget {
                format: PixelFormat::XRGB8888,
                modifier: Modifier::LINEAR,
                blend: BlendMode::Opaque,
            }),
            ..AdviseOptions::default()
        },
        hold_frames: hold,
        refusal_ttl_frames: ttl,
        ..StatefulOptions::default()
    }
}

type Call = Result<StatefulAdvice, StatefulError>;

fn call_on(
    m: &mut AdviseMemory,
    output: OutputId,
    caps: &Capabilities,
    layers: &[Layer],
    opts: &StatefulOptions<'_>,
    epoch: u32,
    accept: impl FnMut(&Plan, Option<usize>) -> Verdict,
) -> Call {
    let frame = Frame { output, layers };
    advise_with_memory(m, &frame, caps, &Buffers, opts, epoch, accept)
}

fn call(
    m: &mut AdviseMemory,
    caps: &Capabilities,
    layers: &[Layer],
    opts: &StatefulOptions<'_>,
    accept: impl FnMut(&Plan, Option<usize>) -> Verdict,
) -> StatefulAdvice {
    call_on(m, OUT, caps, layers, opts, 0, accept).unwrap()
}

fn accept_all(_: &Plan, _: Option<usize>) -> Verdict {
    Verdict::Accept
}

/// Accepts only the composition target alone: forces the whole run.
fn target_only(p: &Plan, _: Option<usize>) -> Verdict {
    if p.assignments().len() == 1 {
        Verdict::Accept
    } else {
        Verdict::TryNext
    }
}

/// Refuses every plan that leaves the frame as it is (no composition
/// target), accepts the rest.
fn refuse_direct(_: &Plan, at: Option<usize>) -> Verdict {
    if at.is_none() {
        Verdict::TryNext
    } else {
        Verdict::Accept
    }
}

// ------------------------------------------------- hold_frames at 1 and max

/// Source: "`hold_frames == 1` switches to a smaller legal run at once": the
/// streak is bumped to 1 and `1 >= 1`. A run of the same size is still kept
/// (covered in `advise_stateful.rs`), so only the smaller-run switch is
/// pinned here.
#[test]
fn hold_one_switches_to_the_smaller_run_on_the_first_better_call() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(1, 0);
    let mut m = AdviseMemory::new();
    let first = call(&mut m, &caps, &layers, &opts, target_only);
    assert_eq!(first.advice().compose_run(), Some((0, 1)));
    let second = call(&mut m, &caps, &layers, &opts, accept_all);
    assert!(!second.held());
    assert!(second.advice().is_direct());
}

/// Source: the streak is a `u16` bumped with `saturating_add` and compared
/// with `>=`; `hold_frames = u16::MAX` therefore keeps the previous run for
/// as long as the streak is below it. Over 3000 calls (far below 65535) the
/// run is never left, `held` stays true, and the tick counts every call.
#[test]
fn hold_max_keeps_the_run_over_many_frames_without_overflow() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(u16::MAX, 0);
    let mut m = AdviseMemory::new();
    let first = call(&mut m, &caps, &layers, &opts, target_only);
    assert_eq!(first.advice().compose_run(), Some((0, 1)));
    for n in 0..3000 {
        let a = call(&mut m, &caps, &layers, &opts, accept_all);
        assert_eq!(a.advice().compose_run(), Some((0, 1)), "call {n}");
        assert!(a.held(), "call {n}");
    }
    assert_eq!(m.tick(), 3001);
}

/// Source: an illegal previous run is left at once, whatever `hold_frames`
/// is, also `u16::MAX` (module docs, "legality is never traded for
/// stability").
#[test]
fn hold_max_still_leaves_an_illegal_run_at_once() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(u16::MAX, 0);
    let mut m = AdviseMemory::new();
    call(&mut m, &caps, &layers, &opts, target_only);
    let a = call(&mut m, &caps, &layers, &opts, |p, _| {
        if p.assignments().len() == 1 {
            Verdict::TryNext
        } else {
            Verdict::Accept
        }
    });
    assert!(!a.held());
    assert!(a.advice().is_direct());
}

// -------------------------------------------- refusal_ttl_frames at 1 and max

/// Source: a refusal is recorded for the current tick and the next `ttl`
/// ticks (`tick <= until_tick`). With `ttl == 1` the plan is skipped on the
/// call right after it was refused and tried again on the one after.
#[test]
fn ttl_one_skips_exactly_one_following_call() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(0, 1);
    let mut m = AdviseMemory::new();
    let a = call(&mut m, &caps, &layers, &opts, refuse_direct);
    assert!(!a.advice().is_direct());
    assert_eq!(m.refusal_count(), 1);

    let a = call(&mut m, &caps, &layers, &opts, |_, at| {
        assert!(at.is_some(), "a refused plan reached the check");
        Verdict::Accept
    });
    assert_eq!(a.from_memory_skips(), 1);
    assert!(!a.advice().is_direct());

    let a = call(&mut m, &caps, &layers, &opts, accept_all);
    assert_eq!(a.from_memory_skips(), 0);
    assert!(a.advice().is_direct());
}

/// Source: `until_tick` is `tick.saturating_add(ttl)`; `ttl = u16::MAX` is
/// far below `u64::MAX`, so over 2000 calls the refusal never expires, the
/// skip is counted on each call, and the entry stays one entry.
#[test]
fn ttl_max_never_expires_over_many_frames() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(0, u16::MAX);
    let mut m = AdviseMemory::new();
    call(&mut m, &caps, &layers, &opts, refuse_direct);
    for n in 0..2000 {
        let a = call(&mut m, &caps, &layers, &opts, |_, at| {
            assert!(at.is_some(), "call {n}: a refused plan reached the check");
            Verdict::Accept
        });
        assert_eq!(a.from_memory_skips(), 1, "call {n}");
        assert!(!a.advice().is_direct(), "call {n}");
    }
    assert_eq!(m.refusal_count(), 1);
}

/// Source: skipped candidates read `Blocker::Backend` (Q5) and are not
/// counted as checks: `backend_checks` equals the calls of the check.
#[test]
fn skipped_candidate_reads_backend_and_is_not_a_check() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(0, 4);
    let mut m = AdviseMemory::new();
    call(&mut m, &caps, &layers, &opts, refuse_direct);
    let mut checks = 0;
    let a = call(&mut m, &caps, &layers, &opts, |_, _| {
        checks += 1;
        Verdict::Accept
    });
    assert_eq!(a.advice().backend_checks(), checks);
    assert!(a
        .advice()
        .layers()
        .iter()
        .any(|l| l.blocker == Blocker::Backend));
}

// ------------------------------------------------------------ report_outcome

/// Source: `report_outcome` needs a bound memory with an advice. A call that
/// fails before `begin` (here `KeyCount`) binds nothing, so the report is
/// `NoPriorAdvice` and the memory stays as new.
#[test]
fn report_after_a_rejected_call_has_no_advice() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let mut m = AdviseMemory::new();
    let bad = StatefulOptions {
        layer_keys: &[1],
        ..options(1, 3)
    };
    assert_eq!(
        call_on(&mut m, OUT, &caps, &layers, &bad, 0, accept_all).unwrap_err(),
        StatefulError::KeyCount {
            expected: 2,
            got: 1
        }
    );
    assert_eq!(
        report_outcome(&mut m, OUT, Outcome::CommitFailed, 3),
        Err(StatefulError::NoPriorAdvice)
    );
    assert_eq!(m, AdviseMemory::new());
    assert!(!m.has_advice());
}

/// Source: `report_outcome` refers to the last advice returned, not to a
/// layer or plane named by the caller. After frames A then B, a failure is
/// recorded for B's assignment set; A is not skipped, B is.
#[test]
fn report_refers_to_the_last_advice_only() {
    let caps = caps(2);
    let a_layers = scene(1, 0);
    let b_layers = scene(2, 0);
    let opts = options(0, 8);
    let mut m = AdviseMemory::new();
    call(&mut m, &caps, &a_layers, &opts, accept_all);
    let b = call(&mut m, &caps, &b_layers, &opts, accept_all);
    assert!(b.advice().is_direct());
    report_outcome(&mut m, OUT, Outcome::CommitFailed, 8).unwrap();
    assert_eq!(m.refusal_count(), 1);

    let a = call(&mut m, &caps, &a_layers, &opts, accept_all);
    assert_eq!(a.from_memory_skips(), 0);
    assert!(a.advice().is_direct());
    let b = call(&mut m, &caps, &b_layers, &opts, accept_all);
    assert_eq!(b.from_memory_skips(), 1);
    assert!(!b.advice().is_direct());
}

/// Source: `refuse` renews an entry of the same signature in place and keeps
/// the later `until_tick` (`max`). Five failure reports for one advice leave
/// one entry; a later report with a shorter ttl does not shorten it.
#[test]
fn repeated_failure_reports_renew_one_entry_and_never_shorten_it() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(0, 6);
    let mut m = AdviseMemory::new();
    call(&mut m, &caps, &layers, &opts, accept_all);
    report_outcome(&mut m, OUT, Outcome::CommitFailed, 6).unwrap();
    for _ in 0..4 {
        report_outcome(&mut m, OUT, Outcome::CommitFailed, 1).unwrap();
    }
    assert_eq!(m.refusal_count(), 1);
    // Still skipped five calls later (ttl 6 from the first report).
    for n in 0..5 {
        let a = call(&mut m, &caps, &layers, &opts, accept_all);
        assert_eq!(a.from_memory_skips(), 1, "call {n}");
    }
}

/// Source: the ring has `MAX_REFUSALS` entries and a full ring overwrites
/// its oldest. Filled here through `report_outcome` (the existing test fills
/// it through the check): with `MAX_REFUSALS + 2` distinct advices reported
/// as failed, the count stays at the maximum, the two oldest are forgotten
/// and the newest is kept.
#[test]
fn ring_filled_by_failure_reports_stays_at_its_maximum() {
    let caps = caps(1);
    let opts = options(0, u16::MAX);
    let mut m = AdviseMemory::new();
    let total = MAX_REFUSALS + 2;
    for x in 0..total {
        let layers = scene(1, x as i32);
        call(&mut m, &caps, &layers, &opts, accept_all);
        report_outcome(&mut m, OUT, Outcome::CommitFailed, u16::MAX).unwrap();
        assert!(m.refusal_count() <= MAX_REFUSALS);
    }
    assert_eq!(m.refusal_count(), MAX_REFUSALS);
    // The oldest two (x = 0, 1) are gone; the first kept (x = 2) and the
    // newest are skipped. Skips are read before anything else is reported.
    for x in [0, 1] {
        let layers = scene(1, x);
        let a = call(&mut m, &caps, &layers, &opts, accept_all);
        assert_eq!(a.from_memory_skips(), 0, "x {x}");
        assert!(a.advice().is_direct(), "x {x}");
    }
    for x in [2, total as i32 - 1] {
        let layers = scene(1, x);
        let a = call(&mut m, &caps, &layers, &opts, accept_all);
        assert_eq!(a.from_memory_skips(), 1, "x {x}");
    }
}

/// Source: with `refusal_ttl_frames == 0` a failed commit records nothing
/// but still drops the previous run ("Report errors"). The next call does
/// not try the previous run first, so with `hold_frames > 0` it equals the
/// stateless advice instead of holding.
#[test]
fn failure_with_ttl_zero_drops_the_run_so_the_next_call_is_stateless() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(5, 0);
    let mut m = AdviseMemory::new();
    call(&mut m, &caps, &layers, &opts, target_only);
    report_outcome(&mut m, OUT, Outcome::CommitFailed, 0).unwrap();
    assert_eq!(m.refusal_count(), 0);
    let a = call(&mut m, &caps, &layers, &opts, accept_all);
    assert!(!a.held());
    let stateless = advise(
        &Frame {
            output: OUT,
            layers: &layers,
        },
        &caps,
        &Buffers,
        &opts.advise,
        accept_all,
    )
    .unwrap();
    assert_eq!(a.advice(), &stateless);
}

// ------------------------------------------------- reset and epoch mid-window

/// Source: `reset` is `*memory = AdviseMemory::new()`. In the middle of a
/// hold window (`hold_frames = 3`, one better call seen) the streak and the
/// previous run are forgotten: the window starts over, so the switch comes
/// two calls later than it would have without the reset.
#[test]
fn reset_in_the_middle_of_a_hold_window_restarts_the_window() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(3, 0);
    let mut m = AdviseMemory::new();
    call(&mut m, &caps, &layers, &opts, target_only);
    assert!(call(&mut m, &caps, &layers, &opts, accept_all).held());

    reset(&mut m);
    assert_eq!(m, AdviseMemory::new());
    assert_eq!(m.tick(), 0);

    // Fresh memory: the first call is the stateless search (direct here).
    let a = call(&mut m, &caps, &layers, &opts, accept_all);
    assert!(a.advice().is_direct());
    assert!(!a.held());
    assert_eq!(m.tick(), 1);

    // A full window again: target_only, then held, held, switch.
    reset(&mut m);
    call(&mut m, &caps, &layers, &opts, target_only);
    assert!(call(&mut m, &caps, &layers, &opts, accept_all).held());
    assert!(call(&mut m, &caps, &layers, &opts, accept_all).held());
    let a = call(&mut m, &caps, &layers, &opts, accept_all);
    assert!(!a.held());
    assert!(a.advice().is_direct());
}

/// Source: reset also forgets refusals and the output binding, so a refusal
/// recorded before it is not skipped after it, and the memory may then serve
/// the other output.
#[test]
fn reset_forgets_refusals_and_the_output_binding() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(0, 9);
    let mut m = AdviseMemory::new();
    call(&mut m, &caps, &layers, &opts, refuse_direct);
    assert_eq!(m.refusal_count(), 1);
    reset(&mut m);
    let a = call_on(&mut m, OTHER, &caps, &layers, &opts, 0, accept_all).unwrap();
    assert_eq!(a.from_memory_skips(), 0);
    assert!(a.advice().is_direct());
    assert_eq!(m.output(), Some(OTHER));
}

/// Source: a different `epoch` clears the memory (`check_output`), also in
/// the middle of a hold window, and the new epoch's first call is counted as
/// tick 1. Same window as the reset test, cleared by the epoch instead.
#[test]
fn epoch_change_in_the_middle_of_a_hold_window_restarts_the_window() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(3, 0);
    let mut m = AdviseMemory::new();
    call_on(&mut m, OUT, &caps, &layers, &opts, 1, target_only).unwrap();
    assert!(call_on(&mut m, OUT, &caps, &layers, &opts, 1, accept_all)
        .unwrap()
        .held());
    let a = call_on(&mut m, OUT, &caps, &layers, &opts, 2, accept_all).unwrap();
    assert!(!a.held());
    assert!(a.advice().is_direct());
    assert_eq!(m.tick(), 1);
}

// --------------------------------------------------- output / capability set

/// Source: "a memory belongs to the first output it is used with": another
/// output is `WrongOutput` (the output is known to the caps here, so the
/// stateless input check passes first), the memory is left as it is, and
/// `report_outcome` for the other output errors the same way.
#[test]
fn memory_used_for_another_output_is_refused_and_unchanged() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(2, 2);
    let mut m = AdviseMemory::new();
    call(&mut m, &caps, &layers, &opts, refuse_direct);
    let before = m;
    let wrong = StatefulError::WrongOutput {
        memory: OUT,
        given: OTHER,
    };
    assert_eq!(
        call_on(&mut m, OTHER, &caps, &layers, &opts, 0, accept_all).unwrap_err(),
        wrong
    );
    assert_eq!(m, before);
    assert_eq!(
        report_outcome(&mut m, OTHER, Outcome::CommitFailed, 2),
        Err(wrong)
    );
    assert_eq!(m, before);
}

/// Source: an output the capabilities do not know is the stateless
/// `UnknownOutput` error, raised before the memory is touched.
#[test]
fn unknown_output_does_not_bind_the_memory() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let mut m = AdviseMemory::new();
    let err = call_on(
        &mut m,
        OutputId(7),
        &caps,
        &layers,
        &options(1, 1),
        0,
        accept_all,
    )
    .unwrap_err();
    assert_eq!(
        err,
        StatefulError::Advise(AdviceError::UnknownOutput(OutputId(7)))
    );
    assert_eq!(m, AdviseMemory::new());
}

/// Source: the memory is not tied to a capability set; only `epoch` clears
/// it. If the caller changes the capabilities and keeps the epoch, the
/// remembered run is still checked for legality against the new ones and an
/// illegal one is left at once (module docs). Here a direct advice on two
/// planes is remembered; with the overlay gone (same epoch) it is illegal and
/// the advice equals the stateless one. With the overlay back, the
/// remembered run is legal and `hold_frames` holds it (stability, as for any
/// other legal run): not wrong, but the caller should bump the epoch.
#[test]
fn capability_change_with_the_same_epoch_is_rechecked_not_forgotten() {
    let layers = scene(1, 0);
    let opts = options(5, 0);
    let two = caps(1);
    let one = caps(0);
    let mut m = AdviseMemory::new();
    assert!(call(&mut m, &two, &layers, &opts, accept_all)
        .advice()
        .is_direct());

    let a = call(&mut m, &one, &layers, &opts, accept_all);
    let stateless = advise(
        &Frame {
            output: OUT,
            layers: &layers,
        },
        &one,
        &Buffers,
        &opts.advise,
        accept_all,
    )
    .unwrap();
    assert!(!a.advice().is_direct());
    assert!(!a.held());
    assert_eq!(a.advice().compose_run(), stateless.compose_run());
    assert_eq!(a.advice().layers(), stateless.layers());

    // Overlay back, same epoch: the composed run is kept for the hold window.
    let a = call(&mut m, &two, &layers, &opts, accept_all);
    assert!(a.held());
    assert_eq!(a.advice().compose_run(), stateless.compose_run());

    // A new epoch forgets it: the stateless (direct) advice.
    let a = call_on(&mut m, OUT, &two, &layers, &opts, 1, accept_all).unwrap();
    assert!(a.advice().is_direct());
}

// -------------------------------------------------------------- empty scenes

/// Source: an empty frame has an empty advice (no layers, no run, direct)
/// and the key check accepts an empty key array for zero layers
/// (`check_keys(&[], 0) == Ok(false)`). After a non-empty frame with a
/// composed run and `hold_frames > 0`, the remembered run lies beyond the
/// frame (`keys_match` fails on the layer count) and is not tried; nothing
/// panics. The memory then remembers the empty advice.
#[test]
fn empty_scene_after_a_non_empty_one() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let opts = options(4, 2);
    let mut m = AdviseMemory::new();
    let first = call(&mut m, &caps, &layers, &opts, target_only);
    assert_eq!(first.advice().compose_run(), Some((0, 1)));

    let empty = call(&mut m, &caps, &[], &opts, accept_all);
    assert!(empty.advice().layers().is_empty());
    assert_eq!(empty.advice().compose_run(), None);
    assert!(empty.advice().is_direct());
    assert!(!empty.held());
    assert!(!empty.identity_used());
    assert!(m.has_advice());
    assert_eq!(m.tick(), 2);

    // An empty frame is a valid last advice for a report.
    report_outcome(&mut m, OUT, Outcome::CommitFailed, 2).unwrap();
    report_outcome(&mut m, OUT, Outcome::Committed, 2).unwrap();
}

/// Source: with identity keys, an empty frame takes an empty key array only
/// (`KeyCount` otherwise), and a non-empty frame after it does not match the
/// remembered empty layer list, so it is searched statelessly: the first
/// call after the empty frame is not held even with a huge `hold_frames`.
#[test]
fn non_empty_scene_after_an_empty_one() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let keys = [11u64, 22];
    let opts = StatefulOptions {
        layer_keys: &keys,
        ..options(u16::MAX, 0)
    };
    let no_keys = StatefulOptions {
        layer_keys: &[],
        ..opts
    };
    let mut m = AdviseMemory::new();
    let empty = call(&mut m, &caps, &[], &no_keys, accept_all);
    assert!(empty.advice().layers().is_empty());

    // One key for no layers is a count error and changes nothing.
    let before = m;
    let bad = StatefulOptions {
        layer_keys: &keys[..1],
        ..opts
    };
    assert_eq!(
        call_on(&mut m, OUT, &caps, &[], &bad, 0, accept_all).unwrap_err(),
        StatefulError::KeyCount {
            expected: 0,
            got: 1
        }
    );
    assert_eq!(m, before);

    let a = call(&mut m, &caps, &layers, &opts, accept_all);
    assert!(a.identity_used());
    assert!(!a.held());
    assert!(a.advice().is_direct());
}

/// Source: `identity_used` is part of what a remembered advice matches on
/// (`keys_match`): the same layers advised first by index and then with keys
/// are not "the same layers", so a composed run is not held across the
/// switch, whatever `hold_frames` is.
#[test]
fn switching_between_index_and_key_matching_drops_the_hold() {
    let caps = caps(1);
    let layers = scene(1, 0);
    let keys = [1u64, 2];
    let by_index = options(u16::MAX, 0);
    let by_key = StatefulOptions {
        layer_keys: &keys,
        ..by_index
    };
    let mut m = AdviseMemory::new();
    call(&mut m, &caps, &layers, &by_index, target_only);
    assert!(call(&mut m, &caps, &layers, &by_index, accept_all).held());
    let a = call(&mut m, &caps, &layers, &by_key, accept_all);
    assert!(!a.held());
    assert!(a.advice().is_direct());
}
