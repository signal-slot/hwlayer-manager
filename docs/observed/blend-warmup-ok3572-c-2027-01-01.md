# OK3572-C (RK3572): the in-place blend time did not move with temperature between 38 and 45 °C, 2027-01-01

On the Raspberry Pi 4 the CPU blend of one frame has [two levels 3 % apart that follow temperature](rpi4-blend-drift-2027-01-01.md).
This page looks for the same on the Forlinx OK3572-C, with the harness, connector, one-plane lease and `performance`
governor of the [presented-compose page of 2026-12-31](presented-compose-ok3572-c-2026-12-31.md). In-place blend only.
Plan #506, item `warmup-ok3572`. No code change.

**A CPU blend is not hardware composition.** This is CPU-blend timing, non-milestone evidence that never counts toward
M1, M2 or M3.

Tags: **observed 2027-01-01** (printed on the board in this session), **inferred** (computed or concluded from observed
figures), **read from source**, **not measured**. Every figure in the tables is observed 2027-01-01 or a statistic of
observed values (inferred).

## Result in short

- **No step, no slope, no second level.** 26 presented runs on an A73 core have median blend times of 141.539 to
  141.886 ms (observed 2027-01-01), a spread of 0.25 % (inferred). The Pi 4's step would be about 4.2 ms here (inferred).
- Temperatures ran from **37.9 to 45.3 °C**, the highest of five zones, sampled every second during the presented runs (observed 2027-01-01). The
  board did not get warmer than that under this load, so **nothing is known above 45 °C** (not measured).
- **Periods per frame did not change**: 9 on the A73 in all 7774 frames after the modeset, 10 on the A53 in all 897
  (inferred from the observed sequence numbers).
- After a 10-minute cooling idle the first runs were on the same level: 141.723 ms median of 5 runs, against 141.710 ms
  for the 16 runs before (inferred).
