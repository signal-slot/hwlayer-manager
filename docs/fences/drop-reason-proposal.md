# Proposal: distinguishable readiness drops and timeouts in events and traces

Citations refer to commit `2887490` (short hash; `git show 2887490:<path>`).

Status: design proposal, host-only. Nothing here is implemented. Tags:
**read from source (file:line)** and **inferred**. No hardware, vkms or M1-M3
claim is made; no number is measured. Sources read: `SoW.md` §7; <!-- claims-ok -->
`docs/sync-fences.md`; `docs/fences/event-model.md`;
`docs/trace-format.md`; `crates/composition-core/src/{trace,engine,presentation,readiness}.rs`;
`crates/composition-trace/src/{lib,format,parse}.rs` and tests;
`crates/composition-ffi/src/lib.rs`; `crates/composition-ffi/include/composition_engine.h`;
`crates/composition-fake/tests/readiness_trace.rs`. There is no
`docs/fences/trace-design.md` at this commit. The repository's header is at
`crates/composition-ffi/include/composition_engine.h`, not `include/`.

## 1. The gaps

The merged test `crates/composition-fake/tests/readiness_trace.rs:1-15` names
them. Each is checked against the source below.

| # | Gap | Evidence | Tag |
|---|---|---|---|
| G1 | The trace has no entry for a readiness change (pending, signalled, failed, timed out). `TraceEvent` has nine variants, none about readiness. | `trace.rs:37-103`. `readiness_signalled` records nothing: `engine.rs:269-280`. | read from source (trace.rs, engine.rs) |
| G2 | A readiness drop is traced as `DropReason::Replaced`, so it looks like a submission another frame replaced. `DropReason` has two values. | `trace.rs:24-31`. `fail_readiness` passes `DropReason::Replaced`, with the comment that a withdrawn submission "is reported as replaced": `engine.rs:310-312`. The `Released` events after it are then attributed to the dropped submission because `reason == Replaced`: `engine.rs:635`. | read from source (trace.rs, engine.rs) |
| G3 | A readiness timeout cannot be told from an explicit failure. The state differs (`Failed` / `TimedOut`, `readiness.rs:45-53`; `readiness_failed(token, timed_out)`, `presentation.rs:357-377`) but both take `fail_readiness` and the same `Dropped` event; the flag is not passed to the trace or the event. | `engine.rs:184-193` (timeout loop calls `fail_readiness(token, true)`), `engine.rs:295-314`; `presentation.rs:378-383` emits `DisplayEvent::Dropped { output, submission }` with no cause. | read from source |
| G4 | A refusal because a buffer is not ready shows only as the error value inside `Commit(Err(Present(BufferNotReady(b))))`. | `presentation.rs:479,484` (the refusal); `engine.rs:414` (`TraceEvent::Commit { result }`). The trace text writes it as `present.buffer_not_ready`: `docs/trace-format.md:244`. | read from source |
| G5 | The public event `DisplayEvent::Dropped` and the C event `CE_EVENT_DROPPED` carry no reason at all, so a client that polls events (not the trace) cannot tell any drop cause apart, including `Replaced` from `DeviceLost`. | `presentation.rs:74-80`; `lib.rs:1032-1036` (ffi) writes `kind = 1` with output and submission only; header `composition_engine.h:262-273` and `ce_event` at `:276-281`. | read from source (presentation.rs, ffi lib.rs, header) |

SoW §7 asks for separate submitted / latched / released events and no scanout
of an unready buffer. The second half is met today: a refused or withdrawn
buffer never reaches the backend commit (read from source:
`presentation.rs:479-484`). What is missing is only the observability above
(inferred from `docs/fences/event-model.md` and the gaps above).

## 2. Facts that decide compatibility

All **read from source** at `2887490`:

- `DropReason`, `TraceEvent`, `DisplayEvent`, `PresentError` and `ReadinessState`
  carry **no `#[non_exhaustive]`** (`trace.rs:25-26, 37-38`;
  `presentation.rs:65-66, 105-106`; `readiness.rs:44-45`). The only
  `#[non_exhaustive]` in the workspace's sources is on a type in
  `crates/composition-drm/src/lib.rs:100`. So every new variant of these enums is
  a breaking change for any caller that matches without a wildcard arm.
