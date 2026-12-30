# precompose-bench on the Verdin AM62P (Torizon OS), one-frame cost after an idle gap, observed 2026-12-30

`drm-harness precompose-bench --gap-us` on the Toradex Verdin AM62P (resource `verdin-am62p`) under its running Torizon
OS, on one Cortex-A53 core (cpu0): the one-frame paths `shadow-frame` (mapped overlay source) and
`shadow-frame-heapsrc` (cacheable heap source), each a shadow refresh, blend and copy in one timed iteration, run back to
back (gap 0) and with a 16667 us sleep before each iteration (`gap_us=16667`). Four sets of 5 runs: gap 0 and the paced
gap, each under the governor as found (`schedutil`, "default") and with `performance` pinned ("performance"). Plan #504,
item `paced-am62p`. Layout follows [`precompose-bench-paced-ok3572-c-2026-12-30.md`](precompose-bench-paced-ok3572-c-2026-12-30.md);
build and board method follow
[`precompose-bench-verdin-am62p-2026-12-30.md`](precompose-bench-verdin-am62p-2026-12-30.md) and
[`precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md`](precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md) (none
of them modified).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**.

**The gap is a minimum sleep before each iteration, not a display-locked schedule.** Timer slack and wake-up add to it,
and the start of an iteration has no relation to vblank (read from source). **The bench does not prove that the core went
idle** or lowered its clock. The buffers are 1920x1080 while the panel is 1024x600, so **this is not a displayed frame**:
nothing was committed, and commit and latch are not included. This is CPU time only. A CPU blend is
not hardware composition; these are non-milestone timings and the page never counts toward M1, M2 or M3.

## Summary

Comparisons, ratios and fits are inferred from observed times. Frame period: 16.994 ms (the 1024x600 panel at 58.843 Hz,
from the mode timing on the earlier page); every fit below is the same against 16.667 ms (a hypothetical 60 Hz).

- **From 256x256 up, the idle gap does not change the median.** The paced median total is 0.997 to 1.008 times the
  back-to-back one under `schedutil` and 0.997 to 1.009 times under `performance`; no case differs beyond the
  run-to-run spread under either governor.
- **At 64x64 the paced total is higher by a few tens of microseconds, under both governors:** +0.030 to +0.066 ms
  (default) and +0.029 to +0.062 ms (performance), 1.035 to 1.143 times. It is beyond the spread in 6 of 6 cases
  (default) and 5 of 6 (performance).
- **The governor makes no visible difference here.** Under `schedutil` the clock spent 99.8 % of the paced sets' time at
  its maximum, and the paced default medians are 0.998 to 1.019 times the paced performance ones, none beyond spread.
  All four cores share one cpufreq policy and the display demo was running on it; that the demo holds the clock up is
  inferred. This page says nothing about an otherwise idle AM62P.
- **The largest single iteration is often higher when paced, at small sizes** (for example 256x256 `opaque` heap,
  default: 6.503 to 10.153 ms; 64x64 `premul100` heap: 0.671 to 2.539 ms). It scatters between runs; no fit changes
  because of it.
- **No fit changes**, by median or by largest iteration, under either governor.
- **Sizes that fit the frame period when paced, both governors** (64x64, 256x256, 1920x120, 960x540 and 1920x1080 were
  run): by median, mapped source 64x64 (all kinds) and 256x256 (`opaque` and `premul25`); heap source 64x64 and 256x256
  (all kinds) and 1920x120 (`premul25`). By the largest iteration, mapped source 64x64 only, heap source 64x64 and
  256x256. 960x540 and 1920x1080 do not fit with either source.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `ead8a0c9859d` (the tip this item started from; a fetch from the remote failed, so a newer remote tip was not checked) | observed 2026-12-30 |
