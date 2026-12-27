# precompose-bench on the Armadillo-X2 with the shadow-heapsrc and shadow-refresh paths, shadow under ondemand and performance, observed 2026-12-27

`drm-harness precompose-bench --soc fsl,imx8mp` on the Armadillo-X2 (i.MX8M Plus, 4x Cortex-A53, LCDIFv3): 5 runs of the
opt-in paths `shadow-heapsrc` (lines `shadow-heapsrc-blend`, `shadow-heapsrc-copy`, `shadow-heapsrc`) and
`shadow-refresh`, with `shadow`, `blend+sync` and `heap` as the base, under the `performance` governor; and 5 runs of
`shadow,blend+sync,heap` under the board's original governor `ondemand`. Plan #500, item `bench-x2-new`. Earlier pages,
not modified: [`precompose-bench-armadillo-x2-2026-12-26.md`](precompose-bench-armadillo-x2-2026-12-26.md) (shadow, unpinned)
and [`precompose-bench-armadillo-x2-2026-12-25.md`](precompose-bench-armadillo-x2-2026-12-25.md). Modelled on
[`precompose-bench-nanopc-t6-2026-12-26.md`](precompose-bench-nanopc-t6-2026-12-26.md).

Tags: **observed 2026-12-27** (seen in this session; board `date -u`), **read from source**, **inferred**, **not measured**.
Board identifiers (host name, addresses, serial numbers, UART path) are not written here.

