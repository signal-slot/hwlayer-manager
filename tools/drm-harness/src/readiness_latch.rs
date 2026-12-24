//! F5 `readiness-latch`: the engine's readiness timeout
//! (`Engine::set_readiness_timeout`) against its latch timeout
//! (`Engine::set_latch_timeout`) on a commit the display holds on a real
//! in-fence. The expectations, margins, tolerances and PASS/FAIL/BLOCKED
//! rules are those of `docs/fences/readiness-latch-design.md` (§4, §7, §8);
//! the record fields follow its §9.
//!
//! Three cases, each a fresh run on one fence source (`--fence-source`):
//! frame A (fresh buffers, presented), then frame B on fresh buffers handed
//! through the readiness API with an unsignalled fence, committed, held
//! `--hold-ms` H, then signalled. The engine's latch timeout is L (the first
//! value of `--latch-timeout-ms`, default H/2) and its readiness timeout R
//! (`--readiness-timeout-ms`, one value per case):
//!
//! - `below-latch`: R < L < H;
//! - `above-latch`: L < R < H;
//! - `above-hold`: L < H < R.
//!
//! A PASS means that the board did what the note reads from source, not
//! that the behaviour is right: in the two drop cases the expected
//! `UnexpectedLatch{B}` after the signal is the contract break of the note's
//! S10, recorded as a finding. Whether `LatchTimeout` or the readiness drop
//! should change is the owner's decision (open question Q4).
//!
//! The scenario runs only by name; it is not part of the `fences` group.
//! Unlike F1-F4 it polls the engine in its own loop ([`watch`]) instead of
//! `Session::drain`, so that the expected `UnexpectedLatch` error does not
//! discard the events taken with it, and it calls `Session::tick` right
//! before `finish_write_pending`, so that R counts from the commit and not
//! from an earlier drain (note §3).

use std::os::fd::{AsFd, OwnedFd};
use std::path::Path;
use std::time::{Duration, Instant};

use composition_core::{
    DisplayEvent, Error, PresentError, ReadinessState, ReadyToken, SubmissionId,
};
use composition_drm::DrmFailure;

use crate::fence_caps;
use crate::fence_judge::{self, Verdict};
use crate::fence_source;
use crate::fences::{
    self, FenceEnd, FenceGuard, FenceOptions, FrameLayers, Pictures, A_EXPECT, B_EXPECT,
};
use crate::record::{list, Record};
use crate::session::{describe, planes_of, Options, Session};
use crate::trace::now_ns;

/// The scenario's name.
pub const NAME: &str = "readiness-latch";

/// Its line in the help.
pub const HELP: &str = "F5: three fresh runs of frame A, then frame B on a fence held\n\
     \x20                 --hold-ms H with the engine's latch timeout L and readiness\n\
     \x20                 timeout R: below-latch (R<L<H), above-latch (L<R<H), above-hold\n\
     \x20                 (R>H); one VERDICT readiness-latch-<case> each; runs by name\n\
     \x20                 only, not in the fences group";

/// Its option in the help.
pub const OPTION_HELP: &str = "\x20 --readiness-timeout-ms <A>[,<B>[,<C>]]\n\
     \x20                       readiness-latch: the engine's readiness timeout R of its\n\
     \x20                       cases below-latch, above-latch and above-hold; each needs\n\
     \x20                       R<L, L<R<--hold-ms and R>--hold-ms, else exit 2 (L: first\n\
     \x20                       --latch-timeout-ms). An empty part keeps its default:\n\
     \x20                       (L+500)/2, hold-1000, hold+2000 (above-hold lowered to the\n\
     \x20                       source's bound, at least hold+1000)\n";

/// Margin between two ordered timers (note §7, `M`).
pub const MARGIN_MS: u64 = 500;
/// How far R must be above H in `above-hold` (note §7).
pub const ABOVE_HOLD_MARGIN_MS: u64 = 1000;
/// Tolerance of the drop at `t_fwp + R` (note §8, `T`).
pub const DROP_TOLERANCE_MS: u64 = 100;
/// Tolerance of the report at `t_submit + L` (note §8, `T_L`).
pub const REPORT_TOLERANCE_MS: u64 = 100;
/// How long after the signal B's latch (or `UnexpectedLatch`) may take
/// (note §8).
pub const AFTER_SIGNAL_MS: u64 = 1000;
/// Longest wait between two polls of the engine.
const POLL: Duration = Duration::from_millis(20);
/// Most engine results taken in one poll round (each error consumes one
/// backend event, so this is only a guard).
const POLL_ROUND: usize = 256;

/// Whether `name` is this scenario.
pub fn is_scenario(name: &str) -> bool {
    name == NAME
}

/// The three cases, in the order they run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// R < L < H.
    BelowLatch,
    /// L < R < H.
    AboveLatch,
    /// L < H < R.
    AboveHold,
}

impl Case {
    /// Every case, in run order (note §8).
    pub const ALL: [Case; 3] = [Case::BelowLatch, Case::AboveLatch, Case::AboveHold];

    /// The case's name.
    pub fn name(self) -> &'static str {
        match self {
            Case::BelowLatch => "below-latch",
            Case::AboveLatch => "above-latch",
            Case::AboveHold => "above-hold",
        }
    }

    /// The name on its `VERDICT` line, `readiness-latch-<case>`.
    pub fn scenario(self) -> String {
        format!("{NAME}-{}", self.name())
    }

    /// Its position, 1 to 3 (the `rep` of its `FENCE-SIGNAL` line).
    pub fn number(self) -> u32 {
        match self {
            Case::BelowLatch => 1,
            Case::AboveLatch => 2,
            Case::AboveHold => 3,
        }
    }

    /// Whether the readiness timeout should drop B in this case.
    pub fn drops(self) -> bool {
        self != Case::AboveHold
    }
}

// --- the flag and its defaults ---

/// `--readiness-timeout-ms A[,B[,C]]` as given: one value per case, `None`
/// where a part is empty or missing (its default).
pub type Given = [Option<u64>; 3];

/// Parses `--readiness-timeout-ms A[,B[,C]]`. An empty part keeps its
/// default (`,,9000` sets only `above-hold`).
pub fn parse_flag(text: &str) -> Result<Given, String> {
    let parts: Vec<&str> = text.split(',').collect();
    if parts.len() > 3 {
        return Err("--readiness-timeout-ms: give at most three values A,B,C".into());
    }
    let mut given = [None; 3];
    for (slot, part) in given.iter_mut().zip(parts) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        *slot = Some(
            part.parse::<u64>()
                .map_err(|_| format!("--readiness-timeout-ms: not a number: {part}"))?,
        );
    }
    Ok(given)
}

/// Default R of `below-latch`: half-way between the margin and L, `(L +
/// 500) / 2` (1500 for L 2500, 1000 for L 1500: note §7's table).
pub fn default_below_latch(latch_ms: u64) -> u64 {
    (latch_ms + MARGIN_MS) / 2
}

/// Default R of `above-latch`: `H - 1000` (4000 for H 5000, 2000 for H
/// 3000: note §7's table).
pub fn default_above_latch(hold_ms: u64) -> u64 {
    hold_ms.saturating_sub(2 * MARGIN_MS)
}

/// Default R of `above-hold` before the source is known: `H + 2000` (7000
/// for H 5000: note §7's table). See [`Timeouts::resolved`].
pub fn default_above_hold(hold_ms: u64) -> u64 {
    hold_ms.saturating_add(2 * ABOVE_HOLD_MARGIN_MS)
}

/// The note's recommended upper bound for R (§7: below the source's own
/// end): 500 ms over the hold limit for `panthor` (4500), the hold limit
/// for the others that have one, none without a limit.
pub fn recommended_max_ms(source: &str, limit_ms: Option<u64>) -> Option<u64> {
    let limit = limit_ms?;
    Some(if source == "panthor" {
        limit + MARGIN_MS
    } else {
        limit
    })
}

/// The readiness timeouts of the three cases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timeouts {
    /// R of `below-latch`.
    pub below_latch: u64,
    /// R of `above-latch`.
    pub above_latch: u64,
    /// R of `above-hold`.
    pub above_hold: u64,
    /// Whether `above-hold`'s R is the default (lowered to the source's
    /// bound by [`Timeouts::resolved`]).
    pub above_hold_default: bool,
}

