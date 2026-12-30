# precompose-bench on the Raspberry Pi 5: one-frame CPU blend with the mapped overlay copied to heap first, observed 2026-12-30

`drm-harness precompose-bench --soc raspberrypi,5-model-b` on the Raspberry Pi 5 Model B (BCM2712, 4x Cortex-A76, vc4),
core 2, paths `shadow-frame` (mapped overlay source, S1), `shadow-frame-heapsrc` (overlay already in heap, S2) and
`shadow-frame-copysrc` (mapped overlay copied to heap inside the timing, S3), kinds `opaque`, `premul100` and
`premul25`, sizes 64x64, 256x256, 1920x120, 960x540 and 1920x1080. S1 to S3 are the source options of
[`drm-blender-shadow-options.md`](../drm-blender-shadow-options.md) section 7. Two sets of 5 runs: governor as found
(`ondemand`) and pinned to `performance`, back to back. Plan #504, item `copysrc-rpi5`. Earlier pages are not modified.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **inferred** (computed or concluded here),
**read from source**, **not measured**. Board identifiers are not written here.

These figures are CPU time on dumb buffers. Nothing was displayed, and commit and latch are not included.
A CPU blend is not hardware composition: this is non-milestone timing and never counts toward M1, M2 or M3.

## Result

- **Is `shadow-frame-copysrc` faster than `shadow-frame`? Yes, in all 30 rows** (15 per governor): its median total is
  0.203 to 0.366 of `shadow-frame`'s, 0.074 to 114.837 ms less (inferred from medians observed 2026-12-30).
- **Does it fit where `shadow-frame-heapsrc` fits and `shadow-frame` does not? By median, at 960x540 `opaque` and
  `premul100`, yes; at 1920x1080 `premul25`, no** (inferred). There `shadow-frame-heapsrc` is 12.886 ms and
  `shadow-frame-copysrc` 18.075 ms under `ondemand` (observed 2026-12-30), over the frame period of 16.667 ms; S1 is
  55.786 ms. Those are all the rows where S1 does not fit and S2 does, by median.
- By the largest iteration the answer is the same. Under `ondemand` there is one more such row, `opaque` 1920x120
  (S1 17.307 ms, S3 3.238 ms, observed 2026-12-30), where S3 fits too (inferred).
- **The overlay copy costs about what the refresh part costs from 256x256 up**: source : refresh is 0.949 to 1.025
  (inferred), which agrees with the note's assumption at those sizes. At 64x64 the copy is 0.010 ms against 0.016 ms,
  ratio 0.66 (times observed 2026-12-30, ratio inferred); why is **not measured**.
- S3 is 1.18 to 1.41 of S2 (inferred). Its blend part is 0.991 to 1.004 of the heap path's blend part (inferred), so
  the difference is the overlay copy.
- The governor makes little difference here: a `performance` total is 0.998 to 1.004 of the `ondemand` one (inferred),
  and every 1 Hz clock sample of both sets reads 2400000 kHz (observed 2026-12-30).
- **Frame period 16.667 ms** (inferred from the active mode on HDMI-A-1, 1920x1080, pixel clock 148500 kHz, totals
  2200x1125, so 60.000 Hz; observed 2026-12-30,
  [`raw/obs-asfound-before-drm-state.txt`](precompose-bench-copysrc-rpi5-2026-12-30/raw/obs-asfound-before-drm-state.txt)).

## Which sizes fit the frame period

Table 1: tested overlay sizes whose one-frame blend total fits 16.667 ms, observed 2026-12-30; fits inferred. Each entry
is the largest tested size that fits, and every smaller tested size fits too. Sizes between those tested are not
measured.

