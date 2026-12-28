# precompose-bench on the OK3572-C, second A53 policy (cpu4), the other A73 core (cpu7) and Weston's load, observed 2026-12-28

`drm-harness precompose-bench` on the Forlinx OK3572-C (RK3572) with all six paths (`blend`, `blend+sync`, `heap`,
`shadow-blend`, `shadow-copy`, `shadow`): 5 clean runs on one Cortex-A53 core of the second policy (cpu4, policy4 =
cpu4-5) and 5 runs on the other Cortex-A73 core (cpu7, policy6 = cpu6-7), with the factory Weston running and its CPU
time sampled during every run. Plan #501, item `bench-ok3572-policy4-a73b-weston`. Earlier page, which has cpu0 (policy0)
and cpu6 (policy6) and did not measure Weston's load, not modified:
[`precompose-bench-ok3572-c-2026-12-27.md`](precompose-bench-ok3572-c-2026-12-27.md).

Tags: **observed 2026-12-28** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, process ids, machine and boot ids)
are not written here.

A CPU blend is not hardware composition. This is a timing of a CPU blend on a dumb buffer, not a display result: nothing
was committed or shown. A CPU blend is not hardware composition and never counts toward M1, M2 or M3. It is a
non-milestone measurement.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `e63ee3f4a38f` (tip of `main` this item started from; includes `path=shadow`) | observed 2026-12-28 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `444b1d869418557a5d84affed62a3ff8cfc1c34d7898fe9a2dd4cb251da6126a`, equal on host and on the board | observed 2026-12-28 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp` with `precompose-board-conditions.sh` (sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f`) and `proc-sample.sh` (sha256 `801c9e9a3b3688e0236ebc922998caaecae310820d5da61a0f9c4846b5c85b4c`); the directory was removed at the end | observed 2026-12-28 |
| Board / kernel | OK3572-C, factory Buildroot image, 8 CPUs; cpufreq policy0 = cpu0-3 (A53), policy4 = cpu4-5 (A53), policy6 = cpu6-7 (A73); not rebooted, not power-cycled | observed 2026-12-28 |
| DRM device | `/dev/dri/card0`; output 1920x1080 XR24 from the connector (log header `output=1920x1080 format=XR24`); every log has 72 `BENCH` lines | observed 2026-12-28 |
| Command | `taskset -c 4 ./drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 > bench-a53-runN.log` (cpu4) and the same with `taskset -c 7` (cpu7, `bench-a73-runN.log`); defaults only (sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; all six paths; 100 iterations); stderr empty, exit 0 in every run | observed 2026-12-28 |
| Runs cpu4 | run 1 19:33:43 to 19:42:29 UTC, runs 2 to 5 19:42:29 to 20:15:04, run 6 20:52:08 to 21:00:29 (7.9 to 8.8 min each). **Run 1 is not in the cpu4 tables** (see "Run 1 of cpu4"); the 5 clean runs are 2, 3, 4, 5 and 6 | observed 2026-12-28 |
| Runs cpu7 | 20:15:05 to 20:50:37 UTC, 5 runs of 6.6 to 7.5 min | observed 2026-12-28 |
| Display client | none stopped, nothing else stopped; the factory Weston kept running and the bench needs no DRM master. Weston's CPU time was sampled (below) | observed 2026-12-28 |
| cpufreq governor, as found at the start of the first cpu4 run (19:32 UTC) | policy0 `schedutil`, policy4 `performance` (`scaling_min_freq` 2016000), policy6 `schedutil`. policy4 was not as the earlier page found it: an earlier interrupted attempt of this same item had pinned it and not restored it (inferred from leftover files on the board). That earlier attempt's own first snapshot (17:10 UTC) read `schedutil` on all three policies with policy4 `scaling_min_freq` 1608000, as on 2026-12-27 | observed 2026-12-28 |
| cpufreq governor, during | the pin recorded `PIN performance` for policy4 (saved state `performance`, so the pin changed nothing there) and policy6 (saved `performance`: the stale earlier attempt had set policy6 `performance` between 19:32 and 20:15, inferred); each restore wrote back what was saved, `RESTORE performance ok` for both. Governor on policy4 and policy6 was `performance` during all of runs 1 to 5 of cpu4 and all cpu7 runs. Run 6 of cpu4 started from `schedutil` on all three policies: `PIN performance`, then `RESTORE schedutil ok` | observed 2026-12-28 |
| cpufreq governor, after | after run 6 and before this page: `schedutil` on all three policies (`scaling_min_freq` 408000, 1608000, 408000), set back by hand (`echo schedutil` to policy4 and policy6 `scaling_governor`, nothing else) after the cpu7 runs, to leave the board as the first snapshot of this item found it; read back after run 6. This equals the governor before the first attempt of this item and the 2026-12-27 page; it differs from the policy4 and policy6 values at 19:32 UTC, which were the stale leftovers | observed 2026-12-28 |
| Clock before | 19:32 UTC: policy0 2016000 kHz, policy4 2112000, policy6 2208000 (`scaling_cur_freq`). Before run 6 (20:52 UTC, all `schedutil`): policy0 2016000, policy4 1608000, policy6 1200000 | observed 2026-12-28 |
| Clock during | `scaling_cur_freq` of the pinned core every 0.5 s: cpu4 runs 1 to 5 4770 samples and run 6 962 samples, every one 2112000 kHz (policy4 max); cpu7 4095 samples, every one 2208000 kHz (policy6 max) | observed 2026-12-28 |
| Clock after | after the cpu7 runs 20:50 UTC: policy0 1800000 kHz, policy4 2112000, policy6 2208000; after restoring and before run 6: 2112000, 1608000, 1200000; after run 6: policy0 2016000, policy4 2112000, policy6 1200000 | observed 2026-12-28 |
| Temperature (5 SoC thermal zones: soc, gpu-npu, ddr, littlecore, bigcore) | before the first cpu4 run 43.5 to 48.1 °C; after the cpu7 runs 43.5 to 46.2 °C; before run 6 41.6 to 45.3 °C; after run 6 41.6 to 45.3 °C. During: cpu4 runs 1 to 5 42.5 to 49.9 °C, run 6 41.6 to 46.2 °C, cpu7 runs 42.5 to 48.1 °C over all zones and samples. Range over the session 41.6 to 49.9 °C | observed 2026-12-28 |
| Mapping attribute | **mapping attribute: not measured** (no stock interface reads it; see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md); the 2026-12-27 page read the maps and found no memory type). Not read again here | not measured |
| Restored | governors back to `schedutil` on all three policies (read back); Weston untouched and still running; no process of this item left on the board; the `mktemp` directories of this item and of the earlier interrupted attempt removed; no package installed, no module loaded, no reboot, no power cycle, no DRM, boot or udev setting changed | observed 2026-12-28 |
| Raw side files | [`raw/`](precompose-bench-ok3572-c-2026-12-28/raw/): snapshots, PIN and RESTORE lines, state files, frequency and temperature samples, Weston samples, start/exit lines per run, the driver scripts | observed 2026-12-28 |

