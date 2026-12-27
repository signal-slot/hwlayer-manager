# precompose-bench on the OK3572-C (RK3572, Cortex-A53 and Cortex-A73), observed 2026-12-27

`drm-harness precompose-bench` on the Forlinx OK3572-C (resource `ok3572-c`) with all six paths (`blend`, `blend+sync`,
`heap`, `shadow-blend`, `shadow-copy`, `shadow`): 5 runs on one Cortex-A53 core (cpu0) and 5 runs on one Cortex-A73 core
(cpu6), each core's cpufreq policy pinned to the `performance` governor. Plan #499, item `bench-ok3572`. Earlier page (one
run per core, `schedutil`, no shadow path, not modified):
[`precompose-bench-ok3572-c-2026-12-25.md`](precompose-bench-ok3572-c-2026-12-25.md).

Tags: **observed 2026-12-27** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, machine and boot ids) are not
written here.

A CPU blend is not hardware composition. This run is a timing of a CPU blend on a dumb buffer, not a display result:
nothing was committed or shown, and it never counts toward M1, M2 or M3. It is a non-milestone measurement.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `971421476bbc` (tip of `main` this item started from; includes `path=shadow`) | observed 2026-12-27 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `f18212655eb18b907ac274e4815e5c8652998b6a737937bc1da746c507f67ef8`, equal on host and on the board | observed 2026-12-27 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp` (with `precompose-board-conditions.sh`, sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f` on the board); the directory was removed at the end | observed 2026-12-27 |
| Board / kernel | OK3572-C, Buildroot image, `Linux 6.12.58 #1 SMP Wed Jun 3 17:53:48 CST 2026`; 8 CPUs; cpufreq policy0 = cpu0-3 (A53), policy4 = cpu4-5 (A53), policy6 = cpu6-7 (A73); core types from the earlier page's `/proc/cpuinfo` part numbers (0xd03, 0xd09); not rebooted | observed 2026-12-27 |
| DRM device | `/dev/dri/card0`; connectors HDMI-A-1 and DSI-1 under `card0`; output 1920x1080 XR24 taken from the connector (log header `output=1920x1080 format=XR24`) | observed 2026-12-27 |
| Command | `taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 > bench-a53-runN.log` (A53) and the same with `taskset -c 6` (A73), N = 1..5; defaults: sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; all six paths; 100 iterations; 72 `BENCH` lines per log | observed 2026-12-27 |
| Runs | A53 (cpu0): 11:13:35 to 11:55:04 UTC, 5 runs of 8.2 to 8.4 min, all exit 0, stderr empty. A73 (cpu6): 11:55:04 to 12:30:26 UTC, 5 runs of 6.8 to 7.4 min, all exit 0, stderr empty. Run times in [`raw/`](precompose-bench-ok3572-c-2026-12-27/raw/) `run-*.meta` | observed 2026-12-27 |
| Display client | none stopped, nothing else stopped; the factory Weston kept running and the bench needs no DRM master. Weston's own load during the timing is not measured | observed 2026-12-27 |
| cpufreq governor | before: `schedutil` on all three policies. A53: `PIN performance` for policy0, then `RESTORE schedutil ok`. A73: `PIN performance` for policy6, then `RESTORE schedutil ok`. After: `schedutil` on all three policies (read back from the final snapshot) | observed 2026-12-27 |
| Clock before | A53 snapshot: policy0 1800000 kHz, policy4 1608000, policy6 1200000 (`scaling_cur_freq`; policy4 has `scaling_min_freq` 1608000) | observed 2026-12-27 |
| Clock during | `scaling_cur_freq` of the pinned core every 0.5 s: A53 4791 samples, every one 2112000 kHz (policy0 max); A73 4072 samples, every one 2208000 kHz (policy6 max) | observed 2026-12-27 |
| Clock after | after the A53 runs: policy0 2016000 kHz (`schedutil` again), policy4 1608000, policy6 1200000. After the A73 runs: policy0 1800000, policy4 1608000, policy6 1200000 | observed 2026-12-27 |
| Temperature (5 SoC thermal zones: soc, gpu-npu, ddr, littlecore, bigcore) | before the A53 runs 37.9 to 41.6 °C; after the A53 runs 41.6 to 45.3 °C; before the A73 runs 41.6 to 45.3 °C; after the A73 runs 42.5 to 45.3 °C. During: A53 runs 37.9 to 45.3 °C, A73 runs 41.6 to 47.2 °C over all zones and samples. Range over the session 37.9 to 47.2 °C | observed 2026-12-27 |
| Mapping attribute | **not measured** for the user mapping's attribute: no stock interface reads it (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)). Read during an A53 run, with the bench's mappings held ([`raw/mapping-readout.txt`](precompose-bench-ok3572-c-2026-12-27/raw/mapping-readout.txt)): `/proc/<pid>/maps` shows no mapping with a `/dev/dri/card0` path; the dumb-buffer mappings are two `rw-s` regions of 8100 kB (Rss 8100 kB) named `/dmabuf:<id>-drm-harness`, `VmFlags: rd wr sh mr mw me ms io de dd mm`; the process also holds four `/dmabuf:...` fds. `dma-coherent` is absent on the `display-subsystem` devicetree node. `/proc/config.gz` lists `CONFIG_DEBUG_FS=y`, `CONFIG_DEBUG_KERNEL=y`, `CONFIG_PROC_PAGE_MONITOR=y` and no `CONFIG_PTDUMP_DEBUGFS`; debugfs was already mounted and `/sys/kernel/debug/kernel_page_tables` does not exist. The `VmFlags` do not name a memory type. A Normal-NC (write-combine) mapping is inferred from the absent `dma-coherent` and from the Rockchip driver setting write-combine itself (read from source on mainline v6.18.55, this vendor 6.12.58 kernel's source not read), not read | observed 2026-12-27 (smaps, devicetree, config), inferred (attribute), not measured |
| Restored | governors back to `schedutil` (RESTORE ok for both pins, three policies read back); no process left running; the `mktemp` directory removed; no package installed, no module loaded, no reboot, no power cycle, no DRM, boot or udev setting changed | observed 2026-12-27 |
| Raw side files | [`raw/`](precompose-bench-ok3572-c-2026-12-27/raw/): snapshots before and after, PIN and RESTORE lines, state files, frequency and temperature samples, start/end/exit per run, the mapping readout | observed 2026-12-27 |

## Results

Logs: `bench-a53-run1.log` to `bench-a53-run5.log` and `bench-a73-run1.log` to `bench-a73-run5.log` in
[`precompose-bench-ok3572-c-2026-12-27/`](precompose-bench-ok3572-c-2026-12-27/); each has a `-summary.md`
(`python3 -I scripts/precompose-bench-summary.py`, all 10 exit 0, `Verdict: OK, 72 cases parsed from a well-formed v1
log; timings only, not a display result.`). Runs tables, all paths with min-max and spread:
[`bench-a53-runs.md`](precompose-bench-ok3572-c-2026-12-27/bench-a53-runs.md) and
[`bench-a73-runs.md`](precompose-bench-ok3572-c-2026-12-27/bench-a73-runs.md)
(`python3 -I scripts/precompose-bench-runs.py` over the five logs of a core, exit 0, `Verdict: OK, 5 runs, 72 cases` for
each). The runs script prints `n/a` in its ratio columns because each path has its own case name; the ratios below are
computed by hand from its medians (inferred).

In the tables each time is the median over the 5 runs of the per-run median of 100 blends; "(spread %)" is
(max - min) / median of the five per-run medians. `shadow-blend`, `shadow-copy` and `shadow` are three lines from the same
iterations, so `shadow` is not the sum of the other two medians exactly. ns/px is the median divided by covered pixels
(for premul25 the copy moves four times the covered pixels). Ratios are `shadow` and `heap` median over `blend+sync`
median (inferred, computed).

Table 1: blend, heap and shadow paths on one Cortex-A53 core (cpu0, performance governor), 5 runs, observed 2026-12-27.

| case | covered px | blend+sync ms (spread %) | heap ms (spread %) | shadow-blend ms | shadow-copy ms | shadow ms (spread %) | shadow ns/px | blend+sync ns/px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 1.692 (1.09) | 0.086 (0.14) | 0.572 | 0.003 | 0.575 (0.09) | 140.4 | 413.2 | 0.340 | 0.051 |
| 64x64-premul100 | 4096 | 2.259 (0.79) | 0.095 (0.26) | 0.612 | 0.004 | 0.615 (0.52) | 150.2 | 551.4 | 0.272 | 0.042 |
| 64x64-premul25 | 1024 | 1.747 (1.72) | 0.035 (0.35) | 0.529 | 0.004 | 0.533 (0.14) | 520.4 | 1705.9 | 0.305 | 0.020 |
| 256x256-opaque | 65536 | 18.982 (0.58) | 1.424 (1.47) | 9.186 | 0.100 | 9.290 (0.40) | 141.8 | 289.6 | 0.489 | 0.075 |
| 256x256-premul100 | 65536 | 20.126 (0.16) | 1.548 (0.68) | 9.797 | 0.106 | 9.907 (0.38) | 151.2 | 307.1 | 0.492 | 0.077 |
| 256x256-premul25 | 16384 | 11.840 (0.85) | 0.541 (0.18) | 8.459 | 0.117 | 8.576 (0.26) | 523.5 | 722.7 | 0.724 | 0.046 |
| 1920x120-opaque | 230400 | 60.921 (21.28) | 5.107 (0.65) | 32.371 | 0.446 | 32.788 (0.18) | 142.3 | 264.4 | 0.538 | 0.084 |
| 1920x120-premul100 | 230400 | 68.741 (13.47) | 5.789 (0.37) | 34.479 | 0.408 | 34.896 (0.09) | 151.5 | 298.4 | 0.508 | 0.084 |
| 1920x120-premul25 | 57600 | 37.949 (11.70) | 1.983 (0.27) | 29.769 | 0.360 | 30.128 (0.12) | 523.1 | 658.8 | 0.794 | 0.052 |
| 1920x1080-opaque | 2073600 | 562.684 (21.49) | 46.078 (0.15) | 292.871 | 3.888 | 296.841 (0.14) | 143.2 | 271.4 | 0.528 | 0.082 |
| 1920x1080-premul100 | 2073600 | 726.333 (20.24) | 52.219 (0.17) | 312.205 | 3.731 | 316.038 (0.43) | 152.4 | 350.3 | 0.435 | 0.072 |
| 1920x1080-premul25 | 518400 | 374.600 (5.25) | 18.749 (0.22) | 269.134 | 3.911 | 273.210 (0.03) | 527.0 | 722.6 | 0.729 | 0.050 |

Table 2: blend, heap and shadow paths on one Cortex-A73 core (cpu6, performance governor), 5 runs, observed 2026-12-27.

| case | covered px | blend+sync ms (spread %) | heap ms (spread %) | shadow-blend ms | shadow-copy ms | shadow ms (spread %) | shadow ns/px | blend+sync ns/px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 2.272 (0.46) | 0.083 (0.05) | 0.568 | 0.004 | 0.572 (0.18) | 139.6 | 554.8 | 0.252 | 0.037 |
| 64x64-premul100 | 4096 | 3.443 (0.58) | 0.095 (0.13) | 0.623 | 0.004 | 0.627 (0.08) | 153.1 | 840.5 | 0.182 | 0.028 |
| 64x64-premul25 | 1024 | 2.934 (0.59) | 0.030 (0.28) | 0.536 | 0.004 | 0.540 (0.22) | 527.1 | 2865.0 | 0.184 | 0.010 |
| 256x256-opaque | 65536 | 22.195 (0.28) | 1.343 (0.20) | 9.094 | 0.079 | 9.174 (0.31) | 140.0 | 338.7 | 0.413 | 0.061 |
| 256x256-premul100 | 65536 | 24.111 (0.17) | 1.566 (2.83) | 9.996 | 0.087 | 10.083 (0.54) | 153.8 | 367.9 | 0.418 | 0.065 |
| 256x256-premul25 | 16384 | 13.816 (0.07) | 0.457 (0.08) | 8.555 | 0.106 | 8.661 (0.09) | 528.7 | 843.2 | 0.627 | 0.033 |
| 1920x120-opaque | 230400 | 48.249 (0.54) | 4.597 (0.14) | 32.096 | 0.248 | 32.350 (0.21) | 140.4 | 209.4 | 0.670 | 0.095 |
| 1920x120-premul100 | 230400 | 58.908 (32.61) | 4.945 (1.49) | 34.918 | 0.250 | 35.164 (0.42) | 152.6 | 255.7 | 0.597 | 0.084 |
| 1920x120-premul25 | 57600 | 36.336 (0.31) | 1.549 (2.03) | 30.034 | 0.191 | 30.237 (0.22) | 524.9 | 630.8 | 0.832 | 0.043 |
| 1920x1080-opaque | 2073600 | 473.094 (20.27) | 41.278 (0.05) | 290.029 | 1.668 | 291.650 (0.49) | 140.7 | 228.2 | 0.616 | 0.087 |
| 1920x1080-premul100 | 2073600 | 501.062 (34.64) | 43.683 (0.34) | 315.582 | 1.732 | 317.329 (0.35) | 153.0 | 241.6 | 0.633 | 0.087 |
| 1920x1080-premul25 | 518400 | 347.156 (8.71) | 13.796 (0.52) | 270.973 | 1.745 | 272.902 (0.19) | 526.4 | 669.7 | 0.786 | 0.040 |

Verbatim, the 1920x1080 opaque lines of the A73 run 2:

```
BENCH case=1920x1080-opaque-blend dst=1920x1080 src=1920x1080 covered=2073600 path=blend ns_min=489498621 ns_median=490929167 ns_max=492476926
BENCH case=1920x1080-opaque-blend+sync dst=1920x1080 src=1920x1080 covered=2073600 path=blend+sync ns_min=493012025 ns_median=494534590 ns_max=497326966
BENCH case=1920x1080-opaque-heap dst=1920x1080 src=1920x1080 covered=2073600 path=heap ns_min=41199465 ns_median=41279758 ns_max=41503554
BENCH case=1920x1080-opaque-shadow-blend dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-blend ns_min=288634697 ns_median=290029190 ns_max=290451659
BENCH case=1920x1080-opaque-shadow-copy dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-copy ns_min=1571040 ns_median=1602124 ns_max=3595305
BENCH case=1920x1080-opaque-shadow dst=1920x1080 src=1920x1080 covered=2073600 path=shadow ns_min=290218903 ns_median=291650272 ns_max=292755618
```

## What this shows

- **Shadow plus copy beats the in-place mapped blend on both core types, in every one of the 24 cases** (5 runs, observed
  2026-12-27; ratios computed, inferred). A53: `shadow` is 0.27 to 0.79 of `blend+sync` (1920x1080 opaque 296.8 ms against
  562.7 ms, 0.53; premul25 full screen 273.2 against 374.6 ms, 0.73). A73: 0.18 to 0.83 (1920x1080 opaque 291.7 against
  473.1 ms, 0.62; premul25 0.79). Rows whose `blend+sync` spread is above 10 % (A53 1920x120 and 1920x1080 opaque and
  premul100, 1920x120 premul25; A73 1920x1080 opaque and premul100, 1920x120 premul100) have a less certain ratio.
- **The copy is small.** `shadow-copy` of the covered rectangle into the mapped buffer is 3.9 ms (A53) and 1.7 ms (A73)
  for the full 1920x1080 frame, 0.2 to 0.45 ms for 1920x120, 0.08 to 0.12 ms for 256x256, 0.003 to 0.004 ms for 64x64; at
  most 1.4 % of `shadow` on the A53 and 0.6 % on the A73 for the large cases. The `shadow` cost is the blend into the
  shadow. (observed)
- **Reading the overlay from the mapped buffer is the remaining cost.** `shadow-blend` (destination in cached heap,
  overlay read from a mapped buffer) is 292.9 ms for 1920x1080 opaque on the A53 against 46.1 ms for `heap` (6.4 times),
  and 290.0 against 41.3 ms on the A73 (7.0 times). The `heap` path is the floor if both inputs were in cached memory.
  (observed numbers; that the overlay's uncached read causes the gap is inferred, the mapping attribute was not read.)
- **The two core types give nearly the same `shadow` time** (1920x1080 opaque 296.8 ms on the A53 at 2112 MHz, 291.7 ms
  on the A73 at 2208 MHz), while `heap` is faster on the A73 (41.3 against 46.1 ms) and `blend+sync` is faster on the A73
  for opaque (473 against 563 ms) but slower for the small cases (64x64 opaque 2.27 against 1.69 ms). So the `shadow`
  path is bound by the mapped-buffer read, not by the core. (observed numbers, the bound is inferred)
- **Large-case `blend+sync` is not steady run to run on either core.** Pinned frequency was constant in every sample, so
  the governor is not the cause. A53 1920x1080 opaque per-run `blend+sync` medians 557, 563, 547, 574 and 668 ms (run 5 is
  the outlier, spread 21.5 %); A73 466, 495, 473, 539 and 443 ms (spread 20.3 %). The `shadow` rows spread 0.03 to 0.54 %.
  Within a run the iterations are steady (ns_min to ns_max within about 2 % in the runs shown). The cause was not
  measured (mapped-buffer placement or other memory traffic, including Weston, are only candidates, inferred).
  (observed numbers, cause not measured)
- **Heap on this board agrees with 2026-12-25 on the A53:** 1920x1080 opaque heap 46.1 ms against 46.0 ms there.
  (observed)
- **The `blend+sync` of the A53 is about the same as the 2026-12-25 single run:** 562.7 ms median (557 ms in run 1) against
  594.1 ms there under `schedutil`; the clock behind the earlier run was not sampled. (observed)
- **Not measured:** the mapping's cache attribute (above); hardware performance counters; Weston's load during the timing;
  cases other than the default sizes and kinds; cpu4-5 (the second A53 policy); `schedutil` against `performance` for the
  shadow path; the other A73 core.

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.
