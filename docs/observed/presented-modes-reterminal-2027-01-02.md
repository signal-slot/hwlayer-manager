# reTerminal CM4 (vc4): presented frames in all blender modes, 2027-01-02

**A CPU blend is not hardware composition.** This is non-milestone portability and timing evidence and never counts toward M1, M2 or M3.

Composed frames really presented on the Seeed reTerminal (Raspberry Pi CM4, BCM2711, Cortex-A72, vc4) in the five mode
and overlay combinations of `DrmBlender`, in one session on a warmed-up board: 5 interleaved runs of 300 frames each, 2
uncomposed controls and the blend bench. Plan #506, item `modes-reterminal`. No code change. This page recommends no
default mode.

Tags: **observed 2027-01-02** (printed on the board in this session, or a statistic of those values), **inferred** (a
subtraction, ratio or conclusion), **read from source**, **not measured**. Where a table has no tag column, the line
above it gives the tag.

## Result in short

960x540 overlay, 518400 pixels per frame, on 1920x1080 at 60 Hz:

| set | mode, overlay | refresh periods per frame | blend, ms | one period reached |
| --- | --- | --- | --- | --- |
| `opinplace` | in place, opaque | 8 | 114.246 | no, misses by 103.18 ms |
| `opdirect` | direct, opaque | **1** | 4.407 | yes, in all 1495 steady frames |
| `pminplace` | in place, premultiplied | 8 | 119.580 | no, misses by 108.53 ms |
| `pmshadows1` | shadow S1 (mapped overlay), premultiplied | 7 | 94.520 | no, misses by 83.61 ms |
| `pmshadows3` | shadow S3 (overlay copied to heap), premultiplied | 2 (3 in 6 frames) | 24.117 | no, misses by 13.27 ms |

- Blend times are medians of the five run medians (observed 2027-01-02). Periods come from flip timestamps (inferred) and
  equal `flip_seq_diff` in every steady frame. The first (modeset) frame is left out.
