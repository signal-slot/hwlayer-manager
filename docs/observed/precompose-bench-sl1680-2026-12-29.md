# precompose-bench on the Toradex Luna SL1680 (4x Cortex-A73): shadow paths, observed 2026-12-29

`drm-harness precompose-bench --paths shadow,shadow-heapsrc,shadow-refresh,blend+sync,heap` on the Luna SL1680 (resource
`luna`): 6 runs on one Cortex-A73 core (cpu3) at the governor the board was found with, `schedutil`. This adds the two
opt-in paths `shadow-heapsrc` and `shadow-refresh` to the board; the default paths were measured on
[2026-12-27](precompose-bench-sl1680-2026-12-27.md) (same board, same core). `performance` could not be pinned (the
governor file is root-owned and not writable by the session user), so it is **not measured**. Plan #502, item
`bench-sl1680-shadow`.

Tags: **observed 2026-12-29** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, user names) are not written here.

A CPU blend is not hardware composition. This run is a timing of a CPU blend on a dumb buffer, not a display result:
nothing was committed or shown, and it never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | tip of `main` at `66fb3edf` (tools/drm-harness unchanged by this item) | observed 2026-12-29 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `444b1d869418557a5d84affed62a3ff8cfc1c34d7898fe9a2dd4cb251da6126a`, equal on host and on the board | observed 2026-12-29 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp` with `precompose-board-conditions.sh` (made executable); the directory was removed at the end (checked: no `/tmp/pcb.*` left, no `drm-harness` or sampler process running) | observed 2026-12-29 |
| Board / kernel | Toradex Luna SL1680, Common Torizon OS, `Linux 6.12.11`; up 4 days at the start, not rebooted | observed 2026-12-29 |
| DRM device | `/dev/dri/card0`; output 1920x1080 XR24; the bench needs no DRM master, no display client was stopped | observed 2026-12-29 |
| Command | `taskset -c 3 ./drm-harness precompose-bench --device /dev/dri/card0 --soc syna,dolphin-evk --paths shadow,shadow-heapsrc,shadow-refresh,blend+sync,heap > bench-runN.log`, N = 1..6; sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; 100 iterations; 108 `BENCH` lines per log | observed 2026-12-29 |
| Runs | session A: runs 1-4, 05:24:54-05:45:32 UTC; session B: runs 5-6, 05:54:20-06:04:39 UTC. All exit 0, stderr empty. Two attempts did not complete and left no results: a background start at 05:01 UTC died when its ssh session ended, and run 5 of session A (started 05:45:32) died when the ssh connection was closed by the remote side about 21 min into the session; their start stamps are in `raw/`, the empty partial files were deleted. Run 5 was repeated in session B, so the 6 runs are not contiguous (a 9 min gap between run 4 and run 5) | observed 2026-12-29 |
| cpufreq governor | before: `schedutil` on policy0 (cpu0-3, the only policy; available: `userspace performance schedutil`). `scaling_governor` is `-rw-r--r-- root root`, the session user is not root and sudo needs a password that is not known here, so it was **not pinned**: `PIN skipped scaling_governor not writable` (session A and session B). After the runs: `RESTORE schedutil ok`; governor read again `schedutil` (as found). The runs are at `schedutil`; the `performance` set is **not measured** | observed 2026-12-29 |
| Clock before / during / after | before and after 2100000 kHz (policy0, also its `scaling_max_freq`; min 800000); during: `scaling_cur_freq` every 0.5 s, 3941 samples over both sessions, every one 2100000 kHz. The core was at its maximum clock in every sample | observed 2026-12-29 |
| Temperature (one thermal zone, `bsm_thermal`) | before 39.0 °C; after 41.0 °C; during the runs 39.0 to 41.0 °C over all samples | observed 2026-12-29 |
| Mapping attribute | not measured: no stock interface reads the user mapping's attribute (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)) | not measured |
| Restored | governor `schedutil` (it was never changed); no process left running; the `mktemp` directory removed; no package installed, no module loaded, no reboot, no DRM, boot or udev setting changed | observed 2026-12-29 |
| Raw side files | [`raw/`](precompose-bench-sl1680-2026-12-29/raw/): snapshots before, mid (between the sessions) and after, PIN and RESTORE lines, state files, frequency and temperature samples per session, start/end/exit per run, stderr per run, the aborted-attempt stamps | observed 2026-12-29 |

PIN / RESTORE lines (`raw/pin.txt`, `raw/pinB.txt`, `raw/restore.txt`): `PIN skipped scaling_governor not writable`
(both sessions), `RESTORE schedutil ok`.

Observed file mode of the governor file, read after the runs: `-rw-r--r-- 1 root root 4096 ... scaling_governor`; the session
user (`uid` non-zero, in groups including `video` and `docker`) has read access only. Nothing was done to change that.

## Results

Logs: `bench-run1.log` to `bench-run6.log` in [`precompose-bench-sl1680-2026-12-29/`](precompose-bench-sl1680-2026-12-29/);
each has a `-summary.txt` (`python3 -I scripts/precompose-bench-summary.py`, all 6 exit 0,
`Verdict: OK, 108 cases parsed from a well-formed v1 log; timings only, not a display result.`). Runs table, all nine
paths with min-max and spread: [`bench-runs.txt`](precompose-bench-sl1680-2026-12-29/bench-runs.txt)
(`python3 -I scripts/precompose-bench-runs.py` over the six logs, exit 0, `Verdict: OK, 6 runs, 108 cases`). The runs script
prints `n/a` in its ratio columns because each path has its own case name; the ratios below are computed by hand from its
medians (inferred).

Each time is the median over the 6 runs of the per-run median of 100 iterations; "(spread %)" is (max - min) / median of the
six per-run medians. `shadow-refresh` refreshes the whole frame (covered px of the case's frame, not of the overlay), so its
ns/px uses the frame pixel count in brackets. ns/px for `shadow-heapsrc` is over the covered pixels.

Table 1: blend, heap, shadow, shadow-heapsrc and shadow-refresh paths on one Cortex-A73 core, 6 runs, observed 2026-12-29
(cpu3, `schedutil` governor, 2100000 kHz throughout). Ratios are computed from the medians (inferred).

| case | covered px | blend+sync ms | heap ms | shadow ms | shadow-heapsrc ms (spread %) | shadow-refresh ms (spread %) | shadow-heapsrc ns/px | shadow-refresh ns/px (frame px) | heapsrc : shadow | heapsrc : blend+sync | refresh : shadow |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1920x1080-opaque | 2073600 | 563.564 | 44.053 | 285.138 | 45.692 (0.38) | 18.078 (2.47) | 22.0 | 8.7 (2073600) | 0.160 | 0.081 | 0.063 |
| 1920x1080-premul100 | 2073600 | 595.331 | 48.802 | 312.124 | 50.004 (0.32) | 18.271 (2.08) | 24.1 | 8.8 (2073600) | 0.160 | 0.084 | 0.059 |
| 1920x1080-premul25 | 518400 | 338.737 | 15.341 | 269.345 | 16.782 (0.74) | 18.189 (1.71) | 32.4 | 8.8 (2073600) | 0.062 | 0.050 | 0.068 |
| 1920x120-opaque | 230400 | 50.121 | 4.909 | 31.605 | 5.133 (1.36) | 1.744 (8.03) | 22.3 | 7.6 (230400) | 0.162 | 0.102 | 0.055 |
| 1920x120-premul100 | 230400 | 52.922 | 5.543 | 34.606 | 5.751 (2.02) | 1.744 (11.83) | 25.0 | 7.6 (230400) | 0.166 | 0.109 | 0.050 |
| 1920x120-premul25 | 57600 | 34.299 | 1.668 | 29.852 | 1.878 (1.89) | 1.745 (4.96) | 32.6 | 7.6 (230400) | 0.063 | 0.055 | 0.058 |
| 256x256-opaque | 65536 | 14.674 | 1.390 | 8.973 | 1.439 (0.52) | 0.442 (0.22) | 22.0 | 6.7 (65536) | 0.160 | 0.098 | 0.049 |
| 256x256-premul100 | 65536 | 15.506 | 1.526 | 9.824 | 1.575 (0.25) | 0.442 (0.41) | 24.0 | 6.7 (65536) | 0.160 | 0.102 | 0.045 |
| 256x256-premul25 | 16384 | 9.875 | 0.476 | 8.517 | 0.541 (1.53) | 0.442 (0.25) | 33.0 | 6.7 (65536) | 0.064 | 0.055 | 0.052 |
| 64x64-opaque | 4096 | 0.925 | 0.089 | 0.561 | 0.093 (0.04) | 0.030 (0.44) | 22.7 | 7.3 (4096) | 0.166 | 0.101 | 0.053 |
| 64x64-premul100 | 4096 | 0.976 | 0.098 | 0.615 | 0.102 (0.04) | 0.030 (0.82) | 24.9 | 7.3 (4096) | 0.166 | 0.105 | 0.049 |
| 64x64-premul25 | 1024 | 0.622 | 0.032 | 0.533 | 0.036 (0.34) | 0.030 (0.43) | 35.2 | 7.3 (4096) | 0.068 | 0.058 | 0.056 |

Verbatim, the 1920x1080 opaque lines of run 2 (the five measured paths):

```
BENCH case=1920x1080-opaque-shadow dst=1920x1080 src=1920x1080 covered=2073600 path=shadow ns_min=284021417 ns_median=285076450 ns_max=287670668
BENCH case=1920x1080-opaque-shadow-heapsrc dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-heapsrc ns_min=45611201 ns_median=45669175 ns_max=48254150
BENCH case=1920x1080-opaque-shadow-refresh dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-refresh ns_min=16328514 ns_median=17998879 ns_max=20373680
BENCH case=1920x1080-opaque-blend+sync dst=1920x1080 src=1920x1080 covered=2073600 path=blend+sync ns_min=563401954 ns_median=563541822 ns_max=566139530
BENCH case=1920x1080-opaque-heap dst=1920x1080 src=1920x1080 covered=2073600 path=heap ns_min=44009882 ns_median=44051282 ns_max=44192372
```

## Against the 2026-12-27 figures (same board, same core, 6 runs each)

The paths measured on both days agree within noise, so the board's condition was the same (ratios inferred, computed from
the medians of the two pages): 1920x1080 opaque `blend+sync` 563.564 ms against 563.556 ms (+0.00 %), `shadow` 285.138
against 285.105 ms (+0.01 %), `heap` 44.053 against 44.002 ms (+0.12 %); 1920x1080 premul25 `shadow` 269.345 against
268.909 ms (+0.16 %). The clock was 2100000 kHz in every sample on both days.

## What this shows

- **A heap-resident overlay makes the shadow blend cheap.** `shadow-heapsrc` (overlay copied into cached heap memory
  before the blend; the destination is the heap shadow) is 45.7 ms for 1920x1080 opaque against 285.1 ms for `shadow`: 0.16
  of it (0.06 to 0.17 over all 12 cases), and 0.08 of `blend+sync` (0.05 to 0.11). It sits 1.04 times above `heap`
  (45.692 against 44.053 ms): the extra is the copy into the mapped buffer (`shadow-heapsrc-copy` 1.7 ms). (observed
  timings, ratios inferred)
- **Where the shadow cost sits.** Since only the overlay's source memory differs between `shadow` and `shadow-heapsrc`,
  the 6.2-fold gap is the cost of reading the overlay from the mapped buffer. That this is the uncached read is inferred:
  the mapping attribute was not read.
- **`shadow-refresh` is cheap and flat.** Refreshing the shadow from the mapped buffer is 18.1 ms for the full 1920x1080
  frame (8.7 ns/px), 1.74 ms for 1920x120, 0.44 ms for 256x256, 0.030 ms for 64x64: 0.05 to 0.07 of `shadow`. It is about
  0.4 of the heap blend of the same frame (18.1 against 44.1 ms for opaque). It does not depend on the overlay kind
  (the three kinds of a size agree to 2 %). A frame refresh plus a full-frame heapsrc blend (18.1 + 45.7 ms) is about 64 ms;
  that one frame is not a path of the harness and this sum is inferred, not measured.
- **Run to run the numbers are steady** (observed): spreads of the per-run medians of 0.01 to 2.5 % for the blend, heap,
  shadow, shadow-heapsrc and shadow-refresh rows at 256x256 and above, except `shadow-refresh` of 1920x120 (5 to 12 %, 1.7 ms) and the
  copy rows (up to 16 %, times of 0.004 to 0.2 ms). The two sessions, 9 min apart, agree.
- **`performance` is not measured.** The governor could not be pinned; at `schedutil` the clock was at its 2100000 kHz maximum
  in all 3941 samples, so a `performance` run would not be expected to differ in clock (inferred), but that is not measured.
- **Not measured:** the mapping's cache attribute; hardware performance counters; the `performance` governor; other sizes and
  kinds; the other three A73 cores; a pipeline that refreshes and blends in one frame; scanout and display of the result.

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.