| Paths | `shadow-frame` and `shadow-frame-heapsrc`: the one-frame shadow blend (refresh, blend, copy) | read from source |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; hashes of harness, driver, runner and conditions script in [`raw/binaries.sha256`](precompose-bench-paced-verdin-am62p-2026-12-30/raw/binaries.sha256), equal on host and board | observed 2026-12-30 |
| Board / OS / kernel | Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), kernel 6.6.138-7.6.1, 4 Cortex-A53 cores, one cpufreq policy (cpu0-3). Not rebooted: same boot id before and after | observed 2026-12-30 |
| Torizon check | `scripts/am62p-torizon-check.sh` at 21:32:03Z and 23:23:22Z: `TORIZON UP` both times, R5F `offline` ([before](precompose-bench-paced-verdin-am62p-2026-12-30/raw/torizon-check-before.txt), [after](precompose-bench-paced-verdin-am62p-2026-12-30/raw/torizon-check-after.txt); boot id lines removed) | observed 2026-12-30 |
| Command | `taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc ti,am62p5 --output 1920x1080 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc [--gap-us 16667]`, all three kinds; the four sizes of the default list plus 960x540 | observed 2026-12-30 |
| Iterations | 100 per case (default); 120 cases per log. A run took 299 to 301 s back to back and 349 to 353 s paced | observed 2026-12-30 |
| Order | 4 sets x 5 runs, interleaved: 5 rounds, each with one run of every set, in a changing order. One run is one call of `precompose-bench-board-run.sh --runs 1`. 21:33:59 to 23:22:37 UTC | observed 2026-12-30 |
| Driver | [`raw/drive.sh`](precompose-bench-paced-verdin-am62p-2026-12-30/raw/drive.sh) as a transient systemd unit (`sudo systemd-run --collect --uid=torizon`) on cpu1-3, detached from ssh; [`raw/done.txt`](precompose-bench-paced-verdin-am62p-2026-12-30/raw/done.txt) `ok`. It pins with `sudo` and the conditions script and restores after each performance run, so the runner's own files say `pin=not requested` and `restore=not-pinned` | observed 2026-12-30 |
| Before the sets | one 5-iteration 64x64 paced call to check the arguments (not used). A first start of the driver stopped before any bench run: the runner refused a label because a file of the driver had one of its names. The file was renamed, the empty output removed and the driver restarted; `drive.sh` in `raw/` and its hash are of the one that ran | observed 2026-12-30 |
| Results | 20 of 20 runs `status=ok`, `runs_ok=1`, exit 0, every `.err` file empty. A one-frame case fails the run unless the mapping holds exactly one blend over the unblended base (read from source), so every case passed its pixel check (inferred) | observed 2026-12-30 |
| Display client | **running** and not stopped: the `slint-fx-demo` container (process `shader-effects`), same start time and restart count before and after. Its load was 88.5 to 89.0 % of one core in each set. Not pinned: samples every 10 s found it on cpu1 to cpu3, and on the bench's cpu0 in 6 samples (paced default) and 5 (paced performance), in none back to back. A `tailscale` container was also up | observed 2026-12-30 |
| Idle states | cpu0 has no `cpuidle` directory; `cpuidle/current_driver` reads `none` | observed 2026-12-30 |
| Mapping attribute | **mapping attribute: not measured** | not measured |

## Conditions

Temperatures are the lowest and highest of the SoC thermal zones main0 to main2 over the five runs of a set. The clock
samples are `scaling_cur_freq` once a second. "Time at top clock" is the share of `time_in_state` (read just before and
just after each run, so it includes set-up and the pixel check) at 1400000 kHz, the maximum. "Transitions" is the growth
of `total_trans`. The governor during the run was read every 10 s.

| set | governor before / during / after | time at top clock | transitions | samples at 1400000 kHz | temperature before; during; after (°C) | Tag |
| --- | --- | --- | --- | --- | --- | --- |
| gap 0, default | `schedutil` / `schedutil` / `schedutil` | 99.997 % | 7 | 1462 of 1462 | 79.0 to 80.4; 78.5 to 81.7; 79.2 to 81.0 | observed 2026-12-30 |
| paced, default | `schedutil` / `schedutil` / `schedutil` | 99.81 % | 610 | 1713 of 1715 (2 at 1000000) | 79.4 to 81.4; 78.1 to 81.6; 79.2 to 80.6 | observed 2026-12-30 |
| gap 0, performance | `schedutil` / `performance` / `schedutil` | 100 % | 0 | 1462 of 1462 | 79.4 to 81.0; 78.3 to 81.7; 79.8 to 81.2 | observed 2026-12-30 |
| paced, performance | `schedutil` / `performance` / `schedutil` | 100 % | 0 | 1712 of 1712 | 79.6 to 80.6; 77.9 to 81.4; 78.5 to 81.2 | observed 2026-12-30 |

