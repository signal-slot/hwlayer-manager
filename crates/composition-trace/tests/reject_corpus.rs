//! Table-driven rejection corpus for `parse_line`, from the rules of
//! `docs/trace-format.md` section 3, plus a positive table that round-trips
//! formatter -> parser -> formatter byte for byte.
//!
//! The doc says a line that does not start with `CETRACE ` is not a trace
//! line (`Ok(None)`, decision D1), so the "missing prefix" case is pinned as
//! `Ok(None)` in its own test, not as an error.

use composition_core::{DropReason, TraceEvent};
use composition_trace::{parse_line, write_event, write_header, Record};

const HDR: &str = "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=5 at_unit=same build=\"abc\" board=\"soc\"";
const ASSIGN: &str = "0:31:0:0:0,0,1920,1200:0,0,1920,1200";

/// One valid line per event type (and per optional-field form).
fn valid() -> Vec<(&'static str, String)> {
    let c = "seq=1 t=10 at=9";
    vec![
        ("hdr", HDR.to_string()),
        ("check", format!("CETRACE v=1 ev=check {c} out=0 n=1 assign={ASSIGN} result=ok")),
        ("check", format!("CETRACE v=1 ev=check {c} out=0 n=0 assign=- result=rejected")),
        ("validate", format!("CETRACE v=1 ev=validate {c} out=0 layers=1 n=1 assign={ASSIGN} result=ok dur=15000")),
        ("validate", format!("CETRACE v=1 ev=validate {c} out=0 layers=3 result=stale_plan")),
        ("commit", format!("CETRACE v=1 ev=commit {c} out=0 result=ok sub=1 dur=80000")),
        ("commit", format!("CETRACE v=1 ev=commit {c} out=0 result=backend.busy")),
        ("latched", format!("CETRACE v=1 ev=latched {c} out=0 sub=1 tev=77")),
        ("released", format!("CETRACE v=1 ev=released {c} buf=7 sub=1")),
        ("released", format!("CETRACE v=1 ev=released {c} buf=5 sub=-")),
        ("dropped", format!("CETRACE v=1 ev=dropped {c} out=0 sub=1 reason=replaced")),
        ("dropped", format!("CETRACE v=1 ev=dropped {c} out=0 sub=4 reason=device_lost")),
        ("latch_timeout", format!("CETRACE v=1 ev=latch_timeout {c} out=0 sub=4")),
        ("device_lost", format!("CETRACE v=1 ev=device_lost {c}")),
        ("caps_changed", format!("CETRACE v=1 ev=caps_changed {c}")),
    ]
}

fn rejected(line: &str) -> bool {
    parse_line(line).is_err()
}

fn reformat(record: Record<'_>) -> String {
    let mut s = String::new();
    match record {
        Record::Header { seq, header } => write_header(&mut s, seq, &header).unwrap(),
        Record::Event { stamp, event } => {
            write_event(&mut s, &stamp, &event.as_trace_event()).unwrap()
        }
    }
    s
}

#[test]
fn every_valid_line_round_trips_byte_for_byte() {
    let mut seen = std::collections::BTreeSet::new();
    for (name, line) in valid() {
        seen.insert(name);
        let record = parse_line(&line).unwrap().unwrap();
        assert_eq!(reformat(record), format!("{line}\n"), "{line}");
        // With the line end the parser also takes.
        let crlf = format!("{line}\r\n");
        assert_eq!(
            reformat(parse_line(&crlf).unwrap().unwrap()),
            format!("{line}\n")
        );
    }
    assert_eq!(seen.len(), 10, "one valid line per event type: {seen:?}");
}

#[test]
fn a_line_without_the_prefix_is_not_a_trace_line() {
    // Docs 3 (D1): foreign lines are `Ok(None)`, not errors.
    for line in [
        "",
        "hello",
        "cetrace v=1 ev=device_lost seq=1 t=1 at=1",
        "[ 1.0] CETRACE v=1 ev=device_lost seq=1 t=1 at=1",
        " CETRACE v=1 ev=device_lost seq=1 t=1 at=1",
        "CETRACEx v=1 ev=device_lost seq=1 t=1 at=1",
        "CETRACE\tv=1 ev=device_lost seq=1 t=1 at=1",
        "v=1 ev=device_lost seq=1 t=1 at=1",
    ] {
        assert!(matches!(parse_line(line), Ok(None)), "{line:?}");
    }
}

