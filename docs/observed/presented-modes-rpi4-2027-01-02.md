# Raspberry Pi 4 (vc4): presented frames in all blender modes, 2027-01-02

**A CPU blend is not hardware composition.** This is non-milestone portability and timing evidence and never counts toward M1, M2 or M3.

Composed frames really presented on the Raspberry Pi 4 (BCM2711, Cortex-A72, vc4) in the five mode and overlay
combinations of `DrmBlender`, in one session on a warmed-up board: 5 interleaved runs of 300 frames each, 2 uncomposed
controls and the blend bench. Plan #506, item `modes-rpi4`. No code change. This page recommends no default mode.

Tags: **observed 2027-01-02** (printed on the board in this session, or a statistic of those values), **inferred** (a
subtraction, ratio or conclusion), **read from source**, **not measured**. Where a table has no tag column, the line
above it gives the tag.

## Result in short

**The overlay is 540x540, 291600 pixels per frame**, because the display is 1080x1080. Other boards blend 960x540, 518400
pixels: do not compare times per frame directly.

| set | mode, overlay | refresh periods per frame | blend, ms | one period reached |
| --- | --- | --- | --- | --- |
| `opinplace` | in place, opaque | 5 | 61.957 | no, misses by 52.67 ms |
| `opdirect` | direct, opaque | **1** | 2.435 | yes, in all 1495 steady frames |
| `pminplace` | in place, premultiplied | 5 | 64.701 | no, misses by 55.43 ms |
| `pmshadows1` | shadow S1 (mapped overlay), premultiplied | 4 (5 in 3 frames) | 51.728 | no, misses by 42.56 ms |
| `pmshadows3` | shadow S3 (overlay copied to heap), premultiplied | 2 | 13.472 | no, misses by 4.32 ms |

- Blend times are medians of the five run medians (observed 2027-01-02). Periods come from flip timestamps (inferred) and
  equal `flip_seq_diff` (observed 2027-01-02) in every steady frame. The first (modeset) frame is left out.
