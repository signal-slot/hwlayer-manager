//! Pins SoW §2 "In scope": *Test harnesses, visual validation, trace/metrics*,
//! for the trace part. Host only; no result here is a hardware result.
//!
//! What the tests pin (current behaviour of `composition-trace` over the
//! fake backend):
//!
//! - `display_events_and_frame_transactions_round_trip_without_loss`: the
//!   events of a frame transaction (submission = `commit`, latch/present =
//!   `latched`, `released`, and rejection = a failed `validate`, a
//!   `dropped`, a `device_lost`) written by `LineTrace` parse back to the
//!   same `TraceEvent`s the engine recorded.
//! - `metrics_of_trace_format_section_8_are_computable_from_a_trace`: the
//!   metrics of `docs/trace-format.md` section 8 that need only the lines
//!   (submit-to-latch, dropped frames, the ordering and `seq` checks) are
//!   computed from a parsed log.
//! - `latch_time_and_duration_survive_the_format`: `tev` and `dur`, which
//!   the sink cannot fill, are carried losslessly by the formatter.
//!
//! Outside this crate: visual validation (camera or photodiode capture,
//! image comparison) and the test harnesses themselves live in `tools/`
//! and the board scripts; the crate only supplies the record format. CPU,
//! memory, bandwidth and power metrics are not computable from these lines
//! (section 8 of the format document).

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, SubmissionId,
    Trace, TraceEvent, Zpos,
};
use composition_fake::FakeBackend;
use composition_trace::{
    parse_line, write_event, Clock, Event, Header, LineTrace, Record, Source, Stamp,
};

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const HEADER: Header<'static> = Header {
    src: Source::Linux,
    clock: Clock::MonotonicNs,
    freq_hz: 1_000_000_000,
    t0: 0,
    at_unit: "same",
    build: "test",
    board: "fake",
};

fn caps() -> Capabilities {
    let mut caps = Capabilities {
        replace_pending: true,
        ..Capabilities::default()
    };
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(31),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

/// Forwards to the line sink and keeps the `Debug` text of every entry, so
/// the parsed log can be compared with what the engine recorded.
struct Tee<'s, S: Trace> {
    inner: &'s mut S,
    seen: &'s mut Vec<String>,
}

impl<S: Trace> Trace for Tee<'_, S> {
    fn record(&mut self, at: u64, event: TraceEvent<'_>) {
        self.seen.push(format!("{event:?}"));
        self.inner.record(at, event);
    }
}