impl Timeouts {
    /// Completes `given` with the defaults and checks the ordering of each
    /// case against `--hold-ms` H and the latch timeout L: R < L for
    /// `below-latch`, L < R < H for `above-latch`, R > H for `above-hold`,
    /// every R above 0. A break is an error (exit 2). The note's margins
    /// are checked per case at run time ([`margin_rule`]: BLOCKED).
    pub fn new(hold_ms: u64, latch_ms: u64, given: Option<Given>) -> Result<Self, String> {
        let given = given.unwrap_or([None; 3]);
        let max_ms = crate::stop::MAX_SECONDS * 1000;
        let pick = |i: usize, default: u64| -> (u64, &'static str) {
            match given[i] {
                Some(v) => (v, ""),
                None => (default, " (the default)"),
            }
        };
        let (below, below_note) = pick(0, default_below_latch(latch_ms));
        let (above, above_note) = pick(1, default_above_latch(hold_ms));
        let (hold_r, hold_note) = pick(2, default_above_hold(hold_ms));
        let flag = "--readiness-timeout-ms";
        if below == 0 || below >= latch_ms {
            return Err(format!(
                "{flag}: below-latch needs R < L < --hold-ms: R={below}{below_note} must be \
                 between 1 and L={latch_ms} (--latch-timeout-ms), exclusive"
            ));
        }
        if above <= latch_ms || above >= hold_ms {
            return Err(format!(
                "{flag}: above-latch needs L < R < --hold-ms: R={above}{above_note} must be \
                 above L={latch_ms} and below --hold-ms={hold_ms}"
            ));
        }
        if hold_r <= hold_ms || hold_r > max_ms.saturating_mul(2) {
            return Err(format!(
                "{flag}: above-hold needs R > --hold-ms: R={hold_r}{hold_note} must be above \
                 --hold-ms={hold_ms}"
            ));
        }
        Ok(Self {
            below_latch: below,
            above_latch: above,
            above_hold: hold_r,
            above_hold_default: given[2].is_none(),
        })
    }

    /// R of `case`.
    pub fn for_case(&self, case: Case) -> u64 {
        match case {
            Case::BelowLatch => self.below_latch,
            Case::AboveLatch => self.above_latch,
            Case::AboveHold => self.above_hold,
        }
    }

    /// The timeouts used with this source: a default `above-hold` R is
    /// lowered to the note's recommended bound ([`recommended_max_ms`]),
    /// never below `H + 1000` (4500 for `panthor` with H 3000). Given values
    /// are kept.
    pub fn resolved(&self, hold_ms: u64, source: &str, limit_ms: Option<u64>) -> Self {
        let mut t = *self;
        if t.above_hold_default {
            if let Some(bound) = recommended_max_ms(source, limit_ms) {
                let floor = hold_ms.saturating_add(ABOVE_HOLD_MARGIN_MS);
                t.above_hold = t.above_hold.min(bound.max(floor));
            }
        }
        t
    }
}

/// The note's §7 rule `(H, L, R)` breaks for `case`, if any.
pub fn margin_rule(case: Case, hold_ms: u64, latch_ms: u64, r_ms: u64) -> Option<&'static str> {
    let m = MARGIN_MS;
    match case {
        Case::BelowLatch if r_ms + m > latch_ms => Some("R + 500 <= L"),
        Case::BelowLatch if latch_ms + m > hold_ms => Some("L + 500 <= H"),
        Case::AboveLatch if latch_ms + m > r_ms => Some("L + 500 <= R"),
        Case::AboveLatch if r_ms + m > hold_ms => Some("R + 500 <= H"),
        Case::AboveHold if latch_ms + m > hold_ms => Some("L + 500 <= H"),
        Case::AboveHold if r_ms < hold_ms.saturating_add(ABOVE_HOLD_MARGIN_MS) => {
            Some("R >= H + 1000")
        }
        _ => None,
    }
}

/// The verdict of a case before anything is committed, if any (note §8
/// BLOCKED 1, 3, 4): no fence source, a hold over the source's limit, or
/// `(H, L, R)` breaking a §7 margin.
pub fn pre_blocked(
    case: Case,
    have_source: bool,
    source: &str,
    hold_ms: u64,
    latch_ms: u64,
    r_ms: u64,
    limit_ms: Option<u64>,
) -> Option<Verdict> {
    if !have_source {
        return Some(fence_judge::blocked_no_source());
    }
    if let Some(reason) = fence_source::hold_over_limit(source, hold_ms, limit_ms) {
        return Some(Verdict::Blocked(reason));
    }
    margin_rule(case, hold_ms, latch_ms, r_ms).map(|rule| {
        Verdict::Blocked(format!(
            "(H, L, R) = ({hold_ms}, {latch_ms}, {r_ms}) ms breaks the rule {rule} of \
             readiness-latch-design.md §7 for {}; nothing committed",
            case.name()
        ))
    })
}

/// The verdict of a case whose start found the previous case's commit
/// still held in the kernel (note §8 BLOCKED 6).
pub fn blocked_held_by(previous: Case) -> Verdict {
    Verdict::Blocked(format!(
        "the held commit of {} had not flipped when this case started (a commit would get \
         -EBUSY)",
        previous.scenario()
    ))
}

// --- what one case saw ---

/// What the engine gave, as far as frame B is concerned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `DisplayEvent::LatchTimeout` for B.
    LatchTimeout,
    /// `DisplayEvent::Dropped` for B.
    Dropped,
    /// `DisplayEvent::Presented` for B.
    Presented,
    /// `poll_event` failed with `PresentError::UnexpectedLatch` for B.
    UnexpectedLatch,
    /// Any other engine error, or a device loss, as text.
    Error(String),
}

/// One result of `poll_event` that concerns B, with when it was taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    /// The engine tick (ms) of the `advance_time` before the poll.
    pub tick: u64,
    /// Monotonic time it was taken, in nanoseconds.
    pub ns: u64,
    /// Taken before the harness signalled the fence.
    pub before_signal: bool,
    /// What it was.
    pub kind: Kind,
}

/// Classifies one result of `Engine::poll_event` for B (`b`); `None` for
/// what does not concern B (A's events, releases, nothing).
pub fn classify(polled: &Result<Option<DisplayEvent>, Error>, b: SubmissionId) -> Option<Kind> {
    match polled {
        Ok(Some(DisplayEvent::LatchTimeout { submission, .. })) if *submission == b => {
            Some(Kind::LatchTimeout)
        }
        Ok(Some(DisplayEvent::Dropped { submission, .. })) if *submission == b => {
            Some(Kind::Dropped)
        }
        Ok(Some(DisplayEvent::Presented { submission, .. })) if *submission == b => {
            Some(Kind::Presented)
        }
        Ok(Some(DisplayEvent::DeviceLost)) => Some(Kind::Error("device lost".into())),
        Ok(_) => None,
        Err(Error::Present(PresentError::UnexpectedLatch { submission, .. }))
            if *submission == b =>
        {
            Some(Kind::UnexpectedLatch)
        }
        Err(e) => Some(Kind::Error(describe(e))),
    }
}

/// B's readiness when the case ended (`Engine::readiness`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    /// `TimedOut`: the readiness timeout fired.
    TimedOut,
    /// `Failed`.
    Failed,
    /// Still `Pending`.
    Pending,
    /// No token any more (latched, or signalled).
    None,
}

impl After {
    /// From `Engine::readiness`.
    pub fn of(state: Option<ReadinessState>) -> Self {
        match state {
            Some(ReadinessState::TimedOut(_)) => After::TimedOut,
            Some(ReadinessState::Failed(_)) => After::Failed,
            Some(ReadinessState::Pending(_)) => After::Pending,
            None => After::None,
        }
    }

    /// As in the record.
    pub fn word(self) -> &'static str {
        match self {
            After::TimedOut => "TimedOut",
            After::Failed => "Failed",
            After::Pending => "Pending",
            After::None => "none",
        }
    }
}

/// The `sync_file` status of B's fence just before the harness signalled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FenceState {
    /// Still active (status 0).
    Pending,
    /// Already signalled (status 1).
    Signalled,
    /// Already ended with this (negative) status.
    Error(i32),
    /// Could not be read, and why.
    Unknown(String),
}

impl FenceState {
    /// From a `sync_file` status.
    pub fn of_status(status: i32) -> Self {
        match status {
            0 => FenceState::Pending,
            1 => FenceState::Signalled,
            s if s < 0 => FenceState::Error(s),
            s => FenceState::Unknown(format!("status {s}")),
        }
    }

    /// As in the record.
    pub fn word(&self) -> String {
        match self {
            FenceState::Pending => "pending".into(),
            FenceState::Signalled => "signalled".into(),
            FenceState::Error(s) => format!("error({s})"),
            FenceState::Unknown(why) => format!("unknown({why})"),
        }
    }
}

/// Everything the judge looks at for one case. Ticks are engine ticks (ms
/// of the session clock, the values given to `advance_time`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    /// The case.
    pub case: Case,
    /// H.
    pub hold_ms: u64,
    /// L.
    pub latch_ms: u64,
    /// R.
    pub readiness_ms: u64,
    /// The tick `finish_write_pending` used (origin of R).
    pub fwp_tick: u64,
    /// The tick the submission was stamped with (origin of L).
    pub submit_tick: u64,
    /// The tick right after the signal.
    pub signal_tick: u64,
    /// The last tick the engine was polled at.
    pub watched_until_tick: u64,
    /// B's events and errors, in the order taken.
    pub seen: Vec<Seen>,
    /// B's readiness at the end, before `readiness_signalled`.
    pub readiness_after: After,
    /// B's fence just before the signal.
    pub fence_before_signal: FenceState,
    /// The kernel flipped B (the backend's last latch is B's).
    pub kernel_flip: bool,
}