### Run 1 of cpu4

Run 1 of cpu4 (19:33:43 to 19:42:29 UTC) overlapped, for about the first four minutes, the end of a `precompose-bench`
run on cpu7 left by the earlier interrupted attempt of this item (its log was last written at 03:37 on the board's local clock, which is 19:37 UTC; inferred from file times, the attempt's directory has been removed). Run 1's `shadow` 1920x1080 opaque is
340.2 ms against 296.1 to 296.4 ms in runs 2 to 6 and its Weston ticks are the highest, so it is treated as disturbed.
Its log, summary and samples are kept ([`bench-a53-run1.log`](precompose-bench-ok3572-c-2026-12-28/bench-a53-run1.log),
and a runs table over all six, [`raw/bench-a53-runs-all6-incl-run1.txt`](precompose-bench-ok3572-c-2026-12-28/raw/bench-a53-runs-all6-incl-run1.txt),
`Verdict: OK, 6 runs, 72 cases`), and cpu4 was run a sixth time (run 6) to have 5 undisturbed runs. A process listing at 19:41 UTC and before run 6 showed only the session's own sampler and bench processes
(observed); runs 2 to 5 and the cpu7 runs were not watched continuously.

## Results

Logs: `bench-a53-run1.log` to `bench-a53-run6.log` (cpu4) and `bench-a73-run1.log` to `bench-a73-run5.log` (cpu7) in
[`precompose-bench-ok3572-c-2026-12-28/`](precompose-bench-ok3572-c-2026-12-28/); each has a `-summary.txt`
(`python3 -I scripts/precompose-bench-summary.py`, all 11 exit 0, `Verdict: OK, 72 cases parsed from a well-formed v1
log; timings only, not a display result.`). Runs tables, all paths with min-max and spread:
[`bench-a53-runs.txt`](precompose-bench-ok3572-c-2026-12-28/bench-a53-runs.txt) (cpu4, runs 2 to 6) and
[`bench-a73-runs.txt`](precompose-bench-ok3572-c-2026-12-28/bench-a73-runs.txt) (cpu7)
(`python3 -I scripts/precompose-bench-runs.py` over the five logs of a core, exit 0): `Verdict: OK, 5 runs, 72 cases` for
cpu4 and `Verdict: OK, 5 runs, 72 cases` for cpu7. The runs script prints `n/a` in its ratio columns because each path has
its own case name; the ratios below are computed by hand from its medians (inferred). In the tables each time is the median
over the 5 runs of the per-run median of 100 blends; "(spread %)" is (max - min) / median of the five per-run medians.
The last two columns are the 2026-12-27 medians on cpu0 (cpu4 table) and cpu6 (cpu7 table), from that page's runs tables.

