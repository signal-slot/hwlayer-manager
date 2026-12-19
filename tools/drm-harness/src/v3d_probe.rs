//! `drm-harness v3d-probe`: the board checks of a v3d hold job
//! (`docs/fences/v3d-producer-design.md` §6 and §8), before the job's fence
//! is trusted as a fence source.
//!
//! It opens only the v3d render node (never a card node, never a display)
//! with [`composition_fd::v3d::Producer`] and runs, in this order, the
//! checks asked for:
//!
//! - `ident`: the generation from `HUB_IDENT1` and the support parameters;
//! - `calibrate`: the calibration of `--fence-source v3d`
//!   ([`fence_source::v3d_calibrate`]); the later checks use its sizing;
//! - `hold`: a sized job's `sync_file` stays unsignalled for `--hold-ms`;
//! - `cpu-release`: the CPU store into the GATE alone signals it, or does
//!   not within [`CPU_RELEASE_BOUND`] (`signalled=no`; the run-out then ends
//!   the job);
//! - `progress`: a hold of at least six hang-check periods
//!   ([`PROGRESS_MIN_MS`]) sees no GPU reset;
//! - `runout`: without a release, how long until the chain runs out, and
//!   with what status (expected 1); it prints the measured and the expected
//!   run-out and FAILs (`short=yes`) below
//!   [`fence_source::v3d_runout_floor_ms`] of the expected one, so a job
//!   that ends by itself after a few ms is no longer a PASS;
//! - `stall-status`: the F3a path: a stalled job's fence ends with
//!   `-ECANCELED` (one GPU reset);
//! - `after-stall`: a new job holds and releases after that reset.
//!
//! Each check prints one line `V3D-PROBE <check> PASS|FAIL|BLOCKED
//! <details>`, details as `key=value` words. Every check ends with its job
//! released (or run out) and retired, so the next check starts on an idle
//! render queue. `resets` is the change of the reset counter (`na` on a
//! kernel without it, 6.12: there the kernel log is the evidence).

use std::io;
use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use crate::fence_source::{self, Choice, V3dDevice, V3dSizing};

/// The checks, in the order they run, with their help text.
pub const CHECKS: [(Check, &str); 8] = [
    (
        Check::Ident,
        "generation (HUB_IDENT1) and the CSD, CPU-queue, multisync and reset\n\
         \x20                 counter parameters",
    ),
    (
        Check::Calibrate,
        "the source's calibration: block size, segment time, chain length",
    ),
    (
        Check::Hold,
        "a sized job's sync_file stays unsignalled for --hold-ms",
    ),
    (
        Check::CpuRelease,
        "the CPU store into the GATE signals it, or not within the bound\n\
         \x20                 (signalled=no; the run-out then ends the job)",
    ),
    (
        Check::Progress,
        "a hold of at least 3000 ms (six hang-check periods) sees no reset",
    ),
    (
        Check::Runout,
        "no release: time until the chain runs out and its status (expected 1);\n\
         \x20                 FAIL below expected_ms/1.25 (floor_ms)",
    ),
    (
        Check::StallStatus,
        "the GATE made to spin: the fence's status after the hang check\n\
         \x20                 (expected -125 ECANCELED; costs one GPU reset)",
    ),
    (
        Check::AfterStall,
        "a new job holds and a release signals it after that reset",
    ),
];

/// `--hold-ms` default.
pub const DEFAULT_HOLD_MS: u64 = 1000;

/// How long `cpu-release` and `after-stall` wait for a released fence.
pub const CPU_RELEASE_BOUND: Duration = Duration::from_millis(1000);

/// The shortest hold of `progress`: six hang-check periods.
pub const PROGRESS_MIN_MS: u64 = 6 * fence_source::V3D_HANG_CHECK_MS;

/// How long every job is checked to still hold before it is released or
/// stalled (the self-test's [`fence_source::V3D_SELF_TEST_HOLD`]).
pub const PENDING_CHECK: Duration = fence_source::V3D_SELF_TEST_HOLD;

/// `-ECANCELED` on Linux (asm-generic/errno.h).
pub const ECANCELED: i32 = 125;

/// One probe check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Check {
    Ident,
    Calibrate,
    Hold,
    CpuRelease,
    Progress,
    Runout,
    StallStatus,
    AfterStall,
}

impl Check {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ident => "ident",
            Self::Calibrate => "calibrate",
            Self::Hold => "hold",
            Self::CpuRelease => "cpu-release",
            Self::Progress => "progress",
            Self::Runout => "runout",
            Self::StallStatus => "stall-status",
            Self::AfterStall => "after-stall",
        }
    }

    fn parse(name: &str) -> Option<Self> {
        CHECKS.iter().map(|(c, _)| *c).find(|c| c.name() == name)
    }
}