For the performance sets "before" and "after" the run are while pinned; `schedutil` is what was found before the pin and
read back after the restore. All 10 restores printed `RESTORE schedutil ok`. The `time_in_state` lines of each run are in
`raw/a53-<set>-conditions.txt`.

## Verdict lines

Printed by the scripts over the logs of this page (observed 2026-12-30):

- `scripts/precompose-bench-runs.py`, each of the four sets (`bench-a53-<set>-runs.txt`): `Verdict: OK, 5 runs, 120 cases`.
- `scripts/precompose-bench-summary.py`, each of the 20 logs (`bench-summary-verdicts.txt`):
  `Verdict: OK, 120 cases parsed from a well-formed v1 log; timings only, not a display result.`

## Results

"Median" is the median of the 5 runs' `ns_median`; "largest" is the largest `ns_max` of the 5 runs (one iteration of
500). A difference is "beyond spread" when the ranges of the five per-run medians of the paced and the back-to-back set
do not overlap. From 256x256 up, the run-to-run spread of a total, (max - min) / median of the per-run medians, is at
most 2.7 % in any set; at 64x64 it reaches 12.1 % (inferred).

Table 1: one-frame shadow blend total, A53 cpu0, median / largest iteration in ms, gap 0 against gap_us=16667, observed 2026-12-30; medians of 5 runs, largest of 500 iterations.

