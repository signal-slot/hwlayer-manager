# m2scene: what it lacks for each board metric

This page is about tooling. It says nothing about M1, M2 or M3: the board
figures of SoW §10 (docs/open-issues.md X-04) sit outside the milestones, and
so does this list of what `m2scene` cannot supply for them. It records
findings only; `crates/composition-drm` is frozen for this plan, so no
`m2scene` change is made here. Nothing here was run on a board.

Every claim carries the tag **read from source** with a file and line (the
tip this page was written on, 2026-11-29). Line numbers are of
`crates/composition-drm/examples/m2scene.rs` unless another file is named.
`scripts/proc-sample.sh` is not on that tip, so CPU and RSS are judged only
from what `m2scene` itself prints.

## Coverage of the eight metrics

| # | Metric | Supplied by m2scene output? | Finding |
|---|---|---|---|
| 1 | commit to latched | yes, from `commit t` and `latched tev` per `sub` | G2 (what the span contains) |
| 2 | latched to released | yes, host-recorded times only | G3 |
| 3 | late frames past one refresh period | partly: latch times yes, refresh period not in the CETRACE header | G4 |
| 4 | dropped | yes, `RESULT dropped=` | G5 (by construction nearly always 0) |
| 5 | timeouts | yes, `RESULT timeouts=` | G5 (a run stops at the first failed wait) |
| 6 | CPU time | no | G1 |
| 7 | RSS | no | G1 |
| 8 | bandwidth and power | no | G6 |

## Evidence behind the table

- Per frame the loop does `validate`, a commit, then waits for that
  submission's latch before the next frame; the commit is non-blocking with a
  page-flip event. read from source: m2scene.rs:39-46, 874-900.
- `t` is `CLOCK_MONOTONIC` ns, read when the event is recorded; `latched`
  lines carry `tev`, the page-flip event time, and `vseq`; `validate` and
  `commit` carry `dur`. read from source: m2scene.rs:66-70, 494-497, 538-543,
  395-402.
- `RESULT` counts `committed`, `latched`, `dropped`, `timeouts` and
  `device_lost=1`, and counts the final empty frame too. read from source:
  m2scene.rs:64, 934-943, 906-929.
- The format's own table says "buffer ready" is not an event and that only
  commit to latched is available; late is decided on the host. read from
  source: docs/trace-format.md:399-402.
- The consumers: commit to latched is `trace-to-metrics.py` M-2a, latched to
  released is `trace-extra-metrics.py` X-1, late intervals are
  `frame-interval-metrics.py` FI-2.late with a required `--refresh-hz`, and
  M-4 (CPU) and M-7 (memory) never come from a trace. read from source:
  scripts/trace-to-metrics-README.md (Metrics emitted, and the paragraph after
  its table), scripts/trace-extra-metrics-README.md (Definitions),
  scripts/frame-interval-metrics-README.md (Input, Late frame).

## Findings

### G1: no process id, CPU time, RSS or run window in the output

- Missing: `m2scene` prints no PID and reads no resource usage; the only
  `/proc` access is `osrelease`. It has no `getrusage`, no `/proc/self` read,
  and prints no marker for the end of setup. read from source:
  m2scene.rs:790 (the only `/proc` use; a search of the file for `rusage`,
  `getpid`, `process::id` and `pid` finds nothing), 840-872 (setup: four dumb
  buffers created and filled) before 874 (the frame loop).
- Effect: CPU time and RSS (metrics 6 and 7) cannot come from the log at all.
  An external sampler has to find the PID itself, and its samples include the
  buffer setup and the closing blank frame, not only the 300+ frame loop. The
  sampler's clock is not tied to the CETRACE `t`, so a CPU figure cannot be
  split per frame or aligned to the first `validate` line.
- Closing change: print `pid=` on the `RUN` line (m2scene.rs:969-979), and
  print `getrusage(RUSAGE_SELF)` user and system time and `VmHWM` from
  `/proc/self/status` in a line after `RESULT` (m2scene.rs:935), plus the same
  values at the first and last frame so the loop can be isolated. Until then
  CPU time is a whole-process figure from an external sampler and RSS is a
  sampled peak.

### G2: commit to latched is lock-step and its start is the commit return

- Missing: a queue. The next frame is committed only after the previous latch
  was handled, so every sample is one commit on an otherwise idle pipe. The
  `commit` line's `t` is stamped when the commit has returned, and `dur`
  measures the call. read from source: m2scene.rs:874-900, 884-887, 495,
  521-530; docs/trace-format.md:400.
