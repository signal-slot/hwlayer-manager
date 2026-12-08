//! Generated round trip and single-byte mutation tests.
//!
//! A deterministic xorshift64 generator (fixed seeds, no dependency) makes
//! thousands of values of every event kind, with every `DropReason` and the
//! boundary numbers (0, 1, `u32::MAX`, `u64::MAX`, `i32::MIN`, `i32::MAX`).
//! Each value is formatted, parsed back, compared and formatted again (the
//! bytes must be identical). Each formatted line then gets six single-edit
//! mutations. For each, one of two outcomes is allowed: the parser refuses
//! the line, or the parsed value formats to exactly the mutated line. A
//! silent change of meaning fails the test and prints the seed, the
//! iteration and the line.

use composition_core::{
    limits::MAX_LAYERS, Assignment, BackendError, BufferId, DropReason, Error, OutputId, PlanError,
    PlaneId, PresentError, Rect, RejectReasons, SubmissionId, TraceEvent,
};
use composition_trace::{
    parse_line, write_event, write_header, Clock, Header, Record, Source, Stamp,
};

const KINDS: u64 = 9;
const PER_KIND: u64 = 2200;
const SEEDS: [u64; 3] = [
    0x9E37_79B9_7F4A_7C15,
    0x0123_4567_89AB_CDEF,
    0xD1B5_4A32_D192_ED03,
];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn flag(&mut self) -> bool {
        self.next() & 1 == 1
    }
    /// Boundary values often, small values often, the full range otherwise.
    fn wide(&mut self) -> u64 {
        const EDGE: [u64; 8] = [
            0,
            1,
            u32::MAX as u64 - 1,
            u32::MAX as u64,
            u32::MAX as u64 + 1,
            i32::MAX as u64,
            u64::MAX - 1,
            u64::MAX,
        ];
        match self.below(4) {
            0 => EDGE[self.below(EDGE.len() as u64) as usize],
            1 => self.below(16),
            2 => self.below(1 << 20),
            _ => self.next(),
        }
    }
    fn wide32(&mut self) -> u32 {
        match self.below(6) {
            0 => 0,
            1 => 1,
            2 => u32::MAX,
            _ => self.wide() as u32,
        }
    }
    fn wide_i32(&mut self) -> i32 {
        match self.below(6) {
            0 => i32::MIN,
            1 => i32::MAX,
            2 => -1,
            _ => self.wide() as u32 as i32,
        }
    }
}

const REASON_BITS: [RejectReasons; 11] = [
    RejectReasons::OUTPUT,
    RejectReasons::FORMAT,
    RejectReasons::SCALING,
    RejectReasons::SOURCE_SIZE,
    RejectReasons::ALPHA,
    RejectReasons::BLEND,
    RejectReasons::TRANSFORM,
    RejectReasons::FULL_OUTPUT,
    RejectReasons::Z_ORDER,
    RejectReasons::RESOURCE,
    RejectReasons::IN_USE,
];

fn rect(r: &mut Rng) -> Rect {
    Rect::new(r.wide_i32(), r.wide_i32(), r.wide32(), r.wide32())
}

fn assignments(r: &mut Rng) -> Vec<Assignment> {
    let n = r.below(MAX_LAYERS as u64 + 1) as usize;
    (0..n)
        .map(|layer| Assignment {
            layer,
            plane: PlaneId(r.wide32()),
            plane_index: r.below(64) as usize,
            zpos: r.wide_i32(),
            source: rect(r),
            destination: rect(r),
        })
        .collect()
}

fn backend_error(r: &mut Rng) -> BackendError {
    match r.below(5) {
        0 => BackendError::Rejected,
        1 => BackendError::Busy,
        2 => BackendError::UnknownBuffer(BufferId(r.wide32())),
        3 => BackendError::DeviceLost,
        _ => BackendError::Platform(r.wide_i32()),
    }
}

