# precompose-bench on the OK3572-C, one frame with the mapped overlay copied to heap first, A53 and A73, observed 2026-12-30

`drm-harness precompose-bench` on the Forlinx OK3572-C (RK3572) with the three one-frame paths, each a refresh, blend
and copy back in one timed iteration:

- `shadow-frame`: the overlay is blended from its mapping (source option S1);
- `shadow-frame-heapsrc`: from a heap copy made before the timing (S2);
- `shadow-frame-copysrc`: the mapped overlay is first copied to heap inside the timing (S3 of
  [`drm-blender-shadow-options.md`](../drm-blender-shadow-options.md) §7, not modified).

One Cortex-A53 core (cpu0) and one Cortex-A73 core (cpu6), the cores of
[`precompose-bench-paced-ok3572-c-2026-12-30.md`](precompose-bench-paced-ok3572-c-2026-12-30.md) (not modified). Per
core, 5 runs under the governor as found (`schedutil`, "default") and 5 with `performance` pinned for the benchmarked
core. Iterations run back to back (no `--gap-us`). Plan #504, item `copysrc-ok3572`.

Tags: **observed 2026-12-30/31** (seen in this session, board `date -u`; it began 2026-12-30 23:10 UTC and ended after
midnight on 2026-12-31, and each log header has its own date), **read from source**, **inferred**, **not measured**.
Board identifiers are not written here.

**This is CPU time on dumb buffers.** Nothing was committed or displayed; commit and latch are not included. These are
non-milestone timings of a CPU blend, which is not hardware composition, and this page never counts toward M1, M2 or M3.

## Summary

The frame period is 16.667 ms (HDMI-A-1 1920x1080 at 60 Hz: pixel clock 148500 kHz over 2200 x 1125, observed
2026-12-30). Comparisons, ratios and fits below are inferred from observed times. "Fits" means at most the frame period;
it is given by median and by largest iteration. Both governors give the same fits.

**Is `shadow-frame-copysrc` faster than `shadow-frame`?**

- **A53: yes**, in all 15 cases and under both governors: 0.452 to 0.508 times the mapped-source total.
- **A73: yes**, in all 15 cases and under both governors: 0.175 to 0.267 times.
- In every case the ranges of the five per-run medians of the two paths do not overlap. It is slower than
  `shadow-frame-heapsrc`: 1.52 to 1.78 times on the A53 and 1.24 to 1.62 times on the A73.

**Does it fit where `shadow-frame-heapsrc` fits and `shadow-frame` does not?** (cases by median; all sizes are of the
five tested)

- **A53: no.** The heap source fits and the mapped one does not at 1920x120, all three kinds. The copied source fits
  none of them: 19.95 (`opaque`), 20.68 (`premul100`) and 16.92 ms (`premul25`, 0.26 ms over the period) by median,
  default governor.
- **A73: in 4 of 6 cases.** The heap source fits and the mapped one does not at 1920x120 and 960x540, all three kinds.
  The copied source fits 1920x120 (all kinds) and 960x540 `premul25` (13.16 ms, largest 14.13 ms), by median and by
  largest iteration. It does **not** fit 960x540 `opaque` (20.02 ms) or `premul100` (20.79 ms). By largest iteration
  the heap source itself does not fit 960x540 `premul100` (16.94 ms), so there the count is 4 of 5.
- At 1920x1080 no path fits on either core. At 64x64 and 256x256 all three fit on both.

**Does the overlay copy cost what the refresh costs?** The note assumes so (§7). Compared here as the
`-source` over the `-refresh` median of the same `shadow-frame-copysrc` iterations (inferred):

- **A53: yes**, 0.993 to 1.016 times in every case.
- **A73: about.** 0.945 to 1.063 times from 256x256 up; 0.887 to 0.891 times at 64x64, where the two are 0.032 and
  0.036 ms.

