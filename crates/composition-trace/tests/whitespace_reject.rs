//! Whitespace and separator variants of a valid line are refused.
//!
//! Complements `structure_reject.rs` (a single tab for a space, a doubled
//! space, trailing and leading white space, `v==1`, `=1`), `malformed.rs`
//! (one case per `ErrorKind`) and `edge_values.rs` (an empty value for
//! every field). This file adds what they do not pin: the *kind* of the
//! refusal, a field without `=`, `==` in every field, other white-space
//! characters as separators, mixed white-space runs, and non-ASCII bytes
//! and NUL in keys and values (quoted and bare).
//!
//! Every case is a valid formatted line with one deviation. The doc
//! references are to `docs/trace-format.md`: section 3.2 (the grammar:
//! "line = ... SP ...", "field = key "=" value", "word = 1*(...)", "key =
//! lower {...}", "value = word | quoted") and the decisions D1, D2 and D7.
//! Every case is refused with a `ParseError`; the parser matches the doc
//! on all of them, so no case needs `#[ignore]`. The one exception to
//! "refused" is a deviation in front of the first space after `CETRACE`,
//! which D1 makes a foreign line (`Ok(None)`); those cases say so.
//!
//! provenance: synthetic. No recorded board data.

use composition_core::{BufferId, OutputId, SubmissionId, TraceEvent};
use composition_trace::{
    parse_line, write_event, write_header, Clock, ErrorKind, Header, ParseError, Source, Stamp,
};

fn stamp() -> Stamp {
    Stamp {
        seq: 1,
        t: 2,
        at: 3,
        tev: None,
        dur: None,
    }
}

fn event_line(event: &TraceEvent<'_>) -> String {
    let mut s = String::new();
    write_event(&mut s, &stamp(), event).unwrap();
    assert_eq!(s.pop(), Some('\n'));
    s
}

fn header_line() -> String {
    let mut s = String::new();
    write_header(
        &mut s,
        0,
        &Header {
            src: Source::Linux,
            clock: Clock::MonotonicNs,
            freq_hz: 1_000_000_000,
            t0: 1,
            at_unit: "same",
            build: "b",
            board: "b",
        },
    )
    .unwrap();
    assert_eq!(s.pop(), Some('\n'));
    s
}

fn lines() -> Vec<String> {
    vec![
        header_line(),
        event_line(&TraceEvent::DeviceLost),
        event_line(&TraceEvent::Commit {
            output: OutputId(1),
            result: Ok(SubmissionId(7)),
        }),
        event_line(&TraceEvent::Released {
            buffer: BufferId(5),
            submission: Some(SubmissionId(7)),
        }),
    ]
}

fn refused(line: &str) -> ParseError {
    match parse_line(line) {
        Err(e) => e,
        other => panic!("{line:?} gave {other:?}, want a ParseError"),
    }
}

fn kind(line: &str) -> ErrorKind {
    refused(line).kind
}

/// `(byte offset, text)` of each field after `CETRACE`. The valid lines
/// hold no space inside a value (the quoted header text is `b`).
fn fields(line: &str) -> Vec<(usize, &str)> {
    let mut at = 0;
    line.split(' ')
        .map(|f| {
            let r = (at, f);
            at += f.len() + 1;
            r
        })
        .skip(1)
        .collect()
}

/// Fields from `seq=` on (past `v=` and `ev=`), as `(offset, key, value)`.
fn body_fields(line: &str) -> Vec<(usize, &str, &str)> {
    fields(line)
        .into_iter()
        .skip(2)
        .map(|(at, f)| {
            let (k, v) = f.split_once('=').unwrap();
            (at, k, v)
        })
        .collect()
}

fn replaced(line: &str, at: usize, old_len: usize, new: &str) -> String {
    let mut m = line.to_string();
    m.replace_range(at..at + old_len, new);
    m
}

#[test]
fn valid_lines_parse() {
    // The base of every case below.
    for l in lines() {
        assert!(matches!(parse_line(&l), Ok(Some(_))), "{l}");
    }
}

// ------------------------------------------------- separators (3.2 SP)

#[test]
fn a_double_space_is_a_syntax_error() {
    // 3.2: `SP` is one " "; a `word` is 1*(...) and holds no space.
    for l in lines() {
        for (at, _) in fields(&l).iter().skip(1) {
            let mut m = l.clone();
            m.insert(*at - 1, ' ');
            assert_eq!(kind(&m), ErrorKind::Syntax, "{m:?}");
        }
    }
}