Table 1: blend, heap and shadow paths on one Cortex-A53 core of policy4 (cpu4, `performance` pinned, 2112000 kHz), 5 runs, observed 2026-12-28, against cpu0 on 2026-12-27.

| case | covered px | blend+sync ms (spread %) | heap ms (spread %) | shadow-blend ms | shadow-copy ms | shadow ms (spread %) | shadow ns/px | blend+sync ns/px | shadow : blend+sync | heap : blend+sync | 2026-12-27 blend+sync ms | 2026-12-27 shadow ms |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 1.687 (1.08) | 0.086 (0.29) | 0.571 | 0.003 | 0.574 (0.31) | 140.2 | 412.0 | 0.340 | 0.051 | 1.692 | 0.575 |
| 64x64-premul100 | 4096 | 2.236 (0.90) | 0.095 (0.31) | 0.610 | 0.004 | 0.614 (0.44) | 149.9 | 545.8 | 0.275 | 0.042 | 2.259 | 0.615 |
| 64x64-premul25 | 1024 | 1.716 (0.64) | 0.035 (0.59) | 0.528 | 0.004 | 0.532 (0.43) | 519.4 | 1676.2 | 0.310 | 0.020 | 1.747 | 0.533 |
| 256x256-opaque | 65536 | 18.940 (0.29) | 1.519 (1.35) | 9.299 | 0.237 | 9.535 (0.11) | 145.5 | 289.0 | 0.503 | 0.080 | 18.982 | 9.290 |
| 256x256-premul100 | 65536 | 20.035 (0.12) | 1.687 (1.07) | 9.907 | 0.235 | 10.144 (0.14) | 154.8 | 305.7 | 0.506 | 0.084 | 20.126 | 9.907 |
| 256x256-premul25 | 16384 | 11.797 (0.64) | 0.562 (1.10) | 8.488 | 0.208 | 8.699 (0.27) | 530.9 | 720.0 | 0.737 | 0.048 | 11.840 | 8.576 |
| 1920x120-opaque | 230400 | 60.728 (42.05) | 5.084 (0.16) | 32.348 | 0.458 | 32.805 (0.17) | 142.4 | 263.6 | 0.540 | 0.084 | 60.921 | 32.788 |
| 1920x120-premul100 | 230400 | 78.852 (30.93) | 5.765 (0.77) | 34.472 | 0.448 | 34.921 (0.05) | 151.6 | 342.2 | 0.443 | 0.073 | 68.741 | 34.896 |
| 1920x120-premul25 | 57600 | 37.829 (22.83) | 2.060 (1.02) | 29.748 | 0.418 | 30.167 (0.10) | 523.7 | 656.8 | 0.797 | 0.054 | 37.949 | 30.128 |
| 1920x1080-opaque | 2073600 | 560.714 (18.05) | 45.799 (0.17) | 292.357 | 3.875 | 296.331 (0.11) | 142.9 | 270.4 | 0.528 | 0.082 | 562.684 | 296.841 |
| 1920x1080-premul100 | 2073600 | 654.581 (17.86) | 51.860 (0.20) | 311.513 | 3.857 | 315.408 (0.09) | 152.1 | 315.7 | 0.482 | 0.079 | 726.333 | 316.038 |
| 1920x1080-premul25 | 518400 | 365.874 (0.95) | 18.684 (0.37) | 268.936 | 3.824 | 272.811 (0.04) | 526.3 | 705.8 | 0.746 | 0.051 | 374.600 | 273.210 |

