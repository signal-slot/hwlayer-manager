# presented-frame-terms.py

Splits each presented frame of `drm-harness --frame-records --frames N rotate`,
with or without `--precompose`, into sums of the terms of the latch budget
([`precomposition-latch-budget.md`](../docs/precomposition-latch-budget.md)
§2). Python 3, standard library only; it reads logs and runs nothing on a
board.

    python3 -I scripts/presented-frame-terms.py [--periods-from-flips] --refresh-us R LOG [LOG...]

**A CPU blend is not hardware composition and never counts toward M1, M2 or
M3.**

`R` is the refresh period in µs, `1000000000 / refresh_mhz` of the `output`
record; a decimal such as `16666.667` is accepted. All logs of one call use the
same `R`.

The log parser and its checks are those of
[`compose-latch-metrics.py`](compose-latch-metrics-README.md), which must lie
beside this script (with `--periods-from-flips`, also
[`presented-periods.py`](presented-periods-README.md)). A log is one harness output (and, optionally, its trace).
Give the logs of **one configuration** (board, core, mode, options) per call:
the "over the logs" tables separate composed from uncomposed logs and nothing
else. Do not pass bench logs.

When the `compose` records name a blend mode (`--blend-mode`), the header names
it. Composed logs of different modes, or with and without the field, are
refused (exit 1); control logs have no mode and may be given beside them.

## Values

For frame *k* (a `frame_times` record) and its predecessor *k-1* of the same
run, in µs, rounded down:

| Value | Definition |
|---|---|
| `flip_to_commit` | `commit_start_ns[k] - flip_ns[k-1]` |
| `blend` | `blend_us` of the `compose` record |
| `commit_rest` | `commit_us - blend_us`; `commit_us` in a run without composition |
| `return_to_flip` | `flip_ns[k] - (commit_start_ns[k] + commit_us)` |
| `flip_to_seen` | `commit_start_ns[k] + latency_us - flip_ns[k]`; may be negative |
| `flip_interval` | `flip_ns[k] - flip_ns[k-1]` |
| `interval_minus_seq_periods` | `flip_interval - flip_seq_diff * R` |
| `predicted_periods` | `ceil((flip_to_commit + commit_us) / R)`, at least 1 |
| `flip_seq_diff` | `flip_sequence[k] - flip_sequence[k-1]`, modulo 2^32 |

`flip_seq_diff` can count more refresh periods than passed between the two
flips: on the Armadillo-X2 it read one more (observed 2027-01-01). There
`interval_minus_seq_periods` is about one period below 0 and `predicted_periods`
is not to be compared with it.
Use `--periods-from-flips` there (below).

`flip_to_commit + blend + commit_rest + return_to_flip = flip_interval`
(`blend` is 0 in a run without composition). The residual line gives
`flip_interval` minus the sum; because each value is rounded down on its own it
is 0 or 1 µs. It checks the arithmetic only: the four terms share the same
timestamps, so it says nothing about whether those are right (read from
source).

## Periods from flip timestamps (`--periods-from-flips`)

Use it where `flip_seq_diff` does not count refreshes (the Armadillo-X2), or
has not been shown to on that board and driver. It changes nothing by default,
and no board is treated specially: nothing is ever subtracted from the counter.

The observed periods of a frame are `(flip_ns[k] - flip_ns[k-1]) / R` rounded
to the nearest whole number, half up. The comparison itself is that of
[`presented-periods.py`](presented-periods-README.md), with its tolerance (a
frame more than 0.1 period from a whole number is listed and still counted)
and its unusable frames (no `frame_times` record of the previous submission,
`flip_ns=-` or `flip_sequence=-` in either, a flip not after the previous one).
Give `R` with its decimals: the error of a rounded `R` grows with the number of
periods between two flips.

The output then differs as follows:

- A line after the header names the source of the observed periods.
- The "Periods" line of each log compares `predicted_periods` with the periods
  from `flip_ns`. A frame is n/a there if either is missing; `predicted_periods`
  is also missing where the flip time is before the commit start.
- Below it: how many frames have each number of periods, and each value of
  `flip_seq_diff` minus that number (1 is one extra count), the largest
  distance from a whole number, and the frames not compared. A counter that did
  not move shows here as a negative value, although the table has it as n/a.
- The "over the logs" sections give the same counts summed over their logs.
- The line of submission 2 gets `periods_from_flip_ns` and
  `flip_seq_diff_minus_periods`.

Submission 2 is in none of these counts, as it is in no statistic here;
`presented-periods.py` does count it. The tables, `predicted_periods`,
`flip_seq_diff` and `interval_minus_seq_periods` are as without the option.
The count is inferred from the time stamps (`R` is taken as the true period).

## Which budget terms each value holds

The sequence between a latch and the next commit in `rotate`
(`tools/drm-harness/src/scenarios.rs`), **read from source**: the harness polls
until it sees the `Presented` event of *k-1*; prints the `frame_times` record
(and, every 100 frames, a `progress` record); waits, if needed, for the next
buffers' release; redraws both layers through a fresh mapping of each dumb
buffer (`Session::redraw`); builds the frame; calls `validate` (with
`--precompose`, `validate_with`); then reads `commit_start_ns`. It draws only
after the latch although it has three buffers per plane, so here
`r = d + p`.