/// (what, line): every one must be `Err`.
fn malformed() -> Vec<(&'static str, String)> {
    let l = "CETRACE v=1 ev=latched seq=9 t=1 at=2 out=0 sub=1";
    let mut t: Vec<(&'static str, String)> = vec![
        ("bare prefix, no version", "CETRACE".into()),
        (
            "two spaces after prefix",
            "CETRACE  v=1 ev=latched seq=9 t=1 at=2 out=0 sub=1".into(),
        ),
        ("version 2", l.replace("v=1", "v=2")),
        ("version 0", l.replace("v=1", "v=0")),
        ("version with leading zero", l.replace("v=1", "v=01")),
        ("empty version", l.replace("v=1", "v=")),
        ("version not a number", l.replace("v=1", "v=x")),
        (
            "version after ev",
            "CETRACE ev=latched v=1 seq=9 t=1 at=2 out=0 sub=1".into(),
        ),
        (
            "ev missing",
            "CETRACE v=1 seq=9 t=1 at=2 out=0 sub=1".into(),
        ),
        ("unknown ev", l.replace("latched", "flipped")),
        ("upper-case ev", l.replace("latched", "LATCHED")),
        ("empty ev", l.replace("ev=latched", "ev=")),
        ("duplicate seq", format!("{l} seq=10")),
        ("duplicate out", format!("{l} out=1")),
        ("duplicate sub", format!("{l} sub=2")),
        ("duplicate tev", format!("{l} tev=1 tev=2")),
        ("duplicate v", format!("{l} v=1")),
        ("duplicate ev", format!("{l} ev=latched")),
        ("non-numeric seq", l.replace("seq=9", "seq=x")),
        ("negative seq", l.replace("seq=9", "seq=-1")),
        ("signed seq", l.replace("seq=9", "seq=+9")),
        ("leading zero seq", l.replace("seq=9", "seq=09")),
        ("hex seq", l.replace("seq=9", "seq=0x9")),
        (
            "seq overflow u64",
            l.replace("seq=9", "seq=18446744073709551616"),
        ),
        ("float seq", l.replace("seq=9", "seq=1.5")),
        ("non-numeric t", l.replace("t=1", "t=abc")),
        ("negative t", l.replace("t=1", "t=-1")),
        ("non-numeric at", l.replace("at=2", "at=two")),
        ("out overflow u32", l.replace("out=0", "out=4294967296")),
        ("sub is dash on latched", l.replace("sub=1", "sub=-")),
        ("trailing space", format!("{l} ")),
        ("trailing garbage word", format!("{l} x")),
        ("trailing garbage after value", format!("{l}x=")),
        ("trailing double space", format!("{l}  ")),
        ("trailing equals", format!("{l}=")),
        ("empty value", l.replace("out=0", "out=")),
        ("empty value at end", l.replace("sub=1", "sub=")),
        ("empty key", l.replace("out=0", "=0")),
        ("field without equals", l.replace("out=0", "out")),
        ("field without equals at end", l.replace("sub=1", "sub")),
        ("bare word field", format!("{l} garbage")),
        (
            "two spaces between fields",
            l.replace("seq=9 t=1", "seq=9  t=1"),
        ),
        ("tab between fields", l.replace("seq=9 t=1", "seq=9\tt=1")),
        ("tab inside a value", l.replace("sub=1", "sub=1\t")),
        ("tab at the end", format!("{l}\t")),
        ("CR inside the line", l.replace("seq=9 t=1", "seq=9\rt=1")),
        ("CR before a field value", l.replace("sub=1", "sub=\r1")),
        ("LF inside the line", l.replace("seq=9 t=1", "seq=9\nt=1")),
        ("lone CR at the end", format!("{l}\r")),
        ("two line ends", format!("{l}\n\n")),
        ("LF then CRLF", format!("{l}\n\r\n")),
        ("unknown key", format!("{l} future=1")),
        ("upper-case key", l.replace("sub=1", "SUB=1")),
        (
            "tev on commit",
            "CETRACE v=1 ev=commit seq=1 t=1 at=1 out=0 result=ok sub=1 tev=1".into(),
        ),
        ("dur on latched", format!("{l} dur=1")),
        (
            "field of another event",
            "CETRACE v=1 ev=device_lost seq=1 t=1 at=1 out=0".into(),
        ),
        (
            "quoted value on a word key",
            l.replace("out=0", "out=\"0\""),
        ),
        (
            "bad reason",
            "CETRACE v=1 ev=dropped seq=1 t=1 at=1 out=0 sub=1 reason=timeout".into(),
        ),
        (
            "bad result code",
            "CETRACE v=1 ev=commit seq=1 t=1 at=1 out=0 result=nope".into(),
        ),
        (
            "n differs from items",
            format!("CETRACE v=1 ev=check seq=1 t=1 at=1 out=0 n=2 assign={ASSIGN} result=ok"),
        ),
        (
            "n=1 with dash list",
            "CETRACE v=1 ev=check seq=1 t=1 at=1 out=0 n=1 assign=- result=ok".into(),
        ),
        (
            "empty assign",
            "CETRACE v=1 ev=check seq=1 t=1 at=1 out=0 n=0 assign= result=ok".into(),
        ),
        (
            "short assign item",
            "CETRACE v=1 ev=check seq=1 t=1 at=1 out=0 n=1 assign=0:31:0:0:0,0,1,1 result=ok"
                .into(),
        ),
        (
            "hdr zero freq",
            HDR.replace("freq_hz=1000000000", "freq_hz=0"),
        ),
        ("hdr bad src", HDR.replace("src=linux", "src=qnx")),
        (
            "hdr unquoted build",
            HDR.replace("build=\"abc\"", "build=abc"),
        ),
        (
            "hdr unterminated quote",
            HDR.replace("board=\"soc\"", "board=\"soc"),
        ),
        ("hdr text after quote", format!("{HDR}x")),
        ("hdr with t", HDR.replace("seq=0", "seq=0 t=1")),
    ];

    // A missing required key, for every key of every valid line (the optional
    // `tev` and `dur` excepted, docs 3.3).
    for (name, line) in valid() {
        let tokens: Vec<&str> = line.split(' ').collect();
        for i in 1..tokens.len() {
            let key = tokens[i].split('=').next().unwrap();
            if key == "tev" || key == "dur" {
                continue;
            }
            let mut rest = tokens.clone();
            rest.remove(i);
            let leaked: &'static str = Box::leak(format!("{name}: missing {key}").into_boxed_str());
            t.push((leaked, rest.join(" ")));
        }
    }
    t
}

