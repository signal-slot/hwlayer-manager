# STM32MP257F-DK (LTDC): presented composed frames, `rotate --precompose --frame-records`, 2026-12-31

What a frame costs on the STM32MP257F-DK (ST LTDC, `stm` driver, Cortex-A35) when the engine's CPU blend is really
presented: 5 runs of 300 composed frames through a one-plane kernel lease, 2 uncomposed control runs, and 3 runs of the
blend bench for the same pixels in the same session. Plan #505, item `present-stm32`. No code change. This is the first
composed presented run on this board.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2026-12-31** (printed on the board in this session, or a statistic of those values), **inferred** (a
subtraction between records, a ratio or a conclusion), **read from source**, **not measured**. The board clock is not
synchronised; dates and times are `date -u` of the task machine. Host names, addresses, serial numbers, UART paths and
credentials are left out.

## Result in short

- The board composes on the primary plane alone: 300 of 300 frames in each of the 5 runs, 518400 pixels per frame, 0
  dropped (observed 2026-12-31).
- Without the first frame, the blend takes 167.4 ms (median of the five run medians; run medians 167.38 to 167.46 ms;
  observed 2026-12-31). The rest of the commit call takes 0.27 ms, which includes printing the `compose` record (inferred).
- From commit start to flip: 178.0 ms, within 11 refresh periods (inferred). Two flips are 11 periods apart in 1467 of
  1495 frames and 12 to 14 in the other 28 (observed 2026-12-31): 183.3 ms per frame, 5.5 frames per second (inferred).
- Uncomposed on two planes, the same scene flips every period, with a 0.11 ms commit (observed 2026-12-31).
- The presented blend is 1.038 times the bench's 960x540 opaque blend, 161.4 ms (inferred).

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `b7b1c979`, unchanged. A fetch from the remote failed, so a newer tip is not ruled out | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl. The sha256 values of the binary and the copied scripts were equal on host and board, see [`conditions.txt`](presented-compose-stm32mp257f-dk-2026-12-31/conditions.txt) | observed 2026-12-31 |
| Board | OpenSTLinux, kernel `6.6.129`, not rebooted | observed 2026-12-31 |
| Output | `HDMI-A-1` (connector 32, CRTC 41), 1920x1080, `refresh_mhz=60000` | observed 2026-12-31 |
| Refresh period R | floor(1000000000 / 60000) = 16666 us | inferred |
| Lease | `lease_check leased_planes=34 engine_planes=34`: the primary plane only | observed 2026-12-31 |
| Control planes | `planes=34,42` over `--source master` (overlay 49 not used) | observed 2026-12-31 |
| Scene | `rotate`: a 960x540 opaque overlay in a 1920x1080 base | read from source |
| Core | `taskset -c 0` for every harness and bench run; the 1 s sampler on cpu1 | observed 2026-12-31 |
| Display clients | `weston-graphical-session` and `seatd-weston` (with the alias `display-manager`) stopped before the first run, restored after the last | observed 2026-12-31 |

Commands, one after another, 03:52:39 to about 04:00 UTC: a 30-frame smoke run of the first line, control 1, composed 1 to 5,
control 2, bench 1 to 3.

```sh
taskset -c 0 ./drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
taskset -c 0 ./drm-harness --device /dev/dri/card0 --source master --frame-records --frames 300 rotate
taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --sizes 960x540 --paths blend,blend+sync --iterations 50
```

All 11 exited 0 with an empty stderr (observed 2026-12-31). No frame missed the harness's 1 s latch limit (`latch_timeouts=0`).

## Governor, clock, temperature

The set is named `perf`: governor `performance` for all runs, `schedutil` before and after.

| Item | Value | Tag |
| --- | --- | --- |
| Governor | `schedutil` as found, `PIN performance`, `RESTORE schedutil ok`, read back `schedutil` | observed 2026-12-31 |
| Clock | 1200000 kHz before the pin; 1500000 kHz (the maximum) in all 419 samples during the runs | observed 2026-12-31 |
| Temperature (`cpu-thermal`) | 48.4 °C at the start; 48.1 to 51.9 °C in the samples during the runs; 50.0 °C after the last run (`after bench-run3`); 49.5 °C after the restore | observed 2026-12-31 |
| Temperature (`soc-thermal`) | 47.7 °C at the start; 47.4 to 51.2 °C in the samples; 49.3 °C after the last run (`after bench-run3`); 48.7 °C after the restore | observed 2026-12-31 |

