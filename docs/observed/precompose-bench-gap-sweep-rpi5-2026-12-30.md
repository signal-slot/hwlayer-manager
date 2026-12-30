# precompose-bench on the Raspberry Pi 5: one-frame CPU blend after shorter idle gaps, observed 2026-12-30

`drm-harness precompose-bench --soc raspberrypi,5-model-b` on the Raspberry Pi 5 Model B (BCM2712, 4x Cortex-A76, vc4),
core 2, output 1920x1080 XR24, paths `shadow-frame` (mapped overlay source) and `shadow-frame-heapsrc` (heap overlay
source), kinds `opaque`, `premul100` and `premul25`, governor as found (`ondemand`). Gaps: back to back ("b2b"),
`--gap-us` 2000, 4000, 8000 and 16667, 5 runs per set. Plan #504, item `gap-sweep-rpi5`. It follows
[`precompose-bench-paced-rpi5-2026-12-30.md`](precompose-bench-paced-rpi5-2026-12-30.md), which is not modified.

Two sessions, in this order:

- **Session A**: sizes 960x540 and 1920x1080 only, to keep it short.
- **Session B**: the five sizes of the earlier page (64x64, 256x256, 1920x120, 960x540, 1920x1080). It was added because
  session A did not reproduce the earlier page's rise at 16667 us.

Tags: **observed 2026-12-30** (seen in these sessions; board `date -u`), **inferred** (computed or concluded here),
**read from source**, **not measured**. Board identifiers are not written here.

These figures are CPU time only. Nothing was displayed, and commit and latch are not included.
A CPU blend is not hardware composition: this is non-milestone timing and never counts toward M1, M2 or M3.

`--gap-us N` is a minimum sleep (`std::thread::sleep`) before every timed iteration (read from source:
[`tools/drm-harness/README.md`](../../tools/drm-harness/README.md)). It is **not a display-locked schedule**: the period
of an iteration is the sleep plus its own work, not 16.667 ms. The bench does **not prove the core went idle** or
lowered its clock. A compositor at 60 Hz would sleep for what is left of the period; these sets only bracket that with
fixed sleeps.

## Result

All ratios, counts and fits below are inferred from medians observed 2026-12-30. "Rises" means a median ratio to back to
back above 1.02; that threshold is this page's choice (back to back and 2000 us differ by 0.972 to 1.003, inferred).

- **Where the cost starts to rise (session B, 30 rows):**

  | gap | rows above 1.02 | which |
  |---|---|---|
  | 2000 us | 0 | none (inferred) |
  | 4000 us | 1 | 64x64 `premul25` heap (0.032 to 0.041 ms) (inferred) |
  | 8000 us | 7 | the six 256x256 rows (1.118 to 1.406), and 64x64 `premul25` heap (inferred) |
  | 16667 us | 12 | 64x64 `premul100` and `premul25`, all six 256x256 rows, 1920x120 `premul25` (1.124 to 1.412) (inferred) |

  So (inferred) on this board and in this session the rise starts between 4000 and 8000 us for 256x256, between 8000 and 16667 us
  for 1920x120 `premul25`, and not up to 16667 us for 960x540 and 1920x1080 (inferred).
- **Session A shows no rise at any gap**: all 48 paced-to-b2b ratios of its 12 rows are 0.997 to 1.009.
- **The rise depends on what ran before, not on the gap alone.** The same 960x540 and 1920x1080 cases at the same gaps
  are in both sessions and rise in neither, but they rose on the earlier page (960x540 heap `opaque` 1.380 there, 1.004
  here in session B). By inferred ratios, the earlier page had all 30 rows larger at 16667 us; session B has 12. The reason is **not
  determined**.
- A likely part of it (inferred): `ondemand` here reads `up_threshold` 50, `sampling_rate` 100000 us and
  `sampling_down_factor` 50, so after a busy group it can hold the top clock for seconds. Session A has only long
  cases (3 to 145 ms per iteration b2b, observed 2026-12-30), with busy groups between the lighter ones. `time_in_state` agrees: below
  2.4 GHz for 1.3 % of session A's 16667 us set and 20.2 % of session B's (inferred, Tables 7 and 8). The tunables of the earlier
  session were not recorded.