/// The result word of a check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Pass,
    Fail,
    Blocked,
}

impl Word {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Fail => "FAIL",
            Self::Blocked => "BLOCKED",
        }
    }
}

/// A check's word and details.
pub type Outcome = (Word, String);

/// The line of one check.
pub fn line(check: Check, word: Word, details: &str) -> String {
    format!("V3D-PROBE {} {} {details}", check.name(), word.as_str())
}

/// What `v3d-probe` was asked to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeOptions {
    pub hold_ms: u64,
    /// The checks to run, deduplicated, in [`CHECKS`] order.
    pub checks: Vec<Check>,
    /// The render node to open instead of looking for v3d's.
    pub render_node: Option<PathBuf>,
}

impl Default for ProbeOptions {
    fn default() -> Self {
        Self {
            hold_ms: DEFAULT_HOLD_MS,
            checks: CHECKS.iter().map(|(c, _)| *c).collect(),
            render_node: None,
        }
    }
}

/// What the command line of `v3d-probe` asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Parsed {
    Help,
    Run(ProbeOptions),
}

fn check_list(text: &str) -> Result<Vec<Check>, String> {
    if text == "all" {
        return Ok(ProbeOptions::default().checks);
    }
    let mut checks = Vec::new();
    for name in text.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let check = Check::parse(name).ok_or_else(|| {
            let names: Vec<&str> = CHECKS.iter().map(|(c, _)| c.name()).collect();
            format!(
                "--checks: unknown check {name} (expected all or a list of {})",
                names.join(", ")
            )
        })?;
        checks.push(check);
    }
    if checks.is_empty() {
        return Err("--checks: no check named".to_string());
    }
    checks.sort();
    checks.dedup();
    Ok(checks)
}

/// Parses the arguments after `v3d-probe`.
pub fn parse(args: &[String]) -> Result<Parsed, String> {
    let mut options = ProbeOptions::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let (key, inline) = match arg.split_once('=') {
            Some((k, v)) if k.starts_with("--") => (k, Some(v.to_string())),
            _ => (arg.as_str(), None),
        };
        let mut value = |name: &str| match inline.clone() {
            Some(text) => Ok(text),
            None => match iter.next() {
                Some(next) if !next.starts_with("--") => Ok(next.clone()),
                _ => Err(format!("{name} needs a value")),
            },
        };
        match key {
            "-h" | "--help" => return Ok(Parsed::Help),
            "--hold-ms" => {
                let text = value(key)?;
                options.hold_ms = text
                    .parse::<u64>()
                    .ok()
                    .filter(|&n| n > 0)
                    .ok_or_else(|| format!("--hold-ms: not a positive number: {text}"))?;
            }
            "--checks" => options.checks = check_list(&value(key)?)?,
            "--render-node" => options.render_node = Some(PathBuf::from(value(key)?)),
            other => return Err(format!("v3d-probe: unknown argument {other}")),
        }
    }
    Ok(Parsed::Run(options))
}

/// The help of `v3d-probe`.
pub fn usage() -> String {
    let mut text = String::from(
        "V3D probe: drm-harness v3d-probe [--hold-ms <N>] [--checks <LIST>]\n\
         \x20      [--render-node <PATH>]\n\
         \x20 Board checks of a v3d hold job (docs/fences/v3d-producer-design.md\n\
         \x20 sections 6 and 8). Opens only the v3d render node, never a card node or a\n\
         \x20 display. Checks, run in this order:\n",
    );
    for (check, help) in CHECKS {
        text.push_str(&format!("  {:<16}{help}\n", check.name()));
    }
    text.push_str(&format!(
        "\x20 --hold-ms <N>         hold: how long the fence must stay unsignalled\n\
         \x20                       [default: {DEFAULT_HOLD_MS}]; above {} ms the check is BLOCKED\n\
         \x20 --checks <LIST>       all, or a comma-separated list of the checks above\n\
         \x20                       [default: all]\n\
         \x20 --render-node <PATH>  open this node instead of the first renderD node\n\
         \x20                       whose driver is v3d\n\
         \x20 Output: a FENCE-SOURCE line, then per check `V3D-PROBE <check>\n\
         \x20 PASS|FAIL|BLOCKED <key=value ...>`; status is the sync_file status (1\n\
         \x20 signalled, 0 pending, negative an error); resets is the change of the GPU\n\
         \x20 reset counter, na where the kernel has none. Without a usable device every\n\
         \x20 check is BLOCKED with the v3d-* reason of --fence-source v3d. Every check\n\
         \x20 releases its job or lets it run out. Exit 0 if all passed, 1 if one failed,\n\
         \x20 3 if none failed but one was BLOCKED.\n",
        fence_source::V3D_HOLD_LIMIT_MS
    ));
    text
}

