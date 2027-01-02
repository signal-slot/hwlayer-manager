# STM32MP257F-DK: presented composed frames in all blender modes, observed 2027-01-02

What a presented frame costs on the STM32MP257F-DK (ST LTDC, 2x Cortex-A35) in each mode of `DrmBlender`: in place and
direct with an opaque overlay; in place, shadow S1 and shadow S3 with a premultiplied one. 5 interleaved runs of 300
frames per set, 2 uncomposed controls, then the bench. Plan #506, item `modes-stm32`. No code change.

**A CPU blend is not hardware composition.** This is non-milestone portability and timing evidence and never counts
toward M1, M2 or M3. The page recommends no default mode.

Tags: **observed 2027-01-02** (printed on the board, or a statistic of those values), **inferred** (a subtraction
between records, a ratio, a count by time or a conclusion), **read from source**, **not measured**. The board clock is not
synchronised; the run date is `date -u` of the task machine. Board identifiers are left out.

## Result in short

| set | mode, overlay | blend ms | refresh periods per frame | median miss of one period, ms |
| --- | --- | --- | --- | --- |
| `opinplace` | in place, opaque | 167.426 | 11 in 1479 of 1495 frames, else 12 to 14 | 156.47 |
| `opdirect` | direct, opaque | 11.111 | **2 in 1495 of 1495** | **0.05** |
| `pminplace` | in place, premultiplied | 172.500 | 11 in 1449 of 1495, else 12 to 14 | 161.50 |
| `pmshadows1` | shadow S1, premultiplied | 118.239 | 8 in 1474 of 1495, else 9 or 10 | 107.34 |
| `pmshadows3` | shadow S3, premultiplied | 65.486 | 5 in 1485 of 1495, else 6 or 7 | 54.67 |

Blend times are medians of five run medians, submission 1 left out (observed 2027-01-02); periods are inferred from flip
timestamps, misses are inferred.

- **No mode reaches one refresh period here.** Direct comes closest and still takes 2 periods in every frame: 30 frames per
  second instead of 5.5 in place (inferred).
