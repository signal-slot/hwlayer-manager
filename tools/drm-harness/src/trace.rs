//! `--trace FILE`: the engine's structured trace as `CETRACE` lines
//! (`docs/trace-format.md`), and `trace-check FILE`, which parses such a file
//! strictly and prints the counts per event type.
//!
//! One process-wide sink serves every engine of the run (a scenario may
//! reopen its backend, and `all` runs several sessions), so `seq` counts
//! across them. Every line is appended to the file as soon as it is recorded
//! (one `write` per line, the `File` has no user-space buffer), so a run
//! killed by SIGKILL keeps every event the engine produced before the kill,
//! and the file is complete after SIGTERM too (a stop ends the scenarios
//! normally, see `stop.rs`). Without `--trace` the sink reports itself
//! disabled and the engine prepares no entry.

use std::fs::File;
use std::io::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use composition_core::{DropReason, Trace, TraceEvent};
use composition_trace::{parse_line, Clock, Event, Header, LineTrace, Record, Source};

type Line = LineTrace<String, fn() -> u64>;

struct Sink {
    file: File,
    line: Line,
    /// Writes to the file that failed.
    write_failures: u64,
}

impl Sink {
    fn flush(&mut self) {
        let text = std::mem::take(self.line.writer_mut());
        if text.is_empty() {
            return;
        }
        if self.file.write_all(text.as_bytes()).is_err() {
            self.write_failures += 1;
        }
    }
}

static ENABLED: AtomicBool = AtomicBool::new(false);
static SINK: Mutex<Option<Sink>> = Mutex::new(None);

/// `CLOCK_MONOTONIC` in nanoseconds.
pub(crate) fn now_ns() -> u64 {
    let t = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
    u64::try_from(t.tv_sec)
        .unwrap_or(0)
        .saturating_mul(1_000_000_000)
        .saturating_add(u64::try_from(t.tv_nsec).unwrap_or(0))
}

/// Creates FILE and writes the `hdr` line; engines built with
/// [`SharedTrace`] write into it from now on.
pub fn enable(path: &Path) -> Result<(), String> {
    let file = File::create(path).map_err(|e| format!("--trace: cannot create the file: {e}"))?;
    let clock: fn() -> u64 = now_ns;
    let mut line = LineTrace::new(String::new(), clock);
    line.header(&Header {
        src: Source::Linux,
        clock: Clock::MonotonicNs,
        freq_hz: 1_000_000_000,
        t0: now_ns(),
        at_unit: "ms",
        build: env!("CARGO_PKG_VERSION"),
        board: "linux-drm",
    })
    .map_err(|_| "--trace: cannot format the header".to_string())?;
    let mut sink = Sink {
        file,
        line,
        write_failures: 0,
    };
    sink.flush();
    if sink.write_failures > 0 {
        return Err("--trace: cannot write the file".into());
    }
    *SINK.lock().unwrap_or_else(|e| e.into_inner()) = Some(sink);
    ENABLED.store(true, Ordering::Relaxed);
    Ok(())
}

/// Writes what is buffered to the file.
pub fn flush() {
    if let Some(sink) = SINK.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        sink.flush();
    }
}

/// Flushes and returns `(lines, failures)`: lines handed to the sink, and
/// lines it failed to format plus writes that failed. `None` without
/// `--trace`.
pub fn finish() -> Option<(u64, u64)> {
    let mut guard = SINK.lock().unwrap_or_else(|e| e.into_inner());
    let sink = guard.as_mut()?;
    sink.flush();
    Some((sink.line.seq(), sink.line.failed() + sink.write_failures))
}

/// The engine's sink: forwards to the process-wide one.
#[derive(Clone, Copy, Debug, Default)]
pub struct SharedTrace;

impl Trace for SharedTrace {
    fn enabled(&self) -> bool {
        ENABLED.load(Ordering::Relaxed)
    }

