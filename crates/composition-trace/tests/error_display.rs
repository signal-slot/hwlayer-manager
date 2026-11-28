//! `ParseError`'s `Display` text, which board logs and `trace-check` print:
//! for every `ErrorKind`, a malformed line gives one non-empty line that
//! names the problem, the field where the kind carries one, and the byte
//! offset. Every kind can be produced from some input.

use composition_trace::{parse_line, ErrorKind, ParseError};

const HDR_BAD_SRC: &str = "CETRACE v=1 ev=hdr seq=0 src=qnx clock=monotonic_ns freq_hz=1 t0=1 at_unit=same build=\"b\" board=\"b\"";

fn too_many() -> String {
    let list = vec!["0:31:0:0:0,0,1,1:0,0,1,1"; 17].join(";");
    format!("CETRACE v=1 ev=check seq=1 t=2 at=3 out=0 n=17 assign={list} result=ok")
}

/// One case per kind: the line, the kind it gives, the exact Display text.
fn cases() -> Vec<(String, ErrorKind, String)> {
    let c = |line: &str, kind, text: &str| (line.to_string(), kind, text.to_string());
    vec![
        c(
            "CETRACE  v=1 ev=device_lost seq=0 t=0 at=0",
            ErrorKind::Syntax,
            "syntax error at byte 8",
        ),
        c(
            "CETRACE v=1 ev=device_lost seq=0 t=0 at=0 ",
            ErrorKind::TrailingGarbage,
            "trailing garbage at byte 41",
        ),
        c(
            "CETRACE v=2 ev=device_lost seq=0 t=0 at=0",
            ErrorKind::UnknownVersion(2),
            "unknown version 2 at byte 10",
        ),
        c(
            "CETRACE v=1 ev=frobnicate seq=0 t=0 at=0",
            ErrorKind::UnknownEvent,
            "unknown event at byte 15",
        ),
        c(
            "CETRACE v=1 ev=device_lost seq=0 t=0 at=0 kind=primary",
            ErrorKind::UnknownKey,
            "unknown key at byte 42",
        ),
        c(
            "CETRACE v=1 ev=device_lost seq=0 t=0 at=0 out=0",
            ErrorKind::UnexpectedKey("out"),
            "key `out` not allowed here at byte 42",
        ),
        c(
            "CETRACE v=1 ev=device_lost seq=0 t=0 at=0 seq=0",
            ErrorKind::DuplicateKey("seq"),
            "duplicate key `seq` at byte 42",
        ),
        c(
            "CETRACE v=1 ev=device_lost seq=0 at=0",
            ErrorKind::MissingField("t"),
            "missing field `t` at byte 37",
        ),
        c(
            "CETRACE v=1 ev=device_lost seq=01 t=0 at=0",
            ErrorKind::BadNumber("seq"),
            "bad number in `seq` at byte 31",
        ),
        c(
            HDR_BAD_SRC,
            ErrorKind::BadValue("src"),
            "bad value of `src` at byte 29",
        ),
        c(
            "CETRACE v=1 ev=check seq=1 t=2 at=3 out=0 n=1 assign=- result=ok",
            ErrorKind::CountMismatch,
            "`n` differs from the `assign` count at byte 44",
        ),
        (
            too_many(),
            ErrorKind::TooManyAssignments,
            String::new(), // checked below by shape only
        ),
    ]
}

fn error(line: &str) -> ParseError {
    match parse_line(line) {
        Err(e) => e,
        Ok(r) => panic!("{line:?} was accepted as {r:?}"),
    }
}

/// Fails to compile when `ErrorKind` gains a variant, so the table above
/// is extended with it.
fn _every_kind_has_a_case(k: ErrorKind) {
    match k {
        ErrorKind::Syntax
        | ErrorKind::TrailingGarbage
        | ErrorKind::UnknownVersion(_)
        | ErrorKind::UnknownEvent
        | ErrorKind::UnknownKey
        | ErrorKind::UnexpectedKey(_)
        | ErrorKind::DuplicateKey(_)
        | ErrorKind::MissingField(_)
        | ErrorKind::BadNumber(_)
        | ErrorKind::BadValue(_)
        | ErrorKind::CountMismatch
        | ErrorKind::TooManyAssignments => {}
    }
}

#[test]
fn every_kind_displays_with_its_context() {
    let cases = cases();
    assert_eq!(cases.len(), 12, "one case per ErrorKind variant");
    for (line, kind, text) in &cases {
        let e = error(line);
        assert_eq!(e.kind, *kind, "{line:?}");
        let shown = e.to_string();
        assert!(!shown.is_empty(), "{line:?}");
        assert!(
            !shown.contains('\n') && !shown.contains('\r'),
            "{line:?}: {shown:?}"
        );
        assert!(
            shown.ends_with(&format!(" at byte {}", e.offset)),
            "{line:?}: {shown:?}"
        );
        if !text.is_empty() {
            assert_eq!(&shown, text, "{line:?}");
        }
    }
}

#[test]
fn field_names_appear_in_the_text() {
    for (line, kind, _) in cases() {
        let name = match kind {
            ErrorKind::UnexpectedKey(k)
            | ErrorKind::DuplicateKey(k)
            | ErrorKind::MissingField(k)
            | ErrorKind::BadNumber(k)
            | ErrorKind::BadValue(k) => k,
            _ => continue,
        };
        let shown = error(&line).to_string();
        assert!(shown.contains(&format!("`{name}`")), "{shown:?}");
    }
}

#[test]
fn too_many_assignments_text() {
    let e = error(&too_many());
    assert_eq!(e.kind, ErrorKind::TooManyAssignments);
    let shown = e.to_string();
    assert!(
        shown.starts_with("too many assignments at byte "),
        "{shown:?}"
    );
    assert!(shown.ends_with(&e.offset.to_string()), "{shown:?}");
}

#[test]
fn unknown_version_names_the_number() {
    let shown = error("CETRACE v=7 ev=hdr").to_string();
    assert_eq!(shown, "unknown version 7 at byte 10");
}
