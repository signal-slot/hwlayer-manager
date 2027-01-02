# Armadillo-X2 (i.MX 8M Plus): does the in-place blend time move with temperature? 2027-01-01

On the Raspberry Pi 4 the CPU blend of one frame has [two levels about 3 % apart that follow the board's
temperature](rpi4-blend-drift-2027-01-01.md). This page asks the same of the Armadillo-X2, so that a later comparison of
blender modes on it knows how to warm up. In-place path only (the harness default). Plan #506, item `warmup-x2`. No code
change.

**This is CPU-blend timing. A CPU blend is not hardware composition; this is non-milestone evidence and never counts
toward M1, M2 or M3.**

Tags: **observed** (printed on the board on 2027-01-01, just past midnight UTC for the last runs, or a statistic of those
values), **inferred**, **read from source**, **not measured**. Figures in the tables and log excerpts are observed
2027-01-01 unless tagged otherwise.

## Result in short

- **No effect in the range reached, 50 to 53 °C (soc) / 52 to 56 °C (cpu).** The median blend of all 15 runs is between
  123624 and 123708 us, 0.07 % apart (inferred). There is no step and no slope.
- The bench agrees: 122.400, 122.265 and 122.237 ms before the runs, after them and after cooling.
- **8 refresh periods in all 4485 steady frames** (inferred from the flip timestamps).
- **The board did not get warmer than that** under this load, and idle it sits only about 3 °C lower.
- **This session is 0.5 ms (0.4 %) faster than the [baseline page](presented-compose-armadillo-x2-2027-01-01.md)** in the
  presented blend and in the bench, at about the same temperature. That is more than the 0.06 ms the premultiplied
  prediction leaves to the 9th period.
- **Advice: no warm-up is needed.**

## Set-up

