//! The implicit dma-buf sync scenarios: `implicit-hold`,
//! `implicit-override`, and the group `implicit` that runs them in that
//! order. What they check is in `docs/fences/implicit-sync.md`, section
//! "Scenarios in drm-harness".
//!
//! Both show frame A, then export frame B's scanout buffers (dumb buffers)
//! as dma-bufs with `DrmBackend::export_dmabuf` and attach an unsignalled
//! fence of the source (a `sw_sync` fence, with `vgem` the `sync_file`
//! a fenced vgem buffer's dma-buf exports, with `panthor` the
//! `sync_file` of a GPU wait job, or with `v3d` that of a GPU hold job) to
//! each as a write fence with `DMA_BUF_IOCTL_IMPORT_SYNC_FILE`
//! (`composition_fd::dma_buf`).
//!
//! - `implicit-hold` commits B without `IN_FENCE_FD`: a driver that waits on
//!   the framebuffer's implicit fences must hold B back for `--hold-ms`,
//!   keep frame A and its buffers, and latch B once the fence is signalled.
//! - `implicit-override` commits B with an `IN_FENCE_FD` that is already
//!   signalled: the explicit fence replaces the implicit write fences
//!   (`docs/fences/implicit-sync.md` §2), so B must latch without waiting.
//!   If the kernel waits instead, the scenario FAILs and says so.
//!
//! The fence source, `--fence-source`, `--hold-ms`, the `FENCE-SOURCE` line,
//! the verdict lines and the cleanup are those of the in-fence scenarios
//! ([`crate::fences`]): every fence created is signalled before the session
//! closes, on every path, and a hold the source cannot make is BLOCKED as
//! its limit: the limit is the source's own
//! ([`crate::fence_source::FenceSource::hold_limit_ms`]; `vgem` above
//! [`crate::fence_source::VGEM_HOLD_LIMIT_MS`], `panthor` above
//! [`crate::fence_source::PANTHOR_HOLD_LIMIT_MS`], `v3d` above
//! [`crate::fence_source::V3D_HOLD_LIMIT_MS`]). With `panthor` the
//! fence attached is a GPU wait job's, released by a GPU job; with `v3d` a
//! GPU hold job's, released by a CPU store into its control list. A software
//! timeline is not a producer: a pass with `sw_sync` or `vgem` says how the
//! kernel treats a dma-buf's write fences, nothing about a GPU.

use std::io;
use std::os::fd::{AsFd, OwnedFd};
use std::path::Path;

use composition_core::SubmissionId;
use composition_fd::dma_buf::{self, SyncAccess};

use crate::fence_caps;
use crate::fence_judge::{
    self, HoldObservation, ImplicitHoldObservation, OverrideObservation, Verdict,
};
use crate::fence_source;
use crate::fences::{
    any_released, collect, commit_fenced, dropped, end_of, flip_ns, missing_in_fence, new_fence,
    presented, settle, setup, signal_now, step, FenceEnd, FenceGuard, FenceOptions, Fenced,
    Pictures, A_EXPECT, B_EXPECT,
};
use crate::record::{list, Record};
use crate::session::{describe, planes_of, Options, Session, LATCH_TIMEOUT};
use crate::trace::now_ns;

/// The implicit-sync scenarios in the order `implicit` runs them, with
/// their help.
pub const SCENARIOS: [(&str, &str); 2] = [
    (
        "implicit-hold",
        "frame A, then frame B without IN_FENCE_FD and an unsignalled\n\
         \x20                   write fence on B's exported dma-buf, held --hold-ms; B must\n\
         \x20                   not latch and A's buffers must stay; then the signal latches B",
    ),
    (
        "implicit-override",
        "the same, but B committed with an already signalled IN_FENCE_FD;\n\
         \x20                   B must latch without waiting for the implicit fence",
    ),
];

/// The group that runs both.
pub const GROUP: &str = "implicit";

