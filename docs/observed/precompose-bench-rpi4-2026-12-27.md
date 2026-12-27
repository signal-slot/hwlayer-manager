# precompose-bench on the Raspberry Pi 4 (BCM2711, Cortex-A72), observed 2026-12-27

`drm-harness precompose-bench` on the Raspberry Pi 4 Model B (resource `pi4-elegance`) with all six paths (`blend`,
`blend+sync`, `heap`, `shadow-blend`, `shadow-copy`, `shadow`): 6 runs on one Cortex-A72 core (cpu2), pinned to the
`performance` governor. Plan #499, item `bench-rpi4`. Earlier page (one run, `ondemand`, no shadow path, not modified):
[`precompose-bench-rpi4-2026-12-25.md`](precompose-bench-rpi4-2026-12-25.md).

Tags: **observed 2026-12-27** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, machine and boot ids) are not
written here.

A CPU blend is not hardware composition. This run is a timing of a CPU blend on a dumb buffer, not a display result:
nothing was committed or shown, and it never counts toward M1, M2 or M3. It is a non-milestone measurement.

## Output is 1080x1080: clipped-frame note

The connector's only mode is 1080x1080, so every log header says `output=1080x1080` (observed 2026-12-27, all six logs).
The "1920x1080" overlay cases are clipped: they cover **1166400** pixels (opaque, premul100) and **291600** (premul25),
not a 1920x1080 frame (2073600 / 518400). 1920x120 covers 129600 (32400 for premul25). As in Table 9.1b of
[`precomposition-design.md`](../precomposition-design.md), absolute frame times of these cases are not comparable with the
1920x1080 pages; ns per covered pixel is. A full 1920x1080 frame was not measured on this board.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | tip of `main` this item started from (`97142147`, includes `path=shadow`) | observed 2026-12-27 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `f18212655eb18b907ac274e4815e5c8652998b6a737937bc1da746c507f67ef8`, equal on host and on the board | observed 2026-12-27 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp` (with `precompose-board-conditions.sh`); the directory was removed at the end | observed 2026-12-27 |
| Board / kernel | Raspberry Pi 4 Model B, `Linux 6.12.62+rpt-rpi-v8 #1 SMP PREEMPT Debian 1:6.12.62-1+rpt1 (2025-12-18) aarch64`, 64-bit userland; not rebooted | observed 2026-12-27 |
| DRM device | `/dev/dri/card1` (`vc4-drm`); output 1080x1080 XR24 taken from the connector | observed 2026-12-27 |
| Command | `taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,4-model-b > bench-runN.log`, N = 1..6; defaults: sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; all six paths; 100 iterations; 72 `BENCH` lines per log | observed 2026-12-27 |
| Runs | 11:31:12 to 11:52:27 UTC, 6 runs of about 3 min 32 s, all exit 0, stderr empty ([`raw/`](precompose-bench-rpi4-2026-12-27/raw/) `run-*.meta`, `bench-*.err`) | observed 2026-12-27 |
| Display client | none was running that the bench needed, none stopped or started (`pgrep` for weston, labwc, wayfire, Xorg, sway, cage found nothing); the bench needs no DRM master | observed 2026-12-27 |
| cpufreq governor | before: `ondemand` (one policy, policy0 = cpu0-3). The governor file is root-only: plain `PIN` printed `PIN skipped scaling_governor not writable`; the same script run with the board's passwordless `sudo` printed `PIN performance`. After the runs `RESTORE ondemand ok`; the final snapshot reads `ondemand` | observed 2026-12-27 |
| Clock before | policy0 1800000 kHz | observed 2026-12-27 |
| Clock during | `scaling_cur_freq` every 0.5 s: 2523 samples, every one 1800000 kHz (the maximum) | observed 2026-12-27 |
| Clock after | policy0 1200000 kHz (`ondemand` again, idle) | observed 2026-12-27 |
| Temperature (`cpu-thermal`) | before 65.7 °C; during 65.2 to 78.4 °C (median 76.0 °C); after (snapshot 1 s after the last run) 76.9 °C. The board runs hot over the session, close to the SoC's soft-throttle region; no sample shows a clock below 1800000 kHz | observed 2026-12-27 |
| Mapping attribute | **not measured**: no stock interface reads the user mapping's attribute (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)). Tried during a short extra bench process (`--sizes 1920x1080 --paths blend --iterations 20`, not part of the six logs): `smaps` shows the dumb-buffer mappings `rw-s` on `/dev/dri/card1`, 4560 kB, `VmFlags: rd wr sh mr mw me ms pf io de dd` ([`raw/smaps.txt`](precompose-bench-rpi4-2026-12-27/raw/smaps.txt)); no `dma-coherent` property on the devicetree `/soc` children listed or on `/soc` itself; `CONFIG_PTDUMP_DEBUGFS` is not set, so no `kernel_page_tables`. The `VmFlags` name no memory type. A Normal-NC (write-combine) mapping is inferred from the absent `dma-coherent`, not read | observed 2026-12-27 (smaps, devicetree, config), inferred (attribute), not measured |
| Restored | governor back to `ondemand`; no process left running; the `mktemp` directory removed; no package installed, no module loaded, no reboot, no display mode, `config.txt` or display client change | observed 2026-12-27 |
| Raw side files | [`raw/`](precompose-bench-rpi4-2026-12-27/raw/): snapshots before and after, state and `RESTORE` line, frequency and temperature samples, per-run times | observed 2026-12-27 |

