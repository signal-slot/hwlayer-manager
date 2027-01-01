# STM32MP257F-DK (LTDC): presented composed frames under `schedutil`, 2027-01-01

The follow-up to [`presented-compose-stm32mp257f-dk-2026-12-31.md`](presented-compose-stm32mp257f-dk-2026-12-31.md),
which was measured under `performance` only. Same scene, lease, core and frame count (`rotate --precompose
--frame-records`, 300 frames, one-plane kernel lease, `taskset -c 0`): 5 composed runs and 1 uncomposed control under
`schedutil`, then 2 composed runs under `performance` in the same session. Plan #505, item `extra-stm32`. No code change.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2027-01-01** (printed on the board in this session, or a statistic of those values), **inferred** (a
subtraction, a ratio, a comparison or a conclusion), **read from source**, **not measured**. The board clock is not
synchronised: its stamps in the raw files read 2026-12-30 22:01 to 22:08. The run date is the task machine's `date -u`.

## Result in short

- Under `schedutil` the board presents the composed frame as it does under `performance`: 11 refresh periods from commit
  to flip, blend 167.7 ms against 167.6 ms, commit to flip 178.0 ms in both (medians without the first frame; figures
  observed 2027-01-01, the comparison inferred).
- The 1 s samples show 1500000 kHz, the maximum, in all 270 samples of the five `schedutil` composed runs (observed
  2027-01-01). So the governor held the top clock under this load (inferred; a shorter dip can be missed).
- 16 of 1495 steady frames were late under `schedutil` and 7 of 598 under `performance`; 0 dropped (observed
  2027-01-01). No ssh login was made during the runs, and late frames still occur.

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source | commit `1506761a`, unchanged | observed 2027-01-01 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl; the sha256 values on the board are in [`conditions.txt`](presented-extra-stm32mp257f-dk-2027-01-01/conditions.txt) and equal the host's | observed 2027-01-01 |
| Board | OpenSTLinux, kernel `6.6.129`, not rebooted | observed 2027-01-01 |
| Output | `HDMI-A-1` (connector 32, CRTC 41), 1920x1080, `refresh_mhz=60000` | observed 2027-01-01 |
| Refresh period R | floor(1000000000 / 60000) = 16666 us | inferred |
| Mode timing | pixel clock 148500 kHz, htotal 2200, vtotal 1125, from `/sys/kernel/debug/dri/0/state` before the session and during the smoke run (same line); `ck_ker_ltdc` and `clk_pix_ltdc` 148500000 Hz from `clk_summary` | observed 2027-01-01 |
| Frame period from the mode | 2200 x 1125 / 148500 kHz = 16666.7 us | inferred |
| Lease | `leased_planes=34 engine_planes=34`: the primary plane only | observed 2027-01-01 |
| Control planes | `--source master`, the harness's own choice of planes | read from source |
| Display clients | `display-manager`, `weston-graphical-session`, `seatd-weston` stopped with `display-guard.sh` before the first run and restored after the last | observed 2027-01-01 |

The control command has no `--planes=`, as on the earlier page. The board ran one detached script
([`driver.sh.txt`](presented-extra-stm32mp257f-dk-2027-01-01/driver.sh.txt)) and nothing logged in until it had finished.
Order: a 30-frame smoke run, composed `schedutil` 1 to 5, the control, `performance` pinned, composed `performance` 1 and 2.

```sh
taskset -c 0 ./drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
taskset -c 0 ./drm-harness --device /dev/dri/card0 --source master --frame-records --frames 300 rotate
```

All 9 runs, smoke included, exited 0 with an empty stderr (observed 2027-01-01).

## Governor, clock, temperature