- Effect: the span contains the wait for the next vertical blank after the
  commit, so it is bounded by roughly one refresh period plus driver work. It
  is not a "ready buffer to latch" time (the buffer-ready moment is not an
  event) and says nothing about throughput under a deeper queue. The figure is
  valid only as "idle, one frame in flight".
- Closing change: an option for more than one frame in flight, and a
  `ready` timestamp taken after `finish_write` (m2scene.rs:860-864; the static
  pixels are written once, at setup), neither of which exists today.

### G3: released has no hardware time

- Missing: a hardware time on `released`. Only `latched` gets `tev`; a
  `released` line has `t` and `at` from the host clock and `sub`. read from
  source: m2scene.rs:395-402 (`tev` only for entries with a latch),
  544-548; docs/trace-format.md:175.
- Effect: latched to released is the interval to the next latch plus the
  host's handling delay, not the time a buffer was on screen (the same caveat
  is stated by the consumer). The last latched frame has a `released` only
  because of the extra blank frame (m2scene.rs:906-929); if the blank frame is
  refused (m2scene.rs:922-925) it has none. read from source:
  scripts/trace-extra-metrics-README.md (Definitions, Meaning).
- Closing change: none that `m2scene` alone can make; the kernel gives the
  flip event time only for the flip, so a hardware release time would need a
  per-buffer scanout record in the backend.

### G4: the refresh period is not in the trace

- Missing: the refresh period in the CETRACE header. The header lists
  `clock`, `freq_hz`, `t0`, `build` and `board` only. The mode, including
  `refresh_mhz`, is printed on a separate `MODE` line as width x height at
  N.NNN Hz. read from source: m2scene.rs:375-383, 827-835.
- Effect: late frames (metric 3) need `--refresh-hz` (or `--refresh-us`)
  typed in by hand from the `MODE` line, and a typo changes the count without
  any check; the tools state that the caller's value is not verified.
  `frame-interval-metrics.py` rejects a missing value with exit 2.
  `trace-to-metrics.py` silently omits `M-3.late` without `--refresh-us`.
  read from source: scripts/frame-interval-metrics-README.md (Input);
  scripts/trace-to-metrics-README.md (Optional `--refresh-us N`). The `MODE`
  line prints the millihertz value split into integer and three decimals
  (m2scene.rs:831-832), so a fractional rate is available to three decimals.
- A second effect: if the monotonic base cannot be read, `latched` lines carry
  `vbl_ns` instead of `tev` (m2scene.rs:72-75, 397-400), and the tools that
  use `tev` else `t` then measure host handling time instead. A board log with
  `clock=rel_ns` in its header must not feed the late count.
- Closing change: add `refresh_mhz=` to the `hdr` line (m2scene.rs:377) and
  have the tools read it.

### G5: dropped and timeouts are near-vacuous and a run stops at the first failure

- Missing: any chance of a dropped frame. A new commit is made only after
  the previous submission ended, so no commit replaces a pending one; the
  `dropped` counter can only move for a replacement or device loss. read from
  source: m2scene.rs:555-558, 874-900 (the wait is before the next iteration).
- Effect: `dropped=0` is a property of the scene, not a measurement of the
  display path under load; do not read it as "no drops at speed". `timeouts`
  counts `latch_timeout` events, but `wait_latch` gives up after one second
  (`LATCH_WAIT`) and the run breaks out of the loop at the first failed wait,
  printing the error in `VERDICT ... FAIL` with exit 1. So `timeouts` is 0 or
  a run aborted early with fewer frames than asked. read from source:
  m2scene.rs:105, 748-754, 897-900, 944-949.
- Closing change: a mode that commits without waiting (a second commit while
  one is pending), and continuing after a failed wait with a count.

### G6: bandwidth and power are not produced

- Missing: any memory-bandwidth or power quantity. The program reads no
  counter and no hwmon or regulator file; the buffers are static (the same
  picture from two slots alternately) and their sizes are only printed in
  `SCENE` lines. read from source: m2scene.rs:34-37, 245-268 (`SCENE`
  lines), 790 (only `/proc` read).
- Effect: both are reported "not available". The farm has no instrument for
  either; an estimate from buffer size times refresh rate would be a
  calculation, not a measurement, and must be tagged inferred if ever given.
- Closing change: none in `m2scene`; it needs an external instrument and its
  own sampling script.

## Not covered by this page

How the boards behave, what the figures are, and anything about M1, M2 or
M3. Linking this page from the README index is left to the README index item.