- **Direct misses narrowly, and not because of the blend alone.** The harness spends 5.36 ms redrawing before the commit,
  and the commit returns 0.05 ms after the period's end at the median. 627 of the 1495 frames returned up to 0.38 ms *before*
  the end and were still too late (inferred; [below](#by-how-much-a-mode-misses-one-period)).
- The blend is 15.1 times shorter with direct, 1.46 times with S1 and 2.63 times with S3 than in place with the same overlay
  (inferred).
- No frame fell back: `path=` equals `mode=` in all 7500 composed frames. 0 dropped frames, 0 latch timeouts, no failed run
  (observed 2027-01-02).
- In the KVM stills, direct shows the same picture as in place for the opaque overlay, and S1 and S3 the same as in place
  for the premultiplied one (observed 2027-01-02, one frame each).

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `e3d04fd5`, no change to harness, engine or scripts | observed 2027-01-02 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl, sha256 `897f9aab2408bd2cdf5e36bdbf3155eb06f075614ff1cfd0b00946977ee332c8`; binary and scripts equal on host and board | observed 2027-01-02 |
| Board | OpenSTLinux, kernel `6.6.129`, up 46 minutes at the start, not rebooted by this session | observed 2027-01-02 |
| Device, output | `/dev/dri/card0` (`stm`), HDMI-A-1, connector 32, CRTC 41, 1920x1080, `refresh_mhz=60000`; R = 16666 us | observed 2027-01-02; R inferred |
| Lease | `--source kernel-lease --planes=`: `leased_planes=34 engine_planes=34`, the primary plane only | observed 2027-01-02 |
| Control | 2 runs of the uncomposed scene with `--source master`, on `planes=34,42` | observed 2027-01-02 |
| Scene | `rotate`: a 960x540 overlay in a 1920x1080 base, 518400 pixels blended per frame. The premultiplied overlay is half-alpha red with an opaque white bar | pixels observed 2027-01-02; scene read from source |
| Shadow memory | `heap_bytes` 8294400 (S1), 16588800 (S3), 0 in the other modes | observed 2027-01-02 |
| Core | `taskset -c 0` for every harness and bench run | observed 2027-01-02 |
| Display clients | `display-manager`, `weston-graphical-session` and `seatd-weston` stopped with `display-guard.sh` before the smoke runs, restored after the stills | observed 2027-01-02 |

Each timed run, with the mode `M` and overlay `O` from the first table, and each control:

```sh
taskset -c 0 ./drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --blend-mode M --overlay O --frame-records --frames 300 rotate
taskset -c 0 ./drm-harness --device /dev/dri/card0 --source master --frame-records --frames 300 rotate
```

Order: a 30-frame smoke run of every mode (all PASS, in no table); then one detached script with
`presented-modes-board-run.sh ... --cpu 0 --pin-governor --controls 2 --delay 10` (about 16 minutes, each round starting one
set later, the controls before rounds 1 and 3) and the bench right after it; then the stills. All 27 timed runs and 3 bench runs
exited 0 with an empty stderr. Nobody logged in and no picture was taken until the bench had ended (observed 2027-01-02).

The board has no `setsid`, so the script was started with `nohup`. There was **no warm-up**, as the
[warm-up page](blend-warmup-stm32mp257f-dk-2027-01-01.md) advises for this board.

## Conditions

| Item | Found | Timed runs | Bench | After the restore |
| --- | --- | --- | --- | --- |
| Governor (one policy, cpu0 and cpu1) | `schedutil` | `performance` | `performance` | `schedutil` |
| Clock | 1500000 kHz | 1500000 kHz in all 54 snapshots | 1500000 kHz in all 152 samples, one a second | 1500000 kHz |
| Temperature `cpu-thermal` | 49.9 °C | 48.6 to 51.8 °C | 50.1 to 51.2 °C | 50.0 °C |
| Temperature `soc-thermal` | 49.3 °C | 47.9 to 51.1 °C | 49.4 to 50.3 °C | 49.3 °C |
| Cooling states (CPU, GPU) | 0, 0 | 0, 0 before and after the set | 0, 0 after | 0, 0 |

All observed 2027-01-02. Cpufreq's `total_trans` read 17639 before and after the timed runs, so no clock change
through cpufreq happened in between (inferred). Clock and temperature *inside* a timed run are not measured.

The warm-up page covers up to 51.0 °C; this session read up to 51.8 °C before a run. The in-place level did not move with it.
Medians of rounds 1 to 5: 167.338, 167.512, 167.378, 167.480 and 167.426 ms (opaque) and 172.500, 172.494, 172.459, 172.547
and 172.515 ms (premultiplied) (observed 2027-01-02), all within 0.06 % of the set's median (inferred). No round was repeated.

## Steady frames

Made by `scripts/presented-modes-table.py --refresh-us 16666`, submission 1 left out. `blend ms` and `dropped` are
observed 2027-01-02, all other columns inferred from observed timestamps and sequence numbers.

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 167.426 (167.338 to 167.512) | 0.281 (0.280 to 0.285) | 177.954 (177.945 to 177.973) | 11: 1479, 12: 11, 13: 4, 14: 1 | 16 (above 11) | 11: 1479, 12: 11, 13: 4, 14: 1 | 0: 1495 | 0 | 156.472 / 202.262 |
| opdirect | 5 | 1495 | 11.111 (11.103 to 11.128) | 0.227 (0.217 to 0.242) | 27.976 (27.938 to 27.986) | 2: 1495 | 0 (above 2) | 2: 1495 | 0: 1495 | 0 | 0.051 / 11.582 |
| pminplace | 5 | 1495 | 172.500 (172.459 to 172.547) | 0.281 (0.280 to 0.283) | 178.017 (177.960 to 178.035) | 11: 1449, 12: 42, 13: 2, 14: 2 | 46 (above 11) | 11: 1449, 12: 42, 13: 2, 14: 2 | 0: 1495 | 0 | 161.504 / 209.627 |
| pmshadows1 | 5 | 1495 | 118.239 (118.097 to 118.480) | 0.300 (0.297 to 0.300) | 127.964 (127.937 to 127.991) | 8: 1474, 9: 18, 10: 3 | 21 (above 8) | 8: 1474, 9: 18, 10: 3 | 0: 1495 | 0 | 107.339 / 139.334 |
| pmshadows3 | 5 | 1495 | 65.486 (65.328 to 65.591) | 0.298 (0.297 to 0.299) | 77.860 (77.849 to 77.873) | 5: 1485, 6: 9, 7: 1 | 10 (above 5) | 5: 1485, 6: 9, 7: 1 | 0: 1495 | 0 | 54.674 / 82.647 |

`commit without blend` includes printing the `compose` record (read from source), so it is an upper bound.
`flip_seq_diff` agrees with the timestamps in all 7475 frames
([`periods.md`](presented-modes-stm32mp257f-dk-2027-01-02/periods.md), inferred).

**Control**, uncomposed on two planes, runs 1 and 2, medians without submission 1: commit 0.108 and 0.116 ms
(observed 2027-01-02); commit to flip 14.183 and 14.168 ms; 1 period in all 598 frames, `flip_seq_diff` 1 in all (inferred). So the
output and the harness's loop hold 60 Hz when nothing is composed.

Per run, medians over 299 frames. Blend, temperatures, dropped, missed and timeouts are observed 2027-01-02, the rest inferred. Every
snapshot read `performance` and 1500000 kHz:

| run | soc / cpu before, °C | soc / cpu after, °C | blend ms | lowest / highest blend ms | commit without blend ms | commit to flip ms | periods: frames | dropped | `missed_vblanks` | `latch_timeouts` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace-run1 | 48.6 / 49.2 | 49.9 / 50.8 | 167.338 | 166.575 / 183.654 | 0.283 | 177.953 | 11: 297, 12: 2 | 0 | 2982 | 0 |
| opinplace-run2 | 50.9 / 51.5 | 50.2 / 50.9 | 167.512 | 166.611 / 213.169 | 0.281 | 177.945 | 11: 296, 12: 1, 13: 1, 14: 1 | 0 | 2986 | 0 |
| opinplace-run3 | 50.8 / 51.6 | 50.1 / 51.0 | 167.378 | 166.524 / 203.962 | 0.281 | 177.973 | 11: 294, 12: 4, 13: 1 | 0 | 2986 | 0 |
| opinplace-run4 | 50.8 / 51.6 | 50.3 / 51.1 | 167.480 | 166.628 / 198.452 | 0.285 | 177.957 | 11: 295, 12: 3, 13: 1 | 0 | 2985 | 0 |
| opinplace-run5 | 50.9 / 51.7 | 50.4 / 51.2 | 167.426 | 166.575 / 208.635 | 0.280 | 177.954 | 11: 297, 12: 1, 13: 1 | 0 | 2983 | 0 |
| opdirect-run1 | 49.9 / 50.7 | 49.8 / 50.5 | 11.118 | 10.974 / 17.272 | 0.242 | 27.986 | 2: 299 | 0 | 298 | 0 |
| opdirect-run2 | 50.6 / 51.3 | 49.8 / 50.5 | 11.111 | 10.988 / 16.117 | 0.217 | 27.938 | 2: 299 | 0 | 298 | 0 |
| opdirect-run3 | 50.5 / 51.2 | 49.9 / 50.7 | 11.103 | 10.980 / 17.641 | 0.227 | 27.980 | 2: 299 | 0 | 298 | 0 |
| opdirect-run4 | 50.8 / 51.6 | 50.1 / 50.8 | 11.128 | 10.978 / 16.477 | 0.235 | 27.965 | 2: 299 | 0 | 298 | 0 |
| opdirect-run5 | 51.1 / 51.8 | 50.1 / 51.0 | 11.106 | 10.982 / 14.061 | 0.227 | 27.976 | 2: 299 | 0 | 298 | 0 |
| pminplace-run1 | 50.1 / 50.9 | 50.1 / 51.0 | 172.500 | 171.625 / 208.938 | 0.281 | 178.035 | 11: 288, 12: 10, 13: 1 | 0 | 2992 | 0 |
| pminplace-run2 | 50.1 / 50.8 | 50.3 / 51.0 | 172.494 | 171.605 / 201.470 | 0.283 | 177.960 | 11: 289, 12: 9, 13: 1 | 0 | 2990 | 0 |
| pminplace-run3 | 49.3 / 50.0 | 50.1 / 50.9 | 172.459 | 171.580 / 187.810 | 0.281 | 178.017 | 11: 289, 12: 10 | 0 | 2990 | 0 |
| pminplace-run4 | 50.7 / 51.5 | 50.5 / 51.3 | 172.547 | 171.686 / 217.382 | 0.281 | 177.986 | 11: 294, 12: 4, 14: 1 | 0 | 2987 | 0 |
| pminplace-run5 | 50.4 / 51.3 | 50.2 / 51.0 | 172.515 | 171.488 / 220.725 | 0.280 | 178.019 | 11: 289, 12: 9, 14: 1 | 0 | 2992 | 0 |
| pmshadows1-run1 | 50.3 / 51.0 | 50.0 / 50.7 | 118.097 | 117.486 / 147.118 | 0.300 | 127.943 | 8: 295, 9: 2, 10: 2 | 0 | 2092 | 0 |
| pmshadows1-run2 | 50.7 / 51.4 | 50.1 / 51.0 | 118.480 | 117.873 / 141.588 | 0.300 | 127.937 | 8: 294, 9: 5 | 0 | 2091 | 0 |
| pmshadows1-run3 | 50.7 / 51.3 | 50.0 / 50.7 | 118.253 | 117.507 / 139.663 | 0.300 | 127.964 | 8: 294, 9: 5 | 0 | 2091 | 0 |
| pmshadows1-run4 | 50.5 / 51.1 | 50.4 / 51.2 | 118.239 | 117.534 / 145.173 | 0.298 | 127.991 | 8: 294, 9: 4, 10: 1 | 0 | 2092 | 0 |
| pmshadows1-run5 | 50.6 / 51.3 | 50.0 / 50.9 | 118.178 | 117.512 / 140.258 | 0.297 | 127.985 | 8: 297, 9: 2 | 0 | 2088 | 0 |
| pmshadows3-run1 | 50.5 / 51.3 | 50.1 / 51.0 | 65.566 | 65.137 / 85.398 | 0.298 | 77.849 | 5: 296, 6: 3 | 0 | 1195 | 0 |
| pmshadows3-run2 | 50.5 / 51.4 | 50.3 / 51.2 | 65.328 | 64.901 / 87.226 | 0.298 | 77.865 | 5: 298, 7: 1 | 0 | 1194 | 0 |
| pmshadows3-run3 | 50.5 / 51.2 | 50.2 / 51.1 | 65.591 | 65.158 / 89.205 | 0.299 | 77.873 | 5: 298, 6: 1 | 0 | 1193 | 0 |
| pmshadows3-run4 | 50.8 / 51.6 | 50.4 / 51.3 | 65.486 | 65.052 / 77.667 | 0.297 | 77.860 | 5: 297, 6: 2 | 0 | 1194 | 0 |
| pmshadows3-run5 | 50.9 / 51.7 | 50.4 / 51.3 | 65.466 | 65.064 / 81.267 | 0.298 | 77.860 | 5: 296, 6: 3 | 0 | 1195 | 0 |

The controls read 47.9 / 48.6 °C before and 50.6 / 51.2 °C after run 1, and 48.8 / 49.4 and 49.3 / 50.0 °C around run 2, with 0
missed vblanks each (observed 2027-01-02).

## First frame (modeset)

Submission 1 sets the mode and is in none of the figures above. Blend and commit are observed 2027-01-02, the rest inferred:

| run | blend ms | commit without blend ms | commit ms | commit to flip ms |
| --- | --- | --- | --- | --- |
| opinplace-run1 | 163.192 | 4.689 | 167.881 | 168.245 |
| opinplace-run2 | 168.416 | 6.996 | 175.412 | 175.698 |
| opinplace-run3 | 169.429 | 15.274 | 184.703 | 184.978 |
| opinplace-run4 | 175.169 | 8.561 | 183.730 | 184.008 |
| opinplace-run5 | 184.828 | 8.267 | 193.095 | 193.372 |
| opdirect-run1 | 11.540 | 1.468 | 13.008 | 13.353 |
| opdirect-run2 | 11.971 | 15.094 | 27.065 | 27.345 |
| opdirect-run3 | 11.869 | 4.313 | 16.182 | 16.463 |
| opdirect-run4 | 12.456 | 12.315 | 24.771 | 25.052 |
| opdirect-run5 | 12.150 | 15.604 | 27.754 | 27.955 |
| pminplace-run1 | 170.523 | 10.468 | 180.991 | 181.338 |
| pminplace-run2 | 169.331 | 14.872 | 184.203 | 184.465 |
| pminplace-run3 | 171.565 | 7.299 | 178.864 | 179.094 |
| pminplace-run4 | 177.438 | 14.994 | 192.432 | 192.799 |
| pminplace-run5 | 175.494 | 11.873 | 187.367 | 187.727 |
| pmshadows1-run1 | 117.637 | 2.624 | 120.261 | 120.578 |
| pmshadows1-run2 | 135.171 | 7.280 | 142.451 | 142.668 |
| pmshadows1-run3 | 121.870 | 4.303 | 126.173 | 126.502 |
| pmshadows1-run4 | 116.964 | 13.401 | 130.365 | 130.718 |
| pmshadows1-run5 | 120.552 | 3.528 | 124.080 | 124.368 |
| pmshadows3-run1 | 66.643 | 15.334 | 81.977 | 82.242 |
| pmshadows3-run2 | 64.681 | 9.539 | 74.220 | 74.503 |
| pmshadows3-run3 | 67.834 | 14.234 | 82.068 | 82.331 |
| pmshadows3-run4 | 65.750 | 8.494 | 74.244 | 73.600 |
| pmshadows3-run5 | 66.694 | 9.084 | 75.778 | 76.038 |

The commit without the blend takes 1.47 to 15.60 ms here, against 0.22 to 0.30 ms later (inferred). In `pmshadows3-run4` the
flip time lies 0.64 ms before the return of the commit (inferred). The controls' first commits took 5.879 and 4.779 ms
(observed 2027-01-02).

## Late and dropped frames

- Dropped frames and latch timeouts: 0 in all 27 runs (observed 2027-01-02).
- **Against 60 Hz, every composed frame is late**, by 1 period with direct, 4 with S3, 7 with S1 and 10 in place, or more
  (inferred). That is the `missed_vblanks` of the table.
- **Against its own rhythm**, frames with more periods than the set's most common count: 16 in place opaque, 0 direct, 46 in
  place premultiplied, 21 S1, 10 S3 (inferred).
- In 92 of these 93 frames the blend was more than 2 ms longer than the set's median (inferred). The exception is submission
  145 of `pmshadows1-run4`, where the time before the commit was 15.3 ms instead of 5.4 ms (inferred).
- `pminplace` has the most because a usual frame has only 5.2 ms to spare before the next period, against 10.2 ms for
  `opinplace` (medians, inferred). Direct has none because it has 16.6 ms to spare: it only just misses the earlier flip.
- In most runs there are longer blends about 1 to 1.5 s after the run's start, and in the longer runs again about 10 to 12 s
  after it (direct's runs end at 10 s), in every set (inferred). The cause is not measured. The board's own services kept
  running.

## By how much a mode misses one period

Time from the previous flip to the return of the commit call, minus R. Positive means it returned too late. All inferred,
over the 1495 steady frames of a set:

| set | median ms | smallest ms | largest ms | flip to commit start, median ms |
| --- | --- | --- | --- | --- |
| `opinplace` | +156.472 | +155.291 | +202.262 | 5.380 |
| `opdirect` | **+0.051** | -0.378 | +11.582 | 5.362 |
| `pminplace` | +161.504 | +160.240 | +209.627 | 5.338 |
| `pmshadows1` | +107.339 | +106.303 | +139.334 | 5.371 |
| `pmshadows3` | +54.674 | +53.929 | +82.647 | 5.472 |

**The harness redraws the whole base before each commit**, and that is in the 5.3 to 5.5 ms before the commit start. So more
than one period does not by itself blame the blend. For in place, S1 and S3 it does not decide: their blends alone are longer
than a period. **For direct it does** (inferred).

**Returning before the end of the period is not enough on this board.** 627 direct frames did, by up to 0.378 ms, and none was
shown in that period. `flip_ns` is the end of the vertical blank on LTDC
([source note](../presented-frame-flip-time-source.md), read from source), so a commit has to arrive earlier. Over all sets, the
frame that made its flip with the least time to spare returned 0.499 ms before it, and the earliest that still missed one
returned 0.687 ms before it. So the cut-off is not sharp and lies roughly 0.5 to 0.7 ms before `flip_ns` (inferred), close to the
blank's length of about 0.67 ms.

So the median direct frame would have to be about **0.55 to 0.74 ms shorter** to flip after one period (inferred), and 95 % of
the frames about 2.1 ms shorter, since the 95th percentile of the miss is +1.44 ms (inferred). Turned round: with the commit
call at 11.34 ms, a client that needs less than about 4.6 ms between flip and commit should make one period at the median
(inferred; no such run was made).

## Against the bench

`precompose-bench`, 3 runs of 50 iterations, same session, core and governor, 960x540; the bench commits nothing. Table of
`scripts/presented-modes-vs-bench.py`: times observed 2027-01-02, differences and ratios inferred.

| group | runs presented / bench | presented blend us | bench case and path | bench us | difference us | ratio | presented pixels | bench covered |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace | 5 / 3 | 167426.0 | 960x540-opaque blend | 161401.1 | +6024.9 | 1.037 | 518400 | 518400 |
| opdirect | 5 / 3 | 11111.0 | 960x540-opaque direct | 8951.7 | +2159.3 | 1.241 | 518400 | 518400 |
| pminplace | 5 / 3 | 172500.0 | 960x540-premul100 blend | 166273.1 | +6226.9 | 1.037 | 518400 | 518400 |
| pmshadows1 | 5 / 3 | 118239.0 | 960x540-premul100 shadow-frame | 113609.9 | +4629.1 | 1.041 | 518400 | 518400 |
| pmshadows3 | 5 / 3 | 65486.0 | 960x540-premul100 shadow-frame-copysrc | 62120.2 | +3365.8 | 1.054 | 518400 | 518400 |

- Direct is the one with a large relative difference, 24 %. The bench maps the buffers outside its timer, `DrmBlender` maps
  both in every blend (read from source). Adding the bench's `map` of 1.872 ms gives 10.824 ms, and the presented blend is then
  0.29 ms or 3 % longer (inferred). That the mapping is the cause is not measured.
- The bench alone would have promised one period: 8.95 ms, or 10.82 ms with mapping, is well inside 16.67 ms. The redraw and
  the cut-off take the rest (inferred).

All paths of this bench. Median of the three run medians, and the three in brackets, in ms, observed 2027-01-02. `map` is the
mapping of both buffers with a touch of every page; the rows after each `shadow-frame` path are its parts:

| bench path | opaque | premul100 |
| --- | --- | --- |
| `blend` | 161.401 (161.665 / 161.315 / 161.401) | 166.273 (166.537 / 166.273 / 166.252) |
| `direct` | 8.952 (8.954 / 8.950 / 8.952) | - |
| `map` | 1.872 (1.874 / 1.872 / 1.856) | 1.780 (1.780 / 1.781 / 1.763) |
| `map-unmap` | 0.256 (0.256 / 0.257 / 0.251) | 0.255 (0.255 / 0.257 / 0.252) |
| `map-touch` | 1.612 (1.612 / 1.612 / 1.600) | 1.521 (1.524 / 1.521 / 1.506) |
| `shadow-frame` | 108.406 (108.497 / 108.318 / 108.406) | 113.610 (113.344 / 113.610 / 113.894) |
| `shadow-frame-refresh` | 17.521 (17.585 / 17.521 / 17.497) | 17.647 (17.475 / 17.647 / 17.803) |
| `shadow-frame-blend` | 89.314 (89.291 / 89.314 / 89.388) | 94.340 (94.242 / 94.340 / 94.355) |
| `shadow-frame-copy` | 1.511 (1.552 / 1.507 / 1.511) | 1.550 (1.528 / 1.550 / 1.669) |
| `shadow-frame-copysrc` | 60.555 (60.647 / 60.555 / 60.520) | 62.120 (61.947 / 62.120 / 62.415) |
| `shadow-frame-copysrc-source` | 17.857 (17.857 / 17.862 / 17.826) | 17.841 (17.882 / 17.841 / 17.831) |
| `shadow-frame-copysrc-refresh` | 17.554 (17.625 / 17.552 / 17.554) | 17.607 (17.472 / 17.607 / 17.855) |
| `shadow-frame-copysrc-blend` | 23.619 (23.619 / 23.598 / 23.678) | 25.047 (25.047 / 25.124 / 25.042) |
| `shadow-frame-copysrc-copy` | 1.439 (1.484 / 1.432 / 1.439) | 1.523 (1.480 / 1.523 / 1.640) |

The logs also hold `premul25`, not used here. Earlier figures for the same paths are on the
[page of 2026-12-31](precompose-bench-stm32mp257f-dk-2026-12-31.md).

## Against the prediction

[`drm-blender-modes-expectation.md`](../drm-blender-modes-expectation.md) was written before the runs. Table of
`scripts/presented-modes-vs-expectation.py` (verdicts inferred; they judge the prediction, not the board):

| set | runs | predicted periods | other possible periods | measured median periods | blend refuted outside ms | measured median blend ms | verdict |
|---|---|---|---|---|---|---|---|
| opinplace | 5 | 11 | none | 11 | 156.8 to 172.5 | 167.426 | as predicted |
| opdirect | 5 | 1 | 2 | 2 | 9.2 to 11.9 | 11.111 | possible |
| pminplace | 5 | 11 | none | 11 | 161.6 to 177.8 | 172.500 | as predicted |
| pmshadows1 | 5 | 8 | none | 8 | 112.7 to 125.9 | 118.239 | as predicted |
| pmshadows3 | 5 | 5 | none | 5 | 61.6 to 69.6 | 65.486 | as predicted |

Direct got the page's second count, 2, which it had named as possible because of this cut-off. Its separate statement on the time
outside the blend (5.46 to 6.03 ms) holds in every set, with medians of 5.59 to 5.81 ms (inferred).

## Picture

One still per mode, from separate untimed runs under `schedutil` after the bench (`still-<set>.log`; PASS, no fallback).
Saved by the KVM, 1920x1080, metadata removed (observed 2027-01-02).

| in place | faster modes |
| --- | --- |
| `opinplace` ![opinplace](presented-modes-stm32mp257f-dk-2027-01-02/still-opinplace.jpg) | `opdirect` ![opdirect](presented-modes-stm32mp257f-dk-2027-01-02/still-opdirect.jpg) |
| `pminplace` ![pminplace](presented-modes-stm32mp257f-dk-2027-01-02/still-pminplace.jpg) | `pmshadows1` ![pmshadows1](presented-modes-stm32mp257f-dk-2027-01-02/still-pmshadows1.jpg) |
| | `pmshadows3` ![pmshadows3](presented-modes-stm32mp257f-dk-2027-01-02/still-pmshadows3.jpg) |

`scripts/presented-stills-compare.py` gives `VERDICT: PASS` for `opinplace` with `opdirect`, and for `pminplace`,
`pmshadows1` and `pmshadows3` with each other: same mean colour of base and overlay and the same overlay edges, each with a
difference of 0 ([output](presented-modes-stm32mp257f-dk-2027-01-02/stills-compare.txt), observed 2027-01-02). **So the faster modes show the same picture as
in place for the same overlay**, apart from the position of the moving bars. Where the base's bar lies under the premultiplied
overlay, it shows as a pink stripe (the `pmshadows3` still; in the other two the bar is outside the overlay).

**Which run a still belongs to.** The KVM hands out an old picture on the first request after a change, so a later one was
used. The bar positions give the frame, counted from 0; that frame flipped this long before the picture was saved:

| still | frame | age at the save |
| --- | --- | --- |
| `opinplace` | 33 | 5.2 s |
| `opdirect` | 133 | 0.5 s |
| `pminplace` | 22 | 0.7 s |
| `pmshadows1` | 39 | 0.5 s |
| `pmshadows3` | 63 | 0.4 s |

All inferred, from the log's flip times and the board's uptime, to within about 1 s. The ages fit each still's own run.

A still is one frame through a lossy capture. It says nothing about other frames, tearing or differences of a few colour
steps.

## VERDICT lines

Observed 2027-01-02. No run failed.

```text
opinplace-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2982 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2986 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2986 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2985 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplace-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2983 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opdirect-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirect-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
pminplace-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2992 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2990 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2990 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2987 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplace-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2992 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pmshadows1-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2092 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2091 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2091 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2092 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2088 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows3-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1195 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1194 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1193 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1194 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1195 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
```

## End state

All observed 2027-01-02, read on the board after the last run:

- Display services running: `weston-graphical-session`, `seatd-weston` and `display-manager` restored by `display-guard.sh` and
  `active`, system state `running`; a KVM picture showed Weston's launcher again (not kept).
- Governor read back `schedutil`, as found; cooling states 0.
- The temporary directory and the guard's state file were removed; no harness, driver or bench process left.
- Nothing installed, no module loaded (same module list), no reboot (same boot id), no boot, DRM, udev or seat setting
  changed. The KVM's keyboard and mouse were not used.
- Kernel log: 37 new lines, all `icmp: detected local route` network messages, as in the earlier sessions.

## Raw files

In [`presented-modes-stm32mp257f-dk-2027-01-02/`](presented-modes-stm32mp257f-dk-2027-01-02/): `<set>-run<N>.log` with its
`-metrics.txt`; `control-run1.log`, `control-run2.log`; `bench-run1.log` to `bench-run3.log`; `still-<set>.log` and
`still-<set>.jpg`; `stills-compare.txt`; `modes-table.md` and `periods.md` (output of `presented-modes-table.py` and
`presented-periods.py`); `conditions.txt` with the checksums, the preflight, every snapshot, the bench samples, the smoke
verdicts, the helper scripts and the end state.

## Not measured

- A direct frame without the harness's redraw of the base, which would show whether direct reaches one period on this board.
- `schedutil` in the new modes, the other core, other sizes, DMA-BUF bindings, and shadow modes with an opaque overlay.
- The picture of a timed run, and tearing.
- What makes single blends longer, and temperatures above 51.8 °C.
