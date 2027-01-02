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

For the kernel's flip times, run `rotate` with `--frame-records` (see below):

    drm-harness ... --precompose --frame-records --frames N rotate > run.log

Only four kinds of line are read: `compose ...`, `commit ...` and
`frame_times ...` records, and lines starting with `CETRACE ` ([`trace-format.md`](../docs/trace-format.md)).
Everything else is ignored. A submission is named by `(run, sub)`: the harness
starts `sub` at 1 again when it reopens the engine (`modeset`, `recovery`), and
the script then counts a new `run`, separately for records and trace.

The trace lines may also stand between the records, as when one file receives
both: the result is the same.

A run without `--precompose` has no `compose` record. If it has `commit` or
`frame_times` records, or commit trace lines, the exit code is 0 with no `FRAME`
line, `composed=0`, every `STAT` at `n=0 of=0`, `latched=0`, and without trace
lines `dropped`, `timed_out` and `not_composed` `n/a`. A log with none of these,
for example `rotate` without `--precompose` or `--frame-records`, is exit 1.

## Output

- `NOTE`: the line above about hardware composition.
- `FRAME n= run= sub= pixels= blend_us= commit_us= commit_minus_blend_us=
  latched_us= periods= commit_to_flip_us= flip_seq_diff= outcome=`: one line per composed frame. `outcome` is
  `latched`, `dropped`, `latch_timeout`, a comma list of them, or `n/a` (no
  line says what happened to the frame).
- `STAT metric= n= of= median= p95= max=`: over the composed frames that have
  the value (`n` of `of`). p95 is nearest-rank.
- `MODE mode= path= frames=`: only for a log of a harness run with
  `--blend-mode`, after the `STAT` lines, one line per pair over the composed
  frames. `mode=` and `path=` are the last two fields of a `compose` record:
  `mode` is `in-place`, `direct`, `shadow-s1` or `shadow-s3`; `path` is what
  the engine did, those names joined with `+`, or `-` when it did not blend.
  Two modes in one log, the fields on only some `compose` records, or another
  value are exit 1. A log without them gives the output as before.
- `COUNT`: `composed`, `latched`, `dropped`, `timed_out`, `not_composed`
  (frames without composition, excluded from everything above) and
  `compose_failed` (`compose` records whose `result` is not `ok`: the blend may
  have run, but no frame was submitted).
- `NA metric= frames= reason=`: why a value is `n/a`. Nothing is estimated in
  its place. `frames` is the number of frames concerned (for `not_composed`,
  the number of excluded `commit` or `frame_times` records).

| Value | Meaning |
|---|---|
| `blend_us` | `compose` record: the whole `DrmBlender::blend` call, which for dumb buffers includes mapping and unmapping |
| `commit_us` | `commit` or `frame_times` record: the commit call, **blend included** |
| `commit_minus_blend_us` | `commit_us - blend_us` (inferred, a subtraction). It still includes writing the `compose` record and the trace lines, see below |
| `latched_us` | `commit` or `frame_times` record `latency_us`: from just before the commit call to the harness seeing the latch event. Clock: Rust `Instant` (`CLOCK_MONOTONIC` on Linux). Not the kernel's flip time |
| `periods` | `ceil(latched_us / N)`, at least 1, with `--refresh-us N`: whole refresh periods that cover the interval. Not a count of vertical blanks: close to a multiple of `N`, wake-up delay can add one |
| `commit_to_flip_us` | `frame_times` record: `(flip_ns - commit_start_ns) / 1000`, rounded down (inferred, a subtraction). From just before the commit call, blend included, to the kernel's flip timestamp; free of the harness's wake-up delay |
| `flip_seq_diff` | `frame_times` records: `flip_sequence` minus that of the previous submission of the same run, composed or not, modulo 2^32: refresh periods **between the two flips**. Not the periods inside `commit_to_flip_us`: nothing reads the counter when the commit starts |

`flip_seq_diff` can count more periods than passed between the two flips: on the
Armadillo-X2 it read one more than the flip times show (observed 2027-01-01).
[`presented-periods.py`](presented-periods-README.md) counts them from `flip_ns`.

The last two are `n/a`, with an `NA` line, when the log has no `frame_times`
record, when the record holds `-`, when the flip timestamp is before the commit
start, for a first submission, and when the sequence number did not change or
went backwards (a driver without vertical blank support reports 0 for every
flip). They are never estimated from other values.

`N` comes from the caller. The harness's `output` record has `refresh_mhz=`
(`N = 1000000000 / refresh_mhz`); the script does not read it.

The first commit of a run also sets the mode and is not removed, so it can be
the `max`.

## Exit codes

