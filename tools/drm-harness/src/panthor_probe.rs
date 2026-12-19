//! `drm-harness panthor-probe`: the first board checks of a panthor GPU wait
//! job (`docs/fences/panthor-producer-nanopc-t6-2026-12-15.md` §6 item 7 and
//! §9), before the job's fence is trusted as a fence source.
//!
//! It opens only the panthor render node (never a card node, never a
//! display) with [`composition_fd::panthor::Producer`] and runs, in this
//! order, the checks asked for:
//!
//! - `hold`: a wait job's `sync_file` stays unsignalled for `--hold-ms`;
//! - `gpu-release`: a `SYNC_SET64` job on queue 1 signals it;
//! - `cpu-release`: a plain CPU write through the mapping, without any GPU
//!   job, signals it, or does not within [`CPU_RELEASE_BOUND`] (a result,
//!   not an error; a GPU release then ends the job);
//! - `destroy-status`: `GROUP_DESTROY` while the job waits ends its fence
//!   with an error (expected `-ECANCELED`, read from source); then a new
//!   group takes a new wait job that a release ends;
//! - `timeout-hold`: without a release, how long until the kernel ends the
//!   job and with what status (expected about 5000 ms and `-ETIMEDOUT`, read
//!   from source), and `GROUP_GET_STATE` afterwards.
//!
//! Each check prints one line `PANTHOR-PROBE <check> PASS|FAIL|BLOCKED
//! <details>`, details as `key=value` words. Every check ends by releasing
//! its job (or destroying the group when a release does not end it) and,
//! when the group is no longer usable, making a new one; the run ends by
//! destroying the group, the VM and the buffer.

use std::io;
use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use composition_fd::panthor::{GroupState, Producer};

use crate::fence_source::{self, Choice};

/// The checks, in the order they run, with their help text.
pub const CHECKS: [(Check, &str); 5] = [
    (
        Check::Hold,
        "a wait job's sync_file stays unsignalled for --hold-ms",
    ),
    (
        Check::GpuRelease,
        "a SYNC_SET64 job on queue 1 signals it; time from release to signal",
    ),
    (
        Check::CpuRelease,
        "a CPU write through the mapping alone signals it, or not within\n\
         \x20                 the bound (a result); a GPU release then ends it",
    ),
    (
        Check::DestroyStatus,
        "GROUP_DESTROY while it waits: the fence's error status (expected\n\
         \x20                 -125 ECANCELED); then a new group and a new wait job",
    ),
    (
        Check::TimeoutHold,
        "no release: time until the kernel ends the job, its status\n\
         \x20                 (expected ~5000 ms, -110 ETIMEDOUT), GROUP_GET_STATE",
    ),
];

/// `--hold-ms` default.
pub const DEFAULT_HOLD_MS: u64 = 1000;

/// How long a released (or cancelled) fence may take to end before the
/// check calls it not ended.
pub const RELEASE_WAIT: Duration = Duration::from_millis(1000);

/// How long `cpu-release` waits for the CPU write alone: well below the
/// 5000 ms job timeout, so a fence that ends later was not the write.
pub const CPU_RELEASE_BOUND: Duration = Duration::from_millis(2000);

/// How long `timeout-hold` waits for the kernel to end the job: the job
/// timeout and a margin.
pub const TIMEOUT_WAIT: Duration =
    Duration::from_millis(fence_source::PANTHOR_JOB_TIMEOUT_MS + 3000);

/// `-ECANCELED` and `-ETIMEDOUT` on Linux (asm-generic/errno.h).
pub const ECANCELED: i32 = 125;
pub const ETIMEDOUT: i32 = 110;

/// One probe check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Check {
    Hold,
    GpuRelease,
    CpuRelease,
    DestroyStatus,
    TimeoutHold,
}

impl Check {
    pub fn name(self) -> &'static str {
        match self {
            Self::Hold => "hold",
            Self::GpuRelease => "gpu-release",
            Self::CpuRelease => "cpu-release",
            Self::DestroyStatus => "destroy-status",
            Self::TimeoutHold => "timeout-hold",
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

/// The line of one check.
pub fn line(check: Check, word: Word, details: &str) -> String {
    format!("PANTHOR-PROBE {} {} {details}", check.name(), word.as_str())
}

/// The `mapping=` word of every probe line: how the sync-word buffer is mapped.
pub fn mapping_word(uncached_sync: bool) -> &'static str {
    if uncached_sync {
        "mapping=uncached"
    } else {
        "mapping=cached"
    }
}

/// [`line`] with the `mapping=` word appended to the details.
pub fn line_mapped(check: Check, word: Word, details: &str, uncached_sync: bool) -> String {
    let mapping = mapping_word(uncached_sync);
    if details.is_empty() {
        line(check, word, mapping)
    } else {
        line(check, word, &format!("{details} {mapping}"))
    }
}

/// What `panthor-probe` was asked to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeOptions {
    pub hold_ms: u64,
    /// The checks to run, deduplicated, in [`CHECKS`] order.
    pub checks: Vec<Check>,
    /// The render node to open instead of looking for panthor's.
    pub render_node: Option<PathBuf>,
    /// Map the sync-word buffer uncached (`--uncached-sync`); default cached.
    pub uncached_sync: bool,
    /// `--late-write-ms N`: the cpu-release CPU write comes N ms after the
    /// submit, once the queue has blocked, instead of right away.
    pub late_write_ms: Option<u64>,
    /// `--settle-ms N`: pause N ms before the cpu-release check submits, after
    /// the previous check's cleanup release has ended its job.
    pub settle_ms: Option<u64>,
}

impl Default for ProbeOptions {
    fn default() -> Self {
        Self {
            hold_ms: DEFAULT_HOLD_MS,
            checks: CHECKS.iter().map(|(c, _)| *c).collect(),
            render_node: None,
            uncached_sync: false,
            late_write_ms: None,
            settle_ms: None,
        }
    }
}

/// How the cpu-release check differs from its default, and how it samples
/// the device's runtime power state. The default changes nothing.
#[derive(Clone, Copy, Default)]
pub struct CpuReleaseTuning<'a> {
    pub late_write_ms: Option<u64>,
    pub settle_ms: Option<u64>,
    /// Reads the device's `power/runtime_status`; `None` samples nothing.
    pub sample: Option<&'a dyn Fn() -> String>,
}

