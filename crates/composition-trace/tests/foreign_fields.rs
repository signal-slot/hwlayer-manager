//! Fields that belong to another event type, and removed required fields.
//!
//! `docs/trace-format.md` (D2, section 3.4) says the parser is strict: a key
//! that is not allowed on that line, known to the format or not, is an
//! error. So every valid line below gets one key that only another event
//! type defines, and the parser must refuse it. Then each required field is
//! removed in turn, and the parser must refuse the line with
//! `ErrorKind::MissingField` naming that field.
//!
//! provenance: synthetic. No recorded board data.

use composition_trace::{parse_line, ErrorKind};

/// One valid line per event type, with the keys it may carry and the keys it
/// must carry (sections 3.3 and 3.4). `tev` and `dur` are optional.
struct Case {
    ev: &'static str,
    line: &'static str,
    /// Every key the line may hold besides the common ones.
    allowed: &'static [&'static str],
    /// Required keys besides the common ones.
    required: &'static [&'static str],
}

const COMMON: [&str; 3] = ["seq", "t", "at"];

const ASSIGN: &str = "assign=0:31:0:0:0,0,64,64:0,0,64,64";

const CASES: &[Case] = &[
    Case {
        ev: "check",
        line: "CETRACE v=1 ev=check seq=1 t=2 at=3 out=0 n=1 assign=0:31:0:0:0,0,64,64:0,0,64,64 result=ok",
        allowed: &["out", "n", "assign", "result"],
        required: &["out", "n", "assign", "result"],
    },
    Case {
        ev: "validate",
        line: "CETRACE v=1 ev=validate seq=1 t=2 at=3 out=0 layers=1 n=1 assign=0:31:0:0:0,0,64,64:0,0,64,64 result=ok dur=5",
        allowed: &["out", "layers", "n", "assign", "result", "dur"],
        required: &["out", "layers", "n", "assign", "result"],
    },
    Case {
        ev: "commit",
        line: "CETRACE v=1 ev=commit seq=1 t=2 at=3 out=0 result=ok sub=1 dur=5",
        allowed: &["out", "result", "sub", "dur"],
        required: &["out", "result", "sub"],
    },
    Case {
        ev: "latched",
        line: "CETRACE v=1 ev=latched seq=1 t=2 at=3 out=0 sub=1 tev=4",
        allowed: &["out", "sub", "tev"],
        required: &["out", "sub"],
    },
    Case {
        ev: "released",
        line: "CETRACE v=1 ev=released seq=1 t=2 at=3 buf=7 sub=1",
        allowed: &["buf", "sub"],
        required: &["buf", "sub"],
    },
    Case {
        ev: "dropped",
        line: "CETRACE v=1 ev=dropped seq=1 t=2 at=3 out=0 sub=1 reason=replaced",
        allowed: &["out", "sub", "reason"],
        required: &["out", "sub", "reason"],
    },
    Case {
        ev: "latch_timeout",
        line: "CETRACE v=1 ev=latch_timeout seq=1 t=2 at=3 out=0 sub=1",
        allowed: &["out", "sub"],
        required: &["out", "sub"],
    },
    Case {
        ev: "device_lost",
        line: "CETRACE v=1 ev=device_lost seq=1 t=2 at=3",
        allowed: &[],
        required: &[],
    },
    Case {
        ev: "caps_changed",
        line: "CETRACE v=1 ev=caps_changed seq=1 t=2 at=3",
        allowed: &[],
        required: &[],
    },
];

/// Keys an event line can carry somewhere, with a value valid for that key,
/// so a refusal is about the key and not the value.
const POOL: &[(&str, &str)] = &[
    ("out", "0"),
    ("sub", "1"),
    ("buf", "7"),
    ("layers", "1"),
    ("n", "0"),
    ("assign", "-"),
    ("result", "ok"),
    ("reason", "replaced"),
    ("tev", "4"),
    ("dur", "5"),
    // Header keys: foreign on every event line.
    ("src", "linux"),
    ("clock", "monotonic_ns"),
    ("freq_hz", "1000000000"),
    ("t0", "0"),
    ("at_unit", "same"),
    ("build", "\"x\""),
    ("board", "\"y\""),
    // Error extras of section 3.7.
    ("layer", "0"),
    ("count", "1"),
    ("errno", "1"),
    ("err_out", "0"),
    ("err_sub", "1"),
    ("candidates", "1"),
    ("reasons", "0x1"),
];