fn engine_error(r: &mut Rng) -> Error {
    match r.below(5) {
        0 => Error::StalePlan,
        1 => Error::PlanMismatch,
        2 => Error::Backend(backend_error(r)),
        3 => Error::Plan(match r.below(10) {
            0 => PlanError::UnknownOutput(OutputId(r.wide32())),
            1 => PlanError::TooManyLayers {
                count: r.wide() as usize,
            },
            2 => PlanError::UnknownBuffer {
                layer: r.below(MAX_LAYERS as u64) as usize,
                buffer: BufferId(r.wide32()),
            },
            3 => PlanError::InvalidSource {
                layer: r.below(MAX_LAYERS as u64) as usize,
            },
            4 => PlanError::InvalidDestination {
                layer: r.below(MAX_LAYERS as u64) as usize,
            },
            5 => PlanError::CannotClip {
                layer: r.below(MAX_LAYERS as u64) as usize,
            },
            6 => {
                let mut reasons = RejectReasons::NONE;
                for bit in REASON_BITS {
                    if r.flag() {
                        reasons |= bit;
                    }
                }
                PlanError::NoPlane {
                    layer: r.below(MAX_LAYERS as u64) as usize,
                    reasons,
                }
            }
            7 => PlanError::BackendRejected {
                candidates: r.wide32(),
            },
            8 => PlanError::LimitExceeded,
            _ => PlanError::Aborted,
        }),
        _ => Error::Present(match r.below(11) {
            0 => PresentError::UnknownBuffer(BufferId(r.wide32())),
            1 => PresentError::DuplicateBuffer(BufferId(r.wide32())),
            2 => PresentError::BufferTableFull,
            3 => PresentError::BufferInUse(BufferId(r.wide32())),
            4 => PresentError::BufferNotReady(BufferId(r.wide32())),
            5 => PresentError::BufferNotWritable(BufferId(r.wide32())),
            6 => PresentError::Busy(OutputId(r.wide32())),
            7 => PresentError::TooManyOutputs,
            8 => PresentError::TooManyBuffers,
            9 => PresentError::EventQueueFull,
            _ => PresentError::UnexpectedLatch {
                output: OutputId(r.wide32()),
                submission: SubmissionId(r.wide()),
            },
        }),
    }
}

/// A random event; `assigns` is the storage its slices borrow from.
fn event<'a>(r: &mut Rng, kind: u64, iteration: u64, assigns: &'a [Assignment]) -> TraceEvent<'a> {
    let output = OutputId(r.wide32());
    let submission = SubmissionId(r.wide());
    match kind {
        0 => TraceEvent::Check {
            output,
            assignments: assigns,
            result: if r.flag() {
                Ok(())
            } else {
                Err(backend_error(r))
            },
        },
        1 => TraceEvent::Validate {
            output,
            layers: r.below(MAX_LAYERS as u64 + 1) as usize,
            result: if r.flag() {
                Ok(assigns)
            } else {
                Err(engine_error(r))
            },
        },
        2 => TraceEvent::Commit {
            output,
            result: if r.flag() {
                Ok(submission)
            } else {
                Err(engine_error(r))
            },
        },
        3 => TraceEvent::Latched { output, submission },
        4 => TraceEvent::Released {
            buffer: BufferId(r.wide32()),
            submission: if r.flag() { Some(submission) } else { None },
        },
        5 => TraceEvent::Dropped {
            output,
            submission,
            reason: if iteration % 2 == 0 {
                DropReason::Replaced
            } else {
                DropReason::DeviceLost
            },
        },
        6 => TraceEvent::LatchTimeout { output, submission },
        7 => TraceEvent::DeviceLost,
        _ => TraceEvent::CapabilitiesChanged,
    }
}

fn stamp(r: &mut Rng, kind: u64) -> Stamp {
    Stamp {
        seq: r.wide(),
        t: r.wide(),
        at: r.wide(),
        tev: if kind == 3 && r.flag() {
            Some(r.wide())
        } else {
            None
        },
        dur: if (kind == 1 || kind == 2) && r.flag() {
            Some(r.wide())
        } else {
            None
        },
    }
}

fn generate<'a>(
    rng: &mut Rng,
    kind: u64,
    iteration: u64,
    assigns: &'a [Assignment],
) -> (Stamp, TraceEvent<'a>) {
    let ev = event(rng, kind, iteration, assigns);
    (stamp(rng, kind), ev)
}