- Existing exhaustive matches without a wildcard that a new `DropReason` or
  `TraceEvent` variant would stop compiling:
  `crates/composition-trace/tests/variant_coverage.rs:12-34` (designed to, per
  its header, lines 1-4); `crates/composition-fake/tests/trace_counts.rs:188-202`
  (the `Ev` mirror, which names both reasons); `crates/composition-trace/src/format.rs:114-120`
  and `parse.rs:474-479` (in-tree, expected to change);
  `crates/composition-drm/examples/m2scene.rs:495-575` (a `TraceEvent` match
  without wildcard, so a new `TraceEvent` variant breaks it, not a new `DropReason`).
- A struct pattern that lists all fields of `TraceEvent::Dropped` without `..`
  breaks when a field is added: `format.rs:111-115`, `m2scene.rs` and others. Tests that
  write `{ submission, reason, .. }` do not (`readiness_trace.rs:56-58`).
- `readiness_trace.rs:50-62` maps with a `_ => Ev::Other` arm, so it survives a
  new `TraceEvent` variant but its assertions for `Dropped(.., Replaced)` at lines
  196, 243, 274 and 283 pin today's reason for withdrawn submissions.
- The `Trace` trait has two implementors in core, `NoTrace` and the blanket
  `&mut T` forwarder (`trace.rs:124, 136`), and one outside, `LineTrace`
  (`crates/composition-trace/src/sink.rs:80`). A new required method breaks
  every external implementor; a method with a default body does not, but the
  `&mut T` forwarder must forward it or the default silently swallows it.
- The trace format is version 1, strict: the parser accepts only
  `VERSION = 1` (`crates/composition-trace/src/lib.rs:41-43`), rejects unknown
  keys and unknown `reason=` words (`parse.rs:474-479`: `BadValue("reason")`),
  and unknown event names (`ErrorKind::UnknownEvent`, `parse.rs:68`). `docs/trace-format.md:134-143`
  says a parser must reject an unknown version and that "removing or re-meaning
  a field bumps the version"; a new field "needs a parser change (or a version
  bump)". Golden tests pin `v=1` text
  (`crates/composition-trace/tests/golden_lines.rs:73,82,95`).
- The C event is `{ submission, output, buffer, kind }` and the library checks
  `size_of::<ce_event>()` against the header's value (`lib.rs:773-782`), so a new
  field in `ce_event` is an ABI break. New `kind` values are additive in the
  struct (`lib.rs:1026-1045`, header `:262-273`; the existing `CE_EVENT_LATCH_TIMEOUT = 5`
  was added that way).

## 3. Designs

### Design A: new `DropReason` variants

Add `DropReason::ReadinessFailed` and `DropReason::ReadinessTimeout`.
`fail_readiness` passes one or the other instead of `Replaced`
(`engine.rs:312`). `trace_events` keeps attributing `Released` to the dropped
submission for these reasons too (today `engine.rs:635` tests
`reason == Replaced`; it would test the three-way set).
Fixes G2 and G3 in the trace. G1 and G4 stay open. G5 stays open.

- `#[non_exhaustive]`: no today. Adding variants is breaking; **recommended
  extra step: add `#[non_exhaustive]` in the same change**, a one-time break
  that makes later additions safe.
- Existing callers: break at compile time wherever `DropReason` is matched
  without a wildcard: `variant_coverage.rs:28-33` and `:34`, `trace_counts.rs:195-196`,
  `format.rs`, `parse.rs`. Callers that do not use fences still compile only if
  they never match on it; those two test files do, so they must be edited, which
  plan criterion c2 forbids ("no edits to their tests"). Their behaviour does not
  change: without readiness tokens the engine never emits the new values
  (inferred from `engine.rs:299-314`, the only place that would).
- C ABI and header: unchanged, because `DisplayEvent::Dropped` carries no reason
  and the ffi does not export `DropReason` (no match in `lib.rs`).
- Trace format: `reason=readiness_failed` and `reason=readiness_timeout` are new
  words; the v1 parser rejects them. Logs from callers without fences contain
  none, so they still parse (inferred). Whether to bump the version: the rule
  at `docs/trace-format.md:140-143` makes new fields a change but says only
  removal or re-meaning bumps. Keeping `v=1` means a new log is refused by an
  old tool with `BadValue("reason")` instead of `UnknownVersion`. **Decision for
  the owner.**

