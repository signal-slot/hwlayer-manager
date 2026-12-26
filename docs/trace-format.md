# Trace line format for engine events (X-03)

**Status: implemented, format version 1 (2026-11-28). Nothing in this file
is measured.** Claims in this status are **read from source**.

- Formatter and strict parser: the crate
  [`composition-trace`](../crates/composition-trace/src/lib.rs) (`no_std`,
  no `unsafe`, depending only on `composition-core`), with round-trip,
  malformed-line and fuzz-style tests in
  [`crates/composition-trace/tests`](../crates/composition-trace/tests).
  The formatter is `src/format.rs`, the strict parser `src/parse.rs` and
  the `LineTrace` sink `src/sink.rs`.
- Producer: [`tools/drm-harness`](../tools/drm-harness/src/main.rs) writes
  the lines to a file when run with `--trace FILE`, and none without the
  flag, and `drm-harness trace-check FILE` parses and counts them. No
  hardware claim is made here. The Zephyr applications do not attach the
  sink.
- Consumer: [`scripts/board-scenarios.sh`](../scripts/board-scenarios.sh)
  runs the harness's `trace-check` (the strict parser) on the trace and
  checks the commit/latched/released/dropped counts.
- Not filled by the harness: harness logs never contain `tev` or `dur`,
  because `LineTrace` cannot fill them (`crates/composition-trace/src/sink.rs`
  lines 23 and 86-87: the core's entries carry neither). Filling them needs
  a `composition-core` change, which is out of scope here (**read from
  source**).
- `drm-harness trace-check` (`tools/drm-harness/src/trace.rs`, `count_bytes`)
  checks, **read from source**: every line starting with `CETRACE` parses
  strictly (a bare `CETRACE` is skipped); the first trace line is `hdr`, and
  there is exactly one `hdr`, so a log of several runs is rejected at the
  second `hdr`; the `hdr` has `seq=0` and every later `seq` is the previous
  plus one; at least one trace line exists. Other lines are ignored and
  non-UTF-8 bytes on them are tolerated (read lossily). It does not check the
  per-output equation of section 7; the code has no such check. Requiring
  `seq=0` and rejecting multi-run logs are **decided** here; the owner may
  revisit both. The parser itself still does not check continuity (D10).

Format decisions the implementation made, each **read from source**; the
owner may revisit every one (the full list is D1-D12 in section 10):

- Field order: `v=` and `ev=` come first, then the fields in the order of
  section 6, and the parser checks the version before anything else (D9).
  The owner may revisit this.
- Numbers: one spelling, decimal with no `+` and no leading zero, `-` only
  on signed fields; `reasons=` is lower-case `0x` hex; each field is
  range-checked against its core type (D3). The owner may revisit this.
- Unknown keys: refused, replacing the proposal's rule of ignoring them
  (D2). The owner may revisit this.
- Unknown keys inside a known version are rejected (`ErrorKind::UnknownKey`
  in `src/parse.rs`), not ignored. The owner may revisit this.
- Non-trace lines: a line not starting with `CETRACE` is foreign and is
  skipped, so a console time stamp in front makes it foreign (D1). The
  owner may revisit this.
- Strictness: duplicate keys, missing fields, trailing spaces and
  undefined `reasons=` bits are errors (D2, D6). The owner may revisit
  this.

Decisions D1-D12 of section 10, by number and title only (each one the
owner may revisit): D1 foreign-line rule, D2 strict parser, D3 number
spelling and ranges, D4 empty assignment list, D5 error extras, D6
undefined `reasons=` bits, D7 header values and quoting, D8 where `tev=`
and `dur=` are allowed, D9 field order and version check, D10 `LineTrace`
sequence numbers and write failures, D11 the harness `build=` value, D12 `at` order per engine, not per file.

The example lines in
section 6 are invented to show the grammar; their numbers are not results
from any device. The crate's tests parse every one of them and format it
back to the same text. First written 2026-11-28 as a proposal; status
changed the same day.

Tags used below: **read from source** (code or docs read in this
repository, cited as `file:line` at the commit this was written on),
**proposed** (a decision this document asks for and the crate does not
settle), **decided** (a choice the crate implements, section 10),
**inferred**. There is no **observed** statement here.

## 1. Why

`docs/open-issues.md` X-03 notes that the core has structured traces but no
fixed text format a board-log parser can rely on, on the Linux harness or on
a Zephyr application. `docs/m2-comparison-plan.md` §4.2 and §3 want the same
event vocabulary (`validate`, `commit`, `latched`, `released`, `dropped`) on
both sides, with timestamps that are raw cycle counts converted on the host
so the M7 does no formatting in the measured path, and a trace checker
shared by Linux and Zephyr (its §10). SoW §10 asks for "structured traces
for `validate`, `commit`, `latched`, `released`, dropped frames, and
resource assignments".

## 2. What the core has now (read from source)

`crates/composition-core/src/trace.rs`:

- `Trace` trait, `trace.rs:106`: `enabled(&self) -> bool` (`:111`) and
  `record(&mut self, at: u64, event: TraceEvent<'_>)` (`:117`).
  `at` is "the time last given to `Engine::advance_time`, 0 before the first
  call" (`:115-116`). `advance_time(now)` takes "ticks of the client's
  choice (milliseconds, vsync counts, ...)", non-decreasing
  (`engine.rs:168-173`). The engine has no clock of its own.
- `NoTrace`, `trace.rs:122`: `enabled()` is false, `record` does nothing.
  `impl Trace for &mut T` at `trace.rs:136`.
- Ordering rule (`trace.rs:13-17`): lifecycle events are traced when the
  engine records them, not when the client polls them; an operation's own
  entry (`Validate`, `Commit`) is traced when it returns, after the entries
  of what happened during it.
- The slices in an event borrow from the engine and live only for the
  `record` call (`trace.rs:35-36`), so a sink must copy or format at once.

### 2.1 `TraceEvent<'a>` (`trace.rs:37-103`), every variant

| Variant | Line | Fields (type) |
| --- | --- | --- |
| `Check` | 41 | `output: OutputId`; `assignments: &[Assignment]`; `result: Result<(), BackendError>` (one entry per candidate the planner tried; `Rejected` makes the planner try the next, any other error ends the search) |
| `Validate` | 51 | `output: OutputId`; `layers: usize`; `result: Result<&[Assignment], Error>` |
| `Commit` | 60 | `output: OutputId`; `result: Result<SubmissionId, Error>` |
| `Latched` | 67 | `output: OutputId`; `submission: SubmissionId` |
| `Released` | 74 | `buffer: BufferId`; `submission: Option<SubmissionId>` (`None` when the device was lost: every buffer is released at once) |
| `Dropped` | 83 | `output: OutputId`; `submission: SubmissionId`; `reason: DropReason` |
| `LatchTimeout` | 93 | `output: OutputId`; `submission: SubmissionId` (the submission stays pending) |
| `DeviceLost` | 100 | none |
| `CapabilitiesChanged` | 102 | none |

Nine variants. `DropReason` (`trace.rs:26`): `Replaced` (`:28`),
`DeviceLost` (`:30`).

### 2.2 Types the fields carry

| Type | Where | Shape |
| --- | --- | --- |
| `OutputId(u32)` | `types.rs:5` | backend-defined output |
| `PlaneId(u32)` | `types.rs:9` | backend-defined plane id |
| `BufferId(u32)` | `types.rs:16` | |
| `SubmissionId(u64)` | `types.rs:20` | increases monotonically |
| `Rect` | `types.rs:40` | `x: i32, y: i32, width: u32, height: u32` |
| `Assignment` | `planner.rs:212` | `layer: usize`, `plane: PlaneId`, `plane_index: usize`, `zpos: i32`, `source: Rect`, `destination: Rect` |
| `BackendError` | `backend.rs:17` | `Rejected`, `Busy`, `UnknownBuffer(BufferId)`, `DeviceLost`, `Platform(i32)` |
| `Error` | `engine.rs:17` | `Plan(PlanError)`, `Present(PresentError)`, `Backend(BackendError)`, `StalePlan`, `PlanMismatch` |
| `PlanError` | `planner.rs:131` | `UnknownOutput(OutputId)`, `TooManyLayers{count}`, `UnknownBuffer{layer,buffer}`, `InvalidSource{layer}`, `InvalidDestination{layer}`, `CannotClip{layer}`, `NoPlane{layer,reasons: RejectReasons}`, `BackendRejected{candidates: u32}`, `LimitExceeded`, `Aborted` |
| `PresentError` | `presentation.rs:83` | `UnknownBuffer(b)`, `DuplicateBuffer(b)`, `BufferTableFull`, `BufferInUse(b)`, `BufferNotReady(b)`, `BufferNotWritable(b)`, `Busy(output)`, `TooManyOutputs`, `TooManyBuffers`, `EventQueueFull`, `UnexpectedLatch{output,submission}` |
| `RejectReasons(u32)` | `planner.rs:34` | bit set of why planes refused a layer |

### 2.3 What the core trace does not carry (read from source)

- No per-event time other than `at`, which only changes when the client
  calls `advance_time`. It cannot give a latch time: the interrupt or the
  page-flip event time is not in `TraceEvent`.
- No duration for `Validate` or `Commit`; the entry is made when the call
  returns.
- No "buffer became ready" or "submit started" entry.
- Resource assignments are carried only by `Check` and by a successful
  `Validate`; `Commit` carries just the submission id.

The proposal therefore puts two time fields on every line (section 4).

## 3. Line format (version 1, implemented)

One event is one line of ASCII text, ending in `\n` (or `\r\n`), with no
other line break inside it. The parser takes one line at a time and also
accepts a line with no line end at all. Everything in this section is
**read from source** (`crates/composition-trace/src/parse.rs`,
`format.rs`, `lib.rs`) and is pinned by the tests in
`crates/composition-trace/tests`.

Lines that are not trace lines are ignored by the parser, so the format can
share a console with other output. Which lines those are (**decided**, D1):

- A line whose first bytes are not `CETRACE` is not a trace line. A console
  time stamp, a space, a NUL, a no-break space or a lone `\r` in front of
  `CETRACE` make the line one that is not a trace line (`parse_line`
  returns `Ok(None)`), not a parse error.
- A line that starts with `CETRACE` followed by anything other than the
  exact separator, one space (`0x20`), is also a line that is not a trace
  line, not a parse error: `CETRACE` followed by a tab, a NUL, a no-break
  space, a vertical tab, or a letter such as `CETRACEx`. A second space
  (`CETRACE` and two spaces) is not foreign: it is a syntax error.
- A line that is exactly `CETRACE` and nothing else (apart from its line
  end) is a trace line without a version: the error `MissingField("v")`.
- A line that starts with `CETRACE` and holds a `\r` or `\n` other than its
  one final line end is a syntax error, and this is checked before the
  separator, so `CETRACE`, a tab and a stray `\r` is an error, not a line
  that is not a trace line.

Every other line that starts with `CETRACE` and a space is a trace line,
and the parser accepts it only if it follows 3.1-3.7 exactly.

### 3.1 Version and prefix

Every trace line starts with the token `CETRACE`, one space and `v=<n>`.
This format is `v=1`. The parser checks the version before any other
field, so a line of another version is refused for its version alone
(`UnknownVersion(n)`), even if the rest of it is malformed. `v=` must be
the first field and `ev=` the second; if either is absent, quoted or in
another place, the parser reports the field missing (`MissingField`) only when the first field is a known key. An unknown first key is `UnknownKey` (`parse.rs:614`), and a malformed first field is `Syntax` or `BadValue` (**read from source**).

The proposal said a parser must ignore unknown `key=value` fields in a
known version. The implemented parser does not (**decided**, D2): it is
strict and rejects every unknown key, and every key that sections 3.3-3.7
do not allow on that line, so a new field needs a parser change (or a
version bump) before a producer may write it. Removing or re-meaning a
field bumps the version. The two refusals are distinct errors: a key that
is in no line of the format at all is `UnknownKey`, a key the format
defines but not on this kind of line (or not with this `result=`) is
`UnexpectedKey`. A key given twice is `DuplicateKey`.

### 3.2 Grammar (EBNF)

```
line      = "CETRACE" SP "v=" uint SP "ev=" name { SP field } [ CR LF | LF ] ;
name      = "hdr" | "check" | "validate" | "commit" | "compose" | "fill"
          | "latched" | "released"
          | "dropped" | "latch_timeout" | "device_lost" | "caps_changed" ;
field     = key "=" value ;
key       = lower { lower | digit | "_" } ;
value     = word | quoted ;
word      = 1*( ALPHA | digit | "-" | "_" | "." | ":" | "/" | "," | ";" ) ;
quoted    = DQUOTE *( %x20-21 | %x23-7E ) DQUOTE ;   (* build and board only *)
uint      = "0" | ( "1"-"9" { digit } ) ;
SP        = %x20 ;
ALPHA     = %x41-5A | %x61-7A ;
```

`[ CR LF | LF ]` is `\r\n`, `\n` or nothing, never a `\r` alone. A `word`
may contain `;` and `,` so the `assign=` list (3.6) is one value. Every
field follows exactly one space: two spaces in a row, a trailing space, a
tab or any other white space in place of the space is refused (a syntax
error, or trailing garbage after the last field). A `key` is followed by
`=` at once; a field without `=`, with an empty key or with an empty value
is a syntax error. Apart from the `quoted` form, a split on SP, then on
the first `=`, is a complete parser.

The `quoted` form is used only by `build` and `board`, and those two keys
must use it; a bare value for them, or a quoted value for any other key,
is refused (`BadValue`). A quoted value holds printable ASCII
(`0x20`-`0x7E`) except `"`, with no escape, so it can hold spaces and may
be empty; it ends at the next `"`, which must be followed by a space or
the end of the line (`TrailingGarbage` otherwise); a control character, a
NUL, a tab or a non-ASCII byte inside it is a `BadValue`.

`v=` and `ev=` are always the first two fields, as the grammar says; the
parser enforces it. The fields after them may come in any order, as the
parser reads them by key (the formatter writes them in the order of 3.4,
so a plain text tool can cut columns); a key twice is an error.

Numbers (**decided**, D3) have one spelling: decimal digits, no `+`, no
leading zero (`0` alone is fine), no `0x`, and no `-` except on the signed
fields below, never `-0`. A value past the range of its type is refused
(`BadNumber`), never wrapped. The one exception to decimal is `reasons=`
(3.7).

### 3.3 Fields and their types

These are all 35 keys of version 1. A line may carry only the keys 3.4
allows for its `ev=`.

| Key | Type (range) | Meaning |
| --- | --- | --- |
| `v` | u32 | The format version, `1`. |
| `ev` | name | The event type (3.4). |
| `seq` | u64 | Per-run line counter starting at 0, in the order the sink received the events. A gap means lines were lost (ring overflow, console loss) and the checker reports it. The parser does not check continuity. |
| `t` | u64 | Raw timestamp taken by the sink inside `Trace::record` (section 5). Unit and clock are given by the `hdr` line. |
| `at` | u64 | The `at` argument of `record`: the engine time last given to `advance_time`. Same clock as `t` if the client passes the platform stamp to `advance_time`; the `hdr` line says so (`at_unit`). |
| `tev` | u64, optional | Time of the underlying hardware event, when the platform knows it, in the same unit as `t`: the DRM page-flip event timestamp for `latched` on Linux, the cycle counter read in the DPU interrupt handler on Zephyr. Absent when unknown. Only `latched` may carry it. A tool must prefer `tev` over `t` for `latched`. |
| `dur` | u64, optional | Ticks spent in the operation. Only `validate` and `commit` may carry it. The core does not provide it (section 2.3); the platform wrapper that calls the engine measures it with the same clock. Absent when not measured. |
| `out` | u32 | `OutputId` |
| `sub` | u64 | `SubmissionId`; on `released` only, `-` where the core has `None` (device loss) |
| `buf` | u32 | `BufferId` |
| `n` | usize | Number of `assign=` items; must equal it (`CountMismatch`). |
| `assign` | list (3.6) | Resource assignments, or `-` for none. At most 16 items (`MAX_LAYERS`; more is `TooManyAssignments`). |
| `layers` | usize | Number of layers in the frame (`validate`). |
| `result` | word | `ok` or a code (3.7). |
| `reason` | word | `replaced` or `device_lost` (`dropped`, 3.4). |
| `layer` | usize | Layer index, in the `plan.*` codes that name one (3.7). |
| `reasons` | `0x` hex | `RejectReasons` bit set of `plan.no_plane` (3.7). |
| `count` | usize | Layer count of `plan.too_many_layers`. |
| `candidates` | u32 | Candidate count of `plan.backend_rejected`. |
| `errno` | i32 | Platform error number of `platform` (3.7). The only signed key outside `assign=`. |
| `err_out` | u32 | Output named by an error code (3.7). |
| `err_sub` | u64 | Submission named by `present.unexpected_latch`. |
| `dst` | usize | Destination layer index *D* of a `compose` (3.4). |
| `blended` | layer list | `compose` only: the layers blended into *D*, as ascending decimal indices joined by `;` (`1;4`), or `-` for none. Each index is below 16 (`MAX_LAYERS`); an unsorted list, a repeat or an index at or above 16 is `BadValue`. |
| `pixels` | u64 | Pixels the blend wrote (`compose`, and `fill` with `result=ok`). |
| `spare` | u32 | `BufferId` of the spare a `fill` writes. |
| `bg` | u32 | `BufferId` of the background a `fill` copies. |
| `blend_dur` | u64, optional | Time the blend took, in the unit of the time given to `Engine::advance_time` (the unit of `at`); absent when the client set no clock, and on a `fill` when the blender was not called. Only `compose` and `fill` may carry it. |
| `src`, `clock`, `freq_hz`, `t0`, `at_unit`, `build`, `board` | | `hdr` only, see 3.5. |

`usize` is the target's pointer width. `u32` ranges to 4294967295 and
`u64` to 18446744073709551615.

### 3.4 Events

Event names are exactly the twelve of the grammar, lower case; any other name
is `UnknownEvent`, and it is refused before the line's other fields are
read. Every event except `hdr` carries `seq`, `t` and `at`. Fields after
`ev=NAME seq= t= at=`:

| `ev=` | From | Further fields |
| --- | --- | --- |
| `hdr` | not a `TraceEvent`; written once at start by the platform | see 3.5; carries `seq`, but not `t`, `at`, `tev` or `dur` (the parser refuses them) |
| `check` | `Check` | `out`, `n`, `assign=` (3.6), `result=ok` or `result=<code>` with a code of `BackendError` (3.7); no `dur` |
| `validate` | `Validate` | `out`, `layers`, then `n` and `assign=` followed by `result=ok`, or `result=<code>` and the code's extra fields (no `n` or `assign` then); optional `dur` |
| `commit` | `Commit` | `out`, then `result=ok` with `sub=<id>`, or `result=<code>` and extras (no `sub` then); optional `dur` |
| `compose` | `Compose` | `out`, `sub`, `dst`, `blended`, `pixels`; optional `blend_dur`. One per commit that pre-composed (`docs/precomposition-design.md` section 7); `sub` is the submission the composed frame was accepted as. No `dur` or `tev` (the blend time is `blend_dur`). Example: `CETRACE v=1 ev=compose seq=4 t=1000300000 at=1000200000 out=0 sub=1 dst=2 blended=0;3 pixels=2304000 blend_dur=41000` |
| `fill` | `Fill` | `spare`, `bg`, then `result=ok` with `pixels=<n>`, or `result=<code>` and the code's extra fields (3.7; no `pixels` then); optional `blend_dur`. One per `Engine::fill_buffer` call, traced when it returns, refusals included (`docs/precomposition-q10-stopped-producer.md` section 5): a refusal carries no `blend_dur`, a blender failure (`result=blend.platform`) carries it when the client set a clock. No `dur` or `tev`. Example: `CETRACE v=1 ev=fill seq=3 t=1000250000 at=1000200000 spare=3 bg=5 result=ok pixels=2304000 blend_dur=38000` |
| `latched` | `Latched` | `out`, `sub`; optional `tev` |
| `released` | `Released` | `buf`, `sub` (`-` for device loss) |
| `dropped` | `Dropped` | `out`, `sub`, `reason=replaced` or `reason=device_lost`; no other reason is accepted (`BadValue`) |
| `latch_timeout` | `LatchTimeout` | `out`, `sub` |
| `device_lost` | `DeviceLost` | none |
| `caps_changed` | `CapabilitiesChanged` | none |

A missing required field is `MissingField` naming it; a field from another
row (for example `out` on `device_lost`, or `tev` on `commit`) is
`UnexpectedKey`.

### 3.5 The `hdr` line

Written once per run, before the first event, by the platform code (not by
the core). It carries what the host needs to convert and to attribute the
log. Besides `v`, `ev` and `seq` it carries exactly these keys, all
required:

| Key | Meaning |
| --- | --- |
| `src` | `linux` or `zephyr`; nothing else |
| `clock` | `monotonic_ns` (Linux), `cyc32` (Zephyr `k_cycle_get_32`), `cyc64` (a 64-bit cycle counter if the application has one), `uptime_ticks` (Zephyr `k_uptime_ticks`); nothing else |
| `freq_hz` | u64, not 0 (`BadValue`): ticks per second of that clock, **read from the running system** (Zephyr `sys_clock_hw_cycles_per_sec()` or `CONFIG_SYS_CLOCK_TICKS_PER_SEC`; `1000000000` for `monotonic_ns`), never assumed |
| `t0` | u64: the clock value at the time of the header, the run's zero |
| `at_unit` | one `word`: `same` if `at` and `t` share the clock, otherwise a unit such as `ms`; the parser accepts any word |
| `build` | quoted string naming the build of the producer. The format says a source revision; the harness writes the package version (decision D11, section 10) |
| `board` | quoted, free text such as the SoC name; no address, host name, user or serial path |

### 3.6 Resource assignments: `assign=`

A list of `;`-joined items, one per `Assignment` (`planner.rs:212`), each
`layer:plane:index:zpos:src:dst` where `src` and `dst` are
`x,y,w,h` (`Rect`, `types.rs:40`):

```
assign=0:31:0:0:0,0,1920,1200:0,0,1920,1200;1:35:2:1:0,0,256,256:100,80,256,256
```

`plane` is the `PlaneId` (backend-defined), `index` is `plane_index`. An
item has exactly six `:`-separated parts and a rectangle exactly four
`,`-separated numbers, else `BadValue`. Types: `layer` and `index` usize,
`plane` u32, `zpos` i32, `x` and `y` i32, `w` and `h` u32. The signed ones
take a `-` (`-5`, never `-0`).

The plane's kind, format and modifier are not in `Assignment`; the Linux
harness's `commit` lines (`m2-comparison-plan.md` §4.1 M-5) may add
`kind=`, `fmt=`, `mod=` fields for them, but that is outside this format
and the core cannot supply them; the strict parser (D2) rejects them today
as unknown keys.

An empty list (a `check` or `validate ok` with no assignment) is written
`n=0 assign=-`, since a `word` cannot be empty (**decided**, D4). `n` must
equal the item count also for `-`, so `n=1 assign=-` is `CountMismatch`.

### 3.7 Errors: `result=<code>`

`result=ok` or a code from this table, plus the extras. Codes are the
lower-case snake form of the variant; a nested error is joined by `.`. An
unknown code is `BadValue`, and an extra that the code does not take is
`UnexpectedKey`. On `check` the code is a bare `BackendError` code (no
`backend.` prefix); on `validate` and `commit` it is an engine `Error`
code.

| Source variant | Code | Extras |
| --- | --- | --- |
| `Error::StalePlan` | `stale_plan` | |
| `Error::PlanMismatch` | `plan_mismatch` | |
| `Error::Blend(e)` | `blend.<e>` | `unknown_buffer` `buf=`; `platform` `errno=<i32>`; `no_blender`, `unsupported` none |
| `Error::Backend(e)` | `backend.<e>` | for `unknown_buffer` `buf=`; for `platform` `errno=<i32>`; `rejected`, `busy`, `device_lost` none |
| `Error::Plan(e)` | `plan.<e>` | `unknown_output` `err_out=`; `too_many_layers` `count=`; `unknown_buffer` `layer=` `buf=`; `invalid_source`, `invalid_destination`, `cannot_clip` `layer=`; `no_plane` `layer=` `reasons=0x<hex>`; `backend_rejected` `candidates=`; `limit_exceeded`; `aborted` |
| `Error::Present(e)` | `present.<e>` | `unknown_buffer`, `duplicate_buffer`, `buffer_in_use`, `buffer_not_ready`, `buffer_not_writable`, `already_blended` `buf=`; `busy` `err_out=`; `unexpected_latch` `err_out=` `err_sub=`; `buffer_table_full`, `too_many_outputs`, `too_many_buffers`, `event_queue_full` none |
| `BackendError` (in `check`) | `rejected`, `busy`, `unknown_buffer`, `device_lost`, `platform` | as above |

`reasons=` is the raw `RejectReasons` bit set, written `0x` and lower-case
hex digits with no leading zero (`0x0` for none), at most eight digits.
Upper case, `0X`, a bare decimal, a sign, an empty digit string or a value
past 32 bits is `BadNumber`. A value with a bit the core does not define
(the core defines bits 0-10, so up to `0x7ff`) is `BadValue`. Its bit
meaning is defined in `planner.rs:32-` and is not repeated here.

The proposal wrote the output of `plan.unknown_output` and `present.busy`
as `out=`, and the output and submission of `present.unexpected_latch` as
`out=` `sub=`. On a `validate` or `commit` line that collides with the
line's own `out=`, so the implementation writes them `err_out=` and
`err_sub=` (**decided**, D5).

## 4. Two time fields, and why

`at` alone cannot serve M-1 and M-2a of `m2-comparison-plan.md` (§3, §4):
it only changes when the client calls `advance_time`, and a `Latched`
entry is made when the engine records the backend's event, which may be
later than the interrupt. Hence:

- `t` is stamped by the sink when `record` runs. It orders events and
  gives the `commit` return time (the `Commit` entry is made on return,
  `trace.rs:15-17`).
- `tev` is the hardware event time, supplied by the backend or platform
  glue to the sink for `latched`. How the sink learns it (a side channel
  next to `record`, or a field the backend sets) is **not decided**; the
  core's `TraceEvent::Latched` has no such field (`trace.rs:67-72`), so
  this needs a core change or a platform-side table keyed by
  `(out, sub)`. Listed as an open question, section 9.

## 5. Timestamp source and conversion

| Platform | Source (proposed) | `clock` | Notes |
| --- | --- | --- | --- |
| Linux | `clock_gettime(CLOCK_MONOTONIC)` as integer nanoseconds. For `tev` on `latched`, the page-flip event's own timestamp, requested on the monotonic clock (`m2-comparison-plan.md` §4.1) | `monotonic_ns` | `freq_hz=1000000000` |
| Zephyr | `k_cycle_get_32()` (or a DWT `CYCCNT` / 64-bit counter if the application uses one) read in the sink and, for `tev`, in the DPU interrupt handler | `cyc32` / `cyc64` | frequency read from the running system, recorded in `hdr` |
| Zephyr, coarse | `k_uptime_ticks()` | `uptime_ticks` | resolution is one system tick; only for logs where cycle resolution is not needed. Say so in the report |

Conversion, on the host only, in integer arithmetic with a wide
intermediate (128-bit):

```
ns(t) = (unwrap(t) - unwrap(t0)) * 1_000_000_000 / freq_hz
```

`unwrap` extends a `cyc32` counter: when `t` is smaller than the previous
value of the same field kind, add 2^32. This is only valid if consecutive
lines are less than one wrap apart; the checker treats a `seq` gap or an
ambiguous wrap as an error. Whether a wrap period is long enough depends on
the counter frequency, which is not assumed here. A 64-bit counter or
`uptime_ticks` needs no unwrap.

The M7 writes only raw `t`, `at`, `tev` and ids; no division or formatting
is needed in the measured path (`m2-comparison-plan.md` §4.2). Producing
the text may be deferred to after the run from a binary ring buffer; the
line format is then what the dump writes. If the console is used during the
run the report says so.

Linux and Zephyr clocks have no common origin: the proposal supports
intervals within one log only. No cross-log absolute time is defined.

### 5.1 The `# date:` comment line

The trace lines carry no calendar date (section 4), so a log file carries
it as a comment line, written by whoever produces or collects the log:

```
# date: 2026-11-28
```

- Syntax, exactly as `scripts/trace-to-metrics.py` accepts it: the line
  starts with `#` (column 0), then optional white space, `date`, optional
  white space, `:` or `=`, optional white space, the date as
  `YYYY-MM-DD` (four, two, two digits), optional trailing white space and
  nothing else. `# date=2026-11-28` is the same line. Only the shape is
  checked, not that the date exists.
- A log from a real run must carry the line, with the date of the run. A
  log may repeat the line, but all copies must give the same date.
- A host or dry-run log, or any log not produced on the board, must say in
  a further comment line that it is not a hardware result (for example
  `# not a hardware result: host dry run`). The date line then gives the
  date of that host run.
- `scripts/trace-to-metrics.py` refuses (exit 2) a log with no such line
  and a log with two different dates; it never invents or defaults a date
  (`scripts/trace-to-metrics-README.md`). Other lines that do not start
  with `CETRACE` are ignored.

## 6. Examples (illustrative, invented, not measured)

Linux:

```
CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1000000000 at_unit=same build="example" board="example"
CETRACE v=1 ev=check seq=1 t=1000200000 at=1000200000 out=0 n=1 assign=0:31:0:0:0,0,1920,1200:0,0,1920,1200 result=ok
CETRACE v=1 ev=validate seq=2 t=1000210000 at=1000200000 out=0 layers=1 n=1 assign=0:31:0:0:0,0,1920,1200:0,0,1920,1200 result=ok dur=15000
CETRACE v=1 ev=commit seq=3 t=1000300000 at=1000200000 out=0 result=ok sub=1 dur=80000
CETRACE v=1 ev=latched seq=4 t=1016900000 at=1016000000 out=0 sub=1 tev=1016667000
CETRACE v=1 ev=commit seq=5 t=1017000000 at=1017000000 out=0 result=ok sub=2 dur=70000
CETRACE v=1 ev=latched seq=6 t=1033600000 at=1033000000 out=0 sub=2 tev=1033334000
CETRACE v=1 ev=released seq=7 t=1033600000 at=1033000000 buf=7 sub=1
```

Ordering follows section 2: a `released` after a `latched` belongs to the
submission that latch took off screen (`previous`, `engine.rs:467-471`), so
the first latch on an output releases nothing; a `released` after a
`dropped` belongs to the dropped submission; entries made during a `commit`
(the replacement's `dropped`, `released`) precede that `commit` line.

Zephyr (the clock frequency is an example value only):

```
CETRACE v=1 ev=hdr seq=0 src=zephyr clock=cyc32 freq_hz=800000000 t0=12000 at_unit=same build="example" board="example"
CETRACE v=1 ev=commit seq=1 t=500000 at=500000 out=0 result=ok sub=1
CETRACE v=1 ev=dropped seq=2 t=510000 at=510000 out=0 sub=1 reason=replaced
CETRACE v=1 ev=released seq=3 t=510000 at=510000 buf=3 sub=1
CETRACE v=1 ev=commit seq=4 t=510000 at=510000 out=0 result=ok sub=2
CETRACE v=1 ev=latched seq=5 t=13300000 at=13300000 out=0 sub=2 tev=13299100
```

Refusals and loss:

```
CETRACE v=1 ev=validate seq=9 t=2000 at=2000 out=0 layers=3 result=plan.no_plane layer=2 reasons=0x4
CETRACE v=1 ev=commit seq=10 t=2100 at=2000 out=0 result=backend.busy
CETRACE v=1 ev=latch_timeout seq=11 t=9000 at=9000 out=0 sub=4
CETRACE v=1 ev=device_lost seq=12 t=9500 at=9500
CETRACE v=1 ev=dropped seq=13 t=9500 at=9500 out=0 sub=4 reason=device_lost
CETRACE v=1 ev=released seq=14 t=9500 at=9500 buf=5 sub=-
```

## 7. Dropped frames and assignments

- **Dropped frames.** A `dropped` line has the submission id and a reason
  (`replaced`: a newer submission replaced it before latch;
  `device_lost`). Per output, a checker evaluates
  count of `commit result=ok` `= latched + dropped` (plus pending at the
  end of the log), as `m2-comparison-plan.md` M-3 requires. A
  `latch_timeout` is not a drop: the submission stays pending, so a later
  `latched` or `dropped` for the same `(out, sub)` still ends it. A
  missing interrupt is never turned into a `latched` line.
- **Resource assignments.** `validate result=ok` carries the final
  `assign=` list (layer to plane, `zpos`, clipped source and destination);
  `check` lines show each candidate the planner tried and the backend's
  answer. A refused frame has no assignment, only a `plan.*` code. The
  assignment a hardware commit actually used is the last `validate ok`
  before the `commit ok` for that output (**inferred**: the core does not
  link the two by id; a `plan=<n>` correlation field would need a core
  change).

## 8. Which SoW §10 metric each event lets one compute

SoW §10 (`SoW.md:318-325`) performance list, with the events needed. All are
*computable from a log in this format*; none has been computed.

| SoW §10 metric | Events and fields | Limit |
| --- | --- | --- |
| Plane assignment time | `validate dur=`; or `t` differences if the platform brackets the call | `dur` is not in the core; needs the platform wrapper |
| Time from ready buffer to latch | `commit t` (its return) to `latched tev` per `sub`; M-2a "submit-to-latch" | "buffer ready" itself is not an event; only submit-to-latch is available |
| End-to-end presentation latency | `commit` to `latched tev` only; latch-to-light needs a camera or photodiode (`m2-comparison-plan.md` M-2b) | not computable from this log |
| Dropped / late frames | `dropped`, `latch_timeout`, `latched tev` intervals (M-1, M-3) | late = interval above the plan's threshold, applied on the host |
| Structured traces (validate, commit, latched, released, dropped, assignments) | all events | a format only |
| CPU and memory | none | not from engine events (`/proc`, thread analyser per M-4, M-7) |
| DMA/display bandwidth, power | none | needs an instrument; record "not available" otherwise |

Additional checks the lines allow: a buffer must not be `released` before
the latch of the next submission on that output, or the drop of its own
submission; every `sub` appears
in exactly one of `latched`/`dropped` before the end; `seq` has no gap
(the M-6 trace checker, `m2-comparison-plan.md` §4.1-4.2).

## 9. Open questions and non-goals

- Where `tev` comes from for `latched` (section 4): needs a decision by
  the owner of `crates/composition-core/src/**`. The crate's formatter
  takes `tev` and `dur` in its `Stamp` argument, so a platform wrapper that
  knows them can write them with `write_event`; the `LineTrace` sink cannot,
  because `Trace::record` gives it neither, and leaves both out.
- `RejectReasons` (`planner.rs:34`) has `bits()` but no constructor from
  raw bits, so the parser rebuilds a parsed `reasons=` from the eleven
  constants the core defines (`planner.rs:40-60`) and rejects any other bit
  (D6). If the core adds a reason, the crate's table has to follow; a
  `RejectReasons::from_bits` in the core would remove that coupling. Not
  changed here: `crates/composition-core/src/**` is held by another plan.
- Strictness (D2) against extensibility: the `kind=`, `fmt=`, `mod=`
  fields of 3.6 or any other harness-specific field need either a format
  change recorded here and in the parser, or a lenient parser mode. The
  owner may prefer the proposal's "ignore unknown keys" rule.
- Whether the C ABI exposes trace to C/Zephyr callers; not examined here.
- The harness's existing lines (`RESULT`, `VERDICT`, `EXPECT`, `GEOMETRY`
  in `crates/composition-drm/examples/twoplane.rs`, seen at lines 53, 74,
  566, 1735, 1815) are proposed to stay as they are next to `CETRACE`;
  they are not part of this format.
- Not in scope of the crate: a log checker (counts, `seq` gaps, the
  section 8 rules), a ring buffer, emission from the DRM harness or a
  Zephyr application, and any hardware run.

## 10. Implementation and decisions

Crate `crates/composition-trace` (**read from source**, at the commit that
adds it):

- `write_header(w, seq, &Header)` and `write_event(w, &Stamp, &TraceEvent)`
  write one line, ending in `\n`, into any `core::fmt::Write`, in the field
  order of section 6.
- `parse_line(&str) -> Result<Option<Record>, ParseError>`: `Ok(None)` for
  a foreign line, `Record::Header` or `Record::Event` (an owned copy of the
  `TraceEvent`, convertible back with `Event::as_trace_event`) for a trace
  line, and a `ParseError { kind, offset }` otherwise. The kinds are
  `Syntax`, `TrailingGarbage`, `UnknownVersion`, `UnknownEvent`,
  `UnknownKey`, `UnexpectedKey`, `DuplicateKey`, `MissingField`,
  `BadNumber`, `BadValue`, `CountMismatch` and `TooManyAssignments`.
- `LineTrace::new(writer, clock)` implements `Trace`: each `record` writes
  one line with the next `seq` and `t = clock()`. `LineTrace::header`
  writes the `hdr` line. Attach it, or `&mut` it, with
  `Engine::with_trace`.
- Tests: every `TraceEvent` variant, every `DropReason` and every error
  code round-trip through format and parse and format back to the same
  text; every line of section 6 parses and formats back unchanged; each
  error kind has malformed-line cases; an engine on the fake backend
  writes through `LineTrace` and every line parses with no `seq` gap.

Decisions where this document left a choice open. Each one is the
implementer's (2026-11-28), recorded so the owner may revisit it:

| | Decision |
| --- | --- |
| D1 | A trace line is one whose first bytes are `CETRACE` followed by one space. `parse_line` returns `Ok(None)` (a foreign line) for any line that does not start with `CETRACE` (a console time stamp in front, lower case) and for `CETRACE` followed by anything but a space (`CETRACEX`, a tab). A line that is exactly `CETRACE` is not foreign: `parse_line` returns `MissingField("v")`. One trailing `\n` or `\r\n` is accepted; any other `\r` or `\n` in a line that starts with `CETRACE` is a syntax error, checked before the separator (`parse_line`). A lone final `\r` is also that error. |
| D2 | The parser is strict: a key not allowed on that line is an error, as is a duplicate key, a missing field, or a trailing space. The kinds are `UnknownKey` (in no line of the format; `Lexer::next`), `UnexpectedKey` (known but not for that event or `result=`; `Fields::finish`), `DuplicateKey` (`Fields::insert`), `MissingField` and `TrailingGarbage` (`Lexer::next`). This replaces the proposal's rule of ignoring unknown keys. |
| D3 | Numbers have one spelling: decimal, no `+`, no leading zero; `-` only on signed fields (`zpos`, rectangle `x` and `y`, `errno`) and never on 0. Each field is range-checked against its core type (`u32` for `out`, `buf`, plane ids, widths and `candidates`; `u64` for `seq`, `t`, `at`, `tev`, `dur`, `sub`, `freq_hz`, `t0`; `usize` for `layers`, `n`, `layer`, `count`, plane index; `i32` for the signed ones). `reasons=` is `0x` and lower-case hex without leading zero, `0x0` for none, at most eight digits. All by `number`, `magnitude` and `Fields::reasons` in `parse.rs`; a violation is `BadNumber`. |
| D4 | An empty assignment list is `n=0 assign=-`. `n=` must equal the number of items (`Fields::assignments`, `CountMismatch`, also for `-`). More than `MAX_LAYERS` (16) items is `TooManyAssignments`, since the parser keeps them in a fixed-size table (`Assignments`); this is raised before the count is compared. The formatter writes `-` for an empty list (`write_assignments`). |
| D5 | Error extras that name an output or submission are `err_out=` and `err_sub=` (section 3.7), so they do not collide with the line's own `out=` (`engine_error`, `write_error`). |
| D6 | `reasons=` bits the core does not define are rejected as `BadValue` (`Fields::reasons`; section 9). |
| D7 | `src=` and `clock=` take only the values of section 3.5 (`parse_header`, `BadValue`). `freq_hz=0` is rejected (`parse_header`). `at_unit=` is one `word`. `build=` and `board=` must be quoted and other fields must not (`Fields::quoted`, `Fields::opt_word`); quoted text is printable ASCII (0x20-0x7e) without `"`, with no escape (`Lexer::next`). `write_header` refuses to write a header that breaks these rules. |
| D8 | `tev=` is allowed only on `latched` and `dur=` only on `validate` and `commit`. The parser reads them only on those events, so elsewhere they are `UnexpectedKey` (`parse_event`, `Fields::finish`); `write_event` refuses to write them elsewhere. A `check` line carries `n=` and `assign=` whatever its result; a refused `validate` carries neither (`parse_event`). |
| D9 | `v=` and `ev=` must be the first two fields; otherwise `MissingField("v")` or `MissingField("ev")`. The version is checked right after `v=` is read, before `ev=` and the other fields, so a line of a later version is refused only for its version (`UnknownVersion`; `parse_line`). Only the foreign-line and stray `\r`/`\n` checks (D1) come before it. |
| D10 | `LineTrace` advances `seq` for every line it is handed, also when the writer fails, so a lost line shows as a `seq` gap; it counts failures (`failed()`) (`LineTrace::header`, `LineTrace::record`). A writer failing mid-line may leave a partial line, which the parser refuses. The sink does not check that the header comes first, and the parser does not check `seq` continuity (section 3.3). |

| D11 | The harness `hdr` carries `build=` set to `CARGO_PKG_VERSION` (`tools/drm-harness/src/trace.rs` lines 62-70), the package version, not a source revision as section 3.5 describes, and `board="linux-drm"`. The parser accepts any quoted text there. The owner may revisit this: keep the version, or stamp a revision at build time. |
| D12 | `at` is non-decreasing per engine instance, not per file; a consumer must not assume file-wide ordering of `at` (nor use it to order lines: `seq` is the order, and `t` the clock). The parser and `trace-check` do not check `at` order, and a backwards step is valid. The owner may revisit this: for example by having a second engine start at the previous `at`, or by a format rule that `at` never decreases in a file. |

### 10.1 Order of `at` within one trace

- **Read from source:** one engine never reports a smaller `at` than before:
  `advance_time` takes non-decreasing time (`engine.rs:168-173`) and the
  core's `at` is the time last given to it, 0 before the first call
  (`trace.rs:115-116`). The harness gives it milliseconds since the session
  start plus a skew that only grows (`session.rs:579-583`, `provoke.rs:75-79`).
- **Read from source:** every engine the harness builds writes through
  `SharedTrace` into the one process-wide sink, and the sink stamps `seq` and
  `t` but passes `at` through unchanged (`trace.rs:109-117`). Nothing
  carries an engine's last `at` over to the next one.
- **Read from source:** a second engine is built by `Session::reopen`
  (`session.rs:482-512`, `Engine::new` at `:499`), called by the modeset
  scenario (`scenarios.rs:1790`). Its `at` is 0 until the session's next
  `tick` (`session.rs:579-583`), so lines it writes before that carry a
  smaller `at` than the old engine's last line, though `seq` and `t` go on.
- **Inferred:** the same holds for any trace holding records of more than
  one engine, such as the latch-timeout run in which the provoke-results-doc
  item saw `at` go backwards. A single `--provoke latch-timeout` session
  builds one engine only (`session.rs:315`), so the source does not show
  that second engine; this was not checked on a board.
- **Read from source:** the parser reads `at` as a `u64` and compares it to
  nothing (`parse.rs:409`), and `trace-check` checks `seq` continuity only
  (`trace.rs:214`). Neither contradicts the rule.

## 11. Proposed extensions (M2, i.MX95 M7)

**Non-normative.** Nothing in this section is part of format version 1.
Sections 3 to 8 stay as they are: a line written with anything below is
outside `v=1` as the crate parser defines it. The four additions come from
the mapping note [imx95-m7-trace-mapping.md](imx95-m7-trace-mapping.md)
(its §2.2 and §4), which marks them as proposed. No timing value appears
here; any figure a log would carry for them is **not measured**. All
statements about producers and consumers below are **read from source**, at
commit `fbf0662` (2026-11-29); the example lines are invented, not output of
any run.

Why the tag matters: the crate parser (`crates/composition-trace/src/parse.rs`)
accepts only the `KEYS` and `EVENTS` tables it declares and rejects
anything else (section 3.1, D2). `vseq` and `vbl_ns` are not in `KEYS`
(`UnknownKey`), `vblank` and an overrun event are not in `EVENTS`
(`UnknownEvent`), and `clock=rel_ns` is not a clock the `hdr` parser knows
(`BadValue("clock")`). The consumers named below are every script at that
commit that reads `CETRACE` lines (`scripts/trace-to-metrics.py`,
`scripts/m2-compare-traces.py` through it, `scripts/check-trace-log.sh`,
`scripts/trace-events.sh`) and the `trace-check` mode of the DRM harness.

### 11.0 Other writers of `CETRACE` lines (read from source)

Besides the crate's formatter, these write lines:

- `crates/composition-drm/examples/m2scene.rs`: adds `vseq` and `vbl_ns`
  (11.1, 11.2).
- `tests/board/imx95_m7_latch/src/main.c` (lines 350-365): `buf=` on
  `commit` and `latched`, and `dwt=` on `released` and the other events
  (some also `fgts`, `fi`, `line`, `st`).
- `tests/board/imx95_m7_scene/src/trace.c` (lines 108 and 185): the fields
  read are the section 3 keys (`seq t at out layers n assign result dur`,
  the `hdr` keys, error extras); no extra key was seen there.

The strict parser rejects the extra keys above (`UnknownKey`, D2). Whether
the C apps or the format should change is the owner's decision; this
document changes neither.

### 11.1 `vseq=<n>` on `latched` (proposed)

- **Syntax and example:** an optional extra unsigned field after `tev`:
  `CETRACE v=1 ev=latched seq=7 t=1000 at=1000 out=0 sub=3 tev=990 vseq=412`
  (invented values).
- **Meaning:** the CRTC's vblank counter at the page-flip event that
  completed the submission. On the i.MX95 M7 the equivalent would be a frame
  counter incremented in a frame-complete interrupt handler, and only if a
  driver raises one; the stock driver does not (mapping note §2.2). Absent
  otherwise.
- **Producer today:** `crates/composition-drm/examples/m2scene.rs` (module
  doc, and `Sink::flush`, which appends `vseq` from the flip event's
  sequence to each `latched` line it can match). No Zephyr app writes it.
- **Consumers today (read from source):**
  - `scripts/trace-to-metrics.py`: ignored. `parse_line` collects every
    `key=value` token and checks only `seq`, `t`, `at`, `tev`, `dur`, `out`
    and `buf`; `vseq` is never read. `scripts/m2-compare-traces.py` reads
    logs with that module's `read` and `clock_ns`, so it ignores it too.
  - `scripts/check-trace-log.sh`: ignored (it checks the prefix, the `v=`
    token and the comment lines only).
  - `scripts/trace-events.sh`: ignored (it reads only `ev=`).
  - `drm-harness trace-check` (`tools/drm-harness/src/trace.rs`, which calls
    the crate parser): rejected, `UnknownKey`.

### 11.2 `vbl_ns=<n>` with `clock=rel_ns` (proposed)

- **Syntax and example:** `hdr` with `clock=rel_ns`, and `latched` carrying
  `vbl_ns` where `tev` would be:
  `CETRACE v=1 ev=hdr seq=0 src=linux clock=rel_ns freq_hz=1000000000 t0=0 at_unit=same ...`
  and
  `CETRACE v=1 ev=latched seq=7 t=1000 at=1000 out=0 sub=3 vbl_ns=990 vseq=412`
  (invented values).
- **Meaning:** a fallback for a producer whose monotonic time cannot be
  read: `t` counts nanoseconds from the start of the run, and the kernel's
  vblank time is written as `vbl_ns`, not `tev`, because the two clocks then
  have no common origin while `tev` must share `t`'s clock (section 3.3).
  The mapping note says the M7 does not need it.
- **Producer today:** `m2scene.rs` (`Clock::name` returns `rel_ns` when no
  monotonic base is available; `Sink::flush` then writes `vbl_ns` in place
  of `tev`).
- **Consumers today (read from source):**
  - `scripts/trace-to-metrics.py`: `clock=rel_ns` is not rejected (the
    script tests only for `cyc32`, so there is no wrap handling) and
    `vbl_ns` is ignored. A `latched` line then has no `tev`, so the script
    uses the sink time `t` as latch time; nothing in its output says so.
    `scripts/m2-compare-traces.py` behaves the same through the same code.
  - `scripts/check-trace-log.sh`: ignored (`hdr` content is not checked).
  - `scripts/trace-events.sh`: ignored.
  - `drm-harness trace-check`: rejected, `BadValue` on `clock=rel_ns` and
    `UnknownKey` on `vbl_ns`.

### 11.3 Raw `ev=vblank` event (proposed)

- **Syntax and example:** an event with the common fields, the field list
  being the mapping note's suggestion and not settled:
  `CETRACE v=1 ev=vblank seq=8 t=1010 at=1010 out=0 tev=1005 vseq=413`
  (invented values).
- **Meaning:** one record per display frame-complete or vblank, independent
  of any submission, so a frame-complete interrupt on the M7 has a line of
  its own, distinct from the shadow-load `latched` (mapping note §3.3).
- **Producer today:** none. No file in `crates/`, `tools/` or `scripts/`
  writes `ev=vblank`.
- **Consumers today (read from source):**
  - `scripts/trace-to-metrics.py`: ignored as an event kind; its loop acts
    only on `commit`, `validate`, `latched`, `dropped` and `latch_timeout`.
    Its line check still requires `seq=` and `t=` on every non-`hdr` line,
    and a `seq` gap counts as an ordering violation, so the line must carry
    both and take its place in the `seq` count. `scripts/m2-compare-traces.py`
    likewise.
  - `scripts/check-trace-log.sh`: ignored.
  - `scripts/trace-events.sh`: counted in `other`.
  - `drm-harness trace-check`: rejected, `UnknownEvent`.

### 11.4 Ring-overrun marker (proposed)

- **Syntax and example:** the mapping note names `ev=isr_overrun` as an
  option and leaves the form open, for example
  `CETRACE v=1 ev=isr_overrun seq=9 t=1020 at=1020 count=2`
  (invented; the `count` field is a placeholder, not a decision). The
  latch-measure note's related wish is a final `#` comment line with an
  `overrun=` value, which is an ordinary comment, not an event.
- **Meaning:** an in-ISR trace ring on the M7 lost entries. Today a loss
  shows only as a `seq` gap (section 3.3), which says that lines are
  missing, not how many or where.
- **Producer today:** none.
- **Consumers today (read from source):**
  - `scripts/trace-to-metrics.py`: ignored as an event kind (see 11.3); a
    `seq` gap counts as a violation with or without the marker.
    `scripts/m2-compare-traces.py` likewise.
  - `scripts/check-trace-log.sh`: ignored.
  - `scripts/trace-events.sh`: counted in `other`.
  - `drm-harness trace-check`: rejected, `UnknownEvent`.

### 11.5 What a change would need

Not done here. Accepting any of 11.1 to 11.4 would mean adding the keys and
event names to the crate's `KEYS` and `EVENTS` tables and rules, a rule for
`rel_ns` in its `hdr` parser, and a revision of this document in the same
change; the scripts that read `t` and `tev` would need to treat `vbl_ns`
and `rel_ns` explicitly instead of falling back silently. Whether to extend
the format or to drop `vseq` and `vbl_ns` from the Linux example is the
owner's decision (mapping note §4).
