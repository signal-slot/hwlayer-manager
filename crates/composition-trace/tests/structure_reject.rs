//! Structurally malformed lines are refused by the strict parser.
//!
//! Every malformed line is built from a valid line that the formatter wrote
//! (one per event type, the `hdr` line, and several `result=` codes), by
//! removing, duplicating, adding, moving or re-separating its fields, or by
//! cutting it short at every byte position. The cases of `malformed.rs`
//! (one per `ErrorKind`) and `parse_fuzz.rs` (random one-byte mutations)
//! are not repeated one by one; these tests are systematic over every field
//! of every line.
//!
//! Where `docs/trace-format.md` does not decide a case, the test asserts
//! the behaviour of the crate today and says so in a comment.
//!
//! provenance: synthetic. No recorded board data.

use composition_core::{
    Assignment, BackendError, BufferId, DropReason, Error, OutputId, PlanError, PlaneId,
    PresentError, Rect, RejectReasons, SubmissionId, TraceEvent,
};
use composition_trace::{
    parse_line, write_event, write_header, Clock, Header, Record, Source, Stamp,
};

// ---------------------------------------------------------------- builders

fn event_line(stamp: Stamp, event: &TraceEvent<'_>) -> String {
    let mut s = String::new();
    write_event(&mut s, &stamp, event).unwrap();
    assert_eq!(s.pop(), Some('\n'));
    s
}

fn plain() -> Stamp {
    Stamp {
        seq: 1,
        t: 2,
        at: 3,
        tev: None,
        dur: None,
    }
}

fn assignment(layer: usize) -> Assignment {
    Assignment {
        layer,
        plane: PlaneId(31),
        plane_index: 0,
        zpos: 0,
        source: Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        },
        destination: Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        },
    }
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

/// One valid line per event type (named by its `ev=`), without `tev=` and
/// `dur=`, and ending in a one-digit or fixed-word field so that a cut
/// inside the last field is not itself a valid line. Several `result=`
/// codes of `validate`, `commit` and `check` are included.
fn lines() -> Vec<(&'static str, String)> {
    let a = [assignment(0), assignment(1)];
    let o = OutputId(0);
    let s = SubmissionId(1);
    let no_plane = Error::Plan(PlanError::NoPlane {
        layer: 2,
        reasons: RejectReasons::SCALING,
    });
    let v: Vec<(&'static str, String)> = vec![
        ("hdr", header_line()),
        (
            "check",
            event_line(
                plain(),
                &TraceEvent::Check {
                    output: o,
                    assignments: &a,
                    result: Ok(()),
                },
            ),
        ),
        (
            "check",
            event_line(
                plain(),
                &TraceEvent::Check {
                    output: o,
                    assignments: &[],
                    result: Err(BackendError::Platform(-5)),
                },
            ),
        ),
        (
            "validate",
            event_line(
                plain(),
                &TraceEvent::Validate {
                    output: o,
                    layers: 2,
                    result: Ok(&a),
                },
            ),
        ),
        (
            "validate",
            event_line(
                plain(),
                &TraceEvent::Validate {
                    output: o,
                    layers: 3,
                    result: Err(no_plane),
                },
            ),
        ),
        (
            "validate",
            event_line(
                plain(),
                &TraceEvent::Validate {
                    output: o,
                    layers: 1,
                    result: Err(Error::StalePlan),
                },
            ),
        ),
        (
            "commit",
            event_line(
                plain(),
                &TraceEvent::Commit {
                    output: o,
                    result: Ok(s),
                },
            ),
        ),
        (
            "commit",
            event_line(
                plain(),
                &TraceEvent::Commit {
                    output: o,
                    result: Err(Error::Present(PresentError::UnexpectedLatch {
                        output: o,
                        submission: s,
                    })),
                },
            ),
        ),
        (
            "commit",
            event_line(
                plain(),
                &TraceEvent::Commit {
                    output: o,
                    result: Err(Error::Backend(BackendError::Busy)),
                },
            ),
        ),
        (
            "latched",
            event_line(
                plain(),
                &TraceEvent::Latched {
                    output: o,
                    submission: s,
                },
            ),
        ),
        (
            "released",
            event_line(
                plain(),
                &TraceEvent::Released {
                    buffer: BufferId(7),
                    submission: Some(s),
                },
            ),
        ),
        (
            "released",
            event_line(
                plain(),
                &TraceEvent::Released {
                    buffer: BufferId(7),
                    submission: None,
                },
            ),
        ),
        (
            "dropped",
            event_line(
                plain(),
                &TraceEvent::Dropped {
                    output: o,
                    submission: s,
                    reason: DropReason::Replaced,
                },
            ),
        ),
        (
            "dropped",
            event_line(
                plain(),
                &TraceEvent::Dropped {
                    output: o,
                    submission: s,
                    reason: DropReason::DeviceLost,
                },
            ),
        ),
        (
            "latch_timeout",
            event_line(
                plain(),
                &TraceEvent::LatchTimeout {
                    output: o,
                    submission: s,
                },
            ),
        ),
        ("device_lost", event_line(plain(), &TraceEvent::DeviceLost)),
        (
            "caps_changed",
            event_line(plain(), &TraceEvent::CapabilitiesChanged),
        ),
    ];
    v
}

