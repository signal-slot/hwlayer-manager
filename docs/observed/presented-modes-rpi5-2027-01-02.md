# Raspberry Pi 5 (vc4): presented frames in all blender modes, 2027-01-02

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Composed frames really presented on the Raspberry Pi 5 (BCM2712, Cortex-A76, vc4) in the five mode and overlay
combinations of `DrmBlender`, in one session: 5 interleaved runs of 300 frames each, 2 uncomposed controls, the bench
for the same pixels, and one KVM still per mode. Plan #506, item `modes-rpi5`. No code change. This page recommends no
default mode.

Tags: **observed 2027-01-02** (printed on the board in this session, or a statistic of those values), **inferred** (a
subtraction, ratio or conclusion), **read from source**, **not measured**. Where a table has no tag column, the line
above it gives the tag.

**Recomputed 2027-01-02** (plan #506, item `audit-modes-a`) from the raw logs and `conditions.txt`: the derived figures (tables, run order, periods with R from the `output` record, ratios, misses, bench and prediction tables, stills comparison) and the tags; no figure changed; not recomputable from the raw files: the board description and the KVM's two-capture delay.

## Result in short

| set | mode, overlay | refresh periods per frame | blend, ms | one period reached |
| --- | --- | --- | --- | --- |
| `opinplace` | in place, opaque | 7 | 99.725 | no |
| `opdirect` | direct, opaque | **1** | 1.605 | yes, in all 1495 steady frames |
| `pminplace` | in place, premultiplied | 7 | 100.774 | no |
| `pmshadows1` | shadow S1, premultiplied | 3 | 36.663 | no |
| `pmshadows3` | shadow S3, premultiplied | **1** | 7.819 | yes, in all 1495 steady frames |

- Blend times are medians of the five run medians (observed 2027-01-02); the periods come from flip timestamps (inferred)
  and equal `flip_seq_diff` (observed 2027-01-02) in every steady frame. The first (modeset) frame of each run is left
  out.
- Within each set every steady frame took the same number of periods. No frame was dropped (observed 2027-01-02).
- **No frame fell back:** `path=` equals `mode=` in all 7500 composed frames (observed 2027-01-02).
- In place and the faster modes show the same picture for the same overlay in the stills, within what a JPEG still can
  show ([Picture](#picture)).
- All five sets came out as predicted before the runs ([Against the predictions](#against-the-predictions)).

## Set-up

Board model, operating system and kernel version are the session's record; the raw files do not hold them.

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `e2373c61`, unchanged | observed 2027-01-02 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl; sha256 of the binary and the copied scripts equal on host and board ([`conditions.txt`](presented-modes-rpi5-2027-01-02/conditions.txt)) | observed 2027-01-02 |
| Board | Raspberry Pi 5 Model B, Raspberry Pi OS arm64, kernel `6.18.50+rpt-rpi-2712`, not rebooted | observed 2027-01-02 |
| Device, output | `/dev/dri/card1` (`vc4`), `HDMI-A-1`, 1920x1080, `refresh_mhz=60000` | observed 2027-01-02 |
| Refresh period R | 1000000000 / 60000 = 16666.667 us; 16666 for the scripts that take an integer | inferred |
| Lease | `lease_check leased_planes=83 engine_planes=83` in the composed runs: the primary plane only | observed 2027-01-02 |
| Controls | `--source master`, nothing composed | observed 2027-01-02 |
| Scene | `rotate`: a 960x540 overlay (opaque, or premultiplied half-alpha) on a 1920x1080 base, 518400 pixels blended per frame | read from source; pixels observed 2027-01-02 |
| Shadow memory | `heap_bytes` 8294400 (S1) and 16588800 (S3); 0 in place and direct | observed 2027-01-02 |
| Core | `taskset -c 2` | observed 2027-01-02 |
| Display clients | none before, during or after; `display-guard.sh stop` and `restore` both printed `DISPLAY-GUARD none` | observed 2027-01-02 |

Each composed run, with the mode and overlay of its set, and each control:

```sh
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --precompose --blend-mode <mode> --overlay <overlay> --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source master --frame-records --frames 300 rotate
```

Order: a 30-frame smoke run of each mode (in no figure here), the 27 timed runs of `presented-modes-board-run.sh`
(07:18 to 07:26 UTC, in the order of the table below), three bench runs, then the runs for the stills. The driver ran
detached with nobody logged in, and held each run's output in memory until the run had ended.

**No warm-up**, as the board's [warm-up page](blend-warmup-rpi5-2027-01-01.md) advises. The governor can only be written
by root here, so a small script (`session.sh`, in `conditions.txt`) pinned `performance` once with `sudo`, ran the
driver and the bench as the normal user, and restored it. The smoke run and the stills ran under `ondemand`.

## Conditions

| Item | Before | After | Tag |
| --- | --- | --- | --- |
| Governor | `ondemand` as found, `performance` from just before the first timed run | `performance` until after the bench, then `ondemand` (`RESTORE ondemand ok`) | observed 2027-01-02 |
| Clock | 2400000 kHz before every timed run | 2400000 kHz after every timed run, and in all 52 one-second samples of the bench | observed 2027-01-02 |
| Temperature | 46.85 °C before the first timed run | 47.40 °C after the last, 49.05 °C after the bench | observed 2027-01-02 |
| Throttling | `throttled=0x0` | `throttled=0x0` after the timed runs, after the bench and at the end | observed 2027-01-02 |
| Fan | 0 rpm | 2697 rpm after the timed runs | observed 2027-01-02 |
| `EXT5V` | 5.05 V | 5.05 V after the timed runs, 5.04 V after the bench | observed 2027-01-02 |

Clock and temperature during a timed run: not measured, as no sampler ran. The `throttled` value also holds flags for
events since boot, so 0 at the end excludes one in between (inferred).

Every timed run in the order run; blend is the run's median `blend_us` with submission 1 included (observed 2027-01-02):

| run | start, UTC | temperature before / after, °C | blend_us |
| --- | --- | --- | --- |
| control-run1 | 07:18:17 | 47.95 / 49.05 | - |
| opinplace-run1 | 07:18:22 | 49.60 / 48.50 | 99726 |
| opdirect-run1 | 07:18:58 | 48.50 / 49.05 | 1603 |
| pminplace-run1 | 07:19:03 | 49.05 / 48.50 | 100774 |
| pmshadows1-run1 | 07:19:38 | 49.60 / 49.60 | 36680 |
| pmshadows3-run1 | 07:19:54 | 47.95 / 49.05 | 7819 |
| opdirect-run2 | 07:20:00 | 48.50 / 47.95 | 1606 |
| pminplace-run2 | 07:20:05 | 47.95 / 49.60 | 100774 |
| pmshadows1-run2 | 07:20:41 | 48.50 / 49.05 | 36663 |
| pmshadows3-run2 | 07:20:56 | 49.05 / 50.15 | 7792 |
| opinplace-run2 | 07:21:02 | 47.95 / 49.60 | 99722 |
| control-run2 | 07:21:37 | 49.05 / 49.05 | - |
| pminplace-run3 | 07:21:45 | 48.50 / 48.50 | 100773 |
| pmshadows1-run3 | 07:22:20 | 48.50 / 49.05 | 36651 |
| pmshadows3-run3 | 07:22:36 | 47.40 / 49.05 | 7787 |
| opinplace-run3 | 07:22:41 | 47.95 / 48.50 | 99732 |
| opdirect-run3 | 07:23:17 | 47.95 / 47.40 | 1605 |
| pmshadows1-run4 | 07:23:22 | 48.50 / 47.95 | 36643 |
| pmshadows3-run4 | 07:23:38 | 47.40 / 48.50 | 7829 |
| opinplace-run4 | 07:23:43 | 47.95 / 48.50 | 99723 |
| opdirect-run4 | 07:24:19 | 46.85 / 49.05 | 1606 |
| pminplace-run4 | 07:24:24 | 49.60 / 49.05 | 100776 |
| pmshadows3-run5 | 07:25:00 | 48.50 / 47.95 | 7820 |
| opinplace-run5 | 07:25:05 | 48.50 / 47.95 | 99725 |
| opdirect-run5 | 07:25:41 | 48.50 / 48.50 | 1603 |
| pminplace-run5 | 07:25:46 | 48.50 / 50.15 | 100776.5 |
| pmshadows1-run5 | 07:26:22 | 48.50 / 48.50 | 36665 |

**Level check:** the in-place medians of the five rounds differ by at most 10 us (`opinplace`) and 3.5 us (`pminplace`),
far below the 1 % at which a round has to be repeated (inferred). No round was repeated.

## Steady frames

Output of `presented-modes-table.py --refresh-us 16666.667`. Blend, `flip_seq_diff` and dropped are observed 2027-01-02;
the other columns are subtractions of observed values, inferred. Times are the median of the run medians (lowest to
highest run median).

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 99.725 (99.722 to 99.732) | 0.027 (0.027 to 0.028) | 116.376 (116.375 to 116.377) | 7: 1495 | 0 (above 7) | 7: 1495 | 0: 1495 | 0 | 83.389 / 85.848 |
| opdirect | 5 | 1495 | 1.605 (1.603 to 1.606) | 0.023 (0.023 to 0.023) | 16.384 (16.382 to 16.386) | 1: 1495 | 0 (above 1) | 1: 1495 | 0: 1495 | 0 | -14.756 / -14.324 |
| pminplace | 5 | 1495 | 100.774 (100.773 to 100.777) | 0.027 (0.027 to 0.027) | 116.379 (116.378 to 116.380) | 7: 1495 | 0 (above 7) | 7: 1495 | 0: 1495 | 0 | 84.429 / 87.065 |
| pmshadows1 | 5 | 1495 | 36.663 (36.643 to 36.680) | 0.061 (0.059 to 0.062) | 49.673 (49.665 to 49.676) | 3: 1495 | 0 (above 3) | 3: 1495 | 0: 1495 | 0 | 20.398 / 24.535 |
| pmshadows3 | 5 | 1495 | 7.819 (7.787 to 7.829) | 0.074 (0.073 to 0.075) | 16.329 (16.325 to 16.333) | 1: 1495 | 0 (above 1) | 1: 1495 | 0: 1495 | 0 | -8.434 / -7.809 |

`commit without blend` includes printing the `compose` record. Flip timestamps and `flip_sequence` agree in all 8073
steady frames, controls included; the largest distance from a whole number of periods is 0.04
([`periods.md`](presented-modes-rpi5-2027-01-02/periods.md), inferred).

**Controls** (nothing composed): 1 period in all 598 steady frames, commit 0.017 ms, commit to flip 16.907 ms
([`summary-control.md`](presented-modes-rpi5-2027-01-02/summary-control.md); commit observed 2027-01-02, the rest
inferred). So `opdirect` and `pmshadows3` present at the same rate as the uncomposed scene.

## First frame (modeset), submission 1

Median over the five runs (lowest to highest), same tags as above. No `flip_seq_diff` exists for this frame.

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 98.315 (98.297 to 98.559) | 6.457 (1.021 to 15.312) | 105.635 (99.945 to 114.246) |
| opdirect | 5 | 1.596 (1.593 to 1.691) | 7.338 (2.417 to 16.654) | 9.566 (4.646 to 18.884) |
| pminplace | 5 | 99.332 (99.299 to 99.388) | 14.410 (11.408 to 15.866) | 114.348 (111.339 to 115.858) |
| pmshadows1 | 5 | 36.526 (36.412 to 36.559) | 2.657 (0.733 to 12.785) | 39.685 (37.915 to 49.953) |
| pmshadows3 | 5 | 7.972 (7.913 to 7.993) | 3.709 (0.955 to 13.950) | 12.232 (9.534 to 22.530) |

The two controls: commit 13.900 and 3.899 ms (observed 2027-01-02). Between runs the commit without the blend
varies by 4.5 ms (`pminplace`) to 14.3 ms (`opinplace`); the modeset is the likely cause (inferred).

## Late and dropped frames

| set | frames above the set's usual periods | dropped | missed_vblanks, per run | latch_timeouts |
| --- | --- | --- | --- | --- |
| opinplace | 0 of 1495 | 0 | 1788 | 0 |
| opdirect | 0 of 1495 | 0 | 0 | 0 |
| pminplace | 0 of 1495 | 0 | 1788 | 0 |
| pmshadows1 | 0 of 1495 | 0 | 596 | 0 |
| pmshadows3 | 0 of 1495 | 0 | 0 | 0 |
| control | 0 of 598 | 0 | 0 | 0 |

The first column is inferred, the others observed 2027-01-02. A set at 7 or 3 periods misses a refresh with every frame:
`missed_vblanks` is 298 x 6 = 1788 and 298 x 2 = 596, as the harness leaves out the interval after the first frame
(inferred).

## By how much a mode misses one period

Time from the previous flip to the return of the commit call, over the 1495 steady frames of each set (inferred). To
make the next refresh it has to be below one period, 16.667 ms.

| set | median, ms | lowest to highest, ms | against one period |
| --- | --- | --- | --- |
| opinplace | 100.055 | 99.931 to 102.515 | **misses by 83.39 ms** |
| pminplace | 101.095 | 100.977 to 103.731 | **misses by 84.43 ms** |
| pmshadows1 | 37.065 | 36.877 to 41.202 | **misses by 20.40 ms** |
| pmshadows3 | 8.233 | 8.100 to 8.858 | 8.43 ms to spare, 7.81 ms in the worst frame |
| opdirect | 1.911 | 1.826 to 2.342 | 14.76 ms to spare, 14.32 ms in the worst frame |

- A miss is a valid result. The harness redraws the whole base before each commit, so more than one period does not by
  itself blame the blend. Here the time from flip to commit start, which holds that redraw, is 0.28 to 0.34 ms (median
  per set, inferred), so in the three sets that miss nearly all of the time is the blend.
- S1 would need to be 3.73 ms shorter to reach 2 periods, by the time stamps (inferred).
- `opinplace` is only 0.06 ms above 6 periods (100.000 ms). 258 of its 1495 frames returned earlier than that and still
  took 7, as on the [2026-12-31 page](presented-compose-rpi5-2026-12-31.md), so the real cut-off is before the time stamp
  (inferred). Where exactly: not measured.

## Against the bench, same pixels, same core

`precompose-bench` ran right after the timed runs, same core and governor, 3 runs of 50 iterations; it commits nothing.
Output of `presented-modes-vs-bench.py`. Presented and bench times are observed 2027-01-02, differences, ratios and the
sum inferred.

| group | runs presented / bench | presented blend us | bench case and path | bench us | difference us | ratio | presented pixels | bench covered |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace | 5 / 3 | 99725.0 | 960x540-opaque blend | 98103.9 | +1621.1 | 1.017 | 518400 | 518400 |
| opdirect | 5 / 3 | 1605.0 | 960x540-opaque direct | 1475.6 | +129.4 | 1.088 | 518400 | 518400 |
| opdirect, with map | 5 / 3 | 1605.0 | 960x540-opaque direct+map | 1597.6 (sum, inferred) | +7.4 | 1.005 | 518400 | 518400 |
| pminplace | 5 / 3 | 100774.0 | 960x540-premul100 blend | 99131.6 | +1642.4 | 1.017 | 518400 | 518400 |
| pmshadows1 | 5 / 3 | 36663.0 | 960x540-premul100 shadow-frame | 36247.5 | +415.5 | 1.011 | 518400 | 518400 |
| pmshadows3 | 5 / 3 | 7819.0 | 960x540-premul100 shadow-frame-copysrc | 7859.4 | -40.4 | 0.995 | 518400 | 518400 |

The bench carries over to presented frames within 2 % in every mode, once the mapping time is added to `direct`
(inferred). For in place this is the 1.017 of the two earlier pages. Why the presented in-place blend is slower than the
bench: not measured.

## Against the predictions

`presented-modes-vs-expectation.py` against
[`drm-blender-modes-expectation.md`](../drm-blender-modes-expectation.md), which was written before the runs (inferred):

| set | predicted periods | measured | predicted blend, ms | measured, ms | verdict on the prediction |
| --- | --- | --- | --- | --- | --- |
| opinplace | 7 | 7 | 99.75 | 99.725 | as predicted |
| opdirect | 1 | 1 | 1.57 | 1.605 | as predicted |
| pminplace | 7 | 7 | 100.82 | 100.774 | as predicted |
| pmshadows1 | 3 | 3 | 36.26 | 36.663 | as predicted |
| pmshadows3 | 1 | 1 | 7.83 | 7.819 | as predicted |

## Picture

One still per mode through the board's KVM, each in its own run that is in no timing figure (`still-<set>.log`, governor
`ondemand`, 200 to 1500 frames, 0 dropped). Bar positions are observed 2027-01-02.

| still | overlay | base bar starts at x | overlay bar starts at x | frame index that draws this (inferred) |
| --- | --- | --- | --- | --- |
| [`still-opinplace.jpg`](presented-modes-rpi5-2027-01-02/still-opinplace.jpg) | opaque | 224 | 704 | 28 |
| [`still-opdirect.jpg`](presented-modes-rpi5-2027-01-02/still-opdirect.jpg) | opaque | 1616 | 1167 | 202 |
| [`still-pminplace.jpg`](presented-modes-rpi5-2027-01-02/still-pminplace.jpg) | premultiplied | 288 | 768 | 36 |
| [`still-pmshadows1.jpg`](presented-modes-rpi5-2027-01-02/still-pmshadows1.jpg) | premultiplied | 696 | 1176 | 87 |
| [`still-pmshadows3.jpg`](presented-modes-rpi5-2027-01-02/still-pmshadows3.jpg) | premultiplied | 247 | 758 | 267 |

**Same picture for the same overlay: yes, as far as a still shows it.** `presented-stills-compare.py` prints
`VERDICT: PASS` for `opinplace` with `opdirect`, and for `pminplace`, `pmshadows1` and `pmshadows3` with each other
([`stills-compare.txt`](presented-modes-rpi5-2027-01-02/stills-compare.txt)). The mean colours of base and overlay and
the overlay's edges are equal, with a difference of 0 (observed 2027-01-02). The overlay is red when opaque and dark
purple when premultiplied, where the blue base shows through; `still-pmshadows1.jpg` also shows the base's bar through it.

The comparison leaves out the moving bars and a margin beside them and the edges. A still is one lossy JPEG frame:
differences of a few colour steps, other frames and tearing are not measured.

The KVM returned the picture two captures late, as on [2026-12-31](presented-extra-rpi5-2026-12-31.md): the first two
captures of each run continued the picture from before it. Each kept still is the fourth capture of its run. The older
captures are not kept; two showed the text console with identifiers.

## `STAT` lines, first frame included

Copied from the `-metrics.txt` files (`compose-latch-metrics.py --refresh-us 16666`), in us and, for `flip_seq_diff`, a
count. `blend_us` and `flip_seq_diff` are observed 2027-01-02, the other two inferred.

| log | metric | n | of | median | p95 | max |
|---|---|---|---|---|---|---|
| opinplace-run1 | blend_us | 300 | 300 | 99726 | 99791 | 100032 |
| opinplace-run1 | commit_minus_blend_us | 300 | 300 | 27 | 40 | 15312 |
| opinplace-run1 | commit_to_flip_us | 300 | 300 | 116375.5 | 116447 | 116461 |
| opinplace-run1 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| opinplace-run2 | blend_us | 300 | 300 | 99722 | 99771 | 99967 |
| opinplace-run2 | commit_minus_blend_us | 300 | 300 | 27 | 37 | 3320 |
| opinplace-run2 | commit_to_flip_us | 300 | 300 | 116375 | 116452 | 116464 |
| opinplace-run2 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| opinplace-run3 | blend_us | 300 | 300 | 99732 | 99774 | 102258 |
| opinplace-run3 | commit_minus_blend_us | 300 | 300 | 28 | 35 | 8455 |
| opinplace-run3 | commit_to_flip_us | 300 | 300 | 116377 | 116449 | 116456 |
| opinplace-run3 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| opinplace-run4 | blend_us | 300 | 300 | 99723 | 99771 | 99904 |
| opinplace-run4 | commit_minus_blend_us | 300 | 300 | 27 | 35 | 6457 |
| opinplace-run4 | commit_to_flip_us | 300 | 300 | 116374.5 | 116448 | 116454 |
| opinplace-run4 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| opinplace-run5 | blend_us | 300 | 300 | 99725 | 99768 | 99960 |
| opinplace-run5 | commit_minus_blend_us | 300 | 300 | 27 | 35 | 1021 |
| opinplace-run5 | commit_to_flip_us | 300 | 300 | 116375.5 | 116448 | 116458 |
| opinplace-run5 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| opdirect-run1 | blend_us | 300 | 300 | 1603 | 1611 | 1621 |
| opdirect-run1 | commit_minus_blend_us | 300 | 300 | 23 | 27 | 4258 |
| opdirect-run1 | commit_to_flip_us | 300 | 300 | 16383 | 16456 | 16475 |
| opdirect-run1 | flip_seq_diff | 299 | 300 | 1 | 1 | 1 |
| opdirect-run2 | blend_us | 300 | 300 | 1606 | 1613 | 1691 |
| opdirect-run2 | commit_minus_blend_us | 300 | 300 | 23 | 29 | 12792 |
| opdirect-run2 | commit_to_flip_us | 300 | 300 | 16382 | 16455 | 16468 |
| opdirect-run2 | flip_seq_diff | 299 | 300 | 1 | 1 | 1 |
| opdirect-run3 | blend_us | 300 | 300 | 1605 | 1613 | 1733 |
| opdirect-run3 | commit_minus_blend_us | 300 | 300 | 23 | 28 | 16654 |
| opdirect-run3 | commit_to_flip_us | 300 | 300 | 16384.5 | 16458 | 18884 |
| opdirect-run3 | flip_seq_diff | 299 | 300 | 1 | 1 | 1 |
| opdirect-run4 | blend_us | 300 | 300 | 1606 | 1611 | 1687 |
| opdirect-run4 | commit_minus_blend_us | 300 | 300 | 23 | 27 | 7338 |
| opdirect-run4 | commit_to_flip_us | 300 | 300 | 16386 | 16457 | 16468 |
| opdirect-run4 | flip_seq_diff | 299 | 300 | 1 | 1 | 1 |
| opdirect-run5 | blend_us | 300 | 300 | 1603 | 1612 | 1793 |
| opdirect-run5 | commit_minus_blend_us | 300 | 300 | 23 | 27 | 2417 |
| opdirect-run5 | commit_to_flip_us | 300 | 300 | 16384 | 16457 | 16476 |
| opdirect-run5 | flip_seq_diff | 299 | 300 | 1 | 1 | 1 |
| pminplace-run1 | blend_us | 300 | 300 | 100774 | 100823 | 100943 |
| pminplace-run1 | commit_minus_blend_us | 300 | 300 | 27 | 33 | 13114 |
| pminplace-run1 | commit_to_flip_us | 300 | 300 | 116379 | 116455 | 116468 |
| pminplace-run1 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| pminplace-run2 | blend_us | 300 | 300 | 100774 | 100816 | 100959 |
| pminplace-run2 | commit_minus_blend_us | 300 | 300 | 27 | 32 | 14410 |
| pminplace-run2 | commit_to_flip_us | 300 | 300 | 116378 | 116453 | 116471 |
| pminplace-run2 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| pminplace-run3 | blend_us | 300 | 300 | 100773 | 100824 | 103318 |
| pminplace-run3 | commit_minus_blend_us | 300 | 300 | 27 | 34 | 15592 |
| pminplace-run3 | commit_to_flip_us | 300 | 300 | 116380 | 116456 | 116461 |
| pminplace-run3 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| pminplace-run4 | blend_us | 300 | 300 | 100776 | 100839 | 103328 |
| pminplace-run4 | commit_minus_blend_us | 300 | 300 | 27 | 37 | 15866 |
| pminplace-run4 | commit_to_flip_us | 300 | 300 | 116379 | 116452 | 116457 |
| pminplace-run4 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| pminplace-run5 | blend_us | 300 | 300 | 100776.5 | 100828 | 103354 |
| pminplace-run5 | commit_minus_blend_us | 300 | 300 | 27 | 34 | 11408 |
| pminplace-run5 | commit_to_flip_us | 300 | 300 | 116378.5 | 116452 | 116467 |
| pminplace-run5 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| pmshadows1-run1 | blend_us | 300 | 300 | 36680 | 36874 | 40833 |
| pmshadows1-run1 | commit_minus_blend_us | 300 | 300 | 62 | 74 | 10764 |
| pmshadows1-run1 | commit_to_flip_us | 300 | 300 | 49664.5 | 49751 | 49765 |
| pmshadows1-run1 | flip_seq_diff | 299 | 300 | 3 | 3 | 3 |
| pmshadows1-run2 | blend_us | 300 | 300 | 36663 | 36844 | 37169 |
| pmshadows1-run2 | commit_minus_blend_us | 300 | 300 | 62 | 74 | 12785 |
| pmshadows1-run2 | commit_to_flip_us | 300 | 300 | 49675 | 49744 | 49953 |
| pmshadows1-run2 | flip_seq_diff | 299 | 300 | 3 | 3 | 3 |
| pmshadows1-run3 | blend_us | 300 | 300 | 36651 | 36865 | 37275 |
| pmshadows1-run3 | commit_minus_blend_us | 300 | 300 | 61.5 | 73 | 2560 |
| pmshadows1-run3 | commit_to_flip_us | 300 | 300 | 49673 | 49749 | 49772 |
| pmshadows1-run3 | flip_seq_diff | 299 | 300 | 3 | 3 | 3 |
| pmshadows1-run4 | blend_us | 300 | 300 | 36643 | 36820 | 37345 |
| pmshadows1-run4 | commit_minus_blend_us | 300 | 300 | 59 | 69 | 733 |
| pmshadows1-run4 | commit_to_flip_us | 300 | 300 | 49676 | 49745 | 49759 |
| pmshadows1-run4 | flip_seq_diff | 299 | 300 | 3 | 3 | 3 |
| pmshadows1-run5 | blend_us | 300 | 300 | 36665 | 36832 | 37145 |
| pmshadows1-run5 | commit_minus_blend_us | 300 | 300 | 61 | 72 | 2657 |
| pmshadows1-run5 | commit_to_flip_us | 300 | 300 | 49670.5 | 49751 | 49756 |
| pmshadows1-run5 | flip_seq_diff | 299 | 300 | 3 | 3 | 3 |
| pmshadows3-run1 | blend_us | 300 | 300 | 7819 | 7904 | 8092 |
| pmshadows3-run1 | commit_minus_blend_us | 300 | 300 | 74 | 81 | 13950 |
| pmshadows3-run1 | commit_to_flip_us | 300 | 300 | 16328 | 16411 | 22530 |
| pmshadows3-run1 | flip_seq_diff | 299 | 300 | 1 | 1 | 1 |
| pmshadows3-run2 | blend_us | 300 | 300 | 7792 | 7846 | 7960 |
| pmshadows3-run2 | commit_minus_blend_us | 300 | 300 | 74 | 81 | 3709 |
| pmshadows3-run2 | commit_to_flip_us | 300 | 300 | 16329 | 16408 | 16431 |
| pmshadows3-run2 | flip_seq_diff | 299 | 300 | 1 | 1 | 1 |
| pmshadows3-run3 | blend_us | 300 | 300 | 7787 | 7909 | 8032 |
| pmshadows3-run3 | commit_minus_blend_us | 300 | 300 | 73 | 80 | 955 |
| pmshadows3-run3 | commit_to_flip_us | 300 | 300 | 16332 | 16406 | 16431 |
| pmshadows3-run3 | flip_seq_diff | 299 | 300 | 1 | 1 | 1 |
| pmshadows3-run4 | blend_us | 300 | 300 | 7829 | 7924 | 8257 |
| pmshadows3-run4 | commit_minus_blend_us | 300 | 300 | 75 | 84 | 2260 |
| pmshadows3-run4 | commit_to_flip_us | 300 | 300 | 16324.5 | 16406 | 16412 |
| pmshadows3-run4 | flip_seq_diff | 299 | 300 | 1 | 1 | 1 |
| pmshadows3-run5 | blend_us | 300 | 300 | 7820 | 7881 | 8018 |
| pmshadows3-run5 | commit_minus_blend_us | 300 | 300 | 73 | 79 | 4051 |
| pmshadows3-run5 | commit_to_flip_us | 300 | 300 | 16331 | 16409 | 16416 |
| pmshadows3-run5 | flip_seq_diff | 299 | 300 | 1 | 1 | 1 |

## Verdict lines, observed 2027-01-02

All 27 timed runs exited 0 with an empty stderr; none failed.

```text
opinplace-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opdirect-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
pminplace-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pmshadows1-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 596 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 596 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 596 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 596 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 596 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows3-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
```

## End state, observed 2027-01-02

- Display clients as before (none); `display-guard.sh restore` printed `DISPLAY-GUARD none`. `HDMI-A-1` is `connected`
  and `enabled`, plane 83 shows the kernel console's framebuffer (`fbcon`) again, `getty@tty1` is active.
- Governor read back `ondemand`, `throttled=0x0`, 46.85 °C, system state `running`.
- Work directory and the display state file removed, nothing left in `/dev/shm`; no harness, driver or bench process left.
- Nothing installed, no module loaded (81 `lsmod` lines before and after), no reboot (same boot id); no boot, DRM, udev
  or seat setting changed.
- Kernel log: 588 lines before the first run and after the last, identical.

## Raw files

In [`presented-modes-rpi5-2027-01-02/`](presented-modes-rpi5-2027-01-02/): `<set>-run<1..5>.log` with `-metrics.txt` for
`opinplace`, `opdirect`, `pminplace`, `pmshadows1` and `pmshadows3`; `control-run<1..2>.log`; `bench-run<1..3>.log`;
`summary-<set>.md` and `summary-control.md` (`presented-compose-summary.py`); `table.md`; `periods.md`;
`still-<set>.jpg` with `still-<set>.log`; `stills-compare.txt`; `conditions.txt` (sha256 lists, preflight, smoke run,
`session.sh` and its record, meta, `DONE`, pin and restore files, every snapshot, bench conditions, end state).

## Not measured

Other cores, governors, overlay sizes and formats; DMA-BUF bindings; a shadow mode with an opaque overlay; an overlay
above the shadow's capacity; a client that draws its own frames instead of the harness's redraw; more than 300 timed
frames in a row; temperatures above those listed; the picture of every frame.