impl Observation {
    fn first(&self, kind: &Kind) -> Option<(usize, &Seen)> {
        self.seen.iter().enumerate().find(|(_, s)| s.kind == *kind)
    }

    fn all(&self, kind: &Kind) -> Vec<(usize, &Seen)> {
        self.seen
            .iter()
            .enumerate()
            .filter(|(_, s)| s.kind == *kind)
            .collect()
    }

    fn first_error(&self) -> Option<&str> {
        self.seen.iter().find_map(|s| match &s.kind {
            Kind::Error(text) => Some(text.as_str()),
            _ => None,
        })
    }

    /// `latch_timeout_reported`: a `LatchTimeout{B}` was taken.
    pub fn latch_timeout_reported(&self) -> bool {
        self.first(&Kind::LatchTimeout).is_some()
    }

    /// `dropped`: a `Dropped{B}` was taken.
    pub fn dropped(&self) -> bool {
        self.first(&Kind::Dropped).is_some()
    }

    /// `latched_after_signal` (engine view): `Presented{B}` after the signal.
    pub fn latched_after_signal(&self) -> bool {
        self.seen
            .iter()
            .any(|s| s.kind == Kind::Presented && !s.before_signal)
    }
}

/// The milliseconds `tick` is past `due`, or `None` if it is before it.
fn late(tick: u64, due: u64) -> Option<u64> {
    tick.checked_sub(due)
}

/// Checks the one `LatchTimeout{B}` that `above-latch` and `above-hold`
/// expect: exactly one, before the signal, within `T_L` of `t_submit + L`.
/// Returns its index in `seen` and how late it was.
fn one_report(obs: &Observation) -> Result<(usize, u64), String> {
    let reports = obs.all(&Kind::LatchTimeout);
    let Some(&(index, first)) = reports.first() else {
        return Err("no LatchTimeout{B} while B was held".into());
    };
    if reports.len() > 1 {
        return Err(format!(
            "LatchTimeout{{B}} reported {} times",
            reports.len()
        ));
    }
    if !first.before_signal {
        return Err("LatchTimeout{B} came after the signal".into());
    }
    let due = obs.submit_tick + obs.latch_ms;
    match late(first.tick, due) {
        Some(ms) if ms <= REPORT_TOLERANCE_MS => Ok((index, ms)),
        Some(ms) => Err(format!(
            "LatchTimeout{{B}} {ms} ms after t_submit+L, over the {REPORT_TOLERANCE_MS} ms \
             tolerance"
        )),
        None => Err(format!(
            "LatchTimeout{{B}} {} ms before t_submit+L",
            due - first.tick
        )),
    }
}

/// F5's judgement of one case (note §8). BLOCKED 5 (the fence had ended
/// before the signal) is judged here; BLOCKED 1, 3, 4 by [`pre_blocked`],
/// 2 and 6 by the run.
pub fn judge(obs: &Observation) -> Verdict {
    match &obs.fence_before_signal {
        FenceState::Signalled => {
            return Verdict::Blocked(
                "the fence had already signalled before the harness signalled it: the \
                 source's own limit fired first"
                    .into(),
            )
        }
        FenceState::Error(status) => {
            return Verdict::Blocked(format!(
                "the fence had already ended with error {status} before the harness \
                 signalled it: the source's own limit fired first"
            ))
        }
        FenceState::Pending | FenceState::Unknown(_) => {}
    }
    match judge_case(obs) {
        Ok(reason) => Verdict::Pass(reason),
        Err(reason) => Verdict::Fail(reason),
    }
}

fn judge_case(obs: &Observation) -> Result<String, String> {
    let presented = obs.first(&Kind::Presented);
    if presented.is_some_and(|(_, p)| p.before_signal) {
        return Err("Presented{B} while the fence was unsignalled (the hold failed)".into());
    }
    if let Some(error) = obs.first_error() {
        return Err(format!("engine error: {error}"));
    }
    let (h, l, r) = (obs.hold_ms, obs.latch_ms, obs.readiness_ms);
    let params = format!("H={h} L={l} R={r}");
    if obs.case.drops() {
        if presented.is_some() {
            return Err(format!(
                "{params}: Presented{{B}} although the readiness timeout should have dropped it"
            ));
        }
        let Some((drop_index, drop)) = obs.first(&Kind::Dropped) else {
            return Err(format!("{params}: no Dropped{{B}} at t_fwp+R"));
        };
        let due = obs.fwp_tick + r;
        let drop_late = match late(drop.tick, due) {
            Some(ms) if ms <= DROP_TOLERANCE_MS => ms,
            Some(ms) => {
                return Err(format!(
                    "{params}: Dropped{{B}} {ms} ms after t_fwp+R, over the \
                     {DROP_TOLERANCE_MS} ms tolerance"
                ))
            }
            None => {
                return Err(format!(
                    "{params}: Dropped{{B}} {} ms before t_fwp+R",
                    due - drop.tick
                ))
            }
        };
        if obs.readiness_after != After::TimedOut {
            return Err(format!(
                "{params}: B's buffers read {} after the drop, not TimedOut",
                obs.readiness_after.word()
            ));
        }
        let report = if obs.case == Case::BelowLatch {
            if obs.latch_timeout_reported() {
                return Err(format!(
                    "{params}: LatchTimeout{{B}} reported although B was dropped before \
                     t_submit+L"
                ));
            }
            "no LatchTimeout{B}".to_string()
        } else {
            let (index, ms) = one_report(obs).map_err(|e| format!("{params}: {e}"))?;
            if index > drop_index {
                return Err(format!("{params}: LatchTimeout{{B}} came after the drop"));
            }
            format!("one LatchTimeout{{B}} at t_submit+L+{ms}ms before the drop")
        };
        let Some((_, unexpected)) = obs.first(&Kind::UnexpectedLatch) else {
            return Err(if obs.kernel_flip {
                format!(
                    "{params}: the kernel flipped B but the engine reported no \
                     UnexpectedLatch{{B}}"
                )
            } else {
                format!(
                    "{params}: no UnexpectedLatch{{B}} and no flip within {AFTER_SIGNAL_MS} \
                     ms after the signal (the kernel did not flip the dropped commit, \
                     against the note's S16)"
                )
            });
        };
        if unexpected.before_signal {
            return Err(format!(
                "{params}: UnexpectedLatch{{B}} before the signal (the dropped commit \
                 flipped while its fence was unsignalled)"
            ));
        }
        let after = unexpected.tick.saturating_sub(obs.signal_tick);
        if after > AFTER_SIGNAL_MS {
            return Err(format!(
                "{params}: UnexpectedLatch{{B}} {after} ms after the signal, over \
                 {AFTER_SIGNAL_MS} ms"
            ));
        }
        return Ok(format!(
            "{params}: Dropped{{B}} at t_fwp+R+{drop_late}ms (buffers TimedOut), {report}, \
             no Presented{{B}}; after the signal the kernel flipped the dropped commit: \
             UnexpectedLatch{{B}} +{after}ms (engine and screen disagree, as the note reads)"
        ));
    }
    // above-hold
    if obs.dropped() {
        return Err(format!("{params}: Dropped{{B}}"));
    }
    let (_, report_late) = one_report(obs).map_err(|e| format!("{params}: {e}"))?;
    let Some((_, p)) = presented else {
        return Err(format!(
            "{params}: no Presented{{B}} within {AFTER_SIGNAL_MS} ms after the signal"
        ));
    };
    let after = p.tick.saturating_sub(obs.signal_tick);
    if after > AFTER_SIGNAL_MS {
        return Err(format!(
            "{params}: Presented{{B}} {after} ms after the signal, over {AFTER_SIGNAL_MS} ms"
        ));
    }
    if p.tick >= obs.fwp_tick + r {
        return Err(format!(
            "{params}: Presented{{B}} at or after t_fwp+R ({} ms past it)",
            p.tick - (obs.fwp_tick + r)
        ));
    }
    if obs.first(&Kind::UnexpectedLatch).is_some() {
        return Err(format!("{params}: UnexpectedLatch{{B}}"));
    }
    let until = obs.fwp_tick + r + DROP_TOLERANCE_MS;
    if obs.watched_until_tick < until {
        return Err(format!(
            "{params}: watched only until t_fwp+R+{} ms, not t_fwp+R+{DROP_TOLERANCE_MS}",
            obs.watched_until_tick.saturating_sub(obs.fwp_tick + r)
        ));
    }
    Ok(format!(
        "{params}: one LatchTimeout{{B}} at t_submit+L+{report_late}ms while held, no drop up \
         to t_fwp+R+{DROP_TOLERANCE_MS}ms, Presented{{B}} +{after}ms after the signal \
         (engine and screen agree)"
    ))
}

// --- the board run ---