#[test]
fn other_white_space_in_place_of_a_space_is_refused() {
    // 3.2: SP is U+0020 only. A tab is covered in structure_reject.rs;
    // these are the other white-space characters. The separator after
    // `CETRACE` is left alone (D1 makes that a foreign line).
    for l in lines() {
        for ws in [
            "\u{0b}", "\u{0c}", "\u{a0}", "\u{2003}", "\u{3000}", "\u{85}", "\u{200b}",
        ] {
            for (at, _) in fields(&l).iter().skip(1) {
                let m = replaced(&l, *at - 1, 1, ws);
                refused(&m);
            }
        }
    }
}

#[test]
fn mixed_white_space_runs_between_fields_are_refused() {
    for l in lines() {
        let at = fields(&l)[1].0 - 1;
        for run in [" \t", "\t ", "\t\t", "  \t", " \t ", "\t\t\t", " \u{a0}"] {
            refused(&replaced(&l, at, 1, run));
        }
    }
}

#[test]
fn trailing_white_space_other_than_a_space_is_refused() {
    // D2: a trailing space is an error; so is any other trailing white
    // space or control character (the line end is `\n` or `\r\n` only).
    for l in lines() {
        for tail in [
            "\u{a0}", "\u{3000}", "\u{0b}", "\u{0c}", "\0", " \0", "\t\t",
        ] {
            refused(&format!("{l}{tail}"));
        }
        let e = refused(&format!("{l} "));
        assert_eq!(e.kind, ErrorKind::TrailingGarbage);
        assert_eq!(e.offset, l.len());
    }
}

#[test]
fn leading_white_space_and_nul_make_a_foreign_line() {
    // D1: the first byte decides. Whatever precedes `CETRACE` makes the
    // line foreign, including NUL and a console time stamp.
    for l in lines() {
        for head in ["\0", " \0", "\u{a0}", "\r", "[   1.0] "] {
            assert_eq!(parse_line(&format!("{head}{l}")), Ok(None), "{head:?}");
        }
    }
}

#[test]
fn white_space_right_after_the_prefix() {
    // D1: `CETRACE` must be followed by a space, so these are foreign
    // lines, whereas a second space is a syntax error.
    for l in lines() {
        let rest = l.strip_prefix("CETRACE ").unwrap();
        for sep in ["\t", "\u{a0}", "\u{0b}", "\0"] {
            assert_eq!(parse_line(&format!("CETRACE{sep}{rest}")), Ok(None));
        }
        assert_eq!(kind(&format!("CETRACE  {rest}")), ErrorKind::Syntax);
    }
}

#[test]
fn spaces_inside_a_value_split_it() {
    // 3.2: "a value holds no space (so a split on SP, then on the first
    // `=`, is a complete parser)". `seq=1 2` is `seq=1` plus a field `2`
    // without `=`.
    let l = event_line(&TraceEvent::DeviceLost);
    for bad in ["seq=1 2", "seq=1 =2", "seq=1  2"] {
        refused(&l.replacen("seq=1", bad, 1));
    }
}

// ------------------------------------------------ `=` (3.2 field)

#[test]
fn a_field_without_equals_is_a_syntax_error() {
    // 3.2: field = key "=" value.
    for l in lines() {
        for (at, k, v) in body_fields(&l) {
            if v.starts_with('"') {
                continue;
            }
            let len = k.len() + 1 + v.len();
            for bare in [k.to_string(), format!("{k}:{v}"), format!("{k}{v}")] {
                let m = replaced(&l, at, len, &bare);
                assert_eq!(kind(&m), ErrorKind::Syntax, "{m:?}");
            }
        }
    }
    let l = event_line(&TraceEvent::DeviceLost);
    for tail in [" x", " =", " 1", " ev"] {
        refused(&format!("{l}{tail}"));
    }
}

#[test]
fn a_doubled_equals_is_refused_in_every_field() {
    // 3.2: `=` is not in the `word` set, so `key==value` is a value that
    // starts with `=`, which is not a word.
    for l in lines() {
        for (at, k, v) in body_fields(&l) {
            let len = k.len() + 1 + v.len();
            for bad in [
                format!("{k}=={v}"),
                format!("{k}={v}="),
                format!("{k}=={v}="),
            ] {
                refused(&replaced(&l, at, len, &bad));
            }
        }
    }
}

#[test]
fn an_empty_value_is_a_syntax_error_for_every_bare_field() {
    // 3.2: `word = 1*(...)`. edge_values.rs checks every field with its
    // template; this pins the kind on the formatted lines.
    for l in lines() {
        for (at, k, v) in body_fields(&l) {
            if v.starts_with('"') {
                continue;
            }
            let m = replaced(&l, at, k.len() + 1 + v.len(), &format!("{k}="));
            assert_eq!(kind(&m), ErrorKind::Syntax, "{m:?}");
        }
    }
}

