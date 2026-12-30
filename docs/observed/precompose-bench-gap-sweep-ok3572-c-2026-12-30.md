# precompose-bench on the OK3572-C, one-frame cost after shorter idle gaps on an A73 and an A53 core, observed 2026-12-30

`drm-harness precompose-bench --gap-us` on the Forlinx OK3572-C (RK3572): the one-frame paths `shadow-frame` (mapped
overlay source) and `shadow-frame-heapsrc` (cacheable heap source), each a refresh, blend and copy in one timed
iteration, under the default governor as found (`schedutil`). Five sets per core, 5 runs per set: back to back,
gap_us=2000, gap_us=4000, gap_us=8000 and gap_us=16667, all in one session. One Cortex-A73 core (cpu6) first, then one
Cortex-A53 core (cpu0). Sizes 960x540 and 1920x1080. Plan #504, item `gap-sweep-ok3572`. Build, method and cores follow
[`precompose-bench-paced-ok3572-c-2026-12-30.md`](precompose-bench-paced-ok3572-c-2026-12-30.md) (not modified).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**.

**`--gap-us` is a minimum sleep before each iteration, not a display-locked schedule**: the start of an iteration has no
relation to vblank, and timer slack and wake-up add to the sleep (read from source). **The bench does not prove that the
core went idle** during the sleep, and this board exposes no idle state to show it. **This is CPU time only.** Nothing
was committed or displayed; commit and latch are not included. These are non-milestone timings of a CPU blend, which is
not hardware composition, and this page never counts toward M1, M2 or M3.

## Summary

The frame period is 16.667 ms (HDMI-A-1 1920x1080 at 60 Hz, pixel clock 148500 kHz over 2200 x 1125, observed
2026-12-30). Everything below in this section is inferred from observed medians and largest iterations.

- **A73, where the cost starts to rise** (median at least 3 % above back to back, the five runs not overlapping):
  - 960x540 `premul25`, heap source: at **gap_us=8000** (8.634 to 9.064 ms, 1.050 times; blend part 1.09), and 1.371
    times at gap_us=16667 (11.840 ms);
  - 960x540 `opaque` and `premul100`, heap source: only at **gap_us=16667** (1.067 and 1.063 times); at gap_us=8000
    they are within 1.004 times;
  - 960x540 mapped source and all of 1920x1080: at none of the gaps.
- **The gap_us=16667 reference agrees with the paced page** on these three A73 heap cases (1.061, 1.060 and 1.367 there).
- **A53: no rise at any gap** for these sizes (medians 0.993 to 1.005 times back to back). All its totals here are
  22 ms or more. The paced page saw the A53 slow down only at smaller sizes, which were not run here.
- **Fits are the same at gap_us=2000, 4000 and 8000 as back to back**, on both cores, by median and by largest
  iteration. Only gap_us=16667 changes a fit, both on the A73 at 960x540 with a heap source: `opaque` by the largest
  iteration (16.102 to 18.381 ms) and `premul100` by the median (15.965 to 16.966 ms).
- **What this means for a 60 Hz compositor** (not measured as such): it sleeps for at most the period less its work. On
  the A73, after 15.6 to 16.0 ms of work (960x540 heap `opaque` and `premul100`) about 1 ms or less is left, and no
  rise was seen at gap_us=2000. After 8.6 ms of work (`premul25` heap) about 8 ms is left, where this session saw about
  0.4 ms more, and the total still fits.