/// Whether `name` is an implicit-sync scenario or the group.
pub fn is_implicit_scenario(name: &str) -> bool {
    name == GROUP || SCENARIOS.iter().any(|(n, _)| *n == name)
}

/// The scenarios `name` runs, in order.
pub fn selected(name: &str) -> Vec<&'static str> {
    SCENARIOS
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| name == GROUP || *n == name)
        .collect()
}

/// The verdict of a scenario that cannot run with this source: both need
/// one.
pub fn blocked_by_source(have_source: bool) -> Option<Verdict> {
    (!have_source).then(fence_judge::blocked_no_source)
}

/// The verdict for a failed `DMA_BUF_IOCTL_IMPORT_SYNC_FILE`: BLOCKED on
/// `ENOTTY` (no such ioctl), else an error.
pub fn import_failure(error: &io::Error) -> Result<Verdict, String> {
    if error.raw_os_error() == Some(rustix::io::Errno::NOTTY.raw_os_error()) {
        Ok(fence_judge::blocked_no_import_sync_file())
    } else {
        Err(format!("DMA_BUF_IOCTL_IMPORT_SYNC_FILE: {error}"))
    }
}

/// Runs the scenarios `scenario` selects and prints their verdicts.
/// Returns `(passed, failed, blocked)`.
pub fn run(options: &Options, fo: &FenceOptions, device: &Path, scenario: &str) -> (u32, u32, u32) {
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    let (choice, source) = crate::fences::open_source(fo.requested, &mounts);
    println!("{}", fence_source::source_line(&choice));
    crate::fences::source_info(source.as_deref());
    crate::fences::source_record(&choice, source.as_deref());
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
    // One engine session for the run, as in the fence scenarios.
    let mut session = None;
    let (mut passed, mut failed, mut blocked) = (0, 0, 0);
    for name in selected(scenario) {
        let verdict = blocked_by_source(guard.is_some()).or_else(|| {
            crate::fences::blocked_by_hold_limit(
                name,
                crate::fences::source_name(&choice),
                fo.hold_ms,
                limit,
            )
        });
        let end = match verdict {
            Some(verdict) => FenceEnd {
                verdict,
                cut_off: false,
            },
            None => end_of(
                name,
                run_one(name, options, fo, &mut session, scenario, guard.as_mut()),
            ),
        };
        println!("{}", fence_judge::verdict_line(name, &end.verdict));
        match end.verdict {
            Verdict::Pass(_) => passed += 1,
            Verdict::Fail(_) => failed += 1,
            Verdict::Blocked(_) => blocked += 1,
        }
        if end.cut_off || crate::stop::requested() {
            break;
        }
    }
    if let Some(guard) = guard.as_mut() {
        let result = guard.finish();
        if let Some(s) = session.as_mut() {
            settle(s);
        }
        Record::new("fence_cleanup")
            .field("signalled_to", guard.last_point())
            .field(
                "result",
                result.map_or_else(|e| e.to_string(), |()| "ok".to_string()),
            )
            .emit();
    }
    // The session closes here, before the guard: every fence is signalled.
    drop(session);
    (passed, failed, blocked)
}

/// Runs one scenario on the run's session (opened here if it is not yet),
/// then signals every fence created so far and lets a commit still waiting
/// on one latch, also after an error or a stop.
fn run_one(
    name: &str,
    options: &Options,
    fo: &FenceOptions,
    session: &mut Option<Session>,
    label: &str,
    guard: Option<&mut FenceGuard>,
) -> Result<Verdict, String> {
    let Some(g) = guard else {
        return Ok(fence_judge::blocked_no_source());
    };
    if session.is_none() {
        *session = Some(Session::open(options, label)?);
    }
    let Some(s) = session.as_mut() else {
        return Err("no session".into());
    };
    let result = match name {
        "implicit-hold" => hold(s, g, fo),
        "implicit-override" => over(s, g, fo),
        other => Err(format!("unknown implicit-sync scenario {other}")),
    };
    let cleanup = g.finish();
    settle(s);
    match (result, cleanup) {
        (Ok(_), Err(error)) => Err(format!("signal the timeline at the end: {error}")),
        (result, _) => result,
    }
}