/// Lines that carry the optional `tev=` or `dur=` field.
fn optional_lines() -> Vec<String> {
    let o = OutputId(0);
    let s = SubmissionId(1);
    vec![
        event_line(
            Stamp {
                tev: Some(4),
                ..plain()
            },
            &TraceEvent::Latched {
                output: o,
                submission: s,
            },
        ),
        event_line(
            Stamp {
                dur: Some(4),
                ..plain()
            },
            &TraceEvent::Commit {
                output: o,
                result: Ok(s),
            },
        ),
        event_line(
            Stamp {
                dur: Some(4),
                ..plain()
            },
            &TraceEvent::Validate {
                output: o,
                layers: 1,
                result: Err(Error::PlanMismatch),
            },
        ),
    ]
}

fn parse_ok(line: &str) -> Record<'_> {
    parse_line(line)
        .unwrap_or_else(|e| panic!("{line:?}: {e}"))
        .unwrap_or_else(|| panic!("{line:?} was taken for a foreign line"))
}

fn assert_rejected(line: &str, what: &str) {
    if let Ok(r) = parse_line(line) {
        panic!("{what}: {line:?} was accepted as {r:?}");
    }
}

/// The fields of a line without its line end.
fn tokens(line: &str) -> Vec<&str> {
    line.split(' ').collect()
}

fn key(token: &str) -> &str {
    token.split('=').next().unwrap()
}

/// Indices of the fields after `CETRACE v= ev=`.
fn rest(tokens: &[&str]) -> std::ops::Range<usize> {
    3..tokens.len()
}

// ------------------------------------------------------------- sanity

#[test]
fn the_built_lines_are_valid_and_cover_every_event_type() {
    let mut names = std::collections::BTreeSet::new();
    for (name, line) in lines() {
        parse_ok(&line);
        assert!(
            line.starts_with(&format!("CETRACE v=1 ev={name} ")),
            "{line}"
        );
        names.insert(name);
    }
    assert_eq!(names.len(), 10, "{names:?}");
    for line in optional_lines() {
        parse_ok(&line);
    }
}

// ------------------------------------------------------ missing fields

#[test]
fn removing_any_one_field_is_refused() {
    for (_, line) in lines() {
        let t = tokens(&line);
        // Every field, including `v=` and `ev=`.
        for i in 1..t.len() {
            let mut cut = t.clone();
            cut.remove(i);
            assert_rejected(&cut.join(" "), &format!("without {}", key(t[i])));
        }
    }
}

#[test]
fn removing_the_prefix_makes_a_foreign_line() {
    // D1: a line that does not start with `CETRACE` is not a trace line,
    // so it is ignored (`Ok(None)`), not refused.
    for (_, line) in lines() {
        let without = line.strip_prefix("CETRACE ").unwrap();
        assert_eq!(parse_line(without), Ok(None), "{without:?}");
    }
}