| size | kind | source (one-frame shadow blend) | A73 cpu6: fits (median, largest) back to back and up to gap_us=8000 | A53 cpu0: the same |
|---|---|---|---|---|
| 960x540 | all three | mapped | no, no | no, no |
| 960x540 | opaque | heap | yes, yes | no, no |
| 960x540 | premul100 | heap | yes, no | no, no |
| 960x540 | premul25 | heap | yes, yes | no, no |
| 1920x1080 | all three | mapped and heap | no, no | no, no |

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `6e2ab856` (the task clone's `main` tip; a fetch from the remote failed, so a newer remote tip was not checked) | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `73fa61471501a11508d1977b548d1a64317562f0b2ed89afe7d826287420d4d0`, equal on host and board, and the same as on the paced page | observed 2026-12-30 |
| Scripts | `precompose-bench-board-run.sh` sha256 `7c9978d14b056bf9149f5c0b5db288bc350c0ae18d89b2bdede164d4b116ee8a`; `precompose-board-conditions.sh` sha256 `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f` (both as on the paced page) | observed 2026-12-30 |
| Board / kernel | OK3572-C, factory Buildroot image, Linux 6.12.58; policy0 = cpu0-3 (Cortex-A53), policy4 = cpu4-5 (Cortex-A53), policy6 = cpu6-7 (Cortex-A73) | observed 2026-12-30 |
| Command | `taskset -c <6 or 0> ./drm-harness precompose-bench --device /dev/dri/card0 --soc rockchip,rk3572 --sizes 960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc [--gap-us <2000, 4000, 8000 or 16667>]`, all three kinds | read from source (driver) |
| Iterations | 100 per case (default). One run took about 160 s on the A73 and 195 s on the A53 | observed 2026-12-30 |
| Output | log header `output=1920x1080 format=XR24`. A DSI panel (1024x600, 56 Hz) was also lit | observed 2026-12-30 |
| Order | All 25 A73 runs, then all 25 A53 runs. Within a core: 5 rounds, each with one run of each of the five sets, in a rotating order. One run is one call of `precompose-bench-board-run.sh --runs 1 --interval 0.2`. The session was 19:42 to 22:13 UTC, starting about half an hour after a boot that this session did not make | observed 2026-12-30 |
| Driver | [`raw/drive.sh`](precompose-bench-gap-sweep-ok3572-c-2026-12-30/raw/drive.sh), started detached (`nohup setsid`) from a `mktemp -d` directory on the board's root file system. The runner, its sampler and a 5 s governor reader were on cpu4, outside both benchmarked cpufreq policies | observed 2026-12-30 |
| Results | 50 of 50 runs `status=ok`, `runs_ok=1`, exit 0, every `.err` file empty. The bench exits non-zero when its pixel check fails (read from source), so every case passed it (inferred) | observed 2026-12-30 |
| Display client | the factory Weston was running before and after every run and was not stopped. Its `utime`+`stime` over the five runs of a set grew by 33 to 40 ticks (A73) and 62 to 85 ticks (A53) | observed 2026-12-30 |
| Idle states | none exposed: `cpuidle/current_driver` read `none`, and cpu0 and cpu6 had no `cpuidle` directory, before and after every run; there are no cpuidle counters to record | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

## Conditions

**Governor:** `schedutil` on all three policies before and after every run, and `schedutil` on policy0 and policy6 in all
1830 readings taken every 5 s during the runs; nothing was pinned or written (observed 2026-12-30).

The SoC temperature stayed between 39.8 and 49.0 °C over the session (observed 2026-12-30).

**Temperature** is the lowest and highest of the five SoC thermal zones over the five runs of a set: before and after
each run from the runner's snapshots, during from its 0.2 s samples. "Time at top clock" and "transitions" come from
`time_in_state` and `total_trans` of the benchmarked core's policy between the start and end of each run (sleeps, setup
and pixel check included), summed over the five runs. The top is 2208000 kHz (A73) and 2112000 kHz (A53). No time below
1200000 kHz was seen.

| core | set | time at top clock | time at 1200000 kHz | transitions | samples at top clock | temperature before, during, after (°C) | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A73 cpu6 | back to back | 99.6 % | 0.4 % | 38 | 3668 of 3673 | 39.8 to 46.2, 40.7 to 49.0, 42.5 to 47.2 | observed 2026-12-30 |
| A73 cpu6 | gap_us=2000 | 99.6 % | 0.4 % | 53 | 3732 of 3737 | 41.6 to 46.2, 41.6 to 48.1, 42.5 to 47.2 | observed 2026-12-30 |
| A73 cpu6 | gap_us=4000 | 99.6 % | 0.4 % | 60 | 3787 of 3792 | 42.5 to 46.2, 42.5 to 48.1, 43.5 to 47.2 | observed 2026-12-30 |
| A73 cpu6 | gap_us=8000 | 99.0 % | 0.4 % | 938 | 3880 of 3910 | 42.5 to 46.2, 42.5 to 48.1, 42.5 to 47.2 | observed 2026-12-30 |
| A73 cpu6 | gap_us=16667 | 95.8 % | 1.7 % | 2525 | 3992 of 4164 | 42.5 to 46.2, 42.5 to 47.2, 43.5 to 47.2 | observed 2026-12-30 |
| A53 cpu0 | back to back | 99.7 % | 0.2 % | 399 | 4593 of 4597 | 41.6 to 46.2, 41.6 to 47.2, 42.5 to 46.2 | observed 2026-12-30 |
| A53 cpu0 | gap_us=2000 | 99.7 % | 0.2 % | 783 | 4651 of 4656 | 41.6 to 46.2, 41.6 to 47.2, 42.5 to 46.2 | observed 2026-12-30 |
| A53 cpu0 | gap_us=4000 | 99.6 % | 0.2 % | 1611 | 4704 of 4712 | 42.5 to 45.3, 41.6 to 47.2, 42.5 to 46.2 | observed 2026-12-30 |
| A53 cpu0 | gap_us=8000 | 99.1 % | 0.2 % | 3433 | 4784 of 4824 | 41.6 to 45.3, 41.6 to 46.2, 42.5 to 46.2 | observed 2026-12-30 |
| A53 cpu0 | gap_us=16667 | 96.8 % | 0.3 % | 7177 | 4905 of 5074 | 41.6 to 45.3, 41.6 to 46.2, 41.6 to 46.2 | observed 2026-12-30 |