/// What the command line of `panthor-probe` asks for.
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
            format!(
                "--checks: unknown check {name} (expected all or a list of hold, gpu-release, \
                 cpu-release, destroy-status, timeout-hold)"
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

fn positive(name: &str, text: &str) -> Result<u64, String> {
    text.parse::<u64>()
        .ok()
        .filter(|&n| n > 0)
        .ok_or_else(|| format!("{name}: not a positive number: {text}"))
}

/// Parses the arguments after `panthor-probe`.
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
            "--uncached-sync" if inline.is_none() => options.uncached_sync = true,
            "--late-write-ms" => options.late_write_ms = Some(positive(key, &value(key)?)?),
            "--settle-ms" => options.settle_ms = Some(positive(key, &value(key)?)?),
            "--checks" => options.checks = check_list(&value(key)?)?,
            "--render-node" => options.render_node = Some(PathBuf::from(value(key)?)),
            other => return Err(format!("panthor-probe: unknown argument {other}")),
        }
    }
    Ok(Parsed::Run(options))
}

/// The help of `panthor-probe`.
pub fn usage() -> String {
    let mut text = String::from(
        "Panthor probe: drm-harness panthor-probe [--hold-ms <N>] [--checks <LIST>]\n\
         \x20      [--render-node <PATH>] [--uncached-sync]\n\
         \x20      [--late-write-ms <N>] [--settle-ms <N>]\n\
         \x20 First checks of a panthor GPU wait job (docs/fences/panthor-producer-\n\
         \x20 nanopc-t6-2026-12-15.md section 6 item 7, section 9). Opens only the panthor\n\
         \x20 render node, never a card node or a display. Checks, run in this order:\n",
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
         \x20                       whose driver is panthor\n\
         \x20 --uncached-sync       map the sync-word buffer uncached (MAP_UNCACHED); every\n\
         \x20                       line carries mapping=cached|uncached [default: cached]\n\
         \x20 --late-write-ms <N>   cpu-release: write from the CPU N ms after the submit\n\
         \x20                       (queue blocked) [default: right away]\n\
         \x20 --settle-ms <N>       cpu-release: pause N ms first, after the previous\n\
         \x20                       check's cleanup release ended its job [default: 0]\n\
         \x20 cpu-release also prints value_end= (sync word at the end of the wait) and,\n\
         \x20 when the node's power/runtime_status is readable, rpm_before= rpm_after=.\n\
         \x20 Output: a FENCE-SOURCE line, then per check `PANTHOR-PROBE <check>\n\
         \x20 PASS|FAIL|BLOCKED <key=value ...>`; status is the sync_file status (1\n\
         \x20 signalled, 0 pending, negative an error). Without a usable device every\n\
         \x20 check is BLOCKED with the panthor-* reason of --fence-source panthor.\n\
         \x20 Every check releases its job; the run ends by destroying the group.\n\
         \x20 Exit 0 if all passed, 1 if one failed, 3 if none failed but one was BLOCKED.\n",
        fence_source::PANTHOR_HOLD_LIMIT_MS
    ));
    text
}

/// What the checks need of a panthor device: [`Producer`] on the board, a
/// fake in the tests.
pub trait ProbeDevice {
    type Fence;
    /// A job on queue 0 that waits until the value is at least `point`.
    fn wait_job(&mut self, point: u64) -> io::Result<Self::Fence>;
    /// A `SYNC_SET64` job on queue 1 that sets the value.
    fn release_gpu(&mut self, value: u64) -> io::Result<()>;
    /// A CPU write of the value through the mapping.
    fn release_cpu(&mut self, value: u64);
    fn read_value(&self) -> u64;
    /// The point of the next wait job. The CPU view of the value can lag
    /// the GPU's (docs/fences/panthor-timeout-hold-source.md section 4, H1),
    /// so [`run_checks`] hands out points from [`Recorded`] instead.
    fn next_point(&self) -> u64 {
        self.read_value() + 1
    }
    /// `GROUP_DESTROY`.
    fn cancel(&mut self) -> io::Result<()>;
    /// A new group.
    fn recreate(&mut self) -> io::Result<()>;
    fn has_group(&self) -> bool;
    /// `GROUP_GET_STATE`.
    fn group_state(&self) -> io::Result<GroupState>;
    /// The `sync_file` status of `fence` once it ended, waiting up to
    /// `wait`: 1 signalled, negative an error, 0 still pending after `wait`.
    fn wait(&self, fence: &Self::Fence, wait: Duration) -> io::Result<i32>;
}

/// A device plus the probe's own record of the highest value it submitted or
/// released; the next point is that plus one, whatever `read_value()` shows.
pub struct Recorded<'a, D> {
    inner: &'a mut D,
    highest: u64,
}

impl<'a, D: ProbeDevice> Recorded<'a, D> {
    pub fn new(inner: &'a mut D) -> Self {
        let highest = inner.read_value();
        Recorded { inner, highest }
    }
}

impl<D: ProbeDevice> ProbeDevice for Recorded<'_, D> {
    type Fence = D::Fence;
    fn wait_job(&mut self, point: u64) -> io::Result<D::Fence> {
        self.highest = self.highest.max(point);
        self.inner.wait_job(point)
    }
    fn release_gpu(&mut self, value: u64) -> io::Result<()> {
        self.highest = self.highest.max(value);
        self.inner.release_gpu(value)
    }
    fn release_cpu(&mut self, value: u64) {
        self.highest = self.highest.max(value);
        self.inner.release_cpu(value)
    }
    fn read_value(&self) -> u64 {
        self.inner.read_value()
    }
    fn next_point(&self) -> u64 {
        self.highest + 1
    }
    fn cancel(&mut self) -> io::Result<()> {
        self.inner.cancel()
    }
    fn recreate(&mut self) -> io::Result<()> {
        self.inner.recreate()
    }
    fn has_group(&self) -> bool {
        self.inner.has_group()
    }
    fn group_state(&self) -> io::Result<GroupState> {
        self.inner.group_state()
    }
    fn wait(&self, fence: &D::Fence, wait: Duration) -> io::Result<i32> {
        self.inner.wait(fence, wait)
    }
}

impl ProbeDevice for Producer {
    type Fence = OwnedFd;
    fn wait_job(&mut self, point: u64) -> io::Result<OwnedFd> {
        Producer::wait_job(self, point)
    }
    fn release_gpu(&mut self, value: u64) -> io::Result<()> {
        Producer::release_gpu(self, value)
    }
    fn release_cpu(&mut self, value: u64) {
        Producer::release_cpu(self, value)
    }
    fn read_value(&self) -> u64 {
        Producer::read_value(self)
    }
    fn cancel(&mut self) -> io::Result<()> {
        Producer::cancel(self)
    }
    fn recreate(&mut self) -> io::Result<()> {
        Producer::recreate(self).map_err(io::Error::from)
    }
    fn has_group(&self) -> bool {
        Producer::has_group(self)
    }
    fn group_state(&self) -> io::Result<GroupState> {
        Producer::group_state(self)
    }
    fn wait(&self, fence: &OwnedFd, wait: Duration) -> io::Result<i32> {
        use rustix::event::{poll, PollFd, PollFlags, Timespec};
        let deadline = Instant::now() + wait;
        loop {
            let status = composition_fd::sync_file::file_info(fence.as_fd())?.status;
            let left = deadline.saturating_duration_since(Instant::now());
            if status != 0 || left.is_zero() {
                return Ok(status);
            }
            let timeout = Timespec {
                tv_sec: i64::try_from(left.as_secs()).unwrap_or(i64::MAX),
                tv_nsec: i64::from(left.subsec_nanos()),
            };
            let mut fds = [PollFd::new(fence, PollFlags::IN)];
            match poll(&mut fds, Some(&timeout)) {
                Ok(_) | Err(rustix::io::Errno::INTR) => {}
                Err(e) => return Err(e.into()),
            }
        }
    }
}