As on the [baseline page](presented-compose-armadillo-x2-2027-01-01.md): `/dev/dri/card1` (`imx-drm`), `HDMI-A-1`
1920x1080 at 60 Hz, R = 16666 us, one-plane kernel lease (`leased_planes=35 engine_planes=35`), 960x540 opaque overlay
on a 1920x1080 base, `performance`, **unpinned** as there (the board has no `taskset`; one cpufreq policy covers all
four cores).

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `a4aff263`, `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; sha256 `cb53e313…0126`, equal on host and board. A newer binary than the baseline's (`712503b5…`) | observed 2027-01-01 |
| State as found | up for about 14 minutes by `uptime` (someone had rebooted it since the baseline session, inferred), load 0.02, `ondemand`, soc / cpu 50 / 53 °C, no display client. The uptime, this load and this pair are not in the raw files; the session's start snapshot there reads 50 / 52 °C, load 0.09 | observed 2027-01-01 |
| Governor | `ondemand` as found and in both idles; `performance` for every bench and run | observed 2027-01-01 |
| Logs | held in memory: the harness output through a pipe, then written to `/dev/shm` | read from the driver |
| Sampler | one reading every 5 s during benches and runs (the baseline had none) | read from the driver |

```sh
./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
./drm-harness precompose-bench --device /dev/dri/card1 --sizes 960x540 --paths blend
```

Order (23:30 to 00:02 UTC): 10 minutes idle, pin, `bench-a`, 10 runs back to back, `bench-b`, restore `ondemand`,
10 minutes idle, pin, `bench-c`, 5 runs, restore. The board was not heated by other means. All 15 runs and 3 bench runs
exited 0 with an empty stderr.

## Every run

Median, first 50 and last 50 are `blend_us` over submissions 2 to 300, its first 50 and its last 50 (rounded half up).
Periods are from the flip timestamps ([`periods.md`](blend-warmup-armadillo-x2-2027-01-01/periods.md),
`scripts/presented-periods.py`; `flip_seq_diff` reads one more in every frame, as on the baseline page).

| run | start, UTC | soc / cpu before, °C | soc / cpu after, °C | soc, 5 s samples during | median blend_us | first 50 | last 50 | periods per frame |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| warm-run01 | 23:40:58 | 52 / 55 | 52 / 55 | 52 | 123645 | 123669 | 123640 | 8 in 299 |
| warm-run02 | 23:41:39 | 53 / 55 | 52 / 55 | 52 to 53 | 123628 | 123623 | 123624 | 8 in 299 |
| warm-run03 | 23:42:19 | 53 / 56 | 53 / 55 | 52 to 53 | 123658 | 123650 | 123667 | 8 in 299 |
| warm-run04 | 23:43:00 | 53 / 56 | 53 / 55 | 53 | 123654 | 123635 | 123656 | 8 in 299 |
| warm-run05 | 23:43:41 | 53 / 56 | 53 / 55 | 53 | 123637 | 123762 | 123617 | 8 in 299 |
| warm-run06 | 23:44:22 | 53 / 56 | 53 / 55 | 53 | 123657 | 123655 | 123650 | 8 in 299 |
| warm-run07 | 23:45:02 | 53 / 56 | 53 / 55 | 53 | 123642 | 123725 | 123659 | 8 in 299 |
| warm-run08 | 23:45:43 | 53 / 56 | 53 / 55 | 53 | 123667 | 123675 | 123668 | 8 in 299 |
| warm-run09 | 23:46:24 | 53 / 56 | 53 / 55 | 53 | 123630 | 123658 | 123629 | 8 in 299 |
| warm-run10 | 23:47:05 | 53 / 56 | 53 / 55 | 53 | 123642 | 123616 | 123608 | 8 in 299 |
| *cooling, 10 min under `ondemand`, then `bench-c`* | | | | | | | | |
| cool-run1 | 23:58:52 | 52 / 55 | 52 / 54 | 52 | 123624 | 123805 | 123601 | 8 in 299 |
| cool-run2 | 23:59:33 | 53 / 55 | 52 / 54 | 52 | 123641 | 123642 | 123655 | 8 in 299 |
| cool-run3 | 00:00:13 | 53 / 55 | 53 / 55 | 52 to 53 | 123658 | 123860 | 123625 | 8 in 299 |
| cool-run4 | 00:00:54 | 53 / 55 | 52 / 55 | 52 to 53 | 123639 | 123646 | 123630 | 8 in 299 |
| cool-run5 | 00:01:35 | 53 / 56 | 52 / 55 | 52 to 53 | 123708 | 123809 | 123655 | 8 in 299 |

| Set | Runs | Median of run medians, us | Lowest and highest run median, us |
| --- | --- | --- | --- |
| warm | 10 | 123644 | 123628 to 123667 |
| after cooling | 5 | 123641 | 123624 to 123708 |

## Bench, 960x540 opaque `blend`, 100 iterations

| Bench | When | soc / cpu before, °C | soc / cpu after, °C | ns_median, ms |
| --- | --- | --- | --- | --- |
| `bench-a` | after the first idle | 50 / 52 | 52 / 54 | 122.400 |
| `bench-b` | after the 10 runs | 53 / 56 | 53 / 55 | 122.265 |
| `bench-c` | after cooling | 50 / 52 | 52 / 54 | 122.237 |

Presented over bench: 123.644 / 122.265 = 1.011 (inferred), the baseline page's ratio.

## Temperature, clock, throttling

| Item | Value |
| --- | --- |
| First idle, 21 readings 30 s apart | soc 50 to 51 °C, cpu 51 to 53 °C |
| Benches and runs, 5 s samples | soc 50 to 53 °C, cpu 52 to 56 °C |
| Second idle, 21 readings | from 53 / 56 to 50 / 52 °C, there after 3.5 minutes |
| Clock | 1600000 kHz in all 143 samples during benches and runs |
| Throttling | `cooling_device0` (`cpufreq-cpu0`) `cur_state` 0 in every sample; the passive trip point is 105 °C (not in the raw files) |

Clock and temperature between two samples: not measured. Ambient temperature: not measured.

## Steps and slopes

No step that stays, and no slope. For every run the difference between the median of 15 frames before and 15 frames after
each submission was taken (`maxstep15` in [`rows.txt`](blend-warmup-armadillo-x2-2027-01-01/rows.txt)); the largest is
292 us (`warm-run07`), against about 1800 us for the Pi 4's step.

There are small excursions of about 0.2 ms that last tens of frames. `cool-run3` starts with four blocks of 30 frames
near 123.85 ms and then stays near 123.62 ms, at an unchanged temperature reading; `cool-run5`, the highest run median,
has such blocks too, and `warm-run05` has one at its start (inferred from `blend_us`). They are not tied to the order of
the runs or to temperature. Their cause is not measured.

## Margin to the 9th period

The [predictions](../drm-blender-modes-expectation.md) put the in-place frame with the premultiplied overlay 0.06 ms
below the step from 8 to 9 periods. This session drew the opaque overlay only, so that frame is not measured here. What
it shows about the scale of 0.06 ms, with "return" the time from the previous flip to the commit's return:

| Value, opaque overlay | ms | Tag |
| --- | --- | --- |
| Run medians of return, 15 runs | 128.264 to 128.437 | inferred |
| Baseline page, median of its `performance` set | 128.69 | inferred there |
| Presented blend, this session / baseline | 123.644 / 124.129 | observed, ratio inferred |
| Bench `blend`, this session / baseline | 122.265 / 122.815 | observed 2027-01-01 |
| Least margin of one frame to the 8th flip (`warm-run05`) | 1.98 | inferred |

Both the spread between runs (0.17 ms) and the difference between sessions (about 0.5 ms) are larger than 0.06 ms. So the
count for the premultiplied frame cannot be foretold from the baseline figures, and a mix of 8 and 9 or either count
alone would all be unsurprising (inferred).

## What the data excludes

| Candidate | Finding | Tag |
| --- | --- | --- |
| A temperature-dependent blend level between 50 / 52 and 53 / 56 °C | no: 15 runs within 84 us | inferred |
| A warm-up transient after a 10 minute idle | none: `warm-run01` and `cool-run1` are on the level | inferred |
| Drift with time or number of runs (10 back to back) | no | inferred |
| Throttling or a lower clock | none seen | observed 2027-01-01 |
| Temperature as the cause of the 0.5 ms against the baseline | unlikely: that session read soc 52 to 54 °C, this one 50 to 53 °C | inferred |

Candidates for the 0.5 ms that this session cannot separate (inferred, none tested): the different binary (code layout),
the reboot in between (memory placement). Whether the board has another level above 53 / 56 °C is not measured.

## Warm-up advice

1. **No warm-up is needed** for in-place timing on this board: the first run after an idle is already at the level
   (inferred). No throwaway run and no target temperature.
2. Read temperature, clock and `cooling_device0` around every run. This page covers soc 50 to 53 °C; above about 58 °C
   it says nothing (a suggested margin, inferred).
3. Compare modes **within one session and one binary**, interleaved. Do not set an in-place figure against another
   session's to better than about 0.5 ms (inferred from one pair of sessions).
4. One in-place run per round is still a cheap check of the level. How the direct and shadow modes respond to temperature
   is not measured.

## Verdict lines, observed 2027-01-01 and 2027-01-02

All 15 are in [`verdicts.txt`](blend-warmup-armadillo-x2-2027-01-01/verdicts.txt). A sample:

```text
warm-run01: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run10: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
cool-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
cool-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
```

The bench prints no `VERDICT`; its logs end `BENCH-END cases=3`.

## End state, observed 2027-01-02

- **Governor read back `ondemand`** (`RESTORE ondemand ok`, and again after the clean-up).
- Display clients: none had a `/dev/dri` node open before or after, nothing was stopped. `HDMI-A-1` `connected` and
  `enabled`.
- Temporary directories in `/var/tmp` and `/dev/shm` removed; no harness or driver process left. A `/tmp/yakogl-kexec`
  directory of another project was there at the start and was not touched.
- Nothing installed, no module loaded (module list identical), no reboot during the session (same boot id), no boot, DRM,
  udev or seat setting changed. Kernel log: 425 lines before the first run and after the last, identical.

## Raw files

In [`blend-warmup-armadillo-x2-2027-01-01/`](blend-warmup-armadillo-x2-2027-01-01/): `warm-run01.log` to
`warm-run10.log`, `cool-run1.log` to `cool-run5.log`, `bench-a.log` to `bench-c.log`, `verdicts.txt`, `conditions.txt`
(snapshots around every bench and run, sha256, kernel log comparison, end state, driver and analysis scripts),
`idle.txt`, `samples.txt`, `rows.txt`, `periods.md`.

## Not measured

A temperature above 53 / 56 °C; a start from a cold board; ambient temperature; the premultiplied overlay; the direct and
shadow modes; a fixed core; the picture (no still was taken).