Table 2: blend, heap and shadow paths on one Cortex-A73 core (cpu7, `performance` pinned, 2208000 kHz), 5 runs, observed 2026-12-28, against cpu6 on 2026-12-27.

| case | covered px | blend+sync ms (spread %) | heap ms (spread %) | shadow-blend ms | shadow-copy ms | shadow ms (spread %) | shadow ns/px | blend+sync ns/px | shadow : blend+sync | heap : blend+sync | 2026-12-27 blend+sync ms | 2026-12-27 shadow ms |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 2.259 (2.67) | 0.083 (0.15) | 0.561 | 0.004 | 0.565 (0.32) | 137.9 | 551.5 | 0.250 | 0.037 | 2.272 | 0.572 |
| 64x64-premul100 | 4096 | 3.424 (2.52) | 0.091 (0.05) | 0.618 | 0.004 | 0.622 (0.18) | 151.7 | 836.0 | 0.182 | 0.027 | 3.443 | 0.627 |
| 64x64-premul25 | 1024 | 2.922 (2.49) | 0.030 (0.56) | 0.533 | 0.004 | 0.537 (0.48) | 524.6 | 2853.6 | 0.184 | 0.010 | 2.934 | 0.540 |
| 256x256-opaque | 65536 | 22.053 (0.36) | 1.346 (0.54) | 8.978 | 0.081 | 9.058 (0.14) | 138.2 | 336.5 | 0.411 | 0.061 | 22.195 | 9.174 |
| 256x256-premul100 | 65536 | 23.974 (0.46) | 1.490 (0.35) | 9.886 | 0.081 | 9.973 (0.36) | 152.2 | 365.8 | 0.416 | 0.062 | 24.111 | 10.083 |
| 256x256-premul25 | 16384 | 13.795 (1.18) | 0.447 (0.14) | 8.520 | 0.110 | 8.632 (0.28) | 526.9 | 842.0 | 0.626 | 0.032 | 13.816 | 8.661 |
| 1920x120-opaque | 230400 | 47.752 (26.77) | 4.625 (0.50) | 31.694 | 0.249 | 31.934 (0.26) | 138.6 | 207.3 | 0.669 | 0.097 | 48.249 | 32.350 |
| 1920x120-premul100 | 230400 | 52.083 (37.71) | 5.119 (0.10) | 34.917 | 0.241 | 35.164 (0.28) | 152.6 | 226.1 | 0.675 | 0.098 | 58.908 | 35.164 |
| 1920x120-premul25 | 57600 | 36.185 (12.38) | 1.578 (0.36) | 29.997 | 0.191 | 30.192 (0.09) | 524.2 | 628.2 | 0.834 | 0.044 | 36.336 | 30.237 |
| 1920x1080-opaque | 2073600 | 436.084 (18.36) | 41.391 (0.07) | 287.136 | 1.623 | 288.820 (0.14) | 139.3 | 210.3 | 0.662 | 0.095 | 473.094 | 291.650 |
| 1920x1080-premul100 | 2073600 | 612.922 (27.35) | 45.519 (0.08) | 315.164 | 1.757 | 317.048 (0.21) | 152.9 | 295.6 | 0.517 | 0.074 | 501.062 | 317.329 |
| 1920x1080-premul25 | 518400 | 339.786 (13.40) | 14.265 (0.11) | 271.246 | 1.727 | 273.013 (0.14) | 526.6 | 655.5 | 0.803 | 0.042 | 347.156 | 272.902 |