| size | kind | source | gap 0 default | gap 16667 default | gap 0 performance | gap 16667 performance |
|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.971 / 1.807 | 1.029 / 2.249 | 0.980 / 2.097 | 1.026 / 1.667 |
| 64x64 | opaque | heap | 0.310 / 0.803 | 0.354 / 1.387 | 0.311 / 0.800 | 0.348 / 0.730 |
| 64x64 | premul100 | mapped | 1.031 / 1.890 | 1.097 / 1.843 | 1.034 / 1.751 | 1.096 / 1.856 |
| 64x64 | premul100 | heap | 0.324 / 0.671 | 0.361 / 2.539 | 0.324 / 0.829 | 0.361 / 0.950 |
| 64x64 | premul25 | mapped | 0.902 / 1.608 | 0.943 / 2.079 | 0.898 / 1.808 | 0.929 / 1.592 |
| 64x64 | premul25 | heap | 0.233 / 0.619 | 0.263 / 0.822 | 0.233 / 0.700 | 0.261 / 1.009 |
| 256x256 | opaque | mapped | 16.392 / 18.231 | 16.404 / 18.807 | 16.372 / 18.304 | 16.407 / 21.827 |
| 256x256 | opaque | heap | 5.460 / 6.503 | 5.483 / 10.153 | 5.425 / 6.521 | 5.472 / 10.088 |
| 256x256 | premul100 | mapped | 17.252 / 19.811 | 17.287 / 19.462 | 17.230 / 19.176 | 17.280 / 23.014 |
| 256x256 | premul100 | heap | 5.800 / 7.926 | 5.847 / 11.544 | 5.781 / 6.995 | 5.827 / 10.933 |
| 256x256 | premul25 | mapped | 14.937 / 17.037 | 14.948 / 17.002 | 14.933 / 18.414 | 14.951 / 25.154 |
| 256x256 | premul25 | heap | 4.035 / 5.135 | 4.027 / 6.355 | 3.989 / 5.077 | 4.019 / 5.093 |
| 1920x120 | opaque | mapped | 55.935 / 64.854 | 56.020 / 62.715 | 55.868 / 60.270 | 55.918 / 64.654 |
| 1920x120 | opaque | heap | 18.015 / 19.680 | 18.101 / 19.796 | 18.014 / 20.384 | 18.024 / 21.241 |
| 1920x120 | premul100 | mapped | 58.965 / 63.953 | 59.016 / 65.015 | 58.867 / 63.858 | 58.986 / 65.073 |
| 1920x120 | premul100 | heap | 19.070 / 20.822 | 19.181 / 21.644 | 19.069 / 20.852 | 19.096 / 24.018 |
| 1920x120 | premul25 | mapped | 51.122 / 57.556 | 51.185 / 56.356 | 50.936 / 56.425 | 51.096 / 55.379 |
| 1920x120 | premul25 | heap | 13.378 / 17.317 | 13.479 / 17.671 | 13.422 / 19.024 | 13.380 / 26.136 |
| 960x540 | opaque | mapped | 126.555 / 131.868 | 126.665 / 131.875 | 126.665 / 136.366 | 126.775 / 134.582 |
| 960x540 | opaque | heap | 41.792 / 44.265 | 41.671 / 46.324 | 41.719 / 45.417 | 41.764 / 53.094 |
| 960x540 | premul100 | mapped | 133.550 / 139.309 | 133.633 / 141.955 | 133.558 / 141.057 | 133.521 / 138.134 |
| 960x540 | premul100 | heap | 44.197 / 46.858 | 44.118 / 47.371 | 44.077 / 47.831 | 44.115 / 47.592 |
| 960x540 | premul25 | mapped | 115.728 / 120.230 | 115.559 / 123.289 | 115.746 / 119.933 | 115.762 / 121.372 |
| 960x540 | premul25 | heap | 30.976 / 34.370 | 30.894 / 39.799 | 30.918 / 33.799 | 30.951 / 39.002 |
| 1920x1080 | opaque | mapped | 503.409 / 511.615 | 503.812 / 518.291 | 503.738 / 512.984 | 503.395 / 512.223 |
| 1920x1080 | opaque | heap | 163.200 / 168.630 | 163.190 / 172.366 | 163.165 / 172.473 | 163.091 / 167.300 |
| 1920x1080 | premul100 | mapped | 530.526 / 543.109 | 531.122 / 565.195 | 530.741 / 567.058 | 530.940 / 557.384 |
| 1920x1080 | premul100 | heap | 172.167 / 178.808 | 172.093 / 178.453 | 172.212 / 177.521 | 172.200 / 183.882 |
| 1920x1080 | premul25 | mapped | 459.903 / 482.920 | 460.792 / 477.165 | 460.884 / 482.416 | 460.013 / 469.788 |
| 1920x1080 | premul25 | heap | 121.334 / 129.887 | 121.021 / 132.029 | 121.101 / 127.024 | 121.196 / 132.040 |

Table 2: one-frame shadow blend total, gap_us=16667 minus and over gap 0 under the same governor, observed 2026-12-30; differences, ratios and "beyond spread" inferred.