/// `drm-harness readiness-latch`: prints the harness record, runs the three
/// cases and returns `(passed, failed, blocked)`. An error only when the
/// trace file cannot be opened (exit 2).
pub fn main(
    options: &Options,
    fo: &FenceOptions,
    timeouts: &Timeouts,
    device: &Path,
    trace_file: Option<&Path>,
    args: &[String],
) -> Result<(u32, u32, u32), String> {
    if let Err(error) = crate::stop::install() {
        eprintln!("drm-harness: cannot handle SIGTERM: {error}");
    }
    if let Some(path) = trace_file {
        crate::trace::enable(path)?;
    }
    Record::new("harness")
        .field("version", env!("CARGO_PKG_VERSION"))
        .field("scenario", NAME)
        .field("args", args.join(" "))
        .emit();
    let counts = run(options, fo, timeouts, device);
    crate::trace::flush();
    Ok(counts)
}

/// Runs the three cases on one session and prints their verdicts.
pub fn run(
    options: &Options,
    fo: &FenceOptions,
    timeouts: &Timeouts,
    device: &Path,
) -> (u32, u32, u32) {
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    let (choice, source) = fences::open_source(fo.requested, &mounts);
    println!("{}", fence_source::source_line(&choice));
    fences::source_info(source.as_deref());
    fences::source_record(&choice, source.as_deref());
    match fence_caps::probe(device) {
        Ok(topology) => {
            for line in fence_caps::lines(&fence_caps::caps(&topology)) {
                println!("{line}");
            }
        }
        Err(error) => Record::new("fence_probe")
            .field("device", device.display())
            .field("error", error)
            .emit(),
    }
    let mut guard = source.map(FenceGuard::new);
    let limit = guard.as_ref().and_then(FenceGuard::hold_limit_ms);
    let source_name = fences::source_name(&choice);
    let t = timeouts.resolved(fo.hold_ms, source_name, limit);
    Record::new("readiness_latch_params")
        .field("source", source_name)
        .field("hold_ms", fo.hold_ms)
        .field("latch_timeout_ms", fo.latch_below_ms)
        .field(
            "readiness_timeout_ms",
            list([t.below_latch, t.above_latch, t.above_hold]),
        )
        .field("above_hold_default", t.above_hold_default)
        .field_opt("hold_limit_ms", limit)
        .field("margin_ms", MARGIN_MS)
        .field("drop_tolerance_ms", DROP_TOLERANCE_MS)
        .field("report_tolerance_ms", REPORT_TOLERANCE_MS)
        .emit();
    let mut session: Option<Session> = None;
    let mut previous: Option<Case> = None;
    let (mut passed, mut failed, mut blocked) = (0, 0, 0);
    for case in Case::ALL {
        let r = t.for_case(case);
        let held = previous.filter(|_| {
            session
                .as_ref()
                .is_some_and(|s| s.engine.backend().pending_latch(s.output).is_some())
        });
        let pre = pre_blocked(
            case,
            guard.is_some(),
            source_name,
            fo.hold_ms,
            fo.latch_below_ms,
            r,
            limit,
        )
        .or_else(|| held.map(blocked_held_by));
        let name = case.scenario();
        if fo.frame_layers != FrameLayers::Two {
            Record::new("fence_frame_layers")
                .field("scenario", &name)
                .field("layers", fo.frame_layers.count())
                .emit();
        }
        let end = match pre {
            Some(verdict) => FenceEnd {
                verdict,
                cut_off: false,
            },
            None => fences::end_of(
                &name,
                run_one(
                    case,
                    options,
                    fo,
                    r,
                    &mut session,
                    guard.as_mut(),
                    source_name,
                ),
            ),
        };
        println!("{}", fence_judge::verdict_line(&name, &end.verdict));
        match end.verdict {
            Verdict::Pass(_) => passed += 1,
            Verdict::Fail(_) => failed += 1,
            Verdict::Blocked(_) => blocked += 1,
        }
        if end.cut_off || crate::stop::requested() {
            break;
        }
        previous = Some(case);
    }
    if let Some(guard) = guard.as_mut() {
        let result = guard.finish();
        if let Some(s) = session.as_mut() {
            fences::settle(s);
        }
        Record::new("fence_cleanup")
            .field("signalled_to", guard.last_point())
            .field(
                "result",
                result.map_or_else(|e| e.to_string(), |()| "ok".to_string()),
            )
            .emit();
    }
    // The session closes before the guard: every fence is signalled.
    drop(session);
    (passed, failed, blocked)
}

/// One case on the run's session (opened here if it is not yet). The
/// timeouts are turned off and every fence signalled afterwards, on every
/// path, and a commit still held is given time to flip.
fn run_one(
    case: Case,
    options: &Options,
    fo: &FenceOptions,
    r: u64,
    session: &mut Option<Session>,
    guard: Option<&mut FenceGuard>,
    source: &str,
) -> Result<Verdict, String> {
    if session.is_none() {
        *session = Some(Session::open(options, NAME)?);
    }
    let Some(s) = session.as_mut() else {
        return Err("no session".into());
    };
    let Some(g) = guard else {
        return Ok(fence_judge::blocked_no_source());
    };
    let result = run_case(
        s,
        g,
        case,
        fo.hold_ms,
        fo.latch_below_ms,
        r,
        source,
        fo.frame_layers,
    );
    s.engine.set_latch_timeout(None);
    s.engine.set_readiness_timeout(None);
    let cleanup = g.finish();
    fences::settle(s);
    match (result, cleanup) {
        (Ok(_), Err(error)) => Err(format!("signal the fence source at the end: {error}")),
        (result, _) => result,
    }
}

/// Frame B, committed through the readiness API.
struct Committed {
    submission: SubmissionId,
    fwp_tick: u64,
    fwp_ns: u64,
    submit_tick: u64,
    commit_ns: u64,
}

/// Hands B's buffers over with `token` and commits B. The engine is told
/// the time right before `finish_write_pending` (origin of R) and right
/// before the commit (origin of L). `Ok(Err(id))`: plane `id` lacks
/// `IN_FENCE_FD`, nothing committed.
fn commit_b(
    s: &mut Session,
    p: &Pictures,
    name: &str,
    token: ReadyToken,
) -> Result<Result<Committed, u32>, String> {
    for &b in &p.b_buffers {
        s.engine
            .begin_write(b)
            .map_err(|e| format!("begin_write B: {}", describe(&e)))?;
    }
    let fwp_tick = s.tick();
    let fwp_ns = now_ns();
    for &b in &p.b_buffers {
        s.engine
            .finish_write_pending(b, token)
            .map_err(|e| format!("finish_write_pending B: {}", describe(&e)))?;
    }
    let frame = s.frame(&p.b_layers);
    let plan = s
        .engine
        .validate(&frame)
        .map_err(|e| format!("validate B: {}", describe(&e)))?;
    s.print_plan(&format!("{name}-b"), &p.b_layers, &plan);
    if let Some(id) = fences::missing_in_fence(s, &plan) {
        return Ok(Err(id));
    }
    let submit_tick = s.tick();
    let frame = s.frame(&p.b_layers);
    let submission = s
        .engine
        .commit(&frame, &plan)
        .map_err(|e| format!("commit B: {}", describe(&e)))?;
    let commit_ns = now_ns();
    Record::new("commit")
        .field("step", format!("{name}-b"))
        .field("submission", submission.0)
        .field("fenced", "yes")
        .field("planes", list(planes_of(&plan)))
        .emit();
    Ok(Ok(Committed {
        submission,
        fwp_tick,
        fwp_ns,
        submit_tick,
        commit_ns,
    }))
}

/// Polls the engine in rounds until `until` or `done`: each round tells the
/// engine the time, then takes every result of `poll_event`, errors
/// included (an error does not end the round: the backend event that
/// caused it is consumed). B's are added to `seen`. Returns the last tick.
fn watch(
    s: &mut Session,
    b: SubmissionId,
    until: Instant,
    before_signal: bool,
    seen: &mut Vec<Seen>,
    done: impl Fn(&[Seen]) -> bool,
) -> Result<u64, String> {
    loop {
        crate::stop::check()?;
        let tick = s.tick();
        for _ in 0..POLL_ROUND {
            let polled = s.engine.poll_event();
            let ns = now_ns();
            let empty = matches!(polled, Ok(None));
            if let Some(kind) = classify(&polled, b) {
                seen.push(Seen {
                    tick,
                    ns,
                    before_signal,
                    kind,
                });
            }
            if empty {
                break;
            }
        }
        let now = Instant::now();
        if done(seen) || now >= until {
            return Ok(tick);
        }
        s.wait((until - now).min(POLL))?;
    }
}

/// The status of B's fence through a duplicate of its `sync_file`.
fn fence_state(probe: Option<&OwnedFd>) -> FenceState {
    let Some(fd) = probe else {
        return FenceState::Unknown("no duplicate".into());
    };
    match composition_fd::sync_file::file_info(fd.as_fd()) {
        Ok(info) => FenceState::of_status(info.status),
        Err(error) => FenceState::Unknown(format!("SYNC_IOC_FILE_INFO: {error}")),
    }
}