Table 3: the 1920x1080 opaque medians, in ms, per core, observed 2026-12-28 (cpu0 and cpu6 from the 2026-12-27 page).

| core | blend+sync | shadow | heap | shadow : blend+sync | per-run blend+sync (runs in order) | per-run shadow |
|---|---|---|---|---|---|---|
| cpu4 (A53, policy4) | 560.714 (spread 18.05 %) | 296.331 (spread 0.11 %) | 45.799 | 0.528 | 560.7, 546.2, 646.9, 588.1, 545.7 | 296.2, 296.1, 296.3, 296.4, 296.4 |
| cpu0 (A53, policy0, 2026-12-27) | 562.684 | 296.841 | 46.078 | 0.528 | 557, 563, 547, 574, 668 | not listed |
| cpu7 (A73, policy6) | 436.084 (spread 18.36 %) | 288.820 (spread 0.14 %) | 41.391 | 0.662 | 433.0, 431.4, 511.4, 436.1, 474.0 | 288.6, 288.8, 288.9, 288.8, 288.5 |
| cpu6 (A73, policy6, 2026-12-27) | 473.094 | 291.650 | 41.278 | 0.616 | 466, 495, 473, 539, 443 | not listed |

## Weston's load

The factory Weston (process name `weston`, found through `/proc/*/comm`; its PID is not written here) was running on the
stock image before, during and after. It was sampled with [`scripts/proc-sample.sh`](../../scripts/proc-sample-README.md)
(every 0.5 s, `-p` its PID; `utime` plus `stime` from `/proc/<pid>/stat`, clock ticks of 10 ms, `clk_tck` fallback 100
because the board has no `getconf`) over the whole of each core's five runs, and `utime`, `stime` and the CPU the main
thread last ran on were read from `/proc/<pid>/stat` at the start and end of every run
([`raw/times-a53*.txt`](precompose-bench-ok3572-c-2026-12-28/raw/), [`raw/times-a73.txt`](precompose-bench-ok3572-c-2026-12-28/raw/times-a73.txt)).
Share = CPU-ticks delta over the wall time between the two reads, as % of one core, and divided by 8 for the 8 CPUs.
One tick is 10 ms, so a run's figure is good to about +-1 tick, i.e. +-0.002 % of a core over 8 minutes.

Table 4: Weston's CPU share during the runs, observed 2026-12-28.

| run | wall s | Weston ticks (utime+stime) | % of one core | % of 8 CPUs | main thread's CPU at start, end of run |
|---|---|---|---|---|---|
| cpu4 run 1 (disturbed, not in totals) | 525.5 | 34 | 0.065 | 0.0081 | 0, 6 |
| cpu4 run 2 | 475.7 | 16 | 0.034 | 0.0042 | 6, 7 |
| cpu4 run 3 | 479.7 | 14 | 0.029 | 0.0036 | 7, 6 |
| cpu4 run 4 | 495.2 | 17 | 0.034 | 0.0043 | 6, 6 |
| cpu4 run 5 | 505.2 | 26 | 0.051 | 0.0064 | 6, 7 |
| cpu4 run 6 | 500.5 | 27 | 0.054 | 0.0067 | 3, 2 |
| **cpu4 runs 2 to 6** | 2456.3 | 100 | **0.041** | **0.0051** | |
| cpu7 run 1 | 394.4 | 27 | 0.068 | 0.0086 | 7, 0 |
| cpu7 run 2 | 438.9 | 31 | 0.071 | 0.0088 | 0, 4 |
| cpu7 run 3 | 447.9 | 27 | 0.060 | 0.0075 | 4, 5 |
| cpu7 run 4 | 433.9 | 27 | 0.062 | 0.0078 | 5, 4 |
| cpu7 run 5 | 417.7 | 21 | 0.050 | 0.0063 | 4, 0 |
| **cpu7 runs 1 to 5** | 2132.7 | 133 | **0.062** | **0.0078** | |
| **all 10 counted runs** | 4589.0 | 233 | **0.051** | **0.0063** | |

