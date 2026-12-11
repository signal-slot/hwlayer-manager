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

fn sample(sig: u64, lat: u64, pres: u64, rel: u64) -> SignalSample {
    SignalSample {
        t_signal_ns: sig * MS,
        latched_ns: lat * MS,
        presented_ns: pres * MS,
        a_released_ns: rel * MS,
    }
}

fn good(latency: u64) -> SignalSample {
    sample(100, 105, 100 + latency, 100 + latency + 20)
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
    for bad in [
        sample(100, 99, 120, 140),
        sample(100, 105, 104, 140),
        sample(100, 105, 120, 119),
        sample(100, 105, 90, 140),
    ] {
        let r = judge_signal(&[good(10), bad], 2, 2, 0, 0);
        assert!(
            matches!(&r.verdict, Verdict::Fail(m) if m.contains("1 of 2 samples out of order") && m.contains("first #2")),
            "{:?}",
            r.verdict
        );
    }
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
