//! The `fill` line: format then parse gives back the event, and malformed
//! fill lines are refused with the error kinds the other event tests expect.

use composition_core::{
    BackendError, BlendError, BufferId, Error, OutputId, PlanError, PresentError, SubmissionId,
    TraceEvent,
};
use composition_trace::{parse_line, write_event, ErrorKind, Record, Stamp};

const OK: &str = "CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 bg=5 result=ok pixels=6";

fn line_of(event: &TraceEvent<'_>) -> String {
    let mut line = String::new();
    write_event(&mut line, &Stamp::default(), event).unwrap();
    line
}

fn round_trip(event: TraceEvent<'_>) {
    let line = line_of(&event);
    assert!(line.ends_with('\n'), "{line:?}");
    let Some(Record::Event { event: parsed, .. }) = parse_line(&line).expect(&line) else {
        panic!("{line:?}");
    };
    assert_eq!(parsed.as_trace_event(), event, "{line:?}");
    // A second format of the parsed event is byte-identical.
    assert_eq!(line_of(&parsed.as_trace_event()), line);
}

fn kind(line: &str) -> ErrorKind {
    parse_line(line).expect_err(line).kind
}

/// Every error value the fill can carry (refusals and blender failures),
/// plus the rest of the engine's errors the line grammar covers.
fn errors(id: u32) -> Vec<Error> {
    let b = BufferId(id);
    let o = OutputId(id);
    vec![
        Error::Blend(BlendError::NoBlender),
        Error::Blend(BlendError::UnknownBuffer(b)),
        Error::Blend(BlendError::Unsupported),
        Error::Blend(BlendError::Platform(i32::MIN)),
        Error::Blend(BlendError::Platform(-1)),
        Error::Blend(BlendError::Platform(i32::MAX)),
        Error::Present(PresentError::UnknownBuffer(b)),
        Error::Present(PresentError::DuplicateBuffer(b)),
        Error::Present(PresentError::BufferTableFull),
        Error::Present(PresentError::BufferInUse(b)),
        Error::Present(PresentError::BufferNotReady(b)),
        Error::Present(PresentError::BufferNotWritable(b)),
        Error::Present(PresentError::Busy(o)),
        Error::Present(PresentError::TooManyOutputs),
        Error::Present(PresentError::TooManyBuffers),
        Error::Present(PresentError::EventQueueFull),
        Error::Present(PresentError::AlreadyBlended(b)),
        Error::Present(PresentError::UnexpectedLatch {
            output: o,
            submission: SubmissionId(u64::MAX),
        }),
        Error::Backend(BackendError::Rejected),
        Error::Backend(BackendError::Busy),
        Error::Backend(BackendError::UnknownBuffer(b)),
        Error::Backend(BackendError::DeviceLost),
        Error::Backend(BackendError::Platform(-22)),
        Error::StalePlan,
        Error::PlanMismatch,
        Error::Plan(PlanError::UnknownOutput(o)),
        Error::Plan(PlanError::LimitExceeded),
        Error::Plan(PlanError::Aborted),
    ]
}

const IDS: [u32; 5] = [0, 1, 7, u32::MAX - 1, u32::MAX];
const TIMES: [Option<u64>; 4] = [None, Some(0), Some(1), Some(u64::MAX)];

#[test]
fn ok_results_round_trip() {
    for spare in IDS {
        for bg in IDS {
            for pixels in [0, 1, 1920 * 1080, u32::MAX] {
                for blend_time in TIMES {
                    round_trip(TraceEvent::Fill {
                        spare: BufferId(spare),
                        background: BufferId(bg),
                        result: Ok(pixels),
                        blend_time,
                    });
                }
            }
        }
    }
}

#[test]
fn ok_line_shape() {
    let line = line_of(&TraceEvent::Fill {
        spare: BufferId(3),
        background: BufferId(2),
        result: Ok(9),
        blend_time: Some(11),
    });
    assert_eq!(
        line,
        "CETRACE v=1 ev=fill seq=0 t=0 at=0 spare=3 bg=2 result=ok pixels=9 blend_dur=11\n"
    );
    let none = line_of(&TraceEvent::Fill {
        spare: BufferId(3),
        background: BufferId(2),
        result: Ok(9),
        blend_time: None,
    });
    assert!(!none.contains("blend_dur"), "{none:?}");
    assert!(none.ends_with("pixels=9\n"), "{none:?}");
}

#[test]
fn error_results_round_trip() {
    for id in IDS {
        for error in errors(id) {
            for blend_time in TIMES {
                round_trip(TraceEvent::Fill {
                    spare: BufferId(id),
                    background: BufferId(u32::MAX - id),
                    result: Err(error),
                    blend_time,
                });
            }
        }
    }
}

#[test]
fn error_results_carry_no_pixels() {
    for error in errors(3) {
        let line = line_of(&TraceEvent::Fill {
            spare: BufferId(1),
            background: BufferId(2),
            result: Err(error),
            blend_time: None,
        });
        assert!(!line.contains("pixels="), "{line:?}");
    }
}

