# Luna SL1680: presented composed frames in all blender modes, observed 2027-01-02

What a presented frame costs on the Toradex Luna SL1680 (Synaptics SL1680, 4x Cortex-A73) in each mode of `DrmBlender`:
in place and direct with an opaque overlay; in place, shadow S1 and shadow S3 with a premultiplied one. 5 interleaved
runs of 300 frames per set. Plan #506, item `modes-sl1680`. No code change.

**A CPU blend is not hardware composition.** This is non-milestone portability and timing evidence and never counts
toward M1, M2 or M3. The page recommends no default mode.

Tags: **observed 2027-01-02** (printed on the board, or a statistic of those values), **inferred** (a subtraction
between records, a ratio or a conclusion), **read from source**, **not measured**. Board identifiers are left out.

**Recomputed 2027-01-02** (plan #506, item `audit-modes-a`) from the raw logs and `conditions.txt`: the derived figures (tables, run order, periods with R from the `output` record, misses, bench and prediction tables, stills comparison) and the tags; changed: `commit to flip ms` in the per-run table (15 rows) and the first-frame table (14 rows), 0.001 ms too high (rounded to nearest instead of down); not recomputable: the ages of the stills.

## Result in short

| set | mode, overlay | blend ms | refresh periods per frame |
| --- | --- | --- | --- |
| `opinplace` | in place, opaque | 117.358 | 8 in 1495 of 1495 frames |
| `opdirect` | direct, opaque | 11.058 | **1 in 1494 of 1495 frames**, 2 in one |
| `pminplace` | in place, premultiplied | 123.299 | 8 in 1495 of 1495 |
| `pmshadows1` | shadow S1, premultiplied | 83.659 | 6 in 1495 of 1495 |
| `pmshadows3` | shadow S3, premultiplied | 23.123 | 2 in 1495 of 1495 |

Blend times are medians of five run medians, submission 1 left out (observed 2027-01-02); periods are inferred from flip
timestamps.

- **Direct is the only mode that reaches one refresh period here**, with a median of 1.05 ms to spare (inferred).
- S3 misses one period by 11.29 ms, S1 by 71.79 ms, in place by 105.39 ms (opaque) and 111.32 ms (premultiplied)
  (medians, inferred).
- No frame fell back: `path=` equals `mode=` in all 7500 composed frames. 0 dropped frames, 0 latch timeouts (observed
  2027-01-02).
- In the KVM stills, direct shows the same picture as in place for the opaque overlay, and S1 and S3 the same as in place
  for the premultiplied one (observed 2027-01-02, one frame each).

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source | `e2373c61`, no change to harness, engine or scripts | observed 2027-01-02 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl, sha256 `897f9aab2408bd2cdf5e36bdbf3155eb06f075614ff1cfd0b00946977ee332c8`; binary and scripts equal on host and board | observed 2027-01-02 |
| Board | Toradex Luna SL1680, Common Torizon OS, kernel `6.12.11`, up since 2026-12-25 before and after | observed 2027-01-02 |
| Device, output | `/dev/dri/card0` (`synaptics`), HDMI-A-1, 1920x1080, `refresh_mhz=60000`; R = 16666 us | observed 2027-01-02; R inferred |
| Lease | `--source kernel-lease --planes=`: primary plane 40 alone, `assigned=1 planes=40` | observed 2027-01-02 |
| Control | not possible on this output, so none was run: the engine refuses the uncomposed scene with `NoPlane` ([page of 2026-12-31](presented-compose-sl1680-2026-12-31.md), observed 2026-12-31) | see tag in the row |
| Scene | `rotate`: a 960x540 overlay in a 1920x1080 base, 518400 pixels blended per frame. The premultiplied overlay is half-alpha red with an opaque white bar | pixels observed 2027-01-02; scene read from source |
| Shadow memory | `heap_bytes` 8294400 (S1), 16588800 (S3), 0 in the other modes | observed 2027-01-02 |
| Core | `taskset -c 3` for every harness and bench run | observed 2027-01-02 |
| Display clients | `display-guard.sh detect` listed none before or after, so none was stopped. It knows a fixed list of units, so this is not exhaustive | observed 2027-01-02 |

Each timed run, with `M` and `O` from the first table:

```sh
taskset -c 3 ./drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --blend-mode M --overlay O --frame-records --frames 300 rotate
```

Order: a 30-frame smoke run of every mode (all PASS, in no table), then
`presented-modes-board-run.sh ... --cpu 3 --pin-governor --controls 0 --delay 10` from 08:00:49 to 08:11:18, each round
starting one set later than the one before; then the bench from 08:11:19, governor restored at 08:13:05; then the stills.
All runs exited 0 with an empty stderr (observed 2027-01-02).

Two departures from the runbook:

- **The ssh session stayed open, idle, during the timed runs.** This board ends detached jobs when their session closes:
  a first start, made with `setsid`, was stopped by SIGTERM before its first run. Its trap restored the governor. It
  presented no frame (observed 2027-01-02; `conditions.txt`).
- **No warm-up**, as the [warm-up page](blend-warmup-sl1680-2027-01-01.md) advises for this board.

## Conditions

`scaling_governor` is writable by root only. It was written from a throwaway container (image already on the board,
`--pull never --network none`, only the cpufreq directory mounted) and restored the same way. The driver then found
`performance` and left it.

| Item | Found | Timed runs and bench | After the restore |
| --- | --- | --- | --- |
| Governor (policy0, cpu0-3) | `schedutil` | `performance` | `schedutil` |
| Clock | 2100000 kHz | 2100000 kHz | 2100000 kHz |
| Temperature (`bsm_thermal`) | 36 °C | 35 to 38 °C | 37 °C |

All observed 2027-01-02. The clock was read before and after every run, and cpufreq's `total_trans` did not change from the
pin to the end of the bench, so no clock change through cpufreq happened in between (inferred). Throttling flags: the board
reports none; throttling below cpufreq is not measured.

The warm-up page covers 34 to 36 °C only; this session went to 38 °C. The in-place level did not move with it: medians of
rounds 1 to 5 were 117.347, 117.375, 117.348, 117.359 and 117.358 ms (opaque) and 123.304, 123.294, 123.309, 123.299 and
123.296 ms (premultiplied), all within 0.02 % of the set's median (inferred). No round was repeated.

## Steady frames

Made by `scripts/presented-modes-table.py --refresh-us 16666`, submission 1 left out. `blend ms` and `dropped` are
observed 2027-01-02, all other columns inferred from observed timestamps and sequence numbers.

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 117.358 (117.347 to 117.375) | 0.166 (0.161 to 0.170) | 128.814 (128.787 to 128.840) | 8: 1495 | 0 (above 8) | 8: 1495 | 0: 1495 | 0 | 105.388 / 107.685 |
| opdirect | 5 | 1495 | 11.058 (11.056 to 11.063) | 0.091 (0.082 to 0.098) | 12.197 (12.165 to 12.207) | 1: 1494, 2: 1 | 1 (above 1) | 1: 1494, 2: 1 | 0: 1495 | 0 | -1.047 / 0.384 |
| pminplace | 5 | 1495 | 123.299 (123.294 to 123.309) | 0.165 (0.163 to 0.171) | 128.809 (128.808 to 128.825) | 8: 1495 | 0 (above 8) | 8: 1495 | 0: 1495 | 0 | 111.322 / 114.170 |
| pmshadows1 | 5 | 1495 | 83.659 (83.632 to 83.709) | 0.203 (0.200 to 0.203) | 95.453 (95.435 to 95.468) | 6: 1495 | 0 (above 6) | 6: 1495 | 0: 1495 | 0 | 71.790 / 73.223 |
| pmshadows3 | 5 | 1495 | 23.123 (23.061 to 23.253) | 0.200 (0.196 to 0.203) | 28.738 (28.718 to 28.745) | 2: 1495 | 0 (above 2) | 2: 1495 | 0: 1495 | 0 | 11.293 / 12.664 |

`commit without blend` includes printing the `compose` record (read from source), so it is an upper bound.
`flip_seq_diff` agrees with the timestamps in all 7475 frames (inferred). A flip time on this board shows that the kernel's
vertical blank thread ran, not that the picture changed
([source note](../presented-frame-flip-time-source.md), inferred from source).

Per run, medians over 299 frames. Temperature, blend, dropped, missed and timeouts are observed 2027-01-02, the rest inferred:

| run | °C before / after | blend ms | commit without blend ms | commit to flip ms | periods: frames | dropped | `missed_vblanks` | `latch_timeouts` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace-run1 | 35 / 36 | 117.347 | 0.162 | 128.840 | 8: 299 | 0 | 2086 | 0 |
| opinplace-run2 | 37 / 37 | 117.375 | 0.169 | 128.787 | 8: 299 | 0 | 2086 | 0 |
| opinplace-run3 | 37 / 37 | 117.348 | 0.161 | 128.819 | 8: 299 | 0 | 2086 | 0 |
| opinplace-run4 | 38 / 38 | 117.359 | 0.170 | 128.814 | 8: 299 | 0 | 2086 | 0 |
| opinplace-run5 | 38 / 37 | 117.358 | 0.166 | 128.791 | 8: 299 | 0 | 2086 | 0 |
| opdirect-run1 | 36 / 37 | 11.063 | 0.098 | 12.165 | 1: 298, 2: 1 | 0 | 1 | 0 |
| opdirect-run2 | 37 / 37 | 11.058 | 0.087 | 12.203 | 1: 299 | 0 | 0 | 0 |
| opdirect-run3 | 37 / 37 | 11.060 | 0.082 | 12.197 | 1: 299 | 0 | 0 | 0 |
| opdirect-run4 | 38 / 38 | 11.058 | 0.092 | 12.195 | 1: 299 | 0 | 0 | 0 |
| opdirect-run5 | 37 / 38 | 11.056 | 0.091 | 12.207 | 1: 299 | 0 | 0 | 0 |
| pminplace-run1 | 37 / 37 | 123.304 | 0.163 | 128.818 | 8: 299 | 0 | 2086 | 0 |
| pminplace-run2 | 37 / 37 | 123.294 | 0.165 | 128.825 | 8: 299 | 0 | 2086 | 0 |
| pminplace-run3 | 37 / 37 | 123.309 | 0.171 | 128.809 | 8: 299 | 0 | 2086 | 0 |
| pminplace-run4 | 38 / 37 | 123.299 | 0.163 | 128.809 | 8: 299 | 0 | 2086 | 0 |
| pminplace-run5 | 38 / 37 | 123.296 | 0.167 | 128.808 | 8: 299 | 0 | 2086 | 0 |
| pmshadows1-run1 | 37 / 37 | 83.709 | 0.203 | 95.468 | 6: 299 | 0 | 1490 | 0 |
| pmshadows1-run2 | 37 / 37 | 83.659 | 0.203 | 95.443 | 6: 299 | 0 | 1490 | 0 |
| pmshadows1-run3 | 37 / 37 | 83.632 | 0.202 | 95.435 | 6: 299 | 0 | 1490 | 0 |
| pmshadows1-run4 | 37 / 37 | 83.653 | 0.200 | 95.463 | 6: 299 | 0 | 1490 | 0 |
| pmshadows1-run5 | 37 / 37 | 83.709 | 0.203 | 95.453 | 6: 299 | 0 | 1490 | 0 |
| pmshadows3-run1 | 37 / 37 | 23.061 | 0.200 | 28.718 | 2: 299 | 0 | 298 | 0 |
| pmshadows3-run2 | 37 / 37 | 23.212 | 0.200 | 28.738 | 2: 299 | 0 | 298 | 0 |
| pmshadows3-run3 | 37 / 37 | 23.123 | 0.196 | 28.718 | 2: 299 | 0 | 298 | 0 |
| pmshadows3-run4 | 37 / 38 | 23.253 | 0.200 | 28.738 | 2: 299 | 0 | 298 | 0 |
| pmshadows3-run5 | 37 / 38 | 23.091 | 0.203 | 28.745 | 2: 299 | 0 | 298 | 0 |

## First frame (modeset)

Submission 1 sets the mode and is in none of the figures above. Blend and commit are observed 2027-01-02, the rest inferred:

| run | blend ms | commit without blend ms | commit ms | commit to flip ms |
| --- | --- | --- | --- | --- |
| opinplace-run1 | 117.510 | 3.279 | 120.789 | 120.658 |
| opinplace-run2 | 117.513 | 2.332 | 119.845 | 119.720 |
| opinplace-run3 | 117.683 | 16.899 | 134.582 | 134.434 |
| opinplace-run4 | 117.530 | 1.089 | 118.619 | 118.493 |
| opinplace-run5 | 117.654 | 0.489 | 118.143 | 118.016 |
| opdirect-run1 | 11.112 | 7.207 | 18.319 | 18.174 |
| opdirect-run2 | 11.162 | 10.824 | 21.986 | 21.880 |
| opdirect-run3 | 11.152 | 9.142 | 20.294 | 20.199 |
| opdirect-run4 | 11.036 | 10.202 | 21.238 | 21.147 |
| opdirect-run5 | 11.045 | 7.804 | 18.849 | 18.750 |
| pminplace-run1 | 123.393 | 13.567 | 136.960 | 136.842 |
| pminplace-run2 | 123.423 | 11.610 | 135.033 | 134.872 |
| pminplace-run3 | 123.622 | 11.790 | 135.412 | 135.272 |
| pminplace-run4 | 123.499 | 13.082 | 136.581 | 136.448 |
| pminplace-run5 | 123.742 | 11.314 | 135.056 | 134.918 |
| pmshadows1-run1 | 84.542 | 2.710 | 87.252 | 87.113 |
| pmshadows1-run2 | 83.734 | 10.261 | 93.995 | 93.845 |
| pmshadows1-run3 | 84.279 | 8.737 | 93.016 | 92.864 |
| pmshadows1-run4 | 84.019 | 13.224 | 97.243 | 97.092 |
| pmshadows1-run5 | 83.969 | 5.060 | 89.029 | 88.882 |
| pmshadows3-run1 | 23.797 | 1.436 | 25.233 | 25.088 |
| pmshadows3-run2 | 23.643 | 1.544 | 25.187 | 25.043 |
| pmshadows3-run3 | 23.275 | 0.848 | 24.123 | 23.984 |
| pmshadows3-run4 | 23.551 | 16.597 | 40.148 | 40.019 |
| pmshadows3-run5 | 23.687 | 10.079 | 33.766 | 33.612 |

The commit without the blend takes 0.49 to 16.90 ms here, against 0.09 to 0.20 ms later (inferred). So in every direct
run the first frame took more than one period from commit to flip: 18.2 to 21.9 ms (inferred).

## Late and dropped frames

- Dropped frames and latch timeouts: 0 in all 25 runs (observed 2027-01-02).
- Against its own rhythm, only direct has a late frame: submission 227 of `opdirect-run1` flipped 2 periods after the one
  before. Its blend was ordinary, 11.133 ms (observed 2027-01-02). The commit started 5.740 ms after the previous flip
  instead of about 4.5 ms, and returned 0.384 ms after the period's end (inferred). So this miss came from the time before
  the commit, which holds the harness's redraw, and not from the blend. What took that time is not measured.
- Against 60 Hz, every frame of the other four sets is late: by 7 periods in place, 5 with S1, 1 with S3 (inferred). That
  is the `missed_vblanks` of 2086, 1490 and 298 per run (observed 2027-01-02).

## By how much a mode misses one period

Time from the previous flip to the return of the commit call, minus R. Negative means it returned in time. All inferred, over
the 1495 steady frames of a set:

| set | median ms | smallest ms | largest ms | flip to commit start, median ms |
| --- | --- | --- | --- | --- |
| `opinplace` | +105.388 | +105.147 | +107.685 | 4.512 |
| `opdirect` | **-1.047** | -1.158 | +0.384 | 4.466 |
| `pminplace` | +111.322 | +111.048 | +114.170 | 4.513 |
| `pmshadows1` | +71.790 | +71.413 | +73.223 | 4.537 |
| `pmshadows3` | +11.293 | +10.713 | +12.664 | 4.600 |

**The harness redraws the whole base before each commit**, and that is in the 4.5 to 4.6 ms before the commit start. So
more than one period does not by itself blame the blend. Here it does not decide the count: S3's blend alone, 23.12 ms, is
longer than a period, and so are S1's and the in-place ones (inferred).

Direct's margin is thin. 10 of its 1495 frames returned less than 0.5 ms before the end of the period and still made it;
the closest flipped 0.108 ms after the commit returned (inferred). How a client with more work of its own per frame
would do is not measured.

## Against the bench

`precompose-bench`, 3 runs of 50 iterations, same session, core and governor, 960x540; the bench commits nothing. Table of
`scripts/presented-modes-vs-bench.py`: times observed 2027-01-02, differences and ratios inferred.

| group | runs presented / bench | presented blend us | bench case and path | bench us | difference us | ratio | presented pixels | bench covered |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace | 5 / 3 | 117358.0 | 960x540-opaque blend | 115916.8 | +1441.2 | 1.012 | 518400 | 518400 |
| opdirect | 5 / 3 | 11058.0 | 960x540-opaque direct | 9892.8 | +1165.2 | 1.118 | 518400 | 518400 |
| pminplace | 5 / 3 | 123299.0 | 960x540-premul100 blend | 122181.0 | +1118.0 | 1.009 | 518400 | 518400 |
| pmshadows1 | 5 / 3 | 83659.0 | 960x540-premul100 shadow-frame | 82230.2 | +1428.8 | 1.017 | 518400 | 518400 |
| pmshadows3 | 5 / 3 | 23123.0 | 960x540-premul100 shadow-frame-copysrc | 21620.1 | +1502.9 | 1.070 | 518400 | 518400 |

- The presented blend is 1.12 to 1.50 ms longer in every mode. In percent that is 1 to 2 % for the long blends, 7 % for S3
  and 12 % for direct (inferred).
- `DrmBlender` maps both buffers in every blend, the bench maps outside its timer (read from source). The bench's `map`
  takes 1.36 ms (opaque) and 1.30 ms (premultiplied) (observed 2027-01-02). That is about the size of the difference; that
  it is the cause is not measured.

## Against the prediction

[`drm-blender-modes-expectation.md`](../drm-blender-modes-expectation.md) was written before the runs. Table of
`scripts/presented-modes-vs-expectation.py` (verdicts inferred; they judge the prediction, not the board):

| set | runs | predicted periods | other possible periods | measured median periods | blend refuted outside ms | measured median blend ms | verdict |
|---|---|---|---|---|---|---|---|
| opinplace | 5 | 8 | none | 8 | 112.6 to 120.8 | 117.358 | as predicted |
| opdirect | 5 | 1 | none | 1 | 9.7 to 11.6 | 11.058 | as predicted |
| pminplace | 5 | 8 | none | 8 | 118.4 to 127.0 | 123.299 | as predicted |
| pmshadows1 | 5 | 6 | none | 6 | 79.7 to 86.8 | 83.659 | as predicted |
| pmshadows3 | 5 | 2 | none | 2 | 20.8 to 23.5 | 23.123 | as predicted |

Its separate statement on the time outside the blend does not hold for direct: the median is 4.556 ms, just below the
predicted 4.60 to 4.84 ms. The other sets are inside, at 4.679 to 4.805 ms (inferred). No period count changes by that.

## Picture

One still per mode, from separate untimed runs under `schedutil` after the timed ones (`still-<set>.log`; PASS, and no
fallback). Saved by the KVM, 1920x1080, metadata removed (observed 2027-01-02).

| in place | faster modes |
| --- | --- |
| `opinplace` ![opinplace](presented-modes-sl1680-2027-01-02/still-opinplace.jpg) | `opdirect` ![opdirect](presented-modes-sl1680-2027-01-02/still-opdirect.jpg) |
| `pminplace` ![pminplace](presented-modes-sl1680-2027-01-02/still-pminplace.jpg) | `pmshadows1` ![pmshadows1](presented-modes-sl1680-2027-01-02/still-pmshadows1.jpg) |
| | `pmshadows3` ![pmshadows3](presented-modes-sl1680-2027-01-02/still-pmshadows3.jpg) |

`scripts/presented-stills-compare.py` gives `VERDICT: PASS` for `opinplace` with `opdirect`, and for `pminplace`,
`pmshadows1` and `pmshadows3` with each other: same mean colour of base and overlay, and the same overlay edges, each with a
difference of 0 ([output](presented-modes-sl1680-2027-01-02/stills-compare.txt), observed 2027-01-02). **So the faster modes
show the same picture as in place for the same overlay**, apart from the position of the moving bars. Through the
premultiplied overlay the base's bar shows as a pink stripe, in all three stills.

**Which run a still belongs to.** The KVM hands out old pictures: the first two requests after a change of scene still
showed the run before. The stills used are later requests. The bar positions give the frame, counted from 0:

| still | frame | age at the save, if of its own run | frames of the run |
| --- | --- | --- | --- |
| `opinplace` | 344 | 2.0 s | 640 |
| `opdirect` | 643 | 1.4 s | 2700 |
| `pminplace` | 78 | 1.6 s | 330 |
| `pmshadows1` | 106 | 1.9 s | 200 |
| `pmshadows3` | 321 | 1.9 s | 600 |

All inferred, from the log's flip times and the board's clock, to within about 3 s. Frame 643 does not exist in the in-place
run before it, nor frame 321 in the S1 run before it. Frame 106 also exists in the `pminplace` run, but would then have been
about 46 s old; that this still is S1's rests on its age and on the two-picture delay.

A still is one frame through a lossy capture. It says nothing about other frames, tearing or differences of a few colour
steps.

## VERDICT lines

Observed 2027-01-02. No run failed.

```text
opinplace-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opdirect-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
pminplace-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pmshadows1-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows3-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
```

## End state

All observed 2027-01-02, at 08:18 UTC or just after:

- Governor `schedutil`, as found; clock 2100000 kHz, 37 °C; `scaling_governor` still `-rw-r--r-- root`.
- Display clients: none listed before or after. HDMI-A-1 connected and enabled, DSI-1 disconnected, as before.
- Containers as before: `tailscale` and `usbmuxd` running, four exited. The throwaway containers removed themselves.
  `fanctl.sh` still running.
- The temporary directory was removed; no harness, driver or bench process left.
- Nothing installed or pulled, no module loaded (46, same name hash), no reboot, no boot, DRM, udev or seat setting
  changed. The KVM's keyboard and mouse were not used.

## Raw files

In [`presented-modes-sl1680-2027-01-02/`](presented-modes-sl1680-2027-01-02/): `<set>-run<N>.log` with its
`-metrics.txt`; `bench-run1.log` to `bench-run3.log`; `still-<set>.log` and `still-<set>.jpg`; `stills-compare.txt`;
`modes-table.md` and `periods.md` (output of `presented-modes-table.py` and `presented-periods.py`); `conditions.txt`
with the checksums, the preflight, every snapshot, the smoke verdicts, the stopped start and the helper scripts.

## Not measured

- An uncomposed control of this scene (not possible here), and the cost of the harness's redraw on its own.
- Other cores, sizes, governors and DMA-BUF bindings; shadow modes with an opaque overlay.
- The picture of a timed run, and tearing.
- Temperatures above 38 °C, and what delayed submission 227 of `opdirect-run1`.
