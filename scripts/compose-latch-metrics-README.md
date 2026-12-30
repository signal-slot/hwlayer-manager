# compose-latch-metrics.py

Blend time, commit call duration and commit-to-latched time of the composed
frames of one `drm-harness --precompose` run. Python 3, standard library only.

    python3 -I scripts/compose-latch-metrics.py [--refresh-us N] LOG

**A CPU blend is not hardware composition. Nothing this script prints counts
toward M1, M2 or M3.** It reads a log; it runs nothing on a board and makes no
pass or verdict statement.

## Input

One file: the harness's standard output, optionally followed by the `--trace`
file of the **same** run.

    drm-harness ... --precompose --trace run.trace <scenario> > run.log
    cat run.log run.trace > both.log

Only three kinds of line are read: `compose ...` and `commit ...` records, and
lines starting with `CETRACE ` ([`trace-format.md`](../docs/trace-format.md)).
Everything else is ignored. A submission is named by `(run, sub)`: the harness
starts `sub` at 1 again when it reopens the engine (`modeset`, `recovery`), and
the script then counts a new `run`, separately for records and trace.

## Output

- `NOTE`: the line above about hardware composition.
- `FRAME n= run= sub= pixels= blend_us= commit_us= commit_minus_blend_us=
  latched_us= periods= outcome=`: one line per composed frame. `outcome` is
  `latched`, `dropped`, `latch_timeout`, a comma list of them, or `n/a` (no
  line says what happened to the frame).
- `STAT metric= n= of= median= p95= max=`: over the composed frames that have
  the value (`n` of `of`). p95 is nearest-rank.
- `COUNT`: `composed`, `latched`, `dropped`, `timed_out`, `not_composed`
  (frames without composition, excluded from everything above) and
  `compose_failed` (`compose` records whose `result` is not `ok`: the blend may
  have run, but no frame was submitted).
- `NA metric= frames= reason=`: why a value is `n/a`. Nothing is estimated in
  its place. `frames` is the number of frames concerned (for `not_composed`,
  the number of excluded `commit` records).

| Value | Meaning |
|---|---|
| `blend_us` | `compose` record: the whole `DrmBlender::blend` call, which for dumb buffers includes mapping and unmapping |
| `commit_us` | `commit` record: the commit call, **blend included** |
| `commit_minus_blend_us` | `commit_us - blend_us` (inferred, a subtraction). It still includes writing the `compose` record and the trace lines, see below |
| `latched_us` | `commit` record `latency_us`: from just before the commit call to the harness seeing the latch event. Clock: Rust `Instant` (`CLOCK_MONOTONIC` on Linux). Not the kernel's flip time |
| `periods` | `ceil(latched_us / N)`, at least 1, with `--refresh-us N`: whole refresh periods that cover the interval. Not a count of vertical blanks: close to a multiple of `N`, wake-up delay can add one |

`N` comes from the caller. The harness's `output` record has `refresh_mhz=`
(`N = 1000000000 / refresh_mhz`); the script does not read it.

The first commit of a run also sets the mode and is not removed, so it can be
the `max`.

## Exit codes

0 ok. 1 malformed input: reason on stderr, nothing on stdout (a `compose` or
`commit` line that does not parse or lacks `submission=`; a number that is not
one; a bad `CETRACE` line, a `seq` gap, no or a second `hdr`; `blend_us` above
`commit_us`; `pixels` that differ between record and trace; a composed record
missing from the trace; no frame at all). 2 usage error or unreadable file.
The trace check is less strict than `drm-harness trace-check`; run that too.

## Is the blend inside the commit call?

**Yes** (read from source, at the commit this was written on).

- `tools/drm-harness/src/session.rs:861` starts the clock, `:863` calls
  `commit_frame`, `:865` takes `commit_us`.
- `commit_frame` calls `Precompose::commit` (`session.rs:913`), which calls
  `engine.commit_with_blender` (`tools/drm-harness/src/precompose.rs:345`).
- The engine calls `blender.blend` synchronously inside that call, before the
  backend's commit (`crates/composition-core/src/engine.rs:809`).
- `Precompose::commit` also prints the `compose` record before it returns
  (`precompose.rs:352-382`), so that time is inside `commit_us` too.
- `rotate` takes its own `commit_us` around the same call
  (`tools/drm-harness/src/scenarios.rs:1243-1251`).

## What a `--precompose` run writes per frame today

