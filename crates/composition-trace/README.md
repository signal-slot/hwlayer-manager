# composition-trace

## Purpose

The formatter and strict parser for the `CETRACE v=1` trace line format, plus
a `Trace` sink (**read from source**, `src/lib.rs`). It lives outside
`composition-core` so the core stays dependency-free; this crate is `no_std`
and depends only on `composition-core` (only `runs` uses `alloc`).

## API

Public items of `src/` (**read from source**, `src/lib.rs` re-exports):

- `write_header(w, seq, &Header)`: writes the `hdr` line into a `core::fmt::Write`.
- `write_event(w, &Stamp, &TraceEvent)`: writes the line of one trace entry.
- `parse_line(&str) -> Result<Option<Record>, ParseError>`: parses one line.
- `Record` (`Header` or `Event`): one parsed line.
- `Event`: owned `TraceEvent`; `as_trace_event()` borrows it back.
- `Header`, `Stamp`: the `hdr` fields and the common event fields.
- `Source`, `Clock`: the `src=` and `clock=` values, each with `as_str()`.
- `Assignments`: the owned assignments of a parsed line.
- `ParseError { kind, offset }`, `ErrorKind`: why and where a line was refused.
- `LineTrace<W, C>`: a `Trace` sink writing one line per entry, for `Engine::with_trace`.
- `runs(&str)`, `Runs`, `Run`, `RunError`: split a log into runs at each `hdr` line; see [RUNS.md](./RUNS.md).
- `PREFIX` (`"CETRACE"`), `VERSION` (`1`): the line prefix and format version.

Format a `TraceEvent`, then parse it back (**observed**: this example was run
as a temporary test on the host, 2026-11-30):

```rust
use composition_core::{OutputId, SubmissionId, TraceEvent};
use composition_trace::{parse_line, write_event, ErrorKind, Record, Stamp};

let stamp = Stamp { seq: 4, t: 1_000_400_000, at: 16, ..Stamp::default() };
let ev = TraceEvent::Latched { output: OutputId(0), submission: SubmissionId(1) };
let mut line = String::new();
write_event(&mut line, &stamp, &ev).unwrap();
// line == "CETRACE v=1 ev=latched seq=4 t=1000400000 at=16 out=0 sub=1\n"

match parse_line(&line).unwrap() {
    Some(Record::Event { event, .. }) => assert_eq!(event.as_trace_event(), ev),
    _ => unreachable!(),
}
// Not a trace line: Ok(None), so a whole console log can be scanned.
assert_eq!(parse_line("[    1.0] kernel: hello").unwrap(), None);
// A malformed trace line: an error.
let err = parse_line("CETRACE v=2 ev=latched seq=4").unwrap_err();
assert_eq!(err.kind, ErrorKind::UnknownVersion(2));
```

## Format

The line format is specified in [docs/trace-format.md](../../docs/trace-format.md).

## Consumers

**Read from source** (each path checked to exist):

- `tools/drm-harness --trace FILE` writes trace lines; `drm-harness trace-check FILE` counts them.
- `scripts/check-trace-log.sh` checks a trace log.
- `scripts/trace-to-metrics.py` turns a trace log into metrics.

## Build status

- **Read from source**: built and tested on the host by
  `cargo test -p composition-trace`.
- **Read from source**: a `thumbv7em-none-eabihf` build of this crate is not
  part of CI. No hardware claim is made.