fn foreign(c: &Case) -> impl Iterator<Item = &'static (&'static str, &'static str)> + '_ {
    POOL.iter()
        .filter(|(key, _)| !c.allowed.contains(key) && !COMMON.contains(key))
}

#[test]
fn base_lines_parse() {
    for c in CASES {
        let r = parse_line(c.line).unwrap_or_else(|e| panic!("{}: {e}", c.line));
        assert!(r.is_some(), "{}", c.line);
    }
    assert!(CASES[0].line.contains(ASSIGN));
}

#[test]
fn foreign_key_is_rejected_on_every_event_type() {
    let mut checked = 0;
    for c in CASES {
        for (key, value) in foreign(c) {
            let line = format!("{} {key}={value}", c.line);
            assert!(
                parse_line(&line).is_err(),
                "{} line accepted foreign key `{key}`: {line}",
                c.ev
            );
            checked += 1;
        }
    }
    assert!(checked > 100, "only {checked} cases ran");
}

#[test]
fn foreign_key_in_the_middle_is_rejected() {
    for c in CASES {
        for (key, value) in foreign(c) {
            let line = c.line.replacen(" at=3", &format!(" at=3 {key}={value}"), 1);
            assert!(
                parse_line(&line).is_err(),
                "{} line accepted foreign key `{key}` mid-line: {line}",
                c.ev
            );
        }
    }
}

#[test]
fn drop_reason_on_a_commit_line() {
    let line = "CETRACE v=1 ev=commit seq=1 t=2 at=3 out=0 result=ok sub=1 reason=replaced";
    assert!(parse_line(line).is_err());
}

#[test]
fn other_events_keys_after_an_error_result() {
    let line = "CETRACE v=1 ev=commit seq=1 t=2 at=3 out=0 result=backend.busy buf=7";
    assert!(parse_line(line).is_err());
    let line = "CETRACE v=1 ev=commit seq=1 t=2 at=3 out=0 result=backend.busy tev=7";
    assert!(parse_line(line).is_err());
}

/// Removes ` key=value` from the line (the key is a whole word).
fn remove_key(line: &str, key: &str) -> String {
    let needle = format!(" {key}=");
    let start = line
        .find(&needle)
        .unwrap_or_else(|| panic!("{key} not in {line}"));
    let rest = &line[start + 1..];
    let end = rest.find(' ').map_or(line.len(), |i| start + 1 + i);
    format!("{}{}", &line[..start], &line[end..])
}

#[test]
fn removed_required_field_names_the_field() {
    for c in CASES {
        for key in COMMON.iter().chain(c.required.iter()) {
            let line = remove_key(c.line, key);
            let err = parse_line(&line)
                .err()
                .unwrap_or_else(|| panic!("{} line without `{key}` accepted: {line}", c.ev));
            let ErrorKind::MissingField(name) = err.kind else {
                panic!("{line}: expected MissingField({key}), got {:?}", err.kind);
            };
            assert_eq!(name, *key, "{line}");
            assert!(
                err.to_string().contains(&format!("`{key}`")),
                "{line}: message {err} does not name `{key}`"
            );
        }
    }
}

#[test]
fn removed_v_and_ev_name_the_field() {
    for c in CASES {
        let no_v = c.line.replacen("v=1 ", "", 1);
        let no_ev = c.line.replacen(&format!("ev={} ", c.ev), "", 1);
        for (key, line) in [("v", no_v), ("ev", no_ev)] {
            let err = parse_line(&line)
                .err()
                .unwrap_or_else(|| panic!("line without `{key}` accepted: {line}"));
            assert!(
                matches!(err.kind, ErrorKind::MissingField(n) if n == key),
                "{line}: {:?}",
                err.kind
            );
        }
    }
}
