//! The `compose` line of `docs/trace-format.md` section 3.4: what the parser
//! refuses, and what the formatter refuses to write.

use composition_core::{OutputId, SubmissionId, TraceEvent};
use composition_trace::{parse_line, write_event, ErrorKind, Record, Stamp};

const BASE: &str = "CETRACE v=1 ev=compose seq=1 t=2 at=3 out=0 sub=1 dst=2";

fn kind(rest: &str) -> ErrorKind {
    let line = format!("{BASE} {rest}");
    parse_line(&line).expect_err(&line).kind
}

#[test]
fn every_blended_mask_of_the_first_layers_round_trips() {
    for blended in (0..1u32 << 10).chain([0xffff, 0x8000, 0x8001]) {
        for blend_time in [None, Some(0), Some(u64::MAX)] {
            let event = TraceEvent::Compose {
                output: OutputId(u32::MAX),
                submission: SubmissionId(u64::MAX),
                destination: 15,
                blended,
                pixels: u64::MAX,
                blend_time,
            };
            let mut line = String::new();
            write_event(&mut line, &Stamp::default(), &event).unwrap();
            let Some(Record::Event { event: parsed, .. }) = parse_line(&line).unwrap() else {
                panic!("{line:?}");
            };
            assert_eq!(parsed.as_trace_event(), event, "{line:?}");
        }
    }
}

#[test]
fn a_well_formed_line_parses() {
    let line = format!("{BASE} blended=1;4;15 pixels=7 blend_dur=9");
    assert!(parse_line(&line).unwrap().is_some());
}

#[test]
fn the_blended_list_is_ascending_and_below_max_layers() {
    for bad in [
        "4;1",
        "1;1",
        "16",
        "0;16",
        "99999999999",
        ";",
        "1;",
        ";1",
        "0x1",
        "01",
    ] {
        let k = kind(&format!("blended={bad} pixels=0"));
        assert!(
            matches!(
                k,
                ErrorKind::BadValue("blended") | ErrorKind::BadNumber("blended")
            ),
            "{bad}: {k:?}"
        );
    }
}

#[test]
fn every_field_is_required_but_blend_dur() {
    assert_eq!(kind("pixels=1"), ErrorKind::MissingField("blended"));
    assert_eq!(kind("blended=-"), ErrorKind::MissingField("pixels"));
    let no_dst = "CETRACE v=1 ev=compose seq=1 t=2 at=3 out=0 sub=1 blended=- pixels=1";
    assert_eq!(
        parse_line(no_dst).unwrap_err().kind,
        ErrorKind::MissingField("dst")
    );
}

#[test]
fn keys_of_other_lines_are_refused_on_compose_and_the_new_ones_elsewhere() {
    for extra in ["dur=1", "tev=1", "result=ok", "n=0"] {
        let k = kind(&format!("blended=- pixels=1 {extra}"));
        assert!(matches!(k, ErrorKind::UnexpectedKey(_)), "{extra}: {k:?}");
    }
    for line in [
        "CETRACE v=1 ev=latched seq=1 t=2 at=3 out=0 sub=1 dst=0",
        "CETRACE v=1 ev=commit seq=1 t=2 at=3 out=0 result=ok sub=1 pixels=1",
        "CETRACE v=1 ev=latched seq=1 t=2 at=3 out=0 sub=1 blend_dur=1",
    ] {
        assert!(
            matches!(
                parse_line(line).unwrap_err().kind,
                ErrorKind::UnexpectedKey(_)
            ),
            "{line}"
        );
    }
}

#[test]
fn the_formatter_refuses_dur_and_tev_on_compose() {
    let event = TraceEvent::Compose {
        output: OutputId(0),
        submission: SubmissionId(1),
        destination: 0,
        blended: 1,
        pixels: 1,
        blend_time: None,
    };
    for stamp in [
        Stamp {
            dur: Some(1),
            ..Stamp::default()
        },
        Stamp {
            tev: Some(1),
            ..Stamp::default()
        },
    ] {
        let mut line = String::new();
        assert!(write_event(&mut line, &stamp, &event).is_err());
        assert!(line.is_empty());
    }
}