/// One case: frame A, fenced frame B held H with L and R set, signal,
/// then the engine and the kernel after it.
#[allow(clippy::too_many_arguments)]
fn run_case(
    s: &mut Session,
    g: &mut FenceGuard,
    case: Case,
    hold_ms: u64,
    latch_ms: u64,
    r: u64,
    source: &str,
    layers: FrameLayers,
) -> Result<Verdict, String> {
    let name = case.scenario();
    // Fresh A and B buffers each case: B's of a previous case may still be
    // on screen.
    let p = fences::setup_layers(s, &name, layers)?;
    if let Some(verdict) = fences::blocked_frame_a(s, &p, layers) {
        return Ok(verdict);
    }
    // A's events, so that the loop below starts from an empty queue.
    s.drain()?;
    s.engine.backend_mut().take_failures().for_each(drop);
    s.engine.set_latch_timeout(Some(latch_ms));
    s.engine.set_readiness_timeout(Some(r));
    let (point, fence) = fences::new_fence(g)?;
    let create_ns = now_ns();
    let probe = fence.try_clone().ok();
    let token = s.engine.backend_mut().import_fence(fence);
    let c = match commit_b(s, &p, &name, token) {
        Ok(Ok(c)) => c,
        other => {
            // Nothing waits on the token: let the backend close its descriptors.
            let _ = s.engine.readiness_failed(token);
            return match other {
                Ok(Err(id)) => Ok(fence_judge::blocked_missing_plane(id)),
                Err(e) => Err(e),
                Ok(Ok(_)) => unreachable!(),
            };
        }
    };
    let b = c.submission;
    let mut seen = Vec::new();
    fences::step(&format!("{name}-start"), A_EXPECT);
    let hold_end = Instant::now() + Duration::from_millis(hold_ms);
    watch(s, b, hold_end, true, &mut seen, |_| false)?;
    fences::step(&format!("{name}-end"), A_EXPECT);
    let fence_before_signal = fence_state(probe.as_ref());
    drop(probe);
    let signal_ns = fences::signal_now(g, &name, case.number(), b, point)?;
    let signal_tick = s.tick();
    let expect = if case.drops() {
        "frame B (the engine says A)"
    } else {
        B_EXPECT
    };
    fences::step(&format!("{name}-signalled"), expect);
    let window = if case.drops() {
        AFTER_SIGNAL_MS
    } else {
        // Up to t_fwp + R + T (one poll period more, so that the last
        // tick is past it), at least the 1000 ms after the signal.
        (c.fwp_tick + r + DROP_TOLERANCE_MS + POLL.as_millis() as u64)
            .saturating_sub(signal_tick)
            .max(AFTER_SIGNAL_MS)
    };
    let drops = case.drops();
    let watched_until_tick = watch(
        s,
        b,
        Instant::now() + Duration::from_millis(window),
        false,
        &mut seen,
        |seen| {
            drops
                && seen
                    .iter()
                    .any(|e| matches!(e.kind, Kind::UnexpectedLatch | Kind::Presented))
        },
    )?;
    let readiness_after = After::of(s.engine.readiness(p.b_buffers[0]));
    let signalled_after = s.engine.readiness_signalled(token);
    let flip = s
        .engine
        .backend()
        .last_latch(s.output)
        .filter(|l| l.submission == b);
    let backend_logged = s
        .engine
        .backend_mut()
        .take_failures()
        .any(|f| matches!(f, DrmFailure::LatchTimeout { submission, .. } if submission == b));
    let obs = Observation {
        case,
        hold_ms,
        latch_ms,
        readiness_ms: r,
        fwp_tick: c.fwp_tick,
        submit_tick: c.submit_tick,
        signal_tick,
        watched_until_tick,
        seen,
        readiness_after,
        fence_before_signal,
        kernel_flip: flip.is_some(),
    };
    let at = |kind: &Kind| obs.first(kind).map(|(_, s)| s.clone());
    let tick_of = |seen: &Option<Seen>| seen.as_ref().map(|s| s.tick);
    let ns_of = |seen: &Option<Seen>| seen.as_ref().map(|s| s.ns);
    let report = at(&Kind::LatchTimeout);
    let dropped = at(&Kind::Dropped);
    let presented = at(&Kind::Presented);
    let unexpected = at(&Kind::UnexpectedLatch);
    let none = |v: Option<u64>| v.map_or_else(|| "none".to_string(), |v| v.to_string());
    Record::new("readiness_latch")
        .field("case", case.name())
        .field("hold_ms", hold_ms)
        .field("latch_timeout_ms", latch_ms)
        .field("readiness_timeout_ms", r)
        .field("source", source)
        .field("submission", b.0)
        .field("create_ns", create_ns)
        .field("fwp_tick", c.fwp_tick)
        .field("fwp_ns", c.fwp_ns)
        .field("submit_tick", c.submit_tick)
        .field("commit_ns", c.commit_ns)
        .field("latch_timeout_tick", none(tick_of(&report)))
        .field("latch_timeout_ns", none(ns_of(&report)))
        .field("latch_timeouts", obs.all(&Kind::LatchTimeout).len())
        .field("dropped_tick", none(tick_of(&dropped)))
        .field("dropped_ns", none(ns_of(&dropped)))
        .field(
            "drop_reason",
            if dropped.is_some() {
                "replaced"
            } else {
                "none"
            },
        )
        .field("readiness_after", readiness_after.word())
        .field("fence_state_before_signal", obs.fence_before_signal.word())
        .field("signal_ns", signal_ns)
        .field("signal_tick", signal_tick)
        .field("presented_tick", none(tick_of(&presented)))
        .field("presented_ns", none(ns_of(&presented)))
        .field("unexpected_latch_tick", none(tick_of(&unexpected)))
        .field("unexpected_latch_ns", none(ns_of(&unexpected)))
        .field("flip_sequence", none(flip.map(|l| u64::from(l.sequence))))
        .field(
            "flip_timestamp_ns",
            none(flip.map(|l| u64::try_from(l.timestamp.as_nanos()).unwrap_or(u64::MAX))),
        )
        .field("watched_until_tick", watched_until_tick)
        .field("readiness_signalled_after", signalled_after)
        .field("latch_timeout_reported", obs.latch_timeout_reported())
        .field("dropped", obs.dropped())
        .field("latched_after_signal", obs.latched_after_signal())
        .field("kernel_flip", obs.kernel_flip)
        .field("backend_latch_timeout_logged", backend_logged)
        .field("screen", "unobserved")
        .emit();
    Ok(judge(&obs))
}

#[cfg(test)]
mod tests {
    use super::*;

    use composition_core::{
        BackendError, BackendEvent, BufferId, BufferInfo, Capabilities, DisplayBackend, Engine,
        FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, Plan, PlaneCaps,
        PlaneId, PlaneKind, Rect, Size, Zpos,
    };
    use composition_fake::FakeBackend;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    // --- the flag and its defaults ---

    #[test]
    fn readiness_latch_flag_parses_one_to_three_values() {
        assert_eq!(
            parse_flag("1500,4000,7000"),
            Ok([Some(1500), Some(4000), Some(7000)])
        );
        assert_eq!(parse_flag("1000"), Ok([Some(1000), None, None]));
        assert_eq!(parse_flag(",,9000"), Ok([None, None, Some(9000)]));
        assert_eq!(parse_flag("1000,,"), Ok([Some(1000), None, None]));
        assert!(parse_flag("1,2,3,4").unwrap_err().contains("at most three"));
        assert!(parse_flag("1,x").unwrap_err().contains("not a number: x"));
        assert!(parse_flag("-5").is_err());
    }

    #[test]
    fn readiness_latch_defaults_follow_the_design_note() {
        // H 5000, L 2500 (kbase-kcpu, v3d): 1500, 4000, 7000.
        let t = Timeouts::new(5000, 2500, None).unwrap();
        assert_eq!(
            (t.below_latch, t.above_latch, t.above_hold),
            (1500, 4000, 7000)
        );
        assert!(t.above_hold_default);
        for case in Case::ALL {
            assert_eq!(margin_rule(case, 5000, 2500, t.for_case(case)), None);
        }
        assert_eq!(t.resolved(5000, "v3d", Some(10000)).above_hold, 7000);
        assert_eq!(t.resolved(5000, "kbase-kcpu", Some(9000)).above_hold, 7000);
        // H 3000, L 1500 (panthor): 1000, 2000, and 4500 once the 4000 ms
        // limit is known (note §7: R <= 4500).
        let t = Timeouts::new(3000, 1500, None).unwrap();
        assert_eq!(
            (t.below_latch, t.above_latch, t.above_hold),
            (1000, 2000, 5000)
        );
        let r = t.resolved(3000, "panthor", Some(4000));
        assert_eq!(
            (r.below_latch, r.above_latch, r.above_hold),
            (1000, 2000, 4500)
        );
        for case in Case::ALL {
            assert_eq!(margin_rule(case, 3000, 1500, r.for_case(case)), None);
        }
        // Never below H + 1000, and given values are kept.
        let t = Timeouts::new(4000, 2000, None).unwrap();
        assert_eq!(t.resolved(4000, "panthor", Some(4000)).above_hold, 5000);
        let t = Timeouts::new(3000, 1500, Some([None, None, Some(6000)])).unwrap();
        assert!(!t.above_hold_default);
        assert_eq!(t.resolved(3000, "panthor", Some(4000)).above_hold, 6000);
        // No limit: the default stays.
        assert_eq!(recommended_max_ms("sw_sync", None), None);
        let t = Timeouts::new(5000, 2500, None).unwrap();
        assert_eq!(t.resolved(5000, "sw_sync", None).above_hold, 7000);
    }