/// Exports frame B's buffers as dma-bufs. `Err` is the BLOCKED verdict.
fn export_b(s: &Session, p: &Pictures, name: &str) -> Result<Vec<OwnedFd>, Verdict> {
    let mut fds = Vec::new();
    for &b in &p.b_buffers {
        match s.engine.backend().export_dmabuf(b) {
            Ok(fd) => fds.push(fd),
            Err(error) => {
                Record::new("implicit_export")
                    .field("scenario", name)
                    .field("buffer", b.0)
                    .field("error", &error)
                    .emit();
                return Err(fence_judge::blocked_export(&error.to_string()));
            }
        }
    }
    Ok(fds)
}

/// Attaches `fence` to every dma-buf in `dmabufs` as a write fence.
/// `Ok(Some(verdict))` if the ioctl is missing.
fn attach(
    dmabufs: &[OwnedFd],
    fence: &OwnedFd,
    name: &str,
    point: u32,
) -> Result<Option<Verdict>, String> {
    for dmabuf in dmabufs {
        if let Err(error) =
            dma_buf::import_sync_file(dmabuf.as_fd(), fence.as_fd(), SyncAccess::Write)
        {
            Record::new("implicit_import")
                .field("scenario", name)
                .field("error", &error)
                .emit();
            return import_failure(&error).map(Some);
        }
    }
    Record::new("implicit_fence")
        .field("scenario", name)
        .field("point", point)
        .field("access", "write")
        .field("dmabufs", dmabufs.len())
        .field("t_ns", now_ns())
        .emit();
    Ok(None)
}

/// Commits frame B with no `IN_FENCE_FD`: its buffers are ready to the
/// engine (drawn and finished by `setup`).
fn commit_unfenced(s: &mut Session, p: &mut Pictures, name: &str) -> Result<SubmissionId, String> {
    s.tick();
    let frame = s.frame(&p.b_layers);
    let plan = s
        .engine
        .validate(&frame)
        .map_err(|e| format!("validate B: {}", describe(&e)))?;
    s.print_plan(&format!("{name}-b"), &p.b_layers, &plan);
    let submission = s
        .engine
        .commit(&frame, &plan)
        .map_err(|e| format!("commit B: {}", describe(&e)))?;
    p.submitted += 1;
    Record::new("commit")
        .field("step", format!("{name}-b"))
        .field("submission", submission.0)
        .field("fenced", "no")
        .field("implicit", "write")
        .field("planes", list(planes_of(&plan)))
        .emit();
    Ok(submission)
}

fn ms_between(from_ns: u64, to_ns: u64) -> f64 {
    to_ns.saturating_sub(from_ns) as f64 / 1e6
}

