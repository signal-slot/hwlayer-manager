# OK3572-C (RK3572): the in-place blend time did not move with soc-thermal between 37.9 and 41.6 °C, 2027-01-01

On the Raspberry Pi 4 the CPU blend of one frame has [two levels 3 % apart that follow temperature](rpi4-blend-drift-2027-01-01.md).
This page looks for the same on the Forlinx OK3572-C, with the harness, connector, one-plane lease and `performance`
governor of the [presented-compose page of 2026-12-31](presented-compose-ok3572-c-2026-12-31.md). In-place blend only.
Plan #506, item `warmup-ok3572`. No code change.

**A CPU blend is not hardware composition.** This is CPU-blend timing, non-milestone evidence that never counts toward
M1, M2 or M3.

Tags: **observed 2027-01-01** (printed on the board in this session), **inferred** (computed or concluded from observed
figures), **read from source**, **not measured**. Every figure in the tables is observed 2027-01-01 or a statistic of
observed values (inferred).

Two temperatures are used, and each figure names which: **soc** is the `soc-thermal` zone; **hottest** is the highest of
the board's five zones (`soc`, `gpu-npu`, `ddr`, `littlecore`, `bigcore`) in one reading.

## Result in short

- **No step, no slope, no second level.** 21 presented runs on an A73 core have median blend times of 141.460 to
  141.815 ms (observed 2027-01-01), a spread of 0.25 % (inferred). The Pi 4's step would be about 4.2 ms here (inferred).
- In the 1 Hz samples of the presented runs, **soc ran from 37.9 to 41.6 °C** and **hottest from 39.8 to 43.5 °C**
  (observed 2027-01-01). The board did not get warmer than that under this load, so nothing higher was tested.
- **Periods per frame did not change**: 9 on the A73 in all 6279 frames after the modeset, 10 on the A53 in all 897
  (inferred from the observed sequence numbers).
- After a 10-minute cooling idle the runs were on the same level: 141.615 ms median of 5 runs, against 141.695 ms for
  the 16 runs before, 0.06 % less (inferred). The board had cooled little: soc was 37.9 °C before the first run of both.