#[test]
fn an_empty_key_is_a_syntax_error() {
    // 3.2: key = lower {...}, at least one character.
    for l in lines() {
        for tail in [" =1", " ="] {
            assert_eq!(kind(&format!("{l}{tail}")), ErrorKind::Syntax, "{tail:?}");
        }
    }
}

// ---------------------------------------- non-ASCII and NUL (3.2, D7)

#[test]
fn non_ascii_in_a_key_is_refused() {
    // 3.2: key = lower { lower | digit | "_" }, ASCII only.
    for l in lines() {
        for (at, k, v) in body_fields(&l) {
            let len = k.len() + 1 + v.len();
            for key in [
                format!("{k}\u{e9}"),
                format!("\u{e9}{k}"),
                format!("{k}\u{ff21}"),
                "\u{43a}\u{43b}".to_string(),
            ] {
                refused(&replaced(&l, at, len, &format!("{key}={v}")));
            }
        }
    }
}

#[test]
fn non_ascii_in_a_bare_value_is_refused() {
    // 3.2: word = ALPHA | digit | ... , ASCII only.
    for l in lines() {
        for (at, k, v) in body_fields(&l) {
            if v.starts_with('"') {
                continue;
            }
            let len = k.len() + 1 + v.len();
            for bad in ["\u{e9}", "\u{663}", "\u{ff11}", "\u{1f600}"] {
                for val in [format!("{v}{bad}"), format!("{bad}{v}"), bad.to_string()] {
                    refused(&replaced(&l, at, len, &format!("{k}={val}")));
                }
            }
        }
    }
}

#[test]
fn non_ascii_in_a_quoted_value_is_a_bad_value() {
    // D7: quoted text is printable ASCII (0x20-0x7e).
    let l = header_line();
    for bad in ["\u{e9}", "\u{a0}", "\u{7f}", "\u{1f600}", "\u{3000}"] {
        let m = l.replacen("build=\"b\"", &format!("build=\"a{bad}b\""), 1);
        assert_eq!(kind(&m), ErrorKind::BadValue("build"), "{m:?}");
        let m = l.replacen("board=\"b\"", &format!("board=\"a{bad}b\""), 1);
        assert_eq!(kind(&m), ErrorKind::BadValue("board"), "{m:?}");
    }
}

#[test]
fn nul_in_a_key_or_value_is_refused() {
    // NUL is outside every character set of 3.2 and D7.
    for l in lines() {
        for (at, k, v) in body_fields(&l) {
            let len = k.len() + 1 + v.len();
            for bad in [
                format!("{k}\0={v}"),
                format!("\0{k}={v}"),
                format!("{k}=\0{v}"),
                format!("{k}={v}\0"),
                format!("{k}=\0"),
                format!("\0={v}"),
            ] {
                refused(&replaced(&l, at, len, &bad));
            }
        }
    }
}

#[test]
fn nul_as_a_separator_or_in_the_first_fields_is_refused() {
    for l in lines() {
        for (at, _) in fields(&l).iter().skip(1) {
            refused(&replaced(&l, *at - 1, 1, "\0"));
            let mut m = l.clone();
            m.insert(*at - 1, '\0');
            refused(&m);
        }
        for bad in [
            l.replacen("v=1", "v=\x001", 1),
            l.replacen("v=1", "v=1\0", 1),
            l.replacen("ev=", "ev=\0", 1),
            l.replacen("ev=", "\0ev=", 1),
        ] {
            refused(&bad);
        }
    }
}

#[test]
fn nul_in_a_quoted_value_is_a_bad_value() {
    // D7: 0x20-0x7e only.
    let l = header_line();
    let m = l.replacen("build=\"b\"", "build=\"a\0b\"", 1);
    assert_eq!(kind(&m), ErrorKind::BadValue("build"), "{m:?}");
    let m = l.replacen("board=\"b\"", "board=\"a\0b\"", 1);
    assert_eq!(kind(&m), ErrorKind::BadValue("board"), "{m:?}");
}

#[test]
fn control_characters_in_keys_and_values_are_refused() {
    // 3.2 and D1: only the line end is a control character, and only at
    // the very end.
    for l in lines() {
        for (at, k, v) in body_fields(&l) {
            if v.starts_with('"') {
                continue;
            }
            let len = k.len() + 1 + v.len();
            for c in ["\u{1}", "\u{7}", "\u{8}", "\u{1b}", "\u{7f}"] {
                refused(&replaced(&l, at, len, &format!("{k}={v}{c}")));
                refused(&replaced(&l, at, len, &format!("{k}{c}={v}")));
            }
        }
    }
}