#[test]
fn every_malformed_line_is_rejected() {
    let table = malformed();
    assert!(table.len() > 100, "corpus shrank: {}", table.len());
    for (what, line) in &table {
        assert!(
            rejected(line),
            "{what}: accepted {line:?} -> {:?}",
            parse_line(line)
        );
        // Rejection does not depend on a line end.
        let with_end = format!("{line}\n");
        if !line.ends_with('\n') && !line.ends_with('\r') && !line.contains('\n') {
            assert!(rejected(&with_end), "{what}: accepted with LF {with_end:?}");
        }
    }
}

#[test]
fn every_event_type_is_in_the_missing_key_sweep() {
    let table = malformed();
    for ev in [
        "hdr",
        "check",
        "validate",
        "commit",
        "latched",
        "released",
        "dropped",
        "latch_timeout",
        "device_lost",
        "caps_changed",
    ] {
        let tag = format!("{ev}: missing ");
        assert!(table.iter().any(|(w, _)| w.starts_with(&tag)), "{ev}");
    }
}

#[test]
fn only_the_full_line_parses_at_every_cut() {
    for (name, line) in valid() {
        let full = parse_line(&line).unwrap().unwrap();
        for cut in 0..line.len() {
            if !line.is_char_boundary(cut) {
                continue;
            }
            let prefix = &line[..cut];
            match parse_line(prefix) {
                Err(_) => {}
                // Shorter than `CETRACE `: not a trace line (docs 3, D1).
                Ok(None) => assert!(cut < "CETRACE ".len(), "{name}: {prefix:?} skipped"),
                // Two cuts leave valid text, never the same record: inside
                // the last decimal number (a shorter number), or right
                // before the optional last `dur=`/`tev=` field (docs 3.3).
                Ok(Some(r)) => {
                    let tail = &line[cut..];
                    let shorter_number = prefix.ends_with(|c: char| c.is_ascii_digit())
                        && tail.chars().all(|c| c.is_ascii_digit());
                    let optional_dropped = tail.starts_with(" dur=") || tail.starts_with(" tev=");
                    assert!(
                        shorter_number || optional_dropped,
                        "{name}: {prefix:?} parsed"
                    );
                    assert_ne!(r, full, "{name}: {prefix:?} parsed as the full record");
                }
            }
        }
        assert!(parse_line(&line).is_ok(), "{name}: full line");
    }
}

#[test]
fn drop_reasons_and_events_used_here_exist() {
    // Keeps the imports honest if the core enums change shape.
    let _ = (DropReason::Replaced, TraceEvent::DeviceLost);
}
