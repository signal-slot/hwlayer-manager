# precompose-bench on the Raspberry Pi 5: one-frame CPU blend after shorter idle gaps, observed 2026-12-30

`drm-harness precompose-bench --soc raspberrypi,5-model-b` on the Raspberry Pi 5 Model B (BCM2712, 4x Cortex-A76, vc4),
core 2, output 1920x1080 XR24, sizes 64x64, 256x256, 1920x120, 960x540 and 1920x1080, paths `shadow-frame` (mapped
overlay source) and `shadow-frame-heapsrc` (heap overlay source), kinds `opaque`, `premul100` and `premul25`, governor
as found (`ondemand`). Gaps: back to back ("b2b"), `--gap-us` 2000, 4000, 8000 and 16667, 5 runs per set, one session.
Plan #504, item `gap-sweep-rpi5`. It follows
[`precompose-bench-paced-rpi5-2026-12-30.md`](precompose-bench-paced-rpi5-2026-12-30.md) ("the earlier page"), which is
not modified.

Tags: **observed 2026-12-30** (seen in this session, or on the earlier page where named; board `date -u`), **inferred**
(computed or concluded here), **read from source**, **not measured**. Board identifiers are not written here.

These figures are CPU time only. Nothing was displayed, and commit and latch are not included.
A CPU blend is not hardware composition: this is non-milestone timing and never counts toward M1, M2 or M3.

`--gap-us N` is a minimum sleep (`std::thread::sleep`) before every timed iteration (read from source:
[`tools/drm-harness/README.md`](../../tools/drm-harness/README.md)). It is **not a display-locked schedule**: the period
of an iteration is the sleep plus its own work, not 16.667 ms. The bench does **not prove the core went idle** or
lowered its clock. A compositor at 60 Hz would sleep for what is left of the period; these sets use fixed sleeps.

## Result

All ratios, counts and fits below are inferred from medians observed 2026-12-30. A row "rises" when its median total,
as a ratio to back to back, is above 1.02; the threshold is this page's choice and is applied to both pages wherever
they are compared (at 2000 us the ratios here are 0.972 to 1.003, inferred).

| gap | rows above 1.02, of 30 | which |
|---|---|---|
| 2000 us | 0 | none (inferred) |
| 4000 us | 1 | 64x64 `premul25` heap, 0.033 to 0.041 ms (inferred) |
| 8000 us | 7 | the six 256x256 rows, 1.119 to 1.407, and 64x64 `premul25` heap (inferred) |
| 16667 us | 12 | 64x64 `premul100` and `premul25` (mapped and heap), the six 256x256 rows, 1920x120 `premul25` (mapped and heap); 1.129 to 1.411 (inferred) |

- **Where the rise starts** (this board and session):
  64x64 `premul25` heap: between 2000 and 4000 us (inferred).
  The six 256x256 rows: between 4000 and 8000 us (inferred).
  The other three 64x64 `premul` rows and 1920x120 `premul25`: between 8000 and 16667 us (inferred).
  The 64x64 `opaque`, 1920x120 `opaque` and `premul100`, 960x540 and 1920x1080 rows: no rise up to 16667 us (inferred).
- **Against the earlier page at 16667 us**: 28 of its 30 rows are above 1.02, against 12 here (inferred). The 12 here are
  all among its 28. Of the 12 rows at 960x540 and 1920x1080, 10 rose on the earlier page and none rises here (inferred).
  The gap and the bench's sizes and paths were the same, so those alone do not determine the rise (inferred). The reason
  for the difference is **not determined**.
- An untested hypothesis (inferred): `ondemand` here reads `up_threshold` 50, `sampling_rate` 100000 us and
  `sampling_down_factor` 50, which could let it hold the top clock for some time after busy work.
  Observed 2026-12-30: 123 of the 544 1 Hz samples of the 16667 us set here were below 2.4 GHz, and 282 of 557 in the
  earlier page's paced `ondemand` set. The clock at each iteration was **not measured**, and the earlier page does not
  record the tunables.
- **Frame period 16.667 ms** (60 Hz, inferred from the active mode on HDMI-A-1: 1920x1080, 148500 kHz, totals
  2200x1125; observed 2026-12-30,
  [`raw/obs-gap0-before-drm-state.txt`](precompose-bench-gap-sweep-rpi5-2026-12-30/raw/obs-gap0-before-drm-state.txt)).