- **Frame period 16.667 ms** (60 Hz, inferred from the active mode on HDMI-A-1: 1920x1080, 148500 kHz, totals
  2200x1125; observed 2026-12-30,
  [`raw/obs-gap0-before-drm-state.txt`](precompose-bench-gap-sweep-rpi5-2026-12-30/raw/obs-gap0-before-drm-state.txt)).
- **By median, the gap changes no fit** in either session: a size that fits b2b fits at every gap, and one that does not
  fit stays so. By largest iteration, three session B rows move (Table 6).

## Against the frame period

In session B, by median and at every gap: `opaque` and `premul100` fit up to 1920x120 mapped and 960x540 heap;
`premul25` fits up to 960x540 mapped and 1920x1080 heap (inferred). Sizes between those tested are not measured.

Table 1: session A, one-frame blend total fits the frame period of 16.667 ms, observed 2026-12-30; fits inferred.
Cells are "median / ns_max"; b2b, gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667.

| size | kind | source | b2b | 2000 | 4000 | 8000 | 16667 |
|---|---|---|---|---|---|---|---|
| 960x540 | opaque | mapped | no / no | no / no | no / no | no / no | no / no |
| 960x540 | opaque | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 960x540 | premul100 | mapped | no / no | no / no | no / no | no / no | no / no |
| 960x540 | premul100 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 960x540 | premul25 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 960x540 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x1080 | opaque | mapped | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | opaque | heap | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul100 | mapped | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul100 | heap | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul25 | mapped | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |

## Session A: sizes 960x540 and 1920x1080

Table 2: blend path total (refresh, blend, copy), ms, observed 2026-12-30; b2b, gap_us=2000, gap_us=4000, gap_us=8000,
gap_us=16667. Each cell is "median / largest iteration": median over 5 runs of `ns_median`, largest `ns_max` of the 5.

| size | kind | source | b2b | 2000 | 4000 | 8000 | 16667 |
|---|---|---|---|---|---|---|---|
| 960x540 | opaque | mapped | 34.383 / 42.728 | 34.388 / 36.033 | 34.401 / 37.372 | 34.411 / 37.451 | 34.432 / 37.479 |
| 960x540 | opaque | heap | 6.098 / 6.908 | 6.104 / 6.685 | 6.115 / 6.941 | 6.122 / 6.516 | 6.135 / 7.726 |
| 960x540 | premul100 | mapped | 36.173 / 39.040 | 36.192 / 38.840 | 36.182 / 37.350 | 36.205 / 37.255 | 36.241 / 39.556 |
| 960x540 | premul100 | heap | 6.642 / 7.485 | 6.655 / 7.484 | 6.660 / 7.246 | 6.661 / 7.249 | 6.670 / 7.477 |
| 960x540 | premul25 | mapped | 14.001 / 14.810 | 14.022 / 14.905 | 14.038 / 14.851 | 14.030 / 14.901 | 14.050 / 15.940 |
| 960x540 | premul25 | heap | 3.335 / 4.085 | 3.340 / 3.740 | 3.345 / 3.746 | 3.357 / 3.761 | 3.366 / 4.546 |
| 1920x1080 | opaque | mapped | 137.985 / 141.170 | 138.016 / 139.009 | 137.992 / 141.877 | 137.996 / 141.280 | 138.027 / 145.229 |
| 1920x1080 | opaque | heap | 24.031 / 24.963 | 24.020 / 24.950 | 24.017 / 26.703 | 24.031 / 24.705 | 24.018 / 25.017 |
| 1920x1080 | premul100 | mapped | 145.232 / 147.981 | 145.230 / 146.264 | 145.242 / 146.599 | 145.189 / 146.082 | 145.327 / 148.087 |
| 1920x1080 | premul100 | heap | 25.912 / 26.809 | 25.895 / 28.542 | 25.870 / 26.865 | 25.866 / 26.799 | 25.868 / 27.341 |
| 1920x1080 | premul25 | mapped | 55.882 / 57.196 | 55.848 / 57.492 | 55.855 / 57.210 | 55.865 / 56.975 | 55.864 / 57.009 |
| 1920x1080 | premul25 | heap | 13.201 / 14.136 | 13.162 / 15.972 | 13.159 / 13.973 | 13.168 / 13.913 | 13.166 / 13.897 |

