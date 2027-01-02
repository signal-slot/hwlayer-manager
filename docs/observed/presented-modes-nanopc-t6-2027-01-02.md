# Presented composed frames in every blender mode on the NanoPC-T6 (RK3588, VOP2), A76 and A55, 2027-01-02

Does a pre-composed frame stop missing refreshes when `DrmBlender` writes it directly or through a heap shadow?
`drm-harness --precompose --blend-mode M --overlay O --frame-records rotate` on `HDMI-A-1` at 1920x1080@60, 960x540
overlay on a 1920x1080 base, 5 runs of 300 frames per set, once on a Cortex-A76 and once on a Cortex-A55 core.
Plan #506, item `modes-t6`. No code change.

**A CPU blend is not hardware composition.** This is non-milestone portability and timing evidence and never counts toward M1, M2 or M3.
The page recommends no default mode.

Tags: **observed 2027-01-02** (printed on the board in this session), **inferred** (a subtraction, ratio, count or
statistic over observed values), **read from source**, **not measured**. Every figure in the tables is observed
2027-01-02, or a statistic of such values (inferred), unless a line says otherwise. Host names, addresses and serial
numbers are left out.

**Recomputed 2027-01-02** (plan #506, item `audit-modes-a`) from the raw logs and `conditions.txt`: the derived figures (tables, run order, periods with R from the `output` record, late frames, misses, bench and prediction tables) and the tags; changed: the clock row of the conditions table, which gave cpu0 1800 MHz and cpu4 2400 MHz around every run, true only of the core in use; not recomputable: the warm-up table's temperatures before each run (the raw files hold those after).

## Result in short

Steady frames: submission 1 (the modeset) is left out. Medians of the 5 run medians; periods from the flip timestamps,
1495 frames per set (inferred from observed 2027-01-02).

| set | what it is | A76 blend ms | A76 periods: share of frames | A55 blend ms | A55 periods: share of frames |
| --- | --- | --- | --- | --- | --- |
| `opinplace` | in place, opaque | 140.956 | 9 (5 to 11); none at 1 | 111.232 | 8: all |
| `opdirect` | direct, opaque | 2.752 | **1: all** | 9.757 | **1: 83.5 %**, 2: 16.5 % |
| `pminplace` | in place, premultiplied | 139.366 | 9 (6 to 11); none at 1 | 115.477 | 8: all |
| `pmshadows1` | shadow, mapped overlay (S1), premultiplied | 45.329 | 3: 62.1 %, 4: 37.9 % | 77.060 | 6: all |
| `pmshadows3` | shadow, overlay copied to heap first (S3), premultiplied | 10.851 | **1: 85.2 %**, 2: 14.8 % | 41.186 | 3: all but one frame (4) |

- **Direct on the A76 is the only composed set that made every refresh** (inferred).
- **Direct on the A55 and S3 on the A76 make most refreshes, not all.** In their late frames the commit call returned a
  median 0.16 ms (A55 direct) and 0.30 ms (A76 S3) after the period had ended, at most 1.12 and 1.04 ms (inferred).
- **S1 reaches one period on neither core, and S3 does not on the A55.** Against in place, S1 saves 6 periods on
  the A76 and 2 on the A55, and S3 saves 5 on the A55 ([by how much they miss](#by-how-much-a-mode-misses-one-period)).
- No frame was dropped in any run (observed 2027-01-02), and all ten sets came out as the page written
  [before the runs](../drm-blender-modes-expectation.md) predicted ([below](#against-the-predictions)).
- The harness redraws the whole base before each commit, so more than one period does not by itself blame the blend.
- The picture is not measured: the KVM refused the connection.

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source | `e2373c61eb1e`, no code changed | observed 2027-01-02 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl; sha256 `897f9aab2408bd2cdf5e36bdbf3155eb06f075614ff1cfd0b00946977ee332c8` on host and board | observed 2027-01-02 |
| Board, kernel | NanoPC-T6, `6.18.55-current-rockchip64` | observed 2027-01-02 |
| Output | `/dev/dri/card0`, `HDMI-A-1`, connector 84, CRTC 81, 1920x1080, `refresh_mhz=60000`. Refresh period 16666.667 us for the tables; the `-metrics.txt` files use its floor, 16666 | observed 2027-01-02 (period inferred) |
| Lease | kernel lease, primary plane 33 and Esmart plane 57, in all 50 composed logs; `plan step=rotate layers=2 assigned=1 planes=57`, so one usable plane and a frame that must be composed ([why not the primary alone](#lease)) | observed 2027-01-02 |
| Control | `--source master`, the opaque scene uncomposed on planes 57 and 63, 2 runs per core | observed 2027-01-02 |
| Cores | `taskset -c 4` (A76, tag `a76`), `taskset -c 0` (A55, tag `a55`) | observed 2027-01-02 |
| Display clients | none: `display-guard.sh detect` printed nothing and no process held a DRM node. Nothing was stopped. The text console was on plane 33 | observed 2027-01-02 |
| Heap of the modes | `heap_bytes`: 0 in place and direct, 8294400 for S1, 16588800 for S3 | observed 2027-01-02 |
| Path | `path=` equals the mode in all 300 `compose` records of every composed run, so the shadow was never replaced by a blend in place | observed 2027-01-02 |

The runs were made by `scripts/presented-modes-board-run.sh`, which printed them first with `--dry-run` and then ran a
30-frame smoke round per core (all 10 passed, in no figure). Per core, one after the other and without a pause:

```sh
# warm-up, counts toward nothing: 8 runs on the A76, 5 on the A55
taskset -c N drm-harness --device /dev/dri/card0 --source kernel-lease --planes=57 --precompose --blend-mode in-place --overlay opaque --frame-records --frames 300 rotate
# timed: 5 rounds of the five sets, each round starting one set later, a control before rounds 1 and 3
presented-modes-board-run.sh --harness ./harness-planes57.sh --out timed --device /dev/dri/card0 --cpu N --tag T --pin-governor --controls 2
# bench reference, 3 runs
precompose-bench-board-run.sh --harness ./drm-harness --out bench --label bench-T --runs 3 --cpu N --pin-governor -- --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes 960x540 --paths blend,map,direct,shadow-frame,shadow-frame-copysrc --iterations 50
```

Order, UTC (observed 2027-01-02): A76 warm-up 07:04:03 to 07:10:11, timed to 07:20:36, bench to 07:21:51; A55 warm-up
07:22:02 to 07:25:22, timed to 07:36:32, bench to 07:38:15. No ssh session was open and no sampler ran during warm-up
and timed runs; the bench script samples once a second.

### Lease

The driver always passes `--planes=` (the primary plane only). Run once by hand, that is refused by the planner here, as
on the [2026-12-31 page](presented-compose-nanopc-t6-2026-12-31.md#lease) (observed 2027-01-02, `lease-primary-only.log`):

    VERDICT rotate FAIL frame 0: validate: Plan(NoPlane { layer: 1, reasons: IN_USE }); 0 of 30 frames presented; precompose: no composition, the frames fit the planes

So the driver was given a small wrapper as `--harness`, which changes `--planes=` to `--planes=57`, the lease of the
baseline, and then replaces itself with the harness. Its text is in `conditions.txt`. Driver and harness are unchanged.

## Conditions

| | before the session | during every timed run | end state | Tag |
| --- | --- | --- | --- | --- |
| Governor | `ondemand` on all three policies | `performance` on the policy of the core in use | `ondemand` on all three | observed 2027-01-02 |
| Clock | cpu0 1800 MHz, cpu4 600 MHz | just before and after each run: cpu4 2400 MHz in the A76 runs, cpu0 1800 MHz in the A55 runs; the other of the two, still on `ondemand`, read 408 to 1800 MHz (cpu0) and 408 MHz (cpu4); not sampled inside the runs | cpu0 1800 MHz, cpu4 408 MHz | observed 2027-01-02 |
| Temperature, package zone | 49.0 °C | 51.8 to 53.6 °C | 49.0 °C | observed 2027-01-02 |

### Warm-up

| run | package °C, before / after | median blend ms |
| --- | --- | --- |
| warmupa76-run1 | 48.1 / 49.9 | 143.837 |
| warmupa76-run2 | 50.8 / 50.8 | 135.630 |
| warmupa76-run3 | 50.8 / 51.8 | 137.036 |
| warmupa76-run4 | 51.8 / 51.8 | 138.076 |
| warmupa76-run5 | 51.8 / 51.8 | 137.345 |
| warmupa76-run6 | 51.8 / 51.8 | 139.929 |
| warmupa76-run7 | 52.7 / 52.7 | 137.826 |
| warmupa76-run8 | 52.7 / 52.7 | 136.880 |
| warmupa55-run1 | 51.8 / 52.7 | 111.177 |
| warmupa55-run2 | 52.7 / 52.7 | 111.307 |
| warmupa55-run3 | 52.7 / 52.7 | 111.214 |
| warmupa55-run4 | 52.7 / 52.7 | 111.278 |
| warmupa55-run5 | 52.7 / 52.7 | 111.287 |

- **A55: settled** by the runbook's rule (last three medians within 0.5 %, temperature within 1 °C) after 5 runs.
- **A76: the temperature settled, the blend did not**, and the warm-up was stopped at 8 runs instead of the runbook's 20.
  Its run medians move by several percent in no direction while the temperature is constant. This is the spread that the
  [2026-12-31](presented-compose-nanopc-t6-2026-12-31.md) and [2027-01-01](presented-extra-nanopc-t6-2027-01-01.md) pages
  already show, so more warm-up was not expected to remove it (inferred). Its cause is not measured.

### Level in every round

Median in-place blend per run in ms, and its difference from the median of the five:

| core | set | round 1 | round 2 | round 3 | round 4 | round 5 |
| --- | --- | --- | --- | --- | --- | --- |
| A76 | opinplace | 136.614 (-3.1 %) | 141.379 (+0.3 %) | 137.108 (-2.7 %) | 140.956 (+0.0 %) | 141.970 (+0.7 %) |
| A76 | pminplace | 139.298 (-0.0 %) | 139.982 (+0.4 %) | 140.180 (+0.6 %) | 139.366 (+0.0 %) | 134.686 (-3.4 %) |
| A55 | opinplace | 111.243 (+0.0 %) | 111.232 (+0.0 %) | 111.170 (-0.1 %) | 111.242 (+0.0 %) | 111.118 (-0.1 %) |
| A55 | pminplace | 115.477 (+0.0 %) | 115.387 (-0.1 %) | 115.405 (-0.1 %) | 115.486 (+0.0 %) | 115.535 (+0.1 %) |

- **A55:** every round within 0.1 %: one level.
- **A76:** rounds 1, 3 and 5 each have one in-place run about 3 % low, beyond the runbook's 1 % limit. **They were not
  repeated.** The limit is there to find a temperature step; here the package zone stayed between 51.8 and 53.6 °C, the
  other in-place run of the same round is within 0.7 %, and single frames of one run range from 82 to 171 ms. Repeating
  would have picked runs near the middle out of a random spread. All runs are in the tables. The 3 % is small against
  the differences between the modes (a factor of 3 or more).
- So whether the A76 blend also moves with temperature is not measured: the spread would hide a 3 % step.

## Tables of `presented-modes-table.py`

`python3 -I scripts/presented-modes-table.py --refresh-us 16666.667 <raw directory>`, steady frames. Times in ms: median of
the run medians (lowest to highest run median). The last column is how long after one period, counted from the previous
flip, the commit call returned; negative is in time.

### Cortex-A76

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 140.956 (136.614 to 141.970) | 0.088 (0.087 to 0.093) | 147.226 (147.204 to 147.272) | 5: 1, 6: 92, 7: 4, 8: 67, 9: 705, 10: 326, 11: 300 | 626 (above 9) | 5: 1, 6: 92, 7: 4, 8: 67, 9: 705, 10: 326, 11: 300 | 0: 1495 | 0 | 125.634 / 158.882 |
| opdirect | 5 | 1495 | 2.752 (2.744 to 2.841) | 0.052 (0.048 to 0.060) | 13.986 (13.822 to 13.996) | 1: 1495 | 0 (above 1) | 1: 1495 | 0: 1495 | 0 | -11.146 / -8.804 |
| pminplace | 5 | 1495 | 139.366 (134.686 to 140.180) | 0.088 (0.087 to 0.091) | 147.234 (147.177 to 147.277) | 6: 102, 7: 1, 8: 1, 9: 764, 10: 286, 11: 341 | 627 (above 9) | 6: 102, 7: 1, 8: 1, 9: 764, 10: 286, 11: 341 | 0: 1495 | 0 | 125.624 / 157.912 |
| pmshadows1 | 5 | 1495 | 45.329 (45.266 to 45.457) | 0.102 (0.100 to 0.106) | 47.348 (47.255 to 48.449) | 3: 928, 4: 567 | 567 (above 3) | 3: 928, 4: 567 | 0: 1495 | 0 | 31.631 / 43.316 |
| pmshadows3 | 5 | 1495 | 10.851 (10.833 to 10.975) | 0.098 (0.097 to 0.121) | 15.157 (13.947 to 15.187) | 1: 1273, 2: 222 | 222 (above 1) | 1: 1273, 2: 222 | 0: 1495 | 0 | -2.949 / 1.038 |

### Cortex-A55

| set | runs | steady frames | blend ms | commit without blend ms | commit to flip ms | periods: frames | frames above the most common | flip_seq_diff: frames | flip_seq_diff minus periods: frames | dropped | miss ms, median / largest |
|---|---|---|---|---|---|---|---|---|---|---|---|
| opinplace | 5 | 1495 | 111.232 (111.118 to 111.243) | 0.142 (0.139 to 0.145) | 126.667 (126.649 to 126.674) | 8: 1495 | 0 (above 8) | 8: 1495 | 0: 1495 | 0 | 101.374 / 110.998 |
| opdirect | 5 | 1495 | 9.757 (9.744 to 9.760) | 0.077 (0.076 to 0.079) | 10.297 (10.285 to 10.301) | 1: 1249, 2: 246 | 246 (above 1) | 1: 1249, 2: 246 | 0: 1495 | 0 | -0.397 / 1.124 |
| pminplace | 5 | 1495 | 115.477 (115.387 to 115.535) | 0.144 (0.142 to 0.144) | 126.670 (126.669 to 126.687) | 8: 1495 | 0 (above 8) | 8: 1495 | 0: 1495 | 0 | 105.622 / 115.594 |
| pmshadows1 | 5 | 1495 | 77.060 (77.009 to 77.186) | 0.180 (0.179 to 0.183) | 93.329 (93.189 to 93.335) | 6: 1495 | 0 (above 6) | 6: 1495 | 0: 1495 | 0 | 67.335 / 77.066 |
| pmshadows3 | 5 | 1495 | 41.186 (41.128 to 41.228) | 0.199 (0.198 to 0.199) | 43.278 (43.171 to 43.306) | 3: 1494, 4: 1 | 1 (above 3) | 3: 1494, 4: 1 | 0: 1495 | 0 | 31.512 / 40.854 |

`flip_seq_diff` equals the periods from the flip timestamps in every frame of every set (inferred).

### Every run

The `missed_vblanks` column is the harness's own count (observed 2027-01-02).

| run | package °C | governor, MHz before / after | median blend ms | lowest / highest frame ms | periods: frames | dropped | missed_vblanks |
| --- | --- | --- | --- | --- | --- | --- | --- |
| opinplacea76-run1 | 52.7 / 52.7 | performance, 2400 / 2400 | 136.614 | 81.624 / 168.657 | 5: 1, 6: 37, 7: 1, 8: 6, 9: 136, 10: 58, 11: 60 | 0 | 2442 |
| opinplacea76-run2 | 53.6 / 52.7 | performance, 2400 / 2400 | 141.379 | 82.261 / 168.812 | 6: 18, 8: 8, 9: 141, 10: 70, 11: 62 | 0 | 2519 |
| opinplacea76-run3 | 52.7 / 52.7 | performance, 2400 / 2400 | 137.108 | 81.963 / 171.433 | 6: 19, 8: 11, 9: 152, 10: 60, 11: 57 | 0 | 2493 |
| opinplacea76-run4 | 52.7 / 52.7 | performance, 2400 / 2400 | 140.956 | 112.236 / 168.796 | 7: 2, 8: 25, 9: 148, 10: 64, 11: 60 | 0 | 2541 |
| opinplacea76-run5 | 52.7 / 52.7 | performance, 2400 / 2400 | 141.970 | 81.911 / 168.679 | 6: 18, 7: 1, 8: 17, 9: 128, 10: 74, 11: 61 | 0 | 2510 |
| opdirecta76-run1 | 52.7 / 52.7 | performance, 2400 / 2400 | 2.841 | 2.122 / 3.581 | 1: 299 | 0 | 0 |
| opdirecta76-run2 | 52.7 / 51.8 | performance, 2400 / 2400 | 2.744 | 1.739 / 3.584 | 1: 299 | 0 | 0 |
| opdirecta76-run3 | 52.7 / 51.8 | performance, 2400 / 2400 | 2.752 | 1.739 / 3.687 | 1: 299 | 0 | 0 |
| opdirecta76-run4 | 51.8 / 51.8 | performance, 2400 / 2400 | 2.751 | 1.741 / 3.532 | 1: 299 | 0 | 0 |
| opdirecta76-run5 | 52.7 / 52.7 | performance, 2400 / 2400 | 2.758 | 1.742 / 3.654 | 1: 299 | 0 | 0 |
| pminplacea76-run1 | 51.8 / 52.7 | performance, 2400 / 2400 | 139.298 | 83.073 / 170.355 | 6: 19, 9: 160, 10: 48, 11: 72 | 0 | 2522 |
| pminplacea76-run2 | 51.8 / 52.7 | performance, 2400 / 2400 | 139.982 | 83.054 / 170.429 | 6: 19, 9: 157, 10: 54, 11: 69 | 0 | 2522 |
| pminplacea76-run3 | 52.7 / 52.7 | performance, 2400 / 2400 | 140.180 | 82.971 / 170.282 | 6: 7, 9: 157, 10: 68, 11: 67 | 0 | 2568 |
| pminplacea76-run4 | 51.8 / 52.7 | performance, 2400 / 2400 | 139.366 | 82.686 / 170.437 | 6: 18, 8: 1, 9: 149, 10: 63, 11: 68 | 0 | 2531 |
| pminplacea76-run5 | 52.7 / 52.7 | performance, 2400 / 2400 | 134.686 | 83.052 / 170.431 | 6: 39, 7: 1, 9: 141, 10: 53, 11: 65 | 0 | 2451 |
| pmshadows1a76-run1 | 52.7 / 52.7 | performance, 2400 / 2400 | 45.266 | 32.996 / 55.639 | 3: 196, 4: 103 | 0 | 699 |
| pmshadows1a76-run2 | 52.7 / 52.7 | performance, 2400 / 2400 | 45.279 | 32.977 / 55.633 | 3: 188, 4: 111 | 0 | 707 |
| pmshadows1a76-run3 | 52.7 / 52.7 | performance, 2400 / 2400 | 45.382 | 40.084 / 55.602 | 3: 177, 4: 122 | 0 | 718 |
| pmshadows1a76-run4 | 52.7 / 52.7 | performance, 2400 / 2400 | 45.329 | 33.014 / 55.803 | 3: 185, 4: 114 | 0 | 710 |
| pmshadows1a76-run5 | 52.7 / 52.7 | performance, 2400 / 2400 | 45.457 | 42.035 / 55.903 | 3: 182, 4: 117 | 0 | 713 |
| pmshadows3a76-run1 | 52.7 / 52.7 | performance, 2400 / 2400 | 10.842 | 8.473 / 13.307 | 1: 261, 2: 38 | 0 | 38 |
| pmshadows3a76-run2 | 52.7 / 52.7 | performance, 2400 / 2400 | 10.833 | 8.489 / 13.430 | 1: 255, 2: 44 | 0 | 44 |
| pmshadows3a76-run3 | 52.7 / 52.7 | performance, 2400 / 2400 | 10.872 | 8.505 / 13.430 | 1: 275, 2: 24 | 0 | 24 |
| pmshadows3a76-run4 | 51.8 / 52.7 | performance, 2400 / 2400 | 10.975 | 9.532 / 13.517 | 1: 231, 2: 68 | 0 | 68 |
| pmshadows3a76-run5 | 52.7 / 52.7 | performance, 2400 / 2400 | 10.851 | 8.495 / 13.460 | 1: 251, 2: 48 | 0 | 48 |
| control-run1 | 53.6 / 51.8 | performance, 2400 / 2400 | n/a | n/a | 1: 299 | 0 | 0 |
| control-run2 | 52.7 / 52.7 | performance, 2400 / 2400 | n/a | n/a | 1: 299 | 0 | 0 |

| run | package °C | governor, MHz before / after | median blend ms | lowest / highest frame ms | periods: frames | dropped | missed_vblanks |
| --- | --- | --- | --- | --- | --- | --- | --- |
| opinplacea55-run1 | 52.7 / 52.7 | performance, 1800 / 1800 | 111.243 | 110.797 / 120.303 | 8: 299 | 0 | 2086 |
| opinplacea55-run2 | 52.7 / 52.7 | performance, 1800 / 1800 | 111.232 | 110.711 / 120.780 | 8: 299 | 0 | 2086 |
| opinplacea55-run3 | 52.7 / 52.7 | performance, 1800 / 1800 | 111.170 | 110.798 / 120.873 | 8: 299 | 0 | 2086 |
| opinplacea55-run4 | 52.7 / 52.7 | performance, 1800 / 1800 | 111.242 | 110.877 / 111.669 | 8: 299 | 0 | 2086 |
| opinplacea55-run5 | 52.7 / 52.7 | performance, 1800 / 1800 | 111.118 | 110.688 / 120.563 | 8: 299 | 0 | 2086 |
| opdirecta55-run1 | 52.7 / 52.7 | performance, 1800 / 1800 | 9.744 | 9.691 / 10.147 | 1: 268, 2: 31 | 0 | 30 |
| opdirecta55-run2 | 52.7 / 52.7 | performance, 1800 / 1800 | 9.757 | 9.693 / 10.317 | 1: 252, 2: 47 | 0 | 46 |
| opdirecta55-run3 | 52.7 / 52.7 | performance, 1800 / 1800 | 9.758 | 9.705 / 10.164 | 1: 238, 2: 61 | 0 | 60 |
| opdirecta55-run4 | 52.7 / 52.7 | performance, 1800 / 1800 | 9.760 | 9.703 / 10.212 | 1: 252, 2: 47 | 0 | 47 |
| opdirecta55-run5 | 53.6 / 52.7 | performance, 1800 / 1800 | 9.754 | 9.688 / 10.154 | 1: 239, 2: 60 | 0 | 59 |
| pminplacea55-run1 | 52.7 / 52.7 | performance, 1800 / 1800 | 115.477 | 115.021 / 124.962 | 8: 299 | 0 | 2086 |
| pminplacea55-run2 | 52.7 / 52.7 | performance, 1800 / 1800 | 115.387 | 114.993 / 124.919 | 8: 299 | 0 | 2086 |
| pminplacea55-run3 | 52.7 / 52.7 | performance, 1800 / 1800 | 115.405 | 114.972 / 116.043 | 8: 299 | 0 | 2086 |
| pminplacea55-run4 | 52.7 / 52.7 | performance, 1800 / 1800 | 115.486 | 114.885 / 125.484 | 8: 299 | 0 | 2086 |
| pminplacea55-run5 | 52.7 / 52.7 | performance, 1800 / 1800 | 115.535 | 115.127 / 124.764 | 8: 299 | 0 | 2086 |
| pmshadows1a55-run1 | 52.7 / 52.7 | performance, 1800 / 1800 | 77.186 | 76.761 / 77.869 | 6: 299 | 0 | 1490 |
| pmshadows1a55-run2 | 52.7 / 52.7 | performance, 1800 / 1800 | 77.074 | 76.781 / 86.524 | 6: 299 | 0 | 1490 |
| pmshadows1a55-run3 | 52.7 / 51.8 | performance, 1800 / 1800 | 77.039 | 76.741 / 86.430 | 6: 299 | 0 | 1490 |
| pmshadows1a55-run4 | 52.7 / 52.7 | performance, 1800 / 1800 | 77.009 | 76.712 / 77.787 | 6: 299 | 0 | 1490 |
| pmshadows1a55-run5 | 52.7 / 52.7 | performance, 1800 / 1800 | 77.060 | 76.751 / 77.741 | 6: 299 | 0 | 1490 |
| pmshadows3a55-run1 | 52.7 / 52.7 | performance, 1800 / 1800 | 41.213 | 40.957 / 41.635 | 3: 299 | 0 | 596 |
| pmshadows3a55-run2 | 52.7 / 53.6 | performance, 1800 / 1800 | 41.128 | 40.872 / 41.676 | 3: 299 | 0 | 596 |
| pmshadows3a55-run3 | 52.7 / 52.7 | performance, 1800 / 1800 | 41.228 | 40.976 / 41.747 | 3: 299 | 0 | 596 |
| pmshadows3a55-run4 | 52.7 / 52.7 | performance, 1800 / 1800 | 41.148 | 40.939 / 50.621 | 3: 298, 4: 1 | 0 | 597 |
| pmshadows3a55-run5 | 52.7 / 52.7 | performance, 1800 / 1800 | 41.186 | 40.924 / 41.677 | 3: 299 | 0 | 596 |
| control-run3 | 52.7 / 52.7 | performance, 1800 / 1800 | n/a | n/a | 1: 299 | 0 | 0 |
| control-run4 | 52.7 / 51.8 | performance, 1800 / 1800 | n/a | n/a | 1: 299 | 0 | 0 |

## First frame (modeset)

Submission 1, one value per run, median (lowest to highest). It includes the modeset and is in no other figure.

Cortex-A76:

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 82.104 (81.884 to 112.134) | 9.032 (3.190 to 14.907) | 91.472 (87.511 to 115.200) |
| opdirect | 5 | 1.794 (1.765 to 2.154) | 8.785 (5.493 to 29.963) | 10.456 (7.155 to 31.687) |
| pminplace | 5 | 83.317 (82.970 to 83.400) | 10.545 (0.346 to 15.104) | 93.808 (83.691 to 97.973) |
| pmshadows1 | 5 | 33.272 (33.180 to 40.506) | 8.846 (4.216 to 16.559) | 44.581 (41.974 to 49.620) |
| pmshadows3 | 5 | 8.614 (8.592 to 9.748) | 8.056 (1.003 to 16.000) | 16.515 (9.504 to 25.581) |

Cortex-A55:

| set | runs | blend ms | commit without blend ms | commit to flip ms |
|---|---|---|---|---|
| opinplace | 5 | 111.552 (111.401 to 112.079) | 6.826 (5.133 to 11.096) | 118.260 (116.549 to 123.041) |
| opdirect | 5 | 9.806 (9.770 to 9.912) | 7.703 (6.716 to 8.802) | 17.466 (16.384 to 18.550) |
| pminplace | 5 | 115.959 (115.483 to 116.234) | 2.526 (0.375 to 16.686) | 118.632 (115.749 to 132.294) |
| pmshadows1 | 5 | 77.177 (77.046 to 77.484) | 2.018 (1.020 to 15.391) | 78.925 (78.356 to 92.636) |
| pmshadows3 | 5 | 41.213 (41.074 to 41.589) | 14.473 (12.218 to 16.608) | 55.854 (53.124 to 58.018) |

On the A76 the first blend of a run is usually shorter than the steady ones in every set; why is not measured.

## Late and dropped frames

A frame is late here if it took more than one period from the previous flip. All runs of a set together, 1495 steady
frames (598 for the control), times in ms after the previous flip (inferred):

Cortex-A76:

| set | frames | commit start after the previous flip, median | blend median / p95 / max | commit returns after the previous flip, median / p95 / max | time beyond one period, median | frames over one period |
| --- | --- | --- | --- | --- | --- | --- |
| opinplace | 1495 | 2.909 | 139.020 / 168.518 / 171.433 | 142.301 / 172.554 / 175.549 | +125.634 | 1495 of 1495 (100.0 %) |
| opdirect | 1495 | 2.702 | 2.763 / 3.455 / 3.687 | 5.521 / 7.418 / 7.863 | -11.146 | 0 of 1495 (0.0 %) |
| pminplace | 1495 | 2.914 | 138.846 / 170.159 / 170.437 | 142.291 / 174.212 / 174.579 | +125.624 | 1495 of 1495 (100.0 %) |
| pmshadows1 | 1495 | 2.834 | 45.331 / 55.384 / 55.903 | 48.298 / 59.375 / 59.983 | +31.631 | 1495 of 1495 (100.0 %) |
| pmshadows3 | 1495 | 2.712 | 10.885 / 13.101 / 13.517 | 13.717 / 17.052 / 17.704 | -2.949 | 222 of 1495 (14.8 %) |
| control | 598 | 0.969 | n/a | 0.996 / 1.340 / 3.180 | -15.671 | 0 of 598 (0.0 %) |

Cortex-A55:

| set | frames | commit start after the previous flip, median | blend median / p95 / max | commit returns after the previous flip, median / p95 / max | time beyond one period, median | frames over one period |
| --- | --- | --- | --- | --- | --- | --- |
| opinplace | 1495 | 6.663 | 111.195 / 111.603 / 120.873 | 118.041 / 118.611 / 127.665 | +101.374 | 1495 of 1495 (100.0 %) |
| opdirect | 1495 | 6.402 | 9.753 / 10.002 / 10.317 | 16.270 / 16.961 / 17.791 | -0.397 | 246 of 1495 (16.5 %) |
| pminplace | 1495 | 6.650 | 115.451 / 115.859 / 125.484 | 122.289 / 122.830 / 132.261 | +105.622 | 1495 of 1495 (100.0 %) |
| pmshadows1 | 1495 | 6.688 | 77.076 / 77.404 / 86.524 | 84.001 / 84.588 / 93.732 | +67.335 | 1495 of 1495 (100.0 %) |
| pmshadows3 | 1495 | 6.743 | 41.179 / 41.479 / 50.621 | 48.178 / 48.764 / 57.521 | +31.512 | 1495 of 1495 (100.0 %) |
| control | 598 | 4.673 | n/a | 4.728 / 5.099 / 6.232 | -11.939 | 0 of 598 (0.0 %) |

- Dropped frames: 0 in all 54 runs. Every run presented 300 of 300 frames, with `latch_timeouts=0`
  (observed 2027-01-02).
- The controls made every refresh on both cores, so the harness's loop does not by itself miss
  refreshes (inferred). A control redraws only the moved bars, a composed run the whole base (read from source,
  `tools/drm-harness/src/scenarios.rs`). A composed commit starts 2.7 to 2.9 ms (A76) and 6.4 to 6.7 ms (A55) after the flip, against 1.0 and 4.7 ms in the control.

## By how much a mode misses one period

The period is 16.667 ms. "Blend alone" is the median blend minus the period: where it is positive, the mode would miss
even without the redraw. "Whole frame" adds the redraw and the rest of the commit call (the `miss` median above). All
inferred.

| set | A76 blend alone ms | A76 whole frame ms | A76 late | A55 blend alone ms | A55 whole frame ms | A55 late |
| --- | --- | --- | --- | --- | --- | --- |
| `opinplace` | +124.289 | +125.634 | 100 % | +94.565 | +101.374 | 100 % |
| `opdirect` | -13.915 | -11.146 | 0 % | -6.910 | -0.397 | 16.5 % |
| `pminplace` | +122.699 | +125.624 | 100 % | +98.810 | +105.622 | 100 % |
| `pmshadows1` | +28.662 | +31.631 | 100 % | +60.393 | +67.335 | 100 % |
| `pmshadows3` | -5.816 | -2.949 | 14.8 % | +24.519 | +31.512 | 100 % |

- **A55 direct (16.5 % late):** the median frame has 0.40 ms to spare. Frames at 1 period returned from the commit at most
  16.66 ms after the previous flip; the 246 at 2 periods returned after 16.50 to 17.79 ms, median 16.82. The blend takes
  9.76 ms of that and the time before the commit, mostly the harness's redraw, 6.40 ms. The blend alone fits the period,
  so here the redraw decides as much as the blend does.
- **A76 S3 (14.8 % late):** the median frame has 2.95 ms to spare, but the blend varies from 8.5 to 13.5 ms. The 222 late
  frames returned after 16.53 to 17.70 ms, median 16.97; frames in time after at most 16.45 ms. Again the blend alone fits.
- **S1 on both cores and S3 on the A55:** the blend alone is longer than the period, so no faster redraw would bring them
  to one period.
- The commit call without the blend is 0.05 to 0.20 ms in every set and plays no part.

## Comparison with the bench

Same session, core, governor and pixels (518400), straight after the timed runs. The bench commits nothing and maps its
buffers once, so the map cost is added where `DrmBlender` maps per frame and the path does not include it (read from
source, [`presented-modes-vs-bench.py`](../../scripts/presented-modes-vs-bench-README.md)). Bench figures observed
2027-01-02; sums, differences and ratios inferred.

| group | runs presented / bench | presented blend us | bench case and path | bench us | difference us | ratio | presented pixels | bench covered |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace a76 | 5 / 3 | 140956.0 | 960x540-opaque blend | 129707.7 | +11248.3 | 1.087 | 518400 | 518400 |
| opdirect a76 | 5 / 3 | 2752.0 | 960x540-opaque direct+map | 2519.6 (sum, inferred) | +232.4 | 1.092 | 518400 | 518400 |
| pminplace a76 | 5 / 3 | 139366.0 | 960x540-premul100 blend | 131443.4 | +7922.6 | 1.060 | 518400 | 518400 |
| pmshadows1 a76 | 5 / 3 | 45329.0 | 960x540-premul100 shadow-frame+map | 45415.0 (sum, inferred) | -86.0 | 0.998 | 518400 | 518400 |
| pmshadows3 a76 | 5 / 3 | 10851.0 | 960x540-premul100 shadow-frame-copysrc+map | 10876.7 (sum, inferred) | -25.7 | 0.998 | 518400 | 518400 |
| opinplace a55 | 5 / 3 | 111232.0 | 960x540-opaque blend | 107737.3 | +3494.7 | 1.032 | 518400 | 518400 |
| opdirect a55 | 5 / 3 | 9757.0 | 960x540-opaque direct+map | 9789.7 (sum, inferred) | -32.7 | 0.997 | 518400 | 518400 |
| pminplace a55 | 5 / 3 | 115477.0 | 960x540-premul100 blend | 111918.5 | +3558.5 | 1.032 | 518400 | 518400 |
| pmshadows1 a55 | 5 / 3 | 77060.0 | 960x540-premul100 shadow-frame+map | 77469.2 (sum, inferred) | -409.2 | 0.995 | 518400 | 518400 |
| pmshadows3 a55 | 5 / 3 | 41186.0 | 960x540-premul100 shadow-frame-copysrc+map | 41419.6 (sum, inferred) | -233.6 | 0.994 | 518400 | 518400 |

On the A55 and for both shadow modes on the A76 the bench predicts the presented blend within about 3 %. The two in-place
rows of the A76 are 6 and 9 % above it, within the spread of that core seen before. A76 direct is 9 % above, which is
0.23 ms.

## Against the predictions

`presented-modes-vs-expectation.py` against the figures written on 2027-01-01, before any run. The verdicts judge the
predictions, not the board.

Cortex-A76:

| set | runs | predicted periods | other possible periods | measured median periods | blend refuted outside ms | measured median blend ms | verdict |
|---|---|---|---|---|---|---|---|
| opinplace | 5 | 9 | none | 9 | 117.5 to 152.2 | 140.956 | as predicted |
| opdirect | 5 | 1 | none | 1 | 1.8 to 3.5 | 2.752 | as predicted |
| pminplace | 5 | 9 | none | 9 | 123.9 to 160.6 | 139.366 | as predicted |
| pmshadows1 | 5 | 3 | 4 | 3 | 41.0 to 53.3 | 45.329 | as predicted |
| pmshadows3 | 5 | 1 | none | 1 | 9.9 to 12.9 | 10.851 | as predicted |

Cortex-A55:

| set | runs | predicted periods | other possible periods | measured median periods | blend refuted outside ms | measured median blend ms | verdict |
|---|---|---|---|---|---|---|---|
| opinplace | 5 | 8 | none | 8 | 108.1 to 116.0 | 111.232 | as predicted |
| opdirect | 5 | 1 | 2 | 1 | 8.4 to 10.4 | 9.757 | as predicted |
| pminplace | 5 | 8 | none | 8 | 112.3 to 120.6 | 115.477 | as predicted |
| pmshadows1 | 5 | 6 | none | 6 | 74.6 to 83.1 | 77.060 | as predicted |
| pmshadows3 | 5 | 3 | none | 3 | 39.2 to 44.2 | 41.186 | as predicted |

The medians are right, but the predicted single count hides two things: A76 S3 was expected at 1 period only and 14.8 %
of its frames took 2; A55 direct was expected at "1 or 2" and did both.

## Picture

**Not measured.** The KVM of this board refused the connection when this session started, and its capture tool did not
become available later (observed 2027-01-02). It had stopped answering at the end of the [2027-01-01 session](nanopc-t6-kvm-picture-2027-01-01.md#the-kvm-stopped-answering).
Restarting it needs access that the lease did not give. So there is no still, and nothing here shows that the modes put the
same picture on the screen. What the logs do show is that each mode wrote the same number of pixels (155520000 per run)
by its own path. That the modes write the same bytes is tested on the host and on a
[virtual device](vkms-blender-modes-2027-01-02.md), not here.

## Verdict lines

Observed 2027-01-02, every timed run; none failed:

```
control-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
opdirecta55-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 30 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta55-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 46 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta55-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 60 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta55-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 47 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta55-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 59 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta76-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta76-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta76-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta76-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opdirecta76-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 0 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode direct (direct 300)
opinplacea55-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea55-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea55-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea55-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea55-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea76-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2442 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea76-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2519 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea76-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2493 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea76-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2541 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
opinplacea76-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2510 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea55-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea55-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea55-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea55-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea55-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea76-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2522 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea76-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2522 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea76-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2568 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea76-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2531 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pminplacea76-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2451 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode in-place (in-place 300)
pmshadows1a55-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a55-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a55-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a55-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a55-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1490 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a76-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 699 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a76-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 707 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a76-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 718 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a76-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 710 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows1a76-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 713 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s1 (shadow-s1 300)
pmshadows3a55-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 596 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a55-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 596 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a55-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 596 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a55-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 597 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a55-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 596 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a76-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 38 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a76-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 44 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a76-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 24 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a76-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 68 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
pmshadows3a76-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 48 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels); blend mode shadow-s3 (shadow-s3 300)
```

## End state

Read back at 07:42:45 UTC, after the work directory was removed (observed 2027-01-02, last block of `conditions.txt`):

- Display clients as found: none running, `display-manager` inactive. The text console is on plane 33 again, `HDMI-A-1`
  connected and enabled.
- Governor `ondemand` on all three policies, as found; the restore lines say `RESTORE ondemand ok`.
- Work directory removed, nothing left in `/tmp`, `/run` or `/dev/shm`; no harness, driver or bench process.
- Nothing installed, no module loaded (same module list before and after), no reboot, no boot, udev or seat setting
  changed. The kernel log had 920 lines before and after. No failed unit.
- The KVM was not touched: no setting changed, no restart.

## Raw files

[`presented-modes-nanopc-t6-2027-01-02/`](presented-modes-nanopc-t6-2027-01-02/):

- `<set><tag>-run<N>.log`, the complete output of a run, and `-metrics.txt`, the output of
  `compose-latch-metrics.py --refresh-us 16666` on it.
- `control-run1.log` and `-run2` are the A76 controls, `control-run3.log` and `-run4` the A55 ones. The driver wrote them as
  `controla76-run1`, `-run2`, `controla55-run1` and `-run2`, the names in `conditions.txt`; they were renamed because
  the page checker knows no tagged control.
- `bench-<tag>-run<N>.log`; `lease-primary-only.log`, the refused lease.
- `warmup/`: the warm-up runs, in no figure but the warm-up table.
- `conditions.txt`: sha256 lists, preflight, both board scripts, run order with times and exit codes, pin and restore
  lines, every snapshot before and after a run, the bench samples, the end state. Every `.err` file was empty.

## Not measured

- The picture in any mode, and the time at which the screen changed: a flip timestamp is the kernel's.
- The cause of the A76 spread, and whether its blend moves with temperature.
- The clock inside the runs, the memory clock, and any run with the governor at `ondemand`.
- A frame without the whole-base redraw, other overlay sizes, and the split of `blend_us` inside a mode.
- A control with the premultiplied overlay: the controls use the opaque one.