/// `implicit-hold`.
fn hold(s: &mut Session, g: &mut FenceGuard, fo: &FenceOptions) -> Result<Verdict, String> {
    const NAME: &str = "implicit-hold";
    let latch_ms = LATCH_TIMEOUT.as_millis() as u64;
    let mut p = setup(s, NAME)?;
    let dmabufs = match export_b(s, &p, NAME) {
        Ok(fds) => fds,
        Err(blocked) => return Ok(blocked),
    };
    let (point, fence) = new_fence(g)?;
    if let Some(blocked) = attach(&dmabufs, &fence, NAME, point)? {
        return Ok(blocked);
    }
    let submission = commit_unfenced(s, &mut p, NAME)?;
    step(&format!("{NAME}-start"), A_EXPECT);
    let held = collect(s, fo.hold_ms, |_| false)?;
    step(&format!("{NAME}-end"), A_EXPECT);
    let b = presented(&held, submission).is_some();
    let hold_obs = HoldObservation {
        b_latched: b,
        b_presented: b,
        a_released: any_released(&held, &p.a_buffers),
    };
    let dropped_in_hold = dropped(&held, submission);
    let t_signal = signal_now(g, NAME, 1, submission, point)?;
    step(&format!("{NAME}-signalled"), B_EXPECT);
    let after = collect(s, latch_ms, |e| {
        presented(e, submission).is_some() || dropped(e, submission)
    })?;
    let signal_to_latch_ms = presented(&after, submission)
        .map(|seen| ms_between(t_signal, flip_ns(s, submission).unwrap_or(seen)));
    let obs = ImplicitHoldObservation {
        hold: hold_obs,
        b_dropped: dropped_in_hold || dropped(&after, submission),
        signal_to_latch_ms,
    };
    Record::new("implicit_hold")
        .field("hold_ms", fo.hold_ms)
        .field("b_latched_in_hold", b)
        .field("a_released_in_hold", hold_obs.a_released)
        .field("b_dropped", obs.b_dropped)
        .field(
            "signal_to_latch_ms",
            signal_to_latch_ms.map_or_else(|| "none".to_string(), |ms| format!("{ms:.3}")),
        )
        .emit();
    drop(dmabufs);
    Ok(fence_judge::judge_implicit_hold(fo.hold_ms, latch_ms, obs))
}

