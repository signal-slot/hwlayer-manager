//! Verdicts and statistics of the in-fence scenarios F1-F4
//! (`docs/fences/imx95-board-check-design.md` §4).
//!
//! Pure logic: nothing here opens a device, and nothing claims what a screen
//! shows (the harness cannot see it). Not registered in `main.rs` yet; the
//! host tests include it with `#[path]`.

use std::fmt::Write as _;

use crate::record::{blocked_line, verdict_line as pass_fail_line, Record};
use crate::stats::summarize;

/// The result of one scenario.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The expectation held.
    Pass(String),
    /// The expectation did not hold.
    Fail(String),
    /// The scenario could not run here.
    Blocked(String),
}

/// `VERDICT <scenario> PASS|FAIL|BLOCKED <reason>`, in the harness format.
pub fn verdict_line(scenario: &str, verdict: &Verdict) -> String {
    match verdict {
        Verdict::Pass(reason) => pass_fail_line(scenario, true, reason),
        Verdict::Fail(reason) => pass_fail_line(scenario, false, reason),
        Verdict::Blocked(reason) => blocked_line(scenario, reason),
    }
}

/// No fence source is available.
pub fn blocked_no_source() -> Verdict {
    Verdict::Blocked("no fence source".to_string())
}

/// A plane lacks the `IN_FENCE_FD` property.
pub fn blocked_missing_plane(id: u32) -> Verdict {
    Verdict::Blocked(format!("IN_FENCE_FD missing on plane {id}"))
}

/// No source can signal an error (F3a).
pub fn blocked_no_error_source() -> Verdict {
    Verdict::Blocked("no fence source that can signal an error".to_string())
}

/// What was observed while the fence of frame B was unsignalled (F1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HoldObservation {
    /// A `latched` event for frame B.
    pub b_latched: bool,
    /// A `Presented` event for frame B.
    pub b_presented: bool,
    /// Frame A's buffers were released.
    pub a_released: bool,
}

/// F1: an unsignalled fence holds the previous frame.
pub fn judge_hold(hold_ms: u64, obs: HoldObservation) -> Verdict {
    if obs.b_latched {
        Verdict::Fail("frame B latched while the fence was unsignalled".to_string())
    } else if obs.b_presented {
        Verdict::Fail("frame B presented while the fence was unsignalled".to_string())
    } else if obs.a_released {
        Verdict::Fail("frame A's buffers released while the fence was unsignalled".to_string())
    } else {
        Verdict::Pass(format!(
            "no latch for {hold_ms} ms, frame A kept on its planes"
        ))
    }
}

/// Times of one signal repetition, in nanoseconds of `CLOCK_MONOTONIC`.
///
/// Two kinds of time are mixed here and must not be compared with each
/// other except where noted: `t_signal_ns`, `presented_ns` and
/// `a_released_ns` are taken by the harness on the host, while `flip_ns` is
/// the timestamp the kernel put into the page-flip event. A driver with
/// precise vblank timestamps reports the end of the vertical blank (the
/// start of scanout of the new frame) there, which can lie after the moment
/// the event reached the harness, by up to the length of the vblank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignalSample {
    /// Host time immediately before the timeline was advanced.
    pub t_signal_ns: u64,
    /// Kernel page-flip timestamp of B (else the host time of `Presented`).
    pub flip_ns: u64,
    /// Host time the harness saw the `Presented` event for B.
    pub presented_ns: u64,
    /// Host time the harness saw the last `Released` event for A's buffers.
    pub a_released_ns: u64,
}

/// One pair of a [`SignalSample`] that broke the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderBreak {
    /// Name of the earlier time, as in `signal`, `flip`, `presented`.
    pub first: &'static str,
    /// Its value.
    pub first_ns: u64,
    /// Name of the time that must not be earlier.
    pub second: &'static str,
    /// Its value.
    pub second_ns: u64,
}

impl std::fmt::Display for OrderBreak {
    /// `<first>=<ns> > <second>=<ns>`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}={} > {}={}",
            self.first, self.first_ns, self.second, self.second_ns
        )
    }
}

/// The checked order, for the messages.
pub const SIGNAL_ORDER: &str = "signal <= flip, signal <= presented <= released";

/// The first pair of `s` out of order, if any. Each pair stays within one
/// kind of time, except `signal <= flip`, where a late kernel timestamp can
/// only make the flip later: `flip` is never compared with host times taken
/// after the event arrived.
pub fn order_break(s: &SignalSample) -> Option<OrderBreak> {
    [
        ("signal", s.t_signal_ns, "flip", s.flip_ns),
        ("signal", s.t_signal_ns, "presented", s.presented_ns),
        ("presented", s.presented_ns, "released", s.a_released_ns),
    ]
    .into_iter()
    .find(|(_, a, _, b)| a > b)
    .map(|(first, first_ns, second, second_ns)| OrderBreak {
        first,
        first_ns,
        second,
        second_ns,
    })
}

/// `signal_to_presented_ms` over the samples.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatencyMs {
    /// Number of samples.
    pub n: usize,
    /// Smallest latency.
    pub min: f64,
    /// Median; the lower middle for an even `n` (as `stats::summarize`).
    pub median: f64,
    /// Largest latency.
    pub max: f64,
}