// ---------------------------------------------------- duplicate fields

#[test]
fn duplicating_any_field_is_refused() {
    for (_, line) in lines()
        .into_iter()
        .chain(optional_lines().into_iter().map(|l| ("opt", l)))
    {
        let t = tokens(&line);
        for i in 1..t.len() {
            // Directly after the original, and at the end.
            let mut next = t.clone();
            next.insert(i + 1, t[i]);
            assert_rejected(&next.join(" "), &format!("{} twice, adjacent", key(t[i])));
            let mut end = t.clone();
            end.push(t[i]);
            assert_rejected(&end.join(" "), &format!("{} twice, at the end", key(t[i])));
        }
    }
}

#[test]
fn duplicating_a_field_with_another_value_is_refused() {
    // The second copy must not win, nor the first.
    for (_, line) in lines() {
        let t = tokens(&line);
        for i in 1..t.len() {
            if key(t[i]) == "assign" || key(t[i]) == "build" || key(t[i]) == "board" {
                continue;
            }
            let mut end = t.clone();
            let other = format!("{}=9", key(t[i]));
            end.push(&other);
            assert_rejected(&end.join(" "), &format!("{} twice, new value", key(t[i])));
        }
    }
}

// ------------------------------------------------------ unknown fields

#[test]
fn an_unknown_field_anywhere_is_refused() {
    // D2: strict, unknown keys are not skipped.
    for (_, line) in lines() {
        let t = tokens(&line);
        for position in 3..=t.len() {
            for extra in ["zzz=1", "kind=primary", "fmt=XR24", "mod=0", "x=", "=1"] {
                let mut with = t.clone();
                with.insert(position, extra);
                assert_rejected(&with.join(" "), &format!("{extra} at {position}"));
            }
        }
    }
}

#[test]
fn a_key_of_another_event_is_refused() {
    // Known to the format, but not allowed on this line.
    for (name, line) in lines() {
        for extra in [
            "out=1",
            "sub=1",
            "buf=1",
            "layers=1",
            "n=0",
            "reason=replaced",
            "tev=1",
            "dur=1",
            "freq_hz=1",
            "board=\"b\"",
            "result=ok",
        ] {
            let t = tokens(&line);
            if t.iter().any(|x| key(x) == key(extra)) {
                continue; // that would be a duplicate; tested above
            }
            let allowed = match (name, key(extra)) {
                // optional on these events
                ("latched", "tev") | ("validate" | "commit", "dur") => true,
                _ => false,
            };
            let with = format!("{line} {extra}");
            if allowed {
                parse_ok(&with);
            } else {
                assert_rejected(&with, &format!("{name} with {extra}"));
            }
        }
    }
}

// ---------------------------------------------------- unknown values

#[test]
fn an_unknown_event_type_is_refused() {
    let line = "CETRACE v=1 ev=device_lost seq=1 t=2 at=3";
    for name in [
        "",
        "Device_lost",
        "DEVICE_LOST",
        "device_lost2",
        "device-lost",
        "device_los",
        "devicelost",
        "hdr2",
        "validated",
        "frobnicate",
        "check;commit",
        "commit,latched",
        "\"commit\"",
        "0",
        "latch",
        "drop",
        "dropped.replaced",
    ] {
        let l = line.replace("ev=device_lost", &format!("ev={name}"));
        assert_rejected(&l, &format!("ev={name:?}"));
    }
    // Every known name, replaced by a name of another event, is a
    // different (known) event: its own fields decide, not the name.
    for (name, line) in lines() {
        for other in [
            "hdr", "check", "validate", "commit", "latched", "released", "dropped",
        ] {
            // `latched` and `latch_timeout` have the same fields, so the
            // swap is a valid line of the other event.
            if other == name || (name == "latch_timeout" && other == "latched") {
                continue;
            }
            let swapped = line.replacen(&format!("ev={name} "), &format!("ev={other} "), 1);
            assert_rejected(&swapped, &format!("{name} fields under ev={other}"));
        }
    }
}

