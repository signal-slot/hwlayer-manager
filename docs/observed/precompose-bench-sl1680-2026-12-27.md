# precompose-bench on the Toradex Luna SL1680 (4x Cortex-A73), observed 2026-12-27

`drm-harness precompose-bench` on the Luna SL1680 (resource `luna`) with all six default paths (`blend`, `blend+sync`,
`heap`, `shadow-blend`, `shadow-copy`, `shadow`): 6 runs on one Cortex-A73 core (cpu3). The cpufreq governor could not be
pinned (see Session), so the board ran with the governor it was found with, `schedutil`. Plan #500, item `bench-sl1680`.
The board's fill/multi page is [`sl1680-precompose-fill-multi-2026-12-27.md`](sl1680-precompose-fill-multi-2026-12-27.md);
it had no bench page, so its shadow result was not measured until now.

Tags: **observed 2026-12-27** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, user names) are not written here.

A CPU blend is not hardware composition. This run is a timing of a CPU blend on a dumb buffer, not a display result:
nothing was committed or shown, and it never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | tip of `main` at `427ee0c3ccca` (this item started from it; includes `path=shadow`) | observed 2026-12-27 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, 2559280 bytes; sha256 `f18212655eb18b907ac274e4815e5c8652998b6a737937bc1da746c507f67ef8`, equal on host and on the board (it differs from the `b858c2ca...` binary of the fill/multi page because the tip moved) | observed 2026-12-27 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp` with `precompose-board-conditions.sh`; the directory was removed at the end (checked: no `/tmp/pcb.*` left) | observed 2026-12-27 |
| Board / kernel | Toradex Luna SL1680, Common Torizon OS, `Linux 6.12.11`; devicetree compatible `syna,dolphin-evk` then `syna,dolphin`; up 2 days 15 h, not rebooted | observed 2026-12-27 |
| DRM device | `/dev/dri/card0` (`synaptics`); output 1920x1080 XR24. The board user is in the `video` group, no sudo needed for DRM | observed 2026-12-27 |
| Command | `taskset -c 3 ./drm-harness precompose-bench --device /dev/dri/card0 --soc syna,dolphin-evk > bench-runN.log`, N = 1..6; defaults: sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; six paths; 100 iterations; 72 `BENCH` lines per log | observed 2026-12-27 |
| Runs | run 1 18:09:05-18:16:34 UTC, run 2 18:16:34-18:24:04, run 3 19:29:50-19:37:20, run 4 19:37:20-19:44:49, run 5 19:44:49-19:52:19, run 6 19:52:19-19:59:49; all exit 0, stderr empty. Two attempts at run 3 (started 18:24 and 18:48) were killed when the ssh session that started them ended, before any output was written; their partial files were deleted and only the `interrupted*.meta` start stamps are kept. Run 3 was then repeated in an open ssh session, so the 6 runs are not contiguous: a gap of 1 h 5 min between run 2 and run 3 | observed 2026-12-27 |
| Display client | none stopped, no container touched; the bench needs no DRM master | observed 2026-12-27 |
| cpufreq governor | before: `schedutil` on policy0 (cpu0-3, the only policy; available: userspace performance schedutil). `scaling_governor` is `-rw-r--r-- root` and sudo needs a password that is not known here, so it was **not pinned**: `PIN skipped scaling_governor not writable`. After the runs: `RESTORE schedutil ok`; governor read again `schedutil`. The runs are therefore at `schedutil`, not `performance` | observed 2026-12-27 |
| Clock before / during / after | before 2100000 kHz (policy0, also its `scaling_max_freq`; min 800000); during: `scaling_cur_freq` every 0.5 s, 5322 samples over the six runs, every one 2100000 kHz; after 2100000 kHz. So the core was at its maximum clock in every sample even without the pin | observed 2026-12-27 |
| Temperature (one thermal zone, `bsm_thermal`) | before 37.0 °C; after 36.0 °C; during the runs 36.0 to 40.0 °C over all samples | observed 2026-12-27 |
| Mapping attribute | not measured: no stock interface reads the user mapping's attribute (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)). `smaps` VmFlags and the devicetree `dma-coherent` property were not read in this session (not measured) | not measured |
| Restored | governor `schedutil` (it was never changed); no process left running; the `mktemp` directory removed; no package installed, no module loaded, no reboot, no DRM, boot or udev setting changed | observed 2026-12-27 |
| Raw side files | [`raw/`](precompose-bench-sl1680-2026-12-27/raw/): snapshots before and after, PIN and RESTORE lines, state file, frequency and temperature samples, start/end/exit per run, stderr per run | observed 2026-12-27 |

PIN / RESTORE lines (`raw/pin.txt`, `raw/restore.txt`): `PIN skipped scaling_governor not writable`, `RESTORE schedutil ok`.

## Results

Logs: `bench-run1.log` to `bench-run6.log` in [`precompose-bench-sl1680-2026-12-27/`](precompose-bench-sl1680-2026-12-27/);
each has a `-summary.md` (`python3 -I scripts/precompose-bench-summary.py`, all 6 exit 0,
`Verdict: OK, 72 cases parsed from a well-formed v1 log`). Runs table, all paths with min-max and spread:
[`bench-runs.md`](precompose-bench-sl1680-2026-12-27/bench-runs.md) (`python3 -I scripts/precompose-bench-runs.py` over the six
logs, exit 0, `Verdict: OK, 6 runs, 72 cases`). The runs script prints `n/a` in its ratio columns because each path has its own
case name; the ratios below are computed by hand from its medians (inferred).

Each time is the median over the 6 runs of the per-run median of 100 blends; "(spread %)" is (max - min) / median of the six
per-run medians. `shadow` is not exactly the sum of `shadow-blend` and `shadow-copy` (three lines from the same iterations).
ns/px is the median divided by covered pixels (premul25 copies four times the covered pixels).

Table 1: blend, heap and shadow paths on one Cortex-A73 core, 6 runs, observed 2026-12-27 (cpu3, `schedutil` governor, 2100000 kHz throughout).
Ratios are `shadow` and `heap` median over `blend+sync` median (inferred, computed).

| case | covered px | blend+sync ms (spread %) | heap ms (spread %) | shadow-blend ms | shadow-copy ms | shadow ms (spread %) | shadow ns/px | blend+sync ns/px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|---|
| 1920x1080-opaque | 2073600 | 563.556 (0.07) | 44.002 (0.08) | 283.347 | 1.742 | 285.105 (0.28) | 137.5 | 271.8 | 0.506 | 0.078 |
| 1920x1080-premul100 | 2073600 | 591.835 (0.08) | 46.843 (0.37) | 308.921 | 1.750 | 310.668 (0.04) | 149.8 | 285.4 | 0.525 | 0.079 |
| 1920x1080-premul25 | 518400 | 337.808 (0.06) | 14.802 (1.45) | 267.161 | 1.747 | 268.909 (0.27) | 518.7 | 651.6 | 0.796 | 0.044 |
| 1920x120-opaque | 230400 | 50.111 (0.07) | 4.865 (0.33) | 31.388 | 0.222 | 31.607 (0.16) | 137.2 | 217.5 | 0.631 | 0.097 |
| 1920x120-premul100 | 230400 | 52.582 (0.07) | 5.309 (1.38) | 34.221 | 0.220 | 34.442 (0.11) | 149.5 | 228.2 | 0.655 | 0.101 |
| 1920x120-premul25 | 57600 | 34.215 (0.09) | 1.611 (0.91) | 29.630 | 0.179 | 29.808 (0.11) | 517.5 | 594.0 | 0.871 | 0.047 |
| 256x256-opaque | 65536 | 14.673 (0.05) | 1.392 (0.48) | 8.917 | 0.073 | 8.987 (0.46) | 137.1 | 223.9 | 0.612 | 0.095 |
| 256x256-premul100 | 65536 | 15.504 (0.05) | 1.592 (0.93) | 9.801 | 0.073 | 9.871 (0.32) | 150.6 | 236.6 | 0.637 | 0.103 |
| 256x256-premul25 | 16384 | 9.871 (0.08) | 0.488 (0.09) | 8.446 | 0.083 | 8.530 (0.30) | 520.6 | 602.5 | 0.864 | 0.049 |
| 64x64-opaque | 4096 | 0.925 (0.23) | 0.088 (0.07) | 0.558 | 0.004 | 0.562 (0.14) | 137.1 | 225.8 | 0.608 | 0.095 |
| 64x64-premul100 | 4096 | 0.973 (0.36) | 0.101 (0.07) | 0.614 | 0.004 | 0.618 (0.11) | 150.9 | 237.6 | 0.635 | 0.104 |
| 64x64-premul25 | 1024 | 0.622 (0.16) | 0.032 (0.07) | 0.530 | 0.004 | 0.534 (0.10) | 521.0 | 607.4 | 0.859 | 0.051 |

Verbatim, the 1920x1080 opaque lines of run 2:

```
BENCH case=1920x1080-opaque-blend dst=1920x1080 src=1920x1080 covered=2073600 path=blend ns_min=563310700 ns_median=563446263 ns_max=566099662
BENCH case=1920x1080-opaque-blend+sync dst=1920x1080 src=1920x1080 covered=2073600 path=blend+sync ns_min=563304592 ns_median=563462137 ns_max=566084752
BENCH case=1920x1080-opaque-heap dst=1920x1080 src=1920x1080 covered=2073600 path=heap ns_min=43954023 ns_median=43982783 ns_max=44209036
BENCH case=1920x1080-opaque-shadow-blend dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-blend ns_min=282343431 ns_median=283275528 ns_max=285263532
BENCH case=1920x1080-opaque-shadow-copy dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-copy ns_min=1647888 ns_median=1718909 ns_max=4242270
BENCH case=1920x1080-opaque-shadow dst=1920x1080 src=1920x1080 covered=2073600 path=shadow ns_min=284068576 ns_median=285001391 ns_max=287081138
```

## What this shows

- **Shadow plus copy beats the in-place mapped blend in every one of the 12 cases** (6 runs, observed 2026-12-27; ratios
  computed, inferred): `shadow` is 0.51 to 0.87 of `blend+sync` (1920x1080 opaque 285.1 ms against 563.6 ms, 0.51;
  premul25 full screen 268.9 against 337.8 ms, 0.80; premul25 is the smallest gain, 0.80 to 0.87).
- **The copy is small.** `shadow-copy` of the covered rectangle into the mapped buffer is 1.7 ms for the full 1920x1080 frame,
  0.2 ms for 1920x120, 0.07 ms for 256x256, 0.004 ms for 64x64; about 0.6 % of `shadow` for the large cases. The `shadow`
  cost is the blend into the shadow. (observed)
- **Reading the overlay from the mapped buffer is the remaining cost.** `shadow-blend` (destination in cached heap, overlay read
  from a mapped buffer) is 283.3 ms for 1920x1080 opaque against 44.0 ms for `heap` (6.4 times). `heap` is the floor if both
  inputs were in cached memory: `heap : blend+sync` is 0.04 to 0.10. That the overlay's uncached read causes the gap is
  inferred; the mapping attribute was not read.
- **Run to run the numbers are steady.** Spreads of the per-run medians are 0.04 to 1.5 % for every blend, heap and shadow row;
  only `shadow-copy` of the small and middle cases spreads more (3 to 46 %, times of 0.004 to 0.09 ms). The two halves of the
  session, 1 h 5 min apart, agree. The clock sat at 2100000 kHz in all 5322 samples, so the unpinned `schedutil` governor did
  not visibly lower it; with the pin not possible, a `performance` run was not measured. (observed)
- **Whether this beats the mapped blend in a real pipeline is not measured.** The shadow path keeps a heap copy of the output
  and assumes it already holds the base; refreshing the shadow from other content, scanout of the final buffer and display
  are not in these timings. (inferred scope limit)
- **Not measured:** the mapping's cache attribute (above); hardware performance counters; cases other than the default sizes and
  kinds; a `performance`-pinned run; the other three A73 cores; the NPU or GPU.

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.