    #[test]
    fn readiness_latch_refuses_bad_orderings() {
        let bad = [
            ((5000, 2500), [Some(2500), None, None], "below-latch"),
            ((5000, 2500), [Some(3000), None, None], "below-latch"),
            ((5000, 2500), [Some(0), None, None], "below-latch"),
            ((5000, 2500), [None, Some(2500), None], "above-latch"),
            ((5000, 2500), [None, Some(2000), None], "above-latch"),
            ((5000, 2500), [None, Some(5000), None], "above-latch"),
            ((5000, 2500), [None, None, Some(5000)], "above-hold"),
            ((5000, 2500), [None, None, Some(4000)], "above-hold"),
        ];
        for ((h, l), given, case) in bad {
            let error = Timeouts::new(h, l, Some(given)).unwrap_err();
            assert!(error.starts_with("--readiness-timeout-ms: "), "{error}");
            assert!(error.contains(case), "{error}");
        }
        // A default that breaks the ordering is refused too, and named.
        let error = Timeouts::new(1000, 500, None).unwrap_err();
        assert!(error.contains("(the default)"), "{error}");
    }

    #[test]
    fn readiness_latch_command_line_registration() {
        // Through the harness's own parser: bad orderings exit 2 (an Err).
        let ok = crate::parse(&args(
            "readiness-latch --fence-source panthor --hold-ms 3000 \
             --readiness-timeout-ms 1000,2000,4500",
        ));
        match ok {
            Ok(crate::Command::ReadinessLatch(_, fo, t, _, _)) => {
                assert_eq!(fo.hold_ms, 3000);
                assert_eq!(fo.latch_below_ms, 1500);
                assert_eq!(
                    (t.below_latch, t.above_latch, t.above_hold),
                    (1000, 2000, 4500)
                );
            }
            Ok(_) => panic!("not the readiness-latch command"),
            Err(e) => panic!("{e}"),
        }
        let err = crate::parse(&args(
            "readiness-latch --hold-ms 3000 --latch-timeout-ms 1500 \
             --readiness-timeout-ms 2000",
        ))
        .err()
        .unwrap();
        assert!(err.contains("below-latch"), "{err}");
        let err = crate::parse(&args("fence-timeout --readiness-timeout-ms 1000"))
            .err()
            .unwrap();
        assert!(
            err.contains("--readiness-timeout-ms is for readiness-latch"),
            "{err}"
        );
        // Not part of the fences group.
        assert!(!fences::selected(fences::GROUP).contains(&NAME));
        assert!(!fences::is_fence_scenario(NAME));
        let help = crate::usage();
        assert!(help.contains("readiness-latch"));
        assert!(help.contains("--readiness-timeout-ms"));
    }

    #[test]
    fn readiness_latch_frame_layers_and_vendor_sources_parse() {
        let layers = |text: &str| match crate::parse(&args(text)) {
            Ok(crate::Command::ReadinessLatch(_, fo, _, _, _)) => fo.frame_layers,
            Ok(_) => panic!("not the readiness-latch command: {text}"),
            Err(e) => panic!("{text}: {e}"),
        };
        assert_eq!(layers("readiness-latch"), FrameLayers::Two);
        assert_eq!(layers("readiness-latch --frame-layers 2"), FrameLayers::Two);
        assert_eq!(layers("readiness-latch --frame-layers 1"), FrameLayers::One);
        assert_eq!(
            layers("readiness-latch --frame-layers=1 --fence-source galcore"),
            FrameLayers::One
        );
        for source in ["galcore", "pvr-sw"] {
            let text = format!(
                "readiness-latch --fence-source {source} --hold-ms 6000 \
                 --latch-timeout-ms 3000 --frame-layers 1"
            );
            match crate::parse(&args(&text)) {
                Ok(crate::Command::ReadinessLatch(_, fo, _, _, _)) => {
                    assert_eq!(
                        fo.requested,
                        fence_source::Requested::parse(source).unwrap()
                    );
                    assert_eq!(fo.frame_layers, FrameLayers::One);
                }
                _ => panic!("{text}"),
            }
        }
        let err = crate::parse(&args("readiness-latch --frame-layers 3"))
            .err()
            .unwrap();
        assert!(err.contains("--frame-layers"), "{err}");
        assert!(crate::usage().contains("readiness-latch"));
        // Other non-fence scenarios still refuse it.
        assert!(crate::parse(&args("two-planes --frame-layers 1")).is_err());
    }

    // --- BLOCKED before anything is committed ---

    #[test]
    fn readiness_latch_pre_blocked_rules() {
        assert_eq!(
            pre_blocked(Case::BelowLatch, false, "none", 5000, 2500, 1500, None),
            Some(fence_judge::blocked_no_source())
        );
        let Some(Verdict::Blocked(reason)) = pre_blocked(
            Case::AboveLatch,
            true,
            "panthor",
            4500,
            2250,
            3500,
            Some(4000),
        ) else {
            panic!("panthor 4500 ms not blocked");
        };
        assert!(reason.contains("holds up to 4000 ms"), "{reason}");
        let Some(Verdict::Blocked(reason)) = pre_blocked(
            Case::BelowLatch,
            true,
            "v3d",
            12000,
            6000,
            1000,
            Some(10000),
        ) else {
            panic!("v3d 12000 ms not blocked");
        };
        assert!(reason.contains("holds up to 10000 ms"), "{reason}");
        let cases = [
            (Case::BelowLatch, 5000, 2500, 2200, "R + 500 <= L"),
            (Case::BelowLatch, 2800, 2500, 1500, "L + 500 <= H"),
            (Case::AboveLatch, 5000, 2500, 2800, "L + 500 <= R"),
            (Case::AboveLatch, 5000, 2500, 4700, "R + 500 <= H"),
            (Case::AboveHold, 2800, 2500, 4000, "L + 500 <= H"),
            (Case::AboveHold, 5000, 2500, 5900, "R >= H + 1000"),
        ];
        for (case, h, l, r, rule) in cases {
            let Some(Verdict::Blocked(reason)) =
                pre_blocked(case, true, "v3d", h, l, r, Some(10000))
            else {
                panic!("{case:?} {h} {l} {r} not blocked");
            };
            assert!(reason.contains(rule), "{reason}");
            assert!(reason.contains("nothing committed"), "{reason}");
        }
        assert_eq!(
            pre_blocked(Case::AboveHold, true, "v3d", 5000, 2500, 6000, Some(10000)),
            None
        );
        let Verdict::Blocked(reason) = blocked_held_by(Case::BelowLatch) else {
            panic!();
        };
        assert!(reason.contains("readiness-latch-below-latch"), "{reason}");
    }

    // --- the judge against hand-made observations ---

    fn seen(tick: u64, before_signal: bool, kind: Kind) -> Seen {
        Seen {
            tick,
            ns: tick * 1_000_000,
            before_signal,
            kind,
        }
    }

    /// What the note expects for `case` with H 5000, L 2500 and the default
    /// R, t_fwp 1000, t_submit 1003, signal at 6010.
    fn expected(case: Case) -> Observation {
        let (fwp, submit, signal) = (1000, 1003, 6010);
        let (r, events, after) = match case {
            Case::BelowLatch => (
                1500,
                vec![
                    seen(fwp + 1500 + 12, true, Kind::Dropped),
                    seen(signal + 25, false, Kind::UnexpectedLatch),
                ],
                After::TimedOut,
            ),
            Case::AboveLatch => (
                4000,
                vec![
                    seen(submit + 2500 + 8, true, Kind::LatchTimeout),
                    seen(fwp + 4000 + 15, true, Kind::Dropped),
                    seen(signal + 25, false, Kind::UnexpectedLatch),
                ],
                After::TimedOut,
            ),
            Case::AboveHold => (
                7000,
                vec![
                    seen(submit + 2500 + 8, true, Kind::LatchTimeout),
                    seen(signal + 25, false, Kind::Presented),
                ],
                After::None,
            ),
        };
        Observation {
            case,
            hold_ms: 5000,
            latch_ms: 2500,
            readiness_ms: r,
            fwp_tick: fwp,
            submit_tick: submit,
            signal_tick: signal,
            watched_until_tick: if case == Case::AboveHold {
                fwp + r + 120
            } else {
                signal + 25
            },
            seen: events,
            readiness_after: after,
            fence_before_signal: FenceState::Pending,
            kernel_flip: true,
        }
    }

    fn fails_with(obs: &Observation, text: &str) {
        match judge(obs) {
            Verdict::Fail(reason) => assert!(reason.contains(text), "{reason}"),
            other => panic!("expected FAIL with {text:?}, got {other:?}"),
        }
    }

