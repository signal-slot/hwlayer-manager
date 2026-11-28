# composition-trace

## Purpose

The formatter and strict parser for the trace line format in
[`docs/trace-format.md`](../../docs/trace-format.md). They live outside
`composition-core` so that the core stays dependency-free. The crate is
`no_std`, allocation-free and has no `unsafe`.

## API

- `write_header(w, seq, &Header)`: writes the `hdr` line into any `core::fmt::Write`.
- `write_event(w, &Stamp, &TraceEvent)`: writes the line of one trace event.
- `parse_line(&str) -> Result<Option<Record>, ParseError>`: parses one line.
- `Record`: a parsed line, `Header { seq, header }` or `Event { stamp, event }`.
- `Event`: owned counterpart of `TraceEvent`; `as_trace_event()` borrows it back.
- `Header`, `Stamp`, `Source`, `Clock`: the fields of the `hdr` line and the common event fields.
- `ParseError`, `ErrorKind`: the refusal of a malformed trace line, with its offset.
- `LineTrace`: a `Trace` sink that formats every entry into a writer, for `Engine::with_trace`.
- `PREFIX` (`"CETRACE"`), `VERSION` (`1`): format constants.

Format an event, then parse it back:

```rust
use composition_core::{BufferId, TraceEvent};
use composition_trace::{parse_line, write_event, Record, Stamp};

let mut line = String::new();
let ev = TraceEvent::Released { buffer: BufferId(7), submission: None };
write_event(&mut line, &Stamp::default(), &ev).unwrap();

let Some(Record::Event { event, .. }) = parse_line(&line).unwrap() else { panic!() };
assert_eq!(event.as_trace_event(), ev);
```

`parse_line` returns `Ok(None)` for a line that is not a trace line, so it can
run over a whole console log, and an error for a malformed trace line:

```rust
use composition_trace::parse_line;

assert!(parse_line("boot: ok").unwrap().is_none());
assert!(parse_line("CETRACE v=1 ev=bogus").is_err());
```

## Format

The line format is specified in [`docs/trace-format.md`](../../docs/trace-format.md);
this page does not copy it.

## Consumers

- `tools/drm-harness --trace`: writes the lines during a run.
- `scripts/check-trace-log.sh`: checks a log for trace lines.
- `scripts/trace-to-metrics.py`: turns trace lines into metrics.

## Build status

Built and tested on the host by `cargo test -p composition-trace`. A
`thumbv7em-none-eabihf` build is not part of CI. No hardware claim is made.
