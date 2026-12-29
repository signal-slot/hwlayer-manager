# precompose-bench on the Armadillo-X2: shadow, shadow-heapsrc and shadow-refresh under ondemand, observed 2026-12-29

`drm-harness precompose-bench --soc fsl,imx8mp` on the Armadillo-X2 (i.MX8M Plus, 4x Cortex-A53, LCDIFv3): 6 runs of
`shadow,shadow-heapsrc,shadow-refresh` under the board's original governor `ondemand`, nothing written to the governor.
`shadow` is the same-session base. The 2026-12-27 page measured these paths only under `performance`; this page gives
the `ondemand` figure of `shadow-heapsrc` and `shadow-refresh`. Plan #502, item `bench-x2-ondemand`. Earlier pages, not
modified: [`precompose-bench-armadillo-x2-2026-12-27.md`](precompose-bench-armadillo-x2-2026-12-27.md) (the template;
performance set of the same paths, ondemand set of `shadow`),
[`precompose-bench-armadillo-x2-2026-12-26.md`](precompose-bench-armadillo-x2-2026-12-26.md) and
[`precompose-bench-armadillo-x2-2026-12-25.md`](precompose-bench-armadillo-x2-2026-12-25.md).

Tags: **observed 2026-12-29** (seen in this session; board `date -u`), **observed 2026-12-27** (read from the earlier
page's logs), **read from source**, **inferred**, **not measured**.
Board identifiers (host name, addresses, serial numbers, UART path) are not written here.

A CPU blend is not hardware composition. This run is a timing of a CPU blend on a dumb buffer, not a display result:
nothing was committed or shown, and it never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `66fb3edf05e9` (tip of `main` this item started from); `tools/drm-harness` unchanged | observed 2026-12-29 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `444b1d869418557a5d84affed62a3ff8cfc1c34d7898fe9a2dd4cb251da6126a`, equal on host and on the board, and equal to the 2026-12-27 binary ([`binaries.sha256`](precompose-bench-armadillo-x2-2026-12-29/binaries.sha256), [`board.sha256`](precompose-bench-armadillo-x2-2026-12-29/board.sha256)) | observed 2026-12-29 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp` (with `precompose-board-conditions.sh`); the directory was removed at the end | observed 2026-12-29 |
| Board / kernel | Armadillo-X2, `Linux 6.12.105-0-at`; 4 CPUs, one cpufreq policy (policy0 = cpu0-3), scaling 1200000-1600000 kHz, governors `ondemand powersave performance schedutil`; not rebooted | observed 2026-12-29 |
| DRM device | `/dev/dri/card1` (display subsystem); output 1920x1080 XR24 taken from the connector (header of each log) | observed 2026-12-29 |
| Commands | `./drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mp --paths shadow,shadow-heapsrc,shadow-refresh > ondemand-runN.log`, N = 1..6 (84 `BENCH` lines per log). Defaults: sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; 100 iterations | observed 2026-12-29 |
| CPU pinning | **none**: the board has no `taskset`, as on 2026-12-26 and 2026-12-27. The runs were unpinned on the 4 cores; the sampler watched policy0, which covers all four ("same core as the template" = no pin). No pin of a governor either | observed 2026-12-29 |
| Runs | 05:01:51 to 05:16:13 UTC, 6 runs of about 2.4 min; every log complete, every `.err` file empty ([`raw/runs-times.txt`](precompose-bench-armadillo-x2-2026-12-29/raw/runs-times.txt); its `exit 0` text is the exit status of the `date` call in the wrapper, not of the harness, so the completeness of each log, checked by the summary script, and the empty `.err` files are the evidence) | observed 2026-12-29 |
| Display client | none stopped, nothing else stopped; the bench needs no DRM master | observed 2026-12-29 |
| Mapping attribute | not measured: no stock interface reads the user mapping's attribute (see [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)); not read on this board in this session | not measured |
| Raw side files | [`precompose-bench-armadillo-x2-2026-12-29/raw/`](precompose-bench-armadillo-x2-2026-12-29/raw/): snapshots, PIN and RESTORE lines, clock and temperature samples, run times | observed 2026-12-29 |

### Governor, clock and temperature

Policy0 `scaling_governor` / `scaling_cur_freq` (kHz) and the two thermal zones `soc-thermal` / `cpu-thermal` (°C), from
`precompose-board-conditions.sh snapshot` (`raw/snap-*.txt`) and a sample every 0.5 s during the set
(`raw/sample-ondemand.txt`, 1699 samples).

| Moment (UTC) | governor | clock kHz | soc / cpu °C | Tag |
| --- | --- | --- | --- | --- |
| Before (05:01:50; `snap-before.txt`) | ondemand | 1600000 | 50 / 51 | observed 2026-12-29 |
| PIN line (`pin-ondemand.txt`) | `PIN none (original governor ondemand kept)`: no pin was made, nothing written to the governor | | | observed 2026-12-29 |
| During the set | ondemand | 1600000 in 1698 of 1699 samples, 1200000 in 1 (the first) | soc 49-53, cpu 51-56 | observed 2026-12-29 |
| After (05:16:13; `snap-after.txt`) | **ondemand** (as found) | 1600000 | 52 / 54 | observed 2026-12-29 |
| RESTORE line (`restore-ondemand.txt`) | `RESTORE none` | | | observed 2026-12-29 |

Quoted from `snap-after.txt`: `policy0.scaling_governor=ondemand`, `policy0.scaling_cur_freq=1600000`. The governor was
`ondemand` before and after. As on 2026-12-27, `ondemand` held the 1600000 kHz maximum under this load.

## Results

Logs `ondemand-run1.log` to `ondemand-run6.log` in [`precompose-bench-armadillo-x2-2026-12-29/`](precompose-bench-armadillo-x2-2026-12-29/);
each has a `-summary.txt` (`python3 -I scripts/precompose-bench-summary.py`, all 6 exit 0), each ending
`Verdict: OK, 84 cases parsed from a well-formed v1 log; timings only, not a display result.` The set table is
[`runs-ondemand.txt`](precompose-bench-armadillo-x2-2026-12-29/runs-ondemand.txt) (`python3 -I scripts/precompose-bench-runs.py`, exit 0),
ending `Verdict: OK, 6 runs, 84 cases`. Its ratio columns read `n/a` for these paths; every ratio below is computed by
hand from medians (inferred).

Each time is the median over the 6 runs of the per-run median of 100 iterations; "(spread %)" is (max - min) / median of
the six per-run medians. The 2026-12-27 columns are the medians of the five performance runs of that page's logs.

Table 1: CPU blend, `shadow`, `shadow-heapsrc` and `shadow-refresh` under ondemand (6 runs, observed 2026-12-29) against performance (5 runs, observed 2026-12-27); ratios inferred.

| case | shadow ms ondemand (spread %) | shadow ms perf | od : perf | shadow-heapsrc ms ondemand (spread %) | shadow-heapsrc ms perf | od : perf | shadow-refresh ms ondemand (spread %) | shadow-refresh ms perf | od : perf | shadow-heapsrc : shadow, ondemand |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 0.542 (0.09) | 0.542 | 0.999 | 0.120 (0.73) | 0.120 | 0.996 | 0.115 (0.11) | 0.115 | 0.997 | 0.221 |
| 64x64-premul100 | 0.580 (0.06) | 0.581 | 0.999 | 0.133 (1.13) | 0.133 | 1.001 | 0.115 (0.22) | 0.115 | 0.997 | 0.229 |
| 64x64-premul25 | 0.478 (0.05) | 0.479 | 0.999 | 0.053 (0.71) | 0.053 | 1.000 | 0.115 (0.11) | 0.115 | 0.998 | 0.110 |
| 256x256-opaque | 8.807 (0.42) | 8.745 | 1.007 | 1.990 (0.62) | 1.968 | 1.011 | 1.762 (1.42) | 1.762 | 1.000 | 0.226 |
| 256x256-premul100 | 9.383 (0.92) | 9.310 | 1.008 | 2.223 (2.61) | 2.218 | 1.002 | 1.763 (0.80) | 1.764 | 0.999 | 0.237 |
| 256x256-premul25 | 7.709 (0.24) | 7.690 | 1.002 | 0.867 (1.76) | 0.859 | 1.009 | 1.755 (1.29) | 1.762 | 0.996 | 0.112 |
| 1920x120-opaque | 31.132 (0.28) | 31.083 | 1.002 | 7.117 (1.90) | 7.104 | 1.002 | 6.597 (2.44) | 6.497 | 1.015 | 0.229 |
| 1920x120-premul100 | 33.116 (0.43) | 33.060 | 1.002 | 7.819 (1.74) | 7.812 | 1.001 | 6.587 (2.53) | 6.593 | 0.999 | 0.236 |
| 1920x120-premul25 | 27.069 (0.14) | 27.040 | 1.001 | 3.021 (2.32) | 3.048 | 0.991 | 6.574 (2.01) | 6.607 | 0.995 | 0.112 |
| 1920x1080-opaque | 279.656 (0.58) | 279.704 | 1.000 | 63.749 (1.22) | 62.962 | 1.013 | 59.269 (1.61) | 59.562 | 0.995 | 0.228 |
| 1920x1080-premul100 | 297.342 (0.60) | 298.253 | 0.997 | 69.969 (0.91) | 69.992 | 1.000 | 59.429 (1.71) | 59.634 | 0.997 | 0.235 |
| 1920x1080-premul25 | 244.278 (0.34) | 244.032 | 1.001 | 28.066 (2.18) | 27.551 | 1.019 | 59.338 (1.69) | 59.550 | 0.996 | 0.115 |

The `shadow` ondemand figure also agrees with the 2026-12-27 ondemand `shadow` set (1920x1080 opaque 280.659 ms,
premul100 297.789 ms, premul25 244.184 ms; observed 2026-12-27) to within 0.4 %.

Verbatim, the 1920x1080 opaque lines of ondemand run 1:

```
BENCH case=1920x1080-opaque-shadow dst=1920x1080 src=1920x1080 covered=2073600 path=shadow ns_min=278744065 ns_median=279279198 ns_max=282225736
BENCH case=1920x1080-opaque-shadow-heapsrc dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-heapsrc ns_min=63374810 ns_median=63589314 ns_max=66465225
BENCH case=1920x1080-opaque-shadow-refresh dst=1920x1080 src=1920x1080 covered=2073600 path=shadow-refresh ns_min=58692501 ns_median=58914128 ns_max=61144158
```

## What this shows

- **`ondemand` gives the same figures as `performance` for the two opt-in paths.** `shadow-heapsrc` and `shadow-refresh`
  under `ondemand` are within 2 % of the 2026-12-27 `performance` medians in all 12 cases (ondemand : performance 0.991
  to 1.019 for `shadow-heapsrc`, 0.995 to 1.015 for `shadow-refresh`; 1920x1080 opaque `shadow-refresh` 59.27 against
  59.56 ms, `shadow-heapsrc` 63.75 against 62.96 ms). The spreads (up to 2.6 %) are as large as the differences, so no
  direction is claimed. (observed numbers; the 2 % band inferred)
- **The cause is the clock, as on 2026-12-27**: `ondemand` read 1600000 kHz, the maximum, in 1698 of 1699 samples, so
  the two governors did not differ in the clock this load saw. A shorter or lighter burst than a 2.4 min run is not
  measured. (observed; interpretation inferred)
- **The ratios of 2026-12-27 hold under `ondemand`**: `shadow-heapsrc` is 0.228 of `shadow` for the opaque full frame
  (0.221 to 0.237 for opaque and premul100 at every size, 0.110 to 0.115 for premul25), and a full-rectangle
  `shadow-refresh` takes 59.3 ms, 21 % of the opaque full-frame `shadow` time (inferred from the medians).
- **Not claimed**: no pin (no `taskset` on the board), so the runs were not on one core; plain `blend`, `blend+sync` and
  `heap` were not in this set; the mapping attribute and hardware counters are not measured.

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.

## Left as found

Governor untouched (`ondemand` before and after, `snap-after.txt`); the sampler and the bench ended (no process of mine
left on the board); the `mktemp` directory under `/tmp` removed; no package installed, no module loaded, no reboot, no
boot, udev or DRM setting changed; no display client stopped.