#[test]
fn an_unknown_drop_reason_is_refused() {
    let line = "CETRACE v=1 ev=dropped seq=1 t=2 at=3 out=0 sub=1 reason=replaced";
    parse_ok(line);
    for reason in [
        "",
        "Replaced",
        "REPLACED",
        "replace",
        "replaced2",
        "device-lost",
        "devicelost",
        "device_lost ",
        "late",
        "plan.replaced",
        "replaced;device_lost",
        "0",
        "\"replaced\"",
    ] {
        let l = line.replace("reason=replaced", &format!("reason={reason}"));
        assert_rejected(&l, &format!("reason={reason:?}"));
    }
}

#[test]
fn an_unknown_result_code_is_refused() {
    let line = "CETRACE v=1 ev=commit seq=1 t=2 at=3 out=0 result=stale_plan";
    parse_ok(line);
    for code in [
        "",
        "OK",
        "Ok",
        "okay",
        "stale_plan2",
        "Stale_plan",
        "stale-plan",
        "plan.",
        ".stale_plan",
        "backend.",
        "backend.rejected2",
        "present.unknown",
        "plan.no_such",
        "error",
    ] {
        let l = line.replace("result=stale_plan", &format!("result={code}"));
        assert_rejected(&l, &format!("result={code:?}"));
    }
}

// ------------------------------------------------------------- order

#[test]
fn v_and_ev_must_be_the_first_two_fields() {
    // D9 and section 3.2: `v=` and `ev=` are first, in that order.
    for (_, line) in lines() {
        let t = tokens(&line);
        for i in 3..t.len() {
            for moved in [1, 2] {
                let mut m = t.clone();
                let tok = m.remove(moved);
                m.insert(i, tok);
                assert_rejected(&m.join(" "), &format!("{} moved to {i}", key(tok)));
            }
        }
        let mut swapped = t.clone();
        swapped.swap(1, 2);
        assert_rejected(&swapped.join(" "), "v= and ev= swapped");
    }
}

#[test]
fn the_other_fields_may_come_in_any_order() {
    // Section 3.2: "a parser must not depend on" the order after `ev=`.
    // Rotate and reverse the fields after `ev=`; the record is the same.
    // (`hdr` is included: its quoted values have no space here.)
    for (_, line) in lines()
        .into_iter()
        .chain(optional_lines().into_iter().map(|l| ("opt", l)))
    {
        let want = parse_ok(&line);
        let t = tokens(&line);
        let r = rest(&t);
        let head = &t[..3];
        let tail = &t[r];
        for shift in 1..tail.len() {
            let mut rot = tail.to_vec();
            rot.rotate_left(shift);
            let l = format!("{} {}", head.join(" "), rot.join(" "));
            assert_eq!(parse_ok(&l), want, "{l}");
        }
        let mut rev = tail.to_vec();
        rev.reverse();
        let l = format!("{} {}", head.join(" "), rev.join(" "));
        assert_eq!(parse_ok(&l), want, "{l}");
    }
}

// -------------------------------------------------------- separators

#[test]
fn a_tab_in_place_of_a_space_is_refused() {
    for (_, line) in lines() {
        for (i, _) in line.match_indices(' ') {
            let mut l = line.clone();
            l.replace_range(i..i + 1, "\t");
            if i == "CETRACE".len() {
                // D1: `CETRACE` must be followed by a space, so this is a
                // foreign line.
                assert_eq!(parse_line(&l), Ok(None), "{l:?}");
            } else {
                assert_rejected(&l, &format!("tab at {i}"));
            }
        }
    }
}

#[test]
fn a_double_space_is_refused() {
    for (_, line) in lines() {
        for (i, _) in line.match_indices(' ') {
            let mut l = line.clone();
            l.insert(i, ' ');
            assert_rejected(&l, &format!("double space at {i}"));
        }
    }
}

#[test]
fn a_trailing_space_or_tab_is_refused() {
    // D2: a trailing space is an error.
    for (_, line) in lines() {
        for tail in [" ", "  ", "\t", " \t", " \n", " \r\n"] {
            assert_rejected(&format!("{line}{tail}"), &format!("tail {tail:?}"));
        }
    }
}