/// What the checks need of a v3d device beyond [`V3dDevice`]:
/// [`composition_fd::v3d::Producer`] on the board, the fake in the tests.
pub trait ProbeDevice: V3dDevice {
    /// `GET_PARAM` of `param`.
    fn param(&self, param: u32) -> io::Result<u64>;
    /// The GPU reset counter, `None` on a kernel without it.
    fn reset_counter(&self) -> io::Result<Option<u64>>;
}

impl ProbeDevice for composition_fd::v3d::Producer {
    fn param(&self, param: u32) -> io::Result<u64> {
        composition_fd::v3d::Producer::param(self, param)
    }
    fn reset_counter(&self) -> io::Result<Option<u64>> {
        composition_fd::v3d::Producer::reset_counter(self)
    }
}

fn ms(d: Duration) -> u128 {
    d.as_millis()
}

fn ms3(d: Duration) -> String {
    format!("{:.3}", d.as_secs_f64() * 1e3)
}

fn err_word(e: &io::Error) -> String {
    match e.raw_os_error() {
        Some(errno) => format!("errno-{errno}"),
        None => format!("{:?}", e.kind()).to_lowercase(),
    }
}

/// The reset counter now, for a later [`resets_since`].
fn resets<D: ProbeDevice>(dev: &D) -> Option<u64> {
    dev.reset_counter().ok().flatten()
}

/// `resets=<n>` since `before`, or `resets=na`.
fn resets_since<D: ProbeDevice>(dev: &D, before: Option<u64>) -> (Option<u64>, String) {
    match (before, resets(dev)) {
        (Some(b), Some(a)) => {
            let n = a.saturating_sub(b);
            (Some(n), format!("resets={n}"))
        }
        _ => (None, "resets=na".to_string()),
    }
}

/// Submits a sized job: the token and its fence, or the FAIL outcome.
fn submit<D: ProbeDevice>(dev: &mut D, sizing: V3dSizing) -> Result<(D::Job, OwnedFd), Outcome> {
    dev.hold_job(sizing.block_bytes, sizing.segments)
        .map_err(|e| {
            (
                Word::Fail,
                format!("step={} error={}", e.step.as_str(), err_word(&e.error)),
            )
        })
}

/// Ends a check's job: releases it, waits [`CPU_RELEASE_BOUND`] and, if the
/// release is not seen, the run-out; then retires it. A note when the job
/// did not end on the release.
fn finish<D: ProbeDevice>(
    dev: &mut D,
    job: D::Job,
    fence: &OwnedFd,
    sizing: V3dSizing,
) -> Vec<String> {
    let mut notes = Vec::new();
    dev.release(&job);
    match dev.wait_fence(fence.as_fd(), CPU_RELEASE_BOUND) {
        Ok((0, _)) => {
            notes.push("released=no".to_string());
            match dev.wait_fence(fence.as_fd(), runout_wait(sizing)) {
                Ok((0, _)) => notes.push("ended=no".to_string()),
                Ok((s, t)) => notes.push(format!("ended_ms={} ended_status={s}", ms(t))),
                Err(e) => notes.push(format!("ended_error={}", err_word(&e))),
            }
        }
        Ok(_) => {}
        Err(e) => notes.push(format!("release_error={}", err_word(&e))),
    }
    dev.retire(job);
    notes
}

/// How long to wait for a chain to run out: twice the expected run-out and
/// two seconds.
pub fn runout_wait(sizing: V3dSizing) -> Duration {
    Duration::from_millis(sizing.runout_ms.saturating_mul(2).saturating_add(2000))
}

fn joined(mut words: Vec<String>, notes: Vec<String>) -> String {
    words.extend(notes);
    words.join(" ")
}

/// The job is still pending after [`PENDING_CHECK`], or the FAIL details.
fn pending_first<D: ProbeDevice>(dev: &D, fence: &OwnedFd) -> Result<(), Vec<String>> {
    match dev.wait_fence(fence.as_fd(), PENDING_CHECK) {
        Ok((0, _)) => Ok(()),
        Ok((s, t)) => Err(vec![
            "pending=no".to_string(),
            format!("ended_ms={}", ms(t)),
            format!("status={s}"),
        ]),
        Err(e) => Err(vec![format!("error={}", err_word(&e))]),
    }
}

