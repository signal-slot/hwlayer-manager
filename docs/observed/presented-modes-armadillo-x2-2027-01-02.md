# Presented composed frames in every blender mode on the Armadillo-X2 (i.MX 8M Plus, LCDIFv3), 2027-01-02

Does a pre-composed frame stop missing refreshes when `DrmBlender` writes it directly or through a heap shadow?
`drm-harness --precompose --blend-mode M --overlay O --frame-records rotate` on `HDMI-A-1` at 1920x1080@60, 960x540
overlay on a 1920x1080 base, 5 interleaved runs of 300 frames per set, Cortex-A53. Plan #506, item `modes-x2`. No code
change.

**A CPU blend is not hardware composition.** This is non-milestone portability and timing evidence and never counts toward M1, M2 or M3.
The page recommends no default mode.

Tags: **observed 2027-01-02** (printed on the board or seen in a KVM still in this session), **inferred** (a subtraction,
ratio, count or statistic over observed values), **read from source**, **not measured**. Every figure in the tables is
observed 2027-01-02, or a statistic of such values (inferred), unless a line says otherwise. Host names, addresses and
serial numbers are left out.

## Result in short

Steady frames: submission 1 (the modeset) is left out. Medians of the 5 run medians; periods from the flip timestamps,
1495 frames per set (inferred from observed 2027-01-02).

| set | what it is | blend ms | refresh periods per frame | against in place, same overlay |
| --- | --- | --- | --- | --- |
| `opinplace` | in place, opaque | 123.350 | 8: all | |
| `opdirect` | direct, opaque | 8.607 | **1: all** | blend 14.3 times faster |
| `pminplace` | in place, premultiplied | 127.894 | 8: 99.1 %, 9: 0.9 % | |
| `pmshadows1` | shadow, mapped overlay (S1), premultiplied | 90.250 | 6: all | blend 1.42 times faster |
| `pmshadows3` | shadow, overlay copied to heap first (S3), premultiplied | 48.731 | 4: all | blend 2.62 times faster |

- **The direct path reaches one period in all 1495 steady frames**: no refresh missed, 60 frames per second instead of 7.5
  (inferred).
- **Neither shadow mode reaches one period with the premultiplied overlay.** S1 gives 10 and S3 gives 15 frames per second,
  in place 7.5 (inferred). S3 misses one period by 36.8 ms, S1 by 78.1 ms.