#[test]
fn a_leading_space_or_tab_makes_a_foreign_line() {
    // D1: the first byte decides. The doc says "start with the prefix"
    // and leaves white space in front to D1.
    for (_, line) in lines() {
        for head in [" ", "\t", "  ", "\u{feff}"] {
            let l = format!("{head}{line}");
            assert_eq!(parse_line(&l), Ok(None), "{l:?}");
        }
    }
}

#[test]
fn line_ends() {
    for (_, line) in lines() {
        let want = parse_ok(&line);
        // D1: one `\n` or `\r\n` is accepted and is the same record.
        assert_eq!(parse_ok(&format!("{line}\n")), want);
        assert_eq!(parse_ok(&format!("{line}\r\n")), want);
        // Anything else is refused.
        for end in [
            "\r", "\r\r\n", "\n\n", "\n\r", "\r\n\r\n", "\n\r\n", "\u{0b}", "\u{0c}", "\0",
        ] {
            assert_rejected(&format!("{line}{end}"), &format!("end {end:?}"));
        }
        // A line end inside the line.
        for (i, _) in line.match_indices(' ').skip(1) {
            for sep in ["\n", "\r", "\r\n"] {
                let mut l = line.clone();
                l.replace_range(i..i + 1, sep);
                assert_rejected(&l, &format!("{sep:?} at {i}"));
            }
        }
    }
}

#[test]
fn a_second_line_in_the_input_is_refused() {
    // The parser takes one line. The doc does not say what a caller that
    // passes two lines gets; the crate refuses it.
    let (_, a) = &lines()[1];
    let (_, b) = &lines()[6];
    assert_rejected(&format!("{a}\n{b}"), "two lines");
    assert_rejected(&format!("{a}\n{b}\n"), "two lines");
    assert_rejected(&format!("{a}\n\n"), "blank line after");
}

// ------------------------------------------------ prefix and version

#[test]
fn a_wrong_prefix_is_a_foreign_line() {
    // D1: anything not starting with `CETRACE` and a space (or the end)
    // is foreign, even if it looks like a damaged trace line.
    for (_, line) in lines() {
        let body = line.strip_prefix("CETRACE").unwrap();
        for prefix in [
            "cetrace",
            "Cetrace",
            "CETRAC",
            "CETRACEX",
            "ETRACE",
            "CETRACE:",
            "#CETRACE",
            "CE TRACE",
            "CETRACE_",
            "TRACE",
            "CETRACE\u{a0}",
            "",
            "XCETRACE",
        ] {
            let l = format!("{prefix}{body}");
            assert_eq!(parse_line(&l), Ok(None), "{l:?}");
        }
    }
}

#[test]
fn a_missing_or_wrong_version_tag_is_refused() {
    for (_, line) in lines() {
        let t = tokens(&line);
        assert_eq!(t[1], "v=1");
        for v in [
            "v=0",
            "v=2",
            "v=10",
            "v=01",
            "v=+1",
            "v=-1",
            "v=1.0",
            "v=1x",
            "v=",
            "v=one",
            "v=99999999999999999999",
            "V=1",
            "version=1",
            "ver=1",
            "v:1",
            "v1",
            "1",
            "v==1",
            "v=1,",
            "v=1;",
            "v=\"1\"",
        ] {
            let mut m = t.clone();
            m[1] = v;
            assert_rejected(&m.join(" "), v);
        }
        // No version at all.
        let mut m = t.clone();
        m.remove(1);
        assert_rejected(&m.join(" "), "no v=");
        // Only the prefix.
        assert_rejected("CETRACE", "prefix only");
        assert_rejected("CETRACE ", "prefix and space");
        assert_rejected("CETRACE v=1", "no ev=");
        assert_rejected("CETRACE v=1 ", "no ev=, trailing space");
    }
}