Table 3: session A, median total paced : b2b for the blend path, inferred from medians observed 2026-12-30;
gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667.

| size | kind | source | 2000 : b2b | 4000 : b2b | 8000 : b2b | 16667 : b2b |
|---|---|---|---|---|---|---|
| 960x540 | opaque | mapped | 1.000 | 1.001 | 1.001 | 1.001 |
| 960x540 | opaque | heap | 1.001 | 1.003 | 1.004 | 1.006 |
| 960x540 | premul100 | mapped | 1.001 | 1.000 | 1.001 | 1.002 |
| 960x540 | premul100 | heap | 1.002 | 1.003 | 1.003 | 1.004 |
| 960x540 | premul25 | mapped | 1.001 | 1.003 | 1.002 | 1.003 |
| 960x540 | premul25 | heap | 1.002 | 1.003 | 1.006 | 1.009 |
| 1920x1080 | opaque | mapped | 1.000 | 1.000 | 1.000 | 1.000 |
| 1920x1080 | opaque | heap | 1.000 | 0.999 | 1.000 | 0.999 |
| 1920x1080 | premul100 | mapped | 1.000 | 1.000 | 1.000 | 1.001 |
| 1920x1080 | premul100 | heap | 0.999 | 0.998 | 0.998 | 0.998 |
| 1920x1080 | premul25 | mapped | 0.999 | 1.000 | 1.000 | 1.000 |
| 1920x1080 | premul25 | heap | 0.997 | 0.997 | 0.997 | 0.997 |

## Session B: the five sizes of the earlier page

Table 4: blend path total (`shadow-frame`, `shadow-frame-heapsrc`), ms, observed 2026-12-30; b2b, gap_us=2000,
gap_us=4000, gap_us=8000, gap_us=16667. Cells are "median / largest iteration" as in Table 2.