| size | kind | source | default: difference of medians ms, ratio of medians, of largest, beyond spread | performance: the same |
|---|---|---|---|---|
| 64x64 | opaque | mapped | +0.059, 1.061, 1.244, yes | +0.045, 1.046, 0.795, yes |
| 64x64 | opaque | heap | +0.044, 1.143, 1.728, yes | +0.037, 1.120, 0.913, yes |
| 64x64 | premul100 | mapped | +0.066, 1.064, 0.975, yes | +0.062, 1.060, 1.060, yes |
| 64x64 | premul100 | heap | +0.037, 1.115, 3.786, yes | +0.037, 1.116, 1.145, yes |
| 64x64 | premul25 | mapped | +0.042, 1.046, 1.293, yes | +0.031, 1.035, 0.881, no |
| 64x64 | premul25 | heap | +0.030, 1.130, 1.328, yes | +0.029, 1.123, 1.440, yes |
| 256x256 | opaque | mapped | +0.012, 1.001, 1.032, no | +0.035, 1.002, 1.193, no |
| 256x256 | opaque | heap | +0.023, 1.004, 1.561, no | +0.047, 1.009, 1.547, no |
| 256x256 | premul100 | mapped | +0.035, 1.002, 0.982, no | +0.050, 1.003, 1.200, no |
| 256x256 | premul100 | heap | +0.047, 1.008, 1.456, no | +0.046, 1.008, 1.563, no |
| 256x256 | premul25 | mapped | +0.011, 1.001, 0.998, no | +0.018, 1.001, 1.366, no |
| 256x256 | premul25 | heap | -0.007, 0.998, 1.238, no | +0.030, 1.008, 1.003, no |
| 1920x120 | opaque | mapped | +0.085, 1.002, 0.967, no | +0.050, 1.001, 1.073, no |
| 1920x120 | opaque | heap | +0.086, 1.005, 1.006, no | +0.010, 1.001, 1.042, no |
| 1920x120 | premul100 | mapped | +0.052, 1.001, 1.017, no | +0.118, 1.002, 1.019, no |
| 1920x120 | premul100 | heap | +0.111, 1.006, 1.039, no | +0.027, 1.001, 1.152, no |
| 1920x120 | premul25 | mapped | +0.063, 1.001, 0.979, no | +0.160, 1.003, 0.981, no |
| 1920x120 | premul25 | heap | +0.101, 1.008, 1.020, no | -0.042, 0.997, 1.374, no |
| 960x540 | opaque | mapped | +0.110, 1.001, 1.000, no | +0.110, 1.001, 0.987, no |
| 960x540 | opaque | heap | -0.121, 0.997, 1.046, no | +0.045, 1.001, 1.169, no |
| 960x540 | premul100 | mapped | +0.083, 1.001, 1.019, no | -0.037, 1.000, 0.979, no |
| 960x540 | premul100 | heap | -0.079, 0.998, 1.011, no | +0.038, 1.001, 0.995, no |
| 960x540 | premul25 | mapped | -0.169, 0.999, 1.025, no | +0.016, 1.000, 1.012, no |
| 960x540 | premul25 | heap | -0.083, 0.997, 1.158, no | +0.033, 1.001, 1.154, no |
| 1920x1080 | opaque | mapped | +0.402, 1.001, 1.013, no | -0.343, 0.999, 0.999, no |
| 1920x1080 | opaque | heap | -0.010, 1.000, 1.022, no | -0.074, 1.000, 0.970, no |
| 1920x1080 | premul100 | mapped | +0.596, 1.001, 1.041, no | +0.200, 1.000, 0.983, no |
| 1920x1080 | premul100 | heap | -0.074, 1.000, 0.998, no | -0.011, 1.000, 1.036, no |
| 1920x1080 | premul25 | mapped | +0.889, 1.002, 0.988, no | -0.872, 0.998, 0.974, no |
| 1920x1080 | premul25 | heap | -0.313, 0.997, 1.016, no | +0.095, 1.001, 1.039, no |

Table 3: fits in the frame period 16.994 ms (and 16.667 ms, the same entries) for the shadow blend, by median then by largest iteration, gap 0 against gap_us=16667, observed 2026-12-30; fits inferred.

