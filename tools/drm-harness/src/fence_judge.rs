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

/// Monotonic times of one signal repetition, in nanoseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignalSample {
    /// Immediately before the timeline was advanced.
    pub t_signal_ns: u64,
    /// The `latched` event for B.
    pub latched_ns: u64,
    /// The `Presented` event for B.
    pub presented_ns: u64,
    /// The `Released` event for A's buffers.
    pub a_released_ns: u64,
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

/// Latencies of the samples whose presentation is not before the signal.
pub fn latency_ms(samples: &[SignalSample]) -> Option<LatencyMs> {
    let ns: Vec<u64> = samples
        .iter()
        .filter_map(|s| s.presented_ns.checked_sub(s.t_signal_ns))
        .collect();
    let s = summarize(&ns)?;
    Some(LatencyMs {
        n: s.count,
        min: ms(s.min),
        median: ms(s.median),
        max: ms(s.max),
    })
}

/// F2: signal releases the flip. Checks per sample signal <= latched <=
/// presented <= released, then `latched + dropped == submitted` and no
/// reported ordering violation. The latency is reported, not judged.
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
    let bad: Vec<usize> = samples
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            !(s.t_signal_ns <= s.latched_ns
                && s.latched_ns <= s.presented_ns
                && s.presented_ns <= s.a_released_ns)
        })
        .map(|(i, _)| i)
        .collect();
    if let Some(first) = bad.first() {
        problems.push(format!(
            "{} of {} samples out of order (signal <= latched <= presented <= released), first #{}",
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
