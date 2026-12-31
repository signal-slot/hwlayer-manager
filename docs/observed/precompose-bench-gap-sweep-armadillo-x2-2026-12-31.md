# precompose-bench on the Armadillo-X2: one-frame cost after shorter idle gaps, observed 2026-12-31

`drm-harness precompose-bench --gap-us` on the Armadillo-X2 (i.MX8M Plus, 4x Cortex-A53): the one-frame paths
`shadow-frame` (mapped overlay source) and `shadow-frame-heapsrc` (cacheable heap source), each a refresh, blend and copy
in one timed iteration, at gaps 0 (back to back), 1000, 4000, 8000, 12000 and 16667 us under the governor as found
(`ondemand`), and at gaps 0, 8000 and 16667 us with `performance` pinned. 5 runs per gap and governor, interleaved.
**The runs are not pinned to a core** (the board has no `taskset`). Plan #504, item `gap-sweep-x2`. It follows
[`precompose-bench-paced-armadillo-x2-2026-12-30.md`](precompose-bench-paced-armadillo-x2-2026-12-30.md) (not modified),
which measured only gaps 0 and 16667, and the layout of
[`precompose-bench-gap-sweep-rpi4-2026-12-30.md`](precompose-bench-gap-sweep-rpi4-2026-12-30.md) (not modified).

Tags: **observed 2026-12-31** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios, fits,
differences and explanations computed or concluded here), **not measured**.

**A gap is a minimum sleep before each timed iteration, not a display-locked schedule** (timer slack and wake-up add to
it, read from source). **It does not prove that the core went idle** or lowered its clock. **This is CPU time only**:
nothing was committed or displayed. A CPU blend is not hardware composition: these are non-milestone timings and this
page never counts toward M1, M2 or M3.

## Summary

All statements are inferred from medians and largest iterations observed 2026-12-31. The frame period is 16.667 ms
(inferred from the 1920x1080 at 60 Hz mode the paced page observed on 2026-12-30; this session's sysfs listed 1920x1080
and the refresh rate was not read again).

**Under the default `ondemand`, from which gap does a frame cost more?** By this page's threshold (outside the gap-0
spread and more than 2 % above gap 0; Table C has the first gap outside the spread, whatever its size):

| rows | first gap above 2 % | size of the effect over gaps from there on |
| --- | --- | --- |
| 64x64, all six | 1000 us, the smallest tested | 1.07 to 1.21 times, +0.02 to +0.07 ms |
| 256x256 heap, `opaque` and `premul25` | 4000 us | 1.07 to 1.21 times, +0.25 to +0.80 ms |
| 256x256 heap, `premul100` | 4000 us, by 2.1 % (+0.09 ms) | 1.20 to 1.21 times from 8000 us, +0.81 to +0.87 ms |
| 256x256 mapped | 8000 us | 1.05 to 1.11 times, +0.44 to +1.18 ms |
| 1920x120 heap | 8000 us | 1.07 to 1.13 times at 8000 and 12000 us (+1.0 to +1.5 ms), 1.01 to 1.03 at 16667 |
| 1920x120 mapped `opaque`, `premul25` | 12000 us (`opaque`, 1.021), 8000 us (`premul25`, 1.022) | at most 1.022 times (+0.8 ms) |
| 960x540 heap | 8000 us | 1.03 to 1.05 times at 8000 us (+0.9 to +1.0 ms), 1.01 to 1.02 at 16667 |
| 1920x120 `premul100` mapped, 960x540 mapped | none | at most 1.019 and 1.011 times (+1.0 ms) |

- **How far these `ondemand` onsets are supported** (inferred). A gap here is the first **tested** gap, so an onset lies
  between it and the tested gap below it.
  - **Well supported** (at that gap all five run medians are above the highest gap-0 one, and the effect is several times
    the gap-0 spread): 64x64, all six rows, at 1000 us or below (7 to 20 %, +0.02 to +0.07 ms); 256x256 heap `opaque` and
    `premul25` at 4000 us (7 and 14 %, +0.25 and +0.37 ms); 256x256 heap `premul100` at 8000 us (20 %, +0.81 ms); 256x256
    mapped at 8000 us (7 to 10 %, +0.65 to +1.16 ms); 1920x120 heap at 8000 us (7 to 13 %, +1.0 to +1.5 ms).
  - **Supported, but small:** 960x540 heap at 8000 us (2.7 to 4.5 %, +0.87 to +0.99 ms, against gap-0 spreads of 1.4 to
    2.1 %).
  - **Not well supported:** 256x256 heap `premul100` at 4000 us (2.1 %, only just over the threshold; the large rise is at
    8000 us). 1920x120 mapped `opaque` at 12000 us and `premul25` at 8000 us: these gaps are where a rise of about 2 %
    happens to cross the threshold (`opaque` 1.9 % at 8000 us, `premul25` 1.8 % at 12000 us), so no onset gap should be
    quoted for them. The rise itself, 1.8 to 2.2 % at 8000 and 12000 us, is outside the gap-0 spread of 0.4 % in all five
    runs.
- **The effect is not monotonic in the gap.** By the median, at 1920x120 and 960x540, and at 256x256 mapped, it is smaller
  at 16667 us than at 8000 and 12000 us.
- **Smaller differences appear at 1000 us** and are not onsets: 256x256 `premul100` (both sources), `premul25` heap and
  1920x120 `premul25` mapped have a median outside the gap-0 spread, by 0.5 to 1.6 % (at most +0.15 ms). This is no larger
  than the largest gap-0 spread on this page (2.1 %), and for 1920x120 `premul25` mapped only 3 of the 5 runs are above the
  highest gap-0 run.
- **Under `performance`, pacing changes little:** at most 1.031 times, and at most +0.15 ms. Only 256x256 `premul100` and
  `premul25` heap exceed 2 %, at 8000 us (1.020, 1.025) and 16667 us (1.030, 1.031). Gaps 1000, 4000 and 12000 us were not
  measured under `performance`, so no onset gap can be given for this governor. The 2.0 % of `premul100` at 8000 us is only
  just over the threshold, with a gap-0 spread of 1.2 %.
- **The gap-0 runs do not split into speed levels:** each run's median is within 0.99 to 1.02 of its row's median of five,
  and the largest gap-0 spread of a total is 2.1 % (`ondemand`) and 1.6 % (`performance`).