/// An `io::Error` as one word: its OS error number if it has one, else its
/// kind.
fn err_word(e: &io::Error) -> String {
    match e.raw_os_error() {
        Some(n) => format!("errno-{n}"),
        None => format!("{:?}", e.kind()).to_lowercase(),
    }
}

fn status_word(status: i32) -> String {
    match status {
        0 => "pending".to_string(),
        s => s.to_string(),
    }
}

fn ms(d: Duration) -> String {
    format!("{:.3}", d.as_secs_f64() * 1000.0)
}

fn group_words(state: &io::Result<GroupState>) -> String {
    match state {
        Ok(s) => format!(
            "group_state={:#x} fatal_queues={:#x} timed_out={} fatal={} innocent={}",
            s.state,
            s.fatal_queues,
            yes(s.timed_out()),
            yes(s.fatal_fault()),
            yes(s.innocent())
        ),
        Err(e) => format!("group_state=unreadable-{}", err_word(e)),
    }
}

fn yes(b: bool) -> &'static str {
    if b {
        "yes"
    } else {
        "no"
    }
}

fn group_usable<D: ProbeDevice>(dev: &D) -> bool {
    dev.has_group() && dev.group_state().is_ok_and(|s| s.usable())
}

/// Ends a check: releases `point` with a GPU job if the group can still take
/// one, waits for `fence` to end and destroys the group if it does not, then
/// makes a new group if the current one is gone or unusable. Returns a note
/// for the details when something did not go as planned.
fn finish<D: ProbeDevice>(dev: &mut D, fence: Option<&D::Fence>, point: u64) -> Vec<String> {
    let mut notes = Vec::new();
    if group_usable(dev) {
        if let Err(e) = dev.release_gpu(point) {
            notes.push(format!("cleanup_release=failed-{}", err_word(&e)));
        }
    }
    if let Some(fence) = fence {
        match dev.wait(fence, RELEASE_WAIT) {
            Ok(0) | Err(_) => {
                let _ = dev.cancel();
                notes.push("cleanup=group-destroyed".to_string());
            }
            Ok(_) => {}
        }
    }
    if !group_usable(dev) {
        if let Err(e) = dev.recreate() {
            notes.push(format!("cleanup_recreate=failed-{}", err_word(&e)));
        }
    }
    notes
}

/// The result of one check: its word and details.
pub type Outcome = (Word, String);

fn joined(mut words: Vec<String>, notes: Vec<String>) -> String {
    words.extend(notes);
    words.join(" ")
}

/// Submits the wait job of a check; on failure releases the point anyway
/// (the job may be queued when only the export failed).
fn submit<D: ProbeDevice>(dev: &mut D, point: u64) -> Result<D::Fence, Outcome> {
    dev.wait_job(point).map_err(|e| {
        let notes = finish(dev, None, point);
        (
            Word::Fail,
            joined(
                vec![format!("wait_job=failed-{} point={point}", err_word(&e))],
                notes,
            ),
        )
    })
}

/// Runs `check` on `dev`.
#[cfg(test)]
pub fn run_check<D: ProbeDevice>(dev: &mut D, check: Check, hold_ms: u64) -> Outcome {
    run_check_tuned(dev, check, hold_ms, &CpuReleaseTuning::default())
}

/// [`run_check`] with the cpu-release options of `tuning`.
pub fn run_check_tuned<D: ProbeDevice>(
    dev: &mut D,
    check: Check,
    hold_ms: u64,
    tuning: &CpuReleaseTuning<'_>,
) -> Outcome {
    if check == Check::Hold {
        if let Some(reason) = fence_source::hold_over_limit(
            "panthor",
            hold_ms,
            Some(fence_source::PANTHOR_HOLD_LIMIT_MS),
        ) {
            return (
                Word::Blocked,
                format!("reason=hold-over-limit hold_ms={hold_ms} ({reason})"),
            );
        }
    }
    if !group_usable(dev) {
        return (Word::Blocked, "reason=panthor-group-unusable".to_string());
    }
    if let (Check::CpuRelease, Some(n)) = (check, tuning.settle_ms) {
        std::thread::sleep(Duration::from_millis(n));
    }
    let point = dev.next_point();
    let fence = match submit(dev, point) {
        Ok(f) => f,
        Err(outcome) => return outcome,
    };
    let (word, words) = match check {
        Check::Hold => hold(dev, &fence, hold_ms),
        Check::GpuRelease => gpu_release(dev, &fence, point),
        Check::CpuRelease => cpu_release(dev, &fence, point, tuning),
        Check::DestroyStatus => destroy_status(dev, &fence),
        Check::TimeoutHold => timeout_hold(dev, &fence, point),
    };
    let notes = finish(dev, Some(&fence), point);
    let words = match check {
        // The new group and job after the destroy, once the old job ended.
        Check::DestroyStatus if word == Word::Pass => {
            let (w, mut more) = after_destroy(dev);
            more.extend(notes);
            return (w, joined(words, more));
        }
        _ => joined(words, notes),
    };
    (word, words)
}

/// The fence must be pending right after the submit.
fn pending_first<D: ProbeDevice>(dev: &D, fence: &D::Fence) -> Result<(), (Word, Vec<String>)> {
    match dev.wait(fence, Duration::ZERO) {
        Ok(0) => Ok(()),
        Ok(s) => Err((
            Word::Fail,
            vec![format!(
                "ended_before_release=yes status={}",
                status_word(s)
            )],
        )),
        Err(e) => Err((
            Word::Fail,
            vec![format!("status=unreadable-{}", err_word(&e))],
        )),
    }
}

fn hold<D: ProbeDevice>(dev: &mut D, fence: &D::Fence, hold_ms: u64) -> (Word, Vec<String>) {
    let start = Instant::now();
    match dev.wait(fence, Duration::from_millis(hold_ms)) {
        Ok(0) => (
            Word::Pass,
            vec![
                format!("held_ms={}", ms(start.elapsed())),
                "status=pending".to_string(),
                format!("value={}", dev.read_value()),
            ],
        ),
        Ok(s) => (
            Word::Fail,
            vec![
                format!("ended_after_ms={}", ms(start.elapsed())),
                format!("status={}", status_word(s)),
                format!("hold_ms={hold_ms}"),
            ],
        ),
        Err(e) => (
            Word::Fail,
            vec![format!("status=unreadable-{}", err_word(&e))],
        ),
    }
}