    #[test]
    fn readiness_latch_judge_passes_what_the_note_reads() {
        for case in Case::ALL {
            let verdict = judge(&expected(case));
            assert!(matches!(verdict, Verdict::Pass(_)), "{case:?}: {verdict:?}");
            let line = fence_judge::verdict_line(&case.scenario(), &verdict);
            assert!(
                line.starts_with(&format!("VERDICT readiness-latch-{} PASS ", case.name())),
                "{line}"
            );
        }
        let Verdict::Pass(reason) = judge(&expected(Case::BelowLatch)) else {
            panic!();
        };
        assert!(reason.contains("disagree"), "{reason}");
        let Verdict::Pass(reason) = judge(&expected(Case::AboveHold)) else {
            panic!();
        };
        assert!(reason.contains("agree"), "{reason}");
    }

    #[test]
    fn readiness_latch_judge_fails_below_latch() {
        let base = expected(Case::BelowLatch);
        let mut o = base.clone();
        o.seen.insert(0, seen(1600, true, Kind::LatchTimeout));
        fails_with(&o, "LatchTimeout{B} reported although");
        let mut o = base.clone();
        o.seen.retain(|s| s.kind != Kind::Dropped);
        fails_with(&o, "no Dropped{B}");
        let mut o = base.clone();
        o.seen[0].tick = base.fwp_tick + 1500 + 101;
        fails_with(&o, "over the 100 ms tolerance");
        let mut o = base.clone();
        o.seen[0].tick = base.fwp_tick + 1400;
        fails_with(&o, "before t_fwp+R");
        let mut o = base.clone();
        o.readiness_after = After::Pending;
        fails_with(&o, "not TimedOut");
        let mut o = base.clone();
        o.seen[1].kind = Kind::Presented;
        fails_with(&o, "Presented{B} although");
        let mut o = base.clone();
        o.seen.pop();
        o.kernel_flip = false;
        fails_with(&o, "no UnexpectedLatch{B} and no flip");
        let mut o = base.clone();
        o.seen.pop();
        fails_with(&o, "the kernel flipped B but");
        let mut o = base.clone();
        o.seen[1].tick = base.signal_tick + 1001;
        fails_with(&o, "after the signal, over 1000 ms");
        let mut o = base.clone();
        o.seen
            .push(seen(6100, false, Kind::Error("Backend(Busy)".into())));
        fails_with(&o, "engine error: Backend(Busy)");
    }

    #[test]
    fn readiness_latch_judge_fails_above_latch() {
        let base = expected(Case::AboveLatch);
        let mut o = base.clone();
        o.seen.remove(0);
        fails_with(&o, "no LatchTimeout{B}");
        let mut o = base.clone();
        o.seen.insert(1, seen(3600, true, Kind::LatchTimeout));
        fails_with(&o, "reported 2 times");
        let mut o = base.clone();
        // Both in one poll round, the drop taken first.
        o.readiness_ms = 2510;
        o.seen[0] = seen(3510, true, Kind::Dropped);
        o.seen[1] = seen(3510, true, Kind::LatchTimeout);
        fails_with(&o, "LatchTimeout{B} came after the drop");
        let mut o = base.clone();
        o.seen[0].tick = base.submit_tick + 2500 + 150;
        fails_with(&o, "after t_submit+L, over");
        let mut o = base.clone();
        o.seen[1].tick = base.fwp_tick + 4000 + 300;
        fails_with(&o, "over the 100 ms tolerance");
        let mut o = base.clone();
        o.seen.pop();
        o.kernel_flip = false;
        fails_with(&o, "no flip");
        let mut o = base.clone();
        o.seen.push(seen(6100, false, Kind::Presented));
        fails_with(&o, "Presented{B} although");
    }

    #[test]
    fn readiness_latch_judge_fails_above_hold() {
        let base = expected(Case::AboveHold);
        let mut o = base.clone();
        o.seen[1].before_signal = true;
        o.seen[1].tick = 5000;
        fails_with(&o, "while the fence was unsignalled");
        let mut o = base.clone();
        o.seen.push(seen(8000, false, Kind::Dropped));
        fails_with(&o, "Dropped{B}");
        let mut o = base.clone();
        o.seen.pop();
        fails_with(&o, "no Presented{B} within 1000 ms");
        let mut o = base.clone();
        o.seen[1].tick = base.signal_tick + 1200;
        fails_with(&o, "over 1000 ms");
        let mut o = base.clone();
        o.seen.remove(0);
        fails_with(&o, "no LatchTimeout{B}");
        let mut o = base.clone();
        o.seen.insert(1, seen(5000, true, Kind::LatchTimeout));
        fails_with(&o, "reported 2 times");
        let mut o = base.clone();
        o.seen.push(seen(6100, false, Kind::UnexpectedLatch));
        fails_with(&o, "UnexpectedLatch{B}");
        let mut o = base.clone();
        o.readiness_ms = 6500;
        o.fwp_tick = 1000;
        o.seen[1].tick = 7600;
        o.signal_tick = 7000;
        o.watched_until_tick = 9000;
        fails_with(&o, "at or after t_fwp+R");
        let mut o = base.clone();
        o.watched_until_tick = base.fwp_tick + base.readiness_ms + 50;
        fails_with(&o, "watched only until");
    }

    #[test]
    fn readiness_latch_judge_blocks_a_fence_that_ended_first() {
        for case in Case::ALL {
            let mut o = expected(case);
            o.fence_before_signal = FenceState::Error(-110);
            let Verdict::Blocked(reason) = judge(&o) else {
                panic!("{case:?} not blocked");
            };
            assert!(reason.contains("error -110"), "{reason}");
            o.fence_before_signal = FenceState::Signalled;
            assert!(matches!(judge(&o), Verdict::Blocked(_)));
            // A status that could not be read does not block.
            o.fence_before_signal = FenceState::Unknown("EINVAL".into());
            assert!(matches!(judge(&o), Verdict::Pass(_)));
        }
        assert_eq!(FenceState::of_status(0), FenceState::Pending);
        assert_eq!(FenceState::of_status(1), FenceState::Signalled);
        assert_eq!(FenceState::of_status(-62), FenceState::Error(-62));
        assert_eq!(FenceState::of_status(-62).word(), "error(-62)");
    }

    #[test]
    fn readiness_latch_classifies_only_b() {
        let out = OutputId(0);
        let b = SubmissionId(7);
        let a = SubmissionId(6);
        let event = |e: DisplayEvent| -> Result<Option<DisplayEvent>, Error> { Ok(Some(e)) };
        assert_eq!(
            classify(
                &event(DisplayEvent::LatchTimeout {
                    output: out,
                    submission: b
                }),
                b
            ),
            Some(Kind::LatchTimeout)
        );
        assert_eq!(
            classify(
                &event(DisplayEvent::Presented {
                    output: out,
                    submission: a
                }),
                b
            ),
            None
        );
        assert_eq!(classify(&Ok(None), b), None);
        let unexpected = |s| {
            Err(Error::Present(PresentError::UnexpectedLatch {
                output: out,
                submission: s,
            }))
        };
        assert_eq!(classify(&unexpected(b), b), Some(Kind::UnexpectedLatch));
        assert!(matches!(classify(&unexpected(a), b), Some(Kind::Error(_))));
    }

    // --- the engine with a fake backend that waits for readiness ---

    const OUT: OutputId = OutputId(0);
    const FULL: Rect = Rect::new(0, 0, 640, 480);
    const A: BufferId = BufferId(1);
    const B: BufferId = BufferId(2);
    const TOKEN: ReadyToken = ReadyToken(9);
    /// The simulation's poll period, as the harness's.
    const STEP: u64 = 20;

    /// The fake, but like the DRM backend (note S11): a readiness failure
    /// closes nothing in the "kernel", so the commit stays pending there
    /// and flips once its token signals.
    struct KernelLike(FakeBackend);