0 ok. 1 malformed input: reason on stderr, nothing on stdout (a `compose` or
`commit` line that does not parse or lacks `submission=`; a number that is not
one; a bad `CETRACE` line, a `seq` gap, no or a second `hdr`; `blend_us` above
`commit_us`; a `frame_times` record without one of its fields, or with a
`flip_ns` while `flip_clock` is not `monotonic`; `pixels` that differ between record and trace; a composed record
missing from the trace; no frame at all). 2 usage error or unreadable file.
The trace check is less strict than `drm-harness trace-check`; run that too.

## The `frame_times` record

`drm-harness --frame-records rotate`, with or without `--precompose`, prints one
per committed frame, after the wait for its latch:

    frame_times step=rotate submission=N commit_start_ns=N commit_us=N flip_clock=monotonic|other|unknown flip_ns=N|- flip_sequence=N|- latency_us=N|-

A frame that is dropped, lost or not latched within 1 s ends `rotate`; it gets
its record too, with `-`. No record: a commit that failed, and a run that a
stop signal, an `--early-release` error or a failed event read ends before the
latch is seen. Without the
flag nothing is printed and the output is as before. The trace is the same with
and without it.

| Field | Clock | Read from source |
|---|---|---|
| `commit_start_ns` | `CLOCK_MONOTONIC`, ns, read just before the commit call | `rotate` in `tools/drm-harness/src/scenarios.rs:1323`, `now_ns` in `trace.rs:48-49` |
| `commit_us`, `latency_us` | durations of Rust's `Instant`, started right after `commit_start_ns` is read; `latency_us` ends when the harness sees the latch, as in `commit` records | `scenarios.rs:1324`, `:1332`, `:1403` |
| `flip_ns` | `CLOCK_MONOTONIC`, ns with µs resolution: the timestamp in the kernel's page-flip event | `crates/composition-drm/src/lib.rs:1170`, read through `last_latch` (`:1025`) |
| `flip_sequence` | none: the CRTC's vertical blank counter, 32 bits | `crates/composition-drm/src/lib.rs:1169` |