| size | kind | source | b2b | 2000 | 4000 | 8000 | 16667 |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.277 / 0.302 | 0.276 / 0.354 | 0.276 / 0.334 | 0.276 / 0.284 | 0.276 / 0.334 |
| 64x64 | opaque | heap | 0.055 / 0.065 | 0.054 / 0.061 | 0.054 / 0.085 | 0.054 / 0.084 | 0.054 / 0.078 |
| 64x64 | premul100 | mapped | 0.291 / 0.439 | 0.290 / 0.370 | 0.290 / 0.374 | 0.290 / 0.390 | 0.358 / 0.392 |
| 64x64 | premul100 | heap | 0.058 / 0.085 | 0.057 / 0.084 | 0.057 / 0.092 | 0.057 / 0.087 | 0.082 / 0.089 |
| 64x64 | premul25 | mapped | 0.117 / 0.140 | 0.116 / 0.181 | 0.116 / 0.162 | 0.117 / 0.166 | 0.141 / 0.163 |
| 64x64 | premul25 | heap | 0.033 / 0.060 | 0.032 / 0.046 | 0.041 / 0.047 | 0.041 / 0.051 | 0.041 / 0.055 |
| 256x256 | opaque | mapped | 4.317 / 4.680 | 4.317 / 5.229 | 4.317 / 5.433 | 4.826 / 5.582 | 4.976 / 5.391 |
| 256x256 | opaque | heap | 0.758 / 0.804 | 0.758 / 0.810 | 0.759 / 0.802 | 1.062 / 1.179 | 1.068 / 1.201 |
| 256x256 | premul100 | mapped | 4.541 / 5.039 | 4.543 / 4.904 | 4.542 / 5.053 | 5.094 / 5.618 | 5.263 / 5.677 |
| 256x256 | premul100 | heap | 0.807 / 0.988 | 0.808 / 0.926 | 0.808 / 0.956 | 1.135 / 1.227 | 1.140 / 1.261 |
| 256x256 | premul25 | mapped | 1.767 / 4.464 | 1.767 / 4.449 | 1.767 / 2.071 | 2.029 / 2.253 | 2.095 / 2.373 |
| 256x256 | premul25 | heap | 0.412 / 0.470 | 0.412 / 0.458 | 0.413 / 0.526 | 0.541 / 0.614 | 0.570 / 0.689 |
| 1920x120 | opaque | mapped | 15.070 / 15.653 | 15.067 / 15.633 | 15.069 / 16.595 | 15.067 / 18.115 | 15.070 / 18.791 |
| 1920x120 | opaque | heap | 2.568 / 2.777 | 2.566 / 2.696 | 2.570 / 2.795 | 2.570 / 3.345 | 2.571 / 3.303 |
| 1920x120 | premul100 | mapped | 15.864 / 18.603 | 15.888 / 16.447 | 15.892 / 16.648 | 15.891 / 16.801 | 15.899 / 18.044 |
| 1920x120 | premul100 | heap | 2.749 / 3.082 | 2.746 / 3.000 | 2.756 / 3.106 | 2.746 / 3.102 | 2.754 / 3.935 |
| 1920x120 | premul25 | mapped | 6.105 / 6.644 | 6.111 / 6.691 | 6.112 / 6.520 | 6.116 / 7.152 | 6.860 / 7.499 |
| 1920x120 | premul25 | heap | 1.362 / 2.572 | 1.366 / 1.669 | 1.367 / 1.677 | 1.373 / 1.834 | 1.852 / 2.149 |
| 960x540 | opaque | mapped | 34.367 / 35.308 | 34.393 / 35.327 | 34.396 / 35.472 | 34.367 / 39.740 | 34.429 / 41.055 |
| 960x540 | opaque | heap | 6.094 / 6.639 | 6.102 / 6.559 | 6.114 / 6.948 | 6.110 / 6.875 | 6.119 / 6.578 |
| 960x540 | premul100 | mapped | 36.170 / 37.164 | 36.190 / 37.670 | 36.179 / 38.978 | 36.219 / 37.431 | 36.231 / 40.201 |
| 960x540 | premul100 | heap | 6.633 / 7.195 | 6.645 / 7.042 | 6.656 / 7.386 | 6.654 / 7.504 | 6.665 / 7.376 |
| 960x540 | premul25 | mapped | 14.019 / 16.158 | 14.015 / 16.051 | 14.002 / 14.858 | 14.025 / 14.852 | 14.035 / 16.809 |
| 960x540 | premul25 | heap | 3.326 / 3.993 | 3.332 / 3.654 | 3.337 / 3.767 | 3.338 / 3.848 | 3.359 / 4.533 |
| 1920x1080 | opaque | mapped | 137.663 / 138.890 | 137.689 / 138.703 | 137.669 / 140.287 | 137.680 / 140.310 | 137.710 / 149.683 |
| 1920x1080 | opaque | heap | 23.967 / 24.625 | 23.960 / 24.982 | 23.953 / 25.262 | 23.961 / 24.696 | 23.964 / 26.644 |
| 1920x1080 | premul100 | mapped | 145.235 / 146.500 | 145.225 / 147.824 | 145.257 / 150.052 | 145.184 / 149.335 | 145.260 / 147.769 |
| 1920x1080 | premul100 | heap | 25.816 / 26.801 | 25.804 / 28.611 | 25.795 / 28.581 | 25.803 / 26.797 | 25.812 / 26.695 |
| 1920x1080 | premul25 | mapped | 55.794 / 59.591 | 55.780 / 58.562 | 55.773 / 56.928 | 55.787 / 56.779 | 55.794 / 57.143 |
| 1920x1080 | premul25 | heap | 13.109 / 13.895 | 13.090 / 15.759 | 13.090 / 13.849 | 13.091 / 13.912 | 13.101 / 14.209 |

Table 5: session B, median total paced : b2b for the blend path, inferred from medians observed 2026-12-30;
gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667.