fn gpu_release<D: ProbeDevice>(dev: &mut D, fence: &D::Fence, point: u64) -> (Word, Vec<String>) {
    if let Err(r) = pending_first(dev, fence) {
        return r;
    }
    let start = Instant::now();
    if let Err(e) = dev.release_gpu(point) {
        return (
            Word::Fail,
            vec![format!("release_gpu=failed-{}", err_word(&e))],
        );
    }
    match dev.wait(fence, RELEASE_WAIT) {
        Ok(1) => (
            Word::Pass,
            vec![
                format!("signal_ms={}", ms(start.elapsed())),
                "status=1".to_string(),
                format!("value={}", dev.read_value()),
            ],
        ),
        Ok(0) => (
            Word::Fail,
            vec![
                format!("not_signalled_within_ms={}", RELEASE_WAIT.as_millis()),
                "status=pending".to_string(),
                format!("value={}", dev.read_value()),
            ],
        ),
        Ok(s) => (
            Word::Fail,
            vec![
                format!("ended_ms={}", ms(start.elapsed())),
                format!("status={s}"),
            ],
        ),
        Err(e) => (
            Word::Fail,
            vec![format!("status=unreadable-{}", err_word(&e))],
        ),
    }
}

fn cpu_release<D: ProbeDevice>(
    dev: &mut D,
    fence: &D::Fence,
    point: u64,
    tuning: &CpuReleaseTuning<'_>,
) -> (Word, Vec<String>) {
    if let Err(r) = pending_first(dev, fence) {
        return r;
    }
    if let Some(n) = tuning.late_write_ms {
        std::thread::sleep(Duration::from_millis(n));
    }
    let rpm_before = tuning.sample.map(|f| f());
    let start = Instant::now();
    dev.release_cpu(point);
    let value = dev.read_value();
    let waited = dev.wait(fence, CPU_RELEASE_BOUND);
    let value_end = dev.read_value();
    let rpm_after = tuning.sample.map(|f| f());
    let extra = window_words(tuning, value_end, rpm_before, rpm_after);
    match waited {
        Ok(1) => (
            Word::Pass,
            [
                vec![
                    "signalled=yes".to_string(),
                    format!("signal_ms={}", ms(start.elapsed())),
                    "status=1".to_string(),
                    format!("value={value}"),
                ],
                extra,
            ]
            .concat(),
        ),
        Ok(0) => {
            // Not ended by the write alone: a result. Then a GPU job, whose
            // sync update makes the kernel re-check the wait.
            let mut words = vec![
                "signalled=no".to_string(),
                format!("within_ms={}", CPU_RELEASE_BOUND.as_millis()),
                format!("value={value}"),
            ];
            words.extend(extra);
            let gpu = Instant::now();
            let word = match dev.release_gpu(point) {
                Err(e) => {
                    words.push(format!("then_release_gpu=failed-{}", err_word(&e)));
                    Word::Fail
                }
                Ok(()) => match dev.wait(fence, RELEASE_WAIT) {
                    Ok(1) => {
                        words.push(format!("then_gpu_signal_ms={}", ms(gpu.elapsed())));
                        words.push("status=1".to_string());
                        Word::Pass
                    }
                    Ok(s) => {
                        words.push(format!("then_gpu_status={}", status_word(s)));
                        Word::Fail
                    }
                    Err(e) => {
                        words.push(format!("status=unreadable-{}", err_word(&e)));
                        Word::Fail
                    }
                },
            };
            (word, words)
        }
        Ok(s) => (
            Word::Fail,
            [
                vec![
                    format!("ended_ms={}", ms(start.elapsed())),
                    format!("status={s}"),
                ],
                extra,
            ]
            .concat(),
        ),
        Err(e) => (
            Word::Fail,
            [vec![format!("status=unreadable-{}", err_word(&e))], extra].concat(),
        ),
    }
}

/// The keys added after the cpu-release window: the options in force, the
/// sync word read back at the end of the window, the runtime power state.
fn window_words(
    tuning: &CpuReleaseTuning<'_>,
    value_end: u64,
    before: Option<String>,
    after: Option<String>,
) -> Vec<String> {
    let mut words = vec![format!("value_end={value_end}")];
    if let Some(n) = tuning.late_write_ms {
        words.push(format!("late_write_ms={n}"));
    }
    if let Some(n) = tuning.settle_ms {
        words.push(format!("settle_ms={n}"));
    }
    if let Some(s) = before {
        words.push(format!("rpm_before={s}"));
    }
    if let Some(s) = after {
        words.push(format!("rpm_after={s}"));
    }
    words
}

fn destroy_status<D: ProbeDevice>(dev: &mut D, fence: &D::Fence) -> (Word, Vec<String>) {
    if let Err(r) = pending_first(dev, fence) {
        return r;
    }
    let start = Instant::now();
    if let Err(e) = dev.cancel() {
        return (
            Word::Fail,
            vec![format!("group_destroy=failed-{}", err_word(&e))],
        );
    }
    let expected = format!("expected={}", -ECANCELED);
    match dev.wait(fence, RELEASE_WAIT) {
        Ok(s) if s < 0 => (
            Word::Pass,
            vec![
                format!("status={s}"),
                expected,
                format!("ecanceled={}", yes(s == -ECANCELED)),
                format!("ended_ms={}", ms(start.elapsed())),
            ],
        ),
        Ok(s) => (
            Word::Fail,
            vec![
                format!("status={}", status_word(s)),
                expected,
                format!("waited_ms={}", ms(start.elapsed())),
            ],
        ),
        Err(e) => (
            Word::Fail,
            vec![format!("status=unreadable-{}", err_word(&e))],
        ),
    }
}