- **What fits the frame period**, by median, at every gap under both governors: mapped 64x64 and 256x256; heap 64x64,
  256x256 and 1920x120 (all three kinds). 960x540 does not fit, from either source. By the largest iteration one fit
  changes: 1920x120 `premul100` heap under `ondemand` fits back to back (14.789 ms), and the largest of 500 iterations is
  over the period at every tested gap from 1000 us (16.829 to 17.354 ms). The number of the five runs whose largest
  iteration is over the period is 1, 3, 5, 3 and 4 at 1000, 4000, 8000, 12000 and 16667 us, so the result at 1000 us rests
  on one run. Under `performance` no fit changes.
- **Agreement with the paced page** (gaps 0 and 16667): they agree; see "Against the paced page".

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `587e9e7ae7f8` (the task's snapshot of `main`); harness and scripts unchanged by this task | observed 2026-12-31 |
| Harness | `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; the board's sha256 equalled the host's ([`raw/binaries.sha256`](precompose-bench-gap-sweep-armadillo-x2-2026-12-31/raw/binaries.sha256)). It differs from the paced page's binary (the harness gained the `shadow-frame-copysrc` path since) | observed 2026-12-31 |
| Transfer | scp into one `mktemp -d` directory under `/root`, removed at the end | observed 2026-12-31 |
| Board / kernel | Armadillo-X2, Linux 6.12.105-0-at; one cpufreq policy (cpu0-3), 1200000 and 1600000 kHz; not rebooted | observed 2026-12-31 |
| `ondemand` tunables | `sampling_rate` 8000 us, `up_threshold` 95, `sampling_down_factor` 1, `io_is_busy` 0, `powersave_bias` 0, `ignore_nice_load` 0; the same before and after every run | observed 2026-12-31 |
| Command | `./drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mp --sizes 64x64,256x256,1920x120,960x540 --paths shadow-frame,shadow-frame-heapsrc [--gap-us N]`, all three kinds, 100 iterations; log header `output=1920x1080 format=XR24` | observed 2026-12-31 |
| Order | 9 sets x 5 runs: 5 rounds, each with one run of every set, in a different order. One run is one call of `precompose-bench-board-run.sh --runs 1 --cpu 0 --interval 1`, with `--pin-governor` in the `performance` sets. 01:18:13 to 02:16:58 UTC, after one trial run (gap 1000, its logs not kept) | observed 2026-12-31 |
| Driver | [`raw/drive.sh`](precompose-bench-gap-sweep-armadillo-x2-2026-12-31/raw/drive.sh), started detached (`nohup setsid`) | observed 2026-12-31 |
| CPU pinning | **none**: every meta file says `affinity=unpinned (no taskset)`. `--cpu 0` names the policy for the governor pin and the clock samples. Which core ran the bench was not recorded | observed 2026-12-31 |
| Results | 45 of 45 runs `status=ok`, `runs_ok=1`, exit 0, every `.err` file empty. The bench exits non-zero when its pixel check fails (read from source), so every case passed it (inferred) | observed 2026-12-31 |
| Display client | none: no process held a `/dev/dri/` node in the scans before and after each of the 45 runs; not scanned during a run. Nothing was stopped | observed 2026-12-31 |
| Mapping attribute | mapping attribute: not measured | not measured |

## Governor, clock, temperature and idle states

The governor read `ondemand` before and after every run; the 15 `performance` runs printed `PIN performance` and
`RESTORE ondemand ok`, the 30 others `restore=not-pinned` (observed 2026-12-31). The clock read before and after runs was
1200000 or 1600000 kHz; it is read while the bench is not running. Temperatures are the lowest and highest of
`soc-thermal` and `cpu-thermal` over a set's five runs. `time_in_state`, transitions and idle-state entries are
after-minus-before per run, summed over the five runs and all four cpus; they include setup, sleeps and the pixel check.

Table G: clock, temperature and idle-state counters of the shadow-frame blend runs per set, observed 2026-12-31; percentages computed (inferred).

| set | time at 1600000 kHz | time at 1200000 kHz | transitions | 1 s samples at 1600000 kHz | temperature before / during / after (°C) | idle entries `WFI` / `cpu-pd-wait` |
| --- | --- | --- | --- | --- | --- | --- |
| gap 0, default | 291.05 s (98.1 %) | 5.65 s | 38 | 286 of 290 | 52-56 / 51-56 / 52-55 | 61601 / 55539 |
| gap_us=1000, default | 300.07 s (96.7 %) | 10.21 s | 95 | 296 of 305 | 53-56 / 52-56 / 53-56 | 75514 / 60861 |
| gap_us=4000, default | 304.61 s (87.4 %) | 44.08 s | 4591 | 305 of 340 | 53-56 / 51-55 / 52-56 | 93325 / 74331 |
| gap_us=8000, default | 289.11 s (71.5 %) | 115.00 s | 14524 | 277 of 395 | 52-56 / 51-55 / 53-55 | 97654 / 95136 |
| gap_us=12000, default | 303.56 s (67.2 %) | 148.29 s | 15383 | 307 of 445 | 52-56 / 51-55 / 53-55 | 119513 / 107781 |
| gap_us=16667, default | 350.84 s (69.5 %) | 154.28 s | 8582 | 317 of 495 | 53-56 / 51-55 / 52-55 | 119680 / 105206 |
| gap 0, performance | 290.53 s (98.1 %) | 5.63 s | 30 | 290 of 290 | 52-56 / 52-56 / 52-55 | 53002 / 47796 |
| gap_us=8000, performance | 391.17 s (98.6 %) | 5.37 s | 36 | 390 of 390 | 52-56 / 51-55 / 52-56 | 76831 / 82397 |
| gap_us=16667, performance | 494.93 s (98.9 %) | 5.59 s | 35 | 491 of 491 | 52-56 / 51-55 / 52-55 | 94260 / 101803 |

- **Clock: inferred, for the `ondemand` rows.** Time at 1200000 kHz grows with the gap, and frequency changes grow up to
  12000 us (they are fewer at 16667 us). The heap
  blend part at 64x64 grows 1.33 to 1.35 times from 1000 us, about 1600000 / 1200000 = 1.33, and the rows that rise at
  the shorter gaps are the shortest ones, which leave the largest share of each period idle. The clock of a single
  iteration was not measured, and why the longer rows rise less at 16667 us than at 12000 us is not determined.
- **Under `performance` the copy part at 64x64 and 256x256 still grows** (1.12 to 1.46 times, Table P2), so the clock does
  not explain that; the amounts are small and the cause is not measured.
- The idle-state counts are over whole runs on all cpus; they do not show that the core was idle before an iteration.

## Totals

"Median" is the median of the 5 runs' `ns_median`; "largest" is the largest `ns_max` of the 5 runs (one iteration of 500).

Table A: one-frame shadow blend total under `ondemand`, median / largest iteration in ms, gap 0, gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-31.

| size | kind | source | shadow-frame blend, gap 0 | gap_us=1000 | gap_us=4000 | gap_us=8000 | gap_us=12000 | gap_us=16667 |
|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.657 / 0.783 | 0.722 / 0.807 | 0.723 / 0.798 | 0.724 / 0.861 | 0.725 / 0.939 | 0.725 / 0.810 |
| 64x64 | opaque | heap | 0.235 / 0.307 | 0.281 / 0.370 | 0.282 / 0.353 | 0.283 / 0.380 | 0.283 / 0.324 | 0.285 / 0.393 |
| 64x64 | premul100 | mapped | 0.696 / 0.846 | 0.764 / 0.840 | 0.766 / 0.866 | 0.768 / 0.957 | 0.768 / 0.918 | 0.768 / 0.854 |
| 64x64 | premul100 | heap | 0.247 / 0.331 | 0.296 / 0.344 | 0.298 / 0.365 | 0.299 / 0.424 | 0.299 / 0.344 | 0.299 / 0.357 |
| 64x64 | premul25 | mapped | 0.594 / 0.720 | 0.633 / 0.683 | 0.636 / 0.818 | 0.636 / 0.980 | 0.636 / 0.747 | 0.637 / 0.699 |
| 64x64 | premul25 | heap | 0.168 / 0.262 | 0.191 / 0.241 | 0.192 / 0.232 | 0.193 / 0.276 | 0.193 / 0.259 | 0.193 / 0.251 |
| 256x256 | opaque | mapped | 10.581 / 11.483 | 10.596 / 11.276 | 10.718 / 12.192 | 11.685 / 12.226 | 11.655 / 12.064 | 11.335 / 12.142 |
| 256x256 | opaque | heap | 3.790 / 4.029 | 3.794 / 4.193 | 4.044 / 5.016 | 4.515 / 4.987 | 4.592 / 5.046 | 4.561 / 4.939 |
| 256x256 | premul100 | mapped | 11.115 / 12.027 | 11.169 / 11.980 | 11.288 / 12.807 | 12.276 / 12.646 | 12.294 / 12.950 | 11.889 / 12.710 |
| 256x256 | premul100 | heap | 4.068 / 4.335 | 4.093 / 4.406 | 4.154 / 5.356 | 4.880 / 5.491 | 4.941 / 5.308 | 4.915 / 5.256 |
| 256x256 | premul25 | mapped | 9.532 / 10.207 | 9.525 / 10.277 | 9.610 / 10.719 | 10.186 / 10.944 | 10.170 / 10.732 | 9.976 / 10.651 |
| 256x256 | premul25 | heap | 2.659 / 2.973 | 2.702 / 3.120 | 3.026 / 3.394 | 3.045 / 3.495 | 3.096 / 3.431 | 3.056 / 3.455 |
| 1920x120 | opaque | mapped | 37.659 / 39.809 | 37.643 / 38.214 | 37.671 / 39.284 | 38.382 / 39.101 | 38.465 / 39.331 | 38.000 / 39.515 |
| 1920x120 | opaque | heap | 13.496 / 13.996 | 13.419 / 13.934 | 13.601 / 16.152 | 14.978 / 16.301 | 14.986 / 16.255 | 13.966 / 16.275 |
| 1920x120 | premul100 | mapped | 39.621 / 40.208 | 39.672 / 40.188 | 39.709 / 41.456 | 40.336 / 41.204 | 40.393 / 41.317 | 39.984 / 41.442 |
| 1920x120 | premul100 | heap | 14.492 / 14.789 | 14.417 / 17.101 | 14.540 / 17.025 | 15.517 / 17.354 | 15.619 / 16.829 | 14.633 / 17.306 |
| 1920x120 | premul25 | mapped | 33.533 / 34.505 | 33.685 / 34.498 | 33.679 / 35.477 | 34.271 / 35.136 | 34.138 / 34.945 | 33.875 / 34.826 |
| 1920x120 | premul25 | heap | 9.482 / 10.101 | 9.577 / 10.013 | 9.500 / 11.190 | 10.715 / 11.447 | 10.582 / 11.215 | 9.707 / 11.189 |
| 960x540 | opaque | mapped | 84.944 / 88.216 | 84.921 / 86.079 | 85.157 / 86.407 | 85.894 / 86.950 | 85.496 / 87.046 | 85.315 / 86.959 |
| 960x540 | opaque | heap | 30.894 / 31.766 | 30.882 / 31.818 | 30.874 / 32.735 | 31.827 / 32.694 | 31.397 / 33.000 | 31.219 / 33.082 |
| 960x540 | premul100 | mapped | 89.493 / 90.458 | 89.529 / 90.917 | 89.525 / 92.829 | 90.416 / 91.482 | 89.980 / 91.197 | 89.800 / 91.036 |
| 960x540 | premul100 | heap | 32.735 / 33.481 | 32.760 / 33.655 | 32.713 / 34.204 | 33.606 / 35.055 | 33.246 / 34.552 | 33.041 / 34.218 |
| 960x540 | premul25 | mapped | 76.020 / 77.484 | 76.038 / 78.999 | 76.039 / 80.345 | 76.852 / 77.922 | 76.534 / 78.951 | 76.361 / 77.922 |
| 960x540 | premul25 | heap | 21.976 / 22.782 | 22.055 / 24.354 | 22.040 / 23.409 | 22.967 / 24.546 | 22.596 / 24.107 | 22.352 / 23.947 |

Table B: one-frame shadow blend total under `performance`, median / largest iteration in ms, gap 0, gap_us=8000, gap_us=16667, observed 2026-12-31.

| size | kind | source | shadow-frame blend, gap 0 | gap_us=8000 | gap_us=16667 |
|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.658 / 0.808 | 0.661 / 0.773 | 0.661 / 0.717 |
| 64x64 | opaque | heap | 0.235 / 0.323 | 0.238 / 0.272 | 0.239 / 0.328 |
| 64x64 | premul100 | mapped | 0.696 / 0.860 | 0.699 / 0.785 | 0.700 / 0.757 |
| 64x64 | premul100 | heap | 0.247 / 0.317 | 0.250 / 0.313 | 0.250 / 0.315 |
| 64x64 | premul25 | mapped | 0.594 / 0.706 | 0.597 / 0.670 | 0.597 / 0.725 |
| 64x64 | premul25 | heap | 0.168 / 0.250 | 0.170 / 0.228 | 0.170 / 0.215 |
| 256x256 | opaque | mapped | 10.539 / 11.212 | 10.590 / 11.357 | 10.639 / 11.483 |
| 256x256 | opaque | heap | 3.779 / 4.124 | 3.812 / 4.277 | 3.839 / 4.339 |
| 256x256 | premul100 | mapped | 11.113 / 12.100 | 11.177 / 12.401 | 11.197 / 11.952 |
| 256x256 | premul100 | heap | 4.045 / 4.388 | 4.127 / 4.883 | 4.167 / 4.514 |
| 256x256 | premul25 | mapped | 9.472 / 10.299 | 9.529 / 10.262 | 9.562 / 10.424 |
| 256x256 | premul25 | heap | 2.642 / 2.895 | 2.707 / 3.036 | 2.724 / 3.114 |
| 1920x120 | opaque | mapped | 37.597 / 38.246 | 37.600 / 38.820 | 37.678 / 38.361 |
| 1920x120 | opaque | heap | 13.345 / 14.124 | 13.403 / 14.218 | 13.491 / 14.049 |
| 1920x120 | premul100 | mapped | 39.563 / 40.131 | 39.613 / 40.198 | 39.635 / 40.307 |
| 1920x120 | premul100 | heap | 14.313 / 14.980 | 14.367 / 14.657 | 14.461 / 14.835 |
| 1920x120 | premul25 | mapped | 33.520 / 34.273 | 33.538 / 34.154 | 33.496 / 34.735 |
| 1920x120 | premul25 | heap | 9.508 / 10.028 | 9.459 / 9.997 | 9.444 / 9.905 |
| 960x540 | opaque | mapped | 84.827 / 87.623 | 84.812 / 86.002 | 84.909 / 86.841 |
| 960x540 | opaque | heap | 30.809 / 31.362 | 30.742 / 31.886 | 30.724 / 34.067 |
| 960x540 | premul100 | mapped | 89.369 / 90.369 | 89.333 / 91.078 | 89.453 / 90.299 |
| 960x540 | premul100 | heap | 32.665 / 33.285 | 32.585 / 34.088 | 32.605 / 33.314 |
| 960x540 | premul25 | mapped | 75.938 / 76.791 | 75.876 / 77.025 | 75.852 / 76.804 |
| 960x540 | premul25 | heap | 21.934 / 22.776 | 21.973 / 22.686 | 21.947 / 22.736 |

Table C: median one-frame blend total under `ondemand` over gap 0, for gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-31; ratios and last two columns inferred. `*` marks a median outside the min to max of the five gap-0 run medians. The last two columns give the gap, the direction or ratio and the difference from gap 0.

| size | kind | source | gap-0 spread (min-max ms) | 1000 | 4000 | 8000 | 12000 | 16667 | smallest gap outside the gap-0 spread | smallest gap outside it and more than 2 % above |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.657-0.658 (0.1 %) | 1.098 \* | 1.100 \* | 1.102 \* | 1.102 \* | 1.102 \* | 1000 (above, 1.098, +0.064 ms) | 1000 (1.098, +0.064 ms) |
| 64x64 | opaque | heap | 0.235-0.236 (0.1 %) | 1.193 \* | 1.199 \* | 1.203 \* | 1.205 \* | 1.209 \* | 1000 (above, 1.193, +0.045 ms) | 1000 (1.193, +0.045 ms) |
| 64x64 | premul100 | mapped | 0.696-0.696 (0.0 %) | 1.099 \* | 1.102 \* | 1.103 \* | 1.103 \* | 1.104 \* | 1000 (above, 1.099, +0.069 ms) | 1000 (1.099, +0.069 ms) |
| 64x64 | premul100 | heap | 0.247-0.248 (0.1 %) | 1.198 \* | 1.205 \* | 1.208 \* | 1.210 \* | 1.209 \* | 1000 (above, 1.198, +0.049 ms) | 1000 (1.198, +0.049 ms) |
| 64x64 | premul25 | mapped | 0.594-0.594 (0.0 %) | 1.066 \* | 1.071 \* | 1.072 \* | 1.072 \* | 1.072 \* | 1000 (above, 1.066, +0.039 ms) | 1000 (1.066, +0.039 ms) |
| 64x64 | premul25 | heap | 0.168-0.168 (0.1 %) | 1.136 \* | 1.147 \* | 1.151 \* | 1.151 \* | 1.153 \* | 1000 (above, 1.136, +0.023 ms) | 1000 (1.136, +0.023 ms) |
| 256x256 | opaque | mapped | 10.553-10.654 (1.0 %) | 1.001 | 1.013 \* | 1.104 \* | 1.102 \* | 1.071 \* | 4000 (above, 1.013, +0.138 ms) | 8000 (1.104, +1.104 ms) |
| 256x256 | opaque | heap | 3.772-3.801 (0.8 %) | 1.001 | 1.067 \* | 1.191 \* | 1.212 \* | 1.204 \* | 4000 (above, 1.067, +0.255 ms) | 4000 (1.067, +0.255 ms) |
| 256x256 | premul100 | mapped | 11.108-11.140 (0.3 %) | 1.005 \* | 1.016 \* | 1.104 \* | 1.106 \* | 1.070 \* | 1000 (above, 1.005, +0.055 ms) | 8000 (1.104, +1.161 ms) |
| 256x256 | premul100 | heap | 4.066-4.076 (0.3 %) | 1.006 \* | 1.021 \* | 1.200 \* | 1.215 \* | 1.208 \* | 1000 (above, 1.006, +0.025 ms) | 4000 (1.021, +0.087 ms) |
| 256x256 | premul25 | mapped | 9.506-9.570 (0.7 %) | 0.999 | 1.008 \* | 1.069 \* | 1.067 \* | 1.047 \* | 4000 (above, 1.008, +0.078 ms) | 8000 (1.069, +0.654 ms) |
| 256x256 | premul25 | heap | 2.656-2.682 (1.0 %) | 1.016 \* | 1.138 \* | 1.145 \* | 1.164 \* | 1.149 \* | 1000 (above, 1.016, +0.043 ms) | 4000 (1.138, +0.367 ms) |
| 1920x120 | opaque | mapped | 37.613-37.763 (0.4 %) | 1.000 | 1.000 | 1.019 \* | 1.021 \* | 1.009 \* | 8000 (above, 1.019, +0.722 ms) | 12000 (1.021, +0.806 ms) |
| 1920x120 | opaque | heap | 13.415-13.581 (1.2 %) | 0.994 | 1.008 \* | 1.110 \* | 1.110 \* | 1.035 \* | 4000 (above, 1.008, +0.106 ms) | 8000 (1.110, +1.482 ms) |
| 1920x120 | premul100 | mapped | 39.613-39.714 (0.3 %) | 1.001 | 1.002 | 1.018 \* | 1.019 \* | 1.009 \* | 8000 (above, 1.018, +0.715 ms) | none |
| 1920x120 | premul100 | heap | 14.363-14.543 (1.2 %) | 0.995 | 1.003 | 1.071 \* | 1.078 \* | 1.010 \* | 8000 (above, 1.071, +1.025 ms) | 8000 (1.071, +1.025 ms) |
| 1920x120 | premul25 | mapped | 33.518-33.639 (0.4 %) | 1.005 \* | 1.004 \* | 1.022 \* | 1.018 \* | 1.010 \* | 1000 (above, 1.005, +0.152 ms) | 8000 (1.022, +0.738 ms) |
| 1920x120 | premul25 | heap | 9.469-9.625 (1.6 %) | 1.010 | 1.002 | 1.130 \* | 1.116 \* | 1.024 \* | 8000 (above, 1.130, +1.234 ms) | 8000 (1.130, +1.234 ms) |
| 960x540 | opaque | mapped | 84.928-85.331 (0.5 %) | 1.000 \* | 1.003 | 1.011 \* | 1.007 \* | 1.004 | 1000 (below, 1.000, -0.023 ms) | none |
| 960x540 | opaque | heap | 30.881-31.315 (1.4 %) | 1.000 | 0.999 \* | 1.030 \* | 1.016 \* | 1.011 | 4000 (below, 0.999, -0.021 ms) | 8000 (1.030, +0.933 ms) |
| 960x540 | premul100 | mapped | 89.488-89.931 (0.5 %) | 1.000 | 1.000 | 1.010 \* | 1.005 \* | 1.003 | 8000 (above, 1.010, +0.923 ms) | none |
| 960x540 | premul100 | heap | 32.722-33.190 (1.4 %) | 1.001 | 0.999 \* | 1.027 \* | 1.016 \* | 1.009 | 4000 (below, 0.999, -0.023 ms) | 8000 (1.027, +0.871 ms) |
| 960x540 | premul25 | mapped | 75.992-76.464 (0.6 %) | 1.000 | 1.000 | 1.011 \* | 1.007 \* | 1.004 | 8000 (above, 1.011, +0.833 ms) | none |
| 960x540 | premul25 | heap | 21.973-22.428 (2.1 %) | 1.004 | 1.003 | 1.045 \* | 1.028 \* | 1.017 | 8000 (above, 1.045, +0.991 ms) | 8000 (1.045, +0.991 ms) |

Table D: the same as Table C under `performance`, one-frame blend, gap_us=8000 and gap_us=16667, observed 2026-12-31; ratios inferred.

| size | kind | source | gap-0 spread (min-max ms) | 8000 | 16667 | smallest gap outside the gap-0 spread | smallest gap outside it and more than 2 % above |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.657-0.658 (0.1 %) | 1.006 \* | 1.006 \* | 8000 (above, 1.006, +0.004 ms) | none |
| 64x64 | opaque | heap | 0.235-0.236 (0.2 %) | 1.010 \* | 1.014 \* | 8000 (above, 1.010, +0.002 ms) | none |
| 64x64 | premul100 | mapped | 0.696-0.696 (0.1 %) | 1.005 \* | 1.006 \* | 8000 (above, 1.005, +0.004 ms) | none |
| 64x64 | premul100 | heap | 0.246-0.248 (0.5 %) | 1.010 \* | 1.011 \* | 8000 (above, 1.010, +0.002 ms) | none |
| 64x64 | premul25 | mapped | 0.594-0.594 (0.1 %) | 1.006 \* | 1.006 \* | 8000 (above, 1.006, +0.003 ms) | none |
| 64x64 | premul25 | heap | 0.168-0.168 (0.1 %) | 1.013 \* | 1.016 \* | 8000 (above, 1.013, +0.002 ms) | none |
| 256x256 | opaque | mapped | 10.535-10.576 (0.4 %) | 1.005 \* | 1.009 \* | 8000 (above, 1.005, +0.050 ms) | none |
| 256x256 | opaque | heap | 3.760-3.791 (0.8 %) | 1.009 \* | 1.016 \* | 8000 (above, 1.009, +0.033 ms) | none |
| 256x256 | premul100 | mapped | 11.067-11.141 (0.7 %) | 1.006 \* | 1.008 \* | 8000 (above, 1.006, +0.063 ms) | none |
| 256x256 | premul100 | heap | 4.022-4.070 (1.2 %) | 1.020 \* | 1.030 \* | 8000 (above, 1.020, +0.083 ms) | 8000 (1.020, +0.083 ms) |
| 256x256 | premul25 | mapped | 9.461-9.492 (0.3 %) | 1.006 \* | 1.009 \* | 8000 (above, 1.006, +0.056 ms) | none |
| 256x256 | premul25 | heap | 2.638-2.648 (0.4 %) | 1.025 \* | 1.031 \* | 8000 (above, 1.025, +0.065 ms) | 8000 (1.025, +0.065 ms) |
| 1920x120 | opaque | mapped | 37.545-37.671 (0.3 %) | 1.000 | 1.002 \* | 16667 (above, 1.002, +0.081 ms) | none |
| 1920x120 | opaque | heap | 13.336-13.528 (1.4 %) | 1.004 | 1.011 | none | none |
| 1920x120 | premul100 | mapped | 39.518-39.648 (0.3 %) | 1.001 | 1.002 | none | none |
| 1920x120 | premul100 | heap | 14.302-14.527 (1.6 %) | 1.004 | 1.010 | none | none |
| 1920x120 | premul25 | mapped | 33.439-33.624 (0.6 %) | 1.001 | 0.999 | none | none |
| 1920x120 | premul25 | heap | 9.439-9.528 (0.9 %) | 0.995 | 0.993 | none | none |
| 960x540 | opaque | mapped | 84.801-84.940 (0.2 %) | 1.000 | 1.001 | none | none |
| 960x540 | opaque | heap | 30.753-30.815 (0.2 %) | 0.998 \* | 0.997 \* | 8000 (below, 0.998, -0.067 ms) | none |
| 960x540 | premul100 | mapped | 89.330-89.517 (0.2 %) | 1.000 | 1.001 | none | none |
| 960x540 | premul100 | heap | 32.595-32.706 (0.3 %) | 0.998 \* | 0.998 | 8000 (below, 0.998, -0.080 ms) | none |
| 960x540 | premul25 | mapped | 75.886-75.988 (0.1 %) | 0.999 \* | 0.999 \* | 8000 (below, 0.999, -0.062 ms) | none |
| 960x540 | premul25 | heap | 21.899-21.959 (0.3 %) | 1.002 \* | 1.001 | 8000 (above, 1.002, +0.039 ms) | none |

The 0.997 to 0.999 ratios below the spread at 960x540 and the ones under 1.001 in Table C are differences under 0.1 ms,
and are not treated as effects (inferred).

## Run-to-run spread

Spread is (max - min) / median of the five per-run medians of a total (inferred, observed 2026-12-31). Largest per set
under `ondemand`: 2.1 % (gap 0), 2.6 % (1000), 11.1 % (4000), 2.3 % (8000), 2.0 % (12000), 8.2 % (16667); under
`performance`: 1.6 %, 2.2 % (8000), 2.0 % (16667).

Table E: the five per-run medians in ms of every one-frame blend total whose spread exceeds 5 %, gap_us=4000 and gap_us=16667 under `ondemand`, observed 2026-12-31.

| case | gap | spread | run 1 | run 2 | run 3 | run 4 | run 5 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 256x256 `opaque` heap | 4000 | 11.1 % | 4.005 | 4.350 | 4.453 | 4.044 | 4.019 |
| 256x256 `premul100` mapped | 16667 | 7.8 % | 12.045 | 11.889 | 11.273 | 11.710 | 12.201 |
| 256x256 `premul25` mapped | 16667 | 5.2 % | 9.683 | 10.130 | 9.976 | 9.630 | 10.146 |
| 1920x120 `premul100` heap | 16667 | 6.1 % | 14.551 | 14.425 | 14.633 | 14.914 | 15.313 |
| 1920x120 `premul25` heap | 16667 | 8.2 % | 9.700 | 9.674 | 9.707 | 10.472 | 10.423 |

## Largest iterations

Table H: largest iteration over gap 0's under `ondemand` (of 500 per cell), one-frame blend total, gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-31; ratios inferred.

| size | kind | source | 1000 | 4000 | 8000 | 12000 | 16667 |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 1.03 | 1.02 | 1.10 | 1.20 | 1.03 |
| 64x64 | opaque | heap | 1.21 | 1.15 | 1.24 | 1.06 | 1.28 |
| 64x64 | premul100 | mapped | 0.99 | 1.02 | 1.13 | 1.08 | 1.01 |
| 64x64 | premul100 | heap | 1.04 | 1.10 | 1.28 | 1.04 | 1.08 |
| 64x64 | premul25 | mapped | 0.95 | 1.14 | 1.36 | 1.04 | 0.97 |
| 64x64 | premul25 | heap | 0.92 | 0.89 | 1.05 | 0.99 | 0.96 |
| 256x256 | opaque | mapped | 0.98 | 1.06 | 1.06 | 1.05 | 1.06 |
| 256x256 | opaque | heap | 1.04 | 1.24 | 1.24 | 1.25 | 1.23 |
| 256x256 | premul100 | mapped | 1.00 | 1.06 | 1.05 | 1.08 | 1.06 |
| 256x256 | premul100 | heap | 1.02 | 1.24 | 1.27 | 1.22 | 1.21 |
| 256x256 | premul25 | mapped | 1.01 | 1.05 | 1.07 | 1.05 | 1.04 |
| 256x256 | premul25 | heap | 1.05 | 1.14 | 1.18 | 1.15 | 1.16 |
| 1920x120 | opaque | mapped | 0.96 | 0.99 | 0.98 | 0.99 | 0.99 |
| 1920x120 | opaque | heap | 1.00 | 1.15 | 1.16 | 1.16 | 1.16 |
| 1920x120 | premul100 | mapped | 1.00 | 1.03 | 1.02 | 1.03 | 1.03 |
| 1920x120 | premul100 | heap | 1.16 | 1.15 | 1.17 | 1.14 | 1.17 |
| 1920x120 | premul25 | mapped | 1.00 | 1.03 | 1.02 | 1.01 | 1.01 |
| 1920x120 | premul25 | heap | 0.99 | 1.11 | 1.13 | 1.11 | 1.11 |
| 960x540 | opaque | mapped | 0.98 | 0.98 | 0.99 | 0.99 | 0.99 |
| 960x540 | opaque | heap | 1.00 | 1.03 | 1.03 | 1.04 | 1.04 |
| 960x540 | premul100 | mapped | 1.01 | 1.03 | 1.01 | 1.01 | 1.01 |
| 960x540 | premul100 | heap | 1.01 | 1.02 | 1.05 | 1.03 | 1.02 |
| 960x540 | premul25 | mapped | 1.02 | 1.04 | 1.01 | 1.02 | 1.01 |
| 960x540 | premul25 | heap | 1.07 | 1.03 | 1.08 | 1.06 | 1.05 |

Table H2: the same under `performance`, one-frame blend total, gap_us=8000 and gap_us=16667, observed 2026-12-31; ratios inferred.

| size | kind | source | 8000 | 16667 |
|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.96 | 0.89 |
| 64x64 | opaque | heap | 0.84 | 1.02 |
| 64x64 | premul100 | mapped | 0.91 | 0.88 |
| 64x64 | premul100 | heap | 0.99 | 0.99 |
| 64x64 | premul25 | mapped | 0.95 | 1.03 |
| 64x64 | premul25 | heap | 0.91 | 0.86 |
| 256x256 | opaque | mapped | 1.01 | 1.02 |
| 256x256 | opaque | heap | 1.04 | 1.05 |
| 256x256 | premul100 | mapped | 1.02 | 0.99 |
| 256x256 | premul100 | heap | 1.11 | 1.03 |
| 256x256 | premul25 | mapped | 1.00 | 1.01 |
| 256x256 | premul25 | heap | 1.05 | 1.08 |
| 1920x120 | opaque | mapped | 1.01 | 1.00 |
| 1920x120 | opaque | heap | 1.01 | 0.99 |
| 1920x120 | premul100 | mapped | 1.00 | 1.00 |
| 1920x120 | premul100 | heap | 0.98 | 0.99 |
| 1920x120 | premul25 | mapped | 1.00 | 1.01 |
| 1920x120 | premul25 | heap | 1.00 | 0.99 |
| 960x540 | opaque | mapped | 0.98 | 0.99 |
| 960x540 | opaque | heap | 1.02 | 1.09 |
| 960x540 | premul100 | mapped | 1.01 | 1.00 |
| 960x540 | premul100 | heap | 1.02 | 1.00 |
| 960x540 | premul25 | mapped | 1.00 | 1.00 |
| 960x540 | premul25 | heap | 1.00 | 1.00 |

## Fits

A fit is for the CPU work alone and does not say that a frame can be presented at 60 Hz. Only these four sizes were run.

Table F: fit of the one-frame blend total in the frame period 16.667 ms as median / largest iteration under `ondemand`, gap 0, gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-31; fits inferred.

| size | kind | source | gap 0 | gap_us=1000 | gap_us=4000 | gap_us=8000 | gap_us=12000 | gap_us=16667 |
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
| 1920x120 | premul100 | heap | yes / yes | yes / no | yes / no | yes / no | yes / no | yes / no |
| 1920x120 | premul25 | mapped | no / no | no / no | no / no | no / no | no / no | no / no |
| 1920x120 | premul25 | heap | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes | yes / yes |
| 960x540 | opaque | mapped | no / no | no / no | no / no | no / no | no / no | no / no |
| 960x540 | opaque | heap | no / no | no / no | no / no | no / no | no / no | no / no |
| 960x540 | premul100 | mapped | no / no | no / no | no / no | no / no | no / no | no / no |
| 960x540 | premul100 | heap | no / no | no / no | no / no | no / no | no / no | no / no |
| 960x540 | premul25 | mapped | no / no | no / no | no / no | no / no | no / no | no / no |
| 960x540 | premul25 | heap | no / no | no / no | no / no | no / no | no / no | no / no |

Table F2: the same under `performance`, one-frame blend, gap 0, gap_us=8000, gap_us=16667, observed 2026-12-31; fits inferred.

| size | kind | source | gap 0 | gap_us=8000 | gap_us=16667 |
|---|---|---|---|---|---|
| 64x64 | opaque | mapped | yes / yes | yes / yes | yes / yes |
| 64x64 | opaque | heap | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | mapped | yes / yes | yes / yes | yes / yes |
| 64x64 | premul100 | heap | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | mapped | yes / yes | yes / yes | yes / yes |
| 64x64 | premul25 | heap | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | mapped | yes / yes | yes / yes | yes / yes |
| 256x256 | opaque | heap | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | mapped | yes / yes | yes / yes | yes / yes |
| 256x256 | premul100 | heap | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | mapped | yes / yes | yes / yes | yes / yes |
| 256x256 | premul25 | heap | yes / yes | yes / yes | yes / yes |
| 1920x120 | opaque | mapped | no / no | no / no | no / no |
| 1920x120 | opaque | heap | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul100 | mapped | no / no | no / no | no / no |
| 1920x120 | premul100 | heap | yes / yes | yes / yes | yes / yes |
| 1920x120 | premul25 | mapped | no / no | no / no | no / no |
| 1920x120 | premul25 | heap | yes / yes | yes / yes | yes / yes |
| 960x540 | opaque | mapped | no / no | no / no | no / no |
| 960x540 | opaque | heap | no / no | no / no | no / no |
| 960x540 | premul100 | mapped | no / no | no / no | no / no |
| 960x540 | premul100 | heap | no / no | no / no | no / no |
| 960x540 | premul25 | mapped | no / no | no / no | no / no |
| 960x540 | premul25 | heap | no / no | no / no | no / no |

## Parts

Table P: part medians of the shadow-frame blend paths over gap 0 under `ondemand`, lowest to highest over the three kinds, gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667, observed 2026-12-31; ratios inferred.

| size | source | part | 1000 | 4000 | 8000 | 12000 | 16667 |
|---|---|---|---|---|---|---|---|
| 64x64 | mapped | refresh | 1.04 to 1.04 | 1.05 to 1.05 | 1.05 to 1.05 | 1.05 to 1.05 | 1.05 to 1.05 |
| 64x64 | mapped | blend | 1.07 to 1.11 | 1.07 to 1.11 | 1.07 to 1.11 | 1.07 to 1.11 | 1.07 to 1.11 |
| 64x64 | mapped | copy | 1.56 to 1.59 | 1.74 to 1.81 | 1.78 to 1.84 | 1.79 to 1.84 | 1.79 to 1.84 |
| 64x64 | heap | refresh | 1.04 to 1.04 | 1.05 to 1.05 | 1.05 to 1.05 | 1.05 to 1.05 | 1.05 to 1.05 |
| 64x64 | heap | blend | 1.33 to 1.34 | 1.34 to 1.35 | 1.34 to 1.35 | 1.34 to 1.35 | 1.34 to 1.35 |
| 64x64 | heap | copy | 1.33 to 1.38 | 1.43 to 1.54 | 1.48 to 1.56 | 1.50 to 1.56 | 1.50 to 1.56 |
| 256x256 | mapped | refresh | 1.00 to 1.01 | 1.00 to 1.01 | 1.05 to 1.08 | 1.05 to 1.07 | 1.04 to 1.05 |
| 256x256 | mapped | blend | 1.00 to 1.00 | 1.00 to 1.01 | 1.07 to 1.10 | 1.07 to 1.11 | 1.04 to 1.06 |
| 256x256 | mapped | copy | 1.10 to 1.24 | 1.38 to 1.50 | 1.54 to 1.72 | 1.52 to 1.78 | 1.48 to 1.76 |
| 256x256 | heap | refresh | 1.00 to 1.00 | 1.00 to 1.04 | 1.04 to 1.05 | 1.06 to 1.07 | 1.04 to 1.05 |
| 256x256 | heap | blend | 1.00 to 1.03 | 1.02 to 1.35 | 1.33 to 1.36 | 1.33 to 1.37 | 1.33 to 1.37 |
| 256x256 | heap | copy | 1.08 to 1.19 | 1.23 to 1.41 | 1.43 to 1.49 | 1.53 to 1.58 | 1.47 to 1.51 |
| 1920x120 | mapped | refresh | 0.99 to 1.02 | 1.00 to 1.01 | 1.03 to 1.06 | 1.04 to 1.05 | 1.03 to 1.03 |
| 1920x120 | mapped | blend | 1.00 to 1.00 | 1.00 to 1.00 | 1.01 to 1.02 | 1.01 to 1.02 | 1.00 to 1.01 |
| 1920x120 | mapped | copy | 0.93 to 1.15 | 0.96 to 1.14 | 0.92 to 1.12 | 0.98 to 1.02 | 0.97 to 1.03 |
| 1920x120 | heap | refresh | 0.99 to 1.01 | 1.00 to 1.01 | 1.04 to 1.06 | 1.04 to 1.05 | 1.03 to 1.03 |
| 1920x120 | heap | blend | 1.00 to 1.00 | 1.00 to 1.01 | 1.11 to 1.29 | 1.11 to 1.29 | 1.01 to 1.03 |
| 1920x120 | heap | copy | 0.90 to 1.07 | 0.98 to 1.02 | 0.89 to 1.26 | 0.95 to 1.14 | 0.90 to 1.09 |
| 960x540 | mapped | refresh | 1.00 to 1.00 | 1.00 to 1.00 | 1.05 to 1.06 | 1.04 to 1.04 | 1.02 to 1.03 |
| 960x540 | mapped | blend | 1.00 to 1.00 | 1.00 to 1.00 | 1.00 to 1.00 | 1.00 to 1.00 | 1.00 to 1.00 |
| 960x540 | mapped | copy | 0.97 to 1.03 | 0.96 to 1.03 | 1.02 to 1.11 | 0.95 to 1.03 | 0.96 to 1.04 |
| 960x540 | heap | refresh | 1.00 to 1.00 | 1.00 to 1.00 | 1.06 to 1.06 | 1.04 to 1.04 | 1.02 to 1.03 |
| 960x540 | heap | blend | 1.00 to 1.00 | 1.00 to 1.00 | 1.00 to 1.00 | 1.00 to 1.00 | 1.00 to 1.00 |
| 960x540 | heap | copy | 0.95 to 1.06 | 0.94 to 1.05 | 1.01 to 1.15 | 0.94 to 1.05 | 0.94 to 1.05 |

Table P2: the same under `performance`, shadow-frame blend paths, gap_us=8000 and gap_us=16667, observed 2026-12-31; ratios inferred.

| size | source | part | 8000 | 16667 |
|---|---|---|---|---|
| 64x64 | mapped | refresh | 1.01 to 1.01 | 1.01 to 1.01 |
| 64x64 | mapped | blend | 1.00 to 1.00 | 1.00 to 1.00 |
| 64x64 | mapped | copy | 1.32 to 1.44 | 1.35 to 1.44 |
| 64x64 | heap | refresh | 1.01 to 1.01 | 1.01 to 1.01 |
| 64x64 | heap | blend | 1.00 to 1.01 | 1.00 to 1.01 |
| 64x64 | heap | copy | 1.12 to 1.19 | 1.12 to 1.19 |
| 256x256 | mapped | refresh | 1.01 to 1.01 | 1.01 to 1.01 |
| 256x256 | mapped | blend | 1.00 to 1.00 | 1.00 to 1.00 |
| 256x256 | mapped | copy | 1.23 to 1.44 | 1.33 to 1.46 |
| 256x256 | heap | refresh | 1.00 to 1.01 | 1.00 to 1.01 |
| 256x256 | heap | blend | 1.01 to 1.04 | 1.01 to 1.05 |
| 256x256 | heap | copy | 1.21 to 1.32 | 1.35 to 1.39 |
| 1920x120 | mapped | refresh | 1.00 to 1.02 | 1.00 to 1.03 |
| 1920x120 | mapped | blend | 1.00 to 1.00 | 1.00 to 1.00 |
| 1920x120 | mapped | copy | 0.94 to 1.03 | 0.96 to 1.06 |
| 1920x120 | heap | refresh | 1.00 to 1.01 | 1.00 to 1.02 |
| 1920x120 | heap | blend | 1.00 to 1.00 | 1.00 to 1.00 |
| 1920x120 | heap | copy | 0.97 to 1.01 | 0.96 to 1.09 |
| 960x540 | mapped | refresh | 1.00 to 1.00 | 1.00 to 1.00 |
| 960x540 | mapped | blend | 1.00 to 1.00 | 1.00 to 1.00 |
| 960x540 | mapped | copy | 0.95 to 1.03 | 0.95 to 1.02 |
| 960x540 | heap | refresh | 1.00 to 1.00 | 1.00 to 1.00 |
| 960x540 | heap | blend | 1.00 to 1.00 | 1.00 to 1.00 |
| 960x540 | heap | copy | 0.94 to 1.05 | 0.94 to 1.05 |

The part lines themselves are in the `-runs.txt` files. At 64x64 the mapped total rises less than the heap one in ratio
because most of its blend (reading the mapped overlay) grows only 1.07 to 1.11 times; that this part is bound by memory
is inferred.

## Against the paced page

Medians of the 24 totals of the four sizes run here, this page over the paced page's (inferred from observed values of
2026-12-31 and 2026-12-30):

| set | this / paced |
| --- | --- |
| gap 0, default | 1.002 to 1.015 |
| gap_us=16667, default | 0.987 to 1.034 |
| gap 0, performance | 1.003 to 1.022 |
| gap_us=16667, performance | 0.992 to 1.011 |

**They agree.** The paced-over-back-to-back ratio of each total differs between the two pages by at most 0.026 under
`ondemand` (256x256 `premul25` mapped: 1.047 here, 1.021 there) and 0.022 under `performance`. The small offset at gap 0
is not explained: the binary differs, 1920x1080 is not in this size list, and the board read a few °C warmer here.

## Verdict lines

Printed by the scripts over the logs of this page (observed 2026-12-31):

- `python3 -I scripts/precompose-bench-runs.py`, each of the nine sets (`<set>-runs.txt`): `Verdict: OK, 5 runs, 96 cases`.
- `scripts/precompose-bench-summary.py`, each of the 45 logs
  ([`bench-summary-verdicts.txt`](precompose-bench-gap-sweep-armadillo-x2-2026-12-31/bench-summary-verdicts.txt)):
  `Verdict: OK, 96 cases parsed from a well-formed v1 log; timings only, not a display result.`

## Logs

In [`precompose-bench-gap-sweep-armadillo-x2-2026-12-31/`](precompose-bench-gap-sweep-armadillo-x2-2026-12-31/):
`bench-g<gap>-<def|perf>-run<1..5>.log` (driver label `r<N>` is run N); per set `-runs.txt` and `-frame-fit.txt`
(`scripts/precompose-frame-fit.py --refresh-hz 60`; its separate-sum columns read `n/a` because the separate paths were not
run); `bench-summary-verdicts.txt`; and `raw/`: the driver, its progress and end lines, the sha256 sums, and per set
`-conditions.txt` (driver state lines, the runner's meta, `.DONE`, PIN, RESTORE, state and snapshot files) and
`-samples.txt` (clock and temperature samples), each part headed by its file name. Logs with different gaps or governors
were never combined.

## Not measured

Gaps between the tested ones and between 0 and 1000 us; gaps 1000, 4000 and 12000 us under `performance`; a
display-locked schedule; the clock or idle state of a single iteration; which core ran the bench, and a run pinned to one
core; anything shown on the display; commit-to-latch time; the mapping's cache attribute; the separate shadow paths when
paced; 1920x1080; other governors.

## Left as found

Governor read back as `ondemand`; no `drm-harness`, runner or driver process left; the temporary directory removed; no
package installed, no module loaded, no display client stopped, no reboot (observed 2026-12-31).