| size | kind | source | 2000 : b2b | 4000 : b2b | 8000 : b2b | 16667 : b2b |
|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.996 | 0.997 | 0.996 | 0.997 |
| 64x64 | opaque | heap | 0.980 | 0.981 | 0.981 | 0.984 |
| 64x64 | premul100 | mapped | 0.997 | 0.997 | 0.997 | 1.231 |
| 64x64 | premul100 | heap | 0.982 | 0.983 | 0.984 | 1.406 |
| 64x64 | premul25 | mapped | 0.992 | 0.993 | 0.999 | 1.205 |
| 64x64 | premul25 | heap | 0.972 | 1.252 | 1.261 | 1.267 |
| 256x256 | opaque | mapped | 1.000 | 1.000 | 1.118 | 1.153 |
| 256x256 | opaque | heap | 1.000 | 1.002 | 1.401 | 1.409 |
| 256x256 | premul100 | mapped | 1.000 | 1.000 | 1.122 | 1.159 |
| 256x256 | premul100 | heap | 1.000 | 1.001 | 1.406 | 1.412 |
| 256x256 | premul25 | mapped | 1.000 | 1.000 | 1.148 | 1.185 |
| 256x256 | premul25 | heap | 1.001 | 1.003 | 1.314 | 1.386 |
| 1920x120 | opaque | mapped | 1.000 | 1.000 | 1.000 | 1.000 |
| 1920x120 | opaque | heap | 0.999 | 1.001 | 1.001 | 1.001 |
| 1920x120 | premul100 | mapped | 1.001 | 1.002 | 1.002 | 1.002 |
| 1920x120 | premul100 | heap | 0.999 | 1.003 | 0.999 | 1.002 |
| 1920x120 | premul25 | mapped | 1.001 | 1.001 | 1.002 | 1.124 |
| 1920x120 | premul25 | heap | 1.003 | 1.004 | 1.008 | 1.360 |
| 960x540 | opaque | mapped | 1.001 | 1.001 | 1.000 | 1.002 |
| 960x540 | opaque | heap | 1.001 | 1.003 | 1.003 | 1.004 |
| 960x540 | premul100 | mapped | 1.001 | 1.000 | 1.001 | 1.002 |
| 960x540 | premul100 | heap | 1.002 | 1.003 | 1.003 | 1.005 |
| 960x540 | premul25 | mapped | 1.000 | 0.999 | 1.000 | 1.001 |
| 960x540 | premul25 | heap | 1.002 | 1.003 | 1.004 | 1.010 |
| 1920x1080 | opaque | mapped | 1.000 | 1.000 | 1.000 | 1.000 |
| 1920x1080 | opaque | heap | 1.000 | 0.999 | 1.000 | 1.000 |
| 1920x1080 | premul100 | mapped | 1.000 | 1.000 | 1.000 | 1.000 |
| 1920x1080 | premul100 | heap | 1.000 | 0.999 | 1.000 | 1.000 |
| 1920x1080 | premul25 | mapped | 1.000 | 1.000 | 1.000 | 1.000 |
| 1920x1080 | premul25 | heap | 0.999 | 0.999 | 0.999 | 0.999 |

Table 6: session B, one-frame blend total fits the frame period of 16.667 ms, observed 2026-12-30; fits inferred.
Cells are "median / ns_max"; b2b, gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667.

| size | kind | source | b2b | 2000 | 4000 | 8000 | 16667 |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 64x64 | opaque | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x120 | opaque | mapped | yes / yes | yes / yes | yes / yes | yes / no | yes / no |
| 1920x120 | opaque | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul100 | mapped | yes / no | yes / yes | yes / yes | yes / no | yes / no |
| 1920x120 | premul100 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul25 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 960x540 | opaque | mapped | no / no | no / no | no / no | no / no | no / no |
| 960x540 | opaque | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 960x540 | premul100 | mapped | no / no | no / no | no / no | no / no | no / no |
| 960x540 | premul100 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 960x540 | premul25 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / no |
| 960x540 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x1080 | opaque | mapped | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | opaque | heap | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul100 | mapped | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul100 | heap | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul25 | mapped | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |

A largest iteration is one of 500 and moves in both directions between sets (for example 1920x1080 `premul25` heap is
15.759 ms at 2000 us and 13.849 ms at 4000 us), so a single "no" by `ns_max` is weak (inferred).

## Sessions