| governor | kind | shadow path (blend total) | median: largest that fits | ns_max: largest that fits |
|---|---|---|---|---|
| ondemand | opaque | `shadow-frame` | 1920x120 | 256x256 |
| ondemand | opaque | `shadow-frame-heapsrc` | 960x540 | 960x540 |
| ondemand | opaque | `shadow-frame-copysrc` | 960x540 | 960x540 |
| ondemand | premul100 | `shadow-frame` | 1920x120 | 1920x120 |
| ondemand | premul100 | `shadow-frame-heapsrc` | 960x540 | 960x540 |
| ondemand | premul100 | `shadow-frame-copysrc` | 960x540 | 960x540 |
| ondemand | premul25 | `shadow-frame` | 960x540 | 960x540 |
| ondemand | premul25 | `shadow-frame-heapsrc` | 1920x1080 | 1920x1080 |
| ondemand | premul25 | `shadow-frame-copysrc` | 960x540 | 960x540 |
| performance | opaque | `shadow-frame` | 1920x120 | 1920x120 |
| performance | opaque | `shadow-frame-heapsrc` | 960x540 | 960x540 |
| performance | opaque | `shadow-frame-copysrc` | 960x540 | 960x540 |
| performance | premul100 | `shadow-frame` | 1920x120 | 1920x120 |
| performance | premul100 | `shadow-frame-heapsrc` | 960x540 | 960x540 |
| performance | premul100 | `shadow-frame-copysrc` | 960x540 | 960x540 |
| performance | premul25 | `shadow-frame` | 960x540 | 960x540 |
| performance | premul25 | `shadow-frame-heapsrc` | 1920x1080 | 1920x1080 |
| performance | premul25 | `shadow-frame-copysrc` | 960x540 | 960x540 |

The largest-iteration fit of `shadow-frame` `opaque` 1920x120 differs between the sets (17.307 and 15.681 ms, observed
2026-12-30): it is one iteration in 500 and close to the period (inferred).

## Totals

Table 2: `ondemand` (as found), one-frame blend totals in ms of the three paths, observed 2026-12-30; frame period 16.667 ms in every
row; median = median over 5 runs of `ns_median`, max = largest `ns_max` of the 5 runs. Differences, ratio and fits
inferred. S1 = `shadow-frame`, S2 = `shadow-frame-heapsrc`, S3 = `shadow-frame-copysrc`; "fits" is median / max.

| size | kind | S1 median | S1 max | S2 median | S2 max | S3 median | S3 max | S3 : S1 | S3 - S1 | S3 - S2 | S1 fits | S2 fits | S3 fits |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.277 | 0.303 | 0.054 | 0.080 | 0.065 | 0.075 | 0.234 | -0.212 | +0.011 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | 0.291 | 0.316 | 0.057 | 0.068 | 0.067 | 0.091 | 0.231 | -0.224 | +0.010 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | 0.117 | 0.153 | 0.032 | 0.045 | 0.043 | 0.069 | 0.365 | -0.074 | +0.011 | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | 4.314 | 4.869 | 0.751 | 0.782 | 0.912 | 0.970 | 0.211 | -3.402 | +0.160 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | 4.543 | 5.099 | 0.789 | 0.867 | 0.949 | 1.205 | 0.209 | -3.594 | +0.160 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | 1.766 | 1.861 | 0.405 | 0.530 | 0.566 | 0.659 | 0.320 | -1.201 | +0.161 | yes / yes | yes / yes | yes / yes |
| 1920x120 | opaque | 15.064 | 17.307 | 2.547 | 2.806 | 3.097 | 3.238 | 0.206 | -11.967 | +0.550 | yes / no | yes / yes | yes / yes |
| 1920x120 | premul100 | 15.887 | 16.526 | 2.689 | 2.985 | 3.233 | 3.771 | 0.203 | -12.655 | +0.544 | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul25 | 6.103 | 6.510 | 1.336 | 1.617 | 1.889 | 2.467 | 0.309 | -4.214 | +0.553 | yes / yes | yes / yes | yes / yes |
| 960x540 | opaque | 34.351 | 35.782 | 6.035 | 6.294 | 7.355 | 8.291 | 0.214 | -26.996 | +1.321 | no / no | yes / yes | yes / yes |
| 960x540 | premul100 | 36.165 | 37.192 | 6.418 | 7.152 | 7.741 | 9.233 | 0.214 | -28.424 | +1.324 | no / no | yes / yes | yes / yes |
| 960x540 | premul25 | 13.978 | 14.847 | 3.296 | 3.901 | 4.627 | 5.536 | 0.331 | -9.350 | +1.332 | yes / yes | yes / yes | yes / yes |
| 1920x1080 | opaque | 137.770 | 138.962 | 23.770 | 24.819 | 28.902 | 31.609 | 0.210 | -108.867 | +5.133 | no / no | no / no | no / no |
| 1920x1080 | premul100 | 145.220 | 147.697 | 25.339 | 28.012 | 30.400 | 31.471 | 0.209 | -114.820 | +5.061 | no / no | no / no | no / no |
| 1920x1080 | premul25 | 55.786 | 58.573 | 12.886 | 13.684 | 18.075 | 19.040 | 0.324 | -37.711 | +5.190 | no / no | yes / yes | no / no |