fn ident<D: ProbeDevice>(dev: &D) -> Outcome {
    use composition_fd::v3d::{
        PARAM_SUPPORTS_CPU_QUEUE, PARAM_SUPPORTS_CSD, PARAM_SUPPORTS_MULTISYNC_EXT,
    };
    let mut ok = true;
    let mut param = |id| match dev.param(id) {
        Ok(v) => v.to_string(),
        Err(e) => {
            ok = false;
            err_word(&e)
        }
    };
    let csd = param(PARAM_SUPPORTS_CSD);
    let cpu_queue = param(PARAM_SUPPORTS_CPU_QUEUE);
    let multisync = param(PARAM_SUPPORTS_MULTISYNC_EXT);
    let reset = match dev.reset_counter() {
        Ok(Some(n)) => n.to_string(),
        Ok(None) => "na".to_string(),
        Err(e) => {
            ok = false;
            err_word(&e)
        }
    };
    let word = if ok { Word::Pass } else { Word::Fail };
    (
        word,
        format!(
            "gen={} csd={csd} cpu_queue={cpu_queue} multisync={multisync} reset_counter={reset}",
            dev.gen()
        ),
    )
}

fn calibrate_line(sizing: V3dSizing) -> String {
    format!(
        "block_bytes={} segment_us={:.1} segments={} runout_ms_expected={}",
        sizing.block_bytes, sizing.segment_us, sizing.segments, sizing.runout_ms
    )
}

fn reason_of(state: fence_source::V3dState) -> String {
    match fence_source::choose_v3d(state) {
        Choice::None { reason } => reason,
        _ => "v3d-opened".to_string(),
    }
}

fn hold<D: ProbeDevice>(dev: &mut D, sizing: V3dSizing, hold_ms: u64) -> Outcome {
    if hold_ms > fence_source::V3D_HOLD_LIMIT_MS {
        return (
            Word::Blocked,
            format!(
                "reason=v3d-hold-over-limit hold_ms={hold_ms} limit_ms={}",
                fence_source::V3D_HOLD_LIMIT_MS
            ),
        );
    }
    let (job, fence) = match submit(dev, sizing) {
        Ok(j) => j,
        Err(outcome) => return outcome,
    };
    let held = dev.wait_fence(fence.as_fd(), Duration::from_millis(hold_ms));
    let notes = finish(dev, job, &fence, sizing);
    match held {
        Ok((0, _)) => (
            Word::Pass,
            joined(vec![format!("held_ms={hold_ms} status=0")], notes),
        ),
        Ok((s, t)) => (
            Word::Fail,
            joined(vec![format!("held_ms={} status={s}", ms(t))], notes),
        ),
        Err(e) => (
            Word::Fail,
            joined(vec![format!("error={}", err_word(&e))], notes),
        ),
    }
}

/// `cpu-release` and `after-stall`: a held job, released by the CPU store.
fn release_check<D: ProbeDevice>(dev: &mut D, sizing: V3dSizing) -> Outcome {
    let (job, fence) = match submit(dev, sizing) {
        Ok(j) => j,
        Err(outcome) => return outcome,
    };
    if let Err(words) = pending_first(dev, &fence) {
        let notes = finish(dev, job, &fence, sizing);
        return (Word::Fail, joined(words, notes));
    }
    dev.release(&job);
    let signalled = dev.wait_fence(fence.as_fd(), CPU_RELEASE_BOUND);
    let outcome = match signalled {
        Ok((1, t)) => (Word::Pass, format!("signal_ms={} status=1", ms3(t))),
        Ok((0, _)) => {
            // Not seen: the run-out ends the job.
            let ended = match dev.wait_fence(fence.as_fd(), runout_wait(sizing)) {
                Ok((0, _)) => "runout=no".to_string(),
                Ok((s, t)) => format!("runout_ms={} status={s}", ms(t)),
                Err(e) => format!("runout_error={}", err_word(&e)),
            };
            (
                Word::Fail,
                format!(
                    "signalled=no bound_ms={} {ended}",
                    CPU_RELEASE_BOUND.as_millis()
                ),
            )
        }
        Ok((s, t)) => (Word::Fail, format!("signal_ms={} status={s}", ms3(t))),
        Err(e) => (Word::Fail, format!("error={}", err_word(&e))),
    };
    dev.retire(job);
    outcome
}