/// F2 outcome: the verdict and, if there were samples, the latencies.
#[derive(Clone, Debug, PartialEq)]
pub struct SignalReport {
    /// The verdict.
    pub verdict: Verdict,
    /// Latencies; `None` for no samples.
    pub latency: Option<LatencyMs>,
}

fn ms(ns: u64) -> f64 {
    ns as f64 / 1_000_000.0
}

/// Latencies from the signal to the flip, of the samples whose flip is not
/// before the signal.
pub fn latency_ms(samples: &[SignalSample]) -> Option<LatencyMs> {
    let ns: Vec<u64> = samples
        .iter()
        .filter_map(|s| s.flip_ns.checked_sub(s.t_signal_ns))
        .collect();
    let s = summarize(&ns)?;
    Some(LatencyMs {
        n: s.count,
        min: ms(s.min),
        median: ms(s.median),
        max: ms(s.max),
    })
}

/// F2: signal releases the flip. Checks per sample the pairs of
/// [`order_break`] (signal <= flip, signal <= presented <= released), then
/// `latched + dropped == submitted` and no reported ordering violation. The
/// latency is reported, not judged. A failed order names the first sample's
/// broken pair with both values.
pub fn judge_signal(
    samples: &[SignalSample],
    submitted: u64,
    latched: u64,
    dropped: u64,
    violations: u64,
) -> SignalReport {
    let latency = latency_ms(samples);
    if samples.is_empty() {
        return SignalReport {
            verdict: Verdict::Fail("no signal samples".to_string()),
            latency,
        };
    }
    let mut problems = Vec::new();
    let bad: Vec<(usize, OrderBreak)> = samples
        .iter()
        .enumerate()
        .filter_map(|(i, s)| order_break(s).map(|b| (i, b)))
        .collect();
    if let Some((first, pair)) = bad.first() {
        problems.push(format!(
            "{} of {} samples out of order ({SIGNAL_ORDER}), first #{}: {pair}",
            bad.len(),
            samples.len(),
            first + 1
        ));
    }
    if latched.checked_add(dropped) != Some(submitted) {
        problems.push(format!(
            "latched {latched} + dropped {dropped} != submitted {submitted}"
        ));
    }
    if violations != 0 {
        problems.push(format!("violations={violations}"));
    }
    let verdict = match (problems.is_empty(), latency) {
        (true, Some(l)) => Verdict::Pass(format!(
            "presented after signal n={} median_ms={:.1} max_ms={:.1} violations=0",
            l.n, l.median, l.max
        )),
        _ => Verdict::Fail(problems.join("; ")),
    };
    SignalReport { verdict, latency }
}

/// The `summary` record of F2: `fence-signal n=.. min_ms=.. median_ms=.. max_ms=..`.
pub fn summary_line(latency: &LatencyMs) -> String {
    Record::new("fence-signal")
        .field("n", latency.n)
        .field("min_ms", format!("{:.1}", latency.min))
        .field("median_ms", format!("{:.1}", latency.median))
        .field("max_ms", format!("{:.1}", latency.max))
        .to_string()
}

/// What was observed with `latch_timeout` and an unsignalled fence (F4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimeoutObservation {
    /// `latch_timeout` was reported while the fence was unsignalled.
    pub timeout_reported: bool,
    /// The submission stayed pending (was not dropped).
    pub stayed_pending: bool,
    /// Frame B latched after the signal.
    pub latched_after_signal: bool,
    /// A second `latch_timeout` appeared after the signal.
    pub second_timeout: bool,
}

/// F4: waiting on a fence versus `latch_timeout`. A timeout while held is a
/// recorded result; a dropped submission is a fail.
pub fn judge_timeout(obs: TimeoutObservation) -> Verdict {
    let mut failed = Vec::new();
    if !obs.stayed_pending {
        failed.push("submission dropped while the fence was unsignalled");
    }
    if !obs.latched_after_signal {
        failed.push("frame B did not latch after the signal");
    }
    if obs.second_timeout {
        failed.push("second latch_timeout after the signal");
    }
    if failed.is_empty() {
        let yes_no = |b| if b { "yes" } else { "no" };
        Verdict::Pass(format!(
            "timeout_reported={} latched_after_signal=yes second_timeout=no",
            yes_no(obs.timeout_reported)
        ))
    } else {
        Verdict::Fail(failed.join("; "))
    }
}

/// What the kernel did with one bad descriptor (F3b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Refused before any commit, with this errno.
    Refused(i32),
    /// The commit was accepted.
    Accepted,
    /// The case cannot be built here.
    NotRepresentable,
}