#[test]
fn the_version_is_checked_before_the_rest_of_the_line() {
    // D9: a later version is refused for its version only, whatever else
    // is wrong with the line, and a v=1 line with the same damage is not
    // refused for the version.
    use composition_trace::ErrorKind;
    for (_, line) in lines() {
        let later = line.replacen("v=1", "v=2", 1);
        let damaged = format!("{later} zzz=1 zzz=1");
        let e = parse_line(&damaged).unwrap_err();
        assert_eq!(e.kind, ErrorKind::UnknownVersion(2), "{damaged}");
        let e = parse_line(&later).unwrap_err();
        assert_eq!(e.kind, ErrorKind::UnknownVersion(2), "{later}");
        let e = parse_line(&format!("{line} zzz=1")).unwrap_err();
        assert_ne!(e.kind, ErrorKind::UnknownVersion(2));
    }
}

// -------------------------------------------------------- truncation

/// Every prefix of `line` that is shorter than the line.
fn proper_prefixes(line: &str) -> impl Iterator<Item = &str> {
    assert!(line.is_ascii());
    (0..line.len()).map(move |n| &line[..n])
}

#[test]
fn a_line_cut_at_every_byte_position_never_parses() {
    for (name, line) in lines() {
        let want = parse_ok(&line);
        let mut cuts = 0;
        for p in proper_prefixes(&line) {
            cuts += 1;
            match parse_line(p) {
                Err(_) => {}
                // A cut inside `CETRACE` leaves a line that is not a trace
                // line. A cut that leaves exactly `CETRACE` is an error.
                Ok(None) => assert!(
                    p.len() < "CETRACE".len(),
                    "{name}: {p:?} taken for a foreign line"
                ),
                Ok(Some(r)) => panic!("{name}: {p:?} parsed as {r:?} (full line is {want:?})"),
            }
        }
        assert_eq!(cuts, line.len(), "{name}");
        // Cut off at a field boundary (a cut before a space) as well,
        // with a line end kept.
        for (i, _) in line.match_indices(' ') {
            for end in ["", "\n", "\r\n"] {
                let p = format!("{}{end}", &line[..i]);
                if let Ok(Some(r)) = parse_line(&p) {
                    panic!("{name}: {p:?} parsed as {r:?}");
                }
            }
        }
    }
}

#[test]
fn a_cut_line_with_a_line_end_never_parses() {
    for (name, line) in lines() {
        for p in proper_prefixes(&line).skip("CETRACE".len()) {
            for end in ["\n", "\r\n"] {
                let l = format!("{p}{end}");
                if let Ok(Some(r)) = parse_line(&l) {
                    panic!("{name}: {l:?} parsed as {r:?}");
                }
            }
        }
    }
}

#[test]
fn a_cut_line_with_an_optional_field_parses_only_as_the_line_without_it() {
    // `tev=` and `dur=` are optional (section 3.3), so the line cut before
    // that field is a valid line of the same event, with the field absent
    // (the doc does not say that a cut line is refused; the crate accepts
    // it, as any line without the field). Every other cut is refused, and
    // none gives a different event or other values.
    for line in optional_lines() {
        let Record::Event {
            stamp: full,
            event: full_event,
        } = parse_ok(&line)
        else {
            panic!("{line}");
        };
        let mut accepted = 0;
        for p in proper_prefixes(&line) {
            match parse_line(p) {
                Err(_) => {}
                Ok(None) => assert!(p.len() < "CETRACE".len(), "{p:?}"),
                Ok(Some(Record::Event { stamp, event })) => {
                    accepted += 1;
                    assert_eq!(event, full_event, "{p:?}");
                    assert_eq!(
                        Stamp {
                            tev: None,
                            dur: None,
                            ..full
                        },
                        stamp,
                        "{p:?}"
                    );
                    assert!(
                        p.ends_with(&format!("at={}", full.at))
                            || p.ends_with(" sub=1")
                            || p.ends_with("result=ok")
                            || p.ends_with("result=plan_mismatch")
                            || p.ends_with("layers=1"),
                        "{p:?}"
                    );
                }
                Ok(Some(r)) => panic!("{p:?} parsed as {r:?}"),
            }
        }
        // Only the cut at the field boundary, the one prefix that is the
        // line without the optional field.
        assert_eq!(accepted, 1, "{line}");
    }
}