**Same clock: yes if `DRM_CAP_TIMESTAMP_MONOTONIC` is not 0** (read from the
kernel's source). Linux 4.15 and later always report 1 and stamp the event with
`ktime_get()` or a time derived from it (v6.6 `drm_ioctl.c:244-246`,
`drm_vblank.c:1024-1042`, `:1123-1139`). Before, the module parameter
`drm.timestamp_monotonic=0` switched to the wall clock and the capability to 0
(v4.9 `drm_ioctl.c:250-252`, `drm_irq.c:816`, `:841`). The harness asks for the
capability once per run: 0 gives `flip_clock=other`, a failed query `unknown`,
and `flip_ns` is then `-`. The sequence number has no clock and stays.

A driver with precise vertical blank timestamps reports the end of the vertical
blank, when scanout of the first line starts, not the moment of the event. So
`flip_ns` can be later than the moment the harness saw the latch, and
`commit_to_flip_us` larger than `latched_us`.

`last_latch` copies a value that `DrmBackend` keeps apart from the log that
`take_latches` drains, so the record takes no latch from another consumer.

## Is the blend inside the commit call?

**Yes** (read from source, at the commit this was written on).

- `tools/drm-harness/src/session.rs:864` starts the clock, `:866` calls
  `commit_frame`, `:868` takes `commit_us`.
- `commit_frame` calls `Precompose::commit` (`session.rs:916`), which calls
  `engine.commit_with_blender` (`tools/drm-harness/src/precompose.rs:345`).
- The engine calls `blender.blend` synchronously inside that call, before the
  backend's commit (`crates/composition-core/src/engine.rs:809`).
- `Precompose::commit` also prints the `compose` record before it returns
  (`precompose.rs:352-382`), so that time is inside `commit_us` too.
- `rotate` takes its own `commit_us` around the same call
  (`tools/drm-harness/src/scenarios.rs:1324-1332`).

## What a `--precompose` run writes per frame today

All read from source. "Flag" is `rotate --frame-records`.

| Field | Written? | Where |
|---|---|---|
| Submission id | **yes**: `compose submission=`, `commit submission=`, trace `sub=` | `precompose.rs:353-356` |
| Blend pixels | **yes**: `compose pixels=`, trace `pixels=` | `precompose.rs:365`; `engine.rs:912` |
| Blend time | **yes, in the record only**: `compose blend_us=` (`-` if the engine did not blend) | timed at `precompose.rs:278-281`, printed at `:366-373` |
| Blend time, trace | **no usable value**: `blend_dur` is read from the engine's clock before and after the blend, and nothing moves that clock in between, so it is 0 | `engine.rs:808-812`; the clock is set by `session.rs:624`, in ms |
| Commit duration | **some scenarios**: `commit commit_us=` from `two-planes`, `modeset`, `recovery`, `precompose-fill`; from `rotate` per frame **only with the flag** (`frame_times commit_us=`), else only the `rotate_result` summaries; **no** per-frame value from `revoke` | `print_commit`, `FrameTimes::record` and `rotate` in `scenarios.rs`; `precompose_rows.rs:423-431` |
| Commit start | **only with the flag**: `frame_times commit_start_ns=`. Not in the trace: trace lines have no `dur`, and the `commit` line's `t` is taken after the call returns | `crates/composition-trace/src/sink.rs:86-87`; `engine.rs:669-683` |
| Commit to latched, from the call's start | **as `commit_us`**: `commit latency_us=`, `frame_times latency_us=` | `session.rs:864`, `:884`, `:890`; `scenarios.rs:1403` |
| Flip time, sequence number | **only with the flag**: `frame_times flip_ns=`, `flip_sequence=` | `FrameTimes::record` in `scenarios.rs` |
| Latch time | trace `latched t=`: when the engine recorded the event, `CLOCK_MONOTONIC` ns; **no `tev`** (flip time), with the flag or without | `tools/drm-harness/src/trace.rs:115`; `sink.rs:86` |
| Dropped, timed out | trace `dropped`, `latch_timeout` only. The engine's latch timeout is armed only under `--provoke latch-timeout`, which `--precompose` refuses, so a `--precompose` trace has no `latch_timeout` | `session.rs:347-349`; `precompose.rs:230-231` |

Without trace lines `dropped`, `timed_out` and `not_composed` are `n/a`.

## What is missing for a real measurement

Points 1 to 4 are closed for `rotate` by `--frame-records`. The rest is open.

1. Closed: `rotate` prints `commit_us` and `latency_us` per frame.
2. Closed: the kernel's flip timestamp, `flip_ns`. As a record field, not as the
   trace's `tev=`.
3. Closed: the flip sequence number, `flip_sequence`. It counts the refresh
   periods between two flips exactly. The periods between a commit's start and
   its flip stay `ceil(latched_us / N)`: that would need the counter's value at
   the commit start. A driver's counter can still count too many, as on the
   Armadillo-X2: see [`presented-periods.py`](presented-periods-README.md).
4. Closed: the commit start, `commit_start_ns`, on the clock of `flip_ns`.
5. **The commit duration without the blend is a subtraction** that includes the
   record and trace writes. It needs timestamps around the backend commit, or
   the record printed after `commit_us` is taken.
6. **No split of `blend_us`** into mapping and blending for dumb buffers.
7. **A frame that is not latched within 1 s ends the run** with an error in the
   `VERDICT` and no per-frame record (`rotate --frame-records` prints one, with
   `-`); the script shows it as `outcome=n/a`.
8. Trace `blend_dur` stays 0 while the engine's clock is set only between
   calls.

### A scenario for a median

- **With the kernel's flip times:** `--precompose --frame-records --frames N
  rotate`, on an output where the planner has to compose. Each frame is drawn
  after the previous one's latch, so its commit starts a drawing time after
  that, not at a fixed point of the refresh period.
- **Without flip times:** `--precompose --frames N precompose-fill`
  (default 120 frames) prints one `compose` and one `commit` record per frame,
  on an output where the planner has to compose (too few planes, for example a
  lease of the primary plane only). Caveats: each frame first fills a spare
  and redraws the overlay outside the commit call, so the commit starts at no
  fixed point of the refresh period, and `periods` varies with that; and it is
  this fill client's loop, not a steady producer.
- `modeset` and `recovery` also print both records per frame, for `--seconds`
  per phase, but mix two engine runs and, for `modeset`, two modes, so one
  median over the log is not one mode's figure.
- `rotate --precompose --frames N` without `--frame-records` gives `blend_us`
  only.

## Test

    sh scripts/compose-latch-metrics.test.sh

The data in `scripts/testdata/compose-latch-metrics/` is
**synthetic** (written by hand, invented numbers), not a board run; so are the
`frame_times` records inside the test script. The test also reads the live vkms
log `docs/observed/vkms-precompose-frame-2026-12-30/rotate-with-records.log`
(a virtual device, observed 2026-12-30): an unmodified excerpt, submissions 26
to 33, against values worked out by hand, and the whole log's counts. None of
it is a timing claim. The test compares the key order of its sample `compose`, `commit` and
`frame_times` records with the
`.field(` calls in the harness's sources, and of its trace lines with the golden
lines of `crates/composition-trace/tests/golden_lines.rs`.
