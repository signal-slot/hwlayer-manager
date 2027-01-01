# precompose-bench on the NanoPC-T6 (RK3588, Cortex-A76 and Cortex-A55), observed 2026-12-26

`drm-harness precompose-bench` on the NanoPC-T6 (resource `nanopc-t6`) with all six paths (`blend`, `blend+sync`, `heap`,
`shadow-blend`, `shadow-copy`, `shadow`): 6 runs on one Cortex-A76 core (cpu4) and 6 runs on one Cortex-A55 core (cpu0),
each core pinned to the `performance` governor. Plan #495, item `bench-t6`. Earlier page (one run per core, `ondemand`,
no shadow path, not modified): [`precompose-bench-nanopc-t6-2026-12-25.md`](precompose-bench-nanopc-t6-2026-12-25.md).

Tags: **observed 2026-12-26** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, machine and boot ids) are not
written here.

A CPU blend is not hardware composition. This run is a timing of a CPU blend on a dumb buffer, not a display result:
nothing was committed or shown, and it never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `41463b2cf25f` (tip of `main` this item started from; includes `path=shadow`, `0d0a37e4`) | observed 2026-12-26 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `b858c2caf77b63d8a3a90b05acae3b818049570293454625565f025dfeaac0de`, equal on host and on the board | observed 2026-12-26 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp` (with `precompose-board-conditions.sh`); the directory was removed at the end | observed 2026-12-26 |
| Board / kernel | NanoPC-T6, Armbian, `Linux 6.18.55-current-rockchip64 #1 SMP PREEMPT Sat Oct 3 10:39:03 UTC 2026`; devicetree compatible `friendlyarm,nanopc-t6 rockchip,rk3588`; not rebooted | observed 2026-12-26 |
| DRM device | `/dev/dri/card0` (`rockchip-drm`); `card1` is `panthor`, not used. One connector connected, one disconnected; output 1920x1080 XR24 taken from the connector | observed 2026-12-26 |
| Command | `taskset -c 4 ./drm-harness precompose-bench --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 > bench-a76-runN.log` (A76) and the same with `taskset -c 0` (A55), N = 1..6; defaults: sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; all six paths; 100 iterations; 72 `BENCH` lines per log | observed 2026-12-26 |
| Runs | A76 (cpu4): 18:53:42 to 19:29:46 UTC, 6 runs of about 6 min, all exit 0, stderr empty. A55 (cpu0): 19:29:46 to 20:04:53 UTC, 6 runs, all exit 0, stderr empty. Run times in [`raw/`](precompose-bench-nanopc-t6-2026-12-26/raw/) `run-*.meta` | observed 2026-12-26 |
| Display client | none stopped, nothing else stopped; the bench needs no DRM master | observed 2026-12-26 |
| cpufreq governor | before: `ondemand` on all three policies (policy0 = cpu0-3, policy4 = cpu4-5, policy6 = cpu6-7). A76: `PIN performance` for policy4, then `RESTORE ondemand ok`. A55: `PIN performance` for policy0, then `RESTORE ondemand ok`. After: `ondemand` on all three policies | observed 2026-12-26 |
| Clock before | policy0 (A55) 1800000 kHz; policy4 and policy6 (A76) 408000 kHz (idle) | observed 2026-12-26 |
| Clock during | `scaling_cur_freq` of the pinned core every 0.5 s: A76 4095 samples, every one 2400000 kHz; A55 4143 samples, every one 1800000 kHz | observed 2026-12-26 |
| Clock after | policy0 1800000 kHz; policy4 and policy6 408000 kHz (idle, `ondemand` again) | observed 2026-12-26 |
| Temperature (SoC thermal zones, 7) | before the A76 runs 47.2 to 48.1 °C; after the A76 runs (before the A55 snapshot) 50.8 °C all zones; after the A55 runs 49.9 to 51.8 °C over the zones (final snapshot). During: A76 runs 47.2 to 52.7 °C, A55 runs 49.9 to 51.8 °C over all zones and samples. Range over the session 47.2 to 52.7 °C | observed 2026-12-26 |
| Mapping attribute | not measured: no stock interface reads the user mapping's attribute (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)). Tried during the first A76 run, with the bench's mapping held: `smaps` of the process shows the dumb-buffer mappings `rw-s` on `/dev/dri/card0`, 900 kB and 8100 kB, `VmFlags: rd wr sh mr mw me ms io de dd mm`; `dma-coherent` absent on the display-subsystem devicetree node; `CONFIG_PTDUMP_DEBUGFS` not set, so no `kernel_page_tables` (debugfs was already mounted, not touched). The `VmFlags` do not name a memory type. A Normal-NC (write-combine) mapping is inferred from the absent `dma-coherent`, not read | observed 2026-12-26 (smaps, devicetree, config), inferred (attribute), not measured |
| Restored | governors back to `ondemand` (RESTORE ok for both pins); no process left running; the `mktemp` directory removed; no package installed, no module loaded, no reboot, no power cycle, no DRM, boot or udev setting changed | observed 2026-12-26 |
| Raw side files | [`raw/`](precompose-bench-nanopc-t6-2026-12-26/raw/): snapshots before and after, PIN and RESTORE lines, state files, frequency and temperature samples, start/end/exit per run | observed 2026-12-26 |