Clock before and after: `scaling_cur_freq` of the benchmarked policy read 1200000 kHz in every runner snapshot before a
run, and in every one after a run except three of the A53 ones (two at gap_us=4000, one at gap_us=16667), which read
2112000 kHz (observed 2026-12-30). The snapshots are taken while the bench is not running.

Left as found: all three governors `schedutil`, Weston still running, the temporary directory removed, no bench or
driver process left; no package or module installed, no reboot, no boot, DRM or udev setting changed
(observed 2026-12-30).

## Verdict lines

Printed by the scripts over the logs of this page (observed 2026-12-30):

- `scripts/precompose-bench-runs.py`, each of the ten sets (`bench-<core>-g<gap>-runs.txt`):
  `Verdict: OK, 5 runs, 48 cases`.
- `scripts/precompose-bench-summary.py`, each of the 50 logs (`bench-summary-verdicts.txt`):
  `Verdict: OK, 48 cases parsed from a well-formed v1 log; timings only, not a display result.`

## Results

"Median" is the median of the 5 runs' `ns_median`; "largest" is the largest `ns_max` of the 5 runs (one iteration of
500). The largest run-to-run spread of a total, (max - min) / median of the per-run medians, is 11.5 % on the A73
(1920x1080 heap-source cases, in the paced sets) and 3.4 % on the A53 (inferred). So a ratio a few per cent from 1 on a
single largest iteration, or on A73 1920x1080 heap, says little.

Table 1: one-frame shadow blend total, A73 cpu6, median / largest iteration in ms, back to back and gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667, observed 2026-12-30; medians of 5 runs, largest of 500 iterations.

| size | kind | source | back to back | gap_us=2000 | gap_us=4000 | gap_us=8000 | gap_us=16667 |
|---|---|---|---|---|---|---|---|
| 960x540 | opaque | mapped | 77.240 / 78.965 | 77.271 / 81.242 | 77.276 / 80.508 | 77.332 / 81.838 | 77.295 / 81.076 |
| 960x540 | opaque | heap | 15.551 / 16.102 | 15.596 / 16.204 | 15.568 / 16.549 | 15.611 / 16.223 | 16.593 / 18.381 |
| 960x540 | premul100 | mapped | 83.717 / 84.804 | 83.695 / 85.285 | 83.749 / 85.077 | 83.695 / 84.843 | 83.623 / 84.989 |
| 960x540 | premul100 | heap | 15.965 / 16.864 | 15.954 / 17.011 | 15.951 / 16.687 | 16.017 / 16.779 | 16.966 / 17.945 |
| 960x540 | premul25 | mapped | 72.774 / 74.397 | 72.802 / 74.796 | 72.673 / 73.779 | 72.879 / 74.217 | 72.795 / 74.228 |
| 960x540 | premul25 | heap | 8.634 / 9.226 | 8.678 / 9.385 | 8.620 / 9.519 | 9.064 / 10.430 | 11.840 / 12.450 |
| 1920x1080 | opaque | mapped | 309.158 / 310.809 | 309.618 / 312.350 | 309.129 / 311.524 | 309.002 / 310.852 | 309.186 / 311.418 |
| 1920x1080 | opaque | heap | 60.254 / 62.110 | 60.760 / 64.395 | 61.082 / 63.662 | 60.872 / 64.317 | 61.455 / 63.552 |
| 1920x1080 | premul100 | mapped | 335.032 / 336.722 | 335.507 / 337.157 | 334.916 / 337.955 | 335.063 / 336.530 | 335.119 / 337.037 |
| 1920x1080 | premul100 | heap | 63.495 / 64.717 | 62.505 / 65.694 | 62.235 / 63.972 | 62.952 / 66.041 | 62.805 / 64.724 |
| 1920x1080 | premul25 | mapped | 290.693 / 292.749 | 290.786 / 293.214 | 290.709 / 292.387 | 290.903 / 293.859 | 290.890 / 292.815 |
| 1920x1080 | premul25 | heap | 32.948 / 34.878 | 33.377 / 35.992 | 32.749 / 36.472 | 33.409 / 35.940 | 32.878 / 34.786 |