Table 3: `performance` pinned, one-frame blend totals in ms of the three paths, observed 2026-12-30; frame period 16.667 ms in every
row; median = median over 5 runs of `ns_median`, max = largest `ns_max` of the 5 runs. Differences, ratio and fits
inferred. S1 = `shadow-frame`, S2 = `shadow-frame-heapsrc`, S3 = `shadow-frame-copysrc`; "fits" is median / max.

| size | kind | S1 median | S1 max | S2 median | S2 max | S3 median | S3 max | S3 : S1 | S3 - S1 | S3 - S2 | S1 fits | S2 fits | S3 fits |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.277 | 0.320 | 0.054 | 0.077 | 0.065 | 0.078 | 0.234 | -0.212 | +0.011 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | 0.291 | 0.336 | 0.057 | 0.092 | 0.067 | 0.092 | 0.231 | -0.224 | +0.010 | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | 0.117 | 0.135 | 0.032 | 0.041 | 0.043 | 0.079 | 0.366 | -0.074 | +0.011 | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | 4.313 | 4.858 | 0.751 | 0.899 | 0.912 | 1.227 | 0.211 | -3.401 | +0.161 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | 4.542 | 4.943 | 0.789 | 0.961 | 0.950 | 1.021 | 0.209 | -3.593 | +0.160 | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | 1.767 | 2.189 | 0.405 | 0.454 | 0.565 | 0.884 | 0.320 | -1.201 | +0.161 | yes / yes | yes / yes | yes / yes |
| 1920x120 | opaque | 15.060 | 15.681 | 2.549 | 2.758 | 3.097 | 3.550 | 0.206 | -11.963 | +0.548 | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul100 | 15.884 | 16.472 | 2.699 | 3.281 | 3.238 | 5.980 | 0.204 | -12.646 | +0.539 | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul25 | 6.112 | 6.707 | 1.336 | 1.714 | 1.890 | 2.037 | 0.309 | -4.222 | +0.554 | yes / yes | yes / yes | yes / yes |
| 960x540 | opaque | 34.359 | 35.791 | 6.025 | 6.798 | 7.353 | 8.427 | 0.214 | -27.006 | +1.328 | no / no | yes / yes | yes / yes |
| 960x540 | premul100 | 36.169 | 39.015 | 6.424 | 6.959 | 7.732 | 8.688 | 0.214 | -28.437 | +1.308 | no / no | yes / yes | yes / yes |
| 960x540 | premul25 | 13.988 | 15.238 | 3.288 | 3.776 | 4.625 | 5.510 | 0.331 | -9.363 | +1.337 | yes / yes | yes / yes | yes / yes |
| 1920x1080 | opaque | 137.724 | 140.331 | 23.773 | 24.970 | 28.909 | 30.005 | 0.210 | -108.815 | +5.136 | no / no | no / no | no / no |
| 1920x1080 | premul100 | 145.235 | 147.866 | 25.366 | 26.220 | 30.397 | 33.044 | 0.209 | -114.837 | +5.032 | no / no | no / no | no / no |
| 1920x1080 | premul25 | 55.780 | 56.948 | 12.883 | 15.618 | 18.067 | 19.292 | 0.324 | -37.713 | +5.185 | no / no | yes / yes | no / no |