## Results

Logs: `bench-a76-run1.log` to `bench-a76-run6.log` and `bench-a55-run1.log` to `bench-a55-run6.log` in
[`precompose-bench-nanopc-t6-2026-12-26/`](precompose-bench-nanopc-t6-2026-12-26/); each has a `-summary.md`
(`python3 -I scripts/precompose-bench-summary.py`, all 12 exit 0, `Verdict: OK, 72 cases parsed from a well-formed v1
log`). Runs tables, all paths with min-max and spread:
[`bench-a76-runs.md`](precompose-bench-nanopc-t6-2026-12-26/bench-a76-runs.md) and
[`bench-a55-runs.md`](precompose-bench-nanopc-t6-2026-12-26/bench-a55-runs.md)
(`python3 -I scripts/precompose-bench-runs.py` over the six logs of a core, exit 0, `Verdict: OK, 6 runs, 72 cases`).
The runs script prints `n/a` in its ratio columns because each path has its own case name; the ratios below are
computed by hand from its medians (inferred).

In the tables each time is the median over the 6 runs of the per-run median of 100 blends; "(spread %)" is
(max - min) / median of the six per-run medians. `shadow-blend`, `shadow-copy` and `shadow` are three lines from the same
iterations, so `shadow` is not the sum of the other two medians exactly. ns/px is the median divided by covered pixels
(for premul25 the copy moves four times the covered pixels). Ratios are `shadow` and `heap` median over `blend+sync`
median (inferred, computed).

Table 1: blend, heap and shadow paths on one Cortex-A76 core (cpu4, performance governor), 6 runs, observed 2026-12-26.

| case | covered px | blend+sync ms (spread %) | heap ms (spread %) | shadow-blend ms | shadow-copy ms | shadow ms (spread %) | shadow ns/px | blend+sync ns/px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 1.030 (38.23) | 0.038 (0.76) | 0.308 (26.68) | 0.003 (60.03) | 0.311 (27.17) | 76.0 | 251.4 | 0.302 | 0.037 |
| 64x64-premul100 | 4096 | 1.046 (66.53) | 0.041 (0.00) | 0.328 (45.55) | 0.003 (114.25) | 0.331 (46.19) | 80.8 | 255.3 | 0.316 | 0.039 |
| 64x64-premul25 | 1024 | 0.315 (66.42) | 0.014 (2.04) | 0.135 (54.64) | 0.003 (109.98) | 0.138 (55.76) | 134.9 | 307.5 | 0.439 | 0.045 |
| 256x256-opaque | 65536 | 16.326 (0.42) | 0.605 (0.67) | 4.945 (0.92) | 0.057 (5.08) | 5.003 (0.90) | 76.3 | 249.1 | 0.306 | 0.037 |
| 256x256-premul100 | 65536 | 16.511 (0.54) | 0.649 (0.94) | 5.218 (0.95) | 0.057 (2.56) | 5.275 (0.92) | 80.5 | 251.9 | 0.320 | 0.039 |
| 256x256-premul25 | 16384 | 5.662 (24.43) | 0.222 (0.39) | 2.378 (19.98) | 0.073 (36.95) | 2.452 (20.48) | 149.6 | 345.6 | 0.433 | 0.039 |
| 1920x1080-opaque | 2073600 | 587.106 (0.70) | 18.988 (0.10) | 156.713 (1.88) | 2.147 (1.45) | 159.084 (1.98) | 76.7 | 283.1 | 0.271 | 0.032 |
| 1920x1080-premul100 | 2073600 | 593.098 (0.43) | 20.862 (0.88) | 168.289 (5.69) | 2.131 (1.12) | 170.475 (6.11) | 82.2 | 286.0 | 0.287 | 0.035 |
| 1920x1080-premul25 | 518400 | 169.340 (3.74) | 7.042 (1.11) | 68.281 (0.63) | 2.072 (1.14) | 70.344 (0.58) | 135.7 | 326.7 | 0.415 | 0.042 |
| 1920x120-opaque | 230400 | 61.210 (0.39) | 2.104 (0.35) | 17.316 (2.38) | 0.198 (9.15) | 17.515 (2.92) | 76.0 | 265.7 | 0.286 | 0.034 |
| 1920x120-premul100 | 230400 | 61.636 (0.44) | 2.276 (0.82) | 18.301 (0.28) | 0.198 (3.10) | 18.500 (0.32) | 80.3 | 267.5 | 0.300 | 0.037 |
| 1920x120-premul25 | 57600 | 18.420 (0.81) | 0.770 (0.42) | 7.531 (0.18) | 0.217 (2.96) | 7.746 (0.18) | 134.5 | 319.8 | 0.421 | 0.042 |