/// A run: four frames latched, one replaced, one lost with the device, one
/// refused. Returns the log text and the entries the engine recorded.
fn run() -> (String, Vec<String>) {
    let mut now = 0u64;
    let mut sink = LineTrace::new(String::new(), move || {
        now += 10;
        now
    });
    sink.header(&HEADER).unwrap();
    let mut seen = Vec::new();
    let tee = Tee {
        inner: &mut sink,
        seen: &mut seen,
    };
    let mut engine = Engine::new(FakeBackend::new(caps())).with_trace(tee);
    let buffers = [BufferId(1), BufferId(2), BufferId(3)];
    for b in buffers {
        let info = BufferInfo {
            size: Size::new(640, 480),
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(b, info).unwrap();
        engine.finish_write(b).unwrap();
    }
    for n in 0..6usize {
        engine.advance_time(16 * (n as u64 + 1));
        let layers = [Layer::new(buffers[n % 3], FULL, FULL, 0)];
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        engine.present(&frame).unwrap();
        // Frame 4 is replaced by 5; 5 is lost with the device.
        if n < 4 {
            engine.backend_mut().vsync();
            while engine.poll_event().unwrap().is_some() {}
        }
    }
    let unknown = [Layer::new(BufferId(99), FULL, FULL, 0)];
    assert!(engine
        .present(&Frame {
            output: OUT,
            layers: &unknown,
        })
        .is_err());
    engine.backend_mut().lose_device();
    while engine.poll_event().unwrap().is_some() {}
    drop(engine);
    assert_eq!(sink.failed(), 0);
    (sink.into_inner(), seen)
}

fn parse_all(log: &str) -> Vec<(Stamp, Event)> {
    let mut lines = log.lines();
    match parse_line(lines.next().unwrap()).unwrap().unwrap() {
        Record::Header { seq: 0, header } => assert_eq!(header, HEADER),
        other => panic!("first line is not the header: {other:?}"),
    }
    lines
        .map(
            |l| match parse_line(l).unwrap_or_else(|e| panic!("{l:?}: {e}")) {
                Some(Record::Event { stamp, event }) => (stamp, event),
                other => panic!("{l:?} parsed as {other:?}"),
            },
        )
        .collect()
}

#[test]
fn display_events_and_frame_transactions_round_trip_without_loss() {
    let (log, seen) = run();
    let parsed = parse_all(&log);
    // One line per recorded entry, in order, each equal to what the engine
    // recorded.
    assert_eq!(parsed.len(), seen.len());
    for ((_, event), recorded) in parsed.iter().zip(&seen) {
        assert_eq!(&format!("{:?}", event.as_trace_event()), recorded);
    }
    let has = |f: fn(&Event) -> bool| parsed.iter().any(|(_, e)| f(e));
    // Submission, latch/present, release, rejection, drop, device loss.
    assert!(has(|e| matches!(e, Event::Commit { result: Ok(_), .. })));
    assert!(has(|e| matches!(e, Event::Validate { result: Err(_), .. })));
    assert!(has(|e| matches!(e, Event::Latched { .. })));
    assert!(has(|e| matches!(
        e,
        Event::Released {
            submission: Some(_),
            ..
        }
    )));
    assert!(has(|e| matches!(e, Event::Dropped { .. })));
    assert!(has(|e| matches!(e, Event::DeviceLost)));
    // Re-formatting the parsed events gives the lines back.
    for ((stamp, event), line) in parsed.iter().zip(log.lines().skip(1)) {
        let mut again = String::new();
        write_event(&mut again, stamp, &event.as_trace_event()).unwrap();
        assert_eq!(again.trim_end(), line);
    }
}

#[test]
fn metrics_of_trace_format_section_8_are_computable_from_a_trace() {
    let (log, _) = run();
    let parsed = parse_all(&log);

    // `seq` has no gap (M-6 check): the header is 0, events follow.
    for (i, (stamp, _)) in parsed.iter().enumerate() {
        assert_eq!(stamp.seq, i as u64 + 1);
    }

    let mut commit_t = std::collections::BTreeMap::<u64, u64>::new();
    let mut ended = std::collections::BTreeMap::<u64, &str>::new();
    let mut submit_to_latch = Vec::new();
    let mut latched_so_far = Vec::new();
    let mut releases = 0;
    for (stamp, event) in &parsed {
        match event {
            Event::Commit {
                result: Ok(SubmissionId(s)),
                ..
            } => {
                commit_t.insert(*s, stamp.t);
            }
            Event::Latched {
                submission: SubmissionId(s),
                ..
            } => {
                assert!(ended.insert(*s, "latched").is_none(), "sub {s} ends twice");
                submit_to_latch.push(stamp.t - commit_t[s]);
                latched_so_far.push(*s);
            }
            Event::Dropped {
                submission: SubmissionId(s),
                ..
            } => {
                assert!(ended.insert(*s, "dropped").is_none(), "sub {s} ends twice");
            }
            Event::Released {
                submission: Some(SubmissionId(s)),
                ..
            } => {
                // Not released before its submission ended: dropped, or
                // taken off screen by a later latch.
                let dropped = ended.get(s) == Some(&"dropped");
                let replaced = latched_so_far.iter().any(|l| l > s);
                assert!(dropped || replaced, "sub {s} released too early");
                releases += 1;
            }
            _ => {}
        }
    }
    // Every committed submission ends in exactly one of latched / dropped.
    assert_eq!(
        commit_t.keys().collect::<Vec<_>>(),
        ended.keys().collect::<Vec<_>>()
    );
    let latched = ended.values().filter(|v| **v == "latched").count();
    let dropped = ended.values().filter(|v| **v == "dropped").count();
    assert_eq!((latched, dropped), (4, 2));
    // The sink clock advances 10 per line, so submit-to-latch is a positive
    // multiple of 10 for each latched frame.
    assert_eq!(submit_to_latch.len(), 4);
    assert!(submit_to_latch.iter().all(|d| *d > 0 && d % 10 == 0));
    assert!(releases >= 3);
}

#[test]
fn latch_time_and_duration_survive_the_format() {
    // Section 8: `validate dur=` and `commit t` to `latched tev` need fields
    // the sink leaves out; the formatter and parser carry them exactly.
    let stamp = |seq, tev, dur| Stamp {
        seq,
        t: 1_000_300_000,
        at: 1_000_200_000,
        tev,
        dur,
    };
    let commit = TraceEvent::Commit {
        output: OUT,
        result: Ok(SubmissionId(1)),
    };
    let latched = TraceEvent::Latched {
        output: OUT,
        submission: SubmissionId(1),
    };
    let mut lines = String::new();
    write_event(&mut lines, &stamp(1, None, Some(80_000)), &commit).unwrap();
    write_event(&mut lines, &stamp(2, Some(1_016_667_000), None), &latched).unwrap();
    let mut it = lines.lines().map(|l| parse_line(l).unwrap().unwrap());
    let Some(Record::Event {
        stamp: s1,
        event: e1,
    }) = it.next()
    else {
        panic!("commit line")
    };
    let Some(Record::Event {
        stamp: s2,
        event: e2,
    }) = it.next()
    else {
        panic!("latched line")
    };
    assert_eq!(s1.dur, Some(80_000));
    assert_eq!(e1.as_trace_event(), commit);
    assert_eq!(s2.tev, Some(1_016_667_000));
    assert_eq!(e2.as_trace_event(), latched);
    // Latch minus submission: the "submit-to-latch" metric.
    assert_eq!(s2.tev.unwrap() - s1.t, 16_367_000);
}