#[test]
fn a_well_formed_line_parses() {
    assert!(parse_line(OK).unwrap().is_some());
    assert!(parse_line(&format!("{OK} blend_dur=0")).unwrap().is_some());
}

#[test]
fn missing_spare() {
    let line = "CETRACE v=1 ev=fill seq=1 t=2 at=3 bg=5 result=ok pixels=6";
    assert_eq!(kind(line), ErrorKind::MissingField("spare"));
}

#[test]
fn missing_bg() {
    let line = "CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 result=ok pixels=6";
    assert_eq!(kind(line), ErrorKind::MissingField("bg"));
}

#[test]
fn missing_result_and_pixels() {
    let line = "CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 bg=5";
    assert_eq!(kind(line), ErrorKind::MissingField("result"));
    let line = "CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 bg=5 result=ok";
    assert_eq!(kind(line), ErrorKind::MissingField("pixels"));
}

#[test]
fn unknown_result_codes() {
    for code in [
        "",
        "OK",
        "okay",
        "fail",
        "blend",
        "blend.",
        "blend.nope",
        "present.nope",
        "plan.nope",
        "backend.nope",
        "nope.unsupported",
        "stale_plan.x",
        "no_blender",
    ] {
        let line = format!("CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 bg=5 result={code}");
        let k = kind(&line);
        assert!(
            matches!(k, ErrorKind::BadValue("result") | ErrorKind::Syntax),
            "{code:?}: {k:?}"
        );
    }
}

#[test]
fn pixels_on_an_error_result_is_refused() {
    for code in ["blend.no_blender", "blend.unsupported", "stale_plan"] {
        let line =
            format!("CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 bg=5 result={code} pixels=6");
        assert_eq!(kind(&line), ErrorKind::UnexpectedKey("pixels"), "{code}");
    }
}

#[test]
fn error_fields_are_required_and_not_given_to_ok() {
    let base = "CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 bg=5";
    assert_eq!(
        kind(&format!("{base} result=blend.unknown_buffer")),
        ErrorKind::MissingField("buf")
    );
    assert_eq!(
        kind(&format!("{base} result=blend.platform")),
        ErrorKind::MissingField("errno")
    );
    assert_eq!(
        kind(&format!("{base} result=ok pixels=6 errno=1")),
        ErrorKind::UnexpectedKey("errno")
    );
}

#[test]
fn bad_numbers_and_duplicates() {
    let cases = [
        ("spare=-1 bg=5 result=ok pixels=6", "spare"),
        ("spare=4 bg=05 result=ok pixels=6", "bg"),
        ("spare=4294967296 bg=5 result=ok pixels=6", "spare"),
        ("spare=4 bg=5 result=ok pixels=4294967296", "pixels"),
        ("spare=4 bg=5 result=ok pixels=x", "pixels"),
        ("spare=4 bg=5 result=ok pixels=6 blend_dur=-1", "blend_dur"),
    ];
    for (rest, key) in cases {
        let line = format!("CETRACE v=1 ev=fill seq=1 t=2 at=3 {rest}");
        assert_eq!(kind(&line), ErrorKind::BadNumber(key), "{rest}");
    }
    let line = format!("{OK} spare=9");
    assert_eq!(kind(&line), ErrorKind::DuplicateKey("spare"));
}

#[test]
fn every_truncation_of_a_fill_line_is_refused_or_skipped() {
    for full in [
        format!("{OK} blend_dur=7"),
        "CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 bg=5 result=blend.platform errno=-5"
            .to_string(),
    ] {
        for end in 0..full.len() {
            if !full.is_char_boundary(end) {
                continue;
            }
            let cut = &full[..end];
            // A cut line is skipped (not a trace line), refused, or - when the
            // cut falls at a field boundary of an optional tail - still a
            // fill line equal to a shorter well-formed one.
            match parse_line(cut) {
                Ok(None) | Err(_) => {}
                Ok(Some(Record::Event { event, .. })) => {
                    assert!(
                        cut.ends_with("pixels=6")
                            || cut.ends_with("pixels=6 blend_dur=7")
                            || cut.contains("errno=-5")
                            || cut.contains("blend_dur="),
                        "{cut:?} parsed as {event:?}"
                    );
                }
                Ok(Some(other)) => panic!("{cut:?} parsed as {other:?}"),
            }
        }
    }
}

#[test]
fn a_truncated_line_without_a_result_is_refused() {
    for line in [
        "CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 bg=5 result=",
        "CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 bg=5 result=ok pixels=",
        "CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 bg=5 result=ok pixels",
        "CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=4 bg",
        "CETRACE v=1 ev=fill seq=1 t=2 at=3 spare=",
        "CETRACE v=1 ev=fill",
        "CETRACE v=1 ev=fill ",
    ] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}