/// After `destroy-status` (and [`finish`], which made the new group): a new
/// wait job on the new group, ended by a GPU release.
fn after_destroy<D: ProbeDevice>(dev: &mut D) -> (Word, Vec<String>) {
    if !group_usable(dev) {
        return (Word::Fail, vec!["recreate=failed".to_string()]);
    }
    let point = dev.next_point();
    let fence = match dev.wait_job(point) {
        Ok(f) => f,
        Err(e) => {
            let mut words = vec![
                "recreate=ok".to_string(),
                format!("new_wait_job=failed-{}", err_word(&e)),
            ];
            words.extend(finish(dev, None, point));
            return (Word::Fail, words);
        }
    };
    let (word, mut words) = match pending_first(dev, &fence) {
        Err((w, words)) => (w, words),
        Ok(()) => match dev.release_gpu(point) {
            Err(e) => (
                Word::Fail,
                vec![format!("new_release=failed-{}", err_word(&e))],
            ),
            Ok(()) => match dev.wait(&fence, RELEASE_WAIT) {
                Ok(1) => (Word::Pass, vec!["new_job=signalled".to_string()]),
                Ok(s) => (
                    Word::Fail,
                    vec![format!("new_job_status={}", status_word(s))],
                ),
                Err(e) => (
                    Word::Fail,
                    vec![format!("new_job_status=unreadable-{}", err_word(&e))],
                ),
            },
        },
    };
    words.insert(0, "recreate=ok".to_string());
    words.extend(finish(dev, Some(&fence), point));
    (word, words)
}

/// `point` is the probe's own record of what it submitted. The words after
/// the long-standing ones say what the CPU saw: the value before the wait and
/// after the end, to tell a stale CPU read from a GPU that did not block.
fn timeout_hold<D: ProbeDevice>(dev: &mut D, fence: &D::Fence, point: u64) -> (Word, Vec<String>) {
    let before = dev.read_value();
    if let Err((w, mut words)) = pending_first(dev, fence) {
        words.push(format!("point={point} value_before={before}"));
        return (w, words);
    }
    let start = Instant::now();
    let expected = format!(
        "expected_ms={} expected_status={}",
        fence_source::PANTHOR_JOB_TIMEOUT_MS,
        -ETIMEDOUT
    );
    let result = dev.wait(fence, TIMEOUT_WAIT);
    let elapsed = ms(start.elapsed());
    let diag = |dev: &D, status: &str| {
        format!(
            "point={point} value_before={before} value_after={} elapsed_ms={elapsed} fence_status={status}",
            dev.read_value()
        )
    };
    match result {
        Ok(s) if s < 0 => (
            Word::Pass,
            vec![
                format!("held_ms={elapsed}"),
                format!("status={s}"),
                expected,
                group_words(&dev.group_state()),
                diag(dev, &s.to_string()),
            ],
        ),
        Ok(0) => (
            Word::Fail,
            vec![
                format!("not_ended_within_ms={}", TIMEOUT_WAIT.as_millis()),
                "status=pending".to_string(),
                expected,
                group_words(&dev.group_state()),
                diag(dev, "pending"),
            ],
        ),
        Ok(s) => (
            Word::Fail,
            vec![
                format!("held_ms={elapsed}"),
                format!("status={s}"),
                "signalled_without_release=yes".to_string(),
                expected,
                group_words(&dev.group_state()),
                diag(dev, &s.to_string()),
            ],
        ),
        Err(e) => (
            Word::Fail,
            vec![
                format!("status=unreadable-{}", err_word(&e)),
                format!("point={point} value_before={before}"),
            ],
        ),
    }
}

/// Runs the checks of `options` on `dev` in order, handing each outcome to
/// `emit` as soon as it is known, and returns them all.
#[cfg(test)]
pub fn run_checks<D: ProbeDevice>(
    dev: &mut D,
    options: &ProbeOptions,
    mut emit: impl FnMut(Check, &Outcome),
) -> Vec<(Check, Outcome)> {
    let tuning = CpuReleaseTuning {
        late_write_ms: options.late_write_ms,
        settle_ms: options.settle_ms,
        sample: None,
    };
    run_checks_tuned(dev, options, &tuning, &mut emit)
}