Table 2: blend, heap and shadow paths on one Cortex-A55 core (cpu0, performance governor), 6 runs, observed 2026-12-26.

| case | covered px | blend+sync ms (spread %) | heap ms (spread %) | shadow-blend ms | shadow-copy ms | shadow ms (spread %) | shadow ns/px | blend+sync ns/px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 0.840 (1.60) | 0.101 (0.29) | 0.450 (0.45) | 0.003 (0.00) | 0.453 (0.45) | 110.5 | 205.2 | 0.539 | 0.121 |
| 64x64-premul100 | 4096 | 0.877 (1.03) | 0.111 (0.26) | 0.482 (0.48) | 0.003 (0.00) | 0.485 (0.48) | 118.4 | 214.1 | 0.553 | 0.127 |
| 64x64-premul25 | 1024 | 0.491 (0.71) | 0.038 (0.77) | 0.391 (0.52) | 0.003 (0.00) | 0.394 (0.52) | 384.9 | 479.9 | 0.802 | 0.077 |
| 256x256-opaque | 65536 | 13.411 (0.61) | 1.611 (0.42) | 7.220 (0.13) | 0.063 (0.46) | 7.283 (0.12) | 111.1 | 204.6 | 0.543 | 0.120 |
| 256x256-premul100 | 65536 | 13.978 (0.60) | 1.758 (0.50) | 7.731 (0.06) | 0.061 (0.95) | 7.794 (0.05) | 118.9 | 213.3 | 0.558 | 0.126 |
| 256x256-premul25 | 16384 | 7.828 (0.31) | 0.595 (0.15) | 6.276 (0.32) | 0.061 (0.95) | 6.340 (0.27) | 387.0 | 477.8 | 0.810 | 0.076 |
| 1920x1080-opaque | 2073600 | 427.165 (0.19) | 51.304 (0.18) | 228.234 (0.05) | 1.258 (0.51) | 229.506 (0.05) | 110.7 | 206.0 | 0.537 | 0.120 |
| 1920x1080-premul100 | 2073600 | 442.933 (0.35) | 56.100 (0.17) | 243.910 (0.07) | 1.237 (0.40) | 245.155 (0.06) | 118.2 | 213.6 | 0.553 | 0.127 |
| 1920x1080-premul25 | 518400 | 248.060 (0.60) | 19.022 (0.18) | 198.377 (0.04) | 1.238 (1.04) | 199.629 (0.03) | 385.1 | 478.5 | 0.805 | 0.077 |
| 1920x120-opaque | 230400 | 47.428 (2.15) | 5.649 (0.19) | 25.288 (0.12) | 0.124 (0.71) | 25.414 (0.13) | 110.3 | 205.8 | 0.536 | 0.119 |
| 1920x120-premul100 | 230400 | 49.051 (1.02) | 6.132 (0.20) | 27.064 (0.05) | 0.126 (0.46) | 27.192 (0.05) | 118.0 | 212.9 | 0.554 | 0.125 |
| 1920x120-premul25 | 57600 | 27.636 (2.13) | 2.074 (0.08) | 22.015 (0.08) | 0.126 (2.09) | 22.142 (0.10) | 384.4 | 479.8 | 0.801 | 0.075 |

Verbatim, the 1920x1080 opaque lines of the A76 run 2:

