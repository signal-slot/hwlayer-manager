# Presented frames in the five blender modes on the OK3572-C (RK3572), A73 and A53, observed 2027-01-02

What a presented frame costs when `DrmBlender` writes it in place, directly or through a heap shadow:
`drm-harness --precompose --blend-mode M --overlay O --frame-records rotate` through a kernel lease of the primary plane
only, on one Cortex-A73 and one Cortex-A53 core of the Forlinx OK3572-C. Plan #506, item `modes-ok3572`. No code change.

**A CPU blend is not hardware composition.** This page is non-milestone timing evidence and never counts toward M1, M2
or M3. It recommends no default mode.

Tags: **observed 2027-01-02** (printed on the board or captured in this session), **inferred** (computed or concluded
from tagged figures), **read from source**, **not measured**. In the tables, `blend_us`, `commit_us`, the flip times, the
flip sequence numbers and the harness's counts are observed 2027-01-02; every median, difference, ratio and period count
is inferred from them. Figures of other dates say so.

The sets, each with the tag `a73` (cpu6) or `a53` (cpu0): `opinplace` and `opdirect` have the opaque overlay;
`pminplace`, `pmshadows1` (shadow, overlay read from its mapping) and `pmshadows3` (shadow, overlay copied to the heap
first) have the premultiplied half-alpha one. `control` is the opaque scene on two planes, not composed: runs 1 and 2 on
cpu6, runs 3 and 4 on cpu0.