Table 2: one-frame shadow blend total, A53 cpu0, median / largest iteration in ms, back to back and gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667, observed 2026-12-30; medians of 5 runs, largest of 500 iterations.

| size | kind | source | back to back | gap_us=2000 | gap_us=4000 | gap_us=8000 | gap_us=16667 |
|---|---|---|---|---|---|---|---|
| 960x540 | opaque | mapped | 90.863 / 92.526 | 90.966 / 93.488 | 90.800 / 93.875 | 90.884 / 94.005 | 90.878 / 94.690 |
| 960x540 | opaque | heap | 29.549 / 30.500 | 29.531 / 30.289 | 29.511 / 30.313 | 29.481 / 30.278 | 29.503 / 30.284 |
| 960x540 | premul100 | mapped | 95.656 / 97.091 | 95.853 / 96.974 | 95.816 / 98.434 | 95.762 / 97.890 | 95.794 / 98.126 |
| 960x540 | premul100 | heap | 31.120 / 32.009 | 31.178 / 32.092 | 31.118 / 31.980 | 31.091 / 31.878 | 31.133 / 32.245 |
| 960x540 | premul25 | mapped | 84.750 / 87.033 | 84.672 / 85.770 | 84.713 / 86.056 | 84.672 / 85.905 | 84.740 / 86.820 |
| 960x540 | premul25 | heap | 22.362 / 23.235 | 22.408 / 23.152 | 22.411 / 23.370 | 22.413 / 23.711 | 22.408 / 23.250 |
| 1920x1080 | opaque | mapped | 361.973 / 363.130 | 361.833 / 363.184 | 362.009 / 363.608 | 361.955 / 365.146 | 361.853 / 364.244 |
| 1920x1080 | opaque | heap | 115.476 / 117.185 | 115.922 / 117.022 | 114.913 / 116.931 | 114.864 / 117.267 | 114.788 / 117.080 |
| 1920x1080 | premul100 | mapped | 381.366 / 383.692 | 381.230 / 384.562 | 381.217 / 383.072 | 381.254 / 383.005 | 381.197 / 382.307 |
| 1920x1080 | premul100 | heap | 121.143 / 123.443 | 120.945 / 123.165 | 120.437 / 122.090 | 120.247 / 121.933 | 121.744 / 123.418 |
| 1920x1080 | premul25 | mapped | 338.206 / 340.379 | 338.282 / 340.136 | 338.270 / 339.899 | 338.276 / 339.831 | 338.290 / 341.388 |
| 1920x1080 | premul25 | heap | 87.672 / 89.497 | 87.056 / 88.538 | 87.604 / 90.858 | 87.299 / 90.391 | 87.532 / 89.521 |

Table 3: ratio to back to back of the median / of the largest iteration, A73 cpu6, gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667, observed 2026-12-30; inferred. `*` marks a median whose five runs do not overlap the five back-to-back runs.

