# precompose-bench map and direct paths on the Toradex Luna SL1680 (4x Cortex-A73), observed 2026-12-30

What mapping the dumb buffers costs (`map`) and what a direct opaque copy costs (`direct`, `direct-heapsrc`), next to
the in-place blend (`blend`, `blend+sync`) and the one-frame shadow path (`shadow-frame`, `shadow-frame-heapsrc`), on
the Luna SL1680 (resource `luna`): 5 runs in one set on one Cortex-A73 core (cpu3), governor as found (`schedutil`).
These are the figures `M` and `K` of [`drm-blender-shadow-options.md`](../drm-blender-shadow-options.md) section 11.
Plan #504, item `map-luna`. The earlier one-frame page of this board is
[2026-12-30](precompose-bench-sl1680-2026-12-30.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers are not written here.

These are CPU times only. A CPU blend is not hardware composition: this is non-milestone timing evidence of CPU work on
dumb buffers. Nothing was displayed, commit and latch are not included, and it never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `ab1e0bd2` (no change to harness or scripts) | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `0123eb23d6ec8eb4741b16faf847c83070c0720111cdd8ed89efc5b3f23b8c30`, equal on host and board | observed 2026-12-30 |
| Runner | `scripts/precompose-bench-board-run.sh` with `precompose-board-conditions.sh` (sha256 equal on both sides), `--runs 5 --cpu 3 --pin-governor --interval 0.5`, in a `mktemp -d` directory in the session user's home, inside one ssh session held open with keepalives | observed 2026-12-30 |
| Board / kernel | Toradex Luna SL1680, Common Torizon OS, `Linux 6.12.11`; up 5 days, not rebooted | observed 2026-12-30 |
| Command | `taskset -c 3 ./drm-harness precompose-bench --device /dev/dri/card0 --soc syna,dolphin-evk --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc`; kinds opaque, premul100, premul25; 100 iterations; 205 `BENCH` lines per log | observed 2026-12-30 |
| Runs | 5 of 5 exit 0, stderr empty, back to back, 10:26:36 to 11:14:50 UTC, about 9.6 min each | observed 2026-12-30 |
| Output | 1920x1080 XR24 (log header); HDMI-A-1 connected; its CRTC mode reads `1920x1080@60` (`composition-drm` example `props`, read-only) | observed 2026-12-30 |
| Display client | no compositor or other display client was seen in `ps`, and `docker ps` listed only the `usbmuxd` and `tailscale` containers. Other users' file descriptors were not readable, so this is not exhaustive. The primary plane held a framebuffer on the CRTC before and after (owner not measured). Nothing was stopped | observed 2026-12-30 |
| cpufreq governor | before and after: `schedutil` (policy0, cpu0-3). The session user cannot write it, so the runner recorded `PIN skipped scaling_governor not writable` and at the end `RESTORE schedutil ok`. `performance` is **not measured** | observed 2026-12-30 |
| Clock | snapshot before 2100000 kHz, snapshot after 1800000 kHz (min 800000, max 2100000). During: all 5705 samples of cpu3, every 0.5 s, read 2100000 kHz | observed 2026-12-30 |
| Temperature (`bsm_thermal`) | before 37.0 °C, after 38.0 °C, during 37.0 to 39.0 °C | observed 2026-12-30 |
| Mapping attribute | dumb-buffer mapping attribute: not measured | not measured |
| Left behind | governor read back `schedutil`; the temporary directory removed; no `drm-harness` or runner process left; no package or module installed; no reboot | observed 2026-12-30 |

Logs `bench-run1.log` to `bench-run5.log` with `-summary.txt` files, the runs table `bench-runs.txt`, the fit output
`frame-fit.txt` and `raw/` (snapshots, samples, PIN and RESTORE lines, run stamps, stderr) are in
[`precompose-bench-map-direct-sl1680-2026-12-30/`](precompose-bench-map-direct-sl1680-2026-12-30/).

## How to read the lines (read from source: `--help`)

- `map-unmap` is the two maps plus the two unmaps of one destination and one overlay (`M`). The unmap follows the touch,
  so it includes tearing down the touched pages.
- `map-touch` is the page faults plus the accesses themselves (one word per page), so it is an upper bound on the fault
  cost. `map` is the whole iteration.
- `direct` and `direct-heapsrc` (`K`) are for opaque overlays only. They have no sync brackets and map once outside the
  timing.
- Times are the median over the 5 runs of each run's median of 100 iterations, observed 2026-12-30. Spread is
  (max - min) / median of those five medians. Sums of medians, differences, ratios, shares and explanations are
  inferred.

## Mapping cost (`M`)

Table: map lines over 5 runs on cpu3, observed 2026-12-30 (spreads inferred). Times in ms.

| size | kind | map-unmap | spread % | map-touch | spread % | map | spread % |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.0758 | 0.48 | 0.0761 | 0.31 | 0.1519 | 0.32 |
| 64x64 | premul100 | 0.0766 | 0.16 | 0.0766 | 0.16 | 0.1532 | 0.23 |
| 64x64 | premul25 | 0.0767 | 0.31 | 0.0767 | 0.31 | 0.1532 | 0.31 |
| 256x256 | opaque | 0.0790 | 3.65 | 0.3798 | 0.03 | 0.4591 | 0.63 |
| 256x256 | premul100 | 0.0791 | 3.95 | 0.3798 | 0.03 | 0.4591 | 0.65 |
| 256x256 | premul25 | 0.0791 | 4.10 | 0.3797 | 0.03 | 0.4590 | 0.73 |
| 1920x120 | opaque | 0.0862 | 3.76 | 0.2707 | 0.09 | 0.3566 | 1.01 |
| 1920x120 | premul100 | 0.0863 | 3.76 | 0.2706 | 0.04 | 0.3568 | 0.98 |
| 1920x120 | premul25 | 0.0858 | 3.78 | 0.2706 | 0.09 | 0.3564 | 0.94 |
| 960x540 | opaque | 0.0947 | 0.63 | 1.204 | 0.03 | 1.299 | 0.12 |
| 960x540 | premul100 | 0.0946 | 0.38 | 1.204 | 0.04 | 1.299 | 0.06 |
| 960x540 | premul25 | 0.0946 | 1.01 | 1.204 | 0.07 | 1.299 | 0.13 |
| 1920x1080 | opaque | 0.1274 | 0.38 | 2.423 | 0.13 | 2.552 | 0.15 |
| 1920x1080 | premul100 | 0.1273 | 0.85 | 2.423 | 0.09 | 2.552 | 0.14 |
| 1920x1080 | premul25 | 0.1274 | 0.66 | 2.424 | 0.13 | 2.552 | 0.14 |

The three kinds agree, as expected for a path that blends nothing (inferred).

## map-unmap as a share (inferred)

The frame period is 16.667 ms (60 Hz; inferred from the mode above). Each share uses the `map-unmap` and the one-frame
total of the same size and kind. `mapped` is `shadow-frame`, `heap` is `shadow-frame-heapsrc`.

| size | kind | map-unmap ms | % of 16.667 ms | % of shadow-frame total (mapped) | % of shadow-frame-heapsrc total (heap) |
|---|---|---|---|---|---|
| 64x64 | opaque | 0.0758 | 0.46 | 12.78 | 60.71 |
| 64x64 | premul100 | 0.0766 | 0.46 | 11.84 | 57.07 |
| 64x64 | premul25 | 0.0767 | 0.46 | 13.58 | 112.70 |
| 256x256 | opaque | 0.0790 | 0.47 | 0.84 | 4.17 |
| 256x256 | premul100 | 0.0791 | 0.47 | 0.77 | 3.89 |
| 256x256 | premul25 | 0.0791 | 0.47 | 0.88 | 8.10 |
| 1920x120 | opaque | 0.0862 | 0.52 | not asked | not asked |
| 1920x120 | premul100 | 0.0863 | 0.52 | not asked | not asked |
| 1920x120 | premul25 | 0.0858 | 0.51 | not asked | not asked |
| 960x540 | opaque | 0.0947 | 0.57 | not asked | not asked |
| 960x540 | premul100 | 0.0946 | 0.57 | not asked | not asked |
| 960x540 | premul25 | 0.0946 | 0.57 | not asked | not asked |
| 1920x1080 | opaque | 0.1274 | 0.76 | not asked | not asked |
| 1920x1080 | premul100 | 0.1273 | 0.76 | not asked | not asked |
| 1920x1080 | premul25 | 0.1274 | 0.76 | not asked | not asked |

`map-unmap` is under 1 % of the frame period at every size. Against the one-frame total it is large at 64x64 (12 to 14 %
mapped, 57 to 113 % heap) and small at 256x256 (under 1 % mapped, 4 to 8 % heap) (inferred).

## Direct opaque copy (`K`), opaque only

Table: direct against blend+sync and the one-frame blend plus copy parts of the same logs, observed 2026-12-30.
`direct` is set against the `shadow-frame` parts, `direct-heapsrc` against the `shadow-frame-heapsrc` parts.
`b + c` is the sum of the two part medians; it, the ratios and the spreads are inferred. Times in ms.

| size | path | direct | spread % | blend+sync | direct / blend+sync | frame blend (b) | frame copy (c) | b + c | direct / (b + c) |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | direct | 0.0781 | 0.15 | 0.9247 | 0.084 | 0.5579 | 0.0037 | 0.5616 | 0.139 |
| 64x64 | direct-heapsrc | 0.0034 | 0.00 | 0.9247 | 0.004 | 0.0886 | 0.0046 | 0.0931 | 0.036 |
| 256x256 | direct | 1.249 | 0.04 | 14.674 | 0.085 | 8.915 | 0.0598 | 8.975 | 0.139 |
| 256x256 | direct-heapsrc | 0.0457 | 0.52 | 14.674 | 0.003 | 1.389 | 0.0494 | 1.439 | 0.032 |
| 1920x120 | direct | 4.330 | 0.03 | 50.115 | 0.086 | 31.473 | 0.2303 | 31.704 | 0.137 |
| 1920x120 | direct-heapsrc | 0.1385 | 6.24 | 50.115 | 0.003 | 4.948 | 0.2120 | 5.160 | 0.027 |
| 960x540 | direct | 9.893 | 0.04 | 116.032 | 0.085 | 70.992 | 0.9385 | 71.930 | 0.138 |
| 960x540 | direct-heapsrc | 0.4103 | 0.56 | 116.032 | 0.004 | 11.205 | 0.9139 | 12.118 | 0.034 |
| 1920x1080 | direct | 43.723 | 0.03 | 563.578 | 0.078 | 283.555 | 1.772 | 285.326 | 0.153 |
| 1920x1080 | direct-heapsrc | 1.622 | 1.95 | 563.578 | 0.003 | 44.006 | 1.701 | 45.707 | 0.035 |

Over the five sizes (inferred):

- `direct` (mapped overlay) takes 0.078 to 0.086 of `blend+sync` and 0.137 to 0.153 of its `b + c`.
- `direct-heapsrc` takes 0.003 to 0.004 of `blend+sync` and 0.027 to 0.036 of its `b + c`. The `blend+sync` reads the
  mapped overlay, so that ratio changes two things at once (path and source).
- `direct` median fits the frame period 16.667 ms at 64x64, 256x256, 1920x120 and 960x540, not at 1920x1080 (43.7 ms).
  `direct-heapsrc` fits at all five sizes (1.62 ms at 1920x1080). `M`, commit and everything else are not included.
- The gap between `direct` and `direct-heapsrc` is probably the cost of reading the mapped overlay (inferred; the
  mapping attribute is not measured).

## In-place blend and one-frame totals

Table: in-place blend, blend+sync and one-frame shadow totals over 5 runs on cpu3, observed 2026-12-30. Times in ms.

| size | kind | blend | blend+sync | shadow-frame | spread % | shadow-frame-heapsrc | spread % |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.9228 | 0.9247 | 0.5934 | 0.08 | 0.1249 | 0.10 |
| 64x64 | premul100 | 0.9620 | 0.9764 | 0.6467 | 0.06 | 0.1342 | 0.09 |
| 64x64 | premul25 | 0.6171 | 0.6217 | 0.5645 | 0.04 | 0.0680 | 0.18 |
| 256x256 | opaque | 14.670 | 14.674 | 9.426 | 0.08 | 1.891 | 0.34 |
| 256x256 | premul100 | 15.453 | 15.502 | 10.275 | 0.12 | 2.034 | 0.55 |
| 256x256 | premul25 | 9.858 | 9.873 | 8.948 | 0.14 | 0.9765 | 1.71 |
| 1920x120 | opaque | 50.109 | 50.115 | 33.371 | 0.11 | 6.773 | 1.11 |
| 1920x120 | premul100 | 52.566 | 52.583 | 36.196 | 0.08 | 7.323 | 0.84 |
| 1920x120 | premul25 | 34.206 | 34.215 | 31.654 | 0.31 | 3.593 | 1.64 |
| 960x540 | opaque | 116.033 | 116.032 | 75.775 | 0.17 | 15.963 | 1.90 |
| 960x540 | premul100 | 121.955 | 121.962 | 81.973 | 0.17 | 17.060 | 1.24 |
| 960x540 | premul25 | 77.896 | 77.906 | 71.767 | 0.26 | 8.636 | 0.66 |
| 1920x1080 | opaque | 563.577 | 563.578 | 302.836 | 0.20 | 62.744 | 1.06 |
| 1920x1080 | premul100 | 591.817 | 591.884 | 328.197 | 0.14 | 66.164 | 0.27 |
| 1920x1080 | premul25 | 337.806 | 337.809 | 286.599 | 0.09 | 33.803 | 0.79 |

Sizes whose median shadow-frame total fits the frame period 16.667 ms (inferred): opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256; premul25 heap: 64x64, 256x256, 1920x120, 960x540.

## Runs table

`bench-runs.txt` holds the output of `python3 -I scripts/precompose-bench-runs.py bench-run?.log`; its last line is:

```
Verdict: OK, 5 runs, 205 cases
```

Each `-summary.txt` (from `scripts/precompose-bench-summary.py`) ends with:

```
Verdict: OK, 205 cases parsed from a well-formed v1 log; timings only, not a display result.
```

## Not measured

- The `performance` governor.
- The dumb-buffer mapping attribute; hardware performance counters; page-fault counts.
- Commit, latch, scanout, display of a composed frame, missed frames.
- Mapping cost with more than one overlay; a direct copy with sync brackets.
- The other three A73 cores, other sizes or output modes, and load from a running display client.