A sample every 1 s can miss short clock changes. Presented frames under `schedutil`: not measured.

## Composed runs: `STAT` lines, first frame included

Copied from the `-metrics.txt` files (`compose-latch-metrics.py --refresh-us 16666`). `blend_us` and `flip_seq_diff`
are observed 2026-12-31 (the latter a count between two flips); `commit_minus_blend_us` and `commit_to_flip_us` are
subtractions, inferred. `commit_minus_blend_us` includes printing the `compose` record.

| log | metric | n | of | median | p95 | max |
|---|---|---|---|---|---|---|
| perf-run1 | blend_us | 300 | 300 | 167421.5 | 171161 | 206868 |
| perf-run1 | commit_minus_blend_us | 300 | 300 | 271 | 384 | 7340 |
| perf-run1 | commit_to_flip_us | 300 | 300 | 177980 | 178166 | 211290 |
| perf-run1 | flip_seq_diff | 299 | 300 | 11 | 11 | 13 |
| perf-run2 | blend_us | 300 | 300 | 167459 | 171217 | 214835 |
| perf-run2 | commit_minus_blend_us | 300 | 300 | 271 | 387 | 5349 |
| perf-run2 | commit_to_flip_us | 300 | 300 | 177984.5 | 178172 | 227919 |
| perf-run2 | flip_seq_diff | 299 | 300 | 11 | 11 | 14 |
| perf-run3 | blend_us | 300 | 300 | 167442.5 | 171757 | 208634 |
| perf-run3 | commit_minus_blend_us | 300 | 300 | 269 | 385 | 11284 |
| perf-run3 | commit_to_flip_us | 300 | 300 | 177962 | 178168 | 224489 |
| perf-run3 | flip_seq_diff | 299 | 300 | 11 | 11 | 14 |
| perf-run4 | blend_us | 300 | 300 | 167456 | 171342 | 196686 |
| perf-run4 | commit_minus_blend_us | 300 | 300 | 271 | 405 | 16318 |
| perf-run4 | commit_to_flip_us | 300 | 300 | 177983 | 178171 | 211248 |
| perf-run4 | flip_seq_diff | 299 | 300 | 11 | 11 | 13 |
| perf-run5 | blend_us | 300 | 300 | 167376 | 170120 | 203122 |
| perf-run5 | commit_minus_blend_us | 300 | 300 | 269.5 | 392 | 4908 |
| perf-run5 | commit_to_flip_us | 300 | 300 | 177967.5 | 178152 | 205238 |
| perf-run5 | flip_seq_diff | 299 | 300 | 11 | 11 | 13 |

## Steady state, without submission 1

Medians over submissions 2 to 300 of each run, then the median, lowest and highest of the run medians. `blend_us`,
`commit_us` and `flip_seq_diff` are observed 2026-12-31; the other rows are inferred (subtractions cut to whole us, a rounding up).
The `blend_us`, `commit_us`, `commit_minus_blend_us`, `commit_to_flip_us` and `flip_seq_diff` rows are those of
[`summary-perf.txt`](presented-compose-stm32mp257f-dk-2026-12-31/summary-perf.txt) and
[`summary-control.txt`](presented-compose-stm32mp257f-dk-2026-12-31/summary-control.txt)
(`presented-compose-summary.py --refresh-us 16666`); the other rows are worked out from the `frame_times` records.