## Parts of the copied-source path

Table 4: `ondemand` (as found), parts of `shadow-frame-copysrc` (refresh, source, blend, copy) in ms, observed 2026-12-30; medians over
5 runs. "total" is the path's own timed total, not a sum. Ratio and differences inferred. `B_map - B_heap` is the
`shadow-frame-blend` median minus the `shadow-frame-heapsrc-blend` median.

| size | kind | refresh | source | blend | copy | total | source : refresh | source - refresh | B_map - B_heap |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.016 | 0.010 | 0.035 | 0.003 | 0.065 | 0.662 | -0.005 | 0.223 |
| 64x64 | premul100 | 0.016 | 0.010 | 0.038 | 0.003 | 0.067 | 0.665 | -0.005 | 0.234 |
| 64x64 | premul25 | 0.016 | 0.010 | 0.013 | 0.003 | 0.043 | 0.664 | -0.005 | 0.085 |
| 256x256 | opaque | 0.168 | 0.160 | 0.551 | 0.034 | 0.912 | 0.952 | -0.008 | 3.562 |
| 256x256 | premul100 | 0.168 | 0.159 | 0.589 | 0.033 | 0.949 | 0.949 | -0.009 | 3.753 |
| 256x256 | premul25 | 0.168 | 0.160 | 0.202 | 0.036 | 0.566 | 0.951 | -0.008 | 1.361 |
| 1920x120 | opaque | 0.553 | 0.552 | 1.917 | 0.073 | 3.097 | 0.999 | -0.000 | 12.515 |
| 1920x120 | premul100 | 0.553 | 0.553 | 2.054 | 0.072 | 3.233 | 1.000 | +0.000 | 13.202 |
| 1920x120 | premul25 | 0.554 | 0.552 | 0.703 | 0.078 | 1.889 | 0.996 | -0.002 | 4.769 |
| 960x540 | opaque | 1.272 | 1.305 | 4.367 | 0.410 | 7.355 | 1.025 | +0.032 | 28.304 |
| 960x540 | premul100 | 1.276 | 1.283 | 4.717 | 0.461 | 7.741 | 1.005 | +0.007 | 29.796 |
| 960x540 | premul25 | 1.282 | 1.294 | 1.621 | 0.427 | 4.627 | 1.009 | +0.012 | 10.712 |
| 1920x1080 | opaque | 5.120 | 5.185 | 17.270 | 1.321 | 28.902 | 1.013 | +0.064 | 113.965 |
| 1920x1080 | premul100 | 5.143 | 5.122 | 18.789 | 1.339 | 30.400 | 0.996 | -0.021 | 119.861 |
| 1920x1080 | premul25 | 5.107 | 5.150 | 6.495 | 1.320 | 18.075 | 1.008 | +0.043 | 42.907 |

Table 5: `performance` pinned, parts of `shadow-frame-copysrc` (refresh, source, blend, copy) in ms, observed 2026-12-30; medians over
5 runs. "total" is the path's own timed total, not a sum. Ratio and differences inferred. `B_map - B_heap` is the
`shadow-frame-blend` median minus the `shadow-frame-heapsrc-blend` median.