## Results

Logs: `bench-run1.log` to `bench-run6.log` in [`precompose-bench-rpi4-2026-12-27/`](precompose-bench-rpi4-2026-12-27/);
each has a `-summary.md` (`python3 -I scripts/precompose-bench-summary.py`, all six exit 0, `Verdict: OK, 72 cases parsed
from a well-formed v1 log; timings only, not a display result.`). Runs table with all paths, min-max and spread:
[`bench-runs.md`](precompose-bench-rpi4-2026-12-27/bench-runs.md) (`python3 -I scripts/precompose-bench-runs.py` over the
six logs, exit 0, `Verdict: OK, 6 runs, 72 cases`). The runs script prints `n/a` in its ratio columns; the ratios below are
computed by hand from its medians (inferred).

Each time is the median over the 6 runs of the per-run median of 100 blends; "(spread %)" is (max - min) / median of the
six per-run medians. `shadow-blend`, `shadow-copy` and `shadow` are three lines from the same iterations. ns/px is the
median divided by covered pixels (premul25 `shadow-copy` moves four times the covered pixels). Ratios are `shadow` and
`heap` median over `blend+sync` median (inferred, computed).

Table 1: blend, heap and shadow paths on one Cortex-A72 core (cpu2, performance governor at 1800000 kHz), output 1080x1080 (the "1920x1080" rows are clipped, covered pixels as stated), 6 runs, observed 2026-12-27.

| case | covered px | blend+sync ms (spread %) | heap ms (spread %) | shadow-blend ms | shadow-copy ms | shadow ms (spread %) | shadow ns/px | blend+sync ns/px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 0.853 (3.06) | 0.074 (0.42) | 0.609 | 0.015 | 0.624 (3.16) | 152.3 | 208.3 | 0.732 | 0.087 |
| 64x64-premul100 | 4096 | 0.889 (3.02) | 0.083 (0.78) | 0.649 | 0.015 | 0.664 (3.21) | 162.1 | 217.0 | 0.747 | 0.093 |
| 64x64-premul25 | 1024 | 0.301 (3.09) | 0.027 (0.83) | 0.238 | 0.015 | 0.254 (3.34) | 248.0 | 293.9 | 0.844 | 0.090 |
| 256x256-opaque | 65536 | 13.589 (3.13) | 1.181 (1.68) | 9.708 | 0.190 | 9.898 (3.33) | 151.0 | 207.4 | 0.728 | 0.087 |
| 256x256-premul100 | 65536 | 14.171 (3.05) | 1.312 (1.19) | 10.347 | 0.191 | 10.538 (3.02) | 160.8 | 216.2 | 0.744 | 0.093 |
| 256x256-premul25 | 16384 | 4.719 (3.21) | 0.412 (0.28) | 3.783 | 0.190 | 3.972 (3.78) | 242.4 | 288.0 | 0.842 | 0.087 |
| 1920x1080-opaque (clipped) | 1166400 | 283.918 (0.04) | 20.625 (0.12) | 173.548 | 4.291 | 178.128 (0.24) | 152.7 | 243.4 | 0.627 | 0.073 |
| 1920x1080-premul100 (clipped) | 1166400 | 294.256 (0.03) | 23.747 (0.10) | 185.075 | 4.316 | 189.517 (0.38) | 162.5 | 252.3 | 0.644 | 0.081 |
| 1920x1080-premul25 (clipped) | 291600 | 94.741 (0.08) | 7.640 (0.17) | 67.465 | 4.755 | 72.283 (0.32) | 247.9 | 324.9 | 0.763 | 0.081 |
| 1920x120-opaque | 129600 | 26.155 (3.16) | 2.295 (0.16) | 19.211 | 0.699 | 19.884 (3.53) | 153.4 | 201.8 | 0.760 | 0.088 |
| 1920x120-premul100 | 129600 | 27.327 (0.07) | 2.600 (0.44) | 20.483 | 0.687 | 21.183 (0.63) | 163.4 | 210.9 | 0.775 | 0.095 |
| 1920x120-premul25 | 32400 | 9.195 (0.06) | 0.818 (0.63) | 7.478 | 0.638 | 8.121 (1.78) | 250.6 | 283.8 | 0.883 | 0.089 |