| Item | Value | Tag |
| --- | --- | --- |
| Paths | `shadow-frame` and `shadow-frame-heapsrc`: refresh of a heap shadow from the base, blend into the shadow, copy back to the mapping, in one timed iteration | read from source |
| SoC temperature | `cpu-thermal` between 44.10 °C and 51.80 °C over both sessions | observed 2026-12-30 |
| Tested commit | `370c301edbb3`; no code or script change. Between the earlier page's `5bae63f30835` and this commit, `tools/` and `crates/` differ only by one test-data README | read from source |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 equal on the machine that built it and on the board ([`binaries.sha256`](precompose-bench-gap-sweep-rpi5-2026-12-30/binaries.sha256), [`board.sha256`](precompose-bench-gap-sweep-rpi5-2026-12-30/board.sha256), session B [`binaries-full.sha256`](precompose-bench-gap-sweep-rpi5-2026-12-30/binaries-full.sha256), [`board-full.sha256`](precompose-bench-gap-sweep-rpi5-2026-12-30/board-full.sha256)) | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 5 Model B, kernel `6.18.50+rpt-rpi-2712`; one cpufreq policy (cpu0-3), 1500000-2400000 kHz. It had booted a few minutes before session A; not rebooted by these sessions | observed 2026-12-30 |
| Privilege | bench, runner and sampler as the session user; passwordless sudo only in `observe.sh`, to read process descriptors and debugfs. No governor pinned | observed 2026-12-30 |
| Runner | `scripts/precompose-bench-board-run.sh --cpu 2 --runs 5 --interval 1` under `taskset -c 0,1,3`; it gave the bench `taskset -c 2`. Drivers [`raw/driver.sh`](precompose-bench-gap-sweep-rpi5-2026-12-30/raw/driver.sh) and [`raw/driver-full.sh`](precompose-bench-gap-sweep-rpi5-2026-12-30/raw/driver-full.sh), started detached (`nohup setsid`) | observed 2026-12-30 |
| Bench arguments | `--device /dev/dri/card1 --soc raspberrypi,5-model-b --sizes <list> --paths shadow-frame,shadow-frame-heapsrc [--gap-us N]`, 100 iterations (full line in each `*-meta.txt`); no `--output` | observed 2026-12-30 |
| Order | b2b, 2000, 4000, 8000, 16667 in both sessions; not repeated in another order | observed 2026-12-30 |
| Duration | one short run first (10 iterations, 8000 us, two sizes: 8 s). Session A about 25 min, session B about 32 min | observed 2026-12-30 |
| Display client | no process held a `/dev/dri/` node in the scans before and after each of the 10 sets (`raw/obs-*-drm-clients.txt`, all empty); the CRTC was active with an `fbcon` framebuffer. Nothing was stopped | observed 2026-12-30 |
| cpuidle | `current_driver` reads `none` and no state is listed, before and after every set (`raw/obs-*-cpuidle.txt`), so there are no cpuidle counters | observed 2026-12-30 |
| `ondemand` tunables | in `raw/obs-full-*-ondemand.txt`; read after session A, unchanged through session B | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

### Governor, clock, temperature and time_in_state

The governor was `ondemand` before and after every set. The clock is policy0's, which all four cores share, so the
sampler and `observe.sh` can raise it too. `vcgencmd get_throttled` read `0x0` before and after every set. Raw
`time_in_state` is in `raw/obs-*-time_in_state.txt`. All observed 2026-12-30.

Table 7: conditions of session A, b2b, gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667.