## Against the frame period

By median, the gap changes no fit: `opaque` and `premul100` fit up to 1920x120 mapped and 960x540 heap, and `premul25`
fits up to 960x540 mapped and 1920x1080 heap, at every gap (inferred). Sizes between those tested are not measured.

By largest iteration, three rows change (Table 3, inferred):

- 1920x120 `opaque` mapped fits only back to back (inferred).
- 1920x120 `premul100` mapped does not fit at 8000 and 16667 us (inferred).
- 960x540 `premul25` mapped does not fit at 8000 us only (inferred).

A largest iteration is one of 500, so a single "no" by `ns_max` is weak (inferred).

## Tables

Table 1: blend path total (refresh, blend, copy), ms, observed 2026-12-30; b2b, gap_us=2000, gap_us=4000, gap_us=8000,
gap_us=16667. Each cell is "median / largest iteration": median over 5 runs of `ns_median`, largest `ns_max` of the 5.

| size | kind | source | b2b | 2000 | 4000 | 8000 | 16667 |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.277 / 0.330 | 0.276 / 0.294 | 0.276 / 0.333 | 0.276 / 0.370 | 0.276 / 0.350 |
| 64x64 | opaque | heap | 0.055 / 0.068 | 0.054 / 0.062 | 0.054 / 0.060 | 0.054 / 0.062 | 0.054 / 0.093 |
| 64x64 | premul100 | mapped | 0.291 / 0.352 | 0.290 / 0.418 | 0.290 / 0.350 | 0.290 / 0.393 | 0.358 / 0.422 |
| 64x64 | premul100 | heap | 0.058 / 0.094 | 0.057 / 0.062 | 0.057 / 0.083 | 0.057 / 0.068 | 0.081 / 0.089 |
| 64x64 | premul25 | mapped | 0.117 / 0.125 | 0.116 / 0.177 | 0.116 / 0.147 | 0.118 / 0.246 | 0.141 / 0.172 |
| 64x64 | premul25 | heap | 0.033 / 0.043 | 0.032 / 0.039 | 0.041 / 0.046 | 0.041 / 0.059 | 0.041 / 0.063 |
| 256x256 | opaque | mapped | 4.316 / 4.997 | 4.317 / 4.906 | 4.318 / 5.747 | 4.828 / 5.554 | 4.976 / 5.425 |
| 256x256 | opaque | heap | 0.758 / 0.895 | 0.758 / 1.002 | 0.759 / 0.921 | 1.062 / 1.157 | 1.067 / 1.221 |
| 256x256 | premul100 | mapped | 4.541 / 5.117 | 4.543 / 5.145 | 4.543 / 5.089 | 5.096 / 5.549 | 5.263 / 5.813 |
| 256x256 | premul100 | heap | 0.807 / 0.993 | 0.808 / 0.969 | 0.808 / 0.970 | 1.136 / 1.222 | 1.140 / 1.262 |
| 256x256 | premul25 | mapped | 1.767 / 2.195 | 1.767 / 2.185 | 1.767 / 2.069 | 2.030 / 2.316 | 2.095 / 2.211 |
| 256x256 | premul25 | heap | 0.411 / 0.452 | 0.411 / 0.574 | 0.412 / 0.565 | 0.542 / 0.658 | 0.571 / 0.628 |
| 1920x120 | opaque | mapped | 15.068 / 15.718 | 15.065 / 17.528 | 15.067 / 16.938 | 15.071 / 18.542 | 15.070 / 18.829 |
| 1920x120 | opaque | heap | 2.568 / 2.745 | 2.570 / 2.725 | 2.570 / 3.032 | 2.572 / 2.928 | 2.574 / 3.301 |
| 1920x120 | premul100 | mapped | 15.862 / 16.506 | 15.888 / 16.624 | 15.885 / 16.487 | 15.893 / 18.443 | 15.894 / 18.641 |
| 1920x120 | premul100 | heap | 2.753 / 3.068 | 2.760 / 3.009 | 2.748 / 3.006 | 2.755 / 3.198 | 2.761 / 3.751 |
| 1920x120 | premul25 | mapped | 6.103 / 6.735 | 6.109 / 7.208 | 6.113 / 6.628 | 6.116 / 6.731 | 6.889 / 7.543 |
| 1920x120 | premul25 | heap | 1.364 / 1.788 | 1.368 / 1.669 | 1.367 / 1.663 | 1.372 / 1.544 | 1.853 / 2.089 |
| 960x540 | opaque | mapped | 34.382 / 35.380 | 34.382 / 35.346 | 34.375 / 37.186 | 34.397 / 37.804 | 34.393 / 39.615 |
| 960x540 | opaque | heap | 6.093 / 6.606 | 6.093 / 6.556 | 6.098 / 6.549 | 6.111 / 6.842 | 6.122 / 6.471 |
| 960x540 | premul100 | mapped | 36.188 / 37.164 | 36.192 / 37.185 | 36.191 / 38.375 | 36.190 / 38.783 | 36.233 / 39.796 |
| 960x540 | premul100 | heap | 6.634 / 7.271 | 6.637 / 7.332 | 6.650 / 9.351 | 6.659 / 7.547 | 6.661 / 8.283 |
| 960x540 | premul25 | mapped | 14.009 / 14.906 | 14.006 / 14.868 | 13.999 / 14.911 | 14.010 / 16.777 | 14.047 / 15.541 |
| 960x540 | premul25 | heap | 3.327 / 3.844 | 3.327 / 3.898 | 3.335 / 4.078 | 3.339 / 3.563 | 3.361 / 4.514 |
| 1920x1080 | opaque | mapped | 137.692 / 138.886 | 137.629 / 138.897 | 137.630 / 142.184 | 137.636 / 141.645 | 137.669 / 152.034 |
| 1920x1080 | opaque | heap | 23.960 / 24.936 | 23.965 / 24.994 | 23.961 / 26.668 | 23.959 / 24.899 | 23.962 / 25.286 |
| 1920x1080 | premul100 | mapped | 145.224 / 146.434 | 145.160 / 149.979 | 145.198 / 148.871 | 145.204 / 151.027 | 145.119 / 150.022 |
| 1920x1080 | premul100 | heap | 25.809 / 26.813 | 25.795 / 28.504 | 25.820 / 26.579 | 25.817 / 27.529 | 25.808 / 26.521 |
| 1920x1080 | premul25 | mapped | 55.784 / 58.550 | 55.787 / 58.497 | 55.787 / 58.620 | 55.769 / 58.569 | 55.792 / 58.301 |
| 1920x1080 | premul25 | heap | 13.100 / 15.754 | 13.097 / 13.922 | 13.093 / 15.694 | 13.099 / 13.891 | 13.103 / 14.324 |