Verbatim, the clipped 1920x1080 opaque lines of run 2:

```
BENCH case=1920x1080-opaque-blend dst=1080x1080 src=1080x1080 covered=1166400 path=blend ns_min=283154207 ns_median=283897546 ns_max=294503769
BENCH case=1920x1080-opaque-blend+sync dst=1080x1080 src=1080x1080 covered=1166400 path=blend+sync ns_min=283240752 ns_median=283900561 ns_max=291509662
BENCH case=1920x1080-opaque-heap dst=1080x1080 src=1080x1080 covered=1166400 path=heap ns_min=20593416 ns_median=20620046 ns_max=20819063
BENCH case=1920x1080-opaque-shadow-blend dst=1080x1080 src=1080x1080 covered=1166400 path=shadow-blend ns_min=173023321 ns_median=173530873 ns_max=184792090
BENCH case=1920x1080-opaque-shadow-copy dst=1080x1080 src=1080x1080 covered=1166400 path=shadow-copy ns_min=3771053 ns_median=4278808 ns_max=6610136
BENCH case=1920x1080-opaque-shadow dst=1080x1080 src=1080x1080 covered=1166400 path=shadow ns_min=177099168 ns_median=178079752 ns_max=190325533
```

## What this shows

- **Shadow plus copy beats the in-place mapped blend in all 12 cases** (6 runs, observed 2026-12-27; ratios computed,
  inferred): `shadow` is 0.63 to 0.88 of `blend+sync` (clipped 1920x1080 opaque 178.1 ms against 283.9 ms, 0.63; 1920x120
  premul25 0.88). The gain is smaller than on the NanoPC-T6's A76 (0.27 to 0.44) because the A72's mapped-read penalty
  is smaller relative to its blend cost (inferred, separate sessions).
- **The copy is small but not negligible.** `shadow-copy` is 4.3 ms for the clipped 1,166,400-pixel frame (2.4 % of
  `shadow`), 0.7 ms for 1920x120, 0.19 ms for 256x256, 0.015 ms for 64x64. (observed)
- **Reading the overlay from the mapped buffer is the remaining cost.** `shadow-blend` is 173.5 ms for the clipped
  1920x1080 opaque against 20.6 ms for `heap` (8.4 times). That the uncached read of the overlay causes the gap is
  inferred; the attribute was not read.
- **Heap and blend agree with 2026-12-25:** clipped 1920x1080 opaque `blend+sync` 283.9 ms against 274.7 ms and `heap`
  20.6 ms against 20.6 ms there (earlier run `ondemand`, which also sat at 1800000 kHz). The `blend` of this session is
  3 % slower; the board was 11 °C hotter at the end, cause of the difference not measured. (observed numbers)
- **Run to run:** large cases are steady (spread 0.03 to 0.4 %); several small and middle cases spread about 3 % because
  of one run (not investigated). `shadow-copy` of the clipped frame spreads 9.7 %. (observed)
- **Not measured:** the mapping's cache attribute; hardware performance counters; a full 1920x1080 frame; cases other
  than the default sizes and kinds; other cores or `ondemand` for the shadow path; any effect of the 76-78 °C range on
  timings beyond the observation that the clock stayed at 1800000 kHz.

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.
