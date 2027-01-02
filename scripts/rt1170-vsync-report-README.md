# rt1170-vsync-report.py

Reads one raw console log of
[`tests/board/rt1170_vsync_probe`](../tests/board/rt1170_vsync_probe/README.md),
checks it and prints a Markdown report. Python standard library only.

```sh
python3 -I scripts/rt1170-vsync-report.py --date YYYY-MM-DD console.log
```

`--date` is the date of the run; the log carries none.

**Timing and portability evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target.

## What the report does not say

- **Why an interval alternates.** A frame length that changes and an event
  callback that is delayed on every second frame give the same log.
- **Patterns over three or more frames.** The app reports the minimum, median and
  maximum, the count more than 1 % from the median, the total span and the means
  of the even and the odd intervals. The order is otherwise not in the log.
- The panel's own refresh.

## Alternating intervals

The report says in words that the interval alternates when the two parity means
differ by more than jitter explains. The log has no single interval, but it
bounds their variance: at most (max - mean) x (mean - min). Jitter that does not
follow the parity then gives a difference with a standard deviation of at most
sqrt(variance x (1/even count + 1/odd count)). The limit is five times that, plus
1 ns for rounding. A small alternation inside large jitter, or next to a very
late event, stays below it: the report then says that the log does not show an
alternation, not that there is none.

## Input

One run per log. CR, LF and CR LF line ends are accepted. NUL bytes and ANSI
colour sequences are removed, anything before a line's first `VSYNC` (a time
stamp, serial noise) and unprintable bytes at its end are dropped, and lines
without `VSYNC` are ignored. A line with it must be one the app prints,
complete, once, and in the app's order. `VSYNC-BOOT` is optional (it is printed
before the 45 s wait and can be lost), as is the
`display_blanking_off returned` line. Every other line of a good run is required.

## Output

- board, panel, mode (the output size), core clock, LCDIF clock root with mux
  and divider, clocks per frame, the period computed from the root;
- minimum, median and maximum interval in microseconds and cycles, each with its
  refresh rate (`core_hz` / cycles), and the mean over the whole span;
- the mean of all measured intervals, of the even and of the odd ones, and
  whether they alternate;
- the two candidate periods from source, the nearest one and the mean minus it;
- the counts of writes, frame-done events, vsync events and underflow events.

**A board other than `mimxrt1170_evk[@rev]/mimxrt1176/cm7`** is reported with
`NOT AN RT1170 RESULT` and its board name in the title, above the figures and
in the interval section's heading. A log of the emulated
[`mps2_an500_vsync_probe`](../tests/board/mps2_an500_vsync_probe/README.md) is
such a log.

**Underflow events** do not refuse a log; the report states them above the
figures.

## Fields read and cross-checks

| Line | Fields | Check |
|---|---|---|
| `VSYNC-PROBE v1` | `board`, `panel`, `output`, `intervals` | `intervals` within the Kconfig range, 300 to 3000 |
| `VSYNC-INFO display=` | `ready`, `ready` | both 1 |
| `VSYNC-INFO core_hz=` | `core_hz` | not 0; `sys_clock_hw_cycles_per_sec` is not used |
| `VSYNC-INFO lcdif_root_hz=` | `lcdif_root_hz`, `mux`, `div`, `frame_clocks`, `period_from_root_ns` | `frame_clocks` at least width x height; `period_from_root_ns` = `frame_clocks` / `lcdif_root_hz`; with `mux` 4 (PLL2), `lcdif_root_hz` = 528 MHz / `div`, cut |
| `VSYNC-INFO candidate_a_ns=` | `candidate_a_ns`, `candidate_b_ns`, `divider` | `b` = `frame_clocks` x `divider` / 528 MHz; `a` between `b` x (`divider` - 1) / `divider` and `b` |
| `VSYNC-INFO dwt_cycles_in_1ms_busy_wait=` | cycles | not 0 |
| `VSYNC-INFO pattern` | the whole line | the app's text |
| `VSYNC-START` | `warmup` | 8 |
| `VSYNC-STOP` | `frames`, `span_us` | `frames` = 8 + `intervals` + 1; `span_us`, and so the mean, in the range below |
| `VSYNC-INFO writes=` | `writes`, `vsync_events`, `underflow_events` | without underflows `writes` = `frames` or `frames` - 1; `underflow_events` at most `writes` + 1 |
| `VSYNC-CYCLES` | `min`, `median`, `max`, `core_hz`, `off_median_1pct` | ordered and not 0; `core_hz` as above; `off_median_1pct` below `intervals`, and above 0 exactly when `min` or `max` is more than 1 % from the median |
| `VSYNC intervals=` | `intervals`, `us_min`, `us_median`, `us_max` | `intervals` as the header; each `us` = its cycles / `core_hz` |
| `VSYNC-PARITY` | `even_ns`, `odd_ns`, `mean_ns` | `even_ns` and `odd_ns` between `min` and `max`; `mean_ns` is their mean, weighted by their counts, and in the range that `min`, `median` and `max` allow |
| `VSYNC-NEAREST` | `candidate`, `candidate_ns`, `mean_ns`, `distance_ppm` | `mean_ns` as in `VSYNC-PARITY`; the others recomputed from it and the candidates |
| `VSYNC-DONE` | `status` | `ok` |