fn format(st: &Stamp, ev: &TraceEvent<'_>, ctx: &str) -> String {
    let mut line = String::new();
    write_event(&mut line, st, ev).unwrap_or_else(|e| panic!("{ctx}: format: {e}"));
    assert!(line.ends_with('\n'), "{ctx}: {line:?}");
    line
}

/// Parses `line`; `Err` means refused.
fn reformat(line: &str) -> Result<String, String> {
    match parse_line(line) {
        Err(e) => Err(e.to_string()),
        Ok(None) => Err("not a trace line".into()),
        Ok(Some(Record::Event { stamp, event })) => {
            let mut out = String::new();
            write_event(&mut out, &stamp, &event.as_trace_event())
                .map_err(|_| "reformat failed".to_string())?;
            Ok(out)
        }
        Ok(Some(Record::Header { seq, header })) => {
            let mut out = String::new();
            write_header(&mut out, seq, &header).map_err(|_| "reformat failed".to_string())?;
            Ok(out)
        }
    }
}

/// The six mutations of the body of a line (no `\n`). Each returns the
/// mutated body; `pick` is a random number for the position.
fn mutations(body: &str, pick: u64) -> Vec<(&'static str, String)> {
    let b = body.as_bytes();
    let n = b.len();
    let mut out = Vec::new();
    let utf8 = |v: Vec<u8>| String::from_utf8(v).expect("ASCII line");

    // 1. delete one byte
    let at = (pick % n as u64) as usize;
    let mut v = b.to_vec();
    v.remove(at);
    out.push(("delete", utf8(v)));

    // 2. duplicate a key (append a copy of one field)
    let fields: Vec<&str> = body.split(' ').collect();
    let f = fields[1 + (pick / 7 % (fields.len() as u64 - 1)) as usize];
    out.push(("dup-key", format!("{body} {f}")));

    // 3. change a key name: the first letter of one key becomes `z`, or
    // the key gains a letter
    let idx = 2 + (pick / 11 % (fields.len() as u64 - 2)) as usize;
    let mut renamed: Vec<String> = fields.iter().map(|s| s.to_string()).collect();
    if pick & 1 == 0 && !renamed[idx].is_empty() {
        renamed[idx].replace_range(0..1, "z");
    } else {
        renamed[idx].insert(0, 'q');
    }
    out.push(("rename-key", renamed.join(" ")));

    // 4. insert a space
    let at = (pick / 13 % (n as u64 + 1)) as usize;
    let mut v = b.to_vec();
    v.insert(at, b' ');
    out.push(("insert-space", utf8(v)));

    // 5. trailing garbage
    const GARBAGE: [&str; 6] = ["x", " x", "\t", "=", "\"", " k=1"];
    out.push((
        "trailing",
        format!("{body}{}", GARBAGE[(pick / 17 % 6) as usize]),
    ));

    // 6. a non-digit in a number: pick a digit that follows `=` or a
    // digit and replace it
    let digits: Vec<usize> = (0..n).filter(|&i| b[i].is_ascii_digit()).collect();
    if !digits.is_empty() {
        let at = digits[(pick / 19 % digits.len() as u64) as usize];
        const BAD: &[u8; 5] = b"x-+G.";
        let mut v = b.to_vec();
        v[at] = BAD[(pick / 23 % 5) as usize];
        out.push(("non-digit", utf8(v)));
    }
    out
}

#[test]
fn generated_events_round_trip_byte_identical() {
    let mut per_kind = [0u64; KINDS as usize];
    let mut drops = [0u64; 2];
    for seed in SEEDS {
        let mut rng = Rng(seed);
        for iteration in 0..KINDS * PER_KIND {
            let kind = iteration % KINDS;
            per_kind[kind as usize] += 1;
            let ctx = format!("seed={seed:#x} iteration={iteration}");
            let assigns = assignments(&mut rng);
            let (st, ev) = generate(&mut rng, kind, iteration, &assigns);
            if let TraceEvent::Dropped { reason, .. } = ev {
                drops[(reason == DropReason::DeviceLost) as usize] += 1;
            }
            let line = format(&st, &ev, &ctx);
            let Some(Record::Event {
                stamp: ps,
                event: pe,
            }) = parse_line(&line).unwrap_or_else(|e| panic!("{ctx}: {line:?}: {e}"))
            else {
                panic!("{ctx}: {line:?}: not an event line");
            };
            assert_eq!(ps, st, "{ctx}: {line:?}");
            assert_eq!(pe.as_trace_event(), ev, "{ctx}: {line:?}");
            let again = format(&ps, &pe.as_trace_event(), &ctx);
            assert_eq!(again, line, "{ctx}: re-format differs");
        }
    }
    let want = SEEDS.len() as u64 * PER_KIND;
    assert!(per_kind.iter().all(|&n| n == want), "{per_kind:?}");
    assert!(drops.iter().all(|&n| n >= 2000), "{drops:?}");
}