All read from source.

| Field | Written? | Where |
|---|---|---|
| Submission id | **yes**: `compose submission=`, `commit submission=`, trace `sub=` | `precompose.rs:353-356` |
| Blend pixels | **yes**: `compose pixels=`, trace `pixels=` | `precompose.rs:365`; `engine.rs:912` |
| Blend time | **yes, in the record only**: `compose blend_us=` (`-` if the engine did not blend) | timed at `precompose.rs:278-281`, printed at `:366-373` |
| Blend time, trace | **no usable value**: `blend_dur` is read from the engine's clock before and after the blend, and nothing moves that clock in between, so it is 0 | `engine.rs:808-812`; the clock is set by `session.rs:621`, in ms |
| Commit duration | **some scenarios**: `commit commit_us=` from `two-planes`, `modeset`, `recovery`, `precompose-fill`; **no** per-frame value from `rotate` (only the `rotate_result` summaries) or `revoke` | `scenarios.rs:106-113`, `precompose_rows.rs:423-431`, `scenarios.rs:1347` |
| Commit start | **no**, neither record nor trace; trace lines have no `dur`, and the `commit` line's `t` is taken after the call returns | `crates/composition-trace/src/sink.rs:86-87`; `engine.rs:669-683` |
| Commit to latched, from the call's start | **as `commit_us`**: `commit latency_us=` | `session.rs:861`, `:881`, `:887` |
| Latch time | trace `latched t=`: when the engine recorded the event, `CLOCK_MONOTONIC` ns; **no `tev`** (flip time) | `tools/drm-harness/src/trace.rs:115`; `sink.rs:86` |
| Dropped, timed out | trace `dropped`, `latch_timeout` only. The engine's latch timeout is armed only under `--provoke latch-timeout`, which `--precompose` refuses, so a `--precompose` trace has no `latch_timeout` | `session.rs:344-346`; `precompose.rs:230-231` |

Without trace lines `dropped`, `timed_out` and `not_composed` are `n/a`.

## What is missing for a real measurement

A finding for a later plan; nothing in the harness was changed.

1. **`rotate` prints no per-frame `commit_us` or `latency_us`.** It is the
   scenario with the most composed frames in a row and a paced loop, so a
   per-frame `commit` record (as `precompose-fill` prints) is the first thing
   to add.
2. **No flip time.** `DrmBackend` keeps each latch's vblank timestamp and
   sequence number (`crates/composition-drm/src/lib.rs:183-186`,
   `take_latches` at `:950`), and the harness reads neither. Writing the
   timestamp as `tev=` (or a record field) would take the harness's wake-up
   delay out of the latch time.
3. **No flip sequence number**, which would give the number of refresh periods
   exactly instead of `ceil(latched_us / N)`.
4. **No commit start time** on the same clock as the flip time.
5. **The commit duration without the blend is a subtraction** that includes the
   record and trace writes. It needs timestamps around the backend commit, or
   the record printed after `commit_us` is taken.
6. **No split of `blend_us`** into mapping and blending for dumb buffers.
7. **A frame that is not latched within 1 s ends the run** with an error in the
   `VERDICT` and no per-frame record; the script shows it as `outcome=n/a`.
8. Trace `blend_dur` stays 0 while the engine's clock is set only between
   calls.

### A scenario for a median

- **Today, with every value:** `--precompose --frames N precompose-fill`
  (default 120 frames) prints one `compose` and one `commit` record per frame,
  on an output where the planner has to compose (too few planes, for example a
  lease of the primary plane only). Caveats: each frame first fills a spare
  and redraws the overlay outside the commit call, so the commit starts at no
  fixed point of the refresh period, and `periods` varies with that; and it is
  this fill client's loop, not a steady producer.
- `modeset` and `recovery` also print both records per frame, for `--seconds`
  per phase, but mix two engine runs and, for `modeset`, two modes, so one
  median over the log is not one mode's figure.
- `rotate --precompose --frames N` gives many frames in a row for `blend_us`
  only, until item 1 is done.

## Test

    sh scripts/compose-latch-metrics.test.sh

The data in `scripts/testdata/compose-latch-metrics/composed.log` is
**synthetic** (written by hand, invented numbers), not a board run. The test
compares the key order of its sample `compose` and `commit` records with the
`.field(` calls in the harness's sources, and of its trace lines with the golden
lines of `crates/composition-trace/tests/golden_lines.rs`.