Table 2: median total paced : b2b for the blend path, inferred from medians observed 2026-12-30;
gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667.

| size | kind | source | 2000 : b2b | 4000 : b2b | 8000 : b2b | 16667 : b2b |
|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.996 | 0.997 | 0.996 | 0.997 |
| 64x64 | opaque | heap | 0.982 | 0.981 | 0.982 | 0.988 |
| 64x64 | premul100 | mapped | 0.997 | 0.997 | 0.997 | 1.232 |
| 64x64 | premul100 | heap | 0.982 | 0.983 | 0.983 | 1.406 |
| 64x64 | premul25 | mapped | 0.992 | 0.993 | 1.008 | 1.205 |
| 64x64 | premul25 | heap | 0.972 | 1.249 | 1.264 | 1.265 |
| 256x256 | opaque | mapped | 1.000 | 1.001 | 1.119 | 1.153 |
| 256x256 | opaque | heap | 1.000 | 1.000 | 1.401 | 1.407 |
| 256x256 | premul100 | mapped | 1.000 | 1.000 | 1.122 | 1.159 |
| 256x256 | premul100 | heap | 1.000 | 1.001 | 1.407 | 1.411 |
| 256x256 | premul25 | mapped | 1.000 | 1.000 | 1.149 | 1.186 |
| 256x256 | premul25 | heap | 1.000 | 1.002 | 1.318 | 1.389 |
| 1920x120 | opaque | mapped | 1.000 | 1.000 | 1.000 | 1.000 |
| 1920x120 | opaque | heap | 1.001 | 1.001 | 1.002 | 1.003 |
| 1920x120 | premul100 | mapped | 1.002 | 1.001 | 1.002 | 1.002 |
| 1920x120 | premul100 | heap | 1.003 | 0.998 | 1.001 | 1.003 |
| 1920x120 | premul25 | mapped | 1.001 | 1.002 | 1.002 | 1.129 |
| 1920x120 | premul25 | heap | 1.002 | 1.002 | 1.006 | 1.358 |
| 960x540 | opaque | mapped | 1.000 | 1.000 | 1.000 | 1.000 |
| 960x540 | opaque | heap | 1.000 | 1.001 | 1.003 | 1.005 |
| 960x540 | premul100 | mapped | 1.000 | 1.000 | 1.000 | 1.001 |
| 960x540 | premul100 | heap | 1.000 | 1.002 | 1.004 | 1.004 |
| 960x540 | premul25 | mapped | 1.000 | 0.999 | 1.000 | 1.003 |
| 960x540 | premul25 | heap | 1.000 | 1.002 | 1.004 | 1.010 |
| 1920x1080 | opaque | mapped | 1.000 | 1.000 | 1.000 | 1.000 |
| 1920x1080 | opaque | heap | 1.000 | 1.000 | 1.000 | 1.000 |
| 1920x1080 | premul100 | mapped | 1.000 | 1.000 | 1.000 | 0.999 |
| 1920x1080 | premul100 | heap | 0.999 | 1.000 | 1.000 | 1.000 |
| 1920x1080 | premul25 | mapped | 1.000 | 1.000 | 1.000 | 1.000 |
| 1920x1080 | premul25 | heap | 1.000 | 0.999 | 1.000 | 1.000 |

