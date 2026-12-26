//! The event-type lists hard-coded in `scripts/check-trace-log.sh` and
//! `scripts/trace-events.sh` must equal the set the strict parser accepts.
//!
//! The crate exposes no list of names, so the parser's set is built from one
//! valid sample line per event type: each line must parse, its `ev=` token
//! is the name, and an exhaustive `match` on `Event` fails to compile when a
//! new variant appears, so the sample table cannot silently fall behind.

use composition_trace::{parse_line, Event, Record};
use std::collections::BTreeSet;
use std::fs;

const SAMPLES: &[&str] = &[
    "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1 at_unit=same build=\"b\" board=\"b\"",
    "CETRACE v=1 ev=check seq=1 t=1 at=1 out=0 n=1 assign=0:31:0:0:0,0,1920,1200:0,0,1920,1200 result=ok",
    "CETRACE v=1 ev=validate seq=2 t=1 at=1 out=0 layers=1 n=1 assign=0:31:0:0:0,0,1920,1200:0,0,1920,1200 result=ok",
    "CETRACE v=1 ev=commit seq=3 t=1 at=1 out=0 result=ok sub=1",
    "CETRACE v=1 ev=compose seq=4 t=1 at=1 out=0 sub=1 dst=1 blended=0;2 pixels=4096",
    "CETRACE v=1 ev=fill seq=4 t=1 at=1 spare=8 bg=9 result=ok pixels=4096",
    "CETRACE v=1 ev=latched seq=4 t=1 at=1 out=0 sub=1",
    "CETRACE v=1 ev=released seq=5 t=1 at=1 buf=7 sub=1",
    "CETRACE v=1 ev=dropped seq=6 t=1 at=1 out=0 sub=1 reason=replaced",
    "CETRACE v=1 ev=latch_timeout seq=7 t=1 at=1 out=0 sub=4",
    "CETRACE v=1 ev=device_lost seq=8 t=1 at=1",
    "CETRACE v=1 ev=caps_changed seq=9 t=1 at=1",
];

/// Name the variant the parser produced; exhaustive on purpose.
fn variant_name(r: &Record<'_>) -> &'static str {
    match r {
        Record::Header { .. } => "hdr",
        Record::Event { event, .. } => match event {
            Event::Check { .. } => "check",
            Event::Validate { .. } => "validate",
            Event::Commit { .. } => "commit",
            Event::Compose { .. } => "compose",
            Event::Fill { .. } => "fill",
            Event::Latched { .. } => "latched",
            Event::Released { .. } => "released",
            Event::Dropped { .. } => "dropped",
            Event::LatchTimeout { .. } => "latch_timeout",
            Event::DeviceLost => "device_lost",
            Event::CapabilitiesChanged => "caps_changed",
        },
    }
}

fn parser_names() -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for line in SAMPLES {
        let rec = parse_line(line)
            .unwrap_or_else(|e| panic!("sample line does not parse ({e}): {line}"))
            .unwrap_or_else(|| panic!("sample line is not a trace line: {line}"));
        let ev = line
            .split(' ')
            .find_map(|t| t.strip_prefix("ev="))
            .unwrap_or_else(|| panic!("sample has no ev= token: {line}"));
        assert_eq!(
            ev,
            variant_name(&rec),
            "sample's ev= token disagrees with the parsed variant: {line}"
        );
        set.insert(ev.to_string());
    }
    set
}

fn read_script(name: &str) -> String {
    let path = format!("{}/../../scripts/{name}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

/// Whitespace-separated words between the quote that ends `marker` and the
/// next quote. Panics unless the marker occurs exactly once.
fn quoted_list(script: &str, text: &str, marker: &str) -> BTreeSet<String> {
    assert_eq!(
        text.matches(marker).count(),
        1,
        "{script}: cannot extract event list: expected exactly one `{marker}`"
    );
    let rest = &text[text.find(marker).unwrap() + marker.len()..];
    let end = rest
        .find('"')
        .unwrap_or_else(|| panic!("{script}: unterminated quote after `{marker}`"));
    let set: BTreeSet<String> = rest[..end].split_whitespace().map(String::from).collect();
    assert!(
        !set.is_empty(),
        "{script}: empty event list after `{marker}`"
    );
    set
}

fn compare(script: &str, got: &BTreeSet<String>, want: &BTreeSet<String>) {
    let missing: Vec<_> = want.difference(got).collect();
    let extra: Vec<_> = got.difference(want).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "{script}: event names differ from the parser's: missing {missing:?}, extra {extra:?}"
    );
}

#[test]
fn check_trace_log_names_match_parser() {
    let text = read_script("check-trace-log.sh");
    // awk: n = split("a b c", names, " ")
    let got = quoted_list("check-trace-log.sh", &text, "split(\"");
    compare("check-trace-log.sh", &got, &parser_names());
}

#[test]
fn trace_events_names_match_parser() {
    let text = read_script("trace-events.sh");
    // shell: EVENTS="a b c" at the start of a line
    let got = quoted_list("trace-events.sh", &text, "\nEVENTS=\"");
    compare("trace-events.sh", &got, &parser_names());
}
