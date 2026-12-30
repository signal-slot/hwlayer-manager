# precompose-bench on the Raspberry Pi 4: one-frame cost after shorter idle gaps, observed 2026-12-30

`drm-harness precompose-bench --gap-us` on the Raspberry Pi 4 Model B (BCM2711, Cortex-A72, vc4), one core (cpu2): the
one-frame paths `shadow-frame` (mapped overlay source) and `shadow-frame-heapsrc` (cacheable heap source), each a
refresh, blend and copy in one timed iteration, at gaps 0 (back to back), 1000, 4000, 8000, 12000 and 16667 us. 5 runs
per gap, the gaps interleaved by round, under the governor as found (`ondemand`). Plan #504, item `gap-sweep-rpi4`.
It follows [`precompose-bench-paced-rpi4-2026-12-30.md`](precompose-bench-paced-rpi4-2026-12-30.md) (not modified),
which measured only gaps 0 and 16667.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios, fits,
differences and explanations computed or concluded here), **not measured**. Board identifiers are not written here.

**A gap is a minimum sleep before each timed iteration** (timer slack and wake-up add to it, read from source). **It
does not prove that the core went idle** or lowered its clock. It is not a display-locked schedule. **`--output
1920x1080` gives full-size buffers on a 1080x1080 sink, not a displayed frame**: the bench commits nothing (read from
source). This is CPU time only. A CPU blend is not hardware composition: this is a non-milestone timing on dumb buffers
and it never counts toward M1, M2 or M3.

## Summary

All statements here are inferred from medians and largest iterations observed 2026-12-30.

- **Under the task's criterion the onset is at the smallest tested gap, 1000 us, for most rows.** The gap-0 spread of the
  five run medians is often well under 1 %, so differences of 0.1 % leave it. Some rows leave it downwards (Table B).