- No run failed, no frame was dropped, and no frame left its mode: `path=` equals `mode=` in all 7500 `compose` records.
- **The pictures agree**: direct with in place, and S1 and S3 with in place, in KVM stills of each.
- **`flip_seq_diff` reads 2 for a frame of 1 period.** It is one more than the periods in all 7475 steady frames, so it must
  not be read as periods on this board.

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `5faeab2f`, no code changed | observed 2027-01-02 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl; sha256 `897f9aab2408bd2cdf5e36bdbf3155eb06f075614ff1cfd0b00946977ee332c8` on host and board. Newer than the baseline page's binary | observed 2027-01-02 |
| Board, kernel | Armadillo-X2, `6.12.105-0-at`; up for 25 minutes when the session started, not rebooted during it. The kernel version and uptime are the session's record, not in the raw files | observed 2027-01-02 |
| Output | `/dev/dri/card1` (`imx-drm`), `HDMI-A-1`, connector 41, CRTC 37, 1920x1080, `refresh_mhz=60000`. Refresh period 16666.667 us for the tables; the `-metrics.txt` files use its floor, 16666 | observed 2027-01-02 (period inferred) |
| Lease | one-plane kernel lease: primary plane 35, the output's only plane (`overlays=-`) | observed 2027-01-02 |
| Control | control: not possible, none was run. The output has one plane for two layers, and the engine refuses the uncomposed scene with `NoPlane` ([baseline page](presented-compose-armadillo-x2-2027-01-01.md#control), observed 2027-01-01) | see cell |
| Scene | `rotate`: a 960x540 overlay, opaque or premultiplied half-alpha, in a 1920x1080 base. The base is redrawn whole before each commit | read from source |
| Core | **unpinned**: the board has no `taskset`; all four A53 cores share one cpufreq policy | observed 2027-01-02 |
| Display clients | none: no process had a `/dev/dri` node open. Nothing was stopped. `display-guard.sh detect` printed nothing either, but it asks systemd, which this board does not have | observed 2027-01-02 |
| Heap of the modes | `heap_bytes` 8294400 for S1, 16588800 for S3: the capacity for the whole output | observed 2027-01-02 |

Commands, all started by `scripts/presented-modes-board-run.sh` and `scripts/precompose-bench-board-run.sh`:

```sh
# smoke round, 30 frames per mode, in no figure
presented-modes-board-run.sh --harness ./drm-harness --out smoke --device /dev/dri/card1 --cpu 0 --pin-governor --rounds 1 --frames 30
# timed: 5 rounds of the five sets, each round starting one set later
presented-modes-board-run.sh --harness ./drm-harness --out timed --device /dev/dri/card1 --cpu 0 --pin-governor --delay 10
# bench reference, 3 runs
precompose-bench-board-run.sh --harness ./drm-harness --out bench --label bench --runs 3 --cpu 0 --pin-governor -- --device /dev/dri/card1 --sizes 960x540 --paths blend,map,direct,shadow-frame,shadow-frame-copysrc --iterations 50
```

`--cpu 0` only chooses the governor's policy here. Order, UTC (observed 2027-01-02): smoke 08:57:56 to 08:58:10, timed
08:58:27 to 09:09:46, bench 09:09:47 to 09:11:46, still runs 09:12:05 to about 09:14:20. No ssh login was made and no
picture taken during the timed runs, and no sampler ran. The bench script samples once a second, and from about 09:11:00
short ssh logins, 15 s apart, asked whether the bench had ended: they fall into the end of bench run 2 and into run 3.
The medians of run 3 are at most 1.5 % above those of run 1 (`shadow-frame-copysrc`, premultiplied; inferred), and the
comparison below uses the median of the three.

**No warm-up runs were made**, as the [warm-up page of this board](blend-warmup-armadillo-x2-2027-01-01.md) advises. The
level check below agrees with it.

## Conditions

| | before the session | timed runs, before and after each | bench, 1 s samples | end state |
| --- | --- | --- | --- | --- |
| Governor | `ondemand` | `performance` | `performance` | `ondemand` |
| Clock, MHz | 1600 | 1600 in all 50 snapshots | 1600 in all 118 samples | 1600 |
| Temperature soc / cpu, °C | 52 / 54 | 52 to 55 / 54 to 57 | 54 to 55 / 56 to 57 | 55 / 57 |

Clock and temperature inside a timed run are not measured. Throttling state was not read.

### Level in every round

Median in-place blend per run in ms, and its difference from the median of the five (inferred):

| set | round 1 | round 2 | round 3 | round 4 | round 5 |
| --- | --- | --- | --- | --- | --- |
| opinplace | 123.342 (-0.01 %) | 123.486 (+0.11 %) | 123.350 (0.00 %) | 123.329 (-0.02 %) | 123.352 (0.00 %) |
| pminplace | 127.888 (0.00 %) | 127.950 (+0.04 %) | 127.893 (0.00 %) | 127.913 (+0.01 %) | 127.894 (0.00 %) |

One level; no round came near the runbook's 1 % limit, so none was repeated.

## Tables of `presented-modes-table.py`

`python3 -I scripts/presented-modes-table.py --refresh-us 16666.667 <raw directory>`, steady frames. Times in ms: median of
the run medians (lowest to highest run median). The last column is how long after one period, counted from the previous
flip, the commit call returned; negative is in time.

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 123.350 (123.329 to 123.486) | 0.195 (0.193 to 0.197) | 128.844 (128.812 to 129.087) | 8: 1495 | 0 (above 8) | 9: 1495 | 1: 1495 | 0 | 111.347 / 114.443 |
| opdirect | 5 | 1495 | 8.607 (8.607 to 8.610) | 0.140 (0.135 to 0.145) | 12.369 (12.329 to 12.409) | 1: 1495 | 0 (above 1) | 2: 1495 | 1: 1495 | 0 | -3.573 / -1.225 |
| pminplace | 5 | 1495 | 127.894 (127.888 to 127.950) | 0.193 (0.193 to 0.197) | 129.118 (129.089 to 129.123) | 8: 1481, 9: 14 | 14 (above 8) | 9: 1481, 10: 14 | 1: 1495 | 0 | 115.684 / 119.087 |
| pmshadows1 | 5 | 1495 | 90.250 (90.205 to 90.274) | 0.210 (0.209 to 0.212) | 95.758 (95.739 to 95.765) | 6: 1495 | 0 (above 6) | 7: 1495 | 1: 1495 | 0 | 78.064 / 79.076 |
| pmshadows3 | 5 | 1495 | 48.731 (48.643 to 48.804) | 0.210 (0.208 to 0.212) | 62.126 (62.111 to 62.134) | 4: 1495 | 0 (above 4) | 5: 1495 | 1: 1495 | 0 | 36.819 / 39.411 |

### Every run

`missed_vblanks` is the harness's own count over the run.

| run | soc / cpu before, °C | soc / cpu after, °C | governor, MHz before / after | median blend ms | lowest / highest frame ms | periods: frames | dropped | missed_vblanks |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace-run1 | 52 / 54 | 54 / 56 | performance, 1600 / 1600 | 123.342 | 123.204 / 125.242 | 8: 299 | 0 | 2086 |
| opinplace-run2 | 54 / 57 | 54 / 56 | performance, 1600 / 1600 | 123.486 | 123.227 / 126.521 | 8: 299 | 0 | 2086 |
| opinplace-run3 | 54 / 57 | 54 / 56 | performance, 1600 / 1600 | 123.350 | 123.196 / 123.755 | 8: 299 | 0 | 2086 |
| opinplace-run4 | 54 / 57 | 54 / 56 | performance, 1600 / 1600 | 123.329 | 123.189 / 123.720 | 8: 299 | 0 | 2086 |
| opinplace-run5 | 54 / 57 | 54 / 56 | performance, 1600 / 1600 | 123.352 | 123.191 / 123.864 | 8: 299 | 0 | 2086 |
| opdirect-run1 | 53 / 56 | 54 / 56 | performance, 1600 / 1600 | 8.607 | 8.564 / 8.799 | 1: 299 | 0 | 0 |
| opdirect-run2 | 54 / 56 | 54 / 56 | performance, 1600 / 1600 | 8.607 | 8.567 / 8.823 | 1: 299 | 0 | 0 |
| opdirect-run3 | 54 / 57 | 55 / 57 | performance, 1600 / 1600 | 8.610 | 8.568 / 8.762 | 1: 299 | 0 | 0 |
| opdirect-run4 | 54 / 57 | 54 / 57 | performance, 1600 / 1600 | 8.610 | 8.563 / 8.771 | 1: 299 | 0 | 0 |
| opdirect-run5 | 54 / 57 | 54 / 56 | performance, 1600 / 1600 | 8.607 | 8.562 / 10.950 | 1: 299 | 0 | 0 |
| pminplace-run1 | 54 / 56 | 54 / 56 | performance, 1600 / 1600 | 127.888 | 127.707 / 130.832 | 8: 295, 9: 4 | 0 | 2090 |
| pminplace-run2 | 54 / 56 | 54 / 56 | performance, 1600 / 1600 | 127.950 | 127.751 / 130.808 | 8: 295, 9: 4 | 0 | 2090 |
| pminplace-run3 | 54 / 56 | 54 / 56 | performance, 1600 / 1600 | 127.893 | 127.737 / 130.589 | 8: 295, 9: 4 | 0 | 2089 |
| pminplace-run4 | 55 / 57 | 54 / 56 | performance, 1600 / 1600 | 127.913 | 127.738 / 128.796 | 8: 298, 9: 1 | 0 | 2087 |
| pminplace-run5 | 54 / 57 | 54 / 56 | performance, 1600 / 1600 | 127.894 | 127.718 / 128.394 | 8: 298, 9: 1 | 0 | 2087 |
| pmshadows1-run1 | 54 / 56 | 54 / 56 | performance, 1600 / 1600 | 90.205 | 90.063 / 90.809 | 6: 299 | 0 | 1490 |
| pmshadows1-run2 | 54 / 57 | 54 / 56 | performance, 1600 / 1600 | 90.250 | 90.080 / 90.487 | 6: 299 | 0 | 1490 |
| pmshadows1-run3 | 54 / 57 | 54 / 56 | performance, 1600 / 1600 | 90.221 | 90.057 / 90.658 | 6: 299 | 0 | 1490 |
| pmshadows1-run4 | 54 / 57 | 55 / 56 | performance, 1600 / 1600 | 90.274 | 90.116 / 90.647 | 6: 299 | 0 | 1490 |
| pmshadows1-run5 | 54 / 57 | 54 / 56 | performance, 1600 / 1600 | 90.264 | 90.050 / 91.156 | 6: 299 | 0 | 1490 |
| pmshadows3-run1 | 54 / 56 | 54 / 56 | performance, 1600 / 1600 | 48.755 | 48.590 / 51.577 | 4: 299 | 0 | 894 |
| pmshadows3-run2 | 55 / 56 | 54 / 56 | performance, 1600 / 1600 | 48.643 | 48.432 / 49.647 | 4: 299 | 0 | 894 |
| pmshadows3-run3 | 54 / 56 | 54 / 56 | performance, 1600 / 1600 | 48.731 | 48.585 / 50.088 | 4: 299 | 0 | 894 |
| pmshadows3-run4 | 55 / 57 | 54 / 56 | performance, 1600 / 1600 | 48.804 | 48.641 / 49.015 | 4: 299 | 0 | 894 |
| pmshadows3-run5 | 54 / 57 | 54 / 56 | performance, 1600 / 1600 | 48.714 | 48.426 / 48.935 | 4: 299 | 0 | 894 |

`latch_timeouts` is 0 in every run.

### `flip_seq_diff` against time

The sequence number is one higher than the periods between the flip timestamps in every one of the 7475 steady frames,
at 1, 4, 6, 8 and 9 periods ([`periods.md`](presented-modes-armadillo-x2-2027-01-02/periods.md), `Verdict: constant offset 1`; inferred). The
[source reading](../imx8mp-flip-sequence-source.md) predicted this, and named a run at one flip per refresh as the
missing test: 2 would confirm it, 1 refute it. All 1495 direct frames read 2, with flips one period apart. That confirms
it (inferred).

## First frame (modeset)

Submission 1, one value per run, median (lowest to highest). It includes the modeset and is in no other figure.

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 123.467 (123.296 to 123.691) | 13.244 (11.895 to 15.351) | 136.430 (135.213 to 138.445) |
| opdirect | 5 | 8.630 (8.585 to 8.651) | 11.664 (9.656 to 11.869) | 20.042 (18.119 to 20.337) |
| pminplace | 5 | 128.026 (127.941 to 128.233) | 8.789 (4.551 to 10.819) | 136.669 (132.383 to 138.576) |
| pmshadows1 | 5 | 90.405 (90.292 to 90.672) | 9.645 (8.033 to 11.723) | 99.813 (98.252 to 101.980) |
| pmshadows3 | 5 | 48.880 (48.761 to 49.016) | 13.181 (2.286 to 16.221) | 61.749 (50.954 to 65.046) |

The commit without the blend takes 2.3 to 16.2 ms here, against about 0.2 ms in the steady frames.

## Late and dropped frames

| set | dropped | `latch_timeouts` | `missed_vblanks`, 5 runs | frames later than one period | frames later than the set's usual count |
| --- | --- | --- | --- | --- | --- |
| `opinplace` | 0 | 0 | 10430 | 1495 of 1495 | 0 |
| `opdirect` | 0 | 0 | 0 | 0 of 1495 | 0 |
| `pminplace` | 0 | 0 | 10443 | 1495 of 1495 | 14, at 9 periods |
| `pmshadows1` | 0 | 0 | 7450 | 1495 of 1495 | 0 |
| `pmshadows3` | 0 | 0 | 4470 | 1495 of 1495 | 0 |

The 14 late frames of `pminplace`: the commit of a median frame returns 132.34 ms after the previous flip, 1.00 ms before
the 8th refresh. The late ones blended for 128.2 to 130.8 ms (median of the set: 127.9) and returned after 132.86 to
135.75 ms. They come singly and in groups of 3 or 4 neighbouring frames. Why those blends were longer is not measured.
All inferred.

The latest return that still made the 8th refresh was 0.26 ms before it, and the earliest that missed it 0.48 ms before
it. So the cut-off for a commit lies a few tenths of a millisecond before the flip, and is not one sharp value in these
figures (inferred).

## By how much a mode misses one period

The period is 16.667 ms. "Blend alone" is the median blend minus the period: where it is positive, the mode would miss
even without the redraw. "Whole frame" adds the redraw and the rest of the commit call (the `miss` median above). All
inferred.

| set | blend alone ms | whole frame ms | previous flip to commit start, median ms |
| --- | --- | --- | --- |
| `opinplace` | +106.683 | +111.347 | 4.453 |
| `opdirect` | -8.060 | **-3.573 (in time)** | 4.280 |
| `pminplace` | +111.227 | +115.684 | 4.229 |
| `pmshadows1` | +73.583 | +78.064 | 4.249 |
| `pmshadows3` | +32.064 | +36.819 | 4.556 |

- The harness redraws the whole base before each commit. That is most of the 4.2 to 4.6 ms between a flip and the next
  commit, and it is not the blend's cost. So more than one period does not by itself blame the blend.
- **Here the blend alone decides.** In all four modes that miss, it is longer than the period, so no faster redraw would
  bring them to one period at this overlay size.
- **Direct** has 3.57 ms to spare in the median frame. Its slowest frame returned 1.22 ms before the refresh and made it.
- To gain one more period, S3 would have to return 3.49 ms earlier (4 to 3) and S1 11.40 ms earlier (6 to 5), without the
  cut-off.
- The commit call without the blend is 0.14 to 0.21 ms in every set and plays no part.

## Comparison with the in-place baseline

Same board, output, lease, scene, governor and overlay (opaque). The binary is another one, the board has been rebooted
since, and the runs were interleaved with other modes here.

| session | presented in-place blend ms | bench `blend` ms | periods per frame |
| --- | --- | --- | --- |
| [Baseline](presented-compose-armadillo-x2-2027-01-01.md), `perf`, observed 2027-01-01 | 124.129 | 122.815 | 8 |
| [Warm-up page](blend-warmup-armadillo-x2-2027-01-01.md), observed 2027-01-01 | 123.644 | 122.265 | 8 |
| This page, `opinplace`, observed 2027-01-02 | 123.350 | 122.146 | 8 |

This session is 0.6 % below the baseline and 0.2 % below the warm-up page (inferred). The bench moved the same way. The
cause is not measured. It is far below the differences between the modes.

## Comparison with the bench

Same session, governor and pixels (518400), straight after the timed runs, also unpinned. The bench commits nothing and maps its
buffers once, so the map cost is added where `DrmBlender` maps per frame and the path does not include it (read from
source, [`presented-modes-vs-bench.py`](../../scripts/presented-modes-vs-bench-README.md)). Bench figures observed
2027-01-02; sums, differences and ratios inferred.

| group | runs presented / bench | presented blend us | bench case and path | bench us | difference us | ratio | presented pixels | bench covered |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace | 5 / 3 | 123350.0 | 960x540-opaque blend | 122145.9 | +1204.1 | 1.010 | 518400 | 518400 |
| opdirect | 5 / 3 | 8607.0 | 960x540-opaque direct+map | 8659.1 (sum, inferred) | -52.1 | 0.994 | 518400 | 518400 |
| pminplace | 5 / 3 | 127894.0 | 960x540-premul100 blend | 126745.1 | +1148.9 | 1.009 | 518400 | 518400 |
| pmshadows1 | 5 / 3 | 90250.0 | 960x540-premul100 shadow-frame+map | 90235.3 (sum, inferred) | +14.7 | 1.000 | 518400 | 518400 |
| pmshadows3 | 5 / 3 | 48731.0 | 960x540-premul100 shadow-frame-copysrc+map | 48699.1 (sum, inferred) | +31.9 | 1.001 | 518400 | 518400 |

The bench foretells the presented blend within 1 % in every mode. Of the direct mode's 8.6 ms, the bench gives 7.3 ms to
the copy and 1.3 ms to mapping the buffers (inferred).

## Against the predictions

`presented-modes-vs-expectation.py` against the [figures](../drm-blender-modes-expectation.md) written before any run. The
verdicts judge the predictions, not the board.

| set | runs | predicted periods | other possible periods | measured median periods | blend refuted outside ms | measured median blend ms | verdict |
|---|---|---|---|---|---|---|---|
| opinplace | 5 | 8 | none | 8 | 119.3 to 127.9 | 123.350 | as predicted |
| opdirect | 5 | 1 | none | 1 | 7.3 to 9.0 | 8.607 | as predicted |
| pminplace | 5 | 8 | 9 | 8 | 123.8 to 132.7 | 127.894 | as predicted |
| pmshadows1 | 5 | 6 | none | 6 | 87.0 to 94.5 | 90.250 | as predicted |
| pmshadows3 | 5 | 4 | none | 4 | 46.4 to 50.9 | 48.731 | as predicted |

The prediction saw 0.06 ms between the premultiplied in-place frame and the 9th period. It had 1.00 ms in this session,
and 0.9 % of the frames still fell over the edge.

## Picture

One further run per mode, in no timing figure, at the governor as found. The KVM gives a 1920x1080 JPEG. The first capture
after a pause is the previous screen, so two were taken back to back and the second kept. To make a stale picture visible,
the screen before each run differed from the run's own: console, other overlay, or console again. Every kept still shows the
overlay of its own run (observed 2027-01-02).

| still | frames in the run | base bar, screen x | overlay bar, screen x | frame index that draws this |
| --- | --- | --- | --- | --- |
| [`still-opinplace.jpg`](presented-modes-armadillo-x2-2027-01-02/still-opinplace.jpg) | 300 | 176 | 656 | 22 |
| [`still-opdirect.jpg`](presented-modes-armadillo-x2-2027-01-02/still-opdirect.jpg) | 1200 | 63 | 574 | 244 |
| [`still-pminplace.jpg`](presented-modes-armadillo-x2-2027-01-02/still-pminplace.jpg) | 150 | 208 | 688 | 26 |
| [`still-pmshadows1.jpg`](presented-modes-armadillo-x2-2027-01-02/still-pmshadows1.jpg) | 200 | 312 | 792 | 39 |
| [`still-pmshadows3.jpg`](presented-modes-armadillo-x2-2027-01-02/still-pmshadows3.jpg) | 300 | 480 | 960 | 60 |

Frame indexes are inferred from the bar steps (8 px per frame, each bar wrapping at its own layer's width; read from
source). Both bars of each still agree with one index.

Result of `scripts/presented-stills-compare.py` ([`stills-compare.txt`](presented-modes-armadillo-x2-2027-01-02/stills-compare.txt)), which leaves out the
moving bars and a band beside each edge:

| overlay | compared | base mean RGB | overlay mean RGB | edges | verdict |
| --- | --- | --- | --- | --- | --- |
| opaque | `opinplace`, `opdirect` | 19, 41, 126 in both | 194, 8, 29 in both | equal | PASS |
| premultiplied | `pminplace`, `pmshadows1`, `pmshadows3` | 19, 41, 126 in all | 107, 24, 76 in all | equal | PASS |

So in place and the faster modes show the same picture for the same overlay, as far as one JPEG still per mode can show
it. In `still-pmshadows3.jpg` the base's bar shines through the overlay, as a translucent overlay must. No torn bar or
leftover is visible in the stills. Tearing, flicker and differences of a few colour steps are not measured.

## Verdict lines

Observed 2027-01-02. No run failed.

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
pminplace-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2090 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2090 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2089 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2087 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2087 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pmshadows1-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows3-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
still-opinplace: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
still-pminplace: VERDICT rotate PASS 150 frames, 3 buffers per plane, 299 releases in order, 0 dropped, 1184 missed vblanks; composed 150 (layer 1 into layer 0, 77760000 pixels); blend mode in-place (in-place 150)
still-opdirect: VERDICT rotate PASS 1200 frames, 3 buffers per plane, 2399 releases in order, 0 dropped, 0 missed vblanks; composed 1200 (layer 1 into layer 0, 622080000 pixels); blend mode direct (direct 1200)
still-pmshadows1: VERDICT rotate PASS 200 frames, 3 buffers per plane, 399 releases in order, 0 dropped, 990 missed vblanks; composed 200 (layer 1 into layer 0, 103680000 pixels); blend mode shadow-s1 (shadow-s1 200)
still-pmshadows3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
```

The bench prints no verdict; its three runs exited 0 (`bench.DONE`: `status=ok runs_ok=3`).

## End state

Observed 2027-01-02, after the last run:

- Governor read back `ondemand`, as found (`RESTORE ondemand ok`, and again after the clean-up).
- Display clients: none before, none after; no process has a `/dev/dri` node open. `HDMI-A-1` is `connected` and `enabled`,
  and the text console is back on it (seen through the KVM).
- Work directory removed; no harness, driver or bench process left. `/tmp/yakogl-kexec`, which belongs to another project,
  was there before and was not touched.
- Nothing installed, no module loaded (module list identical), no reboot (same boot id); no boot, DRM, udev or seat setting
  changed. The kernel log is identical before and after, 425 lines.

## Raw files

In [`presented-modes-armadillo-x2-2027-01-02/`](presented-modes-armadillo-x2-2027-01-02/): `<set>-run<1..5>.log` with `-metrics.txt` for the five sets; `bench-run<1..3>.log`; `periods.md`;
`still-<set>.log` and `still-<set>.jpg`; `stills-compare.txt`; `conditions.txt` (sha256, preflight, the scripts and commands,
meta, `DONE`, pin and restore files, every snapshot, bench samples, smoke verdicts, end state). Every `.err` file was empty
and is not kept. The console captures are not kept: they show identifiers.

## Not measured

An uncomposed frame (not possible here); a fixed core; the clock and temperature inside a run; the modes with the governor
as found; other overlay sizes and formats; the sharp cut-off of a commit before a flip; why single `pminplace` blends are
longer; whether the new picture, and not only the flip event, appears at the timestamped refresh
([source reading](../imx8mp-flip-sequence-source.md), §5); the picture in any frame but the five stills.
