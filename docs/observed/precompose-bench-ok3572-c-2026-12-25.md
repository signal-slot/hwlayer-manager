# precompose-bench on the OK3572-C (RK3572), Cortex-A53 and Cortex-A73, observed 2026-12-25

`drm-harness precompose-bench --soc rockchip,rk3572` on the Forlinx OK3572-C: CPU blend time per frame and per covered
pixel of [`precomposition-design.md`](../precomposition-design.md) §9, now with the `path=heap` control (same
rectangles blended in ordinary heap memory) next to the two dumb-buffer paths. Plan #492, item `bench-rk3572`. Tags:
**observed 2026-12-25**, **read from source**, **inferred**, **not measured**. Board identifiers (host name,
addresses, credentials) are not written here.

**A CPU blend is not hardware composition and never counts toward M1, M2 or M3.** These are timings of a CPU loop,
not a display result.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at `main` tip `4d0668b4` (includes the heap path); 2473688 bytes, sha256 `7322091b…f0689`, equal on host and board ([`binaries.sha256`](precompose-bench-ok3572-c-2026-12-25/binaries.sha256)) | observed 2026-12-25 |
| Board / kernel | OK3572-C, kernel 6.12.58, devicetree compatible `forlinx,OK3572-C rockchip,rk3572`, 8 CPUs, not rebooted | observed 2026-12-25 |
| Core types | `/proc/cpuinfo` CPU part: cpu0-5 `0xd03` (Cortex-A53), cpu6-7 `0xd09` (Cortex-A73). cpufreq policies: cpu0-3, cpu4-5, cpu6-7. Core types read from the part numbers (the vendor text says A73 + A53) | observed 2026-12-25 |
| Commands | `taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 > bench-a53.log` and the same with `taskset -c 6` for `bench-a73.log`. Defaults: output 1920x1080 (connector connected, no `--output`), XR24, 100 iterations per case, paths blend, blend+sync, heap. One run per core type, cpu0 and cpu6 only (cpu4-5 is a second A53 policy, not run) | observed 2026-12-25 |
| Runs | A53: 04:12:48 to 04:18:50 UTC, exit 0; A73: 04:20:15 to 04:26:21 UTC, exit 0; stderr empty for both ([`run-a53.txt`](precompose-bench-ok3572-c-2026-12-25/run-a53.txt), [`run-a73.txt`](precompose-bench-ok3572-c-2026-12-25/run-a73.txt)) | observed 2026-12-25 |
| Display client | The factory weston kept running; nothing was stopped (the bench opens the card and needs no DRM master). Weston's load during the timing is not measured | observed 2026-12-25 |
| cpufreq | governor `schedutil` on all CPUs, not changed. Before: cpu0 2016000 kHz, cpu6 1200000 kHz. After the A53 run: cpu0 1800000, cpu6 1200000. After the A73 run: cpu0 1800000, cpu6 2208000 (max). Frequency during the runs was not sampled, so the clock behind the A53 numbers is not known | observed 2026-12-25 (before/after); during not measured |
| Temperature, load | not recorded | not measured |

No install, reboot or setting change; the temporary directory on the board was removed.

## Results

Median of 100 blends per cell; ns per pixel is `ns_median / covered`. Raw lines: [`bench-a53.log`](precompose-bench-ok3572-c-2026-12-25/bench-a53.log),
[`bench-a73.log`](precompose-bench-ok3572-c-2026-12-25/bench-a73.log). Summaries from `python3 -I scripts/precompose-bench-summary.py`, both exit 0,
`Verdict: OK, 36 cases parsed from a well-formed v1 log; timings only, not a display result.`:
[`bench-summary-a53.md`](precompose-bench-ok3572-c-2026-12-25/bench-summary-a53.md), [`bench-summary-a73.md`](precompose-bench-ok3572-c-2026-12-25/bench-summary-a73.md).

### Table 1: Cortex-A53 (cpu0), observed 2026-12-25

| overlay | kind | covered px | blend (ms) | blend ns/px | blend+sync (ms) | blend+sync ns/px | heap (ms) | heap ns/px | blend : heap | blend+sync : heap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 4096 | 1.163 | 283.8 | 1.689 | 412.4 | 0.086 | 21.0 | 13.5 | 19.6 |
| 64x64 | premul100 | 4096 | 1.200 | 292.8 | 2.245 | 548.1 | 0.095 | 23.3 | 12.6 | 23.5 |
| 64x64 | premul25 | 1024 | 0.674 | 657.9 | 1.716 | 1676.1 | 0.035 | 34.7 | 19.0 | 48.3 |
| 256x256 | opaque | 65536 | 18.328 | 279.7 | 18.887 | 288.2 | 1.414 | 21.6 | 13.0 | 13.4 |
| 256x256 | premul100 | 65536 | 19.013 | 290.1 | 20.094 | 306.6 | 1.549 | 23.6 | 12.3 | 13.0 |
| 256x256 | premul25 | 16384 | 10.728 | 654.8 | 11.807 | 720.6 | 0.542 | 33.1 | 19.8 | 21.8 |
| 1920x1080 | opaque | 2073600 | 592.340 | 285.7 | 594.051 | 286.5 | 46.046 | 22.2 | 12.9 | 12.9 |
| 1920x1080 | premul100 | 2073600 | 575.843 | 277.7 | 578.009 | 278.7 | 52.221 | 25.2 | 11.0 | 11.1 |
| 1920x1080 | premul25 | 518400 | 345.380 | 666.2 | 347.616 | 670.6 | 18.830 | 36.3 | 18.3 | 18.5 |
| 1920x120 | opaque | 230400 | 60.213 | 261.3 | 60.874 | 264.2 | 5.100 | 22.1 | 11.8 | 11.9 |
| 1920x120 | premul100 | 230400 | 68.782 | 298.5 | 69.946 | 303.6 | 5.774 | 25.1 | 11.9 | 12.1 |
| 1920x120 | premul25 | 57600 | 36.740 | 637.8 | 37.901 | 658.0 | 1.997 | 34.7 | 18.4 | 19.0 |