- **Advice: no warm-up is needed** on this board, in this range ([details](#warm-up-advice)).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Harness | `drm-harness` built from `2a5b52387041`, the commit of the 2026-12-31 page, with `scripts/cross-aarch64.sh`; sha256 `712503b5…18e1`, the same binary as that page, equal on host and board | observed 2027-01-01 |
| Board | factory Buildroot image, Linux 6.12.58 | observed 2027-01-01 |
| Output and lease | `/dev/dri/card0`, `HDMI-A-1`, CRTC 94, 1920x1080, 60 Hz, kernel lease of primary plane 59 only | observed 2027-01-01 |
| Scene | 1920x1080 base, 960x540 opaque overlay | observed 2027-01-01 |
| Pinning | `taskset -c 6` (A73) for `warm`, `cool` and the benches; `taskset -c 0` (A53) for `a53`; the 1 Hz sampler on cpu1 | read from source (driver) |
| Governor | `schedutil` as found and during both idles; `performance` on the pinned core's policy during the blocks | observed 2027-01-01 |
| State as found | up 22 h 52 min, load average 0.00 0.00 0.00; during the first 10-minute idle soc 37.0 to 37.9 °C, hottest 38.8 to 39.8 °C | observed 2027-01-01 |

```sh
drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 --sizes 960x540 --paths blend --iterations 20
```

Order, UTC (observed 2027-01-01):

1. 21:43: a 5-frame smoke run (in no figure).
2. 21:43 to 21:53: first idle, Weston running, `schedutil`, one reading every 30 s.
3. 21:53 to 22:08, Weston stopped: bench `before`, 16 runs `warm`, bench `after`, then, while still warm, 3 runs `a53`.
4. 22:08 to 22:18: cooling idle, as step 2.
5. 22:18 to 22:22, Weston stopped: bench `cool`, 5 runs `cool` on the A73.

## Every run

Submission 1 (the modeset) is left out: each figure is over 299 frames. `soc` and `hottest` are before / after the run.
"Buffers" is the lowest and highest of the three per-destination-buffer medians.

| run | start, UTC | soc °C | hottest °C | median blend ms | buffers, ms | lowest frame | highest frame | periods (frames) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| warm-run01 | 21:53:37 | 37.9 / 38.8 | 39.8 / 41.6 | 141.720 | 141.685 to 141.777 | 141.551 | 142.975 | 9 (299) |
| warm-run02 | 21:54:22 | 38.8 / 39.8 | 41.6 / 41.6 | 141.670 | 141.509 to 141.727 | 141.347 | 142.672 | 9 (299) |
| warm-run03 | 21:55:07 | 39.8 / 39.8 | 41.6 / 41.6 | 141.742 | 141.536 to 141.980 | 141.396 | 143.590 | 9 (299) |
| warm-run04 | 21:55:53 | 39.8 / 39.8 | 41.6 / 42.5 | 141.815 | 141.530 to 142.489 | 141.417 | 142.986 | 9 (299) |
| warm-run05 | 21:56:38 | 39.8 / 39.8 | 42.5 / 42.5 | 141.568 | 141.102 to 141.780 | 140.965 | 142.386 | 9 (299) |
| warm-run06 | 21:57:23 | 39.8 / 39.8 | 42.5 / 42.5 | 141.646 | 141.560 to 141.715 | 141.443 | 142.885 | 9 (299) |
| warm-run07 | 21:58:08 | 39.8 / 40.7 | 42.5 / 42.5 | 141.713 | 141.539 to 141.783 | 141.416 | 142.521 | 9 (299) |
| warm-run08 | 21:58:53 | 40.7 / 40.7 | 42.5 / 42.5 | 141.789 | 141.547 to 142.142 | 141.403 | 143.237 | 9 (299) |
| warm-run09 | 21:59:38 | 40.7 / 40.7 | 43.5 / 42.5 | 141.657 | 141.549 to 141.730 | 141.436 | 142.763 | 9 (299) |
| warm-run10 | 22:00:24 | 40.7 / 40.7 | 42.5 / 42.5 | 141.740 | 141.536 to 141.848 | 141.396 | 143.008 | 9 (299) |
| warm-run11 | 22:01:09 | 40.7 / 40.7 | 43.5 / 43.5 | 141.697 | 141.544 to 141.745 | 141.435 | 143.007 | 9 (299) |
| warm-run12 | 22:01:54 | 40.7 / 40.7 | 43.5 / 43.5 | 141.520 | 141.405 to 141.757 | 141.286 | 142.327 | 9 (299) |
| warm-run13 | 22:02:39 | 40.7 / 41.6 | 43.5 / 43.5 | 141.692 | 141.526 to 141.829 | 141.409 | 144.335 | 9 (299) |
| warm-run14 | 22:03:24 | 41.6 / 40.7 | 43.5 / 43.5 | 141.774 | 141.708 to 141.809 | 141.581 | 142.934 | 9 (299) |
| warm-run15 | 22:04:09 | 40.7 / 40.7 | 43.5 / 43.5 | 141.680 | 141.019 to 141.767 | 140.882 | 142.485 | 9 (299) |
| warm-run16 | 22:04:54 | 40.7 / 41.6 | 43.5 / 43.5 | 141.663 | 141.037 to 141.752 | 140.885 | 144.323 | 9 (299) |
| a53-run1 | 22:05:48 | 40.7 / 40.7 | 43.5 / 42.5 | 147.763 | 147.447 to 147.929 | 147.340 | 150.810 | 10 (299) |
| a53-run2 | 22:06:38 | 40.7 / 40.7 | 42.5 / 42.5 | 147.831 | 147.702 to 147.892 | 147.572 | 148.710 | 10 (299) |
| a53-run3 | 22:07:28 | 40.7 / 40.7 | 42.5 / 42.5 | 147.905 | 147.739 to 148.074 | 147.579 | 149.859 | 10 (299) |
| *cooling idle, 10 min* | 22:08 to 22:18 | 39.8 to 37.9 | 41.6 to 39.8 | - | - | - | - | - |
| cool-run01 | 22:18:31 | 37.9 / 39.8 | 39.8 / 41.6 | 141.622 | 141.514 to 141.682 | 141.375 | 142.457 | 9 (299) |
| cool-run02 | 22:19:16 | 39.8 / 39.8 | 41.6 / 41.6 | 141.460 | 141.432 to 141.499 | 141.292 | 142.502 | 9 (299) |
| cool-run03 | 22:20:01 | 39.8 / 39.8 | 41.6 / 41.6 | 141.537 | 141.489 to 141.557 | 141.348 | 143.841 | 9 (299) |
| cool-run04 | 22:20:46 | 39.8 / 39.8 | 41.6 / 42.5 | 141.635 | 141.432 to 141.778 | 141.291 | 142.372 | 9 (299) |
| cool-run05 | 22:21:31 | 39.8 / 40.7 | 42.5 / 42.5 | 141.615 | 141.426 to 141.810 | 141.288 | 142.657 | 9 (299) |

| Set | Runs | Median of run medians, ms | Lowest and highest run median, ms | soc in 1 Hz samples, °C | hottest in 1 Hz samples, °C |
| --- | --- | --- | --- | --- | --- |
| `warm` (A73) | 16 | 141.695 | 141.520 to 141.815 | 37.9 to 41.6 | 39.8 to 43.5 |
| `a53` | 3 | 147.831 | 147.763 to 147.905 | 39.8 to 40.7 | 42.5 to 43.5 |
| `cool` (A73) | 5 | 141.615 | 141.460 to 141.635 | 37.9 to 40.7 | 40.7 to 42.5 |

The 2026-12-31 page has 141.699 ms (A73) and 147.800 ms (A53); today's `warm` is the same within 0.01 % and today's `a53`
is 0.02 % higher (inferred).

Bench, `blend`, 20 iterations, one run each, on the A73:

| bench | start, UTC | soc °C before / after | hottest °C before / after | opaque ns_median, ms | premul100 | premul25 |
| --- | --- | --- | --- | --- | --- | --- |
| `before` | 21:53:29 | 37.0 / 37.9 | 38.8 / 39.8 | 138.539 | 145.331 | 83.365 |
| `after` | 22:05:40 | 41.6 / 40.7 | 43.5 / 43.5 | 139.188 | 144.939 | 83.972 |
| `cool` | 22:18:22 | 37.0 / 37.9 | 38.8 / 39.8 | 138.776 | 145.638 | 83.738 |

Presented against bench, `warm` median over the `before` bench: 1.023 (inferred).

## Step, slope and scatter

- **Within a run:** the median of 15 frames after any point differs from that of the 15 before it by at most 0.46 ms
  (0.32 %), and the last 50 frames of a run differ from its first 50 by at most 0.12 ms (inferred). No step.
- **Between runs:** over the 21 A73 runs, run medians against soc before the run correlate at r = 0.17 (inferred). soc
  before those runs spans 37.9 to 41.6 °C, about 3.7 °C; no slope can be seen over that.
- **Between buffers:** in some runs one destination buffer is faster or slower than the other two, by up to 0.96 ms
  (0.68 %, run `warm-run04`) (inferred). Its cause is not measured.
- **Periods:** see the run table; nothing changed. The A73 margin is small, though: the flip came 3.4 to 3.7 ms after
  the commit call returned (median per run, `warm` and `cool`; inferred). A slowdown of 3 % (about 4.3 ms) would likely
  cost a tenth period (inferred, not measured).

## Causes

| Candidate | Finding | Tag |
| --- | --- | --- |
| Temperature (soc 37.9 to 41.6 °C) | no effect seen on the presented blend | inferred |
| CPU clock | excluded for the runs: 2208000 kHz in every 1 Hz sample of the A73 presented runs, 2112000 kHz in those of the A53 runs | observed 2027-01-01 |
| Throttling | excluded: all four cooling devices at state 0 and `scaling_max_freq` unchanged in every reading before and after the runs and benches | observed 2027-01-01 |
| Trip points | the lowest trip point of the five zones is a passive one at 75 °C (`littlecore`) | observed 2027-01-01 |
| DDR clock | `scmi_clk_ddr` read 2736000000 Hz in every reading before and after the runs and benches; the SDRAM's refresh rate and temperature are not measured | observed 2027-01-01 |

The bench moved between its three runs by up to 0.73 % on one case (`premul25`) and in different directions per case
(inferred). Its cause is not measured.

## Warm-up advice

All inferred from the figures above, for this board at this load and room temperature.

1. **No warm-up is needed.** From the idle board (soc 37.0 to 37.9 °C) through 15 minutes of runs, the presented
   in-place blend is on one level. No minimum number of runs or temperature has to be reached.
2. Still interleave the modes in rounds and keep an in-place run in each round. The A73 run medians scatter by about
   0.25 % from lowest to highest; call a smaller difference no difference.
3. **Read all five zones around every run.** A soc reading above 41.6 °C, or a hottest reading above 43.5 °C, is outside
   what this page tested.
4. Do not use a single bench run as the level check. Use the presented in-place run, or several bench runs.
5. The direct and shadow modes access memory differently; how they behave with temperature is not measured.

## VERDICT lines, observed 2027-01-01

The 24 runs of 300 frames and the smoke run of 5 frames passed; all 25 lines are in
[`verdicts.txt`](blend-warmup-ok3572-c-2027-01-01/verdicts.txt) and in each run's log. A sample:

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
- The temporary directory is removed; no harness or sampler process was left.
- Nothing installed; module list unchanged; same boot (no reboot); no boot, udev or seat setting changed.
- The kernel log grew from 1223 to 1271 lines; the new lines are display mode-set messages of the VOP2, HDMI and DSI
  drivers.

## Not measured

soc above 41.6 °C or hottest above 43.5 °C; a cold board after power-on; the SDRAM refresh rate; the picture (no KVM was
leased); the direct and shadow modes; other sizes, formats and cores; a long A53 series.

## Raw files

In [`blend-warmup-ok3572-c-2027-01-01/`](blend-warmup-ok3572-c-2027-01-01/): `warm-run01.log` to `warm-run16.log`,
`a53-run1.log` to `a53-run3.log`, `cool-run01.log` to `cool-run05.log`, `smoke.log`, `bench-before.log`,
`bench-after.log`, `bench-cool.log`, `verdicts.txt`, and `conditions.txt` (first login, end state, idle readings, state around every run, 1 Hz
samples, snapshots, driver scripts, the script that made the per-run figures, sha256).