| set | governor before / after | clock kHz: before; 1 Hz samples during; after | temperature °C: before; during; after | time_in_state below 2.4 GHz (inferred) | UTC |
|---|---|---|---|---|---|
| gap0 | ondemand / ondemand | 2400000; 1 of 259 samples below 2400000, lowest 1500000; 2400000 | 47.95; 47.40-51.80; 49.60 | 0.3 % | 18:41:31-18:45:56 |
| gap2000 | ondemand / ondemand | 2400000; 0 of 274 samples below 2400000, lowest 2400000; 2400000 | 51.25; 47.40-51.80; 49.60 | 0.0 % | 18:45:57-18:50:34 |
| gap4000 | ondemand / ondemand | 2400000; 0 of 286 samples below 2400000, lowest 2400000; 2400000 | 49.60; 46.85-51.25; 47.95 | 0.0 % | 18:50:35-18:55:24 |
| gap8000 | ondemand / ondemand | 2400000; 0 of 310 samples below 2400000, lowest 2400000; 2400000 | 50.70; 46.85-50.70; 47.40 | 0.1 % | 18:55:25-19:00:38 |
| gap16667 | ondemand / ondemand | 2400000; 4 of 362 samples below 2400000, lowest 1700000; 2400000 | 49.05; 45.75-50.70; 47.40 | 1.3 % | 19:00:39-19:06:44 |

Table 8: conditions of session B, b2b, gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667.

| set | governor before / after | clock kHz: before; 1 Hz samples during; after | temperature °C: before; during; after | time_in_state below 2.4 GHz (inferred) | UTC |
|---|---|---|---|---|---|
| full-gap0 | ondemand / ondemand | 2400000; 0 of 290 samples below 2400000, lowest 2400000; 2400000 | 47.95; 47.40-50.70; 48.50 | 0.0 % | 19:08:59-19:13:53 |
| full-gap2000 | ondemand / ondemand | 2400000; 1 of 323 samples below 2400000, lowest 1600000; 2400000 | 50.70; 46.85-50.70; 49.60 | 0.2 % | 19:13:54-19:19:20 |
| full-gap4000 | ondemand / ondemand | 2400000; 5 of 353 samples below 2400000, lowest 1500000; 2400000 | 49.05; 46.30-50.70; 47.95 | 1.5 % | 19:19:21-19:25:16 |
| full-gap8000 | ondemand / ondemand | 2400000; 37 of 414 samples below 2400000, lowest 1500000; 2400000 | 49.05; 45.75-49.60; 47.40 | 9.0 % | 19:25:18-19:32:14 |
| full-gap16667 | ondemand / ondemand | 2400000; 109 of 544 samples below 2400000, lowest 1500000; 2400000 | 50.15; 44.10-51.25; 49.60 | 20.2 % | 19:32:16-19:41:23 |

## Runner verdicts and evaluation

All 10 sets ended `status=ok`, `runs_ok=5`, `runs=5`, `restore=not-pinned`, `exit=0` (`*.DONE`); all 50 runs exit 0
with an empty `.err`, so the pixel checks passed (the bench fails a run whose check fails; read from source). Each set
was evaluated on its own, never mixed with another gap, with `precompose-bench-summary.py`,
`precompose-bench-runs.py` and `precompose-frame-fit.py --refresh-hz 60`. Last line of each `runs.md`:

```
gap0: Verdict: OK, 5 runs, 48 cases
gap2000: Verdict: OK, 5 runs, 48 cases
gap4000: Verdict: OK, 5 runs, 48 cases
gap8000: Verdict: OK, 5 runs, 48 cases
gap16667: Verdict: OK, 5 runs, 48 cases
full-gap0: Verdict: OK, 5 runs, 120 cases
full-gap2000: Verdict: OK, 5 runs, 120 cases
full-gap4000: Verdict: OK, 5 runs, 120 cases
full-gap8000: Verdict: OK, 5 runs, 120 cases
full-gap16667: Verdict: OK, 5 runs, 120 cases
```

Per set: `gap*/` (session A) and `full-gap*/` (session B) in
[`precompose-bench-gap-sweep-rpi5-2026-12-30/`](precompose-bench-gap-sweep-rpi5-2026-12-30/raw/driver.log), each with
`runs.md`, `frame-fit.md`, logs and samples. The `separate sum` columns read `n/a`: the separate paths were not run.

## Not measured

- Display: nothing was committed or shown.
- Whether the core went idle during a gap, its clock at each iteration, hardware counters and cache behaviour.
- Gaps between the tested ones, a schedule locked to a display, sets in another order, other cores, `performance`.

## Left as found

The governor read `ondemand`; no bench, runner or driver process was left; both board temporary directories were
removed; no package installed, no module loaded, no reboot, no setting changed (observed 2026-12-30).
