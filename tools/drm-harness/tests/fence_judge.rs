//! Host tests of the in-fence verdict logic. No device is opened and nothing
//! here is a hardware result.

#[path = "../src/fence_judge.rs"]
#[allow(dead_code)]
mod fence_judge;
#[path = "../src/record.rs"]
#[allow(dead_code)]
mod record;
#[path = "../src/stats.rs"]
#[allow(dead_code)]
mod stats;

use fence_judge::*;

const MS: u64 = 1_000_000;

/// Signal, kernel flip, host `Presented`, host `Released`, in ms.
fn sample(sig: u64, flip: u64, pres: u64, rel: u64) -> SignalSample {
    SignalSample {
        t_signal_ns: sig * MS,
        flip_ns: flip * MS,
        presented_ns: pres * MS,
        a_released_ns: rel * MS,
    }
}

fn good(latency: u64) -> SignalSample {
    sample(100, 100 + latency, 101 + latency, 101 + latency)
}

fn text(r: &SignalReport) -> String {
    verdict_line("fence-signal", &r.verdict)
}

#[test]
fn lines_and_blocked() {
    assert_eq!(
        verdict_line("fence-hold", &Verdict::Pass("x".into())),
        "VERDICT fence-hold PASS x"
    );
    assert_eq!(
        verdict_line("a", &Verdict::Fail("y".into())),
        "VERDICT a FAIL y"
    );
    assert_eq!(
        verdict_line("fence-hold", &blocked_no_source()),
        "VERDICT fence-hold BLOCKED no fence source"
    );
    assert_eq!(
        verdict_line("fence-hold", &blocked_missing_plane(7)),
        "VERDICT fence-hold BLOCKED IN_FENCE_FD missing on plane 7"
    );
    assert_eq!(
        verdict_line("fence-error", &blocked_no_error_source()),
        "VERDICT fence-error BLOCKED no fence source that can signal an error"
    );
}

#[test]
fn hold_pass_and_fails() {
    let v = judge_hold(5000, HoldObservation::default());
    assert_eq!(
        verdict_line("fence-hold", &v),
        "VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes"
    );
    let latched = HoldObservation {
        b_latched: true,
        ..Default::default()
    };
    assert_eq!(
        judge_hold(5000, latched),
        Verdict::Fail("frame B latched while the fence was unsignalled".into())
    );
    let presented = HoldObservation {
        b_presented: true,
        ..Default::default()
    };
    assert!(matches!(judge_hold(1, presented), Verdict::Fail(r) if r.contains("presented")));
    let released = HoldObservation {
        a_released: true,
        ..Default::default()
    };
    assert!(matches!(judge_hold(1, released), Verdict::Fail(r) if r.contains("frame A")));
}

#[test]
fn signal_pass_odd_n() {
    let samples = [good(30), good(10), good(20)];
    let r = judge_signal(&samples, 3, 3, 0, 0);
    assert_eq!(
        text(&r),
        "VERDICT fence-signal PASS presented after signal n=3 median_ms=20.0 max_ms=30.0 violations=0"
    );
    let l = r.latency.unwrap();
    assert_eq!((l.n, l.min, l.median, l.max), (3, 10.0, 20.0, 30.0));
    assert_eq!(
        summary_line(&l),
        "fence-signal n=3 min_ms=10.0 median_ms=20.0 max_ms=30.0"
    );
}

#[test]
fn signal_pass_even_n_uses_lower_middle() {
    let samples = [good(40), good(10), good(30), good(20)];
    let r = judge_signal(&samples, 4, 3, 1, 0);
    let l = r.latency.unwrap();
    assert_eq!((l.min, l.median, l.max), (10.0, 20.0, 40.0));
    assert!(matches!(r.verdict, Verdict::Pass(_)));
}

#[test]
fn signal_empty_fails() {
    let r = judge_signal(&[], 0, 0, 0, 0);
    assert_eq!(text(&r), "VERDICT fence-signal FAIL no signal samples");
    assert!(r.latency.is_none());
}

#[test]
fn signal_order_violations() {
    for (bad, pair) in [
        // The flip before the signal.
        (
            sample(100, 99, 120, 140),
            "signal=100000000 > flip=99000000",
        ),
        // B seen by the harness before the signal (an early flip).
        (
            sample(100, 105, 90, 140),
            "signal=100000000 > presented=90000000",
        ),
        // A's buffers released before B was seen.
        (
            sample(100, 105, 120, 119),
            "presented=120000000 > released=119000000",
        ),
    ] {
        let r = judge_signal(&[good(10), bad], 2, 2, 0, 0);
        let want = format!(
            "1 of 2 samples out of order (signal <= flip, signal <= presented <= released), \
             first #2: {pair}"
        );
        assert_eq!(r.verdict, Verdict::Fail(want.clone()), "{pair}");
        assert_eq!(
            text(&r),
            format!("VERDICT fence-signal FAIL {want}"),
            "the line the summary scripts parse"
        );
    }
}