| size | kind | source | gap_us=2000 | gap_us=4000 | gap_us=8000 | gap_us=16667 | first gap with `*` and median ratio 1.03 or more |
|---|---|---|---|---|---|---|---|
| 960x540 | opaque | mapped | 1.000 / 1.029 | 1.000 / 1.020 | 1.001 / 1.036 | 1.001 / 1.027 | none |
| 960x540 | opaque | heap | 1.003 / 1.006 | 1.001 / 1.028 | 1.004 / 1.008 | 1.067* / 1.142 | 16667 us |
| 960x540 | premul100 | mapped | 1.000 / 1.006 | 1.000 / 1.003 | 1.000 / 1.000 | 0.999 / 1.002 | none |
| 960x540 | premul100 | heap | 0.999 / 1.009 | 0.999 / 0.989 | 1.003 / 0.995 | 1.063* / 1.064 | 16667 us |
| 960x540 | premul25 | mapped | 1.000 / 1.005 | 0.999 / 0.992 | 1.001 / 0.998 | 1.000 / 0.998 | none |
| 960x540 | premul25 | heap | 1.005 / 1.017 | 0.998 / 1.032 | 1.050* / 1.131 | 1.371* / 1.349 | 8000 us |
| 1920x1080 | opaque | mapped | 1.001 / 1.005 | 1.000 / 1.002 | 0.999 / 1.000 | 1.000 / 1.002 | none |
| 1920x1080 | opaque | heap | 1.008 / 1.037 | 1.014 / 1.025 | 1.010 / 1.036 | 1.020 / 1.023 | none |
| 1920x1080 | premul100 | mapped | 1.001 / 1.001 | 1.000 / 1.004 | 1.000 / 0.999 | 1.000 / 1.001 | none |
| 1920x1080 | premul100 | heap | 0.984 / 1.015 | 0.980 / 0.988 | 0.991 / 1.020 | 0.989 / 1.000 | none |
| 1920x1080 | premul25 | mapped | 1.000 / 1.002 | 1.000 / 0.999 | 1.001 / 1.004 | 1.001 / 1.000 | none |
| 1920x1080 | premul25 | heap | 1.013 / 1.032 | 0.994 / 1.046 | 1.014 / 1.030 | 0.998 / 0.997 | none |

Table 4: ratio to back to back of the median / of the largest iteration, A53 cpu0, gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667, observed 2026-12-30; inferred. `*` marks a median whose five runs do not overlap the five back-to-back runs.

| size | kind | source | gap_us=2000 | gap_us=4000 | gap_us=8000 | gap_us=16667 | first gap with `*` and median ratio 1.03 or more |
|---|---|---|---|---|---|---|---|
| 960x540 | opaque | mapped | 1.001* / 1.010 | 0.999 / 1.015 | 1.000 / 1.016 | 1.000 / 1.023 | none |
| 960x540 | opaque | heap | 0.999 / 0.993 | 0.999 / 0.994 | 0.998 / 0.993 | 0.998 / 0.993 | none |
| 960x540 | premul100 | mapped | 1.002 / 0.999 | 1.002 / 1.014 | 1.001 / 1.008 | 1.001 / 1.011 | none |
| 960x540 | premul100 | heap | 1.002 / 1.003 | 1.000 / 0.999 | 0.999 / 0.996 | 1.000 / 1.007 | none |
| 960x540 | premul25 | mapped | 0.999 / 0.985 | 1.000 / 0.989 | 0.999* / 0.987 | 1.000 / 0.998 | none |
| 960x540 | premul25 | heap | 1.002 / 0.996 | 1.002 / 1.006 | 1.002 / 1.020 | 1.002 / 1.001 | none |
| 1920x1080 | opaque | mapped | 1.000 / 1.000 | 1.000 / 1.001 | 1.000 / 1.006 | 1.000 / 1.003 | none |
| 1920x1080 | opaque | heap | 1.004 / 0.999 | 0.995 / 0.998 | 0.995 / 1.001 | 0.994 / 0.999 | none |
| 1920x1080 | premul100 | mapped | 1.000 / 1.002 | 1.000 / 0.998 | 1.000 / 0.998 | 1.000* / 0.996 | none |
| 1920x1080 | premul100 | heap | 0.998 / 0.998 | 0.994 / 0.989 | 0.993 / 0.988 | 1.005 / 1.000 | none |
| 1920x1080 | premul25 | mapped | 1.000 / 0.999 | 1.000 / 0.999 | 1.000 / 0.998 | 1.000 / 1.003 | none |
| 1920x1080 | premul25 | heap | 0.993 / 0.989 | 0.999 / 1.015 | 0.996 / 1.010 | 0.998 / 1.000 | none |