| set | metric | per-run medians, run 1 first | median | min | max |
| --- | --- | --- | --- | --- | --- |
| perf | blend_us | 167424 / 167460 / 167443 / 167458 / 167376 | 167443 | 167376 | 167460 |
| perf | commit_us | 167718 / 167770 / 167717 / 167755 / 167700 | 167718 | 167700 | 167770 |
| perf | commit_minus_blend_us | 271 / 271 / 269 / 271 / 269 | 271 | 269 | 271 |
| perf | commit_to_flip_us | 177980 / 177985 / 177962 / 177983 / 177969 | 177980 | 177962 | 177985 |
| perf | commit return to flip, us | 10208 / 10195 / 10247 / 10236 / 10247 | 10236 | 10195 | 10247 |
| perf | previous flip to commit start, us | 5356 / 5347 / 5381 / 5352 / 5372 | 5356 | 5347 | 5381 |
| perf | flip to flip, us | 183333 / 183333 / 183333 / 183333 / 183333 | 183333 | 183333 | 183333 |
| perf | flip_seq_diff | 11 / 11 / 11 / 11 / 11 | 11 | 11 | 11 |
| perf | ceil(commit_to_flip_us / R) | 11 / 11 / 11 / 11 / 11 | 11 | 11 | 11 |
| control | commit_us | 106 / 114 | 110 | 106 | 114 |
| control | commit_to_flip_us | 14196 / 14134 | 14165 | 14134 | 14196 |
| control | commit return to flip, us | 14088 / 14009 | 14048.5 | 14009 | 14088 |
| control | previous flip to commit start, us | 2471 / 2531 | 2501 | 2471 | 2531 |
| control | flip to flip, us | 16667 / 16666 | 16666.5 | 16666 | 16667 |
| control | flip_seq_diff | 1 / 1 | 1 | 1 | 1 |
| control | ceil(commit_to_flip_us / R) | 1 / 1 | 1 | 1 | 1 |

The control has no blend, so it has no `blend_us` or `commit_minus_blend_us`.

Where the 11 periods come from (inferred): a frame starts its commit 5.4 ms after the previous flip, because the harness
first redraws the buffers. 5.4 ms plus the 167.7 ms commit call is 173.1 ms, past the 10th vertical blank (166.7 ms), so the
frame waits for the 11th (183.3 ms). The commit has returned about 10.2 ms before the flip. A frame would have to become
about 6.4 ms shorter to flip one period earlier.

## First frame (modeset), submission 1

| log | blend_us | commit_us | commit_to_flip_us | commit return to flip, us | ceil(commit_to_flip_us / R) |
| --- | --- | --- | --- | --- | --- |
| perf-run1 | 163114 | 170454 | 170944 | 490 | 11 |
| perf-run2 | 164510 | 169859 | 170275 | 416 | 11 |
| perf-run3 | 167053 | 178337 | 178771 | 434 | 11 |
| perf-run4 | 163241 | 179559 | 180016 | 457 | 11 |
| perf-run5 | 163388 | 168296 | 168761 | 465 | 11 |
| control-run1 | - | 6892 | 7414 | 522 | 1 |
| control-run2 | - | 8329 | 8822 | 493 | 1 |

`blend_us` and `commit_us` are observed 2026-12-31, the rest inferred. On this frame the flip follows the return of the
commit call by about 0.5 ms. The first frame has no `flip_seq_diff`.

## Periods, dropped and late frames

| log | frames with flip_seq_diff 11 | 12 | 13 | 14 | 1 | dropped | missed_vblanks | latch_timeouts |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| perf-run1 | 290 | 7 | 2 | 0 | 0 | 0 | 2991 | 0 |
| perf-run2 | 295 | 2 | 1 | 1 | 0 | 0 | 2987 | 0 |
| perf-run3 | 294 | 3 | 1 | 1 | 0 | 0 | 2988 | 0 |
| perf-run4 | 293 | 5 | 1 | 0 | 0 | 0 | 2987 | 0 |
| perf-run5 | 295 | 3 | 1 | 0 | 0 | 0 | 2985 | 0 |
| control-run1 | 0 | 0 | 0 | 0 | 299 | 0 | 0 | 0 |
| control-run2 | 0 | 0 | 0 | 0 | 299 | 0 | 0 | 0 |

Observed 2026-12-31. Submission 1 is not in the frame counts. `ceil(commit_to_flip_us / R)` gives the same counts in every
cell (inferred). `missed_vblanks` leaves out the interval after the first frame: 298 x 10 = 2980, plus one for each period
beyond 11 (inferred).

The 28 late frames all have a `blend_us` above the median, 171.9 to 214.8 ms (observed 2026-12-31). Three groups:

