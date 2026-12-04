// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! The recorded `kms_sweep replace` runs of the two vc4 boards (HVS5 on the
//! reTerminal CM4, HVS6 on the Raspberry Pi 5, both 2026-11-27) against the
//! `replace_pending` claim of `DriverProfile::Vc4Hvs5` / `Vc4Hvs6`
//! (`docs/hvs-backend-design.md` §7 Q6). Context:
//! `docs/vc4-replace-pending-source.md` and
//! `docs/composition-drm-latch-path.md`.
//!
//! What the recordings are: `replace` is *not* a `TEST_ONLY` sweep. It makes
//! real commits (a setup commit with one event, then two nonblocking flips
//! back to back; see the data READMEs and `examples/kms_sweep.rs`). Even so
//! it is one run per board of one pair of flips on one plane. It does not
//! show what a *latched* or *slow* pending flip does, whether the second
//! flip is refused for every property combination, or what a
//! compositor-sized commit does. A `TEST_ONLY` sweep, which this is not,
//! would say nothing about a real pending flip at all, because it never
//! queues one. These runs are portability evidence and never count toward
//! M1, M2 or M3.
//!
//! Tags in the data: **observed 2026-11-27** = the recorded runs.

use composition_drm::DriverProfile;

mod common;
use common::recorded;

const CM4_REPLACE: &str = include_str!("data/bcm2711/sweep-replace-2026-11-27.txt");
const PI5_REPLACE: &str = include_str!("data/bcm2712/sweep-replace-2026-11-27.txt");
const CM4_PROBE: &str = include_str!("data/bcm2711/probe-raw-2026-11-27.txt");
const PI5_PROBE: &str = include_str!("data/bcm2712/probe-raw-2026-11-27.txt");

/// The `SETUP commit=<r> events=<n>` and
/// `REPLACE first=<r> second=<r> events=<n>` lines of a recording.
#[derive(Debug, PartialEq)]
struct Replace {
    setup: String,
    setup_events: u32,
    first: String,
    second: String,
    events: u32,
}

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(key))
        .unwrap_or_else(|| panic!("no {key} in {line:?}"))
}

fn parse(text: &str) -> Replace {
    let line = |prefix: &str| {
        let mut it = text.lines().filter(|l| l.starts_with(prefix));
        let l = it.next().unwrap_or_else(|| panic!("no {prefix} line"));
        assert!(it.next().is_none(), "more than one {prefix} line");
        l
    };
    let setup = line("SETUP ");
    let rep = line("REPLACE ");
    Replace {
        setup: field(setup, "commit=").to_string(),
        setup_events: field(setup, "events=").parse().expect("setup events"),
        first: field(rep, "first=").to_string(),
        second: field(rep, "second=").to_string(),
        events: field(rep, "events=").parse().expect("events"),
    }
}

#[test]
fn both_recordings_refuse_the_second_flip_with_ebusy() {
    for (name, text) in [("HVS5", CM4_REPLACE), ("HVS6", PI5_REPLACE)] {
        assert!(
            text.lines().any(|l| l == "VERDICT kms_sweep: DONE replace"),
            "{name}: run did not finish"
        );
        let r = parse(text);
        // Accepted: the setup commit and the first nonblocking flip.
        assert_eq!(r.setup, "ok", "{name}");
        assert_eq!(r.setup_events, 1, "{name}");
        assert_eq!(r.first, "ok", "{name}");
        // Refused: a second nonblocking flip while the first is pending,
        // with errno EBUSY. It was not queued and not accepted.
        assert_eq!(r.second, "EBUSY", "{name}");
        // Only the first flip produced an event: nothing was queued.
        assert_eq!(r.events, 1, "{name}");
    }
}

#[test]
fn recordings_name_their_kernels() {
    assert!(CM4_REPLACE.contains("KERNEL 6.12.47+rpt-rpi-v8"));
    assert!(PI5_REPLACE.contains("KERNEL 6.18.50+rpt-rpi-2712"));
}

#[test]
fn profile_replace_pending_claim_against_the_recordings() {
    // The claim today: `Vc4Hvs5` and `Vc4Hvs6` leave `replace_pending`
    // "as reported (unknown: inferred)"; the probe-derived caps of both
    // boards say false, so the claim in effect is false = "a pending
    // commit cannot be replaced".
    //
    // Verdict: SUPPORTS. In both recordings the second nonblocking flip
    // issued while the first was pending returned EBUSY, i.e. was refused,
    // not replaced; that is what `replace_pending == false` asserts. It
    // does not contradict the claim, and it does not prove it in general:
    // see the module comment for the limits (one pair of flips per board,
    // one plane; the profile's own tag stays "inferred" on its side).
    for (profile, probe, replace) in [
        (DriverProfile::Vc4Hvs5, CM4_PROBE, CM4_REPLACE),
        (DriverProfile::Vc4Hvs6, PI5_PROBE, PI5_REPLACE),
    ] {
        let mut caps = recorded::load(probe).expect("fixture loads").caps;
        profile.apply(&mut caps);
        assert!(!caps.replace_pending, "{profile:?}");
        let refused = parse(replace).second == "EBUSY";
        assert_eq!(caps.replace_pending, !refused, "{profile:?}");
    }
}