`p` is the time of this harness's drawing: with `--precompose` the whole bottom
buffer and two bars of the top one, without it only bars. It is not a real
producer's `p`, and the `flip_to_commit` of a control run is not that of a
composed run (read from source).

| Value | Contains | Bounds | Cannot separate | Tag |
|---|---|---|---|---|
| `flip_to_commit` | `d` (measured from the flip time, see `flip_to_seen`), `p` (of this harness), the part of `e` that is `validate` and frame building, and harness overhead (the record printing, `last_latch`, release check) | Upper bound, per frame, for `p` plus that part of `e`, if the harness saw the flip after its time stamp (`flip_to_seen >= 0`) | `d`, `p`, `e`, printing | contents read from source; bound inferred |
| `blend` | `m_pre` (mapping), `t_blend`, `m_post` (unmap). Dumb buffers: no sync ioctl (`crates/composition-drm/src/blend.rs`) | Upper bound for `t_blend` of that frame | mapping from blending | read from source; bound inferred |
| `commit_rest` | the rest of `e` (the engine's event handling and checks), the part of `c` inside the backend's commit call, printing the `compose` record and any trace lines | Upper bound for that part of `e` plus `c` up to the return, for these frames | `e`, `c`, printing | contents read from source; bound inferred |
| `return_to_flip` | the part of `c` that is kernel work after the call returns, `g`, the wait for the boundary, any further whole periods, and where the driver puts the flip time within the vertical blank; also the gap between reading `commit_start_ns` and starting the duration's clock, and the fraction `commit_us` drops | The smallest **positive** value is only an upper bound for `g` plus that kernel work (with the flip time as the reference), and only for the commit times that occurred. It says nothing about other phases, and a value of 0 or less is no bound | `c`, `g`, the wait | contents read from source and inferred; bound inferred |
| `flip_to_seen` | the event's delivery and the harness's wake-up, **minus** how far the time stamp lies after the event; plus the commit's remaining time where the flip time falls before the commit returned (`return_to_flip < 0`) | For `return_to_flip > 0` it is `d` measured from the flip time, understated by the gap between the two clock reads and the µs that `latency_us` drops. A driver that stamps the end of the vertical blank makes it smaller than the delay from the latch, so it is then **no** upper bound for `d`; negative values show this | `d` from the time-stamp position | read from source (the clocks); interpretation inferred |
| `flip_interval` | all of the above: `d + p + e + m_pre + t_blend + m_post + c + g` plus waiting, a whole number of `T` | the frame's real period | any single term | inferred |
| `interval_minus_seq_periods` | no term: how far `R` times the counter's difference is from the time stamps (rounding of `R`, the display's real `T`, time-stamp jitter) | a check of `R` as `T` | those causes | inferred |
| `predicted_periods` against `flip_seq_diff` | the periods that would be needed if `g` and the work after the return were 0 and the boundaries lay at the previous flip time plus whole `R` | *observed more*: something not in `flip_to_commit + commit_us` pushed the flip to a later boundary (among others `g` plus `c` after the return exceeding the slack; this value does not show which). *observed fewer*: the assumption is wrong for that frame, for example the flip time is before the commit returned | the causes | inferred |

`m_pre`, `m_post`, `c`, `g`, `d`, `p`, `e` and `r` are **never** given alone by
these values. `T` is the caller's `R`, not a measurement. Figures from a virtual
device (vkms) are not timing claims.

## Output

Markdown. Per log: how many records were left out (submission 1, the modeset
frame, of each run), a table with n, n/a, median, nearest-rank p95, min and max
of every value, the count of predicted against observed periods, a separate
line for submission 2 (its predecessor's flip belongs to the modeset; it is in
no statistic, but in the residual), the largest residual, and a count and
reason for each n/a. Then, for the composed and for the uncomposed logs, the
median of the per-log medians with the smallest and largest of those medians.

A value that is missing is `n/a`, never estimated. A frame has no value at all
when its predecessor has no `frame_times` record, when either has `flip_ns=-`,
when its flip time is before its commit start, or not after the previous flip
time. `blend` and `commit_rest` are `n/a` for a frame of a composed run without
a blend time; `flip_to_seen` with `latency_us=-`; the sequence values when the
counter did not move or went backwards.

## Exit codes

0 ok. 1 malformed input, reason on stderr and nothing on stdout: whatever
`compose-latch-metrics.py` refuses, a log without a `frame_times` record, or
composed and uncomposed runs in one log. 2 usage error or unreadable file.

## Test

    sh scripts/presented-frame-terms.test.sh

The logs written in the test are synthetic with hand-computed values. The vkms
log `docs/observed/vkms-precompose-frame-2026-12-30/rotate-with-records.log` is
read for its counts and residual only.