Table 3: one-frame blend total fits the frame period of 16.667 ms, observed 2026-12-30; fits inferred.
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
| 1920x120 | opaque | mapped | yes / yes | yes / no | yes / no | yes / no | yes / no |
| 1920x120 | opaque | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul100 | mapped | yes / yes | yes / yes | yes / yes | yes / no | yes / no |
| 1920x120 | premul100 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul25 | mapped | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 960x540 | opaque | mapped | no / no | no / no | no / no | no / no | no / no |
| 960x540 | opaque | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 960x540 | premul100 | mapped | no / no | no / no | no / no | no / no | no / no |
| 960x540 | premul100 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 960x540 | premul25 | mapped | yes / yes | yes / yes | yes / yes | yes / no | yes / yes |
| 960x540 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 1920x1080 | opaque | mapped | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | opaque | heap | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul100 | mapped | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul100 | heap | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul25 | mapped | no / no | no / no | no / no | no / no | no / no |
| 1920x1080 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Paths | `shadow-frame` and `shadow-frame-heapsrc`: refresh of a heap shadow from the base, blend into the shadow, copy back to the mapping, in one timed iteration | read from source |
| SoC temperature | `cpu-thermal` between 44.65 °C and 51.80 °C | observed 2026-12-30 |
| Tested commit | `9f1e1f040118`; no code or script change. `tools/drm-harness/src/precompose.rs` and the two runner scripts are the same as at the earlier page's `5bae63f30835` | read from source |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 equal on the machine that built it and on the board ([`binaries.sha256`](precompose-bench-gap-sweep-rpi5-2026-12-30/binaries.sha256), [`board.sha256`](precompose-bench-gap-sweep-rpi5-2026-12-30/board.sha256)) | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 5 Model B, kernel `6.18.50+rpt-rpi-2712`; one cpufreq policy (cpu0-3), 1500000-2400000 kHz; up for about 3 hours at the start; not rebooted | observed 2026-12-30 |
| Power | `vcgencmd get_throttled` read `0x0` before and after every set, and the kernel log held no undervoltage line | observed 2026-12-30 |
| Privilege | bench, runner and sampler as the session user; passwordless sudo only in `observe.sh`, to read process descriptors, debugfs and the kernel log. No governor pinned | observed 2026-12-30 |
| Runner | `scripts/precompose-bench-board-run.sh --cpu 2 --runs 5 --interval 1` under `taskset -c 0,1,3`; it gave the bench `taskset -c 2`. Driver [`raw/driver.sh`](precompose-bench-gap-sweep-rpi5-2026-12-30/raw/driver.sh), started detached (`nohup setsid`) | observed 2026-12-30 |
| Bench arguments | `--device /dev/dri/card1 --soc raspberrypi,5-model-b --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc [--gap-us N]`, 100 iterations (full line in each `*-meta.txt`); no `--output` | observed 2026-12-30 |
| Order | b2b, 2000, 4000, 8000, 16667; not repeated in another order | observed 2026-12-30 |
| Before the sets | one short run (10 iterations, 8000 us, 960x540), not used here | observed 2026-12-30 |
| Display client | no process held a `/dev/dri/` node in the scans before and after each of the 5 sets (`raw/obs-*-drm-clients.txt`, all empty); the CRTC was active with an `fbcon` framebuffer. Nothing was stopped | observed 2026-12-30 |
| cpuidle | `current_driver` reads `none` and no state is listed, before and after every set (`raw/obs-*-cpuidle.txt`) | observed 2026-12-30 |
| `ondemand` tunables | the same in all 10 snapshots (`raw/obs-*-ondemand.txt`) | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