- **Rises of more than 2 %** (this page's own threshold) are seen only at 64x64 and 256x256. At 1000 us: 64x64 `opaque`
  heap, 64x64 `premul100` heap, 64x64 `premul25` mapped and 256x256 `premul25` heap, by 2 to 6 %. At 8000 us: 256x256
  `opaque` heap (1.029, then 1.016 at 12000 and 1.027 at 16667, so not a clean step). At 16667 us: 256x256 `premul25`
  mapped, 1.367, after 1.010 at 12000.
- **1920x120 and 960x540 medians stay within 0.988 to 1.017 of gap 0** at every gap.
- **Slow runs appear with longer gaps.** Rows whose run-to-run spread exceeds 10 %: none at 0, 1000 and 4000 us, 2 at
  8000, 6 at 12000 and 8 at 16667 (of 24 each; Table E). Largest iterations of 64x64 and 256x256 rise by 1.5 times or
  more in some rows from 8000 us (Table C).
- **The earlier page's large rise at 64x64 did not reproduce.** 64x64 `premul25` with a heap source was 2.313 times
  gap 0 there at 16667 us, and is 0.972 here. 256x256 `premul25` heap agrees (1.093 there, 1.094 here), and 256x256
  `premul25` mapped is larger here (1.022 there, 1.367 here). The binary is the same (equal sha256). The size list is
  not: 1920x1080 is left out here, so each case follows a different history. Whether that is the cause is **not determined**.
- **No fit changes** at any gap, by median or by largest iteration (Table D). The closest case is 256x256 `opaque`
  mapped: largest iteration 16.590 ms at 8000 us, 0.077 ms inside the period.

Frame period: 16.667 ms, a hypothetical 1920x1080 at 60 Hz (inferred).
By median, at every gap, the sizes that fit are: `opaque` and `premul100` up to 256x256 mapped and 960x540 heap;
`premul25` up to 1920x120 mapped and 960x540 heap (inferred). Sizes between those tested are not measured.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `a9f3a196` (tip of `main` in the task's clone; a fetch from the remote failed, so a newer tip is not ruled out); harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; its sha256 equals the paced page's, and host and board copies match ([`raw/binaries.sha256`](precompose-bench-gap-sweep-rpi4-2026-12-30/raw/binaries.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory in the session user's home (on disk), removed at the end | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 4 Model B Rev 1.4, `Linux 6.12.62+rpt-rpi-v8`; not rebooted | observed 2026-12-30 |
| DRM device and sink | `/dev/dri/card1`; first HDMI mode in sysfs 1080x1080 | observed 2026-12-30 |
| Command | `taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,4-model-b --output 1920x1080 --sizes 64x64,256x256,1920x120,960x540 --paths shadow-frame,shadow-frame-heapsrc [--gap-us N]`, 100 iterations, all three kinds | observed 2026-12-30 |
| Runner | `precompose-bench-board-run.sh --runs 1 --cpu 2 --interval 0.2` once per run, without `--pin-governor`; the runner and its sampler on cpu0 | observed 2026-12-30 |
| Order | 30 runs, one per gap in each of 5 rounds, the order changing by round ([`raw/drive.sh.txt`](precompose-bench-gap-sweep-rpi4-2026-12-30/raw/drive.sh.txt), [`raw/progress.txt`](precompose-bench-gap-sweep-rpi4-2026-12-30/raw/progress.txt)), started detached with `nohup setsid`; ended 22:43:19 UTC | observed 2026-12-30 |
| Results | 30 of 30 runs `status=ok`, `runs_ok=1`, exit 0, every `.err` empty. The bench exits non-zero when its pixel check fails (read from source), so every case passed it (inferred) | observed 2026-12-30 |
| Display client | none before and after every run (`pgrep -x` for weston, labwc, wayfire, Xorg, Xwayland, sway, cage, kwin_wayland, gnome-shell, lightdm, drm-harness); not scanned during a run. Nothing was stopped | observed 2026-12-30 |
| Idle states | cpuidle driver `none`, no `cpu2/cpuidle` directory | observed 2026-12-30 |
| Mapping attribute | mapping attribute: not measured | not measured |

## Governor, clock, temperature and throttling

The governor was `ondemand` before and after every run; its file is `-rw-r--r-- root` and `sudo` was not used.
`ondemand` settings read: `up_threshold` 50, `sampling_rate` 100000, `sampling_down_factor` 50 (observed 2026-12-30).
`scaling_cur_freq` read 1800000 kHz and `get_throttled` `0x0` before and after every run of every gap (observed
2026-12-30). The `performance` governor was not measured. Table G has the clock during the runs and the temperatures.

Clock samples below the top clock first show at 4000 us and grow with the gap. That this explains the slow runs and
larger iterations is **inferred**: the clock of a single iteration was not measured, a 0.2 s sample misses short changes,
and all cores share one cpufreq policy.

## Tables

"Median" is the median of the 5 runs' `ns_median`; "largest" is the largest `ns_max` of the 5 runs (one iteration of
500). Columns headed by a number are gaps in us. "Outside the spread" means the median of a gap is below the lowest or
above the highest of the five gap-0 run medians.

Table A: one-frame shadow blend total, median / largest iteration in ms, gap 0 and gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-30.

| size | kind | source | shadow-frame blend, gap 0 | gap_us=1000 | gap_us=4000 | gap_us=8000 | gap_us=12000 | gap_us=16667 |
|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.646 / 1.075 | 0.648 / 0.991 | 0.649 / 1.469 | 0.649 / 0.827 | 0.650 / 1.362 | 0.651 / 1.131 |
| 64x64 | opaque | heap | 0.113 / 0.179 | 0.117 / 0.186 | 0.117 / 0.169 | 0.117 / 0.195 | 0.118 / 0.357 | 0.119 / 0.388 |
| 64x64 | premul100 | mapped | 0.687 / 0.923 | 0.690 / 1.129 | 0.691 / 1.139 | 0.701 / 1.753 | 0.692 / 1.372 | 0.692 / 1.480 |
| 64x64 | premul100 | heap | 0.118 / 0.167 | 0.125 / 0.223 | 0.125 / 0.161 | 0.125 / 0.318 | 0.126 / 0.386 | 0.127 / 0.426 |
| 64x64 | premul25 | mapped | 0.272 / 0.322 | 0.278 / 0.452 | 0.279 / 0.365 | 0.279 / 0.545 | 0.280 / 0.793 | 0.281 / 0.652 |
| 64x64 | premul25 | heap | 0.066 / 0.108 | 0.062 / 0.079 | 0.062 / 0.108 | 0.063 / 0.185 | 0.063 / 0.132 | 0.064 / 0.457 |
| 256x256 | opaque | mapped | 10.312 / 14.415 | 10.274 / 11.361 | 10.280 / 14.297 | 10.282 / 16.590 | 10.291 / 16.577 | 10.306 / 16.381 |
| 256x256 | opaque | heap | 1.777 / 2.508 | 1.805 / 2.398 | 1.786 / 2.369 | 1.828 / 4.202 | 1.805 / 4.048 | 1.826 / 4.191 |
| 256x256 | premul100 | mapped | 10.935 / 11.997 | 10.958 / 12.341 | 10.963 / 16.428 | 10.962 / 15.591 | 10.965 / 16.322 | 10.985 / 16.157 |
| 256x256 | premul100 | heap | 1.917 / 2.599 | 1.891 / 2.594 | 1.895 / 2.481 | 1.905 / 4.020 | 1.918 / 3.975 | 1.922 / 2.421 |
| 256x256 | premul25 | mapped | 4.371 / 5.069 | 4.387 / 5.464 | 4.392 / 5.835 | 4.395 / 5.698 | 4.415 / 6.671 | 5.976 / 7.515 |
| 256x256 | premul25 | heap | 0.971 / 1.504 | 1.023 / 1.549 | 1.026 / 1.560 | 1.048 / 2.262 | 1.045 / 2.529 | 1.062 / 2.910 |
| 1920x120 | opaque | mapped | 36.485 / 42.075 | 36.503 / 41.159 | 36.496 / 42.326 | 36.521 / 45.345 | 36.541 / 45.090 | 36.539 / 44.537 |
| 1920x120 | opaque | heap | 6.247 / 7.757 | 6.266 / 7.706 | 6.289 / 8.511 | 6.277 / 7.731 | 6.304 / 10.197 | 6.320 / 7.838 |
| 1920x120 | premul100 | mapped | 38.768 / 43.673 | 38.781 / 44.468 | 38.763 / 44.263 | 38.775 / 45.221 | 38.771 / 40.626 | 38.827 / 42.796 |
| 1920x120 | premul100 | heap | 7.137 / 8.594 | 7.052 / 8.435 | 7.094 / 8.359 | 7.064 / 9.214 | 7.061 / 8.465 | 7.108 / 8.414 |
| 1920x120 | premul25 | mapped | 15.471 / 17.988 | 15.540 / 18.033 | 15.524 / 22.021 | 15.521 / 17.397 | 15.544 / 17.376 | 15.539 / 21.791 |
| 1920x120 | premul25 | heap | 3.721 / 5.516 | 3.763 / 5.262 | 3.769 / 5.391 | 3.760 / 5.572 | 3.757 / 5.595 | 3.762 / 6.480 |
| 960x540 | opaque | mapped | 82.723 / 89.479 | 82.806 / 90.999 | 82.781 / 89.562 | 82.753 / 89.455 | 82.834 / 95.296 | 82.781 / 91.089 |
| 960x540 | opaque | heap | 14.504 / 17.103 | 14.573 / 17.436 | 14.543 / 16.973 | 14.561 / 18.581 | 14.588 / 16.943 | 14.618 / 18.576 |
| 960x540 | premul100 | mapped | 87.916 / 94.176 | 87.880 / 94.137 | 87.849 / 95.114 | 87.841 / 96.576 | 87.793 / 95.231 | 87.814 / 94.162 |
| 960x540 | premul100 | heap | 16.100 / 19.440 | 15.979 / 18.563 | 16.041 / 18.824 | 15.987 / 22.214 | 15.977 / 18.941 | 15.946 / 22.443 |
| 960x540 | premul25 | mapped | 35.433 / 42.063 | 35.295 / 41.686 | 35.284 / 38.594 | 35.268 / 38.589 | 35.286 / 40.656 | 35.286 / 42.608 |
| 960x540 | premul25 | heap | 8.678 / 14.118 | 8.826 / 12.956 | 8.826 / 11.878 | 8.812 / 11.400 | 8.819 / 11.528 | 8.821 / 13.151 |

Table B: ratio of the median one-frame blend total to gap 0, for gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-30; ratios and last two columns inferred. `*` marks a median outside the min to max of the five gap-0 run medians.

| size | kind | source | gap 0 spread (min-max ms) | 1000 | 4000 | 8000 | 12000 | 16667 | smallest gap outside the gap-0 spread | smallest gap above it by more than 2 % |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.622-0.647 | 1.004 * | 1.004 * | 1.005 * | 1.007 * | 1.008 * | 1000 (above) | none |
| 64x64 | opaque | heap | 0.108-0.115 | 1.032 * | 1.031 * | 1.032 * | 1.046 * | 1.052 * | 1000 (above) | 1000 |
| 64x64 | premul100 | mapped | 0.661-0.687 | 1.004 * | 1.005 * | 1.020 * | 1.007 * | 1.008 * | 1000 (above) | none |
| 64x64 | premul100 | heap | 0.117-0.118 | 1.059 * | 1.060 * | 1.058 * | 1.066 * | 1.078 * | 1000 (above) | 1000 |
| 64x64 | premul25 | mapped | 0.263-0.272 | 1.023 * | 1.024 * | 1.024 * | 1.030 * | 1.032 * | 1000 (above) | 1000 |
| 64x64 | premul25 | heap | 0.061-0.067 | 0.946 | 0.949 | 0.953 | 0.954 | 0.972 | none | none |
| 256x256 | opaque | mapped | 9.984-10.320 | 0.996 | 0.997 | 0.997 | 0.998 | 0.999 | none | none |
| 256x256 | opaque | heap | 1.766-1.807 | 1.016 | 1.005 | 1.029 * | 1.016 | 1.027 * | 8000 (above) | 8000 |
| 256x256 | premul100 | mapped | 10.612-10.949 | 1.002 * | 1.003 * | 1.002 * | 1.003 * | 1.005 * | 1000 (above) | none |
| 256x256 | premul100 | heap | 1.905-1.934 | 0.987 * | 0.989 * | 0.994 * | 1.001 | 1.003 | 1000 (below) | none |
| 256x256 | premul25 | mapped | 4.370-4.372 | 1.003 * | 1.005 * | 1.005 * | 1.010 * | 1.367 * | 1000 (above) | 16667 |
| 256x256 | premul25 | heap | 0.967-0.975 | 1.054 * | 1.058 * | 1.079 * | 1.077 * | 1.094 * | 1000 (above) | 1000 |
| 1920x120 | opaque | mapped | 36.443-36.503 | 1.000 * | 1.000 | 1.001 * | 1.002 * | 1.001 * | 1000 (above) | none |
| 1920x120 | opaque | heap | 6.220-6.262 | 1.003 * | 1.007 * | 1.005 * | 1.009 * | 1.012 * | 1000 (above) | none |
| 1920x120 | premul100 | mapped | 38.715-38.798 | 1.000 | 1.000 | 1.000 | 1.000 | 1.002 * | 16667 (above) | none |
| 1920x120 | premul100 | heap | 7.071-7.181 | 0.988 * | 0.994 | 0.990 * | 0.989 * | 0.996 | 1000 (below) | none |
| 1920x120 | premul25 | mapped | 15.455-15.500 | 1.004 * | 1.003 * | 1.003 * | 1.005 * | 1.004 * | 1000 (above) | none |
| 1920x120 | premul25 | heap | 3.695-3.799 | 1.011 | 1.013 | 1.010 | 1.010 | 1.011 | none | none |
| 960x540 | opaque | mapped | 82.709-82.802 | 1.001 * | 1.001 | 1.000 | 1.001 * | 1.001 | 1000 (above) | none |
| 960x540 | opaque | heap | 14.491-14.566 | 1.005 * | 1.003 | 1.004 | 1.006 * | 1.008 * | 1000 (above) | none |
| 960x540 | premul100 | mapped | 87.815-87.939 | 1.000 | 0.999 | 0.999 | 0.999 * | 0.999 * | 12000 (below) | none |
| 960x540 | premul100 | heap | 16.086-16.188 | 0.992 * | 0.996 * | 0.993 * | 0.992 * | 0.990 * | 1000 (below) | none |
| 960x540 | premul25 | mapped | 35.390-37.020 | 0.996 * | 0.996 * | 0.995 * | 0.996 * | 0.996 * | 1000 (below) | none |
| 960x540 | premul25 | heap | 8.642-8.954 | 1.017 | 1.017 | 1.015 | 1.016 | 1.017 | none | none |

Table C: ratio of the largest iteration to gap 0 (largest of 500 per cell), one-frame blend total, gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-30; ratios inferred.

| size | kind | source | 1000 | 4000 | 8000 | 12000 | 16667 |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.92 | 1.37 | 0.77 | 1.27 | 1.05 |
| 64x64 | opaque | heap | 1.04 | 0.94 | 1.09 | 2.00 | 2.17 |
| 64x64 | premul100 | mapped | 1.22 | 1.23 | 1.90 | 1.49 | 1.60 |
| 64x64 | premul100 | heap | 1.33 | 0.96 | 1.90 | 2.31 | 2.54 |
| 64x64 | premul25 | mapped | 1.41 | 1.13 | 1.69 | 2.46 | 2.03 |
| 64x64 | premul25 | heap | 0.73 | 0.99 | 1.71 | 1.22 | 4.22 |
| 256x256 | opaque | mapped | 0.79 | 0.99 | 1.15 | 1.15 | 1.14 |
| 256x256 | opaque | heap | 0.96 | 0.94 | 1.68 | 1.61 | 1.67 |
| 256x256 | premul100 | mapped | 1.03 | 1.37 | 1.30 | 1.36 | 1.35 |
| 256x256 | premul100 | heap | 1.00 | 0.95 | 1.55 | 1.53 | 0.93 |
| 256x256 | premul25 | mapped | 1.08 | 1.15 | 1.12 | 1.32 | 1.48 |
| 256x256 | premul25 | heap | 1.03 | 1.04 | 1.50 | 1.68 | 1.94 |
| 1920x120 | opaque | mapped | 0.98 | 1.01 | 1.08 | 1.07 | 1.06 |
| 1920x120 | opaque | heap | 0.99 | 1.10 | 1.00 | 1.31 | 1.01 |
| 1920x120 | premul100 | mapped | 1.02 | 1.01 | 1.04 | 0.93 | 0.98 |
| 1920x120 | premul100 | heap | 0.98 | 0.97 | 1.07 | 0.99 | 0.98 |
| 1920x120 | premul25 | mapped | 1.00 | 1.22 | 0.97 | 0.97 | 1.21 |
| 1920x120 | premul25 | heap | 0.95 | 0.98 | 1.01 | 1.01 | 1.17 |
| 960x540 | opaque | mapped | 1.02 | 1.00 | 1.00 | 1.07 | 1.02 |
| 960x540 | opaque | heap | 1.02 | 0.99 | 1.09 | 0.99 | 1.09 |
| 960x540 | premul100 | mapped | 1.00 | 1.01 | 1.03 | 1.01 | 1.00 |
| 960x540 | premul100 | heap | 0.95 | 0.97 | 1.14 | 0.97 | 1.15 |
| 960x540 | premul25 | mapped | 0.99 | 0.92 | 0.92 | 0.97 | 1.01 |
| 960x540 | premul25 | heap | 0.92 | 0.84 | 0.81 | 0.82 | 0.93 |

Table D: fit of the one-frame blend total in the frame period 16.667 ms as median / largest iteration, gap 0 and gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-30; fits inferred.

| size | kind | source | gap 0 | 1000 | 4000 | 8000 | 12000 | 16667 |
|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 64x64 | opaque | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x120 | opaque | mapped | no / no | no / no | no / no | no / no | no / no | no / no |
| 1920x120 | opaque | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul100 | mapped | no / no | no / no | no / no | no / no | no / no | no / no |
| 1920x120 | premul100 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul25 | mapped | yes / no | yes / no | yes / no | yes / no | yes / no | yes / no |
| 1920x120 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 960x540 | opaque | mapped | no / no | no / no | no / no | no / no | no / no | no / no |
| 960x540 | opaque | heap | yes / no | yes / no | yes / no | yes / no | yes / no | yes / no |
| 960x540 | premul100 | mapped | no / no | no / no | no / no | no / no | no / no | no / no |
| 960x540 | premul100 | heap | yes / no | yes / no | yes / no | yes / no | yes / no | yes / no |
| 960x540 | premul25 | mapped | no / no | no / no | no / no | no / no | no / no | no / no |
| 960x540 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |

Table E: the five per-run medians in ms of one-frame blend totals whose spread ((max - min) / median) exceeds 10 %, by gap: gap 0, gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-30.

| case | gap | run 1 | run 2 | run 3 | run 4 | run 5 |
|---|---|---|---|---|---|---|
| 64x64-opaque (heap) | 12000 | 0.118 | 0.118 | 0.117 | 0.119 | 0.135 |
| 64x64-opaque (heap) | 16667 | 0.119 | 0.119 | 0.275 | 0.118 | 0.119 |
| 64x64-premul100 (mapped) | 8000 | 0.701 | 1.050 | 0.691 | 1.068 | 0.691 |
| 64x64-premul100 (mapped) | 12000 | 1.138 | 0.691 | 0.691 | 0.692 | 0.692 |
| 64x64-premul100 (mapped) | 16667 | 0.693 | 0.692 | 1.146 | 0.692 | 0.692 |
| 64x64-premul100 (heap) | 12000 | 0.125 | 0.126 | 0.126 | 0.293 | 0.127 |
| 64x64-premul100 (heap) | 16667 | 0.127 | 0.127 | 0.127 | 0.290 | 0.126 |
| 64x64-premul25 (mapped) | 12000 | 0.280 | 0.281 | 0.423 | 0.278 | 0.280 |
| 64x64-premul25 (mapped) | 16667 | 0.280 | 0.466 | 0.280 | 0.281 | 0.281 |
| 256x256-opaque (heap) | 12000 | 1.814 | 1.805 | 1.795 | 3.288 | 1.799 |
| 256x256-opaque (heap) | 16667 | 1.826 | 3.638 | 1.810 | 1.804 | 3.606 |
| 256x256-premul100 (heap) | 8000 | 1.905 | 1.897 | 1.900 | 1.911 | 3.192 |
| 256x256-premul100 (heap) | 12000 | 3.464 | 1.918 | 1.910 | 1.937 | 1.918 |
| 256x256-premul25 (mapped) | 16667 | 5.889 | 6.194 | 5.976 | 4.410 | 6.176 |
| 256x256-premul25 (heap) | 16667 | 1.056 | 1.062 | 1.062 | 1.795 | 1.054 |
| 1920x120-premul25 (heap) | 16667 | 3.742 | 3.762 | 3.764 | 5.890 | 3.752 |

Table F: part medians (refresh, blend, copy) of the shadow-frame blend paths over gap 0, lowest to highest over kinds and sources, gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-30; ratios inferred.

| size | part | 1000 | 4000 | 8000 | 12000 | 16667 |
|---|---|---|---|---|---|---|
| 64x64 | refresh | 0.892 to 1.217 | 0.895 to 1.222 | 0.896 to 1.217 | 0.897 to 1.241 | 0.904 to 1.259 |
| 64x64 | blend | 1.000 to 1.011 | 1.000 to 1.010 | 1.001 to 1.018 | 1.001 to 1.020 | 1.001 to 1.046 |
| 64x64 | copy | 1.000 to 1.007 | 1.007 to 1.021 | 1.004 to 1.042 | 1.017 to 1.046 | 1.021 to 1.080 |
| 256x256 | refresh | 0.911 to 1.098 | 0.912 to 1.099 | 0.917 to 1.115 | 0.920 to 1.112 | 0.925 to 1.445 |
| 256x256 | blend | 1.001 to 1.011 | 0.989 to 1.012 | 1.001 to 1.016 | 0.993 to 1.023 | 1.002 to 1.337 |
| 256x256 | copy | 1.005 to 1.042 | 1.022 to 1.057 | 1.027 to 1.163 | 1.027 to 1.137 | 1.051 to 1.727 |
| 1920x120 | refresh | 1.010 to 1.024 | 1.009 to 1.020 | 1.014 to 1.022 | 1.018 to 1.029 | 1.026 to 1.044 |
| 1920x120 | blend | 0.984 to 1.002 | 0.991 to 1.007 | 0.980 to 1.002 | 0.980 to 1.002 | 0.983 to 1.001 |
| 1920x120 | copy | 0.965 to 1.037 | 0.951 to 1.020 | 0.982 to 1.036 | 0.979 to 1.048 | 0.981 to 1.034 |
| 960x540 | refresh | 0.978 to 1.027 | 0.978 to 1.028 | 0.982 to 1.030 | 0.984 to 1.032 | 0.984 to 1.036 |
| 960x540 | blend | 0.997 to 1.010 | 0.999 to 1.009 | 0.996 to 1.003 | 0.995 to 1.003 | 0.993 to 1.004 |
| 960x540 | copy | 0.979 to 1.018 | 0.987 to 1.021 | 0.983 to 1.025 | 0.987 to 1.026 | 0.976 to 1.027 |

Table G: clock, temperature and throttle flags over the five blend runs of each gap: gap 0, gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-30; percentages computed (inferred).

| gap | samples (0.2 s) below 1800000 kHz | time_in_state below 1800000 kHz | temperature min / median / max (°C) | temperature before runs 1-5 (°C) | temperature after runs 1-5 (°C) |
|---|---|---|---|---|---|
| 0 | 0 of 993 | 0.00 % | 66.2 / 76.9 / 80.3 | 66.7, 77.9, 76.4, 77.9, 76.4 | 71.6, 77.4, 77.4, 78.9, 77.9 |
| 1000 | 0 of 1056 | 0.00 % | 69.1 / 76.9 / 79.4 | 70.6, 76.9, 77.4, 79.4, 77.9 | 72.1, 76.4, 77.4, 77.9, 77.4 |
| 4000 | 2 of 1233 (1100000 to 1100000 kHz) | 0.16 % | 70.6 / 76.4 / 78.9 | 73.0, 76.0, 77.9, 77.4, 78.9 | 74.0, 76.0, 77.9, 76.9, 76.9 |
| 8000 | 31 of 1469 (600000 to 1100000 kHz) | 2.19 % | 71.1 / 76.0 / 79.4 | 74.0, 75.5, 76.9, 77.4, 78.4 | 74.0, 76.0, 77.9, 77.4, 78.4 |
| 12000 | 50 of 1704 (600000 to 1200000 kHz) | 2.89 % | 71.6 / 76.0 / 78.9 | 74.0, 75.0, 77.9, 77.4, 77.9 | 74.0, 75.5, 76.0, 76.9, 77.4 |
| 16667 | 123 of 1980 (600000 to 1200000 kHz) | 6.03 % | 71.6 / 75.5 / 80.3 | 73.0, 74.5, 77.9, 79.4, 78.4 | 74.5, 74.5, 75.5, 77.9, 77.4 |

## Verdict lines

Printed by the scripts over the logs of this page (observed 2026-12-30):

- `scripts/precompose-bench-runs.py`, each gap (`bench-g0-runs.txt` to `bench-g16667-runs.txt`):
  `Verdict: OK, 5 runs, 96 cases` (6 times).
- `scripts/precompose-bench-summary.py`, each of the 30 logs (`bench-summary-verdicts.txt`):
  `Verdict: OK, 96 cases parsed from a well-formed v1 log; timings only, not a display result.`

## Logs

In [`precompose-bench-gap-sweep-rpi4-2026-12-30/`](precompose-bench-gap-sweep-rpi4-2026-12-30/):
`bench-g<gap>-run<1..5>.log` (driver label `g<gap>-r<N>` is run N); per gap `-runs.txt` and `-frame-fit.txt`
(`precompose-frame-fit.py --refresh-hz 60`; its separate-sum columns read `n/a` because the separate paths were not run);
and `raw/`: per gap `-conditions.txt` (driver state lines with `time_in_state`, the runner's meta, `.DONE` and snapshot
files) and `-samples.txt` (clock and temperature samples). Logs with different gaps were never combined.

## Not measured

The `performance` governor; gaps below 1000 us other than 0, and between the tested gaps; a display-locked schedule; the
clock of a single iteration; idle-state entry or exit; 1920x1080 overlays; anything shown on the display; commit to
latch; the mapping's cache attribute; the separate shadow paths when paced; other cores.

## Left as found

Governor `ondemand` (never changed); `get_throttled` `0x0`; no `drm-harness`, runner or driver process left; the
temporary directory removed; system state `running`, no failed unit; no package or module installed, no display client
stopped, no reboot (observed 2026-12-30).