### Design B: a readiness record in the trace, `DropReason` untouched

Add a `TraceEvent::Readiness { buffer, token, state }` (state: `Pending`,
`Signalled`, `Failed`, `TimedOut`, `Refused`) traced by `give_readiness` /
`finish_write_pending`, `readiness_signalled`, `fail_readiness` and the
`BufferNotReady` refusal. The `Dropped` entry still says `Replaced`; a reader
tells the cause by the `Readiness` record just before it.
Fixes G1, G3 and G4; G2 only by correlation (the reason word stays misleading).
G5 stays open.

- `#[non_exhaustive]`: no. A new `TraceEvent` variant is breaking for
  `variant_coverage.rs:12-23` (no wildcard), `m2scene.rs:495-575`, and
  `trace_counts.rs:188-202` if it matches `Ev` built from a no-wildcard
  `TraceEvent` match (inferred; check at implementation).
- Existing callers: the same compile break as A for `TraceEvent` matches, and
  every `Trace` sink that stores entries sees extra entries *only when readiness
  tokens are used*. A test that counts all entries for a no-token run sees none
  (inferred: no emission without a token).
- C ABI and header: unchanged unless the C event stream is meant to carry
  readiness changes, which this design does not do.
- Trace format: new `ev=readiness` line, new keys (`tok=`, `state=`), so the
  parser and `docs/trace-format.md` change. Old parsers refuse it
  (`UnknownEvent`). Same bump question as A.

### Design C: a cause on the drop, in the event and in the trace

Add a `DropCause` (`Superseded`, `ReadinessFailed`, `ReadinessTimeout`,
`DeviceLost`) to `DisplayEvent::Dropped` and to `TraceEvent::Dropped`, and a
`reason` field to `ce_event` or new C event kinds.
Fixes G2, G3 and G5. G1 and G4 stay open.

- `#[non_exhaustive]`: no. Adding a field to `DisplayEvent::Dropped { output, submission }`
  breaks every pattern that lists both fields without `..`: in-tree this is
  most of the ~45 test files that name `DisplayEvent` (found by grep
  `DisplayEvent::` in `crates`; many match `Dropped { .. }`, not counted
  individually) and the ffi (`lib.rs:1032`).
- Existing callers: the widest break of the three, for callers that do not use
  fences too, since every `Dropped` pattern and every constructor in tests
  changes. Fails c2.
- C ABI and header: a new `ce_event` field changes `size_of::<ce_event>()`
  (`lib.rs:773-782`), an ABI break needing a header version bump; new kinds
  (`CE_EVENT_DROPPED_READINESS_FAILED` and a timeout kind) would be additive
  but a C `switch` without `default` on `kind` that does not use fences never
  receives them (inferred).
- Trace format: a new `reason=` set or a `cause=` key; parser and doc change.

### Design D: an additive observer method with a default body (c2-safe)

Leave `DropReason`, `TraceEvent` and `DisplayEvent` as they are. Add to the
`Trace` trait a second method with a default empty body, and a new small enum
`ReadinessTrace` (new module `crates/composition-core/src/readiness_trace.rs`):

    fn record_readiness(&mut self, at: u64, event: ReadinessTrace) {}

with `ReadinessTrace::{Pending, Signalled, Failed, TimedOut, Refused}` each
carrying the buffer and token, plus `Withdrawn { submission, cause }` emitted
immediately before the existing `Dropped(.., Replaced)` entry, with `cause`
`Failed` or `TimedOut`. The `&mut T` forwarder forwards it. `LineTrace`
implements it to write `ev=readiness` lines.
Fixes G1, G3 and G4 completely and G2 by an explicit record (the `Dropped`
reason word stays `replaced`, documented as "withdrawn or replaced"). G5 stays
open for the poll API and C.

- `#[non_exhaustive]`: not needed, no existing enum changes. The new enum is
  declared `#[non_exhaustive]` from the start.
