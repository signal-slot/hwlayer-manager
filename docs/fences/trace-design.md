# Readiness and fence waits in composition-trace

Design note for [sync-fences §3](../sync-fences.md). Sources: this repository
only (`crates/composition-trace/src`, `crates/composition-core/src`,
`docs/trace-format.md`, `docs/sync-fences.md`, the
[test matrix](test-matrix.md)). No timing, hardware or M1 to M3 claim is made.
Every statement is tagged *read from source* (this repository) or *inferred*.

## 1. What the trace records today

- The core defines the entries as `TraceEvent` in
  `crates/composition-core/src/trace.rs`: `Check`, `Validate`, `Commit`,
  `Latched`, `Released`, `Dropped`, `LatchTimeout`, `DeviceLost`,
  `CapabilitiesChanged`. Read from source.
- Submit: `Commit { output, result: Result<SubmissionId, Error> }`, traced
  when `Engine::commit` returns (`engine.rs:412-418`). An `Ok` is the only
  "submitted" signal; there is no separate submitted entry. Read from source.
- Refusal: the `Err` in `Commit.result` or `Validate.result`. Written at
  `crates/composition-trace/src/format.rs:211-225`, parsed at
  `parse.rs:506-560`. Read from source.
- Drop: `Dropped { output, submission, reason }`. `DropReason` has only
  `Replaced` and `DeviceLost` (`trace.rs`; codes `replaced` and `device_lost`
  at `format.rs:115-118` and `parse.rs:472-473`). Read from source.
- Latch: `Latched { output, submission }` (`format.rs:101`); the only entry
  that may carry a duration (`format.rs:40-47`). Read from source.
- Release: `Released { buffer, submission: Option<SubmissionId> }`
  (`format.rs:104`); `None` on device loss. Read from source.
- Overdue latch: `LatchTimeout { output, submission }` (`format.rs:122`); the
  submission stays pending. Read from source.
- The parser mirrors these as an owned `Event` enum (`parse.rs:107-167`)
  inside `Record` (`parse.rs:88`). The format version is `VERSION = 1`
  (`lib.rs:43`); a line of another version is refused for its version alone
  (`parse.rs:321-334`). Read from source.
- Lifecycle entries are traced when the engine records them, not when the
  client polls them (module docs of `trace.rs`). Read from source.

## 2. Readiness in the trace

| Case | Recorded today? | Where |
|---|---|---|
| Pending readiness refuses a frame | Yes, as the error code `present.buffer_not_ready buf=` inside the `Commit` entry | `commit_untraced` calls `check_submit_with` (`engine.rs:457`); refusal at `presentation.rs:479-484`; code at `format.rs:224`, `parse.rs:555`. Read from source |
| Token attached (`finish_write_pending`) | No entry | `TraceEvent` has no readiness variant (`trace.rs`). Read from source |
| Signalled readiness | No entry. `readiness_signalled` (`engine.rs:269`) changes state only; a later accepted `Commit` is the visible effect | Read from source; effect inferred |
| Failed readiness | The call leaves no entry. A submission a waiting backend held is withdrawn as `Dropped` with `reason=replaced` | `engine.rs:299-313` ("reported as replaced"). Read from source |
| Timeout | Same path as failure (`fail_readiness(token, true)`, `engine.rs:189`); the `TimedOut` state cannot be told from `Failed` or from a real replacement | Read from source; consequence inferred |
| Backend told to wait or to forget (`set_readiness`, `clear_readiness`) | No entry | Read from source |

Gaps:

- G1: attach, signal, fail and timeout of a token have no entry of their own.
  No readiness name appears in `crates/composition-trace/src` or `trace.rs`.
  Read from source.
- G2: a drop caused by failure or timeout is reported as `replaced`, so it
  looks like a newer submission replacing it. Read from source.
- G3: `BufferNotReady(buffer)` carries a buffer id only; it does not say
  whether the buffer is pending, failed or timed out, and the token is not in
  the line. Read from source (`ReadinessState` has three states,
  `readiness.rs:45-52`).
- G4: the SoW §7 "submitted" and "released" map to `Commit` `Ok` and
  `Released`, but a `Released` does not say whether a latch, a replacement or
  a readiness drop ended the submission. Inferred.

## 3. Proposed additions (names and meaning only)

All inferred; none is decided.

- `DropReason::ReadinessFailed`: withdrawn because the client reported the
  token failed.
- `DropReason::ReadinessTimedOut`: withdrawn because the readiness timeout
  expired. Codes would follow the existing style (`readiness_failed`,
  `readiness_timed_out`).
- A readiness entry with a `what` field: `pending` (token attached),
  `signalled`, `failed`, `timed_out`. Fields: `token` (a plain number, never
  an fd, since the core stores no fd) and `count` of buffers affected. Meaning:
  a readiness wait can be told apart from submit, latch and release in one
  trace.
- Optionally a state on `BufferNotReady` (`pending`, `failed`, `timed_out`)
  so a refused commit says which state refused it.
- `Commit` `Ok` stays "submitted", `Latched` stays "latched", `Released` stays
  "released"; the new entries add the wait and do not rename these.

Compatibility concern (inferred): the parser refuses unknown event names
(`ErrorKind::UnknownEvent`, `parse.rs:25`) and unknown keys (`UnknownKey`,
`parse.rs:27`), and drop codes are matched exactly (`parse.rs:472-473`), so a
version 1 parser rejects any new event, key or drop code. Options: bump
`VERSION` and keep parsing 1, or emit the new entries only when a token was
used, so traces of callers without fences stay byte-identical. Adding a
`TraceEvent` variant breaks callers that match it exhaustively.
`docs/trace-format.md` would change with it.

## 4. Tests

| Test | Status | Covers |
|---|---|---|
| `crates/composition-trace/tests/round_trip.rs` | exists; read from source | Round trip of events, including `present.buffer_not_ready` (line 118) |
| `crates/composition-trace/tests/parse_fuzz.rs`, `variant_coverage.rs`, `malformed.rs` | exist; read from source for the names only | Parser robustness and variant coverage; whether they go beyond the `BufferNotReady` error code (`parse_fuzz.rs:146`) was not checked |
| `crates/composition-fake/tests/readiness.rs` | exists; read from source | Pending refuses submit (line 111), signalled allows it (line 130); no trace assertion was seen |
| `crates/composition-trace/tests/readiness_round_trip.rs` | in flight (item trace-readiness-roundtrip), absent on this tip; inferred | Planned: readiness refusals and drops round trip through the format |
| `crates/composition-fake/tests/readiness_trace.rs` | in flight (item fake-readiness-trace), absent on this tip; inferred | Planned: what the trace records for pending, signalled and failed readiness |
| Tests for G1 to G4 and the entries of section 3 | missing, planned; inferred | Meaningful only once an entry is decided |

## Open questions

- Is a readiness entry wanted, or is a distinct drop reason enough?
- Does a signal that arrives late (no effect, per `readiness.rs` docs) get an entry?
- Does the trace format version change, or may entries be added within 1?