Also, with the bench not running, the same sampler over 60 s (120 samples) read 5 ticks (50 ms), 0.08 % of one core
([`raw/proc-weston-idle.txt`](precompose-bench-ok3572-c-2026-12-28/raw/proc-weston-idle.txt); that window is short and
one tick is 0.017 % of it), taken at 19:32 UTC before the first run. Weston's `Cpus_allowed_list` was `0-7` (read after
the session; five threads; not pinned). The CPU of the main thread read at the start and end of runs is one sample each, not a distribution: during the cpu4
runs it read cpu0, cpu2, cpu3, cpu6 and cpu7 (never cpu4), during the cpu7 runs cpu0, cpu4, cpu5 and cpu7 (cpu7 only at the
start of run 1). Weston was not kept off the benchmarked core, and the per-run reads do not show it on that core except at
that one moment (observed). Which CPUs its other threads ran on was not sampled.

- Weston used about 0.04 to 0.07 % of one core while the bench ran, a few ticks in a thousand, and about 0.08 % of one
  core idle in a short window: its load is not distinguishable from idle at this resolution (observed, inferred
  reading). The `blend+sync` spread of 18 % on both cores is therefore not explained by Weston's CPU time; Weston's
  memory traffic and the display scan-out were not measured (not measured).
- Weston's time was sampled by `/proc` ticks only: no per-thread breakdown, no GPU time, no memory bandwidth (not
  measured).

## What this shows

- **cpu4 (the second A53 policy) matches cpu0.** 1920x1080 opaque `blend+sync` 560.7 ms against 562.7 ms and `shadow`
  296.3 ms against 296.8 ms (ratio 0.528 on both); `heap` 45.8 against 46.1 ms. Across the 12 cases the `shadow` medians
  are within 3 % of the 2026-12-27 cpu0 numbers (1920x120 premul100 `blend+sync` 78.9 against 68.7 ms and 1920x1080
  premul100 654.6 against 726.3 ms are spread cases, 31 % and 18 %). So the second A53 policy is not a different
  result from the first; no difference was found (observed numbers, same clock 2112000 kHz).
- **cpu7 matches cpu6 on `shadow` and `heap`, and `blend+sync` is noisy.** 1920x1080 opaque `shadow` 288.8 ms against
  291.7 ms (-1 %), `heap` 41.4 against 41.3 ms, `blend+sync` 436.1 against 473.1 ms with a spread of 18 % each. The
  `shadow` rows spread 0.04 to 0.5 % on both cores.
- **`shadow` beats `blend+sync` in every one of the 24 cases on both cores** (ratios 0.18 to 0.83 on cpu7, 0.28 to 0.80 on
  cpu4, computed; premul25 full screen 0.75 and 0.80, observed 2026-12-28).
- **The large-case `blend+sync` is not steady run to run on either core**, as on 2026-12-27: cpu4 per-run 1920x1080 opaque
  547 to 647 ms, cpu7 431 to 511 ms, with a constant clock in every sample. Weston's CPU time was 0.03 to 0.07 % of one core
  and does not explain it; the cause was not measured.
- **`shadow-copy` of cpu4 at 256x256 reads 0.21 to 0.24 ms against 0.10 to 0.12 ms on cpu0 on 2026-12-27** (and 0.4 ms
  at 1920x120): a small cost next to `shadow` (about 2.5 %); the cause was not looked into (observed).
- **Not measured:** the mapping's cache attribute; hardware performance counters; Weston's memory and GPU use and its
  per-thread CPU placement; cases other than the default sizes and kinds; `schedutil` against `performance` for the shadow
  path; cpu5 and cpu1 to cpu3 (other cores of the same policies).

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.