| Item | Value | Tag |
| --- | --- | --- |
| Governor | `schedutil` as found and for the `sched` runs and the control; `performance` for the `perf` runs; restored and read back `schedutil` | observed 2027-01-01 |
| Clock, `sched` composed runs | 1500000 kHz in all 270 samples (54 per run) | observed 2027-01-01 |
| Clock, control | 1500000 kHz in all 5 samples; 1200000 kHz in the snapshot after it | observed 2027-01-01 |
| Clock, `perf` runs | 1500000 kHz in all 108 samples | observed 2027-01-01 |
| Clock, between runs | snapshots read 1200000 or 1500000 kHz under `schedutil`; 1200000 kHz at the start | observed 2027-01-01 |
| Temperature, start | `cpu-thermal` 49.7 °C, `soc-thermal` 49.1 °C | observed 2027-01-01 |
| Temperature, `sched` composed runs | `cpu-thermal` 50.1 to 51.9 °C, `soc-thermal` 49.3 to 51.2 °C | observed 2027-01-01 |
| Temperature, `perf` runs | `cpu-thermal` 50.3 to 51.7 °C, `soc-thermal` 49.5 to 50.8 °C | observed 2027-01-01 |
| Temperature, end | `cpu-thermal` 51.3 °C, `soc-thermal` 50.6 °C | observed 2027-01-01 |

The samples ([`samples.txt`](presented-extra-stm32mp257f-dk-2027-01-01/samples.txt)) were taken by a loop on cpu1, which
shares the one cpufreq policy with cpu0.

## Composed runs: `STAT` rows, first frame included

From the `-metrics.txt` files (`compose-latch-metrics.py --refresh-us 16666`), observed 2027-01-01;
`commit_minus_blend_us` and `commit_to_flip_us` are subtractions, inferred.

| log | metric | n | of | median | p95 | max |
|---|---|---|---|---|---|---|
| sched-run1 | blend_us | 300 | 300 | 167626.5 | 170854 | 243173 |
| sched-run1 | commit_minus_blend_us | 300 | 300 | 272.5 | 388 | 2470 |
| sched-run1 | commit_to_flip_us | 300 | 300 | 177933.5 | 178103 | 255985 |
| sched-run1 | flip_seq_diff | 299 | 300 | 11 | 11 | 16 |
| sched-run2 | blend_us | 300 | 300 | 167728.5 | 170771 | 195892 |
| sched-run2 | commit_minus_blend_us | 300 | 300 | 273 | 394 | 15837 |
| sched-run2 | commit_to_flip_us | 300 | 300 | 177966 | 178139 | 210160 |
| sched-run2 | flip_seq_diff | 299 | 300 | 11 | 11 | 13 |
| sched-run3 | blend_us | 300 | 300 | 167675 | 170706 | 208534 |
| sched-run3 | commit_minus_blend_us | 300 | 300 | 273 | 385 | 5971 |
| sched-run3 | commit_to_flip_us | 300 | 300 | 177969.5 | 178160 | 211324 |
| sched-run3 | flip_seq_diff | 299 | 300 | 11 | 11 | 13 |
| sched-run4 | blend_us | 300 | 300 | 167569 | 171294 | 217674 |
| sched-run4 | commit_minus_blend_us | 300 | 300 | 270 | 392 | 16286 |
| sched-run4 | commit_to_flip_us | 300 | 300 | 177971.5 | 178156 | 227979 |
| sched-run4 | flip_seq_diff | 299 | 300 | 11 | 11 | 14 |
| sched-run5 | blend_us | 300 | 300 | 167668 | 170927 | 208584 |
| sched-run5 | commit_minus_blend_us | 300 | 300 | 273 | 394 | 1082 |
| sched-run5 | commit_to_flip_us | 300 | 300 | 177986.5 | 178151 | 211172 |
| sched-run5 | flip_seq_diff | 299 | 300 | 11 | 11 | 13 |
| perf-run1 | blend_us | 300 | 300 | 167601 | 170166 | 202109 |
| perf-run1 | commit_minus_blend_us | 300 | 300 | 272 | 382 | 8202 |
| perf-run1 | commit_to_flip_us | 300 | 300 | 177996 | 178160 | 211275 |
| perf-run1 | flip_seq_diff | 299 | 300 | 11 | 11 | 13 |
| perf-run2 | blend_us | 300 | 300 | 167577.5 | 170271 | 204477 |
| perf-run2 | commit_minus_blend_us | 300 | 300 | 272 | 393 | 15165 |
| perf-run2 | commit_to_flip_us | 300 | 300 | 177969 | 178147 | 209428 |
| perf-run2 | flip_seq_diff | 299 | 300 | 11 | 11 | 13 |