- **Every round was on the upper blend level** of this board, about 61.9 ms in place ([Blend level](#blend-level-of-every-round)).
- The S3 blend alone is shorter than one period. About 7.2 ms between the previous flip and the commit, mostly the
  harness redrawing the whole base, take it past one (inferred).
- No frame was dropped and no frame fell back: `path=` equals `mode=` in all 7500 composed frames (observed 2027-01-02).
- The period counts are those predicted before the runs. The blend times of `opdirect` and `pmshadows3` are longer than
  the prediction allowed ([Against the predictions](#against-the-predictions)).
- The picture is not measured: no KVM is listed for this board.

## Set-up

Board model and kernel version are the session's record.

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `9daf23ef`, unchanged | observed 2027-01-02 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl, sha256 `897f9aab…32c8`; equal on host and board, like the scripts ([`conditions.txt`](presented-modes-rpi4-2027-01-02/conditions.txt)) | observed 2027-01-02 |
| Board | Raspberry Pi 4 Model B Rev 1.4, kernel `6.12.62+rpt-rpi-v8`; up for 17 minutes when found, not rebooted in the session | observed 2027-01-02 |
| Device, output | `/dev/dri/card1` (`vc4`), `HDMI-A-1`, 1080x1080, `refresh_mhz=60069` | observed 2027-01-02 |
| Refresh period R | 1000000000 / 60069 = 16647.5 us; 16647 for the scripts that take an integer | inferred |
| Lease | `lease_check leased_planes=89 engine_planes=89` in the composed runs: the primary plane only | observed 2027-01-02 |
| Controls | `--source master`, planes 89 and 125, nothing composed | observed 2027-01-02 |
| Scene | `rotate`: an overlay of half the width and height (opaque, or premultiplied half-alpha), here 540x540, on a 1080x1080 base | read from source; pixels observed 2027-01-02 |
| Shadow memory | `heap_bytes` 4665600 (S1) and 9331200 (S3); 0 in place and direct | observed 2027-01-02 |
| Core | `taskset -c 2` for every harness and bench run | observed 2027-01-02 |
| Display clients | none found, none stopped | observed 2027-01-02 |

```sh
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --precompose --blend-mode <mode> --overlay <overlay> --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source master --frame-records --frames 300 rotate
```

Order: a 30-frame smoke run of each mode and a control (in no figure here), 6 warm-up runs, the 27 timed runs of
`presented-modes-board-run.sh` (08:41 to 08:48 UTC), then at once three bench runs. The timed runs and the bench ran
detached with nobody logged in, and a run's output stayed in memory until the run had ended.

The governor can only be written by root here. It was pinned to `performance` once with `sudo` before the smoke run and
restored after the bench; everything else ran as the normal user. The driver got a small wrapper as its `--conditions`
script, which adds the throttling flags to each snapshot (printed in `conditions.txt`).

## Conditions

| Item | Before | After | Tag |
| --- | --- | --- | --- |
| Governor | `ondemand` as found, `performance` from the smoke run on | `performance` until after the bench, then `ondemand` (`RESTORE ondemand ok`) | observed 2027-01-02 |
| Clock | 1800000 kHz before every warm-up and timed run | 1800000 kHz after each, and in all 129 one-second samples of the bench | observed 2027-01-02 |
| Temperature | 65.73 °C as found, 69.14 °C before the first timed run | 75.47 °C after the last timed run, 74.50 °C after the bench | observed 2027-01-02 |
| Throttling | `throttled=0x0` as found and before every run | `throttled=0x0` after every run and at the end | observed 2027-01-02 |

Clock and temperature during a timed run: not measured, as no sampler ran.

Every timed run in the order run. Blend is the median `blend_us` without submission 1 (observed 2027-01-02):

| run | start, UTC | temperature before / after, °C | blend, ms |
| --- | --- | --- | --- |
| control-run1 | 08:41:02 | 69.14 / 69.63 | - |
| opinplace-run1 | 08:41:07 | 69.14 / 71.58 | 61.948 |
| opdirect-run1 | 08:41:32 | 71.09 / 71.09 | 2.438 |
| pminplace-run1 | 08:41:38 | 72.06 / 71.09 | 64.701 |
| pmshadows1-run1 | 08:42:03 | 71.58 / 72.55 | 51.727 |
| pmshadows3-run1 | 08:42:23 | 73.04 / 72.06 | 13.501 |
| opdirect-run2 | 08:42:33 | 71.58 / 72.06 | 2.436 |
| pminplace-run2 | 08:42:38 | 71.58 / 71.58 | 64.734 |
| pmshadows1-run2 | 08:43:03 | 73.04 / 72.55 | 51.741 |
| pmshadows3-run2 | 08:43:23 | 73.52 / 72.55 | 13.453 |
| opinplace-run2 | 08:43:34 | 73.04 / 73.04 | 61.951 |
| control-run2 | 08:43:59 | 72.55 / 72.06 | - |
| pminplace-run3 | 08:44:04 | 72.06 / 73.52 | 64.692 |
| pmshadows1-run3 | 08:44:29 | 73.04 / 73.04 | 51.737 |
| pmshadows3-run3 | 08:44:49 | 73.04 / 72.55 | 13.472 |
| opinplace-run3 | 08:44:59 | 72.55 / 74.01 | 61.961 |
| opdirect-run3 | 08:45:24 | 73.04 / 73.04 | 2.432 |
| pmshadows1-run4 | 08:45:30 | 73.52 / 73.04 | 51.728 |
| pmshadows3-run4 | 08:45:50 | 72.55 / 73.04 | 13.502 |
| opinplace-run4 | 08:46:00 | 73.52 / 73.52 | 61.957 |
| opdirect-run4 | 08:46:25 | 73.52 / 73.04 | 2.435 |
| pminplace-run4 | 08:46:30 | 73.52 / 74.01 | 64.704 |
| pmshadows3-run5 | 08:46:55 | 74.01 / 73.04 | 13.430 |
| opinplace-run5 | 08:47:05 | 74.50 / 74.01 | 61.970 |
| opdirect-run5 | 08:47:31 | 73.52 / 74.01 | 2.425 |
| pminplace-run5 | 08:47:36 | 74.01 / 74.01 | 64.690 |
| pmshadows1-run5 | 08:48:01 | 73.04 / 75.47 | 51.719 |

## Blend level of every round

The in-place blend of this board has a lower level of about 60.1 ms and an upper one of about 61.9 ms, which follow its
temperature ([drift page](rpi4-blend-drift-2027-01-01.md)). The in-place opaque run of each round shows the level. Times
and temperatures are observed 2027-01-02, the level is inferred.

| round | `opinplace`, ms | `pminplace`, ms | temperature before / after `opinplace`, °C | level of the round |
| --- | --- | --- | --- | --- |
| 1 | 61.948 | 64.701 | 69.14 / 71.58 | **upper** |
| 2 | 61.951 | 64.734 | 73.04 / 73.04 | **upper** |
| 3 | 61.961 | 64.692 | 72.55 / 74.01 | **upper** |
| 4 | 61.957 | 64.704 | 73.52 / 73.52 | **upper** |
| 5 | 61.970 | 64.690 | 74.50 / 74.01 | **upper** |

The five `opinplace` medians are within 22 us (0.04 %), the `pminplace` ones within 44 us (0.07 %) (inferred). **No round
was repeated.** The upper level of the [baseline page](presented-compose-rpi4-2027-01-01.md), 61.955 ms, is the same
within 0.01 % (inferred). The size of the step in the direct and shadow modes: not measured, as no round was on the lower level.

**Warm-up**, in-place opaque runs of 300 frames, discarded for every result; logs in
[`warmup/`](presented-modes-rpi4-2027-01-02/warmup/), which the page checker and the table script do not read:

| run | temperature before / after, °C | blend, ms | level |
| --- | --- | --- | --- |
| warmup-run1 | 66.70 / 66.70 | 60.087 | lower |
| warmup-run2 | 68.17 / 70.11 | 61.936 | upper |
| warmup-run3 | 68.65 / 69.63 | 61.960 | upper |
| warmup-run4 | 70.11 / 70.11 | 61.950 | upper |
| warmup-run5 | 70.11 / 70.11 | 61.963 | upper |
| warmup-run6 | 69.63 / 71.09 | 61.951 | upper |

The blend settled on the upper level from run 2 on. The board read between 68.65 and 70.11 °C until run 5 and 71.09 °C
after the last run. Just before the first timed runs it read 69.14 °C, a little under the 70 °C asked for. Round 1 was on the
upper level all the same, so it was kept.

## Steady frames

Output of `presented-modes-table.py --refresh-us 16647.522`. Blend, `flip_seq_diff` and dropped are observed 2027-01-02;
the other columns are subtractions of observed values, inferred. Times are the median of the run medians (lowest to
highest run median).

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 61.957 (61.948 to 61.970) | 0.201 (0.198 to 0.206) | 76.089 (76.083 to 76.109) | 5: 1495 | 0 (above 5) | 5: 1495 | 0: 1495 | 0 | 52.668 / 59.307 |
| opdirect | 5 | 1495 | 2.435 (2.425 to 2.438) | 0.109 (0.107 to 0.112) | 9.547 (9.534 to 9.566) | 1: 1495 | 0 (above 1) | 1: 1495 | 0: 1495 | 0 | -7.008 / -2.775 |
| pminplace | 5 | 1495 | 64.701 (64.690 to 64.734) | 0.217 (0.207 to 0.225) | 76.089 (76.055 to 76.115) | 5: 1495 | 0 (above 5) | 5: 1495 | 0: 1495 | 0 | 55.431 / 61.737 |
| pmshadows1 | 5 | 1495 | 51.728 (51.719 to 51.741) | 0.306 (0.305 to 0.307) | 59.414 (59.396 to 59.425) | 4: 1492, 5: 3 | 3 (above 4) | 4: 1492, 5: 3 | 0: 1495 | 0 | 42.561 / 48.839 |
| pmshadows3 | 5 | 1495 | 13.472 (13.430 to 13.502) | 0.304 (0.300 to 0.304) | 26.104 (26.092 to 26.124) | 2: 1495 | 0 (above 2) | 2: 1495 | 0: 1495 | 0 | 4.316 / 10.982 |

`commit without blend` includes printing the `compose` record (read from source). Flip timestamps and `flip_sequence`
agree in all 8073 steady frames, controls included ([`periods.md`](presented-modes-rpi4-2027-01-02/periods.md), inferred).

**Controls** (nothing composed): 1 period in all 598 steady frames, commit 0.062 ms, commit to flip 15.377 ms
([`summary-control.md`](presented-modes-rpi4-2027-01-02/summary-control.md); commit observed 2027-01-02, the rest inferred). `opdirect` presents
at the same rate as the uncomposed scene.

## First frame (modeset), submission 1

Median over the five runs (lowest to highest), same tags as above. This frame has no `flip_seq_diff`.

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 61.028 (60.979 to 61.105) | 16.394 (4.586 to 18.243) | 75.725 (64.029 to 77.582) |
| opdirect | 5 | 2.417 (2.391 to 2.437) | 10.952 (6.235 to 12.255) | 11.393 (7.027 to 11.735) |
| pminplace | 5 | 63.758 (63.647 to 63.794) | 16.134 (6.962 to 21.015) | 78.187 (69.057 to 83.097) |
| pmshadows1 | 5 | 51.296 (51.154 to 51.468) | 6.673 (5.598 to 21.682) | 56.291 (55.200 to 71.149) |
| pmshadows3 | 5 | 13.396 (13.365 to 13.816) | 5.884 (4.609 to 20.068) | 17.569 (16.332 to 31.781) |

The two controls: commit 19.519 and 10.161 ms (observed 2027-01-02).

## Late and dropped frames

The first column counts frames above the set's most common period count and is inferred; the others are observed 2027-01-02.

| set | late frames | dropped | missed_vblanks, runs 1 to 5 | latch_timeouts |
| --- | --- | --- | --- | --- |
| opinplace | 0 of 1495 | 0 | 1192 / 1192 / 1192 / 1192 / 1192 | 0 |
| opdirect | 0 of 1495 | 0 | 0 / 0 / 0 / 0 / 0 | 0 |
| pminplace | 0 of 1495 | 0 | 1192 / 1192 / 1192 / 1192 / 1192 | 0 |
| pmshadows1 | 3 of 1495 | 0 | 894 / 895 / 894 / 895 / 894 | 0 |
| pmshadows3 | 0 of 1495 | 0 | 298 / 298 / 298 / 298 / 298 | 0 |
| control | 0 of 598 | 0 | 0 / 0 | 0 |

A set that always takes 5, 4 or 2 periods misses a refresh with every frame, so `missed_vblanks` is at least 298 x 4, 298 x 3
or 298 x 1 per run; the interval after the first frame is not counted (inferred).

The three late frames of `pmshadows1`, and the four on-time ones that came closest to being late (blend observed
2027-01-02, the rest inferred). Four periods are 66.590 ms:

| run, submission | blend, ms | previous flip to commit return, ms | before the 4th period's end, ms | periods |
| --- | --- | --- | --- | --- |
| run 2, 210 | 56.608 | 64.077 | 2.51 | 5 |
| run 3, 2 | 53.337 | 62.936 | 3.65 | 5 |
| run 4, 26 | 58.030 | 65.486 | 1.10 | 5 |
| run 1, 215 | 54.475 | 62.713 | 3.88 | 4 |
| run 3, 12 | 55.809 | 63.242 | 3.35 | 4 |
| run 4, 273 | 56.215 | 63.636 | 2.95 | 4 |
| run 5, 263 | 55.316 | 63.563 | 3.03 | 4 |

All three late frames have a longer blend than usual, and the one in run 3 directly follows the modeset frame. They were
late although the commit call returned before the 4th period's end, so a commit has to return some time before the flip
it aims at (inferred). Where the cut-off lies, and why these blends were longer: not measured.

## By how much a mode misses one period

Time from the previous flip to the return of the commit call, over the 1495 steady frames of each set (inferred). To make
the next refresh it has to be below one period, 16.648 ms, less the unknown cut-off.

| set | median, ms | lowest to highest, ms | against one period, median |
| --- | --- | --- | --- |
| opinplace | 69.315 | 68.940 to 75.954 | **misses by 52.67 ms** |
| pminplace | 72.078 | 71.645 to 78.384 | **misses by 55.43 ms** |
| pmshadows1 | 59.208 | 58.855 to 65.486 | **misses by 42.56 ms** |
| pmshadows3 | 20.963 | 20.664 to 27.630 | **misses by 4.32 ms** |
| opdirect | 9.640 | 9.392 to 13.872 | 7.01 ms to spare, 2.78 ms in the worst frame |

A miss is a valid result. **More than one period does not by itself blame the blend: the harness redraws the whole base
before each commit.** The time from flip to commit start holds that redraw (medians of the run medians, inferred):

| set | flip to commit start, ms | blend, ms | rest of the commit, ms |
| --- | --- | --- | --- |
| opinplace | 7.146 | 61.957 | 0.201 |
| opdirect | 7.100 | 2.435 | 0.109 |
| pminplace | 7.148 | 64.701 | 0.217 |
| pmshadows1 | 7.174 | 51.728 | 0.306 |
| pmshadows3 | 7.188 | 13.472 | 0.304 |
| control | 1.270 | - | 0.062 |

- In place and S1 need several periods for the blend alone.
- S3 does not: blend and commit take 13.77 ms (the median `commit_us`, observed 2027-01-02). With the control's 1.27 ms before the
  commit it would return about 15.0 ms after the flip, 1.6 ms before the period's end (inferred). Whether that makes the
  refresh is not measured; the late frames above returned 1.1 to 3.7 ms before their boundary.
- S1 would have to return 9.27 ms earlier to reach 3 periods, by the time stamps (inferred).

## Against the bench, same pixels, same core, same level

`precompose-bench` ran right after the timed runs, 3 runs of 50 iterations, 73.04 to 75.96 °C; it commits nothing. Its
540x540 in-place blend of 60.353 ms is the upper level of the bench (60.4 ms on the drift page). Output of
`presented-modes-vs-bench.py`; presented and bench times are observed 2027-01-02, differences, ratios and the sum inferred.

| group | runs presented / bench | presented blend us | bench case and path | bench us | difference us | ratio | presented pixels | bench covered |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace | 5 / 3 | 61957.0 | 540x540-opaque blend | 60352.5 | +1604.5 | 1.027 | 291600 | 291600 |
| opdirect | 5 / 3 | 2435.0 | 540x540-opaque direct | 1777.6 | +657.4 | 1.370 | 291600 | 291600 |
| opdirect, with map | 5 / 3 | 2435.0 | 540x540-opaque direct+map | 2331.5 (sum, inferred) | +103.5 | 1.044 | 291600 | 291600 |
| pminplace | 5 / 3 | 64701.0 | 540x540-premul100 blend | 62968.3 | +1732.7 | 1.028 | 291600 | 291600 |
| pmshadows1 | 5 / 3 | 51728.0 | 540x540-premul100 shadow-frame | 49808.7 | +1919.3 | 1.039 | 291600 | 291600 |
| pmshadows3 | 5 / 3 | 13472.0 | 540x540-premul100 shadow-frame-copysrc | 11905.2 | +1566.8 | 1.132 | 291600 | 291600 |

In place the ratio is the 1.026 of the two earlier pages within 0.2 %. The presented frames are slower than the bench in
every mode, by 3 to 4 % in place, with S1 and with `direct` once the mapping is added, and by 13 % with S3 (inferred).
Why: not measured.

**For comparison with other boards**, the same bench runs at 960x540, 518400 pixels (median of the three `ns_median`, observed
2027-01-02). These frames were not presented here:

| case | path | 540x540, ms | 960x540, ms |
| --- | --- | --- | --- |
| opaque | `blend` (in place) | 60.352 | 107.264 |
| opaque | `direct` | 1.778 | 2.857 |
| opaque | `map` | 0.554 | 0.584 |
| premul100 | `blend` (in place) | 62.968 | 111.944 |
| premul100 | `shadow-frame` (S1) | 49.809 | 87.884 |
| premul100 | `shadow-frame-copysrc` (S3) | 11.905 | 20.235 |

## Against the predictions

`presented-modes-vs-expectation.py` against [`drm-blender-modes-expectation.md`](../drm-blender-modes-expectation.md),
written before the runs (inferred). A verdict judges the prediction, not the board:

| set | predicted periods | measured | blend refuted outside, ms | measured, ms | verdict on the prediction |
| --- | --- | --- | --- | --- | --- |
| opinplace | 5 | 5 | 58.6 to 63.8 | 61.957 | as predicted |
| opdirect | 1 | 1 | 1.5 to 2.2 | 2.435 | **refuted** (blend time) |
| pminplace | 5 | 5 | 61.1 to 66.6 | 64.701 | as predicted |
| pmshadows1 | 4 | 4 | 48.4 to 53.2 | 51.728 | as predicted |
| pmshadows3 | 2 | 2 | 11.2 to 12.6 | 13.472 | **refuted** (blend time) |

For these two sets the page scaled 960x540 bench figures by pixel count. Here the 540x540 bench is above that scaling:
`direct` takes 1.778 ms where 2.857 ms scales to 1.607 ms, S3 11.905 ms where 20.235 ms scales to 11.382 ms, and the mapping
time hardly depends on the size (inferred). That explains part of the difference; the rest is the gap between presented
and bench times above.

## Picture

Not measured: no KVM or camera is listed for this board.

## Verdict lines, observed 2027-01-02

All 27 timed runs exited 0 with an empty stderr; none failed. The bench prints no `VERDICT`.

```text
opinplace-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode in-place (in-place 300)
opinplace-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode in-place (in-place 300)
opinplace-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode in-place (in-place 300)
opinplace-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode in-place (in-place 300)
opinplace-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode in-place (in-place 300)
opdirect-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode direct (direct 300)
opdirect-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode direct (direct 300)
opdirect-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode direct (direct 300)
opdirect-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode direct (direct 300)
opdirect-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode direct (direct 300)
pminplace-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode in-place (in-place 300)
pminplace-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode in-place (in-place 300)
pminplace-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode in-place (in-place 300)
pminplace-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode in-place (in-place 300)
pminplace-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode in-place (in-place 300)
pmshadows1-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 895 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 895 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows3-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels); blend mode shadow-s3 (shadow-s3 300)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
```

## End state, observed 2027-01-02

- Governor read back `ondemand` after the restore and again after the cleanup; `throttled=0x0`; 70.11 °C.
- Display clients as before (none). `HDMI-A-1` is `connected` and `enabled`, the DRM state is identical to the one before
  the session (the kernel console's framebuffer on plane 89), `getty@tty1` is active, system state `running`.
- One clock and temperature sampler of the bench script outlived the bench, because the session's own wrapper script hid
  it from the stop signal. It was stopped by hand about 2 minutes later. It had started after the last timed run, so no
  timed run was affected.
- Work directory removed, nothing left in `/dev/shm`; no harness, driver, bench or sampler process left.
- Nothing installed, no module loaded (83 `lsmod` lines, same list), no reboot (same boot id); no boot, DRM, udev or seat
  setting changed. Kernel log: 511 lines before the first run and after the last, identical.

## Raw files

In [`presented-modes-rpi4-2027-01-02/`](presented-modes-rpi4-2027-01-02/): `<set>-run<1..5>.log` with `-metrics.txt` for the five sets; `control-run<1..2>.log`;
`bench-run<1..3>.log`; `summary-<set>.md` and `summary-control.md` (`presented-compose-summary.py`); `table.md`;
`periods.md`; `vs-bench.md`; `vs-expectation.md`; `warmup/` (discarded runs); `conditions.txt` (sha256 lists, preflight,
smoke verdicts, meta, `DONE`, pin and restore files, every snapshot, bench samples, end state, the session's scripts).

## Not measured

The picture; the modes on the lower blend level; the cause of the levels; other cores, governors, overlay sizes and
formats; a 1920x1080 output; a shadow mode with an opaque overlay; an overlay above the shadow's capacity; a client that
draws its own frames instead of the harness's redraw; the latest commit time that still makes a flip.