### Table 2: Cortex-A73 (cpu6), observed 2026-12-25

| overlay | kind | covered px | blend (ms) | blend ns/px | blend+sync (ms) | blend+sync ns/px | heap (ms) | heap ns/px | blend : heap | blend+sync : heap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 4096 | 1.100 | 268.5 | 2.230 | 544.4 | 0.083 | 20.3 | 13.3 | 26.9 |
| 64x64 | premul100 | 4096 | 1.157 | 282.4 | 3.380 | 825.3 | 0.091 | 22.2 | 12.7 | 37.1 |
| 64x64 | premul25 | 1024 | 0.670 | 654.5 | 2.892 | 2823.8 | 0.029 | 28.6 | 22.8 | 98.6 |
| 256x256 | opaque | 65536 | 20.917 | 319.2 | 22.158 | 338.1 | 1.349 | 20.6 | 15.5 | 16.4 |
| 256x256 | premul100 | 65536 | 21.711 | 331.3 | 24.067 | 367.2 | 1.481 | 22.6 | 14.7 | 16.2 |
| 256x256 | premul25 | 16384 | 11.507 | 702.3 | 13.826 | 843.9 | 0.443 | 27.1 | 26.0 | 31.2 |
| 1920x1080 | opaque | 2073600 | 673.163 | 324.6 | 676.605 | 326.3 | 41.453 | 20.0 | 16.2 | 16.3 |
| 1920x1080 | premul100 | 2073600 | 498.227 | 240.3 | 502.952 | 242.6 | 43.912 | 21.2 | 11.3 | 11.5 |
| 1920x1080 | premul25 | 518400 | 349.471 | 674.1 | 354.011 | 682.9 | 13.752 | 26.5 | 25.4 | 25.7 |
| 1920x120 | opaque | 230400 | 71.792 | 311.6 | 73.243 | 317.9 | 4.603 | 20.0 | 15.6 | 15.9 |
| 1920x120 | premul100 | 230400 | 65.750 | 285.4 | 68.317 | 296.5 | 4.915 | 21.3 | 13.4 | 13.9 |
| 1920x120 | premul25 | 57600 | 42.635 | 740.2 | 45.171 | 784.2 | 1.523 | 26.4 | 28.0 | 29.7 |

## What the numbers say

- **The mapped buffer is the cost, not the arithmetic (observed, one run per core type).** The heap path blends the
  same rectangles in about 20-36 ns per covered pixel; the dumb-buffer path takes about 260-330 ns for opaque and
  premul100 and 640-740 ns for premul25. The blend : heap ratio is 11.0-13.5 for opaque and premul100 and 18-28 for
  premul25, on both core types (columns above). For 1920x1080 opaque: 592 ms mapped against 46 ms heap on the A53,
  673 ms against 41 ms on the A73.
- **Why the mapping is slow is not measured here (inferred).** The pattern fits a read of the destination through an
  uncached or write-combined mapping; the cache attributes of this driver's dumb-buffer mmap were not read or
  measured in this item.
- **The sync brackets cost little on large cases, more on small ones (observed).** blend+sync is within 1-2 % of blend
  for 1920-wide overlays on the A53 and 256x256 on both cores, but 1.4-4.3x for the 64x64 cases (e.g. 64x64 premul25:
  0.67 ms against 1.72 ms on the A53, 2.89 ms on the A73), i.e. a fixed cost of roughly 0.5-2 ms per blend+sync of a
  small overlay. What the sync step does on this driver was not read here, so the cause is not measured.
- **The A73 is not faster than the A53 on the mapped paths (observed).** Mapped opaque 1920x1080 is 673 ms on the A73
  (at 2208 MHz after the run) against 592 ms on the A53 (1.8-2.0 GHz); the A73 heap path is a little faster (41 against
  46 ms). The A53 clock during its run is not known (above).
- **premul25 costs about 2.3-2.8 times more per covered pixel than premul100 on the mapped paths (observed)**; it is
  25 % of the pixels for 60-70 % of the time, as on the other boards; the coverage map is walked over the whole
  source (inferred from the earlier pages, not re-read here).
- **Frame budget (observed arithmetic).** A 60 Hz frame is 16.7 ms. On the mapped path no 1920x1080 case fits
  (345-674 ms) and neither does 256x256 (10.7-24 ms, only premul25 blend-only on the A53 and A73 comes near,
  10.7-11.5 ms). The 64x64 overlay fits (0.67-3.4 ms). On the heap path 1920x1080 does not fit (41-52 ms opaque and
  premul100; premul25 14-19 ms fits barely), while 1920x120 fits (1.5-5.8 ms).
  This says nothing about a hardware composition and nothing toward M1-M3.

## Not done

Frequency sampling during the runs; cpu4-5 (the second A53 policy); stopping weston; a run on the other connector
(DSI-1); any change to the blend code; the cache-maintenance and 60 Hz answers for §9 (item s9-update).
