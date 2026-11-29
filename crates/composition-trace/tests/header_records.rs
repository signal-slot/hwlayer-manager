//! Header (`hdr`) records: every `Source` and `Clock` round-trips, and an
//! unknown version, source or clock, or a missing field, is refused with
//! the right `ErrorKind`.

use composition_trace::{
    parse_line, write_header, Clock, ErrorKind, Header, ParseError, Record, Source,
};

const SOURCES: [Source; 2] = [Source::Linux, Source::Zephyr];
const CLOCKS: [Clock; 4] = [
    Clock::MonotonicNs,
    Clock::Cyc32,
    Clock::Cyc64,
    Clock::UptimeTicks,
];

const GOOD: &str = "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1 at_unit=same build=\"b\" board=\"b\"";

fn header(src: Source, clock: Clock) -> Header<'static> {
    Header {
        src,
        clock,
        freq_hz: 800_000_000,
        t0: 12_000,
        at_unit: "same",
        build: "rev 1",
        board: "board x",
    }
}

fn format(seq: u64, h: &Header<'_>) -> String {
    let mut line = String::new();
    write_header(&mut line, seq, h).unwrap();
    line
}

fn error(line: &str) -> ParseError {
    match parse_line(line) {
        Err(e) => e,
        Ok(r) => panic!("{line:?} was accepted as {r:?}"),
    }
}

#[test]
fn good_line_parses() {
    assert!(matches!(
        parse_line(GOOD),
        Ok(Some(Record::Header { seq: 0, .. }))
    ));
}

#[test]
fn every_source_and_clock_round_trips() {
    for src in SOURCES {
        for clock in CLOCKS {
            let h = header(src, clock);
            let line = format(7, &h);
            assert!(line.contains(&format!("src={} ", src.as_str())), "{line:?}");
            assert!(
                line.contains(&format!("clock={} ", clock.as_str())),
                "{line:?}"
            );
            let record = parse_line(&line).unwrap().unwrap();
            assert_eq!(record, Record::Header { seq: 7, header: h }, "{line:?}");
            let Record::Header { seq, header } = record else {
                unreachable!()
            };
            assert_eq!(format(seq, &header), line);
        }
    }
}

#[test]
fn unknown_version() {
    for v in [0, 2, 99] {
        let line = GOOD.replace("v=1", &format!("v={v}"));
        assert_eq!(error(&line).kind, ErrorKind::UnknownVersion(v), "{line:?}");
    }
}

#[test]
fn unknown_source() {
    for src in ["windows", "Linux", "linux2"] {
        let line = GOOD.replace("src=linux", &format!("src={src}"));
        let e = error(&line);
        assert_eq!(e.kind, ErrorKind::BadValue("src"), "{line:?}");
        assert_eq!(e.offset, line.find(src).unwrap(), "{line:?}");
    }
}

#[test]
fn unknown_clock() {
    for clock in ["rtc", "MonotonicNs", "cyc16", "monotonic_ns2"] {
        let line = GOOD.replace("clock=monotonic_ns", &format!("clock={clock}"));
        let e = error(&line);
        assert_eq!(e.kind, ErrorKind::BadValue("clock"), "{line:?}");
        assert_eq!(e.offset, line.find(clock).unwrap(), "{line:?}");
    }
}

#[test]
fn missing_field() {
    for (key, pattern) in [
        ("seq", " seq=0"),
        ("src", " src=linux"),
        ("clock", " clock=monotonic_ns"),
        ("freq_hz", " freq_hz=1000000000"),
        ("t0", " t0=1"),
        ("at_unit", " at_unit=same"),
        ("build", " build=\"b\""),
        ("board", " board=\"b\""),
    ] {
        let line = GOOD.replacen(pattern, "", 1);
        assert_ne!(line, GOOD, "{key}");
        let e = error(&line);
        assert_eq!(e.kind, ErrorKind::MissingField(key), "{line:?}: {e}");
        assert_eq!(e.offset, line.len(), "{line:?}");
    }
}