- Existing callers: none break. A `Trace` implementor outside the tree
  compiles unchanged (default body), a match on `TraceEvent`, `DropReason` or
  `DisplayEvent` is unchanged, and no existing test needs an edit. This is the
  only design that satisfies c2 literally. Callers without tokens never call
  the new method (inferred from the call sites listed in section 5).
  `NoTrace::enabled() == false` keeps the cost at zero.
- C ABI and header: unchanged. A later, separate item may add C event kinds
  (additive).
- Trace format: new `ev=readiness` lines only in logs of runs that used tokens,
  so logs without them are byte-identical to today (inferred). The parser and
  `docs/trace-format.md` gain the new event. Version: keep `v=1` and let old
  parsers refuse those lines with `UnknownEvent`, or bump to 2 and re-pin the
  golden tests (`golden_lines.rs:73,82,95`), which edits tests that do not use
  fences and so fails c2. **Decision for the owner;** inferred preference: keep `v=1`.
- Cost: the misleading `reason=replaced` stays for readers that ignore the new
  record. A reader must correlate the preceding `Withdrawn`.

## 4. Comparison

| | G1 | G2 | G3 | G4 | G5 | Existing code or tests edited | C header | Trace |
|---|---|---|---|---|---|---|---|---|
| A | no | yes | yes | no | no | yes (exhaustive `DropReason` matches) | no | new `reason=` words |
| B | yes | by correlation | yes | yes | no | yes (exhaustive `TraceEvent` matches) | no | new `ev=` |
| C | no | yes | yes | no | yes | yes, widest | yes (size or kinds) | new `reason=`/`cause=` |
| D | yes | by record | yes | yes | no | none | no | new `ev=` (v=1 kept) |

Tag: inferred from sections 2 and 3.

## 5. Recommendation

Recommend **Design D** as the first implementation item, because it is the only
one that leaves callers that do not use fences, and their tests, unchanged, which
c2 requires, while it closes G1, G3 and G4 and gives G2 an explicit record. Keep
Design A as a deliberate later step: when the owner accepts one breaking change
(`#[non_exhaustive]` plus the two variants, edits to `variant_coverage.rs` and
`trace_counts.rs`), it gives the clean `reason=readiness_timeout` word.
G5 (reasons in the poll API and in C) needs Design C's kinds and is a separate
decision; it is not required by SoW §7's "separate submitted / latched /
released events", which the existing events already give (inferred).

Files a Design D item would touch (inferred; the engine and trace files are
also edited by the items named in the plan, so order it after them):

- `crates/composition-core/src/trace.rs`: the default `record_readiness`
  method, forwarder in the `&mut T` impl (`:136`), and the doc paragraph.
- `crates/composition-core/src/readiness_trace.rs` (new) and
  `crates/composition-core/src/lib.rs` (`pub use`, near `:51`).
- `crates/composition-core/src/engine.rs`: call sites in `fail_readiness`
  (`:299-314`, pass `timed_out`, emit `Withdrawn` per dropped submission before
  `trace_events`), `readiness_signalled` (`:269-280`), `finish_write_pending`
  (near `:234-247`), and the `BufferNotReady` refusal path (the submit at `:414`
  and the checks near `:357, :453-460`). The timeout/latch race held by the plan's
  `readiness-latch-race` item touches the same function.
- `crates/composition-trace/src/{format,parse,sink}.rs` and `src/lib.rs`
  (`Event::Readiness`, `ev=readiness` line, keys `buf=`, `tok=`, `state=`,
  `sub=`, `cause=`); `crates/composition-trace/README.md`.
- `docs/trace-format.md` (new event, version decision), `docs/sync-fences.md`
  status, `docs/fences/event-model.md`.
- Tests, all new files: `crates/composition-fake/tests/readiness_trace.rs` is
  merged and pins today's gap; the item adds a new file beside it instead of
  editing it, plus `crates/composition-trace/tests/readiness_round_trip.rs`.
  Note `readiness_trace.rs:196,243,274,283` keep passing under D because
  `Dropped(.., Replaced)` is unchanged.
- Not touched: `crates/composition-ffi/**` and the header
  (`crates/composition-ffi/include/composition_engine.h`), unless the owner takes
  G5 separately.

Evidence class for everything above: host (source reading and the merged fake
backend test). Nothing is claimed for vkms, hardware or M1-M3.