## Steady state, without submission 1

Medians over submissions 2 to 300 of each run, then the median over the runs. The `blend_us`, `commit_us`,
`commit_minus_blend_us`, `commit_to_flip_us` and `flip_seq_diff` rows are those of
[`summary-sched.txt`](presented-extra-stm32mp257f-dk-2027-01-01/summary-sched.txt),
[`summary-perf.txt`](presented-extra-stm32mp257f-dk-2027-01-01/summary-perf.txt) and
[`summary-control.txt`](presented-extra-stm32mp257f-dk-2027-01-01/summary-control.txt); the other rows are worked out
from the `frame_times` records and cut to whole us. `blend_us`, `commit_us` and `flip_seq_diff` are observed 2027-01-01,
the rest inferred.

| metric, us unless named | `sched`, runs 1 to 5 | `sched` median | `perf`, runs 1 and 2 | `perf` median | control (`sched`) |
| --- | --- | --- | --- | --- | --- |
| blend_us | 167629 / 167736 / 167676 / 167574 / 167669 | 167669 | 167605 / 167583 | 167594 | - |
| commit_us | 167920 / 168017 / 167971 / 167878 / 167970 | 167970 | 167900 / 167898 | 167899 | 128 |
| commit_minus_blend_us | 272 / 273 / 273 / 270 / 273 | 273 | 272 / 272 | 272 | - |
| commit_to_flip_us | 177934 / 177966 / 177970 / 177971 / 177988 | 177970 | 177996 / 177969 | 177982.5 | 13449 |
| commit return to flip | 9976 / 9940 / 9938 / 10049 / 10007 | 9976 | 10078 / 10089 | 10083 | 13322 |
| previous flip to commit start | 5401 / 5376 / 5366 / 5360 / 5349 | 5366 | 5340 / 5364 | 5352 | 3214 |
| flip to flip | 183333 / 183333 / 183333 / 183333 / 183333 | 183333 | 183333 / 183334 | 183333 | 16668 |
| flip_seq_diff, periods | 11 / 11 / 11 / 11 / 11 | 11 | 11 / 11 | 11 | 1 |

The negative time from flip to the harness seeing it that this driver can give is described in
[`../presented-frame-flip-time-source.md`](../presented-frame-flip-time-source.md); it is not used here.

## First frame (modeset), submission 1

| log | blend_us | commit_us | commit_to_flip_us | commit return to flip, us | ceil(commit_to_flip_us / R) |
| --- | --- | --- | --- | --- | --- |
| sched-run1 | 164429 | 165766 | 166240 | 474 | 10 |
| sched-run2 | 165879 | 181716 | 182170 | 454 | 11 |
| sched-run3 | 164694 | 170665 | 171117 | 452 | 11 |
| sched-run4 | 164430 | 180716 | 181186 | 470 | 11 |
| sched-run5 | 163454 | 164536 | 164989 | 453 | 10 |
| perf-run1 | 164177 | 172379 | 172850 | 471 | 11 |
| perf-run2 | 165148 | 180313 | 180775 | 462 | 11 |
| sched-control-run1 | - | 5526 | 5979 | 453 | 1 |

`blend_us` and `commit_us` are observed 2027-01-01, the rest inferred.

## The two governors (inferred)

| Steady frames | `schedutil` | `performance` | difference |
| --- | --- | --- | --- |
| blend_us, median of run medians | 167669 | 167594 | +75 us (1.0004 times) |
| commit_to_flip_us, median of run medians | 177970 | 177982.5 | -12.5 us |
| periods per frame (median) | 11 | 11 | 0 |
| late frames | 16 of 1495 (1.07 %) | 7 of 598 (1.17 %) | no clear difference |