| size | kind | refresh | source | blend | copy | total | source : refresh | source - refresh | B_map - B_heap |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 0.016 | 0.010 | 0.035 | 0.004 | 0.065 | 0.665 | -0.005 | 0.223 |
| 64x64 | premul100 | 0.016 | 0.010 | 0.038 | 0.003 | 0.067 | 0.666 | -0.005 | 0.234 |
| 64x64 | premul25 | 0.016 | 0.010 | 0.013 | 0.004 | 0.043 | 0.663 | -0.005 | 0.085 |
| 256x256 | opaque | 0.168 | 0.159 | 0.551 | 0.033 | 0.912 | 0.950 | -0.008 | 3.561 |
| 256x256 | premul100 | 0.168 | 0.159 | 0.589 | 0.034 | 0.950 | 0.950 | -0.008 | 3.753 |
| 256x256 | premul25 | 0.168 | 0.160 | 0.202 | 0.036 | 0.565 | 0.951 | -0.008 | 1.361 |
| 1920x120 | opaque | 0.553 | 0.553 | 1.918 | 0.073 | 3.097 | 1.000 | +0.000 | 12.509 |
| 1920x120 | premul100 | 0.553 | 0.554 | 2.056 | 0.075 | 3.238 | 1.001 | +0.001 | 13.182 |
| 1920x120 | premul25 | 0.554 | 0.552 | 0.703 | 0.078 | 1.890 | 0.996 | -0.002 | 4.771 |
| 960x540 | opaque | 1.274 | 1.305 | 4.361 | 0.412 | 7.353 | 1.024 | +0.031 | 28.312 |
| 960x540 | premul100 | 1.276 | 1.282 | 4.711 | 0.461 | 7.732 | 1.005 | +0.006 | 29.789 |
| 960x540 | premul25 | 1.281 | 1.294 | 1.619 | 0.428 | 4.625 | 1.010 | +0.012 | 10.716 |
| 1920x1080 | opaque | 5.120 | 5.186 | 17.274 | 1.321 | 28.909 | 1.013 | +0.066 | 113.923 |
| 1920x1080 | premul100 | 5.143 | 5.124 | 18.792 | 1.341 | 30.397 | 0.996 | -0.020 | 119.861 |
| 1920x1080 | premul25 | 5.106 | 5.153 | 6.489 | 1.315 | 18.067 | 1.009 | +0.047 | 42.913 |

- The note's condition for S3 to beat S1, `R(U) < B_map - B_heap`, holds in all 30 rows: the source part is below the
  last column everywhere (inferred).
- `premul25` covers a quarter of the rectangle (read from the `covered=` field of the logs), and its source and refresh
  parts take as long as those of the other kinds (observed 2026-12-30): both copy the whole rectangle (inferred). So S3
  adds the same time to S2 for every kind, and the addition is a larger share of a `premul25` frame (inferred).
- All three paths time a refresh, also for `opaque`. The note says an opaque overlay needs none (design section 4.1). A
  path without it was not run: **not measured**.
- A total differs from the sum of its own parts' medians by at most 0.008 ms (inferred).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `ce96ac71dbfe`; harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 equal on host and board, as for the two scripts and the three helpers ([`binaries.sha256`](precompose-bench-copysrc-rpi5-2026-12-30/binaries.sha256), [`board.sha256`](precompose-bench-copysrc-rpi5-2026-12-30/board.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory in the session user's home; removed at the end | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 5 Model B, kernel `6.18.50+rpt-rpi-2712`; one cpufreq policy (cpu0-3), 1500000-2400000 kHz; not rebooted | observed 2026-12-30 |
| DRM device | `/dev/dri/card1` is `vc4-drm`; log header `output=1920x1080 format=XR24`; no `--output`, no mode forced | observed 2026-12-30 |
| Display client | no process held a `/dev/dri/` node in the scans before and after each set (`raw/obs-*-drm-clients.txt`, all empty). The CRTC was active with a framebuffer allocated by `fbcon`. Nothing was stopped | observed 2026-12-30 |
| First run | one short run, `--iterations 5 --sizes 64x64`, exit 0 with 39 cases, before the sets; not part of them, log not kept | observed 2026-12-30 |
| Runner | `scripts/precompose-bench-board-run.sh`, `--cpu 2 --runs 5 --interval 1`, under `taskset -c 0,1,3` so the sampler stayed off core 2; it gave the bench `taskset -c 2`. Both sets ran from [`raw/driver.sh`](precompose-bench-copysrc-rpi5-2026-12-30/raw/driver.sh), started detached (`nohup setsid`) | observed 2026-12-30 |
| Privilege | `ondemand` set as the session user; `performance` set under passwordless sudo with `--pin-governor`, and [`raw/as-user.sh`](precompose-bench-copysrc-rpi5-2026-12-30/raw/as-user.sh) drops to the session user before the bench starts | observed 2026-12-30 |
| Bench arguments | `--device /dev/dri/card1 --soc raspberrypi,5-model-b --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc`, 100 iterations (default), no `--gap-us` | observed 2026-12-30 |
| Order and length | `ondemand` 23:10:59-23:16:51 UTC, `performance` 23:16:55-23:22:47 UTC; about 70 s a run | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