| size | kind | source | gap 0 default | gap 16667 default | gap 0 performance | gap 16667 performance | paced changes a fit |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 64x64 | opaque | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 64x64 | premul100 | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 64x64 | premul100 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 64x64 | premul25 | mapped | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 64x64 | premul25 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | opaque | mapped | yes, no | yes, no | yes, no | yes, no | no |
| 256x256 | opaque | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul100 | mapped | no, no | no, no | no, no | no, no | no |
| 256x256 | premul100 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 256x256 | premul25 | mapped | yes, no | yes, no | yes, no | yes, no | no |
| 256x256 | premul25 | heap | yes, yes | yes, yes | yes, yes | yes, yes | no |
| 1920x120 | opaque | mapped | no, no | no, no | no, no | no, no | no |
| 1920x120 | opaque | heap | no, no | no, no | no, no | no, no | no |
| 1920x120 | premul100 | mapped | no, no | no, no | no, no | no, no | no |
| 1920x120 | premul100 | heap | no, no | no, no | no, no | no, no | no |
| 1920x120 | premul25 | mapped | no, no | no, no | no, no | no, no | no |
| 1920x120 | premul25 | heap | yes, no | yes, no | yes, no | yes, no | no |
| 960x540 | opaque | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | opaque | heap | no, no | no, no | no, no | no, no | no |
| 960x540 | premul100 | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | premul100 | heap | no, no | no, no | no, no | no, no | no |
| 960x540 | premul25 | mapped | no, no | no, no | no, no | no, no | no |
| 960x540 | premul25 | heap | no, no | no, no | no, no | no, no | no |
| 1920x1080 | opaque | mapped | no, no | no, no | no, no | no, no | no |
| 1920x1080 | opaque | heap | no, no | no, no | no, no | no, no | no |
| 1920x1080 | premul100 | mapped | no, no | no, no | no, no | no, no | no |
| 1920x1080 | premul100 | heap | no, no | no, no | no, no | no, no | no |
| 1920x1080 | premul25 | mapped | no, no | no, no | no, no | no, no | no |
| 1920x1080 | premul25 | heap | no, no | no, no | no, no | no, no | no |

## Where the small-size difference is

Part medians, paced minus back to back, at 64x64 (inferred; all part lines are in the `-runs.txt` files):

| part | default, us | performance, us |
| --- | --- | --- |
| refresh | +9 to +12 | +6 to +12 |
| blend | +12 to +45 | +12 to +38 |
| copy | +5 to +13 | +5 to +13 |

- From 256x256 up, the blend parts are 0.991 to 1.007 times and the refresh parts 0.992 to 1.018 times the back-to-back
  ones (inferred). A fixed cost of tens of microseconds would be within the spread there.
- **Cause: not measured.** The difference is also there with the clock pinned, so it is not explained by the governor
  (inferred). Caches or TLBs that lost the data during the sleep, or the wake-up path, would fit (inferred); no counter
  was read.

## Against the other paced pages

On the OK3572-C page, short iterations got slower under the default governor and hardly under `performance`. Here the
default governor shows no such effect (inferred). The boards differ in SoC, OS, kernel and display load: the Weston of that session
used little CPU, while the demo here used most of a core on the one cpufreq policy.

## Logs

In [`precompose-bench-paced-verdin-am62p-2026-12-30/`](precompose-bench-paced-verdin-am62p-2026-12-30/): `bench-a53-<g0|g16667>-<def|perf>-run<1..5>.log` (`r<N>` in a driver label is run N here); per set
`-runs.txt` and `-frame-fit.txt` (`scripts/precompose-frame-fit.py --refresh-hz 58.843`; its `separate sum` columns read
`n/a` because the separate paths were not run); `bench-summary-verdicts.txt`; and [`raw/`](precompose-bench-paced-verdin-am62p-2026-12-30/raw/): the driver, its
progress and end lines, the display-demo and governor samples (`govdemo.txt`: epoch, governor, demo CPU ticks, demo's
last CPU), hashes, Torizon checks, and per set `-conditions.txt` (runner meta, `.DONE`, snapshots, pin and restore lines,
and the driver's state and `time_in_state` lines) and `-samples.txt` (clock and temperature), each part headed by its
file name.

## Left as found

Governor `schedutil`; no bench, driver, sampler or unit left; no failed unit; the temporary directory removed; the demo
untouched and up; no package or module installed, no reboot, no other boot chain, no R5F firmware, no display setting
changed (observed 2026-12-30).

## Not measured

Gaps other than 0 and 16667 us, in particular the shorter sleep of a compositor that has already spent part of the period;
a display-locked schedule; the board without the display demo; the clock of a single iteration; anything shown on the
display; commit-to-latch time; the mapping's cache attribute; the separate shadow paths and the in-place `blend+sync`
when paced; other cores, governors and sizes.