/// `implicit-override`.
fn over(s: &mut Session, g: &mut FenceGuard, fo: &FenceOptions) -> Result<Verdict, String> {
    const NAME: &str = "implicit-override";
    let latch_ms = LATCH_TIMEOUT.as_millis() as u64;
    let mut p = setup(s, NAME)?;
    if let Some(id) = missing_in_fence(s, &p.a_plan) {
        return Ok(fence_judge::blocked_missing_plane(id));
    }
    let dmabufs = match export_b(s, &p, NAME) {
        Ok(fds) => fds,
        Err(blocked) => return Ok(blocked),
    };
    // The explicit fence first, signalled at once: the implicit one gets a
    // later point on the same timeline, so it stays unsignalled.
    let (explicit_point, explicit) = new_fence(g)?;
    g.signal(explicit_point)
        .map_err(|e| format!("signal the explicit fence: {e}"))?;
    Record::new("implicit_explicit_fence")
        .field("scenario", NAME)
        .field("point", explicit_point)
        .field("signalled", "yes")
        .field("t_ns", now_ns())
        .emit();
    let (point, fence) = new_fence(g)?;
    if let Some(blocked) = attach(&dmabufs, &fence, NAME, point)? {
        return Ok(blocked);
    }
    let t_commit = now_ns();
    let (submission, token) = match commit_fenced(s, &mut p, NAME, explicit)? {
        Fenced::Committed { submission, token } => (submission, token),
        Fenced::MissingPlane(id) => return Ok(fence_judge::blocked_missing_plane(id)),
    };
    step(&format!("{NAME}-start"), B_EXPECT);
    let before = collect(s, fo.hold_ms, |e| {
        presented(e, submission).is_some() || dropped(e, submission)
    })?;
    let commit_to_latch_ms = presented(&before, submission)
        .map(|seen| ms_between(t_commit, flip_ns(s, submission).unwrap_or(seen)));
    let a_released_before = any_released(&before, &p.a_buffers);
    let mut b_dropped = dropped(&before, submission);
    let mut signal_to_latch_ms = None;
    if commit_to_latch_ms.is_none() && !b_dropped {
        // The kernel waits: signal the implicit fence and see what follows.
        let t_signal = signal_now(g, NAME, 1, submission, point)?;
        let after = collect(s, latch_ms, |e| {
            presented(e, submission).is_some() || dropped(e, submission)
        })?;
        b_dropped = dropped(&after, submission);
        signal_to_latch_ms = presented(&after, submission)
            .map(|seen| ms_between(t_signal, flip_ns(s, submission).unwrap_or(seen)));
    }
    s.engine.readiness_signalled(token);
    let obs = OverrideObservation {
        commit_to_latch_ms,
        b_dropped,
        signal_to_latch_ms,
    };
    let fmt = |v: Option<f64>| v.map_or_else(|| "none".to_string(), |ms| format!("{ms:.3}"));
    Record::new("implicit_override")
        .field("hold_ms", fo.hold_ms)
        .field("commit_to_latch_ms", fmt(commit_to_latch_ms))
        .field("a_released_before_latch", a_released_before)
        .field("b_dropped", b_dropped)
        .field("signal_to_latch_ms", fmt(signal_to_latch_ms))
        .emit();
    drop(dmabufs);
    drop(fence);
    Ok(fence_judge::judge_implicit_override(
        fo.hold_ms, latch_ms, obs,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_group_runs_both_in_order() {
        assert_eq!(selected(GROUP), ["implicit-hold", "implicit-override"]);
        assert_eq!(selected("implicit-override"), ["implicit-override"]);
        assert!(selected("fences").is_empty());
        assert!(is_implicit_scenario("implicit") && is_implicit_scenario("implicit-hold"));
        assert!(!is_implicit_scenario("fences") && !is_implicit_scenario("fence-hold"));
        for (name, _) in SCENARIOS {
            assert!(!crate::fences::is_fence_scenario(name), "{name}");
        }
    }

    #[test]
    fn enotty_is_blocked_and_other_errors_fail() {
        let enotty = io::Error::from_raw_os_error(rustix::io::Errno::NOTTY.raw_os_error());
        assert_eq!(
            import_failure(&enotty),
            Ok(Verdict::Blocked("no DMA_BUF_IOCTL_IMPORT_SYNC_FILE".into()))
        );
        let einval = io::Error::from_raw_os_error(rustix::io::Errno::INVAL.raw_os_error());
        assert!(import_failure(&einval).is_err());
    }

    #[test]
    fn a_vgem_hold_over_its_limit_is_blocked_for_both() {
        let limit = Some(crate::fence_source::VGEM_HOLD_LIMIT_MS);
        for (name, _) in SCENARIOS {
            assert!(matches!(
                crate::fences::blocked_by_hold_limit(name, "vgem", 10_000, limit),
                Some(Verdict::Blocked(_))
            ));
            assert_eq!(
                crate::fences::blocked_by_hold_limit(name, "vgem", 5000, limit),
                None
            );
        }
    }

    #[test]
    fn a_panthor_hold_over_its_limit_is_blocked_for_both() {
        let limit = Some(crate::fence_source::PANTHOR_HOLD_LIMIT_MS);
        for (name, _) in SCENARIOS {
            let Some(Verdict::Blocked(why)) =
                crate::fences::blocked_by_hold_limit(name, "panthor", 5000, limit)
            else {
                panic!("{name}: --hold-ms 5000 must be BLOCKED with panthor");
            };
            assert!(
                why.starts_with("fence source panthor cannot hold 5000 ms"),
                "{why}"
            );
            assert_eq!(
                crate::fences::blocked_by_hold_limit(name, "panthor", 4000, limit),
                None
            );
        }
    }

    #[test]
    fn a_v3d_hold_over_its_limit_is_blocked_for_both() {
        let limit = Some(crate::fence_source::V3D_HOLD_LIMIT_MS);
        for (name, _) in SCENARIOS {
            let Some(Verdict::Blocked(why)) =
                crate::fences::blocked_by_hold_limit(name, "v3d", 12_000, limit)
            else {
                panic!("{name}: --hold-ms 12000 must be BLOCKED with v3d");
            };
            assert!(
                why.starts_with("fence source v3d cannot hold 12000 ms")
                    && why.contains("holds up to 10000 ms"),
                "{why}"
            );
            assert_eq!(
                crate::fences::blocked_by_hold_limit(name, "v3d", 10_000, limit),
                None
            );
        }
    }

    #[test]
    fn without_a_source_both_are_blocked() {
        assert_eq!(
            blocked_by_source(false),
            Some(Verdict::Blocked("no fence source".into()))
        );
        assert_eq!(blocked_by_source(true), None);
    }
}