Against the earlier session's `performance` set (167443 us blend, 177980 us commit to flip, 11 periods), `schedutil` here
is 226 us (1.0013 times) slower in the blend and 10 us shorter commit to flip. These are differences between medians of
few runs; no difference that changes the frame rate is visible. The clock was at its maximum in both sets, so this
comparison says nothing about a lower clock. The control's commit to flip (13449 us) is not compared with the earlier
control (14165 us, `performance`): it is where the commit falls in the period, which differs from run to run.

## Late frames

Steady frames with `flip_seq_diff` above 11. `ceil(commit_to_flip_us / R)` gives the same totals (observed and inferred,
summary Tables 5 and 6). `submission (flip_seq_diff, blend_us)`, observed 2027-01-01:

| log | late | submissions |
| --- | --- | --- |
| sched-run1 | 3 | 40 (16, 243173), 42 (12, 183729), 207 (12, 184122) |
| sched-run2 | 5 | 3 (13, 195892), 47 (12, 187893), 48 (12, 188211), 219 (12, 192696), 220 (12, 176629) |
| sched-run3 | 2 | 49 (13, 208534), 232 (12, 184140) |
| sched-run4 | 3 | 48 (14, 217674), 80 (12, 178543), 244 (12, 183154) |
| sched-run5 | 3 | 48 (13, 208584), 92 (12, 180185), 257 (12, 188160) |
| perf-run1 | 4 | 4 (13, 202109), 60 (12, 184805), 224 (12, 180299), 225 (12, 176779) |
| perf-run2 | 3 | 3 (12, 180385), 48 (13, 204477), 72 (12, 177993) |

| set | flip_seq_diff 11 | 12 | 13 | 14 | 16 | dropped | missed_vblanks per run | latch_timeouts |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `sched`, 5 runs | 1479 | 11 | 3 | 1 | 1 | 0 | 2987 / 2986 / 2983 / 2985 / 2984 | 0 |
| `perf`, 2 runs | 591 | 5 | 2 | 0 | 0 | 0 | 2985 / 2984 | 0 |
| control | 299 at 1 | - | - | - | - | 0 | 0 | 0 |

- Every late frame has a `blend_us` above its run's median (observed 2027-01-01): the blend itself took longer.
- The earlier page's recurring places recur in part (inferred). Submissions 3 or 4 are late in 3 of these 7 runs
  (`sched-run2`, both `perf`), where the earlier session had both 3 and 4 in 4 of 5. Submission 60 is late once.
- A place not named there: one of submissions 47 to 49 is late in 5 of the 7 runs (`sched` 2 to 5 and `perf-run2`), and
  40 and 42 in `sched-run1`. That is roughly 9 s into a run (inferred). The cause: not measured.
- The slowest frame, `sched-run1` submission 40 (243 ms, 16 periods): cause not measured.

## Verdict lines, observed 2027-01-01

```text
sched-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2987 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
sched-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2986 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
sched-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2983 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
sched-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2985 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
sched-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2984 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
sched-control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
perf-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2985 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2984 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
smoke: VERDICT rotate PASS 30 frames, 3 buffers per plane, 59 releases in order, 0 dropped, 280 missed vblanks; composed 30 (layer 1 into layer 0, 15552000 pixels)
```

## End state, observed 2027-01-01

- Display units `weston-graphical-session`, `seatd-weston` and `display-manager` `active`, as found;
  `weston-units-snapshot.sh compare` says `SAME`.
- Governor restored (`RESTORE ok`) and read back `schedutil`; system state `running`.
- Temporary directory removed; no harness or driver process left ([`end-state.txt`](presented-extra-stm32mp257f-dk-2027-01-01/end-state.txt)).
- Nothing installed, no module loaded (the only `lsmod` difference is the use count of `ipv6`, 41 to 39), no reboot, no
  boot, udev or seat setting changed.
- Kernel log: the line count fell from 1342 to 1330 (the ring buffer had dropped old lines), so the count does not show
  what is new. The messages of the last 900 s were 23 `icmp: detected local route` network lines and nothing else.

## Not measured

A presented frame at a clock below the maximum; the cause of the late frames; the picture (no KVM still was taken); the
bench's blend in this session; other cores, sizes and formats; a presented frame through a shadow buffer (`DrmBlender`
has none).