- The one thing that did move is a single bench run, **1.0 % slower** than the other three. Temperature does not explain it.
- **Advice: no warm-up is needed** on this board, in this range ([details](#warm-up-advice)).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Harness | `drm-harness` built from `2a5b52387041`, the commit of the 2026-12-31 page, with `scripts/cross-aarch64.sh`; sha256 `712503b5…18e1`, the same binary as that page, equal on host and board | observed 2027-01-01 |
| Board | factory Buildroot image, Linux 6.12.58 | observed 2027-01-01 |
| Output and lease | `/dev/dri/card0`, `HDMI-A-1`, CRTC 94, 1920x1080, 60 Hz, kernel lease of primary plane 59 only | observed 2027-01-01 |
| Scene | 1920x1080 base, 960x540 opaque overlay | observed 2027-01-01 |
| Pinning | `taskset -c 6` (A73) for `warm`, `extra`, `cool` and the benches; `taskset -c 0` (A53) for `a53`; the 1 Hz sampler on cpu1 | read from source (driver) |
| Governor | `schedutil` as found and during the cooling idle; `performance` on the pinned core's policy during the blocks | observed 2027-01-01 |
| State as found | up 19 h 47 min, load average 0.00 0.00 0.00, zones 37.9 to 41.6 °C | observed 2027-01-01 |

```sh
drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 --sizes 960x540 --paths blend --iterations 20
```

Order, UTC (observed 2027-01-01):

1. 18:37 to 18:39: first login, a 5-frame smoke run (in no figure), one reading of the board.
2. 18:39 to 18:54, Weston stopped: bench `before`, 16 runs `warm`, bench `after`, then, while still warm, 3 runs `a53`.
3. 18:54 to 18:58, Weston stopped: bench `extra` and 5 runs `extra` on the A73 (see below).
4. 18:58 to 19:08, Weston running, `schedutil`: cooling idle, one reading every 30 s.
5. 19:08 to 19:12, Weston stopped: bench `cool`, 5 runs `cool` on the A73.

**Two departures from the planned method, both from one bug in the driver.** The function that records the state reused the
loop variable of the idle loop, so the idle before step 2 and the first cooling idle ended after one reading.

- **There was no 10-minute idle under watch before the first block.** What stands in for it: the load average of 0.00 on all
  three figures at first login, and zone temperatures that the board returned to after the later, watched idle (observed
  2027-01-01). That nothing else heated it earlier is inferred.
- The block that was meant to be the cooled one followed no cooling. It is kept as 5 more warm runs, named `extra`. The
  loop was fixed and steps 4 and 5 were run after it.

## Every run

Submission 1 (the modeset) is left out: each figure is over 299 frames. `soc` is `soc-thermal`, `max` the highest of the
five zones, each before / after the run. "Buffers" is the lowest and highest of the three per-destination-buffer medians.

| run | start, UTC | soc °C | max °C | median blend ms | buffers, ms | lowest frame | highest frame | periods (frames) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| warm-run01 | 18:39:16 | 38.8 / 40.7 | 40.7 / 42.5 | 141.648 | 141.500 to 141.751 | 141.360 | 142.655 | 9 (299) |
| warm-run02 | 18:40:01 | 40.7 / 40.7 | 42.5 / 43.5 | 141.732 | 141.666 to 141.792 | 141.509 | 144.343 | 9 (299) |
| warm-run03 | 18:40:46 | 40.7 / 41.6 | 43.5 / 43.5 | 141.794 | 141.610 to 141.862 | 141.480 | 142.626 | 9 (299) |
| warm-run04 | 18:41:31 | 41.6 / 41.6 | 43.5 / 43.5 | 141.862 | 141.644 to 141.921 | 141.499 | 142.850 | 9 (299) |
| warm-run05 | 18:42:16 | 41.6 / 41.6 | 43.5 / 43.5 | 141.669 | 141.497 to 141.775 | 141.367 | 142.426 | 9 (299) |
| warm-run06 | 18:43:01 | 41.6 / 41.6 | 43.5 / 43.5 | 141.766 | 141.619 to 141.839 | 141.478 | 142.897 | 9 (299) |
| warm-run07 | 18:43:47 | 41.6 / 41.6 | 43.5 / 43.5 | 141.876 | 141.636 to 141.913 | 141.486 | 143.780 | 9 (299) |
| warm-run08 | 18:44:32 | 41.6 / 42.5 | 43.5 / 44.4 | 141.692 | 141.487 to 141.908 | 141.357 | 143.035 | 9 (299) |
| warm-run09 | 18:45:17 | 41.6 / 42.5 | 44.4 / 44.4 | 141.543 | 141.392 to 141.703 | 141.250 | 142.739 | 9 (299) |
| warm-run10 | 18:46:02 | 42.5 / 42.5 | 44.4 / 44.4 | 141.539 | 141.370 to 141.773 | 141.229 | 142.702 | 9 (299) |
| warm-run11 | 18:46:47 | 42.5 / 42.5 | 44.4 / 44.4 | 141.655 | 141.515 to 141.720 | 141.388 | 142.329 | 9 (299) |
| warm-run12 | 18:47:32 | 42.5 / 42.5 | 44.4 / 44.4 | 141.707 | 140.891 to 141.779 | 140.780 | 142.968 | 9 (299) |
| warm-run13 | 18:48:18 | 42.5 / 42.5 | 44.4 / 44.4 | 141.713 | 141.505 to 141.775 | 141.382 | 142.378 | 9 (299) |
| warm-run14 | 18:49:03 | 42.5 / 42.5 | 44.4 / 44.4 | 141.738 | 141.610 to 141.794 | 141.454 | 142.948 | 9 (299) |
| warm-run15 | 18:49:48 | 42.5 / 42.5 | 45.3 / 44.4 | 141.707 | 140.853 to 141.802 | 140.712 | 142.322 | 9 (299) |
| warm-run16 | 18:50:33 | 42.5 / 42.5 | 44.4 / 44.4 | 141.742 | 141.595 to 141.783 | 141.469 | 144.092 | 9 (299) |
| a53-run1 | 18:51:27 | 42.5 / 41.6 | 44.4 / 44.4 | 147.760 | 147.452 to 147.925 | 147.295 | 148.971 | 10 (299) |
| a53-run2 | 18:52:17 | 41.6 / 41.6 | 43.5 / 44.4 | 147.758 | 147.531 to 147.924 | 147.390 | 148.590 | 10 (299) |
| a53-run3 | 18:53:07 | 41.6 / 41.6 | 44.4 / 43.5 | 147.841 | 147.780 to 147.868 | 147.567 | 149.132 | 10 (299) |
| extra-run01 | 18:54:08 | 41.6 / 42.5 | 43.5 / 44.4 | 141.648 | 141.520 to 141.765 | 141.362 | 144.090 | 9 (299) |
| extra-run02 | 18:54:53 | 42.5 / 42.5 | 44.4 / 44.4 | 141.779 | 141.566 to 141.821 | 141.429 | 142.896 | 9 (299) |
| extra-run03 | 18:55:38 | 41.6 / 42.5 | 44.4 / 44.4 | 141.804 | 141.733 to 141.890 | 141.603 | 143.036 | 9 (299) |
| extra-run04 | 18:56:23 | 42.5 / 42.5 | 44.4 / 44.4 | 141.886 | 141.745 to 142.030 | 141.589 | 142.987 | 9 (299) |
| extra-run05 | 18:57:09 | 42.5 / 42.5 | 44.4 / 44.4 | 141.815 | 141.601 to 143.172 | 141.483 | 144.093 | 9 (299) |
| *cooling idle, 10 min* | 18:58:17 | 40.7 to 38.8 | 43.5 to 39.8 | - | - | - | - | - |
| cool-run01 | 19:08:27 | 39.8 / 40.7 | 41.6 / 42.5 | 141.786 | 141.704 to 141.874 | 141.556 | 142.786 | 9 (299) |
| cool-run02 | 19:09:13 | 40.7 / 40.7 | 42.5 / 43.5 | 141.632 | 141.281 to 141.703 | 141.151 | 143.177 | 9 (299) |
| cool-run03 | 19:09:58 | 40.7 / 41.6 | 43.5 / 43.5 | 141.708 | 141.156 to 141.877 | 140.993 | 144.847 | 9 (299) |
| cool-run04 | 19:10:43 | 40.7 / 41.6 | 43.5 / 43.5 | 141.730 | 141.656 to 141.799 | 141.501 | 143.000 | 9 (299) |
| cool-run05 | 19:11:28 | 41.6 / 41.6 | 43.5 / 43.5 | 141.723 | 141.615 to 141.754 | 141.467 | 143.479 | 9 (299) |

| Set | Runs | Median of run medians, ms | Lowest and highest run median, ms |
| --- | --- | --- | --- |
| `warm` (A73) | 16 | 141.710 | 141.539 to 141.876 |
| `extra` (A73) | 5 | 141.804 | 141.648 to 141.886 |
| `cool` (A73) | 5 | 141.723 | 141.632 to 141.786 |
| `a53` | 3 | 147.760 | 147.758 to 147.841 |

The 2026-12-31 page has 141.699 ms (A73) and 147.800 ms (A53), 0.02 % and 0.03 % from today's `warm` and `a53` (inferred).

Bench, `blend`, 20 iterations, one run each, on the A73:

| bench | start, UTC | soc °C before / after | opaque ns_median, ms | premul100 | premul25 |
| --- | --- | --- | --- | --- | --- |
| `before` | 18:39:07 | 37.9 / 39.8 | 138.673 | 145.337 | 83.707 |
| `after` | 18:51:18 | 42.5 / 42.5 | **140.105** | **146.607** | 83.981 |
| `extra` | 18:53:59 | 40.7 / 41.6 | 138.682 | 145.292 | 83.505 |
| `cool` | 19:08:19 | 37.9 / 39.8 | 138.955 | 145.637 | 83.876 |

Presented against bench, `warm` median over the `before` bench: 1.022 (inferred).

## Step, slope and scatter

- **Within a run:** the median of 15 frames after any point differs from that of the 15 before it by at most 0.52 ms
  (0.37 %), and the last 50 frames of a run differ from its first 50 by at most 0.15 ms (inferred). No step.
- **Between runs:** run medians against the `soc` temperature before the run correlate at r = 0.07 over the 26 A73 runs
  (inferred). No slope that can be seen over these 5 °C.
- **Between buffers:** in some runs one destination buffer is faster or slower than the other two, by up to 1.6 ms
  (1.1 %, run `extra-run05`) (inferred). It does not move the run median much. Its cause is not measured.
- **Periods:** see the table; nothing changed. The A73 margin is small, though: the flip came 3.3 to 3.7 ms after the
  commit call returned (median per run, `warm` and `cool`; inferred). A slowdown of 3 % (about 4.3 ms) would likely cost a
  tenth period (inferred, not measured).

## Causes

| Candidate | Finding | Tag |
| --- | --- | --- |
| SoC temperature, 38 to 45 °C | no effect on the presented blend; it also does not order the four bench runs (`after`, the slow one, was 42.5 °C; `extra` and the presented runs around 42 °C were not slow) | inferred |
| CPU clock | excluded for the runs: 2208000 kHz in every 1 Hz sample taken during the A73 presented runs, 2112000 kHz during the A53 runs | observed 2027-01-01 |
| Throttling | excluded: all four cooling devices at state 0 and `scaling_max_freq` unchanged before and after every run and bench; the lowest CPU trip point is 75 °C | observed 2027-01-01 |
| DDR clock | `scmi_clk_ddr` read 2736000000 Hz before and after every run; the SDRAM's refresh rate and temperature are not measured | observed 2027-01-01 |
| The 1.0 % of bench `after` | cause not measured. Where the bench's buffers landed in memory would fit, since buffers also differ within presented runs | inferred |

## Warm-up advice

All inferred from the figures above, for this board at this load and room temperature.

1. **No warm-up is needed.** From a board idling at about 38 °C to one that has run for 19 minutes, the presented in-place
   blend is on one level. No minimum number of runs or temperature has to be reached.
2. Still interleave the modes in rounds and keep an in-place run in each round. Five runs of one mode scatter by about
   0.25 % on the median; call a smaller difference no difference.
3. **Read the temperature around every run.** A reading above 45 °C is outside what this page tested.
4. Do not use a single bench run as the level check: one of four was 1.0 % off. Use the presented in-place run, or
   several bench runs.
5. The direct and shadow modes access memory differently; how they behave with temperature is not measured.

## VERDICT lines, observed 2027-01-01

All 29 runs passed; all lines are in [`verdicts.txt`](blend-warmup-ok3572-c-2027-01-01/verdicts.txt) and in each run's
log. A sample, the other A73 lines being equal to the first two:

```text
warm-run01: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2384 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
cool-run05: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2384 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a53-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
```

The bench prints no `VERDICT`; its logs end `BENCH-END cases=3`.

## End state, observed 2027-01-01

- All three governors read back `schedutil`; every pin has its `RESTORE schedutil ok` line.
- Weston, `weston-keyboard` and `weston-desktop-shell` run again (`DISPLAY-GUARD restored init.d/S49weston active` after
  the smoke run and after each block); `HDMI-A-1` and `DSI-1` are `connected` and `enabled`.
- The temporary directory is removed; no harness, driver or sampler process was left.
- Nothing installed; module list unchanged; no module loaded; same boot (no reboot); no boot, udev or seat setting changed.
- The kernel log grew from 1159 to 1223 lines; the new lines are display mode-set messages of the VOP2, HDMI and DSI drivers.

## Not measured

Temperatures above 45 °C; a cold board after power-on; the SDRAM refresh rate; the picture (no KVM was leased); the direct
and shadow modes; other sizes, formats and cores; a long A53 series.

## Raw files

In [`blend-warmup-ok3572-c-2027-01-01/`](blend-warmup-ok3572-c-2027-01-01/): `warm-run01.log` to `warm-run16.log`,
`a53-run1.log` to `a53-run3.log`, `extra-run01.log` to `extra-run05.log`, `cool-run01.log` to `cool-run05.log`,
`bench-before.log`, `bench-after.log`, `bench-extra.log`, `bench-cool.log`, `verdicts.txt`, and `conditions.txt` (state
around every run, idle readings, 1 Hz samples, snapshots, driver scripts, the script that made the per-run figures, sha256).