    fn record(&mut self, at: u64, event: TraceEvent<'_>) {
        let mut guard = SINK.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(sink) = guard.as_mut() {
            sink.line.record(at, event);
            sink.flush();
        }
    }
}

/// Counts of a trace file, in the order `trace-check` prints them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub lines: u64,
    pub hdr: u64,
    pub check: u64,
    pub validate: u64,
    pub commit_ok: u64,
    pub commit_err: u64,
    pub compose: u64,
    pub fill: u64,
    pub latched: u64,
    pub released: u64,
    pub dropped_replaced: u64,
    pub dropped_device_lost: u64,
    pub latch_timeout: u64,
    pub device_lost: u64,
    pub caps_changed: u64,
}

impl Counts {
    /// The `TRACE <type> <count>` lines, in a fixed order, zeros included.
    pub fn lines_text(&self) -> String {
        let rows: [(&str, u64); 17] = [
            ("lines", self.lines),
            ("hdr", self.hdr),
            ("check", self.check),
            ("validate", self.validate),
            ("commit", self.commit_ok + self.commit_err),
            ("commit_ok", self.commit_ok),
            ("commit_err", self.commit_err),
            ("compose", self.compose),
            ("fill", self.fill),
            ("latched", self.latched),
            ("released", self.released),
            ("dropped", self.dropped_replaced + self.dropped_device_lost),
            ("dropped_replaced", self.dropped_replaced),
            ("dropped_device_lost", self.dropped_device_lost),
            ("latch_timeout", self.latch_timeout),
            ("device_lost", self.device_lost),
            ("caps_changed", self.caps_changed),
        ];
        rows.iter()
            .map(|(k, n)| format!("TRACE {k} {n}\n"))
            .collect()
    }
}

/// Parses `text` strictly: a line that starts with `CETRACE` must be a valid
/// trace line, and there must be at least one. Other lines are ignored, so a
/// whole harness log can be given.
///
/// Also checks (docs/trace-format.md 3.3, 3.5, 8): the first trace line is the
/// only `hdr`, its `seq` is 0, and every later `seq` is the previous plus one.
/// A trace that ends early still passes if the lines it has are consecutive.
#[cfg(test)]
pub fn count(text: &str) -> Result<Counts, String> {
    count_bytes(text.as_bytes())
}

/// [`count`] on raw bytes: each line is decoded lossily, so non-UTF-8 noise
/// on a non-trace line (a serial log) is ignored.
pub fn count_bytes(bytes: &[u8]) -> Result<Counts, String> {
    let mut c = Counts::default();
    let mut next_seq: u64 = 0;
    for (index, raw) in bytes.split(|b| *b == b'\n').enumerate() {
        let line = String::from_utf8_lossy(raw);
        if !line.starts_with("CETRACE") {
            continue;
        }
        let at = index + 1;
        let record = match parse_line(&line) {
            Ok(None) => continue,
            Ok(Some(record)) => record,
            Err(e) => {
                return Err(format!(
                    "line {at}: malformed trace line: {:?} at offset {}",
                    e.kind, e.offset
                ))
            }
        };
        let (seq, is_hdr) = match &record {
            Record::Header { seq, .. } => (*seq, true),
            Record::Event { stamp, .. } => (stamp.seq, false),
        };
        if c.lines == 0 && !is_hdr {
            return Err(format!(
                "line {at}: trace line before the hdr line (the first CETRACE line must be hdr)"
            ));
        }
        if c.lines > 0 && is_hdr {
            return Err(format!(
                "line {at}: second hdr line (a trace has exactly one hdr, first)"
            ));
        }
        if seq != next_seq {
            return Err(format!(
                "line {at}: seq gap: expected seq={next_seq}, found seq={seq}"
            ));
        }
        next_seq = seq.wrapping_add(1);
        c.lines += 1;
        match record {
            Record::Header { .. } => c.hdr += 1,
            Record::Event { event, .. } => match event {
                Event::Check { .. } => c.check += 1,
                Event::Validate { .. } => c.validate += 1,
                Event::Commit { result, .. } => {
                    if result.is_ok() {
                        c.commit_ok += 1;
                    } else {
                        c.commit_err += 1;
                    }
                }
                // One per commit of a plan with a composition
                // (`--precompose`).
                Event::Compose { .. } => c.compose += 1,
                // One per `Engine::fill_buffer` call, refused or not (a
                // stopped producer's spare).
                Event::Fill { .. } => c.fill += 1,
                Event::Latched { .. } => c.latched += 1,
                Event::Released { .. } => c.released += 1,
                Event::Dropped { reason, .. } => match reason {
                    DropReason::Replaced => c.dropped_replaced += 1,
                    DropReason::DeviceLost => c.dropped_device_lost += 1,
                },
                Event::LatchTimeout { .. } => c.latch_timeout += 1,
                Event::DeviceLost => c.device_lost += 1,
                Event::CapabilitiesChanged => c.caps_changed += 1,
            },
        }
    }
    if c.lines == 0 {
        return Err("no trace line (CETRACE) in the file".into());
    }
    Ok(c)
}