### Governor, clock and temperature

Temperatures are `cpu-thermal` in °C.

| Set | governor before / during / after | clock kHz before; during; after | temperature °C before; during; after | Tag |
| --- | --- | --- | --- | --- |
| as found | ondemand / ondemand / ondemand | 2400000; 2400000 in all 347 samples; 2400000 | 49.05; 46.85-51.25; 49.05 | observed 2026-12-30 |
| pinned | ondemand / performance / ondemand | 2400000; 2400000 in all 351 samples; 2400000 | 47.95; 46.30-50.70; 47.95 | observed 2026-12-30 |

The clock before and after is one reading taken by the snapshot, which itself keeps the core busy (inferred). The pinned
set prints `PIN performance` and `RESTORE ondemand ok`; the governor read back `ondemand` after each set
([`raw/driver.log`](precompose-bench-copysrc-rpi5-2026-12-30/raw/driver.log)). `vcgencmd get_throttled` read `0x0` before and after each set (observed
2026-12-30).

## Runner verdicts and evaluation

Both sets ended with `status=ok`, `runs_ok=5`, `runs=5`, `exit=0`; `restore=not-pinned` as found and `restore=ok` pinned
(observed 2026-12-30). All 10 runs exit 0 with an empty `.err`, so the pixel checks passed (the bench fails a run whose
check fails; read from source). Each set was evaluated on its own with `precompose-bench-summary.py` (per run),
`precompose-bench-runs.py` and `precompose-frame-fit.py --refresh-hz 60`, all exit 0. Last lines of the two `runs.md`,
verbatim:

```
Verdict: OK, 5 runs, 195 cases
Verdict: OK, 5 runs, 195 cases
```

Logs and tables: [`asfound/`](precompose-bench-copysrc-rpi5-2026-12-30/asfound/runs.md) ([frame fit](precompose-bench-copysrc-rpi5-2026-12-30/asfound/frame-fit.md)),
[`performance/`](precompose-bench-copysrc-rpi5-2026-12-30/performance/runs.md) ([frame fit](precompose-bench-copysrc-rpi5-2026-12-30/performance/frame-fit.md)). The frame-fit tables' `separate sum`
columns read `n/a`: the separate paths were not run.

## Not measured

- Display: nothing was committed or shown. No presented composed frame, no commit-to-latch time.
- A frame after an idle gap (`--gap-us`), other cores, other overlay contents, the separate paths.
- Hardware counters, cache behaviour and the mapping's cache attribute.

## Left as found

The governor read back `ondemand`; no bench, runner or sampler process was left; the board temporary directory was
removed (the pinned set's output files belonged to root, so with `sudo rm -rf` on that directory); no package installed,
no module loaded, no display client stopped, no reboot, no boot, udev or DRM setting changed (observed 2026-12-30).