Recomputed values are rounded as the app's `scale()` does and must be equal.

**A log without the `VSYNC-PARITY` line is refused.** So is one of the app before
2027-01-01, as malformed: its `VSYNC-NEAREST` line has `median_ns`.

## Known limits

A log damaged in one of these fields can be accepted with a different report:
no other value of the log determines it. The test reads this table.

| Line | Fields | What passes |
|---|---|---|
| `VSYNC-PROBE v1` | `board`, `panel`, `width`, `height` | another name, which can turn the title to or from `NOT AN RT1170`; another output size that fits in `frame_clocks` |
| `VSYNC-INFO lcdif_root_hz=` | `mux` | another mux, which also leaves the 528 MHz check unused. With a mux other than 4, `div` is not checked either |
| `VSYNC-INFO candidate_a_ns=` | `a` | `candidate_a_ns`: only bounded, the devicetree clock is not in the log |
| `VSYNC-INFO display_blanking_off` | `rc` | another return value, or the whole optional line lost |
| `VSYNC-STOP` | `span_us` | only bounded: the 8 warm-up intervals are not reported, each taken as 0 to 1.001 s. Compare the mean over the span with the median |
| `VSYNC-INFO writes=` | `writes`, `vsync`, `underflow` | `writes` = `frames` or `frames` - 1 (with underflows, less is not noticed); `vsync_events`; `underflow_events` up to `writes` + 1 |
| `VSYNC-CYCLES` | `min`, `median`, `max`, `off` | cycle counts that round to the same microseconds; `off_median_1pct` when `min` or `max` is more than 1 % away |
| `VSYNC-PARITY` | `even`, `odd` | 2 ns at most, as rounding (the test fails on more) |

`sys_clock_hw_cycles_per_sec`, `dwt_cycles_in_1ms_busy_wait` and the device
names are not in the report. The test damages one line at a time: two damaged
values that agree with each other can pass.

## Exit codes

- 0: report printed.
- 1: the log is refused; the reason, with the line number where a line is at
  fault, goes to stderr and nothing to stdout. A `VSYNC-ERROR` line is given as
  the reason before anything else. Also: a status other than `ok`, no
  `VSYNC-DONE` (cut log), a missing, repeated, misplaced or malformed line, or a
  failed check.
- 2: usage error, or the log cannot be read.

## Test

```sh
sh scripts/rt1170-vsync-report.test.sh
```

**The hand-written logs of the test are synthetic**: every figure in them is
made up. The test reads the `printk` formats from the app's `src/main.c`, fails
if one differs from those the report was written for, and writes its logs
through them. Its one real input is the committed log of an **emulated** run,
`tests/board/mps2_an500_vsync_probe/qemu-run-2027-01-01.txt` (QEMU, simulated
clocks and display: not a board figure).

The test also damages every `VSYNC` line of that log and of three synthetic
ones (line removed, doubled, cut anywhere, joined with the next, one character
lost, one digit changed), one damage per copy. Each copy must be refused, give
the same report, or change only fields of "Known limits".