/// `drm-harness trace-check FILE`: prints the counts, or why not.
/// Exit 0 good, 1 malformed or empty, 2 unreadable.
pub fn check_file(path: &Path) -> std::process::ExitCode {
    use std::process::ExitCode;
    let text = match std::fs::read(path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("drm-harness trace-check: cannot read the file: {e}");
            return ExitCode::from(2);
        }
    };
    match count_bytes(&text) {
        Ok(counts) => {
            print!("{}", counts.lines_text());
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("drm-harness trace-check: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::{OutputId, SubmissionId};

    fn sample() -> String {
        let clock: fn() -> u64 = || 5;
        let mut sink = LineTrace::new(String::new(), clock);
        sink.header(&Header {
            src: Source::Linux,
            clock: Clock::MonotonicNs,
            freq_hz: 1_000_000_000,
            t0: 1,
            at_unit: "ms",
            build: "t",
            board: "t",
        })
        .unwrap();
        let out = OutputId(1);
        let sub = SubmissionId(1);
        sink.record(
            0,
            TraceEvent::Commit {
                output: out,
                result: Ok(sub),
            },
        );
        sink.record(
            1,
            TraceEvent::Latched {
                output: out,
                submission: sub,
            },
        );
        sink.record(
            2,
            TraceEvent::Dropped {
                output: out,
                submission: SubmissionId(2),
                reason: DropReason::DeviceLost,
            },
        );
        sink.record(3, TraceEvent::DeviceLost);
        sink.into_inner()
    }

    #[test]
    fn counts_each_event_type() {
        let c = count(&sample()).unwrap();
        assert_eq!(c.lines, 5);
        assert_eq!(c.hdr, 1);
        assert_eq!(c.commit_ok, 1);
        assert_eq!(c.latched, 1);
        assert_eq!(c.dropped_device_lost, 1);
        assert_eq!(c.device_lost, 1);
        let text = c.lines_text();
        assert!(text.starts_with("TRACE lines 5\nTRACE hdr 1\n"));
        assert!(text.contains("TRACE dropped 1\n"));
        assert!(text.contains("TRACE released 0\n"));
    }

    #[test]
    fn other_lines_are_ignored() {
        let text = format!("harness version=1\n{}VERDICT x PASS ok\n", sample());
        assert_eq!(count(&text).unwrap().lines, 5);
    }

    #[test]
    fn a_malformed_line_fails_the_file() {
        let text = format!("{}CETRACE v=1 ev=latched seq=abc\n", sample());
        let e = count(&text).unwrap_err();
        assert!(e.starts_with("line 6: malformed trace line"), "{e}");
        let text = sample().replace("ev=commit", "ev=frobnicate");
        assert!(count(&text).is_err());
        let text = sample().replace("v=1", "v=2");
        assert!(count(&text).is_err());
    }

    #[test]
    fn non_utf8_noise_on_other_lines_is_ignored() {
        let mut bytes = b"noise \xff\xfe\n".to_vec();
        bytes.extend_from_slice(sample().as_bytes());
        bytes.extend_from_slice(b"\x80\x81 more noise\n");
        assert_eq!(count_bytes(&bytes).unwrap().lines, 5);
    }

    #[test]
    fn a_file_without_trace_lines_fails() {
        assert!(count("").is_err());
        assert!(count("VERDICT a PASS b\n").is_err());
    }

    // ---- every line the harness can emit parses with composition-trace ----

    use composition_core::{Assignment, BackendError, BufferId, Error, PlaneId, Rect};

    /// A sink built the way `enable` builds it, with a fixed clock.
    fn harness_sink() -> Line {
        let clock: fn() -> u64 = || 77;
        let mut line = LineTrace::new(String::new(), clock);
        line.header(&Header {
            src: Source::Linux,
            clock: Clock::MonotonicNs,
            freq_hz: 1_000_000_000,
            t0: 1,
            at_unit: "ms",
            build: env!("CARGO_PKG_VERSION"),
            board: "linux-drm",
        })
        .unwrap();
        line
    }

    /// The lines check tools select: those starting with the `CETRACE`
    /// token (the harness adds no other prefix or timestamp).
    fn trace_lines(text: &str) -> Vec<&str> {
        text.lines()
            .filter(|l| l.starts_with(composition_trace::PREFIX))
            .collect()
    }

    fn assignment() -> Assignment {
        Assignment {
            layer: 0,
            plane: PlaneId(31),
            plane_index: 1,
            zpos: 2,
            source: Rect {
                x: 0,
                y: 0,
                width: 64,
                height: 32,
            },
            destination: Rect {
                x: 10,
                y: 20,
                width: 64,
                height: 32,
            },
        }
    }

    #[test]
    fn every_event_the_harness_can_emit_parses_back() {
        let out = OutputId(3);
        let sub = SubmissionId(7);
        let assigned = [assignment()];
        let errors = [
            Error::Backend(BackendError::DeviceLost),
            Error::Backend(BackendError::Busy),
            Error::Backend(BackendError::Rejected),
            Error::Backend(BackendError::Platform(-22)),
            Error::StalePlan,
        ];
        let mut events: Vec<TraceEvent<'_>> = vec![
            TraceEvent::Check {
                output: out,
                assignments: &assigned,
                result: Ok(()),
            },
            TraceEvent::Check {
                output: out,
                assignments: &assigned,
                result: Err(BackendError::Rejected),
            },
            TraceEvent::Validate {
                output: out,
                layers: 1,
                result: Ok(&assigned),
            },
            TraceEvent::Commit {
                output: out,
                result: Ok(sub),
            },
            TraceEvent::Compose {
                output: out,
                submission: sub,
                destination: 0,
                blended: 0b10,
                pixels: 2048,
                blend_time: Some(3),
            },
            TraceEvent::Compose {
                output: out,
                submission: sub,
                destination: 0,
                blended: 0b110,
                pixels: 0,
                blend_time: None,
            },
            TraceEvent::Fill {
                spare: BufferId(5),
                background: BufferId(6),
                result: Ok(2048),
                blend_time: Some(2),
            },
            TraceEvent::Fill {
                spare: BufferId(5),
                background: BufferId(6),
                result: Err(Error::Present(composition_core::PresentError::BufferInUse(
                    BufferId(5),
                ))),
                blend_time: None,
            },
            TraceEvent::Latched {
                output: out,
                submission: sub,
            },
            TraceEvent::Released {
                buffer: BufferId(4),
                submission: Some(sub),
            },
            TraceEvent::Released {
                buffer: BufferId(4),
                submission: None,
            },
            TraceEvent::LatchTimeout {
                output: out,
                submission: sub,
            },
            TraceEvent::DeviceLost,
            TraceEvent::CapabilitiesChanged,
        ];
        for reason in [DropReason::Replaced, DropReason::DeviceLost] {
            events.push(TraceEvent::Dropped {
                output: out,
                submission: sub,
                reason,
            });
        }
        for e in errors {
            events.push(TraceEvent::Validate {
                output: out,
                layers: 2,
                result: Err(e),
            });
            events.push(TraceEvent::Commit {
                output: out,
                result: Err(e),
            });
        }

        let mut sink = harness_sink();
        for (i, event) in events.iter().enumerate() {
            sink.record(i as u64 * 5, *event);
        }
        assert_eq!(sink.failed(), 0);
        let text = sink.into_inner();
        let lines = trace_lines(&text);
        assert_eq!(lines.len(), events.len() + 1, "{text}");
        for (i, (line, event)) in lines[1..].iter().zip(&events).enumerate() {
            let Some(Record::Event { stamp, event: got }) =
                parse_line(line).unwrap_or_else(|e| panic!("{line:?}: {e}"))
            else {
                panic!("{line:?} is not an event");
            };
            assert_eq!(got.as_trace_event(), *event, "{line:?}");
            assert_eq!(stamp.seq, i as u64 + 1, "{line:?}");
            assert_eq!(stamp.at, i as u64 * 5, "{line:?}");
            assert_eq!(stamp.t, 77, "{line:?}");
        }
        // The whole text also counts, with every kind seen.
        let c = count(&text).unwrap();
        assert_eq!(c.lines as usize, events.len() + 1);
        assert_eq!(c.hdr, 1);
        assert_eq!(c.check, 2);
        assert_eq!(c.compose, 2);
        assert_eq!(c.fill, 2);
        assert_eq!(c.released, 2);
        assert_eq!(c.dropped_replaced, 1);
        assert_eq!(c.dropped_device_lost, 1);
        assert_eq!(c.latch_timeout, 1);
        assert_eq!(c.device_lost, 1);
        assert_eq!(c.caps_changed, 1);
        assert_eq!(c.commit_ok, 1);
        assert_eq!(c.commit_err, errors.len() as u64);
        assert_eq!(c.validate, 1 + errors.len() as u64);
    }

    #[test]
    fn the_header_line_parses_with_the_harness_fields() {
        let text = harness_sink().into_inner();
        let lines = trace_lines(&text);
        assert_eq!(lines.len(), 1);
        let Some(Record::Header { seq, header }) = parse_line(lines[0]).unwrap() else {
            panic!("not a header: {:?}", lines[0]);
        };
        assert_eq!(seq, 0);
        assert_eq!(header.src, Source::Linux);
        assert_eq!(header.clock, Clock::MonotonicNs);
        assert_eq!(header.freq_hz, 1_000_000_000);
        assert_eq!(header.t0, 1);
        assert_eq!(header.at_unit, "ms");
        assert_eq!(header.build, env!("CARGO_PKG_VERSION"));
        assert_eq!(header.board, "linux-drm");
    }

    #[test]
    fn seq_increases_by_one_per_line_and_the_sink_counts_it() {
        let mut sink = harness_sink();
        for _ in 0..4 {
            sink.record(0, TraceEvent::DeviceLost);
        }
        assert_eq!(sink.seq(), 5);
        let text = sink.into_inner();
        let seqs: Vec<u64> = trace_lines(&text)
            .iter()
            .map(|l| match parse_line(l).unwrap().unwrap() {
                Record::Header { seq, .. } => seq,
                Record::Event { stamp, .. } => stamp.seq,
            })
            .collect();
        assert_eq!(seqs, [0, 1, 2, 3, 4]);
    }

    #[test]
    fn harness_log_with_other_lines_around_the_trace_still_counts() {
        let mut sink = harness_sink();
        sink.record(0, TraceEvent::CapabilitiesChanged);
        let log = format!("harness start\n{}VERDICT x PASS ok\n", sink.into_inner());
        assert_eq!(trace_lines(&log).len(), 2);
        assert_eq!(count(&log).unwrap().lines, 2);
    }
}