fn progress<D: ProbeDevice>(dev: &mut D, sizing: V3dSizing, hold_ms: u64) -> Outcome {
    let held_ms = hold_ms.clamp(PROGRESS_MIN_MS, fence_source::V3D_HOLD_LIMIT_MS);
    let before = resets(dev);
    let (job, fence) = match submit(dev, sizing) {
        Ok(j) => j,
        Err(outcome) => return outcome,
    };
    let held = dev.wait_fence(fence.as_fd(), Duration::from_millis(held_ms));
    let (n, resets) = resets_since(dev, before);
    let notes = finish(dev, job, &fence, sizing);
    match held {
        Ok((0, _)) if n.unwrap_or(0) == 0 => (
            Word::Pass,
            joined(vec![format!("held_ms={held_ms} {resets}")], notes),
        ),
        Ok((0, _)) => (
            Word::Fail,
            joined(vec![format!("held_ms={held_ms} status=0 {resets}")], notes),
        ),
        Ok((s, t)) => (
            Word::Fail,
            joined(
                vec![format!("held_ms={} status={s} {resets}", ms(t))],
                notes,
            ),
        ),
        Err(e) => (
            Word::Fail,
            joined(vec![format!("error={}", err_word(&e))], notes),
        ),
    }
}

fn runout<D: ProbeDevice>(dev: &mut D, sizing: V3dSizing) -> Outcome {
    let before = resets(dev);
    let (job, fence) = match submit(dev, sizing) {
        Ok(j) => j,
        Err(outcome) => return outcome,
    };
    let ended = dev.wait_fence(fence.as_fd(), runout_wait(sizing));
    let (n, resets) = resets_since(dev, before);
    // Both values on every line: the measured run-out is only a PASS when
    // it reaches the floor (fence_source::v3d_runout_floor_ms).
    let bounds = |t: Duration| {
        format!(
            "runout_ms={} expected_ms={} floor_ms={}",
            ms(t),
            sizing.runout_ms,
            fence_source::v3d_runout_floor_ms(sizing.runout_ms)
        )
    };
    let short = |t: Duration| {
        fence_source::v3d_runout_too_short(
            sizing.runout_ms,
            u64::try_from(t.as_millis()).unwrap_or(u64::MAX),
        )
    };
    let outcome = match ended {
        Ok((1, t)) if short(t) => (
            Word::Fail,
            format!("{} status=1 {resets} short=yes", bounds(t)),
        ),
        Ok((1, t)) if n.unwrap_or(0) == 0 => {
            (Word::Pass, format!("{} status=1 {resets}", bounds(t)))
        }
        Ok((0, t)) => {
            dev.release(&job);
            (
                Word::Fail,
                format!("{} status=0 {resets} ended=no", bounds(t)),
            )
        }
        Ok((s, t)) => (Word::Fail, format!("{} status={s} {resets}", bounds(t))),
        Err(e) => {
            dev.release(&job);
            (Word::Fail, format!("error={}", err_word(&e)))
        }
    };
    dev.retire(job);
    outcome
}

fn stall_status<D: ProbeDevice>(dev: &mut D, sizing: V3dSizing) -> Outcome {
    let before = resets(dev);
    let (job, fence) = match submit(dev, sizing) {
        Ok(j) => j,
        Err(outcome) => return outcome,
    };
    if let Err(words) = pending_first(dev, &fence) {
        let notes = finish(dev, job, &fence, sizing);
        return (Word::Fail, joined(words, notes));
    }
    dev.stall(&job);
    let ended = dev.wait_fence(fence.as_fd(), fence_source::V3D_FAIL_WAIT);
    let (_, resets) = resets_since(dev, before);
    let outcome = match ended {
        Ok((s, t)) if s == -ECANCELED => (
            Word::Pass,
            format!("error_ms={} status={s} {resets}", ms(t)),
        ),
        Ok((0, t)) => {
            // Not reset: do not leave the list spinning.
            dev.release(&job);
            (
                Word::Fail,
                format!("error_ms={} status=0 {resets} ended=no", ms(t)),
            )
        }
        Ok((s, t)) => (
            Word::Fail,
            format!("error_ms={} status={s} {resets}", ms(t)),
        ),
        Err(e) => {
            dev.release(&job);
            (Word::Fail, format!("error={}", err_word(&e)))
        }
    };
    dev.retire(job);
    outcome
}