**The bench refreshes opaque overlays too** (read from source; the note, §4.1, says a blender need not). Its opaque
totals of all three paths therefore include a refresh. Taking the refresh median off the copied-source total gives, for
example, 15.61 ms at A73 960x540 `opaque` and 12.79 ms at A53 1920x120 `opaque` (default governor), both under the
period. That is a subtraction of two medians, inferred, and no path times it: **not measured**. The fits above are of the
paths as timed.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `ce96ac71` (tip of `main` in the task's clone; a fetch from the remote failed, so a newer remote tip was not checked) | observed 2026-12-30/31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `712503b5b832f4a3d46f0ae00872bb39e187bd32d07a6f2b64273e98334318e1`, equal on host and board | observed 2026-12-30/31 |
| Scripts | `precompose-bench-board-run.sh` sha256 `7c9978d14b056bf9149f5c0b5db288bc350c0ae18d89b2bdede164d4b116ee8a`; `precompose-board-conditions.sh` sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f` | observed 2026-12-30/31 |
| Board / kernel | OK3572-C, factory Buildroot image, Linux 6.12.58; policy0 = cpu0-3 (Cortex-A53), policy4 = cpu4-5 (Cortex-A53), policy6 = cpu6-7 (Cortex-A73) | observed 2026-12-30/31 |
| Command | `taskset -c <0 or 6> ./drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc`, all three kinds | read from source (driver) |
| First run of the new path | before the set, `--iterations 5 --sizes 64x64` with the same paths: exit 0, 39 lines. Not part of the results | observed 2026-12-30/31 |
| Iterations | 100 per case (default). A run took about 5 minutes on the A53 and 3.6 on the A73 | observed 2026-12-30/31 |
| Output | log header `output=1920x1080 format=XR24`. A DSI panel (1024x600, 56 Hz) was also lit | observed 2026-12-30/31 |
| Order | 4 sets x 5 runs, interleaved: 5 rounds, each with one run of each set, in a different order. One run is one call of `precompose-bench-board-run.sh --runs 1 --interval 0.2` | observed 2026-12-30/31 |
| Driver | [`raw/drive.sh`](precompose-bench-copysrc-ok3572-c-2026-12-30/raw/drive.sh), started detached (`nohup setsid`) from a `mktemp -d` directory on the board's root file system. The runner and its sampler were on cpu4, outside both benchmarked cpufreq policies | observed 2026-12-30/31 |
| Results | 20 of 20 runs `status=ok`, `runs_ok=1`, exit 0, every `.err` file empty. The bench exits non-zero when its pixel check fails (read from source), so every case passed it (inferred) | observed 2026-12-30/31 |
| Display client | the factory Weston was running before and after every run and was not stopped. It gained 113 (A53 default), 97 (A53 performance), 48 (A73 default) and 47 (A73 performance) ticks (`utime`+`stime`) over the five runs of the set | observed 2026-12-30/31 |
| Load | 1-minute load average before a run: 0.00 to 1.28 (the previous run still counts in it) | observed 2026-12-30/31 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

## Conditions

Temperatures are the lowest and highest of the five SoC thermal zones over the five runs of the set: before and after
from the runner's snapshots, during from its 0.2 s samples. "Time at top clock" is the share of `time_in_state` of the
benchmarked core's policy between the start and end of each run (setup and pixel check included); the top is 2112000 kHz
(A53) and 2208000 kHz (A73). "Clock before and after" is `scaling_cur_freq` of that policy in the runner's snapshots,
taken while the bench is not running.

| core, set | governor before / during / after (benchmarked policy) | clock before; after (kHz) | time at top clock | samples at top clock | temperature before; during; after (°C) | Tag |
| --- | --- | --- | --- | --- | --- | --- |
| A53 cpu0, default | `schedutil` / `schedutil` / `schedutil` | 1200000 (5 of 5); 1200000 (3), 2112000 (2) | 99.8 % | 7180 of 7185 | 38.8 to 46.2; 38.8 to 47.2; 41.6 to 46.2 | observed 2026-12-30/31 |
| A53 cpu0, performance | `schedutil` / `performance` / `schedutil` | 1200000 (5); 1200000 (5) | 99.8 % | 7184 of 7184 | 40.7 to 46.2; 40.7 to 47.2; 41.6 to 46.2 | observed 2026-12-30/31 |
| A73 cpu6, default | `schedutil` / `schedutil` / `schedutil` | 1200000 (5); 1200000 (5) | 99.7 % | 5133 of 5138 | 41.6 to 46.2; 41.6 to 48.1; 42.5 to 47.2 | observed 2026-12-30/31 |
| A73 cpu6, performance | `schedutil` / `performance` / `schedutil` | 1200000 (5); 1200000 (5) | 99.7 % | 5140 of 5140 | 41.6 to 45.3; 41.6 to 48.1; 42.5 to 47.2 | observed 2026-12-30/31 |

In the performance sets the runner printed `PIN performance` and `RESTORE schedutil ok` for every run (10 of 10). The
governors of all three policies read `schedutil` before and after every run (observed 2026-12-30/31).

Left as found: all three governors `schedutil`, Weston still running, the temporary directory removed, no bench or driver
process left; no package or module installed, no reboot, no boot, DRM or udev setting changed
(observed 2026-12-31).

## Verdict lines

Printed by the scripts over the logs of this page (observed 2026-12-31):

- `scripts/precompose-bench-runs.py`, each of the four sets (`bench-<core>-<set>-runs.txt`):
  `Verdict: OK, 5 runs, 195 cases`.
- `scripts/precompose-bench-summary.py`, each of the 20 logs (`bench-summary-verdicts.txt`):
  `Verdict: OK, 195 cases parsed from a well-formed v1 log; timings only, not a display result.`

## Results

"Median" is the median of the 5 runs' `ns_median`; "largest" is the largest `ns_max` of the 5 runs (one iteration of
500). Each part has its own median, so the parts need not add up to the total. The default-governor median is 0.989 to
1.006 times the performance one on the A53 and 0.967 to 1.019 times on the A73 (inferred). The largest run-to-run spread
of a total, (max - min) / median of the per-run medians, is 4.3 % on the A53 and 6.7 % on the A73 (inferred). The
in-place `blend+sync` beside these shadow paths was not run: not measured.

Table 1: one-frame shadow blend total, A53 cpu0, default (`schedutil`), median / largest iteration in ms, observed 2026-12-30/31; medians of 5 runs, largest of 500 iterations. Frame period 16.667 ms.

| size | kind | shadow-frame (mapped) | shadow-frame-heapsrc (heap) | shadow-frame-copysrc (copied) | frame period ms |
|---|---|---|---|---|---|
| 64x64 | opaque | 0.708 / 1.106 | 0.223 / 0.313 | 0.355 / 0.419 | 16.667 |
| 64x64 | premul100 | 0.749 / 0.835 | 0.232 / 0.284 | 0.365 / 0.413 | 16.667 |
| 64x64 | premul25 | 0.666 / 0.775 | 0.172 / 0.268 | 0.304 / 0.403 | 16.667 |
| 256x256 | opaque | 11.339 / 12.300 | 3.634 / 4.077 | 5.765 / 6.345 | 16.667 |
| 256x256 | premul100 | 11.975 / 12.794 | 3.829 / 4.356 | 5.934 / 6.339 | 16.667 |
| 256x256 | premul25 | 10.634 / 11.338 | 2.748 / 3.001 | 4.902 / 5.327 | 16.667 |
| 1920x120 | opaque | 40.064 / 41.172 | 12.698 / 13.235 | 19.949 / 20.801 | 16.667 |
| 1920x120 | premul100 | 42.133 / 43.415 | 13.405 / 14.138 | 20.679 / 21.392 | 16.667 |
| 1920x120 | premul25 | 37.365 / 38.492 | 9.631 / 10.254 | 16.923 / 17.724 | 16.667 |
| 960x540 | opaque | 90.957 / 92.007 | 29.370 / 30.126 | 45.849 / 47.253 | 16.667 |
| 960x540 | premul100 | 95.680 / 96.715 | 31.026 / 31.842 | 47.251 / 48.924 | 16.667 |
| 960x540 | premul25 | 84.810 / 86.004 | 22.482 / 23.346 | 38.819 / 39.942 | 16.667 |
| 1920x1080 | opaque | 362.233 / 366.394 | 114.536 / 116.584 | 181.207 / 183.110 | 16.667 |
| 1920x1080 | premul100 | 380.890 / 382.042 | 120.678 / 123.487 | 187.259 / 188.778 | 16.667 |
| 1920x1080 | premul25 | 338.185 / 339.514 | 87.191 / 89.238 | 153.298 / 156.512 | 16.667 |

Table 2: one-frame shadow blend total, A53 cpu0, `performance`, median / largest iteration in ms, observed 2026-12-30/31; medians of 5 runs, largest of 500 iterations. Frame period 16.667 ms.

| size | kind | shadow-frame (mapped) | shadow-frame-heapsrc (heap) | shadow-frame-copysrc (copied) | frame period ms |
|---|---|---|---|---|---|
| 64x64 | opaque | 0.707 / 0.781 | 0.223 / 0.282 | 0.355 / 0.418 | 16.667 |
| 64x64 | premul100 | 0.748 / 0.852 | 0.232 / 0.282 | 0.365 / 0.460 | 16.667 |
| 64x64 | premul25 | 0.665 / 0.806 | 0.172 / 0.248 | 0.305 / 0.362 | 16.667 |
| 256x256 | opaque | 11.327 / 12.127 | 3.614 / 4.110 | 5.760 / 6.208 | 16.667 |
| 256x256 | premul100 | 11.969 / 12.610 | 3.826 / 4.288 | 5.927 / 6.396 | 16.667 |
| 256x256 | premul25 | 10.623 / 11.540 | 2.744 / 2.985 | 4.890 / 5.354 | 16.667 |
| 1920x120 | opaque | 40.035 / 40.992 | 12.678 / 13.331 | 19.939 / 20.711 | 16.667 |
| 1920x120 | premul100 | 42.162 / 43.245 | 13.416 / 14.105 | 20.662 / 21.506 | 16.667 |
| 1920x120 | premul25 | 37.363 / 38.349 | 9.631 / 10.207 | 16.905 / 17.664 | 16.667 |
| 960x540 | opaque | 90.887 / 92.597 | 29.351 / 30.385 | 45.981 / 46.955 | 16.667 |
| 960x540 | premul100 | 95.583 / 96.666 | 30.981 / 31.798 | 47.288 / 48.536 | 16.667 |
| 960x540 | premul25 | 84.808 / 85.898 | 22.492 / 23.286 | 38.701 / 39.670 | 16.667 |
| 1920x1080 | opaque | 362.198 / 364.366 | 114.869 / 117.085 | 181.244 / 182.013 | 16.667 |
| 1920x1080 | premul100 | 380.776 / 382.717 | 121.580 / 122.765 | 188.061 / 189.687 | 16.667 |
| 1920x1080 | premul25 | 338.118 / 340.011 | 88.137 / 90.957 | 153.461 / 156.475 | 16.667 |

Table 3: one-frame shadow blend total, A73 cpu6, default (`schedutil`), median / largest iteration in ms, observed 2026-12-30/31; medians of 5 runs, largest of 500 iterations. Frame period 16.667 ms.

| size | kind | shadow-frame (mapped) | shadow-frame-heapsrc (heap) | shadow-frame-copysrc (copied) | frame period ms |
|---|---|---|---|---|---|
| 64x64 | opaque | 0.609 / 0.982 | 0.124 / 0.175 | 0.157 / 0.205 | 16.667 |
| 64x64 | premul100 | 0.663 / 0.736 | 0.133 / 0.187 | 0.164 / 0.214 | 16.667 |
| 64x64 | premul25 | 0.576 / 0.664 | 0.071 / 0.114 | 0.103 / 0.159 | 16.667 |
| 256x256 | opaque | 9.664 / 10.295 | 1.985 / 2.148 | 2.568 / 2.736 | 16.667 |
| 256x256 | premul100 | 10.584 / 11.226 | 2.151 / 2.393 | 2.732 / 2.959 | 16.667 |
| 256x256 | premul25 | 9.167 / 9.932 | 1.087 / 1.229 | 1.658 / 1.854 | 16.667 |
| 1920x120 | opaque | 34.304 / 35.234 | 6.776 / 7.167 | 8.714 / 9.258 | 16.667 |
| 1920x120 | premul100 | 37.181 / 38.160 | 7.067 / 7.499 | 9.007 / 9.582 | 16.667 |
| 1920x120 | premul25 | 32.218 / 33.099 | 3.690 / 3.991 | 5.633 / 6.181 | 16.667 |
| 960x540 | opaque | 77.617 / 79.364 | 15.665 / 16.426 | 20.021 / 21.226 | 16.667 |
| 960x540 | premul100 | 83.525 / 85.843 | 16.260 / 16.940 | 20.788 / 21.971 | 16.667 |
| 960x540 | premul25 | 72.694 / 74.525 | 8.711 / 9.462 | 13.159 / 14.129 | 16.667 |
| 1920x1080 | opaque | 309.959 / 311.541 | 60.663 / 64.075 | 79.229 / 80.966 | 16.667 |
| 1920x1080 | premul100 | 334.821 / 337.478 | 62.492 / 66.179 | 80.895 / 83.475 | 16.667 |
| 1920x1080 | premul25 | 290.906 / 294.266 | 32.743 / 35.591 | 51.362 / 55.743 | 16.667 |

Table 4: one-frame shadow blend total, A73 cpu6, `performance`, median / largest iteration in ms, observed 2026-12-30/31; medians of 5 runs, largest of 500 iterations. Frame period 16.667 ms.

| size | kind | shadow-frame (mapped) | shadow-frame-heapsrc (heap) | shadow-frame-copysrc (copied) | frame period ms |
|---|---|---|---|---|---|
| 64x64 | opaque | 0.608 / 0.676 | 0.124 / 0.168 | 0.156 / 0.197 | 16.667 |
| 64x64 | premul100 | 0.663 / 0.771 | 0.133 / 0.173 | 0.164 / 0.219 | 16.667 |
| 64x64 | premul25 | 0.576 / 0.699 | 0.071 / 0.107 | 0.103 / 0.143 | 16.667 |
| 256x256 | opaque | 9.658 / 10.243 | 1.983 / 2.142 | 2.582 / 2.837 | 16.667 |
| 256x256 | premul100 | 10.569 / 11.241 | 2.144 / 2.333 | 2.713 / 2.932 | 16.667 |
| 256x256 | premul25 | 9.163 / 9.904 | 1.090 / 1.239 | 1.664 / 1.801 | 16.667 |
| 1920x120 | opaque | 34.293 / 35.105 | 6.715 / 6.997 | 8.765 / 9.365 | 16.667 |
| 1920x120 | premul100 | 37.174 / 37.880 | 7.030 / 7.406 | 9.033 / 9.527 | 16.667 |
| 1920x120 | premul25 | 32.207 / 33.133 | 3.655 / 3.960 | 5.625 / 6.208 | 16.667 |
| 960x540 | opaque | 77.582 / 78.577 | 15.589 / 16.252 | 19.985 / 21.084 | 16.667 |
| 960x540 | premul100 | 83.517 / 84.766 | 16.202 / 16.942 | 20.680 / 21.627 | 16.667 |
| 960x540 | premul25 | 72.653 / 73.737 | 8.628 / 9.232 | 13.099 / 14.169 | 16.667 |
| 1920x1080 | opaque | 309.694 / 312.661 | 61.008 / 62.668 | 78.827 / 81.076 | 16.667 |
| 1920x1080 | premul100 | 334.710 / 335.821 | 64.614 / 66.882 | 80.782 / 84.287 | 16.667 |
| 1920x1080 | premul25 | 290.888 / 292.188 | 32.121 / 33.587 | 51.992 / 53.677 | 16.667 |

Table 5: parts of the shadow-frame-copysrc blend path, A53 cpu0, default (`schedutil`), median in ms, observed 2026-12-30/31; source / refresh is computed (inferred).

| size | kind | refresh | source (overlay copy) | blend | copy | total | source / refresh |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.132 | 0.132 | 0.087 | 0.004 | 0.355 | 0.996 |
| 64x64 | premul100 | 0.132 | 0.132 | 0.095 | 0.005 | 0.365 | 0.996 |
| 64x64 | premul25 | 0.132 | 0.132 | 0.036 | 0.004 | 0.304 | 0.996 |
| 256x256 | opaque | 2.049 | 2.067 | 1.490 | 0.162 | 5.765 | 1.009 |
| 256x256 | premul100 | 2.065 | 2.066 | 1.607 | 0.195 | 5.934 | 1.001 |
| 256x256 | premul25 | 2.073 | 2.065 | 0.571 | 0.191 | 4.902 | 0.996 |
| 1920x120 | opaque | 7.158 | 7.250 | 5.084 | 0.442 | 19.949 | 1.013 |
| 1920x120 | premul100 | 7.156 | 7.254 | 5.806 | 0.445 | 20.679 | 1.014 |
| 1920x120 | premul25 | 7.150 | 7.267 | 2.090 | 0.379 | 16.923 | 1.016 |
| 960x540 | opaque | 16.404 | 16.444 | 11.777 | 1.213 | 45.849 | 1.002 |
| 960x540 | premul100 | 16.266 | 16.351 | 13.373 | 1.259 | 47.251 | 1.005 |
| 960x540 | premul25 | 16.420 | 16.332 | 4.801 | 1.199 | 38.819 | 0.995 |
| 1920x1080 | opaque | 65.608 | 65.268 | 45.981 | 3.885 | 181.207 | 0.995 |
| 1920x1080 | premul100 | 65.586 | 65.767 | 52.140 | 3.788 | 187.259 | 1.003 |
| 1920x1080 | premul25 | 65.168 | 65.033 | 18.761 | 3.807 | 153.298 | 0.998 |

Table 6: parts of the shadow-frame-copysrc blend path, A53 cpu0, `performance`, median in ms, observed 2026-12-30/31; source / refresh is computed (inferred).

| size | kind | refresh | source (overlay copy) | blend | copy | total | source / refresh |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.132 | 0.132 | 0.087 | 0.004 | 0.355 | 0.997 |
| 64x64 | premul100 | 0.132 | 0.132 | 0.095 | 0.005 | 0.365 | 0.997 |
| 64x64 | premul25 | 0.132 | 0.132 | 0.036 | 0.004 | 0.305 | 0.996 |
| 256x256 | opaque | 2.047 | 2.062 | 1.486 | 0.161 | 5.760 | 1.007 |
| 256x256 | premul100 | 2.063 | 2.070 | 1.607 | 0.192 | 5.927 | 1.003 |
| 256x256 | premul25 | 2.066 | 2.053 | 0.574 | 0.194 | 4.890 | 0.993 |
| 1920x120 | opaque | 7.152 | 7.242 | 5.085 | 0.446 | 19.939 | 1.013 |
| 1920x120 | premul100 | 7.139 | 7.233 | 5.773 | 0.448 | 20.662 | 1.013 |
| 1920x120 | premul25 | 7.156 | 7.250 | 2.090 | 0.371 | 16.905 | 1.013 |
| 960x540 | opaque | 16.406 | 16.418 | 11.776 | 1.218 | 45.981 | 1.001 |
| 960x540 | premul100 | 16.244 | 16.365 | 13.390 | 1.253 | 47.288 | 1.007 |
| 960x540 | premul25 | 16.366 | 16.315 | 4.816 | 1.201 | 38.701 | 0.997 |
| 1920x1080 | opaque | 65.554 | 65.414 | 45.941 | 3.805 | 181.244 | 0.998 |
| 1920x1080 | premul100 | 65.562 | 66.082 | 52.112 | 3.779 | 188.061 | 1.008 |
| 1920x1080 | premul25 | 65.155 | 65.352 | 18.747 | 3.767 | 153.461 | 1.003 |

Table 7: parts of the shadow-frame-copysrc blend path, A73 cpu6, default (`schedutil`), median in ms, observed 2026-12-30/31; source / refresh is computed (inferred).

| size | kind | refresh | source (overlay copy) | blend | copy | total | source / refresh |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.036 | 0.032 | 0.083 | 0.005 | 0.157 | 0.889 |
| 64x64 | premul100 | 0.036 | 0.032 | 0.091 | 0.005 | 0.164 | 0.887 |
| 64x64 | premul25 | 0.036 | 0.032 | 0.029 | 0.005 | 0.103 | 0.890 |
| 256x256 | opaque | 0.527 | 0.537 | 1.354 | 0.133 | 2.568 | 1.020 |
| 256x256 | premul100 | 0.527 | 0.555 | 1.493 | 0.141 | 2.732 | 1.053 |
| 256x256 | premul25 | 0.526 | 0.535 | 0.453 | 0.146 | 1.658 | 1.017 |
| 1920x120 | opaque | 1.903 | 2.004 | 4.585 | 0.208 | 8.714 | 1.053 |
| 1920x120 | premul100 | 1.918 | 1.962 | 4.898 | 0.211 | 9.007 | 1.023 |
| 1920x120 | premul25 | 1.938 | 1.965 | 1.540 | 0.191 | 5.633 | 1.014 |
| 960x540 | opaque | 4.409 | 4.406 | 10.461 | 0.720 | 20.021 | 0.999 |
| 960x540 | premul100 | 4.403 | 4.569 | 11.105 | 0.698 | 20.788 | 1.038 |
| 960x540 | premul25 | 4.408 | 4.510 | 3.490 | 0.712 | 13.159 | 1.023 |
| 1920x1080 | opaque | 17.741 | 18.449 | 41.463 | 1.648 | 79.229 | 1.040 |
| 1920x1080 | premul100 | 18.018 | 17.246 | 43.937 | 1.677 | 80.895 | 0.957 |
| 1920x1080 | premul25 | 18.059 | 17.868 | 13.771 | 1.692 | 51.362 | 0.989 |

Table 8: parts of the shadow-frame-copysrc blend path, A73 cpu6, `performance`, median in ms, observed 2026-12-30/31; source / refresh is computed (inferred).

| size | kind | refresh | source (overlay copy) | blend | copy | total | source / refresh |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.036 | 0.032 | 0.083 | 0.005 | 0.156 | 0.891 |
| 64x64 | premul100 | 0.036 | 0.032 | 0.091 | 0.005 | 0.164 | 0.891 |
| 64x64 | premul25 | 0.036 | 0.032 | 0.029 | 0.005 | 0.103 | 0.890 |
| 256x256 | opaque | 0.526 | 0.555 | 1.355 | 0.129 | 2.582 | 1.056 |
| 256x256 | premul100 | 0.527 | 0.544 | 1.493 | 0.140 | 2.713 | 1.033 |
| 256x256 | premul25 | 0.526 | 0.535 | 0.452 | 0.147 | 1.664 | 1.019 |
| 1920x120 | opaque | 1.904 | 2.023 | 4.582 | 0.212 | 8.765 | 1.063 |
| 1920x120 | premul100 | 1.940 | 1.974 | 4.899 | 0.205 | 9.033 | 1.018 |
| 1920x120 | premul25 | 1.928 | 1.963 | 1.544 | 0.194 | 5.625 | 1.018 |
| 960x540 | opaque | 4.368 | 4.396 | 10.450 | 0.722 | 19.985 | 1.006 |
| 960x540 | premul100 | 4.372 | 4.512 | 11.096 | 0.701 | 20.680 | 1.032 |
| 960x540 | premul25 | 4.398 | 4.485 | 3.501 | 0.706 | 13.099 | 1.020 |
| 1920x1080 | opaque | 17.714 | 17.977 | 41.451 | 1.647 | 78.827 | 1.015 |
| 1920x1080 | premul100 | 18.039 | 17.055 | 43.923 | 1.669 | 80.782 | 0.945 |
| 1920x1080 | premul25 | 18.091 | 18.536 | 13.765 | 1.703 | 51.992 | 1.025 |

Table 9: fits of the shadow blend totals in the frame period 16.667 ms, A53 cpu0, written median fit, largest-iteration fit; observed 2026-12-30/31 times, fits inferred.

| size | kind | default: shadow-frame | default: heapsrc | default: copysrc | performance: shadow-frame | performance: heapsrc | performance: copysrc |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 64x64 | premul100 | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 64x64 | premul25 | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 256x256 | opaque | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 256x256 | premul100 | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 256x256 | premul25 | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 1920x120 | opaque | no, no | yes, yes | no, no | no, no | yes, yes | no, no |
| 1920x120 | premul100 | no, no | yes, yes | no, no | no, no | yes, yes | no, no |
| 1920x120 | premul25 | no, no | yes, yes | no, no | no, no | yes, yes | no, no |
| 960x540 | opaque | no, no | no, no | no, no | no, no | no, no | no, no |
| 960x540 | premul100 | no, no | no, no | no, no | no, no | no, no | no, no |
| 960x540 | premul25 | no, no | no, no | no, no | no, no | no, no | no, no |
| 1920x1080 | opaque | no, no | no, no | no, no | no, no | no, no | no, no |
| 1920x1080 | premul100 | no, no | no, no | no, no | no, no | no, no | no, no |
| 1920x1080 | premul25 | no, no | no, no | no, no | no, no | no, no | no, no |

Table 10: fits of the shadow blend totals in the frame period 16.667 ms, A73 cpu6, written median fit, largest-iteration fit; observed 2026-12-30/31 times, fits inferred.

| size | kind | default: shadow-frame | default: heapsrc | default: copysrc | performance: shadow-frame | performance: heapsrc | performance: copysrc |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 64x64 | premul100 | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 64x64 | premul25 | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 256x256 | opaque | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 256x256 | premul100 | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 256x256 | premul25 | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes |
| 1920x120 | opaque | no, no | yes, yes | yes, yes | no, no | yes, yes | yes, yes |
| 1920x120 | premul100 | no, no | yes, yes | yes, yes | no, no | yes, yes | yes, yes |
| 1920x120 | premul25 | no, no | yes, yes | yes, yes | no, no | yes, yes | yes, yes |
| 960x540 | opaque | no, no | yes, yes | no, no | no, no | yes, yes | no, no |
| 960x540 | premul100 | no, no | yes, no | no, no | no, no | yes, no | no, no |
| 960x540 | premul25 | no, no | yes, yes | yes, yes | no, no | yes, yes | yes, yes |
| 1920x1080 | opaque | no, no | no, no | no, no | no, no | no, no | no, no |
| 1920x1080 | premul100 | no, no | no, no | no, no | no, no | no, no | no, no |
| 1920x1080 | premul25 | no, no | no, no | no, no | no, no | no, no | no, no |

Table 11: shadow blend total ratios, median of shadow-frame-copysrc over shadow-frame and over shadow-frame-heapsrc, observed 2026-12-30/31 times; ratios inferred.

| size | kind | A53 cpu0 default: /mapped, /heap | A53 cpu0 performance: /mapped, /heap | A73 cpu6 default: /mapped, /heap | A73 cpu6 performance: /mapped, /heap |
|---|---|---|---|---|---|
| 64x64 | opaque | 0.502, 1.592 | 0.502, 1.594 | 0.257, 1.258 | 0.257, 1.258 |
| 64x64 | premul100 | 0.487, 1.570 | 0.488, 1.571 | 0.248, 1.238 | 0.248, 1.238 |
| 64x64 | premul25 | 0.457, 1.768 | 0.458, 1.768 | 0.179, 1.454 | 0.179, 1.446 |
| 256x256 | opaque | 0.508, 1.586 | 0.508, 1.594 | 0.266, 1.294 | 0.267, 1.302 |
| 256x256 | premul100 | 0.496, 1.550 | 0.495, 1.549 | 0.258, 1.270 | 0.257, 1.265 |
| 256x256 | premul25 | 0.461, 1.784 | 0.460, 1.783 | 0.181, 1.525 | 0.182, 1.527 |
| 1920x120 | opaque | 0.498, 1.571 | 0.498, 1.573 | 0.254, 1.286 | 0.256, 1.305 |
| 1920x120 | premul100 | 0.491, 1.543 | 0.490, 1.540 | 0.242, 1.274 | 0.243, 1.285 |
| 1920x120 | premul25 | 0.453, 1.757 | 0.452, 1.755 | 0.175, 1.527 | 0.175, 1.539 |
| 960x540 | opaque | 0.504, 1.561 | 0.506, 1.567 | 0.258, 1.278 | 0.258, 1.282 |
| 960x540 | premul100 | 0.494, 1.523 | 0.495, 1.526 | 0.249, 1.278 | 0.248, 1.276 |
| 960x540 | premul25 | 0.458, 1.727 | 0.456, 1.721 | 0.181, 1.511 | 0.180, 1.518 |
| 1920x1080 | opaque | 0.500, 1.582 | 0.500, 1.578 | 0.256, 1.306 | 0.255, 1.292 |
| 1920x1080 | premul100 | 0.492, 1.552 | 0.494, 1.547 | 0.242, 1.294 | 0.241, 1.250 |
| 1920x1080 | premul25 | 0.453, 1.758 | 0.454, 1.741 | 0.177, 1.569 | 0.179, 1.619 |

## Logs

In [`precompose-bench-copysrc-ok3572-c-2026-12-30/`](precompose-bench-copysrc-ok3572-c-2026-12-30/):
`bench-<a53|a73>-<def|perf>-run<1..5>.log` (`r<N>` in a driver label is run N here); per set `-runs.txt` and
`-frame-fit.txt` (`scripts/precompose-frame-fit.py --refresh-hz 60`, whose `separate sum` columns read `n/a` because the
separate paths were not run); `bench-summary-verdicts.txt`; and
[`raw/`](precompose-bench-copysrc-ok3572-c-2026-12-30/raw/): the driver, its progress and end lines, and per set
`-conditions.txt` (the runner's meta, `.DONE`, PIN, RESTORE, state and snapshot files of its five runs, and the driver's
load, Weston tick and `time_in_state` lines) and `-samples.txt` (clock and temperature samples), each part headed by its
file name.

## Not measured

The separate shadow paths and in-place `blend+sync`; an opaque frame without the refresh; a blender that skips the
overlay copy for an unchanged overlay; an idle gap before the frame; anything shown on the display; commit-to-latch
time; the mapping's cache attribute; sizes other than these five; cpu1 to cpu5 and cpu7; other governors; two or more
cores sharing a frame.
