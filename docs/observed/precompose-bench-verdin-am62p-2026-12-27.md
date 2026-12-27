# precompose-bench on the Verdin AM62P (TI AM62P, Cortex-A53, Torizon OS), observed 2026-12-27

`drm-harness precompose-bench` on the Verdin AM62P (resource `verdin-am62p`) under its running Torizon OS, with all
six paths (`blend`, `blend+sync`, `heap`, `shadow-blend`, `shadow-copy`, `shadow`): 6 runs on one Cortex-A53 core
(cpu0), the cpufreq policy pinned to the `performance` governor. Plan #499, item `bench-am62p`. This is the first
precompose-bench page for this board. Template:
[`precompose-bench-nanopc-t6-2026-12-26.md`](precompose-bench-nanopc-t6-2026-12-26.md).

Tags: **observed 2026-12-27** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, machine and boot ids) are not
written here.

A CPU blend is not hardware composition. This run is a non-milestone timing of a CPU blend on a dumb buffer, not a
display result: nothing was committed or shown, and it never counts toward M1, M2 or M3.

**Clipped frames.** The only connected output is LVDS at 1024x600, and the bench takes the output size from the
connector (no `--output` given). The default sizes are clipped to the output: the `1920x1080` cases cover 1024x600
(614400 pixels, not a 1920x1080 frame) and the `1920x120` cases cover 1024x120 (122880 pixels). Compare per-pixel
figures (ns/px) with other boards, not the frame times of these rows. (observed 2026-12-27, from the `dst=` and
`covered=` fields of the logs)

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `971421476bbc` (tip of `main` this item started from; includes `path=shadow`) | observed 2026-12-27 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `f18212655eb18b907ac274e4815e5c8652998b6a737937bc1da746c507f67ef8`, equal on host and on the board. `precompose-board-conditions.sh` sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f`, equal on both sides | observed 2026-12-27 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp` (Torizon's rootfs is OSTree; nothing installed); the directory was removed at the end | observed 2026-12-27 |
| Board / OS / kernel | Verdin AM62P on Dahlia, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker; `Linux 6.6.138-7.6.1 #1-Torizon SMP PREEMPT Fri May  8 07:27:41 UTC 2026` aarch64; devicetree compatible `toradex,verdin-am62p-wifi-dahlia toradex,verdin-am62p-wifi toradex,verdin-am62p ti,am62p5`; 4 Cortex-A53 cores (CPU part `0xd03`); not rebooted (uptime 1:35 before, 2:12 after) | observed 2026-12-27 |
| Torizon check before | `sh scripts/am62p-torizon-check.sh` at 2026-12-27T11:14:40Z: `OS_ID torizon`, `OSTREE * torizon` (origin refspec `torizon`), `SYSTEMD running`, remoteproc0 (MCU R5F) `state offline`; verdict `TORIZON UP` | observed 2026-12-27 |
| Torizon check after | the same script at 2026-12-27T11:51:24Z: same OSTree deployment, `SYSTEMD running`, remoteproc0 `state offline`, uptime 2:12 (same boot); verdict `TORIZON UP` | observed 2026-12-27 |
| DRM device | `/dev/dri/card0` (`tidss`, devicetree compatible `ti,am62p52-dss`); `card1` is `pvrsrvkm` (GPU), not used. One connector, `LVDS-1`, connected, mode 1024x600; output 1024x600 XR24 taken from the connector, `--output` not passed | observed 2026-12-27 |
| Display client | the `slint-fx-demo` container (process `shader-effects`) holds the DRM master on `card0` (DRM debugfs `clients`, read with sudo, read-only) and kept animating during the runs, using about 79 % of one core (unpinned; `top`). It was not stopped; nothing else was stopped. The bench ran without a DRM master | observed 2026-12-27 |
| Command | `taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc ti,am62p5 > bench-a53-runN.log`, N = 1..6; defaults: sizes 64x64, 256x256, 1920x1080, 1920x120 (the last two clipped, above); kinds opaque, premul100, premul25; all six paths; 100 iterations; 72 `BENCH` lines per log | observed 2026-12-27 |
| Runs | runs 1-5: 11:15:39 to 11:35:18 UTC, about 3 min 56 s each, all exit 0, stderr empty. The first run 6 (start 11:35:18) was killed after about 17 s, when the ssh session that had started the runner closed; it wrote no `BENCH` line, so it is kept only as `raw/aborted-*` and not used. Run 6 was then repeated from 11:47:17 to 11:51:12 UTC, exit 0, stderr empty; the governor stayed `performance` through the gap. Run times in [`raw/`](precompose-bench-verdin-am62p-2026-12-27/raw/) `run-*.meta` | observed 2026-12-27 |
| cpufreq governor | before: `schedutil` on the only policy (policy0 = cpu0-3, so the pin covers all four A53 cores). `PIN performance` for policy0, then `RESTORE schedutil ok` (rc 0). After: `schedutil` | observed 2026-12-27 |
| Clock before | policy0 1400000 kHz (`scaling_max_freq` 1400000, `scaling_min_freq` 200000) | observed 2026-12-27 |
| Clock during | `scaling_cur_freq` of cpu0 every 0.5 s over the six used runs: 2703 samples, every one 1400000 kHz | observed 2026-12-27 |
| Clock after | policy0 1400000 kHz (`schedutil` again) | observed 2026-12-27 |
| Temperature (SoC thermal zones, 3: main0, main1, main2) | before 80.4 to 81.0 °C; during 80.0 to 82.7 °C over all zones and samples (per run within 80.0 to 82.7 °C); after 81.6 to 81.9 °C. The board was already at about 80 °C before the bench, with the display demo running. No throttling seen: the clock stayed at 1400000 kHz in every sample | observed 2026-12-27 |
| Mapping attribute | not measured: no stock interface reads the user mapping's attribute (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)). Tried during run 3, with the bench's mapping held: `smaps` of the process shows two dumb-buffer mappings `rw-s` on `/dev/dri/card0`, 2400 kB each (1024x600x4), `VmFlags: rd wr sh mr mw me ms pf io de dd`; no `dma-coherent` (and no `iommus` or `memory-region`) on the display-subsystem devicetree node; `CONFIG_PTDUMP_DEBUGFS` not set (`CONFIG_GENERIC_PTDUMP=y`), so no `kernel_page_tables`. The `VmFlags` do not name a memory type. A Normal-NC (write-combine) mapping is inferred from the absent `dma-coherent`, not read | observed 2026-12-27 (smaps, devicetree, config), inferred (attribute), not measured |
| Restored | governor back to `schedutil` (RESTORE ok); no bench process left running; the `mktemp` directory removed; display container untouched and still up; no package installed, no module loaded, no reboot, no power cycle, no R5F firmware loaded, no other boot chain, no DRM, boot or udev setting changed | observed 2026-12-27 |
| Raw side files | [`raw/`](precompose-bench-verdin-am62p-2026-12-27/raw/): snapshots before and after, PIN and RESTORE lines, the state file, frequency and temperature samples (epoch, kHz, three zones in millidegrees), start/end/exit per run, stderr per run, and the aborted first run 6 | observed 2026-12-27 |

## Results

Logs: `bench-a53-run1.log` to `bench-a53-run6.log` in
[`precompose-bench-verdin-am62p-2026-12-27/`](precompose-bench-verdin-am62p-2026-12-27/); each has a `-summary.md`
(`python3 -I scripts/precompose-bench-summary.py`, all 6 exit 0, `Verdict: OK, 72 cases parsed from a well-formed v1
log`). Runs table, all paths with min-max and spread:
[`bench-a53-runs.md`](precompose-bench-verdin-am62p-2026-12-27/bench-a53-runs.md)
(`python3 -I scripts/precompose-bench-runs.py` over the six logs, exit 0, `Verdict: OK, 6 runs, 72 cases`).
The runs script prints `n/a` in its ratio columns because each path has its own case name; the ratios below are
computed by hand from its medians (inferred).

In the table each time is the median over the 6 runs of the per-run median of 100 blends; "(spread %)" is
(max - min) / median of the six per-run medians. `shadow-blend`, `shadow-copy` and `shadow` are three lines from the same
iterations, so `shadow` is not exactly the sum of the other two medians. ns/px is the median divided by covered pixels
(for premul25 the copy moves four times the covered pixels). Ratios are `shadow` and `heap` median over `blend+sync`
median (inferred, computed). The `1920x1080` and `1920x120` rows are clipped to 1024x600 and 1024x120 (covered px column).

Table 1: blend, heap and shadow paths on one Cortex-A53 core (cpu0, performance governor, 1400000 kHz), 6 runs, output 1024x600, observed 2026-12-27.

| case | covered px | blend+sync ms (spread %) | heap ms (spread %) | shadow-blend ms | shadow-copy ms | shadow ms (spread %) | shadow ns/px | blend+sync ns/px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 1.521 (4.69) | 0.139 (9.01) | 0.801 (4.87) | 0.025 (16.45) | 0.829 (5.25) | 202.4 | 371.3 | 0.545 | 0.091 |
| 64x64-premul100 | 4096 | 1.568 (1.68) | 0.151 (2.09) | 0.854 (0.89) | 0.026 (7.75) | 0.882 (1.01) | 215.3 | 382.8 | 0.562 | 0.096 |
| 64x64-premul25 | 1024 | 0.918 (0.59) | 0.054 (0.24) | 0.701 (1.60) | 0.026 (7.32) | 0.729 (1.59) | 711.9 | 896.5 | 0.794 | 0.059 |
| 256x256-opaque | 65536 | 24.704 (0.31) | 2.386 (1.50) | 13.134 (0.40) | 0.311 (5.39) | 13.456 (0.44) | 205.3 | 377.0 | 0.545 | 0.097 |
| 256x256-premul100 | 65536 | 25.573 (0.22) | 2.630 (1.48) | 14.017 (0.53) | 0.311 (8.59) | 14.351 (0.67) | 219.0 | 390.2 | 0.561 | 0.103 |
| 256x256-premul25 | 16384 | 14.630 (0.44) | 0.913 (1.33) | 11.655 (1.51) | 0.302 (6.87) | 11.971 (1.57) | 730.7 | 892.9 | 0.818 | 0.062 |
| 1920x1080-opaque | 614400 | 265.747 (0.28) | 20.779 (1.20) | 121.664 (0.31) | 1.665 (10.90) | 123.356 (0.20) | 200.8 | 432.5 | 0.464 | 0.078 |
| 1920x1080-premul100 | 614400 | 274.261 (0.18) | 23.503 (0.73) | 129.713 (0.22) | 1.607 (10.43) | 131.381 (0.16) | 213.8 | 446.4 | 0.479 | 0.086 |
| 1920x1080-premul25 | 153600 | 144.872 (0.33) | 8.561 (0.36) | 108.705 (0.42) | 1.585 (8.56) | 110.361 (0.39) | 718.5 | 943.2 | 0.762 | 0.059 |
| 1920x120-opaque | 122880 | 53.099 (0.48) | 4.147 (1.89) | 24.312 (0.93) | 0.319 (4.44) | 24.631 (0.99) | 200.4 | 432.1 | 0.464 | 0.078 |
| 1920x120-premul100 | 122880 | 54.766 (0.25) | 4.665 (0.72) | 25.907 (0.49) | 0.328 (6.24) | 26.247 (0.48) | 213.6 | 445.7 | 0.479 | 0.085 |
| 1920x120-premul25 | 30720 | 28.949 (0.53) | 1.673 (1.22) | 21.752 (0.41) | 0.316 (6.89) | 22.090 (0.41) | 719.1 | 942.4 | 0.763 | 0.058 |

Verbatim, the `1920x1080` opaque lines of run 2 (clipped: `dst=1024x600`):

```
BENCH case=1920x1080-opaque-blend dst=1024x600 src=1024x600 covered=614400 path=blend ns_min=264469603 ns_median=265872623 ns_max=272400310
BENCH case=1920x1080-opaque-blend+sync dst=1024x600 src=1024x600 covered=614400 path=blend+sync ns_min=264769060 ns_median=265979309 ns_max=267991554
BENCH case=1920x1080-opaque-heap dst=1024x600 src=1024x600 covered=614400 path=heap ns_min=20554163 ns_median=20772322 ns_max=21713414
BENCH case=1920x1080-opaque-shadow-blend dst=1024x600 src=1024x600 covered=614400 path=shadow-blend ns_min=120371389 ns_median=121757939 ns_max=124753976
BENCH case=1920x1080-opaque-shadow-copy dst=1024x600 src=1024x600 covered=614400 path=shadow-copy ns_min=1421671 ns_median=1626415 ns_max=3001276
BENCH case=1920x1080-opaque-shadow dst=1024x600 src=1024x600 covered=614400 path=shadow ns_min=121961060 ns_median=123392400 ns_max=126499095
```

## What this shows

- **Shadow plus copy beats the in-place mapped blend on the A53, in every one of the 12 cases** (6 runs, observed
  2026-12-27; ratios computed, inferred). `shadow` is 0.46 to 0.82 of `blend+sync`: 1024x600 opaque 123.4 ms against
  265.7 ms (0.46); 1024x600 premul25 110.4 against 144.9 ms (0.76); the small cases 0.55 (opaque) to 0.82 (premul25).
  The gain is close to the NanoPC-T6 A55's (0.54 to 0.81, 2026-12-26 page), smaller than the A76's.
- **The copy is small.** `shadow-copy` of the covered rectangle into the mapped buffer is 1.7 ms for the 1024x600 frame,
  about 0.3 ms for 1024x120 and 256x256, 0.025 ms for 64x64; at most 1.4 % of `shadow` for the large opaque cases (it
  moves 4x the covered pixels for premul25, still 1.6 ms). Its spread over runs is the largest of all paths (up to
  16 %), but on values of a few ms or less. (observed)
- **Reading the overlay from the mapped buffer is the remaining cost.** `shadow-blend` (destination in cached heap,
  overlay read from a mapped buffer) is 121.7 ms for 1024x600 opaque against 20.8 ms for `heap` (5.9 times). Per pixel:
  `shadow` about 200 ns/px opaque and 720 ns/px premul25, `heap` 34 ns/px, `blend+sync` 432 ns/px for the large opaque
  cases. (observed numbers; that the overlay's uncached read causes the gap is inferred, the mapping attribute was not
  read.)
- **Steady over runs.** Every `blend+sync`, `shadow-blend` and `shadow` median spreads 1.7 % or less over the six runs,
  except the 64x64 opaque row (4.7 to 5.3 %); `heap` up to 9 % (64x64 opaque), 2.1 % or less elsewhere. The display demo
  kept one core busy during all runs and is a possible source of the remaining noise (inferred; not measured without
  it, since it was not stopped).
- **Whether this beats the mapped blend in a real pipeline is not measured.** The shadow path keeps a heap copy of the
  output and assumes it already holds the base; refreshing the shadow from other content, scanout of the final buffer and
  display are not in these timings. (inferred scope limit)
- **Not measured:** the mapping's cache attribute (above); a full 1920x1080 frame (the output is 1024x600; `--output`
  was not used); runs with the display demo stopped; another governor; hardware performance counters; cases other than
  the default sizes and kinds.

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.