A CPU blend is not hardware composition. This run is a timing of a CPU blend on a dumb buffer, not a display result:
nothing was committed or shown, and it never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `7a60bc633210` (tip of `main` this item started from; includes the opt-in paths `shadow-heapsrc` and `shadow-refresh`) | observed 2026-12-27 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `444b1d869418557a5d84affed62a3ff8cfc1c34d7898fe9a2dd4cb251da6126a`, equal on host and on the board ([`binaries.sha256`](precompose-bench-armadillo-x2-2026-12-27/binaries.sha256), [`board.sha256`](precompose-bench-armadillo-x2-2026-12-27/board.sha256)) | observed 2026-12-27 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp` (with `precompose-board-conditions.sh`); the directory was removed at the end | observed 2026-12-27 |
| Board / kernel | Armadillo-X2, `Linux 6.12.105-0-at`; devicetree compatible `atmark,yakushima-es1 fsl,imx8mp`; 4 CPUs, one cpufreq policy (policy0 = cpu0-3), scaling 1200000-1600000 kHz, governors `ondemand powersave performance schedutil`; not rebooted | observed 2026-12-27 |
| DRM device | `/dev/dri/card1` (`imx-drm`, display-subsystem); `card0` is the GPU (`galcore`), not used. Output 1920x1080 XR24 taken from the connector | observed 2026-12-27 |
| Commands | **performance set:** `./drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mp --paths blend+sync,heap,shadow,shadow-heapsrc,shadow-refresh > perf-runN.log` (108 `BENCH` lines per log), N = 1..5. **ondemand set:** the same with `--paths shadow,blend+sync,heap` > `ondemand-runN.log` (60 `BENCH` lines per log). Defaults: sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; 100 iterations. Plain `blend` was left out of both sets to shorten them | observed 2026-12-27 |
| CPU pinning | **none**: the board has no `taskset` (not found on the board, not installed), as on 2026-12-26. The bench ran unpinned on the 4 cores; the sampler watched policy0, which covers all four. The task asked for one pinned core: not done, not measured | observed 2026-12-27 |
| Runs | ondemand set: 19:04:55 to 19:26:58 UTC, 5 runs of about 4.4 min; performance set: 19:26:58 to 19:52:48 UTC, 5 runs of about 5.2 min; all 10 exit 0, all stderr empty ([`runs-ondemand.txt`](precompose-bench-armadillo-x2-2026-12-27/runs-ondemand.txt), [`runs-perf.txt`](precompose-bench-armadillo-x2-2026-12-27/runs-perf.txt)). The ondemand set ran first | observed 2026-12-27 |
| Display client | none stopped, nothing else stopped; the bench needs no DRM master | observed 2026-12-27 |
| Mapping attribute | not measured: no stock interface reads the user mapping's attribute (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)); not read on this board in this session. Uncached or write-combine is not claimed from this page | not measured |
| Raw side files | [`precompose-bench-armadillo-x2-2026-12-27/`](precompose-bench-armadillo-x2-2026-12-27/): snapshots, PIN and RESTORE lines, state file, frequency and temperature samples, run times | observed 2026-12-27 |

### Governor, clock and temperature

Policy0 `scaling_governor` / `scaling_cur_freq` (kHz) and the two thermal zones `soc-thermal` / `cpu-thermal` (°C), from
`precompose-board-conditions.sh snapshot` ([`snap-*.txt`](precompose-bench-armadillo-x2-2026-12-27/)) and a sample every
0.5 s during each set (`sample-ondemand.txt` 2608 samples, `sample-perf.txt` 3054 samples).

| Moment (UTC) | governor | clock kHz | soc / cpu °C | Tag |
| --- | --- | --- | --- | --- |
| Before the ondemand set (19:04:55; `snap-before.txt` and `snap-ondemand-start.txt`) | ondemand | 1600000 (first snapshot), 1200000 (second, a moment later) | 48 / 50 | observed 2026-12-27 |
| PIN line, ondemand set | `PIN none (original governor ondemand kept)`: the original governor was left in place, nothing written | | | observed 2026-12-27 |
| During the ondemand set | ondemand | 1600000 in 2607 of 2608 samples, 1200000 in 1 | soc 48-51, cpu 50-53 | observed 2026-12-27 |
| After the ondemand set (19:26:58) | ondemand (`RESTORE none`) | 1200000 | 50 / 52 | observed 2026-12-27 |
| Before the performance set (`snap-perf-start.txt`) | ondemand | 1600000 | 50 / 52 | observed 2026-12-27 |
| PIN line, performance set | `PIN performance` (policy0, read back by the script) | | | observed 2026-12-27 |
| During the performance set | performance | 1600000 in all 3054 samples | soc 49-51, cpu 51-53 | observed 2026-12-27 |
| End of the performance set (before restore, `snap-perf-end.txt`) | performance | 1600000 | 50 / 52 | observed 2026-12-27 |
| RESTORE line | `RESTORE ondemand ok` | | | observed 2026-12-27 |
| After everything (19:52:48; `snap-after.txt`) | **ondemand** (the original value) | 1200000 (`snap-perf-restored.txt`: 1600000) | 50 / 52 | observed 2026-12-27 |

Quoted from `snap-after.txt`: `policy0.scaling_governor=ondemand`, `policy0.scaling_cur_freq=1200000`,
`policy0.scaling_min_freq=1200000`, `policy0.scaling_max_freq=1600000`, `thermal_zone0.temp=50000`,
`thermal_zone1.temp=52000`. Temperature range over the session 48 to 53 °C. The clock was at its 1600000 kHz maximum
during both sets, so the two governors did not differ in the clock the bench saw (`ondemand` ramped up at once under the
load and stayed there). (observed)

## Results

Logs: `perf-run1.log` to `perf-run5.log` and `ondemand-run1.log` to `ondemand-run5.log` in
[`precompose-bench-armadillo-x2-2026-12-27/`](precompose-bench-armadillo-x2-2026-12-27/); each has a `-summary.md`
(`python3 -I scripts/precompose-bench-summary.py`, all 10 exit 0: `Verdict: OK, 108 cases parsed from a well-formed v1
log` for the five performance logs, `Verdict: OK, 60 cases parsed from a well-formed v1 log` for the five ondemand logs).
Runs tables with min-max and spread: [`runs-perf.md`](precompose-bench-armadillo-x2-2026-12-27/runs-perf.md) (`Verdict: OK,
5 runs, 108 cases`) and [`runs-ondemand.md`](precompose-bench-armadillo-x2-2026-12-27/runs-ondemand.md) (`Verdict: OK, 5 runs,
60 cases`), both from `python3 -I scripts/precompose-bench-runs.py`, exit 0. The runs script's ratio columns read `n/a`
for these paths; every ratio below is computed by hand from its medians (inferred).

Each time is the median over the 5 runs of the per-run median of 100 iterations; "(spread %)" is (max - min) / median of
the five per-run medians. `shadow-heapsrc-blend`, `shadow-heapsrc-copy` and `shadow-heapsrc` are three lines from the same
iterations, as are `shadow-blend`, `shadow-copy` and `shadow`. `shadow-refresh` `covered=` is the whole destination
rectangle of the overlay, so its ns per pixel compares with the copy lines, not with the blend lines.

Table 1: new paths against `shadow`, `blend+sync` and `heap`, performance governor, unpinned, 5 runs, observed 2026-12-27; ratios inferred.

| case | covered px | blend+sync ms | heap ms | shadow ms (spread %) | shadow-heapsrc-blend ms | shadow-heapsrc-copy ms | shadow-heapsrc ms (spread %) | shadow-refresh ms (spread %) | shadow-refresh ns/px | shadow-heapsrc : shadow | shadow-heapsrc : blend+sync | shadow-refresh : shadow-heapsrc-copy |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 0.977 | 0.115 | 0.542 (0.07) | 0.115 | 0.005 | 0.120 (0.21) | 0.115 (0.11) | 28.11 | 0.221 | 0.123 | 23.00 |
| 64x64-premul100 | 4096 | 1.013 | 0.127 | 0.581 (0.06) | 0.127 | 0.005 | 0.133 (0.57) | 0.115 (0.11) | 28.11 | 0.229 | 0.131 | 23.00 |
| 64x64-premul25 | 1024 | 0.586 | 0.047 | 0.479 (0.08) | 0.048 | 0.005 | 0.053 (0.24) | 0.115 (0.11) | 28.11 | 0.111 | 0.090 | 23.00 |
| 256x256-opaque | 65536 | 15.555 | 1.875 | 8.745 (0.62) | 1.892 | 0.073 | 1.968 (1.51) | 1.762 (0.77) | 26.89 | 0.225 | 0.127 | 24.14 |
| 256x256-premul100 | 65536 | 16.136 | 2.053 | 9.310 (0.70) | 2.071 | 0.140 | 2.218 (1.41) | 1.764 (0.66) | 26.91 | 0.238 | 0.137 | 12.60 |
| 256x256-premul25 | 16384 | 9.313 | 0.727 | 7.690 (0.46) | 0.732 | 0.125 | 0.859 (0.45) | 1.762 (1.13) | 26.88 | 0.112 | 0.092 | 14.10 |
| 1920x120-opaque | 230400 | 54.620 | 6.591 | 31.083 (0.23) | 6.604 | 0.505 | 7.104 (1.34) | 6.497 (2.53) | 28.20 | 0.229 | 0.130 | 12.87 |
| 1920x120-premul100 | 230400 | 56.694 | 7.390 | 33.060 (0.16) | 7.328 | 0.487 | 7.812 (1.11) | 6.593 (2.35) | 28.61 | 0.236 | 0.138 | 13.54 |
| 1920x120-premul25 | 57600 | 32.714 | 2.635 | 27.040 (0.31) | 2.687 | 0.348 | 3.048 (1.95) | 6.607 (1.84) | 28.68 | 0.113 | 0.093 | 18.99 |
| 1920x1080-opaque | 2073600 | 494.081 | 59.693 | 279.704 (0.35) | 59.566 | 3.408 | 62.962 (0.76) | 59.562 (1.41) | 28.72 | 0.225 | 0.127 | 17.48 |
| 1920x1080-premul100 | 2073600 | 513.545 | 66.342 | 298.253 (0.41) | 66.151 | 3.797 | 69.992 (0.90) | 59.634 (1.40) | 28.76 | 0.235 | 0.136 | 15.71 |
| 1920x1080-premul25 | 518400 | 295.573 | 24.226 | 244.032 (0.20) | 24.104 | 3.451 | 27.551 (1.94) | 59.550 (1.61) | 28.72 | 0.113 | 0.093 | 17.26 |

Table 2: `shadow` under performance against ondemand, 5 runs each (the ondemand set ran first), observed 2026-12-27; ratios inferred.

| case | covered px | shadow ms performance (spread %) | shadow ms ondemand (spread %) | ondemand : performance | blend+sync ms perf / ondemand | heap ms perf / ondemand | shadow : blend+sync perf | shadow : blend+sync ondemand |
|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 0.542 (0.07) | 0.542 (0.12) | 1.000 | 0.977 / 0.977 | 0.115 / 0.115 | 0.555 | 0.555 |
| 64x64-premul100 | 4096 | 0.581 (0.06) | 0.580 (0.04) | 0.998 | 1.013 / 1.013 | 0.127 / 0.127 | 0.574 | 0.573 |
| 64x64-premul25 | 1024 | 0.479 (0.08) | 0.479 (0.08) | 1.000 | 0.586 / 0.586 | 0.047 / 0.047 | 0.817 | 0.817 |
| 256x256-opaque | 65536 | 8.745 (0.62) | 8.773 (0.20) | 1.003 | 15.555 / 15.573 | 1.875 / 1.875 | 0.562 | 0.563 |
| 256x256-premul100 | 65536 | 9.310 (0.70) | 9.406 (0.79) | 1.010 | 16.136 / 16.155 | 2.053 / 2.065 | 0.577 | 0.582 |
| 256x256-premul25 | 16384 | 7.690 (0.46) | 7.731 (0.36) | 1.005 | 9.313 / 9.323 | 0.727 / 0.730 | 0.826 | 0.829 |
| 1920x120-opaque | 230400 | 31.083 (0.23) | 31.156 (0.45) | 1.002 | 54.620 / 54.666 | 6.591 / 6.632 | 0.569 | 0.570 |
| 1920x120-premul100 | 230400 | 33.060 (0.16) | 33.145 (0.31) | 1.003 | 56.694 / 56.758 | 7.390 / 7.459 | 0.583 | 0.584 |
| 1920x120-premul25 | 57600 | 27.040 (0.31) | 27.080 (0.34) | 1.001 | 32.714 / 32.746 | 2.635 / 2.648 | 0.827 | 0.827 |
| 1920x1080-opaque | 2073600 | 279.704 (0.35) | 280.659 (0.54) | 1.003 | 494.081 / 494.718 | 59.693 / 59.866 | 0.566 | 0.567 |
| 1920x1080-premul100 | 2073600 | 298.253 (0.41) | 297.789 (0.27) | 0.998 | 513.545 / 514.088 | 66.342 / 66.615 | 0.581 | 0.579 |
| 1920x1080-premul25 | 518400 | 244.032 (0.20) | 244.184 (0.18) | 1.001 | 295.573 / 295.911 | 24.226 / 24.305 | 0.826 | 0.825 |

Verbatim, the 1920x1080 opaque new-path lines of performance run 1:

```
BENCH case=1920x1080-opaque-shadow-heapsrc-blend dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-heapsrc-blend ns_min=59458524 ns_median=59581025 ns_max=61377423
BENCH case=1920x1080-opaque-shadow-heapsrc-copy dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-heapsrc-copy ns_min=3265918 ns_median=3373669 ns_max=6382958
BENCH case=1920x1080-opaque-shadow-heapsrc dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-heapsrc ns_min=62773317 ns_median=62957694 ns_max=65993109
BENCH case=1920x1080-opaque-shadow-refresh dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-refresh ns_min=58494386 ns_median=58924767 ns_max=60815291
```

## What this shows

- **A cacheable overlay source removes almost all of the shadow blend's cost.** `shadow-heapsrc-blend` equals the `heap`
  path (1920x1080 opaque 59.57 against 59.69 ms), and `shadow-heapsrc` is 62.96 ms against 279.70 ms for `shadow`: 0.225
  of it for opaque, 0.113 for premul25, and 0.127 of `blend+sync`. The two paths differ only in where the overlay source
  sits, so the difference (about 217 ms for the opaque full frame, 3.6 times the `heap` time) is the cost of reading the
  overlay from the dumb-buffer mapping. (observed numbers; that an uncached or write-combine read causes it is inferred,
  the attribute was not read)
- **`shadow-heapsrc-copy` is the same code on the same memory as `shadow-copy`**: 3.41 ms against 3.51 ms for the full
  frame (3.4 % apart, spreads 15.6 and 13.9 %). (observed)
- **Refreshing the shadow from the mapped base is the expensive direction.** `shadow-refresh` of a full 1920x1080
  rectangle takes 59.56 ms (28.7 ns per pixel, spread 1.4-1.6 %), against 3.4 ms for the copy of the same rectangle
  into the mapped buffer (17 times, 15.7 to 17.5 for the full-frame cases). Reading the mapped buffer is the slow side;
  writing it is cheap. The refresh time (28.7 ns/px) is within 0.1 ms of the `heap` blend time for the opaque full frame
  (59.69 ms); that is a numeric match only, the two do different work. (observed; no cause claimed)
- **A full-rectangle refresh adds a fifth to a quarter of the `shadow` time**: for 1920x1080
  premul25 the refresh (59.55 ms) is 24 % of the `shadow` time (244.03 ms), for 1920x1080 opaque 21 % (59.56 against
  279.70 ms). Whether a pipeline refreshes the whole rectangle or only what other writers changed is outside these timings.
  (inferred scope limit)
- **The governor made no measurable difference to `shadow` here.** Under `ondemand` and `performance` the clock read
  1600000 kHz in all but one of 5662 samples, and the `shadow` medians agree to within 1 % (ondemand : performance 0.998 to
  1.010, every case; spreads 0.04 to 0.79 %). `blend+sync` and `heap` agree the same way. The earlier unpinned
  2026-12-26 `ondemand` run (1920x1080 opaque `shadow` 279.5 ms) also agrees with 279.7 and 280.7 ms here. So on this board
  `ondemand` reaches the maximum clock under this load; whether it does so for a shorter or lighter burst is not
  measured. (observed numbers; interpretation inferred)
- **Not pinned, not repeated under other conditions.** No `taskset` on the board, so the runs were unpinned on the four
  cores; the spread of the small copy lines is large in relative terms (up to 17 % for the full-frame copy, absolute under
  1 ms). Plain `blend` was not in these sets. The mapping attribute, hardware counters and other sizes or kinds are not
  measured.

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.

## Left as found

Governor restored (`RESTORE ondemand ok`, `snap-after.txt` shows `ondemand`); the sampler and the bench ended (no process
of mine left on the board); the `mktemp` directory under `/tmp` removed; no package installed, no module loaded, no
reboot, no boot, udev or DRM setting changed; no display client stopped.