- **S3 cannot reach one period here whatever the client draws:** its blend alone is longer than one (inferred).
- **S1 misses 6 periods by only 0.27 ms** in the median, and in all 1495 frames (inferred).
- The 6 late frames of S3 are all in one run. Five of them coincide with the board's own daily log rotation ([Late and
  dropped frames](#late-and-dropped-frames)).
- No frame was dropped. No frame used another path than its mode: `path=` equals `mode=` in all 7500 composed frames
  (observed 2027-01-02).
- Every round was on the upper blend level of this board, so none was repeated.
- **The picture is not measured:** the board's KVM refused connections during the whole session ([Picture](#picture)).

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `c45fbbcd`, unchanged | observed 2027-01-02 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl, sha256 `897f9aab…32c8`, the same as in the [Raspberry Pi 4 session](presented-modes-rpi4-2027-01-02.md); equal on host and board, like the scripts ([`conditions.txt`](presented-modes-reterminal-2027-01-02/conditions.txt)) | observed 2027-01-02 |
| Board | Raspberry Pi Compute Module 4 Rev 1.0, kernel `6.12.47+rpt-rpi-v8`; up for 11 minutes when found, not rebooted in the session | observed 2027-01-02 |
| Device, output | `/dev/dri/card0` (`vc4`), `HDMI-A-1`, 1920x1080, `refresh_mhz=60000`. The panel `DSI-1` was not used | observed 2027-01-02 |
| Refresh period R | 1000000000 / 60000 = 16666.7 us; 16666 for the scripts that take an integer | inferred |
| Lease | `lease_check leased_planes=91 engine_planes=91` in the composed runs: the primary plane only | observed 2027-01-02 |
| Controls | `--source master`, planes 91 and 127, nothing composed | observed 2027-01-02 |
| Scene | `rotate`: a 960x540 overlay (opaque, or premultiplied half-alpha) on a 1920x1080 base | read from source; pixels observed 2027-01-02 |
| Shadow memory | `heap_bytes` 8294400 (S1) and 16588800 (S3); 0 in place and direct | observed 2027-01-02 |
| Core | `taskset -c 2` for every harness and bench run | observed 2027-01-02 |
| Display clients | none found, none stopped | observed 2027-01-02 |

```sh
taskset -c 2 ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --source kernel-lease --planes= --precompose --blend-mode <mode> --overlay <overlay> --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --source master --frame-records --frames 300 rotate
```

Order: a 30-frame smoke run of each mode and a control (in no figure here), 5 warm-up runs, the 27 timed runs of
`presented-modes-board-run.sh` (15:26 to 15:37 UTC), then at once three bench runs (until 15:39). The timed runs and the
bench ran detached with nobody logged in. A run's output stayed in memory (`output_held_on=tmpfs`) until the run ended.

The governor can only be written by root here. It was pinned to `performance` once with `sudo` before the smoke run and
restored after the bench. The `--conditions` script is a small wrapper that adds the throttling flags to each snapshot
(printed in `conditions.txt`).

## Conditions

| Item | Before | After | Tag |
| --- | --- | --- | --- |
| Governor | `ondemand` as found, `performance` from the smoke run on | `performance` until after the bench, then `ondemand` (`RESTORE ondemand ok`) | observed 2027-01-02 |
| Clock | 1500000 kHz before every warm-up and timed run | 1500000 kHz after each, and in all 86 one-second samples of the bench | observed 2027-01-02 |
| Temperature | 42.36 °C as found, 43.33 °C before the first timed run | 45.28 °C after the last timed run, 44.79 °C after the bench | observed 2027-01-02 |
| Throttling | `throttled=0x0` as found and before every run | `throttled=0x0` after every run and at the end | observed 2027-01-02 |

Clock and temperature during a timed run: not measured, as no sampler ran.

Every timed run in the order run. Blend is the median `blend_us` without submission 1 (observed 2027-01-02):

| run | start, UTC | temperature before / after, °C | blend, ms |
| --- | --- | --- | --- |
| control-run1 | 15:26:26 | 43.33 / 43.82 | - |
| opinplace-run1 | 15:26:32 | 42.84 / 43.33 | 114.218 |
| opdirect-run1 | 15:27:12 | 44.30 / 43.33 | 4.405 |
| pminplace-run1 | 15:27:17 | 44.30 / 43.82 | 119.559 |
| pmshadows1-run1 | 15:27:57 | 44.79 / 43.33 | 94.556 |
| pmshadows3-run1 | 15:28:32 | 44.30 / 44.79 | 24.117 |
| opdirect-run2 | 15:28:42 | 44.30 / 43.82 | 4.409 |
| pminplace-run2 | 15:28:48 | 45.28 / 44.30 | 119.593 |
| pmshadows1-run2 | 15:29:28 | 44.30 / 44.30 | 94.497 |
| pmshadows3-run2 | 15:30:03 | 44.79 / 44.30 | 24.108 |
| opinplace-run2 | 15:30:13 | 44.79 / 44.79 | 114.246 |
| control-run2 | 15:30:53 | 45.28 / 43.33 | - |
| pminplace-run3 | 15:30:58 | 44.30 / 44.79 | 119.577 |
| pmshadows1-run3 | 15:31:38 | 44.79 / 43.82 | 94.520 |
| pmshadows3-run3 | 15:32:14 | 44.30 / 44.79 | 24.162 |
| opinplace-run3 | 15:32:24 | 44.30 / 44.30 | 114.249 |
| opdirect-run3 | 15:33:04 | 45.28 / 45.76 | 4.407 |
| pmshadows1-run4 | 15:33:09 | 45.28 / 45.28 | 94.512 |
| pmshadows3-run4 | 15:33:44 | 45.28 / 44.30 | 24.086 |
| opinplace-run4 | 15:33:54 | 44.79 / 44.30 | 114.256 |
| opdirect-run4 | 15:34:35 | 43.82 / 45.28 | 4.413 |
| pminplace-run4 | 15:34:40 | 44.79 / 45.28 | 119.580 |
| pmshadows3-run5 | 15:35:20 | 44.79 / 44.79 | 24.123 |
| opinplace-run5 | 15:35:30 | 45.28 / 44.79 | 114.218 |
| opdirect-run5 | 15:36:10 | 44.79 / 45.76 | 4.405 |
| pminplace-run5 | 15:36:15 | 45.28 / 45.76 | 119.601 |
| pmshadows1-run5 | 15:36:56 | 44.79 / 45.28 | 94.524 |

## Blend level of every round

The in-place blend of this board has two levels 1.5 % apart, which follow its warm-up
([warm-up page](blend-warmup-reterminal-2027-01-01.md)). Medians are observed 2027-01-02, the level is inferred.

| round | `opinplace`, ms | `pminplace`, ms | level of the round |
| --- | --- | --- | --- |
| 1 | 114.218 | 119.559 | **upper** |
| 2 | 114.246 | 119.593 | **upper** |
| 3 | 114.249 | 119.577 | **upper** |
| 4 | 114.256 | 119.580 | **upper** |
| 5 | 114.218 | 119.601 | **upper** |

The medians agree within 38 us (`opinplace`) and 42 us (`pminplace`), and the medians of 30-frame pieces show no switch
inside any run ([`derived.txt`](presented-modes-reterminal-2027-01-02/derived.txt), inferred). **No round was repeated.**

**The levels of this binary are 0.6 % lower than those of the warm-up page**: 112.55 and 114.23 ms here, 113.21 and
114.95 ms there, and 110.53 against 111.19 ms in the bench (observed 2027-01-02 and 2027-01-01). That page used an older
binary; whether this is the reason is not measured. The step between the levels is the same 1.5 % (inferred), so the warm-up is
judged by the step and not by the absolute 114.95 ms of the runbook.

**Warm-up**, in-place opaque runs of 300 frames, discarded for every result; logs in
[`warmup/`](presented-modes-reterminal-2027-01-02/warmup/), which the page checker and the table script do not read:

| run | temperature before / after, °C | blend, ms | level |
| --- | --- | --- | --- |
| warmup-run1 | 42.84 / 43.33 | 112.553 | lower |
| warmup-run2 | 41.87 / 41.87 | 114.149 | both, goes up after about 90 frames, with at least one return |
| warmup-run3 | 42.35 / 43.82 | 114.219 | upper |
| warmup-run4 | 43.33 / 43.82 | 114.222 | upper |
| warmup-run5 | 43.82 / 43.33 | 114.239 | upper |

## Steady frames

Output of `presented-modes-table.py --refresh-us 16666.667` ([`table.md`](presented-modes-reterminal-2027-01-02/table.md)). Blend, `flip_seq_diff` and
dropped are observed 2027-01-02; the other columns are subtractions of observed values, inferred. Times are the median of
the run medians (lowest to highest run median).

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 114.246 (114.218 to 114.256) | 0.200 (0.182 to 0.203) | 127.924 (127.888 to 127.942) | 8: 1495 | 0 (above 8) | 8: 1495 | 0: 1495 | 0 | 103.184 / 106.138 |
| opdirect | 5 | 1495 | 4.407 (4.405 to 4.413) | 0.115 (0.110 to 0.123) | 11.284 (11.270 to 11.309) | 1: 1495 | 0 (above 1) | 1: 1495 | 0: 1495 | 0 | -6.760 / -2.712 |
| pminplace | 5 | 1495 | 119.580 (119.559 to 119.601) | 0.192 (0.186 to 0.203) | 127.927 (127.909 to 127.953) | 8: 1495 | 0 (above 8) | 8: 1495 | 0: 1495 | 0 | 108.526 / 115.528 |
| pmshadows1 | 5 | 1495 | 94.520 (94.497 to 94.556) | 0.313 (0.310 to 0.315) | 111.219 (111.205 to 111.233) | 7: 1495 | 0 (above 7) | 7: 1495 | 0: 1495 | 0 | 83.605 / 86.685 |
| pmshadows3 | 5 | 1495 | 24.117 (24.086 to 24.162) | 0.315 (0.309 to 0.316) | 27.839 (27.825 to 27.846) | 2: 1489, 3: 6 | 6 (above 2) | 2: 1489, 3: 6 | 0: 1495 | 0 | 13.266 / 17.217 |

`commit without blend` includes printing the `compose` record (read from source). Flip timestamps and `flip_sequence`
agree in all 8073 steady frames, controls included ([`periods.md`](presented-modes-reterminal-2027-01-02/periods.md), inferred).

**Controls** (nothing composed): 1 period in all 598 steady frames, commit 0.108 ms, commit to flip 15.094 ms
([`summary-control.md`](presented-modes-reterminal-2027-01-02/summary-control.md); commit observed 2027-01-02, the rest inferred). `opdirect`
presents at the same rate as the uncomposed scene.

## First frame (modeset), submission 1

Median over the five runs (lowest to highest), same tags as above. This frame has no `flip_seq_diff`.

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 111.783 (110.436 to 111.816) | 8.267 (6.180 to 14.294) | 117.656 (116.521 to 124.652) |
| opdirect | 5 | 4.303 (4.294 to 4.314) | 12.440 (10.989 to 13.872) | 14.860 (13.759 to 16.738) |
| pminplace | 5 | 117.191 (117.048 to 118.199) | 16.146 (3.064 to 19.724) | 132.650 (118.653 to 134.480) |
| pmshadows1 | 5 | 92.609 (92.468 to 92.897) | 14.830 (2.566 to 16.331) | 105.938 (93.718 to 107.465) |
| pmshadows3 | 5 | 23.739 (23.605 to 24.255) | 10.415 (6.361 to 11.176) | 32.641 (28.565 to 33.911) |

The two controls: commit 18.528 and 14.802 ms (observed 2027-01-02).

## Late and dropped frames

The first column counts frames above the set's most common period count and is inferred; the others are observed 2027-01-02.

| set | late frames | dropped | missed_vblanks, runs 1 to 5 | latch_timeouts |
| --- | --- | --- | --- | --- |
| opinplace | 0 of 1495 | 0 | 2086 / 2086 / 2086 / 2086 / 2086 | 0 |
| opdirect | 0 of 1495 | 0 | 0 / 0 / 0 / 0 / 0 | 0 |
| pminplace | 0 of 1495 | 0 | 2086 / 2086 / 2086 / 2086 / 2086 | 0 |
| pmshadows1 | 0 of 1495 | 0 | 1788 / 1788 / 1788 / 1788 / 1788 | 0 |
| pmshadows3 | 6 of 1495 | 0 | 298 / 298 / 298 / 304 / 298 | 0 |
| control | 0 of 598 | 0 | 0 / 0 | 0 |

A set that always takes 8, 7 or 2 periods misses a refresh with every frame, so `missed_vblanks` is at least 298 x 7,
298 x 6 or 298 x 1 per run; the interval after the first frame is not counted (inferred).

The six late frames of `pmshadows3`, all in run 4 (blend observed 2027-01-02, the rest inferred). Two periods are 33.333 ms:

| submission | commit start, UTC | blend, ms | previous flip to commit return, ms | before the 2nd period's end, ms |
| --- | --- | --- | --- | --- |
| 6 | 15:33:45.0 | 24.540 | 30.768 | 2.57 |
| 20 | 15:33:45.5 | 27.736 | 33.884 | -0.55 |
| 21 | 15:33:45.5 | 26.711 | 33.134 | 0.20 |
| 22 | 15:33:45.6 | 25.958 | 33.762 | -0.43 |
| 25 | 15:33:45.7 | 26.028 | 32.530 | 0.80 |
| 126 | 15:33:49.1 | 24.032 | 29.900 | 3.43 |

- **The first five coincide with the board's daily log rotation.** Its journal shows `logrotate.service` from
  15:33:44.65 to 15:33:45.69, with CUPS stopped and started from 15:33:45.47 on (observed 2027-01-02). The first 30
  frames of this run have a median blend of 24.80 ms, later ones 24.09 ms (observed 2027-01-02). That the rotation made these
  frames late is inferred. It is a fixed daily job of this system, which was left as it is.
- **Submission 126 has no such explanation.** Its blend and commit are as usual, and the journal shows
  no service starting or stopping at that time. Why it flipped a period later: not measured.
- **The commit return alone does not decide a close case.** Submission 6 returned 2.57 ms before the boundary and was late,
  while submission 2 of the same run returned 0.55 ms before it and was on time (inferred).
- The run was kept: both in-place runs of round 4 are within 0.01 % of their set's median, and the runbook
  repeats a round only for the level.

## By how much a mode misses one period

Time from the previous flip to the return of the commit call, over the 1495 steady frames of each set (inferred). To make
the next refresh it has to be below one period, 16.667 ms, less the unknown cut-off.

| set | median, ms | lowest to highest, ms | against one period, median |
| --- | --- | --- | --- |
| opinplace | 119.850 | 117.845 to 122.804 | **misses by 103.18 ms** |
| pminplace | 125.193 | 124.781 to 132.195 | **misses by 108.53 ms** |
| pmshadows1 | 100.272 | 100.006 to 103.352 | **misses by 83.61 ms** |
| pmshadows3 | 29.932 | 29.635 to 33.884 | **misses by 13.27 ms** |
| opdirect | 9.907 | 9.664 to 13.955 | 6.76 ms to spare, 2.71 ms in the worst frame |

A miss is a valid result. **More than one period does not by itself blame the blend: the harness redraws the whole base
before each commit.** The time from flip to commit start holds that redraw (medians of the run medians; blend observed
2027-01-02, the rest inferred):

| set | flip to commit start, ms | blend, ms | rest of the commit, ms |
| --- | --- | --- | --- |
| opinplace | 5.407 | 114.246 | 0.200 |
| opdirect | 5.381 | 4.407 | 0.115 |
| pminplace | 5.405 | 119.580 | 0.192 |
| pmshadows1 | 5.446 | 94.520 | 0.313 |
| pmshadows3 | 5.495 | 24.117 | 0.315 |
| control | 1.572 | - | 0.107 |

- In place, S1 and S3 need more than one period for the blend alone, so a client that draws nothing would not help them
  to one period. S3 would still take 2: with the control's 1.57 ms before the commit it returns about 26.0 ms after the
  flip (inferred).
- **S1 is just above a step.** Six periods are 100.000 ms and the commit returned 100.006 to 103.352 ms after the
  previous flip, so every frame took 7. With a median 0.27 ms shorter plus the unknown cut-off it would take 6 (inferred).
- In place with the opaque overlay would have to return 3.18 ms earlier to take 7 periods, by the time stamps (inferred).

## Against the bench, same pixels, same core, same level

`precompose-bench` ran right after the timed runs, 3 runs of 50 iterations, 43.82 to 46.25 °C; it commits nothing. Output of
`presented-modes-vs-bench.py`; presented and bench times are observed 2027-01-02, differences, ratios and the sum inferred.

| group | runs presented / bench | presented blend us | bench case and path | bench us | difference us | ratio | presented pixels | bench covered |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace | 5 / 3 | 114246.0 | 960x540-opaque blend | 110528.1 | +3717.9 | 1.034 | 518400 | 518400 |
| opdirect | 5 / 3 | 4407.0 | 960x540-opaque direct | 2854.0 | +1553.0 | 1.544 | 518400 | 518400 |
| opdirect, with map | 5 / 3 | 4407.0 | 960x540-opaque direct+map | 4028.8 (sum, inferred) | +378.2 | 1.094 | 518400 | 518400 |
| pminplace | 5 / 3 | 119580.0 | 960x540-premul100 blend | 115811.8 | +3768.2 | 1.033 | 518400 | 518400 |
| pmshadows1 | 5 / 3 | 94520.0 | 960x540-premul100 shadow-frame | 91743.9 | +2776.1 | 1.030 | 518400 | 518400 |
| pmshadows3 | 5 / 3 | 24117.0 | 960x540-premul100 shadow-frame-copysrc | 22547.3 | +1569.7 | 1.070 | 518400 | 518400 |

In place and with S1 the presented frames are 3.0 to 3.4 % slower than the bench; in place the 2027-01-01 session had
the same 3.4 %. With S3 it is 7 %, and with
`direct` 9 % once the mapping is added (inferred). Why: not measured.

**Bench reference**, median of the three `ns_median` in ms, observed 2027-01-02:

| path | opaque | premul100 | premul25 |
| --- | --- | --- | --- |
| `blend` (in place) | 110.528 | 115.812 | 38.570 |
| `direct` | 2.854 | - | - |
| `map` | 1.175 | 1.151 | 1.161 |
| `shadow-frame` (S1) | 85.454 | 91.744 | 36.726 |
| `shadow-frame-copysrc` (S3) | 20.341 | 22.547 | 13.523 |

The parts of S1 and S3 with `premul100`, same tag. The parts are timed apart, so their medians need not add up:

| path | refresh | overlay copy | blend | copy back | whole |
| --- | --- | --- | --- | --- | --- |
| `shadow-frame` (S1) | 4.171 | - | 85.978 | 1.591 | 91.744 |
| `shadow-frame-copysrc` (S3) | 4.139 | 4.225 | 13.000 | 1.304 | 22.547 |

`direct` and `map` were already timed on [2026-12-31](precompose-bench-reterminal-2026-12-31.md), 2.867 and 1.157 ms
with an older binary; the two sessions agree within 0.5 % and 1.6 % (inferred).

## Against the predictions

`presented-modes-vs-expectation.py` against [`drm-blender-modes-expectation.md`](../drm-blender-modes-expectation.md),
written before the runs ([output](presented-modes-reterminal-2027-01-02/vs-expectation.md), inferred). A verdict judges the prediction, not the board:

| set | predicted periods | measured | blend refuted outside, ms | measured, ms | verdict on the prediction |
| --- | --- | --- | --- | --- | --- |
| opinplace | 8 | 8 | 108.0 to 119.3 | 114.246 | as predicted |
| opdirect | 1 | 1 | 2.9 to 4.3 | 4.407 | **refuted** (blend time) |
| pminplace | 8 | 8 | 113.3 to 125.2 | 119.580 | as predicted |
| pmshadows1 | 6, possibly 7 | 7 | 90.2 to 100.8 | 94.520 | possible |
| pmshadows3 | 2 | 2 | 22.4 to 25.8 | 24.117 | as predicted |

S1 was named there as a close case. The prediction had 1.29 ms left before the 7th period; the presented blend is 1.52 ms
longer than its 93.00 ms (inferred). The direct blend is 0.11 ms above the predicted range.

## Picture

**Not measured.** The KVM that captures this board's HDMI output refused the connection when the session started, and its
capture tool did not become available later, also not after the KVM was given back and leased again (observed 2027-01-02). The
lease gives no other way to it. So there is no still of any mode, and nothing here shows that in place and the faster modes put
the same picture on the screen for the same overlay. What the logs show is that every frame wrote the same number of
pixels (155520000 per run) by the path of its mode. That the modes write the same bytes is tested on the host and on a
[virtual device](vkms-blender-modes-2027-01-02.md), not here.

## Verdict lines, observed 2027-01-02

All 27 timed runs exited 0 with an empty stderr; none failed. The bench prints no `VERDICT`; its logs end `BENCH-END cases=40`.

```text
opinplace-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opdirect-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
pminplace-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pmshadows1-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows3-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 304 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
```

## End state, observed 2027-01-02

- Governor read back `ondemand` after the restore and again after the cleanup; `throttled=0x0`; 44.79 °C.
- Display clients as before (none). `HDMI-A-1` and `DSI-1` are `connected` and `enabled`, the DRM state is identical to
  the one before the session, `getty@tty1` is active, system state `running`.
- Work directory removed, nothing of the session left in `/dev/shm`; no harness, driver, bench or sampler process left.
- Nothing installed, no module loaded (same `lsmod` list), no reboot (same boot id); no boot, DRM, udev or seat setting
  changed. Kernel log: 670 lines before and after.
- CUPS was restarted once during the session, by the board's own log rotation.

## Raw files

In [`presented-modes-reterminal-2027-01-02/`](presented-modes-reterminal-2027-01-02/): `<set>-run<1..5>.log` with `-metrics.txt` for the five sets;
`control-run<1..2>.log`; `bench-run<1..3>.log`; `summary-<set>.md` and `summary-control.md`
(`presented-compose-summary.py`); `table.md`; `periods.md`; `vs-bench.md`; `vs-expectation.md`; `derived.txt` (run
order, misses, late frames and pieces of 30 frames, with its script); `warmup/` (discarded runs); `conditions.txt`
(sha256 lists, preflight, smoke verdicts, meta, `DONE`, pin and restore files, every snapshot, bench samples, journal
extract, end state, the session's scripts).

## Not measured

The picture; the modes on the lower blend level; the panel `DSI-1`; other cores, governors, overlay sizes and formats; a
shadow mode with an opaque overlay when presented; an overlay above the shadow's capacity; a client that draws its own
frames instead of the harness's redraw; the latest commit time that still makes a flip.
