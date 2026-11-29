//! Readiness decisions replay identically from a trace (docs/sync-fences.md
//! §3.1). Host tests only: nothing here is a statement about hardware or
//! vkms.
//!
//! `composition-trace` has a parser (`parse_line`) but no replay engine, so
//! "replay" here means: a deterministic multi-frame scenario with pending,
//! signalled, failed and timed-out buffers runs live and records which
//! frames were submitted or refused and which events followed, in order.
//! The trace written during the same run is then parsed back through the
//! public API and reduced to the same decision list. The two lists must be
//! equal, and a second run from the same inputs must produce a
//! byte-identical trace. A run that never uses readiness tokens must leave
//! no readiness-specific records (`present.buffer_not_ready`, `dropped`) in
//! its trace.

use composition_core::{
    BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, PresentError,
    ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;
use composition_trace::{parse_line, Clock, Event, Header, LineTrace, Record, Source};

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
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn tok(b: BufferId) -> ReadyToken {
    ReadyToken(u64::from(b.0) + 100)
}

/// What a caller can observe of the frame decisions, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Decision {
    /// `present` returned: the submission, or the refusal.
    Commit(Result<SubmissionId, Error>),
    Latched(SubmissionId),
    Dropped(SubmissionId),
    Released(BufferId),
}

type Sink = LineTrace<String, Box<dyn FnMut() -> u64>>;
type Eng<'a> = Engine<FakeBackend, &'a mut Sink>;

fn show(engine: &mut Eng<'_>, buffer: BufferId, live: &mut Vec<Decision>) {
    let layers = [Layer::new(buffer, FULL, FULL, 0)];
    let result = engine.present(&Frame {
        output: OUT,
        layers: &layers,
    });
    live.push(Decision::Commit(result));
}

fn drain(engine: &mut Eng<'_>, live: &mut Vec<Decision>) {
    while let Some(event) = engine.poll_event().unwrap() {
        live.push(match event {
            DisplayEvent::Presented { submission, .. } => Decision::Latched(submission),
            DisplayEvent::Dropped { submission, .. } => Decision::Dropped(submission),
            DisplayEvent::Released { buffer } => Decision::Released(buffer),
            other => panic!("unexpected event {other:?}"),
        });
    }
}

/// Runs the scenario; returns the live decisions and the trace text.
/// `tokens` selects whether buffers are finished with readiness tokens or
/// plainly.
fn run(waits: bool, tokens: bool) -> (Vec<Decision>, String) {
    let mut now = 0u64;
    let mut sink: Sink = LineTrace::new(
        String::new(),
        Box::new(move || {
            now += 10;
            now
        }),
    );
    sink.header(&HEADER).unwrap();
    let mut live = Vec::new();
    {
        let mut backend = FakeBackend::new(caps());
        backend.set_waits_for_readiness(waits);
        let mut e = Engine::new(backend).with_trace(&mut sink);
        e.set_readiness_timeout(Some(100));
        let ids: Vec<BufferId> = (1..=5).map(BufferId).collect();
        for &b in &ids {
            let info = BufferInfo {
                size: Size::new(640, 480),
                format: PixelFormat::XRGB8888,
                modifier: Modifier::LINEAR,
            };
            e.register_buffer(b, info).unwrap();
        }
        let finish = |e: &mut Eng<'_>, b: BufferId| {
            if tokens {
                e.finish_write_pending(b, tok(b)).unwrap();
            } else {
                e.finish_write(b).unwrap();
            }
        };
        let [a, b, c, d, f] = [ids[0], ids[1], ids[2], ids[3], ids[4]];
        e.advance_time(1);
        // Signalled buffer.
        finish(&mut e, a);
        e.readiness_signalled(tok(a));
        show(&mut e, a, &mut live);
        e.backend_mut().vsync();
        drain(&mut e, &mut live);
        // Pending buffer, then signalled.
        finish(&mut e, b);
        show(&mut e, b, &mut live);
        drain(&mut e, &mut live);
        e.readiness_signalled(tok(b));
        show(&mut e, b, &mut live);
        e.backend_mut().vsync();
        drain(&mut e, &mut live);
        // Failed buffer.
        finish(&mut e, c);
        show(&mut e, c, &mut live);
        if tokens {
            let _ = e.readiness_failed(tok(c));
        }
        e.backend_mut().vsync();
        drain(&mut e, &mut live);
        show(&mut e, c, &mut live);
        drain(&mut e, &mut live);
        // Timed-out buffer.
        e.advance_time(50);
        finish(&mut e, d);
        show(&mut e, d, &mut live);
        e.advance_time(500);
        e.backend_mut().vsync();
        drain(&mut e, &mut live);
        show(&mut e, d, &mut live);
        drain(&mut e, &mut live);
        // Recovered and late-signalled buffers show.
        if tokens {
            e.begin_write(c).unwrap();
            e.finish_write(c).unwrap();
        }
        show(&mut e, c, &mut live);
        e.backend_mut().vsync();
        drain(&mut e, &mut live);
        finish(&mut e, f);
        e.readiness_signalled(tok(f));
        show(&mut e, f, &mut live);
        e.backend_mut().vsync();
        drain(&mut e, &mut live);
        drop(e);
    }
    assert_eq!(sink.failed(), 0);
    (live, sink.into_inner())
}