/// Runs the checks of `options` on `dev` in order, handing each outcome to
/// `emit` as soon as it is known, and returns them all. The sizing comes
/// from `calibrate` (run first, also when not asked for, if a later check
/// needs it); when it fails, those checks are BLOCKED with its reason.
pub fn run_checks<D: ProbeDevice>(
    dev: &mut D,
    options: &ProbeOptions,
    mut emit: impl FnMut(Check, &Outcome),
) -> Vec<(Check, Outcome)> {
    let mut sizing: Option<Result<V3dSizing, String>> = None;
    let mut results = Vec::new();
    for &check in &options.checks {
        let outcome = if check == Check::Ident {
            ident(dev)
        } else {
            let sized = sizing
                .get_or_insert_with(|| fence_source::v3d_calibrate(dev).map_err(reason_of))
                .clone();
            match (check, sized) {
                (Check::Calibrate, Ok(s)) => (Word::Pass, calibrate_line(s)),
                (Check::Calibrate, Err(reason)) => (Word::Fail, format!("reason={reason}")),
                (_, Err(reason)) => (Word::Blocked, format!("reason={reason}")),
                (Check::Hold, Ok(s)) => hold(dev, s, options.hold_ms),
                (Check::CpuRelease | Check::AfterStall, Ok(s)) => release_check(dev, s),
                (Check::Progress, Ok(s)) => progress(dev, s, options.hold_ms),
                (Check::Runout, Ok(s)) => runout(dev, s),
                (Check::StallStatus, Ok(s)) => stall_status(dev, s),
                (Check::Ident, Ok(_)) => ident(dev),
            }
        };
        emit(check, &outcome);
        results.push((check, outcome));
    }
    results
}

/// Every check BLOCKED with `reason` (no device).
pub fn blocked_all(options: &ProbeOptions, reason: &str) -> Vec<(Check, Outcome)> {
    options
        .checks
        .iter()
        .map(|&c| (c, (Word::Blocked, format!("reason={reason}"))))
        .collect()
}

/// 0 all passed, 1 one failed, 3 none failed but one BLOCKED.
pub fn exit_code(results: &[(Check, Outcome)]) -> u8 {
    if results.iter().any(|(_, (w, _))| *w == Word::Fail) {
        1
    } else if results.iter().any(|(_, (w, _))| *w == Word::Blocked) {
        3
    } else {
        0
    }
}