**Recomputed 2027-01-02** (plan #506, item `audit-modes-a`) from the raw logs and `conditions.txt`: the derived figures (tables, run order, periods with R from the `output` record, time outside the blend, late frames, misses, bench and prediction tables, stills comparison) and the tags; changed: `commit_to_flip_us` in the per-run first-frame tables, 1 us too high in 27 rows (rounded to nearest instead of down).

## Result in short

5 runs of 300 frames per set and core; submission 1 (the modeset) is left out, so 1495 frames per cell.

| mode, overlay | A73 blend, ms | A73 periods per frame | A53 blend, ms | A53 periods per frame |
|---|---|---|---|---|
| in place, opaque | 142.097 | 9 | 147.630 | 10 |
| **direct, opaque** | **11.720** | **1 in 1372 frames, 2 in 123** | **10.178** | **1 in all 1495** |
| in place, premultiplied | 148.418 | 10 | 152.548 | 10 |
| shadow S1, premultiplied | 86.049 | 6 | 97.250 | 7 |
| shadow S3, premultiplied | 23.240 | 2 | 48.926 | 4 |

Blend times are medians of five run medians (inferred); periods come from the flip times (inferred).

- **Direct reaches one period per frame.** On the A53 every frame does, with 2.5 ms to spare at the median. On the A73 the
  median frame has only 0.14 ms to spare, and 8.2 % of the frames take two periods (inferred).
- **The A73's late share depends on the length of the run.** It was 2.6 % up to submission 237 and 29 % after it, where the
  base's moving bar first wraps around. One 3000-frame run under `schedutil` had 31 %
  (inferred, [below](#late-and-dropped-frames)).
- **No shadow mode reaches one period.** S3 misses it by 11.5 ms (A73) and 36.3 ms (A53), S1 by 74.2 and 84.6 ms (median,
  inferred). Both beat in place: S1 is 1.7 and 1.6 times as fast, S3 6.4 and 3.1 times (A73, A53; inferred).
- **Nothing fell back:** `path=` equals `mode=` in all 15000 compose records (observed 2027-01-02). No frame was dropped.
- All ten median period counts are the ones [predicted before the runs](../drm-blender-modes-expectation.md) (inferred).
- The KVM stills show the same picture for in place and the faster modes ([Picture](#picture)).

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source commit | `e2373c61eb1e` (tip of `main`) | observed 2027-01-02 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl; sha256 `897f9aab2408bd2cdf5e36bdbf3155eb06f075614ff1cfd0b00946977ee332c8`, equal on host and board | observed 2027-01-02 |
| Board | factory Buildroot image, Linux 6.12.58; cpu0 to cpu5 are Cortex-A53 (part 0xd03), cpu6 and cpu7 Cortex-A73 (0xd09) | observed 2027-01-02 |
| Output | `HDMI-A-1`, CRTC 94, 1920x1080, `refresh_mhz=60000` | observed 2027-01-02 |
| Refresh period R | 16.667 ms; the metrics files use `floor(1000000000 / refresh_mhz)` = 16666 us | inferred |
| Lease (composed) | connector 230, CRTC 94, primary plane 59, no overlay (`lease_check leased_planes=59`) | observed 2027-01-02 |
| Control planes | 59 and 149, over `--source master` | observed 2027-01-02 |
| Scene | 1920x1080 XRGB8888 base, 960x540 overlay, 518400 covered pixels; 3 buffers per plane | observed 2027-01-02 |
| Shadow memory | `heap_bytes` 8294400 (S1) and 16588800 (S3), 0 for the other modes | observed 2027-01-02 |
| Core | `taskset -c 6` (`a73`), `taskset -c 0` (`a53`) | observed 2027-01-02 |
| Display clients | Weston, started by `/etc/init.d/S49weston`; stopped with `display-guard.sh` for the whole session | observed 2027-01-02 |

```sh
# one composed run; M and O as in the mode table of scripts/presented-modes-board-run-README.md
drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --source kernel-lease --planes= \
    --precompose --blend-mode M --overlay O --frame-records --frames 300 rotate
# the two timed sessions, A73 first
presented-modes-board-run.sh --harness ./drm-harness --out timed --device /dev/dri/card0 --connector HDMI-A-1 \
    --cpu 6 --tag a73 --pin-governor --controls 2 --delay 10      # then --cpu 0 --tag a53
# bench, 3 runs per core, through precompose-bench-board-run.sh, label bench-a73, then bench-a53
drm-harness precompose-bench --device /dev/dri/card0 --sizes 960x540 \
    --paths blend,map,direct,shadow-frame,shadow-frame-copysrc --iterations 50
```

Order, UTC (observed 2027-01-02): smoke runs of 30 frames in every mode on both cores (all PASS, in no figure); 08:02 to
08:14 `a73`; 08:14 to 08:28 `a53`; to 08:32 both benches; from 08:37 the still runs. Each round ran every set once and
started one set later than the round before; controls ran before rounds 1 and 3. One detached script ran all of it up
to the end of the benches, with no login, no KVM capture and no sampler during the timed runs. The bench has its own 1 Hz
sampler. All 54 timed runs exited 0 with an empty stderr (observed 2027-01-02).

No warm-up was run: the [warm-up page](blend-warmup-ok3572-c-2027-01-01.md) of this board found none needed.

## Conditions

| Condition | `a73` timed | `a53` timed | Tag |
| --- | --- | --- | --- |
| Governor as found | `schedutil` on all three policies | `schedutil` on all three policies | observed 2027-01-02 |
| Governor before and after every run, policy of the pinned core | `performance` | `performance` | observed 2027-01-02 |
| Clock before and after every run, `scaling_cur_freq` | 2208000 kHz (the maximum) | 2112000 kHz (the maximum) | observed 2027-01-02 |
| Temperature before and after the runs, soc-thermal | 37.0 to 41.6 °C | 38.8 to 39.8 °C | observed 2027-01-02 |
| Temperature, hottest of the five zones | 38.8 to 43.5 °C | 40.7 to 42.5 °C | observed 2027-01-02 |
| Governor restore | `RESTORE schedutil ok` | `RESTORE schedutil ok` | observed 2027-01-02 |

- Between the start and the end of a run, clock and temperature are not measured.
- All four cooling devices read state 0 before the session and at its end (observed 2027-01-02).
- The temperatures lie in the range where the warm-up page saw no effect: soc up to 41.6 °C, hottest up to 43.5 °C.
- **Level check:** every in-place run median is within 0.15 % of the median of its set (limit 1 %), so no round was
  repeated (inferred).

Temperature before and after every run, and the two in-place blend medians of its round:

| run | start, UTC | soc °C before / after | hottest °C before / after | in-place medians of the round, opaque / premultiplied, ms |
|---|---|---|---|---|
| control-run1 | 08:02:23 | 37.0 / 37.9 | 38.8 / 38.8 | - |
| opinplacea73-run1 | 08:02:28 | 37.9 / 38.8 | 39.8 / 40.7 | 142.067 / 148.377 |
| opdirecta73-run1 | 08:03:13 | 38.8 / 38.8 | 40.7 / 41.6 | 142.067 / 148.377 |
| pminplacea73-run1 | 08:03:18 | 39.8 / 38.8 | 41.6 / 40.7 | 142.067 / 148.377 |
| pmshadows1a73-run1 | 08:04:08 | 38.8 / 38.8 | 41.6 / 41.6 | 142.067 / 148.377 |
| pmshadows3a73-run1 | 08:04:38 | 39.8 / 39.8 | 41.6 / 41.6 | 142.067 / 148.377 |
| opdirecta73-run2 | 08:04:48 | 39.8 / 39.8 | 41.6 / 41.6 | 142.237 / 148.597 |
| pminplacea73-run2 | 08:04:54 | 39.8 / 39.8 | 41.6 / 41.6 | 142.237 / 148.597 |
| pmshadows1a73-run2 | 08:05:44 | 39.8 / 39.8 | 41.6 / 41.6 | 142.237 / 148.597 |
| pmshadows3a73-run2 | 08:06:14 | 39.8 / 40.7 | 41.6 / 42.5 | 142.237 / 148.597 |
| opinplacea73-run2 | 08:06:24 | 39.8 / 39.8 | 42.5 / 41.6 | 142.237 / 148.597 |
| control-run2 | 08:07:10 | 39.8 / 39.8 | 42.5 / 41.6 | - |
| pminplacea73-run3 | 08:07:15 | 38.8 / 39.8 | 41.6 / 42.5 | 142.097 / 148.418 |
| pmshadows1a73-run3 | 08:08:05 | 39.8 / 39.8 | 42.5 / 42.5 | 142.097 / 148.418 |
| pmshadows3a73-run3 | 08:08:35 | 39.8 / 40.7 | 42.5 / 43.5 | 142.097 / 148.418 |
| opinplacea73-run3 | 08:08:45 | 40.7 / 40.7 | 43.5 / 42.5 | 142.097 / 148.418 |
| opdirecta73-run3 | 08:09:30 | 40.7 / 40.7 | 41.6 / 42.5 | 142.097 / 148.418 |
| pmshadows1a73-run4 | 08:09:36 | 40.7 / 40.7 | 42.5 / 42.5 | 142.006 / 148.407 |
| pmshadows3a73-run4 | 08:10:06 | 39.8 / 40.7 | 42.5 / 43.5 | 142.006 / 148.407 |
| opinplacea73-run4 | 08:10:16 | 41.6 / 40.7 | 43.5 / 42.5 | 142.006 / 148.407 |
| opdirecta73-run4 | 08:11:01 | 40.7 / 40.7 | 42.5 / 42.5 | 142.006 / 148.407 |
| pminplacea73-run4 | 08:11:07 | 40.7 / 40.7 | 42.5 / 42.5 | 142.006 / 148.407 |
| pmshadows3a73-run5 | 08:11:57 | 39.8 / 40.7 | 42.5 / 43.5 | 142.234 / 148.471 |
| opinplacea73-run5 | 08:12:07 | 40.7 / 40.7 | 43.5 / 42.5 | 142.234 / 148.471 |
| opdirecta73-run5 | 08:12:52 | 40.7 / 40.7 | 43.5 / 43.5 | 142.234 / 148.471 |
| pminplacea73-run5 | 08:12:58 | 40.7 / 40.7 | 42.5 / 42.5 | 142.234 / 148.471 |
| pmshadows1a73-run5 | 08:13:48 | 40.7 / 40.7 | 42.5 / 42.5 | 142.234 / 148.471 |
| control-run3 | 08:14:28 | 38.8 / 38.8 | 40.7 / 41.6 | - |
| opinplacea53-run1 | 08:14:33 | 38.8 / 39.8 | 41.6 / 41.6 | 147.582 / 152.548 |
| opdirecta53-run1 | 08:15:23 | 39.8 / 39.8 | 42.5 / 42.5 | 147.582 / 152.548 |
| pminplacea53-run1 | 08:15:28 | 39.8 / 39.8 | 42.5 / 42.5 | 147.582 / 152.548 |
| pmshadows1a53-run1 | 08:16:18 | 39.8 / 39.8 | 41.6 / 41.6 | 147.582 / 152.548 |
| pmshadows3a53-run1 | 08:16:54 | 39.8 / 39.8 | 41.6 / 42.5 | 147.582 / 152.548 |
| opdirecta53-run2 | 08:17:14 | 39.8 / 39.8 | 41.6 / 42.5 | 147.683 / 152.484 |
| pminplacea53-run2 | 08:17:19 | 39.8 / 39.8 | 42.5 / 42.5 | 147.683 / 152.484 |
| pmshadows1a53-run2 | 08:18:09 | 39.8 / 39.8 | 42.5 / 41.6 | 147.683 / 152.484 |
| pmshadows3a53-run2 | 08:18:44 | 39.8 / 39.8 | 41.6 / 41.6 | 147.683 / 152.484 |
| opinplacea53-run2 | 08:19:04 | 39.8 / 39.8 | 42.5 / 41.6 | 147.683 / 152.484 |
| control-run4 | 08:19:54 | 39.8 / 39.8 | 42.5 / 40.7 | - |
| pminplacea53-run3 | 08:19:59 | 38.8 / 39.8 | 41.6 / 42.5 | 147.554 / 152.483 |
| pmshadows1a53-run3 | 08:20:49 | 39.8 / 39.8 | 41.6 / 41.6 | 147.554 / 152.483 |
| pmshadows3a53-run3 | 08:21:25 | 39.8 / 39.8 | 42.5 / 41.6 | 147.554 / 152.483 |
| opinplacea53-run3 | 08:21:45 | 39.8 / 39.8 | 41.6 / 41.6 | 147.554 / 152.483 |
| opdirecta53-run3 | 08:22:35 | 39.8 / 39.8 | 41.6 / 42.5 | 147.554 / 152.483 |
| pmshadows1a53-run4 | 08:22:40 | 39.8 / 39.8 | 41.6 / 41.6 | 147.838 / 152.644 |
| pmshadows3a53-run4 | 08:23:15 | 39.8 / 39.8 | 41.6 / 41.6 | 147.838 / 152.644 |
| opinplacea53-run4 | 08:23:35 | 39.8 / 39.8 | 41.6 / 41.6 | 147.838 / 152.644 |
| opdirecta53-run4 | 08:24:25 | 39.8 / 39.8 | 41.6 / 41.6 | 147.838 / 152.644 |
| pminplacea53-run4 | 08:24:30 | 39.8 / 39.8 | 41.6 / 41.6 | 147.838 / 152.644 |
| pmshadows3a53-run5 | 08:25:21 | 38.8 / 39.8 | 41.6 / 41.6 | 147.630 / 152.603 |
| opinplacea53-run5 | 08:25:41 | 39.8 / 39.8 | 41.6 / 41.6 | 147.630 / 152.603 |
| opdirecta53-run5 | 08:26:31 | 39.8 / 39.8 | 41.6 / 41.6 | 147.630 / 152.603 |
| pminplacea53-run5 | 08:26:36 | 39.8 / 38.8 | 41.6 / 41.6 | 147.630 / 152.603 |
| pmshadows1a53-run5 | 08:27:26 | 39.8 / 39.8 | 41.6 / 41.6 | 147.630 / 152.603 |

## Timing by mode

Output of `scripts/presented-modes-table.py --refresh-us 16666.667`, unchanged except for the split by tag. Set names are
without the tag. `miss` is the return of the commit call after the previous flip, minus R: negative means that it
returned within one period.

### A73 (cpu6), tag `a73`

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 142.097 (142.006 to 142.237) | 0.198 (0.197 to 0.203) | 145.375 (145.365 to 145.386) | 9: 1495 | 0 (above 9) | 9: 1495 | 0: 1495 | 0 | 130.277 / 132.734 |
| opdirect | 5 | 1495 | 11.720 (11.716 to 11.723) | 0.177 (0.175 to 0.180) | 12.068 (12.064 to 12.074) | 1: 1372, 2: 123 | 123 (above 1) | 1: 1372, 2: 123 | 0: 1495 | 0 | -0.140 / 0.354 |
| pminplace | 5 | 1495 | 148.418 (148.377 to 148.597) | 0.201 (0.196 to 0.203) | 162.106 (162.093 to 162.108) | 10: 1495 | 0 (above 10) | 10: 1495 | 0: 1495 | 0 | 136.545 / 138.434 |
| pmshadows1 | 5 | 1495 | 86.049 (85.994 to 86.134) | 0.199 (0.199 to 0.214) | 95.421 (95.413 to 95.438) | 6: 1495 | 0 (above 6) | 6: 1495 | 0: 1495 | 0 | 74.194 / 75.010 |
| pmshadows3 | 5 | 1495 | 23.240 (23.168 to 23.350) | 0.199 (0.198 to 0.200) | 28.666 (28.661 to 28.669) | 2: 1495 | 0 (above 2) | 2: 1495 | 0: 1495 | 0 | 11.473 / 12.226 |

### A53 (cpu0), tag `a53`

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 147.630 (147.554 to 147.838) | 0.255 (0.246 to 0.261) | 162.910 (162.897 to 162.913) | 10: 1495 | 0 (above 10) | 10: 1495 | 0: 1495 | 0 | 135.011 / 137.525 |
| opdirect | 5 | 1495 | 10.178 (10.170 to 10.182) | 0.216 (0.209 to 0.217) | 12.938 (12.924 to 12.945) | 1: 1495 | 0 (above 1) | 1: 1495 | 0: 1495 | 0 | -2.520 / -1.486 |
| pminplace | 5 | 1495 | 152.548 (152.483 to 152.644) | 0.257 (0.257 to 0.259) | 162.927 (162.921 to 162.939) | 10: 1495 | 0 (above 10) | 10: 1495 | 0: 1495 | 0 | 139.883 / 142.411 |
| pmshadows1 | 5 | 1495 | 97.250 (97.231 to 97.287) | 0.261 (0.260 to 0.262) | 112.920 (112.915 to 112.928) | 7: 1495 | 0 (above 7) | 7: 1495 | 0: 1495 | 0 | 84.630 / 85.434 |
| pmshadows3 | 5 | 1495 | 48.926 (48.772 to 48.941) | 0.260 (0.259 to 0.263) | 62.882 (62.854 to 62.884) | 4: 1495 | 0 (above 4) | 4: 1495 | 0: 1495 | 0 | 36.300 / 37.137 |

- `flip_seq_diff` equals the periods between the flip times in all 16146 steady frames, controls included
  (`scripts/presented-periods.py`: `Verdict: agree`; inferred).
- In place agrees with the [2026-12-31 page](presented-compose-ok3572-c-2026-12-31.md): 0.3 % more on the A73 and 0.1 %
  less on the A53 (inferred), with the same 9 and 10 periods.

### Time outside the blend

`outside` is the time from the previous flip to the commit start plus the commit call without the blend: waking up, the
harness's redraw of the **whole base** and both bars, validation, and the commit itself. A frame takes one period only if
`outside` plus the blend fits in it. Medians of the run medians (lowest to highest run median); all inferred.

| set | previous flip to commit start, ms | `outside`, ms | `outside`, p5 to p95, ms | commit return to flip, ms |
|---|---|---|---|---|
| opinplacea73 | 4.626 (4.614 to 4.634) | 4.835 (4.824 to 4.843) | 4.666 to 5.011 | 3.085 (2.926 to 3.185) |
| opdirecta73 | 4.619 (4.606 to 4.622) | 4.807 (4.785 to 4.809) | 4.629 to 4.971 | 0.172 (0.167 to 0.178) |
| pminplacea73 | 4.560 (4.558 to 4.574) | 4.772 (4.770 to 4.783) | 4.686 to 4.949 | 13.474 (13.300 to 13.516) |
| pmshadows1a73 | 4.578 (4.563 to 4.588) | 4.789 (4.778 to 4.808) | 4.699 to 4.968 | 9.158 (9.060 to 9.202) |
| pmshadows3a73 | 4.667 (4.664 to 4.671) | 4.881 (4.876 to 4.891) | 4.805 to 4.984 | 5.194 (5.110 to 5.262) |
| control (cpu6) | 2.579 (2.576 to 2.583) | 2.676 (2.674 to 2.678) | 2.572 to 2.826 | 13.990 (13.989 to 13.991) |

| set | previous flip to commit start, ms | `outside`, ms | `outside`, p5 to p95, ms | commit return to flip, ms |
|---|---|---|---|---|
| opinplacea53 | 3.757 (3.754 to 3.769) | 4.028 (4.017 to 4.051) | 3.900 to 4.215 | 14.999 (14.793 to 15.083) |
| opdirecta53 | 3.728 (3.721 to 3.743) | 3.969 (3.949 to 3.982) | 3.835 to 4.178 | 2.520 (2.501 to 2.553) |
| pminplacea53 | 3.742 (3.729 to 3.745) | 4.006 (3.993 to 4.025) | 3.912 to 4.239 | 10.143 (10.046 to 10.177) |
| pmshadows1a53 | 3.748 (3.739 to 3.752) | 4.041 (4.027 to 4.045) | 3.936 to 4.237 | 15.365 (15.337 to 15.422) |
| pmshadows3a53 | 3.786 (3.782 to 3.811) | 4.073 (4.055 to 4.095) | 3.994 to 4.292 | 13.685 (13.640 to 13.820) |
| control (cpu0) | 2.410 (2.407 to 2.413) | 2.519 (2.515 to 2.523) | 2.417 to 2.720 | 14.147 (14.143 to 14.151) |

- `outside` is the same in every mode within 0.11 ms per core (inferred). The blend alone separates the modes.
- **The harness redraws the base before each commit, so more than one period does not by itself blame the blend.** Here
  `outside` takes 4.8 to 4.9 ms (A73) and 4.0 to 4.1 ms (A53) of the 16.7 ms (inferred).
- The A53 is faster in the redraw and in the direct path, the A73 in every mode that reads the destination (inferred).
  Why is not measured.

## First frame (modeset)

Submission 1 includes the modeset and is in no table above. By mode, A73 and then A53:

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 140.973 (140.611 to 141.108) | 2.724 (0.462 to 4.297) | 143.212 (141.082 to 145.288) |
| opdirect | 5 | 11.758 (11.700 to 11.827) | 13.245 (2.355 to 15.355) | 24.877 (13.932 to 26.969) |
| pminplace | 5 | 147.404 (146.490 to 147.776) | 12.875 (12.277 to 13.751) | 160.160 (159.932 to 160.393) |
| pmshadows1 | 5 | 85.635 (85.572 to 85.799) | 4.403 (2.846 to 5.987) | 89.856 (88.528 to 91.448) |
| pmshadows3 | 5 | 23.166 (22.953 to 23.425) | 11.842 (10.379 to 14.344) | 34.655 (33.422 to 37.586) |

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 146.730 (146.345 to 147.096) | 13.225 (0.957 to 15.503) | 160.175 (147.160 to 161.987) |
| opdirect | 5 | 10.345 (10.227 to 10.398) | 3.085 (0.813 to 6.499) | 13.170 (11.072 to 16.651) |
| pminplace | 5 | 151.871 (151.343 to 153.411) | 12.968 (10.709 to 15.961) | 164.870 (162.351 to 167.692) |
| pmshadows1 | 5 | 96.890 (96.821 to 97.085) | 11.745 (10.986 to 13.586) | 108.446 (107.733 to 110.271) |
| pmshadows3 | 5 | 48.925 (48.894 to 49.024) | 5.157 (3.567 to 5.729) | 53.942 (52.355 to 54.597) |

Each run, in us:

| log | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us |
|---|---|---|---|---|
| opinplacea73-run1 | 140973 | 144375 | 3402 | 144255 |
| opinplacea73-run2 | 141039 | 142791 | 1752 | 142671 |
| opinplacea73-run3 | 140611 | 143335 | 2724 | 143212 |
| opinplacea73-run4 | 140738 | 141200 | 462 | 141082 |
| opinplacea73-run5 | 141108 | 145405 | 4297 | 145288 |
| opdirecta73-run1 | 11700 | 14055 | 2355 | 13932 |
| opdirecta73-run2 | 11758 | 25003 | 13245 | 24877 |
| opdirecta73-run3 | 11743 | 27098 | 15355 | 26969 |
| opdirecta73-run4 | 11771 | 26399 | 14628 | 26276 |
| opdirecta73-run5 | 11827 | 15900 | 4073 | 15775 |
| pminplacea73-run1 | 147243 | 160520 | 13277 | 160393 |
| pminplacea73-run2 | 147776 | 160053 | 12277 | 159932 |
| pminplacea73-run3 | 146490 | 160241 | 13751 | 160121 |
| pminplacea73-run4 | 147404 | 160279 | 12875 | 160160 |
| pminplacea73-run5 | 147612 | 160356 | 12744 | 160238 |
| pmshadows1a73-run1 | 85635 | 89966 | 4331 | 89844 |
| pmshadows1a73-run2 | 85762 | 91552 | 5790 | 91440 |
| pmshadows1a73-run3 | 85580 | 91567 | 5987 | 91448 |
| pmshadows1a73-run4 | 85572 | 89975 | 4403 | 89856 |
| pmshadows1a73-run5 | 85799 | 88645 | 2846 | 88528 |
| pmshadows3a73-run1 | 23166 | 33545 | 10379 | 33422 |
| pmshadows3a73-run2 | 23358 | 37702 | 14344 | 37586 |
| pmshadows3a73-run3 | 23005 | 34167 | 11162 | 34044 |
| pmshadows3a73-run4 | 22953 | 34795 | 11842 | 34655 |
| pmshadows3a73-run5 | 23425 | 36521 | 13096 | 36402 |
| control-run1 | - | 13862 | - | 13792 |
| control-run2 | - | 11101 | - | 11037 |

| log | blend_us | commit_us | commit_minus_blend_us | commit_to_flip_us |
|---|---|---|---|---|
| opinplacea53-run1 | 146345 | 147302 | 957 | 147160 |
| opinplacea53-run2 | 146838 | 161992 | 15154 | 161847 |
| opinplacea53-run3 | 146628 | 162131 | 15503 | 161987 |
| opinplacea53-run4 | 147096 | 160321 | 13225 | 160175 |
| opinplacea53-run5 | 146730 | 158696 | 11966 | 158553 |
| opdirecta53-run1 | 10293 | 16792 | 6499 | 16651 |
| opdirecta53-run2 | 10345 | 11681 | 1336 | 11538 |
| opdirecta53-run3 | 10227 | 13312 | 3085 | 13170 |
| opdirecta53-run4 | 10398 | 11211 | 813 | 11072 |
| opdirecta53-run5 | 10367 | 15594 | 5227 | 15456 |
| pminplacea53-run1 | 152047 | 165015 | 12968 | 164870 |
| pminplacea53-run2 | 153411 | 166702 | 13291 | 166560 |
| pminplacea53-run3 | 151343 | 162552 | 11209 | 162404 |
| pminplacea53-run4 | 151871 | 167832 | 15961 | 167692 |
| pminplacea53-run5 | 151786 | 162495 | 10709 | 162351 |
| pmshadows1a53-run1 | 96845 | 108590 | 11745 | 108446 |
| pmshadows1a53-run2 | 96890 | 107876 | 10986 | 107733 |
| pmshadows1a53-run3 | 96821 | 110407 | 13586 | 110271 |
| pmshadows1a53-run4 | 96939 | 107993 | 11054 | 107847 |
| pmshadows1a53-run5 | 97085 | 109427 | 12342 | 109288 |
| pmshadows3a53-run1 | 48925 | 54082 | 5157 | 53942 |
| pmshadows3a53-run2 | 48934 | 52501 | 3567 | 52355 |
| pmshadows3a53-run3 | 48911 | 54623 | 5712 | 54486 |
| pmshadows3a53-run4 | 48894 | 53191 | 4297 | 53052 |
| pmshadows3a53-run5 | 49024 | 54753 | 5729 | 54597 |
| control-run3 | - | 7253 | - | 7180 |
| control-run4 | - | 14120 | - | 14042 |

## Late and dropped frames

A late frame is one that takes more periods than the most common count of its set. **Only `opdirecta73` has any: 123 of
1495 steady frames (8.2 %) took two periods.** In the other nine sets every steady frame took the same number. No frame
was dropped and no latch timed out (observed 2027-01-02). `missed_vblanks` counts refreshes without a new frame, which
every mode above one period has in every frame, and leaves out the interval after the first frame (read from source).

| log | periods: frames | flip_seq_diff: frames | presented | dropped | missed_vblanks | latch_timeouts |
|---|---|---|---|---|---|---|
| opinplacea73-run1 | 9: 299 | 9: 299 | 300 | 0 | 2384 | 0 |
| opinplacea73-run2 | 9: 299 | 9: 299 | 300 | 0 | 2384 | 0 |
| opinplacea73-run3 | 9: 299 | 9: 299 | 300 | 0 | 2384 | 0 |
| opinplacea73-run4 | 9: 299 | 9: 299 | 300 | 0 | 2384 | 0 |
| opinplacea73-run5 | 9: 299 | 9: 299 | 300 | 0 | 2384 | 0 |
| opdirecta73-run1 | 1: 289, 2: 10 | 1: 289, 2: 10 | 300 | 0 | 10 | 0 |
| opdirecta73-run2 | 1: 270, 2: 29 | 1: 270, 2: 29 | 300 | 0 | 28 | 0 |
| opdirecta73-run3 | 1: 273, 2: 26 | 1: 273, 2: 26 | 300 | 0 | 26 | 0 |
| opdirecta73-run4 | 1: 270, 2: 29 | 1: 270, 2: 29 | 300 | 0 | 29 | 0 |
| opdirecta73-run5 | 1: 270, 2: 29 | 1: 270, 2: 29 | 300 | 0 | 29 | 0 |
| pminplacea73-run1 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| pminplacea73-run2 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| pminplacea73-run3 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| pminplacea73-run4 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| pminplacea73-run5 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| pmshadows1a73-run1 | 6: 299 | 6: 299 | 300 | 0 | 1490 | 0 |
| pmshadows1a73-run2 | 6: 299 | 6: 299 | 300 | 0 | 1490 | 0 |
| pmshadows1a73-run3 | 6: 299 | 6: 299 | 300 | 0 | 1490 | 0 |
| pmshadows1a73-run4 | 6: 299 | 6: 299 | 300 | 0 | 1490 | 0 |
| pmshadows1a73-run5 | 6: 299 | 6: 299 | 300 | 0 | 1490 | 0 |
| pmshadows3a73-run1 | 2: 299 | 2: 299 | 300 | 0 | 298 | 0 |
| pmshadows3a73-run2 | 2: 299 | 2: 299 | 300 | 0 | 298 | 0 |
| pmshadows3a73-run3 | 2: 299 | 2: 299 | 300 | 0 | 298 | 0 |
| pmshadows3a73-run4 | 2: 299 | 2: 299 | 300 | 0 | 298 | 0 |
| pmshadows3a73-run5 | 2: 299 | 2: 299 | 300 | 0 | 298 | 0 |
| control-run1 | 1: 299 | 1: 299 | 300 | 0 | 0 | 0 |
| control-run2 | 1: 299 | 1: 299 | 300 | 0 | 0 | 0 |

| log | periods: frames | flip_seq_diff: frames | presented | dropped | missed_vblanks | latch_timeouts |
|---|---|---|---|---|---|---|
| opinplacea53-run1 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| opinplacea53-run2 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| opinplacea53-run3 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| opinplacea53-run4 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| opinplacea53-run5 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| opdirecta53-run1 | 1: 299 | 1: 299 | 300 | 0 | 0 | 0 |
| opdirecta53-run2 | 1: 299 | 1: 299 | 300 | 0 | 0 | 0 |
| opdirecta53-run3 | 1: 299 | 1: 299 | 300 | 0 | 0 | 0 |
| opdirecta53-run4 | 1: 299 | 1: 299 | 300 | 0 | 0 | 0 |
| opdirecta53-run5 | 1: 299 | 1: 299 | 300 | 0 | 0 | 0 |
| pminplacea53-run1 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| pminplacea53-run2 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| pminplacea53-run3 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| pminplacea53-run4 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| pminplacea53-run5 | 10: 299 | 10: 299 | 300 | 0 | 2682 | 0 |
| pmshadows1a53-run1 | 7: 299 | 7: 299 | 300 | 0 | 1788 | 0 |
| pmshadows1a53-run2 | 7: 299 | 7: 299 | 300 | 0 | 1788 | 0 |
| pmshadows1a53-run3 | 7: 299 | 7: 299 | 300 | 0 | 1788 | 0 |
| pmshadows1a53-run4 | 7: 299 | 7: 299 | 300 | 0 | 1788 | 0 |
| pmshadows1a53-run5 | 7: 299 | 7: 299 | 300 | 0 | 1788 | 0 |
| pmshadows3a53-run1 | 4: 299 | 4: 299 | 300 | 0 | 894 | 0 |
| pmshadows3a53-run2 | 4: 299 | 4: 299 | 300 | 0 | 894 | 0 |
| pmshadows3a53-run3 | 4: 299 | 4: 299 | 300 | 0 | 894 | 0 |
| pmshadows3a53-run4 | 4: 299 | 4: 299 | 300 | 0 | 894 | 0 |
| pmshadows3a53-run5 | 4: 299 | 4: 299 | 300 | 0 | 894 | 0 |
| control-run3 | 1: 299 | 1: 299 | 300 | 0 | 0 | 0 |
| control-run4 | 1: 299 | 1: 299 | 300 | 0 | 0 | 0 |

### The late frames of direct on the A73

- In the late frames the commit call returned 9 to 354 us after the next refresh was due, median 92 us (inferred). They
  miss by little: the median direct frame returns only 0.14 ms before it.
- The refresh takes a frame slightly late: 87 frames whose call returned 9 to 92 us after the due time still took one
  period, and 64 late ones returned within the same span (inferred).
- **They cluster.** All five runs together, by position in the run; the last column has, for each of the three
  destination buffers, the median draw time, the median blend time and the number of late frames:

| submissions | frames | late | draw ms | blend ms | by buffer: draw/blend/late |
|---|---|---|---|---|---|
| 2-60 | 295 | 5 | 4.609 | 11.710 | 1: 4.659/11.728/4; 2: 4.593/11.703/1; 3: 4.581/11.695/0 |
| 61-117 | 285 | 11 | 4.610 | 11.707 | 1: 4.662/11.725/7; 2: 4.592/11.695/1; 3: 4.587/11.698/3 |
| 118-177 | 300 | 12 | 4.597 | 11.720 | 1: 4.661/11.749/10; 2: 4.594/11.716/1; 3: 4.569/11.710/1 |
| 178-237 | 300 | 3 | 4.535 | 11.697 | 1: 4.584/11.711/3; 2: 4.515/11.693/0; 3: 4.507/11.677/0 |
| 238-300 | 315 | 92 | 4.712 | 11.749 | 1: 4.758/11.770/73; 2: 4.701/11.743/12; 3: 4.684/11.733/7 |

- `draw` is the time from the previous flip to the commit start. Submission 238 is the first one after the base's bar has
  reached the right edge and starts again at the left (x = `n * 8 mod 1889`, `n` from 0; read from source). From there to
  the end of the run the draw is 0.10 to 0.18 ms and the blend 0.03 to 0.05 ms longer than in the four rows above, which
  uses up the spare time (inferred). 92 of the 123 late frames are there.
- Destination buffer 1 is the slowest of the three, by 0.06 to 0.09 ms in the draw, and has 97 of the 123 (inferred).
- Why the bar position and the buffer matter is not measured.

**So 8.2 % is a figure of a 300-frame run, not of a long one.** The still run of this mode had 3000 frames: 918 of its 2999
steady frames (31 %) took two periods (inferred). It is one untimed run under `schedutil`, with a login and KVM captures
near its start, and is in no other timing figure here. Its clock during the run is not measured. The share moves with the
bar's passes: 36 % in submissions 238 to 473, 2 % in 474 to 945, and 39 % from 946 to the end (inferred).

| submissions | frames | late | draw ms | blend ms | by buffer: draw/blend/late |
|---|---|---|---|---|---|
| 2-117 | 116 | 4 | 4.627 | 11.717 | 1: 4.702/11.752/2; 2: 4.609/11.705/1; 3: 4.599/11.694/1 |
| 118-237 | 120 | 15 | 4.590 | 11.716 | 1: 4.625/11.768/13; 2: 4.542/11.694/1; 3: 4.524/11.703/1 |
| 238-473 | 236 | 86 | 4.719 | 11.747 | 1: 4.802/11.795/71; 2: 4.713/11.741/8; 3: 4.703/11.738/7 |
| 474-709 | 236 | 1 | 4.559 | 11.700 | 1: 4.642/11.735/0; 2: 4.550/11.690/1; 3: 4.536/11.682/0 |
| 710-945 | 236 | 9 | 4.564 | 11.713 | 1: 4.649/11.739/5; 2: 4.552/11.700/2; 3: 4.549/11.681/2 |
| 946-1181 | 236 | 63 | 4.684 | 11.743 | 1: 4.774/11.795/50; 2: 4.685/11.736/8; 3: 4.671/11.735/5 |
| 1182-1417 | 236 | 98 | 4.724 | 11.761 | 1: 4.804/11.799/79; 2: 4.712/11.741/9; 3: 4.699/11.744/10 |
| 1418-1999 | 582 | 236 | 4.718 | 11.755 | 1: 4.794/11.797/191; 2: 4.708/11.743/27; 3: 4.697/11.739/18 |
| 2000-2499 | 500 | 204 | 4.721 | 11.764 | 1: 4.803/11.802/164; 2: 4.711/11.745/26; 3: 4.698/11.739/14 |
| 2500-3000 | 501 | 202 | 4.722 | 11.755 | 1: 4.800/11.797/166; 2: 4.710/11.739/25; 3: 4.696/11.742/11 |

The A53 has the same small shifts in `opdirecta53` and no late frame: its closest commit call returned 1.49 ms before the
refresh (inferred).

## By how much a mode misses one period

From the `miss` column above, over 1495 frames per set; all inferred. The last column is R minus the median `outside`: the
longest blend that would still fit at the median.

| set | median miss, ms | largest miss, ms | median blend, ms | longest blend that fits, ms |
|---|---|---|---|---|
| opinplacea73 | 130.277 | 132.734 | 142.097 | 11.83 |
| opdirecta73 | none at the median (0.140 spare) | 0.354 | 11.720 | 11.86 |
| pminplacea73 | 136.545 | 138.434 | 148.418 | 11.89 |
| pmshadows1a73 | 74.194 | 75.010 | 86.049 | 11.88 |
| pmshadows3a73 | 11.473 | 12.226 | 23.240 | 11.79 |
| opinplacea53 | 135.011 | 137.525 | 147.630 | 12.64 |
| opdirecta53 | none (2.520 spare) | none (1.486 spare) | 10.178 | 12.70 |
| pminplacea53 | 139.883 | 142.411 | 152.548 | 12.66 |
| pmshadows1a53 | 84.630 | 85.434 | 97.250 | 12.63 |
| pmshadows3a53 | 36.300 | 37.137 | 48.926 | 12.59 |

A miss is a valid result. Without the redraw of the base, direct on the A73 would have room; S3 on the A73, at 23.2 ms,
would still not fit in one period (inferred).

## Comparison with the predictions

`scripts/presented-modes-vs-expectation.py` against [`drm-blender-modes-expectation.md`](../drm-blender-modes-expectation.md).
The verdicts judge the predictions, not the board. A73, then A53:

| set | runs | predicted periods | other possible periods | measured median periods | blend refuted outside ms | measured median blend ms | verdict |
|---|---|---|---|---|---|---|---|
| opinplace | 5 | 9 | none | 9 | 135.1 to 145.9 | 142.097 | as predicted |
| opdirect | 5 | 1 | 2 | 1 | 10.4 to 12.3 | 11.720 | as predicted |
| pminplace | 5 | 10 | none | 10 | 141.5 to 152.9 | 148.418 | as predicted |
| pmshadows1 | 5 | 6 | none | 6 | 81.6 to 89.6 | 86.049 | as predicted |
| pmshadows3 | 5 | 2 | none | 2 | 20.7 to 23.5 | 23.240 | as predicted |

| set | runs | predicted periods | other possible periods | measured median periods | blend refuted outside ms | measured median blend ms | verdict |
|---|---|---|---|---|---|---|---|
| opinplace | 5 | 10 | 9 | 10 | 141.1 to 152.2 | 147.630 | as predicted |
| opdirect | 5 | 1 | none | 1 | 9.1 to 10.6 | 10.178 | as predicted |
| pminplace | 5 | 10 | none | 10 | 145.5 to 157.0 | 152.548 | as predicted |
| pmshadows1 | 5 | 7 | none | 7 | 93.7 to 102.5 | 97.250 | as predicted |
| pmshadows3 | 5 | 4 | none | 4 | 46.9 to 51.6 | 48.926 | as predicted |

The prediction for direct on the A73 was 10.70 ms with 1.19 ms to spare, and named two periods as possible. The presented
blend is 1.0 ms longer, near the pessimistic end of 11.95 ms (inferred).

## Comparison with the bench

`scripts/presented-modes-vs-bench.py`: same pixels, same core, same session, governor `performance`, 3 bench runs of 50
iterations. The bench commits nothing and never was a presented frame. Its `premul100` overlay has no bar.

| group | runs presented / bench | presented blend us | bench case and path | bench us | difference us | ratio | presented pixels | bench covered |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A73 in place, opaque | 5 / 3 | 142097.0 | 960x540-opaque blend | 138330.8 | +3766.2 | 1.027 | 518400 | 518400 |
| A73 direct, opaque | 5 / 3 | 11720.0 | 960x540-opaque direct | 10033.1 | +1686.9 | 1.168 | 518400 | 518400 |
| A73 direct + map, opaque | 5 / 3 | 11720.0 | 960x540-opaque direct+map | 11704.8 (sum, inferred) | +15.2 | 1.001 | 518400 | 518400 |
| A73 in place, premultiplied | 5 / 3 | 148418.0 | 960x540-premul100 blend | 146181.7 | +2236.3 | 1.015 | 518400 | 518400 |
| A73 S1, premultiplied | 5 / 3 | 86049.0 | 960x540-premul100 shadow-frame | 84231.7 | +1817.3 | 1.022 | 518400 | 518400 |
| A73 S3, premultiplied | 5 / 3 | 23240.0 | 960x540-premul100 shadow-frame-copysrc | 21384.1 | +1855.9 | 1.087 | 518400 | 518400 |
| A53 in place, opaque | 5 / 3 | 147630.0 | 960x540-opaque blend | 144630.4 | +2999.6 | 1.021 | 518400 | 518400 |
| A53 direct, opaque | 5 / 3 | 10178.0 | 960x540-opaque direct | 8311.0 | +1867.0 | 1.225 | 518400 | 518400 |
| A53 direct + map, opaque | 5 / 3 | 10178.0 | 960x540-opaque direct+map | 10030.6 (sum, inferred) | +147.4 | 1.015 | 518400 | 518400 |
| A53 in place, premultiplied | 5 / 3 | 152548.0 | 960x540-premul100 blend | 149392.6 | +3155.4 | 1.021 | 518400 | 518400 |
| A53 S1, premultiplied | 5 / 3 | 97250.0 | 960x540-premul100 shadow-frame | 95112.0 | +2138.0 | 1.022 | 518400 | 518400 |
| A53 S3, premultiplied | 5 / 3 | 48926.0 | 960x540-premul100 shadow-frame-copysrc | 47216.1 | +1709.9 | 1.036 | 518400 | 518400 |

- In place and S1 present within 2.7 % of the bench (inferred).
- Direct is 1.7 to 1.9 ms longer than the bench's `direct` alone. With the bench's `map` added the two agree within 1.5 %
  (inferred), as expected: `DrmBlender` maps the buffers in each blend, the bench outside its timer (read from source).
- S3 is 1.9 ms (A73, 8.7 %) and 1.7 ms (A53, 3.6 %) longer than the bench, about the cost of `map` (inferred).

## Picture

One still per mode from the NanoKVM on the HDMI output, in separate untimed runs on cpu6 under `schedutil`. No keyboard or
mouse input was sent.

| Still | Mode, overlay | Frames in the run | Frame index `n` | Base bar x | Overlay bar x |
|---|---|---|---|---|---|
| [`still-opinplace.jpg`](presented-modes-ok3572-c-2027-01-02/still-opinplace.jpg) | in place, opaque | 600 | 20 | 160 | 640 |
| [`still-opdirect.jpg`](presented-modes-ok3572-c-2027-01-02/still-opdirect.jpg) | direct, opaque | 3000 | 237 | 7 | 518 |
| [`still-pminplace.jpg`](presented-modes-ok3572-c-2027-01-02/still-pminplace.jpg) | in place, premultiplied | 400 | 70 | 560 | 1040 |
| [`still-pmshadows1.jpg`](presented-modes-ok3572-c-2027-01-02/still-pmshadows1.jpg) | S1, premultiplied | 600 | 249 | 103 | 614 |
| [`still-pmshadows3.jpg`](presented-modes-ok3572-c-2027-01-02/still-pmshadows3.jpg) | S3, premultiplied | 1800 | 911 | 1621 | 1265 |

![S3 with the premultiplied overlay: blue screen, centred dark red rectangle, one white bar in each](presented-modes-ok3572-c-2027-01-02/still-pmshadows3.jpg)

**In place and the faster modes show the same picture for the same overlay** (observed 2027-01-02, by eye and by
`scripts/presented-stills-compare.py`): `VERDICT: PASS` for in place against direct, and for in place against S1 and S3.
The mean colours of base and overlay differ by 0.00 steps and the overlay's edges by 0 pixels. The moving bars are left out of that
comparison. Seen by eye, they are whole and where one frame index puts them, and the base's bar shows through the
translucent overlay in the `pminplace` still.

- **Which run a still shows:** the capture lags. The first two captures of the first still run still showed the Weston
  desktop while debugfs listed only the harness's plane 59 as active (observed 2027-01-02). So four captures were taken
  in a row (three for `opinplace`) and the last one kept. In each, the two bar positions fit exactly one frame index of
  the run, and that frame flipped within a second of the burst's first capture call (inferred). The logs are
  `stillrun-<set>.log.gz`.
- A still is one frame through a lossy JPEG capture. It does not show tearing, other frames, or differences of a few
  colour steps. The A53 runs have no still: not measured.
- The still runs were longer or shorter than the runbook's 600 frames so that each lasted about a minute.

## Verdict lines

All 54 timed runs, observed 2027-01-02; none failed. The smoke and still runs are in `conditions.txt`.

```text
opinplacea73-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2384 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea73-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2384 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea73-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2384 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea73-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2384 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea73-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2384 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opdirecta73-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 10 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta73-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 28 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta73-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 26 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta73-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 29 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta73-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 29 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
pminplacea73-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea73-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea73-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea73-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea73-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pmshadows1a73-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a73-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a73-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a73-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a73-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows3a73-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a73-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a73-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a73-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a73-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 298 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
opinplacea53-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea53-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea53-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea53-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea53-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opdirecta53-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta53-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta53-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta53-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta53-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
pminplacea53-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea53-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea53-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea53-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea53-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2682 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pmshadows1a53-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a53-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a53-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a53-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a53-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows3a53-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a53-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a53-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a53-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a53-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 894 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
```

## End state

Observed 2027-01-02, 08:44 UTC:

- **Weston runs again:** `DISPLAY-GUARD restored init.d/S49weston active`; `weston`, `weston-keyboard` and
  `weston-desktop-shell` are running as found, and the KVM shows the desktop. `HDMI-A-1` and `DSI-1` are enabled as found.
- **Governors read back:** `schedutil` on policy0, policy4 and policy6, as found.
- The work directory and the display guard's state file are removed; `/tmp`, `/dev/shm` and the home directory list as
  before. No harness, driver or bench process is left.
- Same boot and same module list as at the start. Nothing was installed, no module loaded, and no boot, DRM, udev or seat
  setting changed.

## Raw files

In [`presented-modes-ok3572-c-2027-01-02/`](presented-modes-ok3572-c-2027-01-02/):

- `<set><tag>-run<N>.log` and `<set><tag>-run<N>-metrics.txt` (output of `compose-latch-metrics.py --refresh-us 16666`) for
  the sets `opinplace`, `opdirect`, `pminplace`, `pmshadows1` and `pmshadows3`, tags `a73` and `a53`;
  `bench-<tag>-run<N>.log`.
- `control-run1.log` to `control-run4.log`. The driver named them `controla73-run1`, `controla73-run2`, `controla53-run1` and
  `controla53-run2`, and `conditions.txt` still does; `check-presented-compose-page.sh` knows only the untagged form.
- `still-<set>.jpg` and `stillrun-<set>.log.gz`.
- `conditions.txt`: as found and end state, preflight, sha256, session script, dry run, meta, `DONE`, pin and restore files,
  the snapshot before and after every run, the bench's samples, the smoke and still runs' verdict lines, and the two scripts
  behind the tables of time outside the blend, single runs and position in the run.

Empty `.err` files are not kept.

## Not measured

- Why the draw and the direct blend take longer after the bar wraps, and why destination buffer 1 is slower.
- The late share of direct on the A73 in a long run under the `performance` governor.
- Clock and temperature inside a run; temperatures above those in the table.
- The picture of the A53 runs, and of any frame but the five stills.
- An unpinned run, other cores, other sizes, formats or overlay coverage, DMA-BUF bindings, and the DSI output.
- A client that does not redraw the whole base for each frame.
