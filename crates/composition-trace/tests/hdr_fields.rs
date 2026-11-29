//! The `hdr` line: a missing required key, a key of an event line, or a
//! repeated key is refused with the matching `ErrorKind`.
//!
//! Rules read from `src/parse.rs`: `v` and `ev` must be the first two fields
//! (else `MissingField`); the other required keys are read by `parse_header`
//! (`MissingField(key)`); a known key the header never reads is
//! `UnexpectedKey(key)`; a key given twice is `DuplicateKey(key)`.
//!
//! provenance: synthetic. No recorded board data.

use composition_trace::{parse_line, write_header, Clock, ErrorKind, Header, Record, Source};

/// Every key of the valid line, in the order the formatter writes them.
const REQUIRED: [&str; 8] = [
    "seq", "src", "clock", "freq_hz", "t0", "at_unit", "build", "board",
];

/// Keys that belong to event lines, each with a plausible value.
const FOREIGN: [(&str, &str); 19] = [
    ("t", "2"),
    ("at", "3"),
    ("tev", "4"),
    ("dur", "5"),
    ("out", "0"),
    ("sub", "1"),
    ("buf", "7"),
    ("n", "1"),
    ("assign", "0:31:0:0:0,0,64,64:0,0,64,64"),
    ("layers", "1"),
    ("result", "ok"),
    ("reason", "replaced"),
    ("layer", "0"),
    ("reasons", "1"),
    ("count", "1"),
    ("candidates", "1"),
    ("errno", "5"),
    ("err_out", "0"),
    ("err_sub", "1"),
];

/// A valid header line. `build` and `board` hold no space, so the line
/// splits on single spaces into its fields.
fn valid() -> String {
    let h = Header {
        src: Source::Linux,
        clock: Clock::MonotonicNs,
        freq_hz: 1_000_000_000,
        t0: 12,
        at_unit: "same",
        build: "rev1",
        board: "boardx",
    };
    let mut line = String::new();
    write_header(&mut line, 0, &h).unwrap();
    line.trim_end().to_string()
}

fn kind(line: &str) -> ErrorKind {
    match parse_line(line) {
        Err(e) => e.kind,
        Ok(r) => panic!("{line:?} was accepted as {r:?}"),
    }
}

/// The line without the field `key=...`.
fn without(line: &str, key: &str) -> String {
    let prefix = format!("{key}=");
    let fields: Vec<&str> = line.split(' ').collect();
    let kept: Vec<&str> = fields
        .iter()
        .copied()
        .filter(|f| !f.starts_with(&prefix))
        .collect();
    assert_eq!(kept.len() + 1, fields.len(), "{key} in {line}");
    kept.join(" ")
}

#[test]
fn valid_header_parses() {
    let line = valid();
    assert!(matches!(
        parse_line(&line),
        Ok(Some(Record::Header { seq: 0, .. }))
    ));
}

#[test]
fn removing_a_required_key_is_missing_field() {
    let line = valid();
    for key in REQUIRED {
        let cut = without(&line, key);
        assert_eq!(kind(&cut), ErrorKind::MissingField(key), "{cut}");
    }
}

#[test]
fn removing_v_or_ev_is_missing_field() {
    let line = valid();
    assert_eq!(kind(&without(&line, "v")), ErrorKind::MissingField("v"));
    assert_eq!(kind(&without(&line, "ev")), ErrorKind::MissingField("ev"));
}

#[test]
fn an_event_key_on_the_header_is_unexpected() {
    let line = valid();
    for (key, value) in FOREIGN {
        let bad = format!("{line} {key}={value}");
        assert_eq!(kind(&bad), ErrorKind::UnexpectedKey(key), "{bad}");
    }
}

#[test]
fn a_repeated_key_is_a_duplicate() {
    let line = valid();
    for key in REQUIRED.into_iter().chain(["v", "ev"]) {
        let prefix = format!("{key}=");
        let field = line.split(' ').find(|f| f.starts_with(&prefix)).unwrap();
        let bad = format!("{line} {field}");
        assert_eq!(kind(&bad), ErrorKind::DuplicateKey(key), "{bad}");
    }
}