- Five of run 1's nine (submissions 30, 31, 109, 148, 149) fall at the times the task machine logged in over ssh to read
  the progress and time the still, so that login probably took CPU time (inferred). No login was made during runs 2 to 5.
- Submissions 3 and 4 are late in each of runs 2 to 5, and 59 or 60 (or both) too. The cause: not measured.
- The rest are single frames. The cause: not measured. The board's own services kept running.

## Against the bench, same pixels, same core

`960x540`, `opaque`, `covered=518400`, 50 iterations per run, governor `performance`, observed 2026-12-31. The bench commits nothing.

| bench path | ns_median, runs 1 / 2 / 3, in ms | median ms | smallest ns_min ms | largest ns_max ms |
| --- | --- | --- | --- | --- |
| blend | 161.511 / 161.382 / 161.361 | 161.382 | 160.220 | 184.370 |
| blend+sync | 161.350 / 161.374 / 161.244 | 161.350 | 160.275 | 175.059 |

| Comparison | Value | Tag |
| --- | --- | --- |
| Presented blend / bench `blend` | 167.443 / 161.382 = 1.038 (run medians 1.037 to 1.038) | inferred |
| Presented blend minus bench `blend` | 6.1 ms | inferred |

Why the presented blend is slower: not measured. The logs also hold the bench's two premultiplied kinds, not used here.
The one-frame bench paths (`shadow-frame` and others) belong to another item and were not run.

## Picture

[`perf-run1-still.jpg`](presented-compose-stm32mp257f-dk-2026-12-31/perf-run1-still.jpg), one KVM still saved at 03:53:23 UTC during composed run 1 (observed
2026-12-31): the red 960x540 rectangle centred on blue, a white bar in each, the background's bar hidden behind the rectangle.

- It shows the expected blend result. The bars stand at x = 1080 and x = 480 + 151, both of which belong to frame index
  135 (submission 136) of `rotate`, so the still is one whole frame. That submission's flip in run 1 was 0.4 to 0.7 s
  before the file was saved (inferred, from the board's uptime read over ssh).
- It does not prove by itself which run drew it: the control draws the same picture, and KVM pictures lag. A still taken
  at 03:53:02, also during run 1, still showed Weston's launcher from before the session (observed 2026-12-31; not kept).
- It says nothing about timing or about the other frames. Tearing and colour accuracy: not measured.

## Verdict lines, observed 2026-12-31

```text
perf-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2991 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2987 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2988 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2987 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2985 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
smoke (30 frames): VERDICT rotate PASS 30 frames, 3 buffers per plane, 59 releases in order, 0 dropped, 280 missed vblanks; composed 30 (layer 1 into layer 0, 15552000 pixels)
```

## End state, observed 2026-12-31

- Display units `weston-graphical-session`, `seatd-weston` and `display-manager` `active` as before;
  `weston-units-snapshot.sh compare` says `SAME`; a KVM still at 04:01:37 UTC showed Weston's launcher again (not kept).
- The driver script's own restore of the display units failed, because it gave `display-guard.sh` a relative state file,
  which the guard refuses. The units therefore stayed stopped after the last run until they were restored by hand with
  the guard at 04:00:57 UTC. An error of this session's script, not of the guard; it did not affect the runs.
- Governor read back `schedutil`, system state `running`.
- Temporary directory removed; no harness, sampler or driver process left.
- Nothing installed, module list identical, no reboot; no boot, udev or seat setting changed.
- Kernel log: 1114 lines before, 1122 after. All 8 new lines are `icmp: detected local route` network messages, which the
  board also printed before the session. No LTDC or DRM message.

## Raw files

In [`presented-compose-stm32mp257f-dk-2026-12-31/`](presented-compose-stm32mp257f-dk-2026-12-31/): `perf-run<1..5>.log` with `-metrics.txt`, `control-run<1..2>.log`, `bench-run<1..3>.log`, `smoke.log`,
`summary-perf.txt`, `summary-control.txt`,
`conditions.txt` (snapshots around every run, samples, restore, sha256) and the still.

## Not measured

The governor `schedutil`; other cores, sizes and formats; a presented frame through a shadow buffer (`DrmBlender` has
none); the split of `blend_us` into mapping and blending; the commit's own time without printing the record.