#[test]
fn signal_order_names_the_first_broken_sample_and_pair() {
    let samples = [
        good(10),
        sample(100, 110, 111, 109),
        sample(100, 99, 120, 140),
        good(12),
    ];
    let r = judge_signal(&samples, 4, 4, 0, 0);
    assert!(
        matches!(&r.verdict, Verdict::Fail(m) if m.starts_with("2 of 4 samples out of order")
            && m.ends_with("first #2: presented=111000000 > released=109000000")),
        "{:?}",
        r.verdict
    );
    // Within one sample the first pair in the checked order is named.
    let b = order_break(&sample(100, 99, 90, 80)).unwrap();
    assert_eq!(
        (b.first, b.first_ns, b.second, b.second_ns),
        ("signal", 100 * MS, "flip", 99 * MS)
    );
    assert_eq!(b.to_string(), "signal=100000000 > flip=99000000");
    assert_eq!(order_break(&good(1)), None);
}

/// The kernel's flip timestamp is the end of the vblank and can lie after
/// the host times at which `Presented` and A's `Released` were seen (the
/// Raspberry Pi 5 rerun of 2026-12-19: about 0.65 ms). That is not out of
/// order: the flip is only compared with the signal.
#[test]
fn signal_flip_timestamp_after_host_release_passes() {
    let t = 297_541_508_734_867u64;
    let s = SignalSample {
        t_signal_ns: t,
        flip_ns: t + 9_000_000,
        presented_ns: t + 8_351_157,
        a_released_ns: t + 8_358_286,
    };
    assert_eq!(order_break(&s), None);
    let r = judge_signal(&[s], 1, 1, 0, 0);
    assert_eq!(
        text(&r),
        "VERDICT fence-signal PASS presented after signal n=1 median_ms=9.0 max_ms=9.0 violations=0"
    );
}

/// Kernels without precise vblank timestamps (Rockchip VOP2 on the
/// NanoPC-T6) report the flip before the host sees it; that passed before
/// and still passes, with the same latency.
#[test]
fn signal_flip_timestamp_before_host_receipt_passes() {
    let s = sample(100, 115, 116, 116);
    let r = judge_signal(&[s], 1, 1, 0, 0);
    assert!(matches!(r.verdict, Verdict::Pass(_)), "{:?}", r.verdict);
    assert_eq!(r.latency.unwrap().median, 15.0);
}

#[test]
fn signal_counts_and_violations() {
    let s = [good(10)];
    let r = judge_signal(&s, 2, 1, 0, 0);
    assert!(
        matches!(&r.verdict, Verdict::Fail(m) if m.contains("latched 1 + dropped 0 != submitted 2"))
    );
    let r = judge_signal(&s, 1, 1, 0, 2);
    assert!(matches!(&r.verdict, Verdict::Fail(m) if m == "violations=2"));
    assert!(r.latency.is_some());
}

#[test]
fn timeout_paths() {
    let ok = TimeoutObservation {
        timeout_reported: true,
        stayed_pending: true,
        latched_after_signal: true,
        second_timeout: false,
    };
    assert_eq!(
        verdict_line("fence-timeout", &judge_timeout(ok)),
        "VERDICT fence-timeout PASS timeout_reported=yes latched_after_signal=yes second_timeout=no"
    );
    let quiet = TimeoutObservation {
        timeout_reported: false,
        ..ok
    };
    assert_eq!(
        judge_timeout(quiet),
        Verdict::Pass("timeout_reported=no latched_after_signal=yes second_timeout=no".into())
    );
    let dropped = TimeoutObservation {
        stayed_pending: false,
        latched_after_signal: false,
        ..ok
    };
    assert!(
        matches!(judge_timeout(dropped), Verdict::Fail(m) if m.contains("dropped") && m.contains("did not latch"))
    );
    let second = TimeoutObservation {
        second_timeout: true,
        ..ok
    };
    assert!(
        matches!(judge_timeout(second), Verdict::Fail(m) if m.contains("second latch_timeout"))
    );
}

#[test]
fn badfd_paths() {
    let all = [
        ("negative", Outcome::Refused(9)),
        ("closed", Outcome::Refused(9)),
        ("not-sync-file", Outcome::Refused(22)),
    ];
    assert_eq!(
        verdict_line("fence-badfd", &judge_badfd(&all, true)),
        "VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 9; closed=errno 9; not-sync-file=errno 22"
    );
    assert!(matches!(judge_badfd(&all, false), Verdict::Fail(m) if m.contains("frame A")));
    let accepted = [
        ("negative", Outcome::Refused(9)),
        ("closed", Outcome::Accepted),
    ];
    assert_eq!(
        judge_badfd(&accepted, true),
        Verdict::Fail("accepted: closed".into())
    );
    let missing = [
        ("negative", Outcome::Refused(9)),
        ("closed", Outcome::NotRepresentable),
    ];
    assert_eq!(
        judge_badfd(&missing, true),
        Verdict::Blocked("not representable: closed".into())
    );
    assert_eq!(judge_badfd(&[], true), Verdict::Blocked("no cases".into()));
}