Table 5: total against the frame period 16.667 ms, A73 cpu6, fits by median then by largest iteration, back to back and gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667, observed 2026-12-30; fits inferred. `period x` is the back-to-back median over 16.667 ms.

| size | kind | source | back to back | gap_us=2000 | gap_us=4000 | gap_us=8000 | gap_us=16667 | period x |
|---|---|---|---|---|---|---|---|---|
| 960x540 | opaque | mapped | no, no | no, no | no, no | no, no | no, no | 4.63 |
| 960x540 | opaque | heap | yes, yes | yes, yes | yes, yes | yes, yes | yes, no | 0.93 |
| 960x540 | premul100 | mapped | no, no | no, no | no, no | no, no | no, no | 5.02 |
| 960x540 | premul100 | heap | yes, no | yes, no | yes, no | yes, no | no, no | 0.96 |
| 960x540 | premul25 | mapped | no, no | no, no | no, no | no, no | no, no | 4.37 |
| 960x540 | premul25 | heap | yes, yes | yes, yes | yes, yes | yes, yes | yes, yes | 0.52 |
| 1920x1080 | opaque | mapped | no, no | no, no | no, no | no, no | no, no | 18.55 |
| 1920x1080 | opaque | heap | no, no | no, no | no, no | no, no | no, no | 3.62 |
| 1920x1080 | premul100 | mapped | no, no | no, no | no, no | no, no | no, no | 20.10 |
| 1920x1080 | premul100 | heap | no, no | no, no | no, no | no, no | no, no | 3.81 |
| 1920x1080 | premul25 | mapped | no, no | no, no | no, no | no, no | no, no | 17.44 |
| 1920x1080 | premul25 | heap | no, no | no, no | no, no | no, no | no, no | 1.98 |

Table 6: total against the frame period 16.667 ms, A53 cpu0, fits by median then by largest iteration, back to back and gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667, observed 2026-12-30; fits inferred. `period x` is the back-to-back median over 16.667 ms.

| size | kind | source | back to back | gap_us=2000 | gap_us=4000 | gap_us=8000 | gap_us=16667 | period x |
|---|---|---|---|---|---|---|---|---|
| 960x540 | opaque | mapped | no, no | no, no | no, no | no, no | no, no | 5.45 |
| 960x540 | opaque | heap | no, no | no, no | no, no | no, no | no, no | 1.77 |
| 960x540 | premul100 | mapped | no, no | no, no | no, no | no, no | no, no | 5.74 |
| 960x540 | premul100 | heap | no, no | no, no | no, no | no, no | no, no | 1.87 |
| 960x540 | premul25 | mapped | no, no | no, no | no, no | no, no | no, no | 5.08 |
| 960x540 | premul25 | heap | no, no | no, no | no, no | no, no | no, no | 1.34 |
| 1920x1080 | opaque | mapped | no, no | no, no | no, no | no, no | no, no | 21.72 |
| 1920x1080 | opaque | heap | no, no | no, no | no, no | no, no | no, no | 6.93 |
| 1920x1080 | premul100 | mapped | no, no | no, no | no, no | no, no | no, no | 22.88 |
| 1920x1080 | premul100 | heap | no, no | no, no | no, no | no, no | no, no | 7.27 |
| 1920x1080 | premul25 | mapped | no, no | no, no | no, no | no, no | no, no | 20.29 |
| 1920x1080 | premul25 | heap | no, no | no, no | no, no | no, no | no, no | 5.26 |

Table 7: part medians over back to back (refresh / blend / copy), A73 cpu6, gap_us=2000, gap_us=4000, gap_us=8000, gap_us=16667, observed 2026-12-30; inferred.