    impl DisplayBackend for KernelLike {
        fn capabilities(&mut self, caps: &mut Capabilities) {
            self.0.capabilities(caps)
        }
        fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
            self.0.check(frame, plan)
        }
        fn commit(
            &mut self,
            submission: SubmissionId,
            frame: &Frame<'_>,
            plan: &Plan,
        ) -> Result<(), BackendError> {
            self.0.commit(submission, frame, plan)
        }
        fn poll_event(&mut self) -> Option<BackendEvent> {
            self.0.poll_event()
        }
        fn waits_for_readiness(&self) -> bool {
            self.0.waits_for_readiness()
        }
        fn set_readiness(
            &mut self,
            buffer: BufferId,
            token: ReadyToken,
        ) -> Result<(), BackendError> {
            self.0.set_readiness(buffer, token)
        }
        fn clear_readiness(&mut self, buffer: BufferId) {
            self.0.clear_readiness(buffer)
        }
        fn readiness_failed(&mut self, _token: ReadyToken) {
            // The kernel keeps its own reference to the fence (S12).
        }
    }

    fn caps() -> Capabilities {
        let mut caps = Capabilities::default();
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: Size::new(640, 480),
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(1),
            kind: PlaneKind::Primary,
            outputs: 1,
            zpos: Zpos::Fixed(0),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
        caps
    }

    fn engine() -> Engine<KernelLike> {
        let mut fake = FakeBackend::new(caps());
        fake.set_waits_for_readiness(true);
        let mut e = Engine::new(KernelLike(fake));
        for buffer in [A, B] {
            let info = BufferInfo {
                size: Size::new(640, 480),
                format: PixelFormat::XRGB8888,
                modifier: Modifier::LINEAR,
            };
            e.register_buffer(buffer, info).unwrap();
        }
        e
    }

    fn show(e: &mut Engine<KernelLike>, buffer: BufferId) -> Result<SubmissionId, Error> {
        let layers = [Layer::new(buffer, FULL, FULL, 0)];
        e.present(&Frame {
            output: OUT,
            layers: &layers,
        })
    }

    /// One poll round as [`watch`] makes it, at `tick`.
    fn round(
        e: &mut Engine<KernelLike>,
        b: SubmissionId,
        tick: u64,
        before: bool,
        seen: &mut Vec<Seen>,
    ) {
        e.advance_time(tick);
        for _ in 0..POLL_ROUND {
            let polled = e.poll_event();
            let empty = matches!(polled, Ok(None));
            if let Some(kind) = classify(&polled, b) {
                seen.push(Seen {
                    tick,
                    ns: tick * 1_000_000,
                    before_signal: before,
                    kind,
                });
            }
            if empty {
                break;
            }
        }
    }

    /// F5's case flow on the engine and the kernel-like fake, polled every
    /// 20 ms: A on screen, B pending on a token from t 1000, held H, then
    /// the token signals and the next vertical blank flips what the kernel
    /// still holds.
    fn simulate(case: Case, h: u64, l: u64, r: u64) -> (Observation, Engine<KernelLike>) {
        let mut e = engine();
        e.advance_time(0);
        e.finish_write(A).unwrap();
        let a = show(&mut e, A).unwrap();
        e.backend_mut().0.vsync();
        while e.poll_event().unwrap().is_some() {}
        assert_eq!(
            e.buffer_state(A),
            Some(composition_core::BufferState::Scanning)
        );
        let _ = a;
        e.set_latch_timeout(Some(l));
        e.set_readiness_timeout(Some(r));
        let fwp_tick = 1000;
        e.advance_time(fwp_tick);
        e.begin_write(B).unwrap();
        e.finish_write_pending(B, TOKEN).unwrap();
        let submit_tick = fwp_tick + 2;
        e.advance_time(submit_tick);
        let b = show(&mut e, B).unwrap();
        let mut seen = Vec::new();
        let mut tick = submit_tick;
        while tick < submit_tick + h {
            tick += STEP;
            round(&mut e, b, tick, true, &mut seen);
        }
        // The signal; the kernel flips at the next vertical blank.
        e.backend_mut().0.signal_token(TOKEN);
        let signal_tick = tick;
        e.backend_mut().0.vsync();
        let window = if case.drops() {
            AFTER_SIGNAL_MS
        } else {
            (fwp_tick + r + DROP_TOLERANCE_MS)
                .saturating_sub(signal_tick)
                .max(AFTER_SIGNAL_MS)
        };
        while tick < signal_tick + window {
            tick += STEP;
            round(&mut e, b, tick, false, &mut seen);
        }
        let readiness_after = After::of(e.readiness(B));
        let kernel_flip = e
            .backend()
            .0
            .scanout(OUT)
            .is_some_and(|planes| planes.iter().any(|p| p.buffer == B));
        let obs = Observation {
            case,
            hold_ms: h,
            latch_ms: l,
            readiness_ms: r,
            fwp_tick,
            submit_tick,
            signal_tick,
            watched_until_tick: tick,
            seen,
            readiness_after,
            fence_before_signal: FenceState::Pending,
            kernel_flip,
        };
        (obs, e)
    }

    fn kinds(obs: &Observation) -> Vec<(Kind, bool)> {
        obs.seen
            .iter()
            .map(|s| (s.kind.clone(), s.before_signal))
            .collect()
    }

    #[test]
    fn readiness_latch_engine_below_latch_drops_then_unexpected_latch() {
        let (obs, e) = simulate(Case::BelowLatch, 5000, 2500, 1500);
        assert_eq!(
            kinds(&obs),
            [(Kind::Dropped, true), (Kind::UnexpectedLatch, false)]
        );
        // The first poll at or after t_fwp + R.
        assert!(
            (1000 + 1500..1000 + 1500 + STEP).contains(&obs.seen[0].tick),
            "drop at t_fwp + R: {}",
            obs.seen[0].tick
        );
        assert_eq!(obs.readiness_after, After::TimedOut);
        assert!(obs.kernel_flip, "the kernel-like fake scanned B out");
        assert_eq!(
            e.buffer_state(A),
            Some(composition_core::BufferState::Scanning)
        );
        assert!(matches!(judge(&obs), Verdict::Pass(_)), "{:?}", judge(&obs));
    }

    #[test]
    fn readiness_latch_engine_above_latch_reports_then_drops() {
        let (obs, e) = simulate(Case::AboveLatch, 5000, 2500, 4000);
        assert_eq!(
            kinds(&obs),
            [
                (Kind::LatchTimeout, true),
                (Kind::Dropped, true),
                (Kind::UnexpectedLatch, false)
            ]
        );
        assert_eq!(obs.readiness_after, After::TimedOut);
        assert_eq!(
            e.buffer_state(A),
            Some(composition_core::BufferState::Scanning)
        );
        assert!(matches!(judge(&obs), Verdict::Pass(_)), "{:?}", judge(&obs));
    }

    #[test]
    fn readiness_latch_engine_above_hold_reports_then_presents() {
        let (obs, mut e) = simulate(Case::AboveHold, 5000, 2500, 7000);
        assert_eq!(
            kinds(&obs),
            [(Kind::LatchTimeout, true), (Kind::Presented, false)]
        );
        assert_eq!(obs.readiness_after, After::None);
        // The latch ended the pending state (S9): the signal matches nothing.
        assert_eq!(e.readiness_signalled(TOKEN), 0);
        assert!(matches!(judge(&obs), Verdict::Pass(_)), "{:?}", judge(&obs));
        // The panthor defaults (H 3000, L 1500, R 4500) too.
        let (obs, _) = simulate(Case::AboveHold, 3000, 1500, 4500);
        assert!(matches!(judge(&obs), Verdict::Pass(_)), "{:?}", judge(&obs));
    }

    #[test]
    fn readiness_latch_engine_panthor_defaults_pass() {
        for (case, r) in [(Case::BelowLatch, 1000), (Case::AboveLatch, 2000)] {
            let (obs, _) = simulate(case, 3000, 1500, r);
            assert!(
                matches!(judge(&obs), Verdict::Pass(_)),
                "{case:?}: {:?}",
                judge(&obs)
            );
        }
    }

    /// The note's open point for this item (§8): after a drop the engine
    /// believes A is current. A frame of A's buffers is accepted by the
    /// engine but refused by a backend that still holds B (the kernel's
    /// -EBUSY, S17); once B flipped it is accepted and latches again.
    #[test]
    fn readiness_latch_engine_old_a_again_after_a_drop() {
        let mut e = engine();
        e.advance_time(0);
        e.finish_write(A).unwrap();
        show(&mut e, A).unwrap();
        e.backend_mut().0.vsync();
        while e.poll_event().unwrap().is_some() {}
        e.set_readiness_timeout(Some(100));
        e.advance_time(10);
        e.begin_write(B).unwrap();
        e.finish_write_pending(B, TOKEN).unwrap();
        let b = show(&mut e, B).unwrap();
        e.advance_time(200);
        let mut events = Vec::new();
        while let Some(event) = e.poll_event().unwrap() {
            events.push(event);
        }
        assert!(events.contains(&DisplayEvent::Dropped {
            output: OUT,
            submission: b
        }));
        assert_eq!(e.readiness(B), Some(ReadinessState::TimedOut(TOKEN)));
        // The kernel still holds B: A again is refused by the backend.
        assert_eq!(e.backend().0.pending(OUT), Some(b));
        assert_eq!(show(&mut e, A), Err(Error::Backend(BackendError::Busy)));
        // B flips after the signal: UnexpectedLatch, A still current.
        e.backend_mut().0.signal_token(TOKEN);
        e.backend_mut().0.vsync();
        assert_eq!(
            e.poll_event(),
            Err(Error::Present(PresentError::UnexpectedLatch {
                output: OUT,
                submission: b
            }))
        );
        assert_eq!(
            e.buffer_state(A),
            Some(composition_core::BufferState::Scanning)
        );
        // Now A's old buffers are accepted again and latch.
        let again = show(&mut e, A).unwrap();
        e.backend_mut().0.vsync();
        assert_eq!(
            e.poll_event(),
            Ok(Some(DisplayEvent::Presented {
                output: OUT,
                submission: again
            }))
        );
        // B stays refused until it is written again (S8).
        assert_eq!(
            show(&mut e, B),
            Err(Error::Present(PresentError::BufferNotReady(B)))
        );
    }
}