/// `drm-harness v3d-probe` with the arguments after it.
pub fn main(args: &[String]) -> ExitCode {
    let options = match parse(args) {
        Ok(Parsed::Help) => {
            print!("{}", usage());
            return ExitCode::SUCCESS;
        }
        Ok(Parsed::Run(options)) => options,
        Err(message) => {
            eprintln!("drm-harness: {message}\n");
            eprint!("{}", usage());
            return ExitCode::from(2);
        }
    };
    let find = || match &options.render_node {
        Some(path) => Ok(Some(path.clone())),
        None => composition_fd::v3d::find_render_node(
            Path::new(composition_fd::vgem::SYS_CLASS_DRM),
            Path::new(composition_fd::vgem::DEV_DRI),
        ),
    };
    // Opened here means the node opened as v3d with a known generation; the
    // calibration and the hold are checks of their own.
    let (choice, device) = fence_source::open_v3d(find, fence_source::open_v3d_producer);
    println!("{}", fence_source::source_line(&choice));
    let results = match (choice, device) {
        (Choice::None { reason }, _) => blocked_all(&options, &reason),
        (_, None) => blocked_all(&options, "v3d-not-present"),
        (_, Some(mut device)) => {
            let results = run_checks(&mut device, &options, |check, (word, details)| {
                println!("{}", line(check, *word, details))
            });
            // Dropping the producer releases whatever still holds.
            drop(device);
            return ExitCode::from(exit_code(&results));
        }
    };
    for (check, (word, details)) in &results {
        println!("{}", line(*check, *word, details));
    }
    ExitCode::from(exit_code(&results))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fence_source::fake_v3d::{self, Call, FakeV3d, Sim};

    impl ProbeDevice for FakeV3d {
        fn param(&self, param: u32) -> io::Result<u64> {
            self.0
                .borrow()
                .params
                .iter()
                .find(|(p, _)| *p == param)
                .map(|(_, v)| *v)
                .ok_or_else(|| {
                    io::Error::from_raw_os_error(rustix::io::Errno::INVAL.raw_os_error())
                })
        }
        fn reset_counter(&self) -> io::Result<Option<u64>> {
            Ok(self.0.borrow().resets)
        }
    }

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn run_opts(list: &[&str]) -> ProbeOptions {
        match parse(&args(list)).unwrap() {
            Parsed::Run(o) => o,
            Parsed::Help => panic!("help"),
        }
    }

    fn lines(sim: Sim, options: &ProbeOptions) -> (Vec<String>, u8, FakeV3d) {
        let (mut dev, _) = fake_v3d::new(sim);
        let results = run_checks(&mut dev, options, |_, _| {});
        let text = results.iter().map(|(c, (w, d))| line(*c, *w, d)).collect();
        (text, exit_code(&results), dev)
    }

    #[test]
    fn arguments() {
        let o = run_opts(&[]);
        assert_eq!(o, ProbeOptions::default());
        assert_eq!(o.checks.len(), 8);
        let o = run_opts(&[
            "--hold-ms",
            "3000",
            "--checks",
            "stall-status,hold,hold",
            "--render-node=/dev/dri/renderD129",
        ]);
        assert_eq!(o.hold_ms, 3000);
        assert_eq!(o.checks, [Check::Hold, Check::StallStatus]);
        assert_eq!(o.render_node, Some(PathBuf::from("/dev/dri/renderD129")));
        assert_eq!(parse(&args(&["-h"])).unwrap(), Parsed::Help);
        for bad in [
            &["--hold-ms", "0"][..],
            &["--hold-ms"],
            &["--checks", "gpu-release"],
            &["--checks", ","],
            &["--uncached-sync"],
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad:?}");
        }
        let help = usage();
        for (check, _) in CHECKS {
            assert!(help.contains(check.name()), "{}", check.name());
        }
        assert!(help.contains("10000 ms the check is BLOCKED"));
    }

    #[test]
    fn every_check_passes_on_a_device_that_behaves_as_designed() {
        let (text, code, dev) = lines(Sim::default(), &ProbeOptions::default());
        assert_eq!(
            text,
            [
                "V3D-PROBE ident PASS gen=71 csd=1 cpu_queue=1 multisync=1 reset_counter=0",
                "V3D-PROBE calibrate PASS block_bytes=4096 segment_us=100.0 segments=150000 \
                 runout_ms_expected=15000",
                "V3D-PROBE hold PASS held_ms=1000 status=0",
                "V3D-PROBE cpu-release PASS signal_ms=0.120 status=1",
                "V3D-PROBE progress PASS held_ms=3000 resets=0",
                "V3D-PROBE runout PASS runout_ms=15001 expected_ms=15000 floor_ms=12000 status=1 \
                 resets=0",
                "V3D-PROBE stall-status PASS error_ms=700 status=-125 resets=1",
                "V3D-PROBE after-stall PASS signal_ms=0.120 status=1",
            ]
        );
        assert_eq!(code, 0);
        // Every job was retired; the stalled one was not released.
        let sim = dev.0.borrow();
        let calls = sim.actions();
        let made = calls
            .iter()
            .filter(|c| matches!(c, Call::HoldJob(..)))
            .count();
        let retired = calls
            .iter()
            .filter(|c| matches!(c, Call::Retire(_)))
            .count();
        assert_eq!(made, retired);
        let stalled = calls
            .iter()
            .find_map(|c| match c {
                Call::Stall(id) => Some(*id),
                _ => None,
            })
            .unwrap();
        assert!(!calls.contains(&Call::Release(stalled)));
    }

    #[test]
    fn the_pi4_kernel_has_no_reset_counter() {
        let sim = Sim {
            gen: 42,
            resets: None,
            ..Sim::default()
        };
        let options = run_opts(&["--checks", "ident,progress,stall-status"]);
        let (text, code, _) = lines(sim, &options);
        assert_eq!(
            text,
            [
                "V3D-PROBE ident PASS gen=42 csd=1 cpu_queue=1 multisync=1 reset_counter=na",
                "V3D-PROBE progress PASS held_ms=3000 resets=na",
                "V3D-PROBE stall-status PASS error_ms=700 status=-125 resets=na",
            ]
        );
        assert_eq!(code, 0);
    }

    #[test]
    fn a_cpu_store_that_is_not_seen_is_signalled_no_and_runs_out() {
        let sim = Sim {
            release_latency: None,
            ..Sim::default()
        };
        let (text, code, _) = lines(sim, &run_opts(&["--checks", "cpu-release"]));
        assert_eq!(
            text,
            ["V3D-PROBE cpu-release FAIL signalled=no bound_ms=1000 runout_ms=15001 status=1"]
        );
        assert_eq!(code, 1);
    }

    #[test]
    fn failing_checks_say_what_they_saw() {
        // A stall that never ends: released, FAIL status=0.
        let sim = Sim {
            stall_status: 0,
            ..Sim::default()
        };
        let (text, _, dev) = lines(sim, &run_opts(&["--checks", "stall-status"]));
        assert_eq!(
            text,
            ["V3D-PROBE stall-status FAIL error_ms=2500 status=0 resets=0 ended=no"]
        );
        assert!(dev.0.borrow().actions().contains(&Call::Release(3)));
        // A stall that ends with another error.
        let sim = Sim {
            stall_status: -62,
            ..Sim::default()
        };
        let (text, _, _) = lines(sim, &run_opts(&["--checks", "stall-status"]));
        assert_eq!(
            text,
            ["V3D-PROBE stall-status FAIL error_ms=700 status=-62 resets=1"]
        );
        // A hold that ends early (a short chain is simulated by a slow
        // calibration that sizes few segments: here a forced run-out).
        let (mut dev, sim) = fake_v3d::new(Sim::default());
        let sizing = fence_source::v3d_calibrate(&mut dev).unwrap();
        sim.borrow_mut().release_latency = None;
        let short = V3dSizing {
            segments: 1000,
            ..sizing
        };
        let (word, details) = hold(&mut dev, short, 1000);
        assert_eq!(word, Word::Fail);
        assert!(details.starts_with("held_ms=101 status=1"), "{details}");
        // A submit failure.
        sim.borrow_mut().fail_step = Some(composition_fd::v3d::SetupStep::BoCreate);
        assert_eq!(
            hold(&mut dev, sizing, 1000),
            (Word::Fail, "step=bo-create error=errno-22".to_string())
        );
        // A missing parameter fails ident.
        sim.borrow_mut().params.clear();
        let (word, details) = ident(&dev);
        assert_eq!(word, Word::Fail);
        assert!(details.contains("csd=errno-22"), "{details}");
    }

    #[test]
    fn a_run_out_far_below_the_expected_one_fails_and_prints_both() {
        // The 2026-12-19 Pi 5 case: the job ended by itself after a few ms
        // where the sizing expected 15000 ms. A chain of 1000 segments of
        // 100 us runs out after about 101 ms in the fake.
        let (mut dev, _) = fake_v3d::new(Sim::default());
        let sizing = fence_source::v3d_calibrate(&mut dev).unwrap();
        assert_eq!(sizing.runout_ms, 15000);
        let short = V3dSizing {
            segments: 1000,
            ..sizing
        };
        assert_eq!(
            runout(&mut dev, short),
            (
                Word::Fail,
                "runout_ms=101 expected_ms=15000 floor_ms=12000 status=1 resets=0 short=yes"
                    .to_string()
            )
        );
        // At the floor it passes; one ms below it does not.
        assert!(!fence_source::v3d_runout_too_short(15000, 12000));
        assert!(fence_source::v3d_runout_too_short(15000, 11999));
        assert!(fence_source::v3d_runout_too_short(15000, 3));
    }

    #[test]
    fn a_hold_over_the_limit_is_blocked() {
        let (text, code, dev) = lines(
            Sim::default(),
            &run_opts(&["--hold-ms", "12000", "--checks", "hold"]),
        );
        assert_eq!(
            text,
            ["V3D-PROBE hold BLOCKED reason=v3d-hold-over-limit hold_ms=12000 limit_ms=10000"]
        );
        assert_eq!(code, 3);
        // Only the calibration's two jobs were made.
        assert_eq!(
            dev.0
                .borrow()
                .actions()
                .iter()
                .filter(|c| matches!(c, Call::HoldJob(..)))
                .count(),
            2
        );
    }

    #[test]
    fn a_failed_calibration_blocks_the_checks_that_need_it() {
        let sim = Sim {
            segment_4096: Duration::from_nanos(100),
            ..Sim::default()
        };
        let (text, code, _) = lines(sim, &ProbeOptions::default());
        assert_eq!(
            text[..3],
            [
                "V3D-PROBE ident PASS gen=71 csd=1 cpu_queue=1 multisync=1 reset_counter=0",
                "V3D-PROBE calibrate FAIL reason=v3d-calibration-failed-too-fast",
                "V3D-PROBE hold BLOCKED reason=v3d-calibration-failed-too-fast",
            ]
        );
        assert!(text[3..].iter().all(|l| l.contains("BLOCKED")));
        assert_eq!(code, 1);
        // Without the calibrate check it still runs first, silently.
        let sim = Sim::default();
        let (text, _, _) = lines(sim, &run_opts(&["--checks", "after-stall"]));
        assert_eq!(
            text,
            ["V3D-PROBE after-stall PASS signal_ms=0.120 status=1"]
        );
    }

    #[test]
    fn no_device_blocks_every_check_with_the_reason() {
        let results = blocked_all(&ProbeOptions::default(), "v3d-not-present");
        assert_eq!(results.len(), 8);
        assert_eq!(
            line(results[0].0, results[0].1 .0, &results[0].1 .1),
            "V3D-PROBE ident BLOCKED reason=v3d-not-present"
        );
        assert_eq!(exit_code(&results), 3);
        assert_eq!(exit_code(&[]), 0);
    }
}
