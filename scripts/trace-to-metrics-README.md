# trace-to-metrics.py

Converts one engine trace log in the `CETRACE v=1` format of
`docs/trace-format.md` into the `RUN` and `METRIC` lines that
`scripts/m2-compare-report.py` reads (see `m2-compare-report-README.md`).
Python 3, standard library only. Exit 0 ok, 2 input error.

    python3 -I scripts/trace-to-metrics.py [--stage S] [--refresh-us N] LOG > linux.txt
    python3 -I scripts/trace-to-metrics.py [--stage S] LOG > zephyr.txt
    python3 -I scripts/m2-compare-report.py linux.txt zephyr.txt

## Input

Lines not starting with `CETRACE` are ignored, except one comment line
`# date: YYYY-MM-DD` (or `# date=...`) that the producer of the log must add:
the trace format carries no calendar date, so the script takes it from the
log and never invents or defaults one. No date comment (or two different
ones) is exit 2. Also exit 2: no `ev=hdr` line, `src=` not `linux`/`zephyr`,
an unknown `v=`, a non-numeric `seq`/`t`/`tev`/`out`, a second `hdr`,
an unreadable file. The `RUN side=` comes from `hdr src=`; `--stage` adds
`stage=`.

## Variant runs

`m2scene` adds `alpha=A` to its `RUN` line for runs with a non-scene plane
alpha (`--plane-alpha`), and `top_format=F` for runs with a YUV top layer
(`--top-format NV12` or `YUYV`). Such a run is not the WP3 comparison scene. If
the log has a `RUN` line with an `alpha=` or `top_format=` field, the script
writes nothing to stdout (so no variant metric can reach
`m2-compare-report.py` as the scene), prints a note on stderr naming the field
and value (both when both are there), and exits 0. The date and `hdr` checks
above still apply first, so a malformed variant log is still exit 2. There is
no option to include variant runs. Logs without a `RUN` line, or with a `RUN`
line without these fields, are converted as before.

## Time conversion

`ns = (t - t0) * 1e9 / freq_hz` in integer arithmetic, using `hdr` `t0` and
`freq_hz`. For `clock=cyc32` the counter is unwrapped (one wrap of 2^32
assumed between consecutive lines; `tev` is placed relative to the `t` of its
own line). For `latched`, `tev` is used when present, else `t`. If the `hdr`
has no usable `freq_hz`/`t0`, no time metric is emitted. Times are printed in
ms with six decimals (the unit of `unit=ms`).

## Metrics emitted (ids of `docs/m2-comparison-plan.md` §3)

| id | Derivation |
|---|---|
| `M-1.median`, `M-1.max` | differences of consecutive latch times, per output, pooled. Needs two latches. |
| `M-2a.median`, `.p95`, `.max` | `commit result=ok` line time `t` to the latch time of the same `(out, sub)`. p95 is nearest-rank. |
| `M-3.submitted`, `.latched`, `.dropped`, `.released`, `.timeouts`, `.pending` | counts of `commit ok`, `latched`, `dropped`, `released`, `latch_timeout`; pending = committed with neither latched nor dropped. |
| `M-5.plane` | layer, plane and zpos of the first `validate result=ok` with `assign=`. |
| `M-6.violations` | `seq` gaps or repeats, a `latched`/`dropped` for a `(out, sub)` never committed or already ended, a repeated commit id. |

A metric that cannot be derived is left out, so `m2-compare-report.py` shows
`not measured`: M-2b (latch-to-light), M-4 (CPU load), M-7 (memory) never
come from a trace; M-1/M-2a are absent without latches. M-1's outlier count
and the late-latch count need a refresh period the log does not carry and are
not derived unless `--refresh-us` is given (below). The script makes no pass or verdict statement and the numbers are
only as good as the log: M-2a on Zephyr is only valid for a log whose `tev`
comes from a real display interrupt (`docs/m2-linux-zephyr-comparison.md`).

## Optional `--refresh-us N`

`N` is the refresh period in microseconds, a positive integer (anything else
is exit 2). The caller supplies it; the log does not carry it. Without the
flag the output is unchanged. With it, and only when the log has at least two
latches on one output, two more lines are derived from the M-1 interval list:

| id | Derivation |
|---|---|
| `M-1.outliers` (`unit=intervals`) | latch intervals deviating from `N` by more than half a period: `abs(interval - N) > N/2` (too short or too long). |
| `M-3.late` (`unit=intervals`) | latch intervals above 1.5 periods (`docs/m2-comparison-plan.md` M-3). Printed after the other M-3 lines. |

Integer arithmetic in ns (`N * 1000`). The counts describe the log against the
stated `N`; whether `N` is the real panel refresh is the caller's claim and is
not checked here.

## Test

`scripts/trace-to-metrics.test.sh`. The fixtures in
`scripts/testdata/trace-to-metrics/` are **synthetic** (invented numbers, dates
and `build="synthetic"`; `variant-*.log` cover variant runs), not board data, and make no hardware claim.

## Mixed logs and counts

A board log may mix harness lines (`harness`, `session`, `VERDICT ...`) with
`CETRACE` lines. Those other lines are skipped. The script reads three kinds of
line: `# date:` comments, `RUN` lines (only for `alpha=` and `top_format=`) and lines starting
with `CETRACE`.

It checks `ev=` only to count. The events `commit` (with `result=ok`),
`latched`, `dropped`, `released` and `latch_timeout` are counted into `M-3.*`
(`M-3.released`, `unit=events`, is 0 when the log has none), and
`validate` gives `M-5.plane`. The other known event types (`hdr`, `check`,
`compose`, `fill`, `device_lost`, `caps_changed`) are accepted and not counted. An unknown or
missing `ev=` is exit 2 (see Event names below), and so is a non-`hdr` line
without `seq=` and `t=`. The strict event-type
rules are in [`docs/trace-format.md`](../docs/trace-format.md).

## Example

`scripts/testdata/trace-samples/hold.log` is synthetic and has no `# date:`
line, so it is exit 2 as it is (`no '# date: YYYY-MM-DD' comment line in the
log`). With `# date: 2026-01-01` added on top of a copy, the output includes
these lines (the harness lines in the log are skipped):

    RUN date=2026-01-01 side=linux tool=trace-to-metrics
    METRIC id=M-3.submitted name="submitted frames" unit=frames value=1
    METRIC id=M-3.latched name="latched frames" unit=frames value=1
    METRIC id=M-3.dropped name="dropped frames" unit=frames value=0
    METRIC id=M-3.released name="released buffers" unit=events value=0
    METRIC id=M-3.timeouts name="latch timeouts" unit=events value=0
    METRIC id=M-3.pending name="pending at end of log" unit=frames value=0
    METRIC id=M-6.violations name="event order violations" unit=events value=0

`bad-unknown-version.log` (`v=2`) is exit 2: `line 6: unknown version 2`.

## Event names

A CETRACE line whose `ev=` is not an event type, or has none, is exit 2 with
`trace-to-metrics.py: <file>:<line>: unknown event "<name>"` on stderr, as in
`check-trace-log.sh` and `trace-events.sh`. The `EVENTS` constant near the top
of the script must follow `docs/trace-format.md` section 3.4, in its order:
`hdr` plus every `TraceEvent` variant the `composition-trace` parser accepts,
the same list as `EVENTS` in `scripts/trace-events.sh`. The test builds a log
with every known event type (it must pass) and checks that its list equals
`trace-events.sh`'s.