/// [`run_checks`] with `tuning` (its option fields are used as given).
pub fn run_checks_tuned<D: ProbeDevice>(
    dev: &mut D,
    options: &ProbeOptions,
    tuning: &CpuReleaseTuning<'_>,
    mut emit: impl FnMut(Check, &Outcome),
) -> Vec<(Check, Outcome)> {
    let mut dev = Recorded::new(dev);
    options
        .checks
        .iter()
        .map(|&check| {
            let outcome = run_check_tuned(&mut dev, check, options.hold_ms, tuning);
            emit(check, &outcome);
            (check, outcome)
        })
        .collect()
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

/// `drm-harness panthor-probe` with the arguments after it.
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
        None => composition_fd::panthor::find_render_node(
            Path::new(composition_fd::vgem::SYS_CLASS_DRM),
            Path::new(composition_fd::vgem::DEV_DRI),
            composition_fd::panthor::PANTHOR_DRIVER_NAME,
        ),
    };
    let mut node = None;
    let (choice, device) = fence_source::open_panthor(find, |path| {
        node = Some(path.to_path_buf());
        fence_source::open_panthor_device_with(
            path,
            composition_fd::panthor::ProducerOptions {
                uncached_sync: options.uncached_sync,
            },
        )
    });
    println!("{}", fence_source::source_line(&choice));
    let results = match (choice, device) {
        (Choice::None { reason }, _) => blocked_all(&options, &reason),
        (_, None) => blocked_all(&options, "panthor-group-unusable"),
        (_, Some(mut device)) => {
            let gpu = device.gpu_info();
            println!(
                "panthor_probe node={} gpu_id={:#x} csf_id={:#x} hold_ms={}",
                node.as_deref().unwrap_or(Path::new("?")).display(),
                gpu.gpu_id,
                gpu.csf_id,
                options.hold_ms
            );
            let status_path = node.as_deref().and_then(|n| {
                composition_fd::panthor::runtime_status_path(
                    Path::new(composition_fd::vgem::SYS_CLASS_DRM),
                    n,
                )
            });
            let sample =
                move || composition_fd::panthor::read_runtime_status(status_path.as_deref());
            let tuning = CpuReleaseTuning {
                late_write_ms: options.late_write_ms,
                settle_ms: options.settle_ms,
                sample: Some(&sample),
            };
            let results =
                run_checks_tuned(&mut device, &options, &tuning, |check, (word, details)| {
                    println!(
                        "{}",
                        line_mapped(check, *word, details, options.uncached_sync)
                    )
                });
            // Release whatever is left, then destroy the group; dropping the
            // device destroys the VM and the buffer and closes the node.
            let last = device.read_value() + 1;
            if group_usable(&device) {
                let _ = device.release_gpu(last);
            }
            let _ = device.cancel();
            drop(device);
            return ExitCode::from(exit_code(&results));
        }
    };
    for (check, (word, details)) in &results {
        println!(
            "{}",
            line_mapped(*check, *word, details, options.uncached_sync)
        );
    }
    ExitCode::from(exit_code(&results))
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_fd::panthor::GROUP_STATE_TIMEDOUT;
    use std::cell::{Cell, RefCell};

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn run_opts(list: &[&str]) -> ProbeOptions {
        match parse(&args(list)).unwrap() {
            Parsed::Run(o) => o,
            Parsed::Help => panic!("help"),
        }
    }

    // --- arguments ---

    #[test]
    fn panthor_probe_defaults() {
        let o = run_opts(&[]);
        assert_eq!(o.hold_ms, 1000);
        assert_eq!(
            o.checks,
            vec![
                Check::Hold,
                Check::GpuRelease,
                Check::CpuRelease,
                Check::DestroyStatus,
                Check::TimeoutHold
            ]
        );
        assert_eq!(o.render_node, None);
    }

    #[test]
    fn panthor_probe_flags() {
        let o = run_opts(&[
            "--hold-ms",
            "3000",
            "--checks",
            "timeout-hold,hold,hold",
            "--render-node=/dev/dri/renderD129",
        ]);
        assert_eq!(o.hold_ms, 3000);
        assert_eq!(o.checks, vec![Check::Hold, Check::TimeoutHold]);
        assert_eq!(o.render_node, Some(PathBuf::from("/dev/dri/renderD129")));
        assert_eq!(run_opts(&["--checks=all"]).checks.len(), 5);
        assert_eq!(parse(&args(&["--help"])).unwrap(), Parsed::Help);
        assert_eq!(parse(&args(&["-h"])).unwrap(), Parsed::Help);
    }

    #[test]
    fn panthor_probe_bad_arguments() {
        for (list, needle) in [
            (&["--checks", "hold,nope"][..], "unknown check nope"),
            (&["--checks", ","][..], "no check"),
            (&["--hold-ms", "x"][..], "not a positive number"),
            (&["--hold-ms", "0"][..], "not a positive number"),
            (&["--hold-ms"][..], "needs a value"),
            (&["--render-node", "--checks"][..], "needs a value"),
            (
                &["--device", "/dev/dri/card0"][..],
                "unknown argument --device",
            ),
        ] {
            let e = parse(&args(list)).unwrap_err();
            assert!(e.contains(needle), "{list:?}: {e}");
        }
    }

    #[test]
    fn panthor_probe_uncached_flag_parse() {
        assert!(!run_opts(&[]).uncached_sync);
        assert!(run_opts(&["--uncached-sync"]).uncached_sync);
        let o = run_opts(&["--uncached-sync", "--hold-ms", "100"]);
        assert!(o.uncached_sync && o.hold_ms == 100);
        assert!(parse(&args(&["--uncached-sync=1"])).is_err());
        assert_eq!(
            line_mapped(Check::Hold, Word::Pass, "held_ms=1", true),
            "PANTHOR-PROBE hold PASS held_ms=1 mapping=uncached"
        );
        assert_eq!(
            line_mapped(Check::Hold, Word::Blocked, "", false),
            "PANTHOR-PROBE hold BLOCKED mapping=cached"
        );
        assert!(usage().contains("--uncached-sync"));
    }

    #[test]
    fn panthor_probe_usage_documents_every_check() {
        let text = usage();
        for (check, _) in CHECKS {
            assert!(text.contains(check.name()), "{}", check.name());
        }
        for flag in ["--hold-ms", "--checks", "--render-node", "PANTHOR-PROBE"] {
            assert!(text.contains(flag), "{flag}");
        }
    }

    // --- lines ---

    #[test]
    fn panthor_probe_line_format() {
        assert_eq!(
            line(Check::GpuRelease, Word::Pass, "signal_ms=0.412 status=1"),
            "PANTHOR-PROBE gpu-release PASS signal_ms=0.412 status=1"
        );
        assert_eq!(
            line(
                Check::TimeoutHold,
                Word::Blocked,
                "reason=panthor-not-present"
            ),
            "PANTHOR-PROBE timeout-hold BLOCKED reason=panthor-not-present"
        );
        assert_eq!(
            line(Check::DestroyStatus, Word::Fail, "status=1"),
            "PANTHOR-PROBE destroy-status FAIL status=1"
        );
        assert_eq!(ms(Duration::from_micros(1500)), "1.500");
        assert_eq!(status_word(0), "pending");
        assert_eq!(status_word(-125), "-125");
        assert_eq!(err_word(&io::Error::from_raw_os_error(16)), "errno-16");
        assert_eq!(
            err_word(&io::Error::new(io::ErrorKind::NotConnected, "x")),
            "notconnected"
        );
    }

    #[test]
    fn panthor_probe_blocked_all_and_exit_code() {
        let o = run_opts(&["--checks", "hold,cpu-release"]);
        let r = blocked_all(&o, "panthor-not-present");
        let lines: Vec<String> = r.iter().map(|(c, (w, d))| line(*c, *w, d)).collect();
        assert_eq!(
            lines,
            vec![
                "PANTHOR-PROBE hold BLOCKED reason=panthor-not-present",
                "PANTHOR-PROBE cpu-release BLOCKED reason=panthor-not-present",
            ]
        );
        assert_eq!(exit_code(&r), 3);
        let pass = (Check::Hold, (Word::Pass, String::new()));
        let fail = (Check::Hold, (Word::Fail, String::new()));
        assert_eq!(exit_code(std::slice::from_ref(&pass)), 0);
        assert_eq!(exit_code(&[pass, fail, r[0].clone()]), 1);
    }

    // --- checks on a fake device ---

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Op {
        Wait(u64),
        Gpu(u64),
        Cpu(u64),
        Cancel,
        Recreate,
    }

    /// A panthor device in memory: a wait value, one group, fences as
    /// (point, status). A fence ends when the value reached its point and a
    /// GPU job raised a sync update (or, with `cpu_wakes`, at once), with
    /// the cancel status on `cancel`, and with -ETIMEDOUT when waited on for
    /// the whole job timeout, which marks the group timed out.
    struct Fake {
        value: u64,
        group: bool,
        timed_out: Cell<bool>,
        fences: RefCell<Vec<(u64, i32)>>,
        update: bool,
        cpu_wakes: bool,
        gpu_release_works: bool,
        submit_error: Option<i32>,
        cancel_status: i32,
        recreate_fails: bool,
        ops: Vec<Op>,
    }

    impl Fake {
        fn new() -> Self {
            Fake {
                value: 0,
                group: true,
                timed_out: Cell::new(false),
                fences: RefCell::new(Vec::new()),
                update: false,
                cpu_wakes: false,
                gpu_release_works: true,
                submit_error: None,
                cancel_status: -ECANCELED,
                recreate_fails: false,
                ops: Vec::new(),
            }
        }
        fn none_pending(&self) -> bool {
            self.fences.borrow().iter().all(|(_, s)| *s != 0)
        }
    }

    impl ProbeDevice for Fake {
        type Fence = usize;
        fn wait_job(&mut self, point: u64) -> io::Result<usize> {
            self.ops.push(Op::Wait(point));
            if let Some(errno) = self.submit_error {
                return Err(io::Error::from_raw_os_error(errno));
            }
            if !self.group {
                return Err(io::Error::from(io::ErrorKind::NotConnected));
            }
            let mut f = self.fences.borrow_mut();
            f.push((point, 0));
            Ok(f.len() - 1)
        }
        fn release_gpu(&mut self, value: u64) -> io::Result<()> {
            self.ops.push(Op::Gpu(value));
            if !self.group || self.timed_out.get() {
                return Err(io::Error::from_raw_os_error(22));
            }
            if self.gpu_release_works {
                self.value = self.value.max(value);
                self.update = true;
            }
            Ok(())
        }
        fn release_cpu(&mut self, value: u64) {
            self.ops.push(Op::Cpu(value));
            self.value = value;
        }
        fn read_value(&self) -> u64 {
            self.value
        }
        fn cancel(&mut self) -> io::Result<()> {
            self.ops.push(Op::Cancel);
            if self.group {
                for f in self.fences.borrow_mut().iter_mut() {
                    if f.1 == 0 {
                        f.1 = self.cancel_status;
                    }
                }
            }
            self.group = false;
            Ok(())
        }
        fn recreate(&mut self) -> io::Result<()> {
            let _ = self.cancel();
            self.ops.push(Op::Recreate);
            if self.recreate_fails {
                return Err(io::Error::from_raw_os_error(12));
            }
            self.group = true;
            self.timed_out.set(false);
            self.update = false;
            Ok(())
        }
        fn has_group(&self) -> bool {
            self.group
        }
        fn group_state(&self) -> io::Result<GroupState> {
            if !self.group {
                return Err(io::Error::from(io::ErrorKind::NotConnected));
            }
            Ok(GroupState {
                state: if self.timed_out.get() {
                    GROUP_STATE_TIMEDOUT
                } else {
                    0
                },
                fatal_queues: 0,
            })
        }
        fn wait(&self, fence: &usize, wait: Duration) -> io::Result<i32> {
            let mut fences = self.fences.borrow_mut();
            let (point, status) = &mut fences[*fence];
            if *status == 0 && self.value >= *point && (self.cpu_wakes || self.update) {
                *status = 1;
            }
            if *status == 0 && wait >= TIMEOUT_WAIT {
                *status = -ETIMEDOUT;
                self.timed_out.set(true);
            }
            Ok(*status)
        }
    }

    fn lines_of(results: &[(Check, Outcome)]) -> Vec<String> {
        results.iter().map(|(c, (w, d))| line(*c, *w, d)).collect()
    }

    #[test]
    fn panthor_probe_all_checks_on_fake() {
        let mut dev = Fake::new();
        let results = run_checks(&mut dev, &ProbeOptions::default(), |_, _| {});
        let lines = lines_of(&results);
        let words: Vec<Word> = results.iter().map(|(_, (w, _))| *w).collect();
        assert_eq!(words, vec![Word::Pass; 5], "{lines:#?}");
        assert!(
            lines[0].starts_with("PANTHOR-PROBE hold PASS held_ms="),
            "{}",
            lines[0]
        );
        assert!(lines[0].contains("status=pending"));
        assert!(lines[1].contains("signal_ms=") && lines[1].contains("status=1"));
        // The fake's earlier GPU release left a sync update behind, so the
        // CPU write ends this wait; without one see the dedicated test.
        assert!(lines[2].contains("signalled=yes"), "{}", lines[2]);
        assert!(
            lines[3].contains("status=-125 expected=-125 ecanceled=yes"),
            "{}",
            lines[3]
        );
        assert!(lines[3].contains("recreate=ok") && lines[3].contains("new_job=signalled"));
        assert!(lines[4].contains("status=-110"), "{}", lines[4]);
        assert!(lines[4].contains("timed_out=yes"), "{}", lines[4]);
        // Every job ended, and the timed-out group was replaced.
        assert!(dev.none_pending());
        assert!(dev.group && !dev.timed_out.get());
        assert_eq!(dev.ops.last(), Some(&Op::Recreate));
        let points: Vec<u64> = dev
            .ops
            .iter()
            .filter_map(|o| match o {
                Op::Wait(p) => Some(*p),
                _ => None,
            })
            .collect();
        assert!(points.windows(2).all(|w| w[0] <= w[1]), "{points:?}");
    }

    #[test]
    fn panthor_probe_cpu_write_that_does_not_end_the_wait() {
        let mut dev = Fake::new();
        let (w, d) = run_check(&mut dev, Check::CpuRelease, 1000);
        assert_eq!(w, Word::Pass, "{d}");
        assert!(d.starts_with("signalled=no within_ms=2000 value=1"), "{d}");
        assert!(d.contains("then_gpu_signal_ms="), "{d}");
        assert_eq!(dev.ops[..3], [Op::Wait(1), Op::Cpu(1), Op::Gpu(1)]);
        assert!(dev.none_pending());
    }

    #[test]
    fn panthor_probe_cpu_write_that_ends_the_wait() {
        let mut dev = Fake::new();
        dev.cpu_wakes = true;
        let (w, d) = run_check(&mut dev, Check::CpuRelease, 1000);
        assert_eq!(w, Word::Pass);
        assert!(d.starts_with("signalled=yes signal_ms="), "{d}");
        assert!(!dev.ops.contains(&Op::Cancel));
        assert!(dev.none_pending());
    }

    #[test]
    fn panthor_probe_new_option_parse() {
        let o = run_opts(&[]);
        assert!(o.late_write_ms.is_none() && o.settle_ms.is_none());
        let o = run_opts(&["--late-write-ms", "50", "--settle-ms=200"]);
        assert_eq!((o.late_write_ms, o.settle_ms), (Some(50), Some(200)));
        for bad in [
            &["--late-write-ms"][..],
            &["--late-write-ms", "0"],
            &["--settle-ms", "x"],
            &["--settle-ms=-1"],
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad:?}");
        }
        let u = usage();
        for key in [
            "--late-write-ms",
            "--settle-ms",
            "value_end=",
            "rpm_before=",
        ] {
            assert!(u.contains(key), "{key}");
        }
    }

    #[test]
    fn panthor_probe_window_keys_are_appended() {
        let mut dev = Fake::new();
        let sample = || "active".to_string();
        let tuning = CpuReleaseTuning {
            late_write_ms: Some(1),
            settle_ms: Some(1),
            sample: Some(&sample),
        };
        let (w, d) = run_check_tuned(&mut dev, Check::CpuRelease, 1000, &tuning);
        assert_eq!(w, Word::Pass, "{d}");
        assert!(
            d.starts_with("signalled=no within_ms=2000 value=1 value_end=1"),
            "{d}"
        );
        assert!(
            d.contains("late_write_ms=1 settle_ms=1 rpm_before=active rpm_after=active"),
            "{d}"
        );
        assert!(d.contains("then_gpu_signal_ms="), "{d}");
        let mut dev = Fake::new();
        dev.cpu_wakes = true;
        let (_, d) = run_check_tuned(&mut dev, Check::CpuRelease, 1000, &tuning);
        assert!(d.starts_with("signalled=yes signal_ms="), "{d}");
        assert!(d.contains("value=1 value_end=1 late_write_ms=1"), "{d}");
        // Without options the default line gains only value_end.
        let mut dev = Fake::new();
        let (_, d) = run_check(&mut dev, Check::CpuRelease, 1000);
        assert!(d.contains("value=1 value_end=1 then_gpu"), "{d}");
        assert!(!d.contains("rpm_") && !d.contains("late_write"), "{d}");
    }

    #[test]
    fn panthor_probe_hold_over_limit_is_blocked() {
        let mut dev = Fake::new();
        let (w, d) = run_check(&mut dev, Check::Hold, 4001);
        assert_eq!(w, Word::Blocked);
        assert!(d.starts_with("reason=hold-over-limit hold_ms=4001"), "{d}");
        assert!(d.contains("holds up to 4000 ms"), "{d}");
        assert!(dev.ops.is_empty(), "no job for a blocked hold");
        let (w, _) = run_check(&mut dev, Check::Hold, 4000);
        assert_eq!(w, Word::Pass);
        assert!(dev.none_pending());
    }

    #[test]
    fn panthor_probe_destroy_without_error_fails() {
        let mut dev = Fake::new();
        dev.cancel_status = 1;
        let (w, d) = run_check(&mut dev, Check::DestroyStatus, 1000);
        assert_eq!(w, Word::Fail);
        assert!(d.starts_with("status=1 expected=-125"), "{d}");
        assert!(dev.group, "a new group after the check");
    }

    #[test]
    fn panthor_probe_recreate_failure() {
        let mut dev = Fake::new();
        dev.recreate_fails = true;
        let (w, d) = run_check(&mut dev, Check::DestroyStatus, 1000);
        assert_eq!(w, Word::Fail);
        assert!(d.contains("recreate=failed"), "{d}");
        // The next check has no group to run on.
        let (w, d) = run_check(&mut dev, Check::GpuRelease, 1000);
        assert_eq!(w, Word::Blocked);
        assert_eq!(d, "reason=panthor-group-unusable");
    }

    #[test]
    fn panthor_probe_gpu_release_that_does_not_signal() {
        let mut dev = Fake::new();
        dev.gpu_release_works = false;
        let (w, d) = run_check(&mut dev, Check::GpuRelease, 1000);
        assert_eq!(w, Word::Fail);
        assert!(d.starts_with("not_signalled_within_ms=1000"), "{d}");
        // Cleanup destroyed the group to end the job, then made a new one.
        assert!(d.contains("cleanup=group-destroyed"), "{d}");
        assert!(dev.none_pending());
        assert!(dev.group);
    }

    #[test]
    fn panthor_probe_wait_job_failure_still_releases() {
        let mut dev = Fake::new();
        dev.value = 7;
        dev.submit_error = Some(16);
        let (w, d) = run_check(&mut dev, Check::Hold, 1000);
        assert_eq!(w, Word::Fail);
        assert_eq!(d, "wait_job=failed-errno-16 point=8");
        assert_eq!(dev.ops, vec![Op::Wait(8), Op::Gpu(8)]);
    }

    #[test]
    fn panthor_probe_timeout_hold_reads_group_state() {
        let mut dev = Fake::new();
        let (w, d) = run_check(&mut dev, Check::TimeoutHold, 1000);
        assert_eq!(w, Word::Pass, "{d}");
        assert!(
            d.contains("status=-110 expected_ms=5000 expected_status=-110"),
            "{d}"
        );
        assert!(
            d.contains("group_state=0x1 fatal_queues=0x0 timed_out=yes"),
            "{d}"
        );
        // No release into the dead group; a new group instead.
        assert!(
            !dev.ops.iter().any(|o| matches!(o, Op::Gpu(_))),
            "{:?}",
            dev.ops
        );
        assert_eq!(dev.ops.last(), Some(&Op::Recreate));
    }

    /// A fake whose CPU read lags the GPU: it shows one less than the value
    /// the GPU reached, as in the 2 FAILs of the first nanopc-t6-2 session.
    struct Stale(Fake);

    impl ProbeDevice for Stale {
        type Fence = usize;
        fn wait_job(&mut self, p: u64) -> io::Result<usize> {
            self.0.wait_job(p)
        }
        fn release_gpu(&mut self, v: u64) -> io::Result<()> {
            self.0.release_gpu(v)
        }
        fn release_cpu(&mut self, v: u64) {
            self.0.release_cpu(v)
        }
        fn read_value(&self) -> u64 {
            self.0.value.saturating_sub(1)
        }
        fn cancel(&mut self) -> io::Result<()> {
            self.0.cancel()
        }
        fn recreate(&mut self) -> io::Result<()> {
            self.0.recreate()
        }
        fn has_group(&self) -> bool {
            self.0.has_group()
        }
        fn group_state(&self) -> io::Result<GroupState> {
            self.0.group_state()
        }
        fn wait(&self, f: &usize, w: Duration) -> io::Result<i32> {
            self.0.wait(f, w)
        }
    }

    #[test]
    fn panthor_probe_timeout_hold_uses_own_record_not_stale_read() {
        let mut dev = Stale(Fake::new());
        let options = run_opts(&["--checks", "destroy-status,timeout-hold"]);
        let results = run_checks(&mut dev, &options, |_, _| {});
        let lines = lines_of(&results);
        assert_eq!(results[1].1 .0, Word::Pass, "{lines:#?}");
        // The destroy-status run released 1 then 2 (the new job); a lagging
        // read shows 1, so read_value()+1 would be 2 and not block.
        let d = &results[1].1 .1;
        assert!(d.contains("point=3 value_before=1"), "{d}");
        assert!(d.contains("value_after=1"), "{d}");
        assert!(
            d.contains("elapsed_ms=") && d.contains("fence_status=-110"),
            "{d}"
        );
        assert!(lines[1].starts_with("PANTHOR-PROBE timeout-hold PASS held_ms="));
        assert!(lines[1].contains("status=-110 expected_ms=5000 expected_status=-110"));
    }

    #[test]
    fn panthor_probe_recorded_point_follows_highest_value() {
        let mut fake = Fake::new();
        fake.value = 4;
        let mut dev = Recorded::new(&mut fake);
        assert_eq!(dev.next_point(), 5);
        dev.release_cpu(9);
        dev.release_gpu(7).unwrap();
        assert_eq!(dev.next_point(), 10);
    }
}
