//! The `blend` line and the error codes of pre-composition
//! (docs/trace-format.md 3.4 and 3.7): exact text, round trip, refusals.

use composition_core::{
    BlendError, BufferId, ComposeBlocker, Error, OutputId, PlanError, PresentError, TraceEvent,
};
use composition_trace::{parse_line, write_event, ErrorKind, Record, Stamp};

const STAMP: Stamp = Stamp {
    seq: 1,
    t: 2,
    at: 3,
    tev: None,
    dur: None,
};

fn check(event: TraceEvent<'_>, text: &str) {
    let mut line = String::new();
    write_event(&mut line, &STAMP, &event).unwrap();
    assert_eq!(line, format!("CETRACE v=1 {text}\n"));
    let Some(Record::Event { event: parsed, .. }) = parse_line(&line).unwrap() else {
        panic!("{line:?} is not an event");
    };
    assert_eq!(parsed.as_trace_event(), event, "{line:?}");
}

fn blend(result: Result<u32, BlendError>) -> TraceEvent<'static> {
    TraceEvent::Blend {
        output: OutputId(0),
        source: BufferId(3),
        target: BufferId(7),
        result,
    }
}

fn refused(error: impl Into<Error>) -> TraceEvent<'static> {
    TraceEvent::Commit {
        output: OutputId(0),
        result: Err(error.into()),
    }
}

#[test]
fn blend_lines() {
    let head = "ev=blend seq=1 t=2 at=3 out=0 from=3 buf=7";
    check(blend(Ok(4096)), &format!("{head} result=ok pixels=4096"));
    check(
        blend(Err(BlendError::Unsupported)),
        &format!("{head} result=unsupported"),
    );
    check(
        blend(Err(BlendError::UnknownBuffer(BufferId(3)))),
        &format!("{head} result=unknown_buffer err_buf=3"),
    );
    check(
        blend(Err(BlendError::Platform(-5))),
        &format!("{head} result=platform errno=-5"),
    );
}

#[test]
fn error_codes() {
    let head = "ev=commit seq=1 t=2 at=3 out=0";
    check(
        refused(BlendError::Unsupported),
        &format!("{head} result=blend.unsupported"),
    );
    check(
        refused(BlendError::UnknownBuffer(BufferId(3))),
        &format!("{head} result=blend.unknown_buffer err_buf=3"),
    );
    check(
        refused(BlendError::Platform(-5)),
        &format!("{head} result=blend.platform errno=-5"),
    );
    check(
        refused(PresentError::AlreadyBlended(BufferId(7))),
        &format!("{head} result=present.already_blended buf=7"),
    );
    for (blocker, name) in [
        (ComposeBlocker::NotAllowed, "not_allowed"),
        (ComposeBlocker::TargetNotWritable, "target_not_writable"),
        (ComposeBlocker::TargetNotOpaque, "target_not_opaque"),
        (ComposeBlocker::Scaled, "scaled"),
        (ComposeBlocker::Transformed, "transformed"),
        (ComposeBlocker::OutsideTarget, "outside_target"),
        (ComposeBlocker::TargetShared, "target_shared"),
        (ComposeBlocker::Backend, "backend"),
    ] {
        check(
            refused(PlanError::NoComposition { layer: 2, blocker }),
            &format!("{head} result=plan.no_composition layer=2 blocker={name}"),
        );
    }
}

#[test]
fn malformed_lines_are_refused() {
    let kind = |text: &str| parse_line(&format!("CETRACE v=1 {text}")).unwrap_err().kind;
    let head = "ev=blend seq=1 t=2 at=3 out=0 from=3 buf=7";
    assert_eq!(
        kind(&format!("{head} result=ok")),
        ErrorKind::MissingField("pixels")
    );
    assert_eq!(
        kind(&format!("{head} result=unsupported pixels=1")),
        ErrorKind::UnexpectedKey("pixels")
    );
    assert_eq!(
        kind(&format!("{head} result=blend.unsupported")),
        ErrorKind::BadValue("result")
    );
    assert_eq!(
        kind("ev=commit seq=1 t=2 at=3 out=0 result=plan.no_composition layer=2 blocker=x"),
        ErrorKind::BadValue("blocker")
    );
    assert_eq!(
        kind("ev=latched seq=1 t=2 at=3 out=0 sub=1 from=3"),
        ErrorKind::UnexpectedKey("from")
    );
}