```
BENCH case=1920x1080-opaque-blend dst=1920x1080 src=1920x1080 covered=2073600 path=blend ns_min=549380714 ns_median=587535552 ns_max=631995959
BENCH case=1920x1080-opaque-blend+sync dst=1920x1080 src=1920x1080 covered=2073600 path=blend+sync ns_min=549108895 ns_median=587457391 ns_max=631013673
BENCH case=1920x1080-opaque-heap dst=1920x1080 src=1920x1080 covered=2073600 path=heap ns_min=18956966 ns_median=18997214 ns_max=19139832
BENCH case=1920x1080-opaque-shadow-blend dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-blend ns_min=155733055 ns_median=156758513 ns_max=191502158
BENCH case=1920x1080-opaque-shadow-copy dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-copy ns_min=2106330 ns_median=2148619 ns_max=3315821
BENCH case=1920x1080-opaque-shadow dst=1920x1080 src=1920x1080 covered=2073600 path=shadow ns_min=157840259 ns_median=159645602 ns_max=194678276
```

## What this shows

- **Shadow plus copy beats the in-place mapped blend on both cores, in every one of the 12 cases** (6 runs, observed
  2026-12-26; ratios computed, inferred). A76: `shadow` is 0.27 to 0.44 of `blend+sync` (1920x1080 opaque 159.1 ms
  against 587.1 ms, 0.27; premul25 full screen 70.3 against 169.3 ms, 0.42). A55: 0.54 to 0.81 (1920x1080 opaque
  229.5 against 427.2 ms, 0.54; premul25 0.80). The gain is smaller on the A55 because its heap-to-mapped gap is smaller
  (below).
- **The copy is small.** `shadow-copy` of the covered rectangle into the mapped buffer is 2.1 ms (A76) and 1.3 ms
  (A55) for the full 1920x1080 frame, 0.2 ms or less for 1920x120, 0.06 to 0.07 ms for 256x256, about 0.003 ms for 64x64; at most
  2.9 % of `shadow` on the A76 and 0.6 % on the A55 for the large cases (it moves 4x the covered pixels for premul25,
  still 2.1 and 1.2 ms). The `shadow` cost is the blend into the shadow. (observed)
- **Reading the overlay from the mapped buffer is the remaining cost.** `shadow-blend` (destination in cached heap,
  overlay read from a mapped buffer) is 156.7 ms for 1920x1080 opaque on the A76 against 19.0 ms for `heap` (8.3 times),
  and 228.2 against 51.3 ms on the A55 (4.4 times). The `heap` path is the floor if both inputs were in cached
  memory. (observed numbers; that the overlay's uncached read causes the gap is inferred, the mapping attribute was
  not read.)
- **Whether this beats the mapped blend in a real pipeline is not measured.** The shadow path keeps a heap copy of the
  output and assumes it already holds the base; refreshing the shadow from other content, scanout of the final buffer and
  display are not in these timings. (inferred scope limit)
- **Did pinning remove the A76 noise? Partly.** Pinned `performance` gave every sampled frequency at 2400000 kHz, but the
  2026-12-25 `ondemand` run also showed 2400000 kHz in every sample, so the governor was not the cause of that
  noise. Run to run, the per-run medians of the large cases are now steady (1920x1080 opaque `blend+sync` 584.3-588.4 ms,
  spread 0.70 %; `blend` 0.16 %) against the earlier single run's median 598 ms with a 396-675 ms min-max. Within a
  run the iterations still spread: 1920x1080 opaque `blend` shows ns_min 549-549 ms and ns_max 631-632 ms in five of six
  runs and ns_min 392 ms in run 4. The small A76 cases are not steady: 64x64 rows spread 27 to 114 %, `heap` excepted,
  across runs (for example 64x64 opaque `blend+sync` per-run medians 0.64 to 1.04 ms), and 256x256 premul25 24 %. The A55
  rows spread 0.00 to 2.2 %. So pinning did not remove the A76 mapped-buffer variance; the cause was not measured
  (not frequency; mapped-buffer placement or other memory traffic are only candidates, inferred). (observed numbers,
  cause not measured)
- **Heap on this board agrees with 2026-12-25:** A76 1920x1080 opaque heap 19.0 ms (9.2 ns/px) against 19.0 ms
  there; A55 51.3 against 50.1 ms. (observed)
- **Not measured:** the mapping's cache attribute (above); hardware performance counters; cases other than the default
  sizes and kinds; a run at another governor for the A55 shadow path.

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.