/// Reduces a trace to the decision list, using only `parse_line`.
fn replay(trace: &str) -> Vec<Decision> {
    let mut out = Vec::new();
    for (n, line) in trace.lines().enumerate() {
        match parse_line(line).unwrap_or_else(|e| panic!("{line:?}: {e}")) {
            Some(Record::Header { .. }) | None => {}
            Some(Record::Event { stamp, event }) => {
                assert_eq!(stamp.seq, n as u64, "{line}");
                match event {
                    Event::Commit { result, .. } => out.push(Decision::Commit(result)),
                    Event::Latched { submission, .. } => out.push(Decision::Latched(submission)),
                    Event::Dropped { submission, .. } => out.push(Decision::Dropped(submission)),
                    Event::Released { buffer, .. } => out.push(Decision::Released(buffer)),
                    _ => {}
                }
            }
        }
    }
    out
}

fn is_readiness_refusal(d: &Decision) -> bool {
    matches!(
        d,
        Decision::Commit(Err(Error::Present(PresentError::BufferNotReady(_))))
    )
}

#[test]
fn replay_equals_live_run_on_a_refusing_backend() {
    let (live, trace) = run(false, true);
    assert_eq!(replay(&trace), live);
    // Pending, failed and timed-out buffers were refused; others submitted.
    assert!(live.iter().filter(|d| is_readiness_refusal(d)).count() >= 4);
    assert!(live.iter().any(|d| matches!(d, Decision::Commit(Ok(_)))));
    assert!(live.iter().any(|d| matches!(d, Decision::Latched(_))));
}

#[test]
fn replay_equals_live_run_on_a_waiting_backend_with_drops() {
    let (live, trace) = run(true, true);
    assert_eq!(replay(&trace), live);
    let drops = live
        .iter()
        .filter(|d| matches!(d, Decision::Dropped(_)))
        .count();
    assert!(
        drops >= 2,
        "failed and timed-out submissions drop: {live:?}"
    );
    // Failed and timed-out buffers are refused afterwards.
    assert!(live.iter().any(is_readiness_refusal));
    // A dropped submission is never latched.
    for d in &live {
        if let Decision::Dropped(s) = d {
            assert!(!live.contains(&Decision::Latched(*s)), "{s:?}");
        }
    }
}

#[test]
fn the_same_inputs_record_a_byte_identical_trace() {
    for waits in [false, true] {
        let (live1, trace1) = run(waits, true);
        let (live2, trace2) = run(waits, true);
        assert_eq!(live1, live2);
        assert_eq!(trace1, trace2);
        assert!(!trace1.is_empty());
    }
}

#[test]
fn a_run_without_tokens_has_no_readiness_records() {
    for waits in [false, true] {
        let (live, trace) = run(waits, false);
        assert_eq!(replay(&trace), live);
        assert!(!live.iter().any(is_readiness_refusal));
        assert!(!live.iter().any(|d| matches!(d, Decision::Dropped(_))));
        assert!(!trace.contains("buffer_not_ready"), "{trace}");
        assert!(!trace.contains("dropped"), "{trace}");
        assert!(live.iter().any(|d| matches!(d, Decision::Latched(_))));
    }
}