The clock is policy0's, which all four cores share, so the sampler and `observe.sh` can raise it too. Raw
`time_in_state` is in `raw/obs-*-time_in_state.txt`.

Table 4: conditions, b2b, gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667, observed 2026-12-30; the last column of
shares is inferred from `time_in_state`.

| set | governor before / after | clock kHz: before; 1 Hz samples during; after | temperature °C: before; during; after | time_in_state below 2.4 GHz (inferred) | UTC |
|---|---|---|---|---|---|
| gap0 | ondemand / ondemand | 1600000; 0 of 290 samples below 2400000; 2400000 | 48.50; 46.85-51.80; 47.95 | 0.0 % | 21:48:05-21:52:59 |
| gap2000 | ondemand / ondemand | 2400000; 2 of 323 samples below 2400000, lowest 1800000; 2400000 | 50.15; 46.30-49.60; 47.95 | 0.3 % | 21:53:01-21:58:26 |
| gap4000 | ondemand / ondemand | 2400000; 4 of 353 samples below 2400000, lowest 1500000; 2400000 | 48.50; 45.75-49.60; 48.50 | 1.1 % | 21:58:27-22:04:23 |
| gap8000 | ondemand / ondemand | 2400000; 39 of 414 samples below 2400000, lowest 1500000; 2400000 | 50.15; 45.20-49.60; 46.85 | 9.5 % | 22:04:24-22:11:21 |
| gap16667 | ondemand / ondemand | 2400000; 123 of 544 samples below 2400000, lowest 1500000; 2400000 | 49.05; 44.65-50.15; 48.50 | 22.6 % | 22:11:22-22:20:30 |

## Runner verdicts and evaluation

All 5 sets ended `status=ok`, `runs_ok=5`, `runs=5`, `restore=not-pinned`, `exit=0` (`*.DONE`); all 25 runs exit 0 with
an empty `.err`, so the pixel checks passed (the bench fails a run whose check fails; read from source). Each set was
evaluated on its own, never mixed with another gap, with `precompose-bench-summary.py`, `precompose-bench-runs.py` and
`precompose-frame-fit.py --refresh-hz 60`. Last line of each `runs.md`:

```
gap0: Verdict: OK, 5 runs, 120 cases
gap2000: Verdict: OK, 5 runs, 120 cases
gap4000: Verdict: OK, 5 runs, 120 cases
gap8000: Verdict: OK, 5 runs, 120 cases
gap16667: Verdict: OK, 5 runs, 120 cases
```

Per set, `gap*/` in
[`precompose-bench-gap-sweep-rpi5-2026-12-30/`](precompose-bench-gap-sweep-rpi5-2026-12-30/raw/driver.log), each with
`runs.md`, `frame-fit.md`, logs and samples. The `separate sum` columns read `n/a`: the separate paths were not run.

## Not measured

- Display: nothing was committed or shown.
- Whether the core went idle during a gap, its clock at each iteration, hardware counters and cache behaviour.
- Gaps between the tested ones, a schedule locked to a display, sets in another order, other cores, `performance`.

## Left as found

The governor read `ondemand`; no bench, runner or driver process was left; the board temporary directory was removed;
no package installed, no module loaded, no reboot, no setting changed (observed 2026-12-30).