/// F3b: bad descriptors. PASS only when every case was refused before commit
/// and frame A stayed; an accepted case or a lost frame A fails; otherwise a
/// case that could not be built (or no case) blocks.
pub fn judge_badfd(cases: &[(&str, Outcome)], a_stayed: bool) -> Verdict {
    let accepted: Vec<&str> = cases
        .iter()
        .filter(|(_, o)| *o == Outcome::Accepted)
        .map(|(l, _)| *l)
        .collect();
    if !accepted.is_empty() {
        return Verdict::Fail(format!("accepted: {}", accepted.join(", ")));
    }
    if !a_stayed {
        return Verdict::Fail("frame A did not stay after a refused commit".to_string());
    }
    let missing: Vec<&str> = cases
        .iter()
        .filter(|(_, o)| *o == Outcome::NotRepresentable)
        .map(|(l, _)| *l)
        .collect();
    if cases.is_empty() || !missing.is_empty() {
        let what = if cases.is_empty() {
            "no cases".to_string()
        } else {
            format!("not representable: {}", missing.join(", "))
        };
        return Verdict::Blocked(what);
    }
    let mut reason = String::from("refused before commit, frame A stayed:");
    for (label, outcome) in cases {
        if let Outcome::Refused(errno) = outcome {
            let _ = write!(reason, " {label}=errno {errno};");
        }
    }
    reason.pop();
    Verdict::Pass(reason)
}

/// The dma-buf has no `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` (`ENOTTY`): a kernel
/// before 6.0 or without `CONFIG_SYNC_FILE`.
pub fn blocked_no_import_sync_file() -> Verdict {
    Verdict::Blocked("no DMA_BUF_IOCTL_IMPORT_SYNC_FILE".to_string())
}

/// Frame B's scanout buffer could not be exported as a dma-buf.
pub fn blocked_export(error: &str) -> Verdict {
    Verdict::Blocked(format!("dma-buf export failed: {error}"))
}

/// What `implicit-hold` saw: an unsignalled write fence on frame B's
/// dma-buf, B committed without `IN_FENCE_FD`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImplicitHoldObservation {
    /// During the hold, as in F1.
    pub hold: HoldObservation,
    /// Frame B was dropped, in the hold or after the signal.
    pub b_dropped: bool,
    /// Milliseconds from the signal to B's flip, if B latched after it.
    pub signal_to_latch_ms: Option<f64>,
}

/// `implicit-hold`: the implicit write fence holds the flip, frame A stays
/// with its buffers, and the signal lets B latch. `latch_ms` is how long
/// the harness waited for B after the signal.
pub fn judge_implicit_hold(hold_ms: u64, latch_ms: u64, obs: ImplicitHoldObservation) -> Verdict {
    let h = obs.hold;
    if h.b_latched || h.b_presented {
        Verdict::Fail(format!(
            "frame B latched while the implicit write fence was unsignalled \
             (no wait on the dma-buf's fences within {hold_ms} ms)"
        ))
    } else if h.a_released {
        Verdict::Fail(
            "frame A's buffers released while the implicit write fence was unsignalled".to_string(),
        )
    } else if obs.b_dropped {
        Verdict::Fail("frame B dropped, not latched after the signal".to_string())
    } else {
        match obs.signal_to_latch_ms {
            Some(ms) => Verdict::Pass(format!(
                "no latch for {hold_ms} ms with an unsignalled implicit write fence, \
                 frame A kept on its planes; B latched {ms:.3} ms after the signal"
            )),
            None => Verdict::Fail(format!(
                "frame B held as expected for {hold_ms} ms but not latched within \
                 {latch_ms} ms of the signal"
            )),
        }
    }
}

/// What `implicit-override` saw: frame B committed with an already
/// signalled `IN_FENCE_FD` while an unsignalled write fence sits on its
/// dma-buf.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OverrideObservation {
    /// Milliseconds from the commit to B's flip, if B latched before the
    /// implicit fence was signalled.
    pub commit_to_latch_ms: Option<f64>,
    /// Frame B was dropped.
    pub b_dropped: bool,
    /// Milliseconds from the implicit fence's signal to B's flip, if B only
    /// latched after it.
    pub signal_to_latch_ms: Option<f64>,
}

/// `implicit-override`: the explicit fence replaces the implicit write
/// fence (`docs/fences/implicit-sync.md` §2), so B latches without waiting
/// for it. A kernel that waits fails, and the reason says what was seen.
pub fn judge_implicit_override(hold_ms: u64, latch_ms: u64, obs: OverrideObservation) -> Verdict {
    if obs.b_dropped {
        return Verdict::Fail("frame B dropped".to_string());
    }
    match (obs.commit_to_latch_ms, obs.signal_to_latch_ms) {
        (Some(ms), _) => Verdict::Pass(format!(
            "frame B latched {ms:.3} ms after the commit with a signalled IN_FENCE_FD \
             while the implicit write fence was unsignalled: the explicit fence overrides it"
        )),
        (None, Some(ms)) => Verdict::Fail(format!(
            "frame B did not latch within {hold_ms} ms with a signalled IN_FENCE_FD; it \
             latched {ms:.3} ms after the implicit write fence was signalled: the kernel \
             waited for the implicit fence"
        )),
        (None, None) => Verdict::Fail(format!(
            "frame B latched neither within {hold_ms} ms with a signalled IN_FENCE_FD nor \
             within {latch_ms} ms of the implicit write fence's signal"
        )),
    }
}