| size | kind | source | gap_us=2000 | gap_us=4000 | gap_us=8000 | gap_us=16667 |
|---|---|---|---|---|---|---|
| 960x540 | opaque | mapped | 1.01 / 1.00 / 1.02 | 1.02 / 1.00 / 1.02 | 1.02 / 1.00 / 1.00 | 1.02 / 1.00 / 1.02 |
| 960x540 | opaque | heap | 1.00 / 1.00 / 1.00 | 1.01 / 1.00 / 1.00 | 1.01 / 1.00 / 1.01 | 1.03 / 1.08 / 1.02 |
| 960x540 | premul100 | mapped | 1.01 / 1.00 / 1.01 | 1.02 / 1.00 / 1.00 | 1.02 / 1.00 / 1.01 | 1.01 / 1.00 / 0.99 |
| 960x540 | premul100 | heap | 1.00 / 1.00 / 1.01 | 1.00 / 1.00 / 0.99 | 1.01 / 1.00 / 1.00 | 1.04 / 1.08 / 1.00 |
| 960x540 | premul25 | mapped | 1.01 / 1.00 / 1.02 | 0.98 / 1.00 / 1.01 | 1.02 / 1.00 / 1.01 | 1.01 / 1.00 / 1.02 |
| 960x540 | premul25 | heap | 1.01 / 1.00 / 1.00 | 0.99 / 1.00 / 0.99 | 1.03 / 1.09 / 1.01 | 1.10 / 1.74 / 1.25 |
| 1920x1080 | opaque | mapped | 0.99 / 1.00 / 0.96 | 0.99 / 1.00 / 0.99 | 0.98 / 1.00 / 0.97 | 0.99 / 1.00 / 0.96 |
| 1920x1080 | opaque | heap | 1.02 / 1.00 / 1.03 | 1.04 / 1.00 / 1.05 | 1.02 / 1.00 / 1.04 | 1.07 / 1.00 / 1.04 |
| 1920x1080 | premul100 | mapped | 1.00 / 1.00 / 1.02 | 1.00 / 1.00 / 1.01 | 1.01 / 1.00 / 1.01 | 1.00 / 1.00 / 1.01 |
| 1920x1080 | premul100 | heap | 0.94 / 1.00 / 1.04 | 0.92 / 1.00 / 1.01 | 0.96 / 1.00 / 1.01 | 0.96 / 1.00 / 1.02 |
| 1920x1080 | premul25 | mapped | 1.01 / 1.00 / 1.00 | 1.00 / 1.00 / 0.99 | 1.01 / 1.00 / 1.00 | 1.01 / 1.00 / 1.00 |
| 1920x1080 | premul25 | heap | 1.02 / 1.00 / 0.92 | 0.99 / 1.00 / 0.91 | 1.02 / 1.00 / 0.93 | 1.00 / 1.00 / 0.91 |

On the A53 the part medians over back to back are between 0.95 and 1.09 for refresh, blend and copy at all four gaps
(inferred; the part lines are in the `-runs.txt` files).

## What may explain it

- **Clock: inferred.** With longer gaps the benchmarked policy changes frequency more often (A73: 38 transitions back to
  back, 53 and 60 at gap_us=2000 and 4000, 938 at gap_us=8000, 2525 at gap_us=16667) and spends a little less time at
  its top clock. On the A73 the first rise comes with the first large jump in transitions. That `schedutil` lowers the
  clock in the sleep and that a short part ends before it is back at the top is inferred; the clock during a timed
  iteration was not measured. The record is per run, so long 1920x1080 iterations dominate the shares, and they are not
  comparable with the paced page's (other sizes).
- **The case that rises first** has the shortest blend of the 960x540 cases (inferred from the part times).
- **Idle-state exit and cold caches: not measured.**

## Logs

In [`precompose-bench-gap-sweep-ok3572-c-2026-12-30/`](precompose-bench-gap-sweep-ok3572-c-2026-12-30/): `bench-<a73|a53>-g<gap>-run<1..5>.log` (`g0` is back to back; `r<N>` in a driver label is run N here);
per set `-runs.txt` and `-frame-fit.txt` (`scripts/precompose-frame-fit.py --refresh-hz 60`, whose `separate sum`
columns read `n/a` because the separate paths were not run); `bench-summary-verdicts.txt`; and [`raw/`](precompose-bench-gap-sweep-ok3572-c-2026-12-30/raw/): the
driver, its progress and end lines, and per set `-conditions.txt` (the runner's meta, `.DONE` and snapshot files, the
driver's load, Weston tick, cpuidle, `time_in_state` and governor lines of its five runs) and `-samples.txt` (clock and
temperature samples), each part headed by its file name.

## Not measured

A display-locked schedule; gaps between 8000 and 16667 us, or any other than those above; sizes below 960x540 or between
the two; the `performance` governor (not run again); the in-place `blend+sync` paced; the clock of a single iteration;
whether the core went idle; anything shown on the display; commit-to-latch time; the mapping's cache attribute; cpu1 to
cpu5 and cpu7; two or more cores sharing a frame.