#[test]
fn generated_single_byte_mutations_never_change_meaning_silently() {
    let mut refused = 0u64;
    let mut same = 0u64;
    for seed in SEEDS {
        let mut rng = Rng(seed ^ 0xA5A5_A5A5_A5A5_A5A5);
        for iteration in 0..KINDS * PER_KIND {
            let kind = iteration % KINDS;
            let ctx = format!("seed={seed:#x} iteration={iteration}");
            let assigns = assignments(&mut rng);
            let (st, ev) = generate(&mut rng, kind, iteration, &assigns);
            let line = format(&st, &ev, &ctx);
            let body = line.strip_suffix('\n').unwrap();
            let pick = rng.next();
            for (name, mutated_body) in mutations(body, pick) {
                let mutated = format!("{mutated_body}\n");
                match reformat(&mutated) {
                    Err(_) => refused += 1,
                    Ok(out) => {
                        assert_eq!(
                            out, mutated,
                            "{ctx}: mutation {name} changed meaning silently\n  original: {line:?}\n  mutated:  {mutated:?}\n  reformat: {out:?}"
                        );
                        same += 1;
                    }
                }
            }
        }
    }
    // Nearly everything is refused; the test is meaningful only if so.
    assert!(refused > same * 10, "refused={refused} same={same}");
}

fn word(rng: &mut Rng, alphabet: &[u8], max: u64) -> String {
    let len = 1 + rng.below(max);
    (0..len)
        .map(|_| alphabet[rng.below(alphabet.len() as u64) as usize] as char)
        .collect()
}

#[test]
fn generated_headers_round_trip_and_mutate_safely() {
    const WORD: &[u8] = b"abcXYZ019-_.:/,;";
    const TEXT: &[u8] = b"abc XYZ019-_.:/,;=()#!~";
    let mut rng = Rng(SEEDS[0]);
    for i in 0..2200u64 {
        let ctx = format!("header iteration={i}");
        let at_unit = word(&mut rng, WORD, 6);
        let build = word(&mut rng, TEXT, 12);
        let board = word(&mut rng, TEXT, 12);
        let header = Header {
            src: if rng.flag() {
                Source::Linux
            } else {
                Source::Zephyr
            },
            clock: [
                Clock::MonotonicNs,
                Clock::Cyc32,
                Clock::Cyc64,
                Clock::UptimeTicks,
            ][rng.below(4) as usize],
            freq_hz: rng.wide().max(1),
            t0: rng.wide(),
            at_unit: &at_unit,
            build: &build,
            board: &board,
        };
        let seq = rng.wide();
        let mut line = String::new();
        write_header(&mut line, seq, &header).unwrap_or_else(|e| panic!("{ctx}: {e}"));
        let Some(Record::Header {
            seq: ps,
            header: ph,
        }) = parse_line(&line).unwrap_or_else(|e| panic!("{ctx}: {line:?}: {e}"))
        else {
            panic!("{ctx}: {line:?}: not a header");
        };
        assert_eq!((ps, ph), (seq, header), "{ctx}: {line:?}");
        let mut again = String::new();
        write_header(&mut again, ps, &ph).unwrap();
        assert_eq!(again, line, "{ctx}");

        let body = line.strip_suffix('\n').unwrap();
        let pick = rng.next();
        for (name, mutated_body) in mutations(body, pick) {
            let mutated = format!("{mutated_body}\n");
            if let Ok(out) = reformat(&mutated) {
                assert_eq!(
                    out, mutated,
                    "{ctx}: mutation {name} changed meaning silently\n  original: {line:?}\n  mutated:  {mutated:?}"
                );
            }
        }
    }
}
