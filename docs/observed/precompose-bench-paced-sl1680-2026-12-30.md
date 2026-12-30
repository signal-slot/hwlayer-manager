# precompose-bench on the Toradex Luna SL1680: the one-frame cost after an idle gap, observed 2026-12-30

Does one pre-composed frame cost more when the core was idle before it, as in a compositor that blends once per period?
`drm-harness precompose-bench` with the one-frame paths `shadow-frame` and `shadow-frame-heapsrc` (refresh, blend,
copy back in one timed iteration) at 1920x1080 on the Luna SL1680 (resource `luna`, 4x Cortex-A73), pinned to cpu3:
one set of 5 runs back to back and one set of 5 runs with `--gap-us 16667`, in one session, governor as found
(`schedutil`). Plan #504, item `paced-luna`. Method, build and size options follow the
[one-frame page](precompose-bench-sl1680-2026-12-30.md) and the
[fit-bounds page](precompose-bench-fit-bounds-sl1680-2026-12-30.md) of this board; neither is modified.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios,
differences, counts, fits and conclusions computed here), **not measured**. Board identifiers are not written here.

This is CPU time only. Nothing was committed or shown, and no presented composed frame was made. A CPU blend is
not hardware composition: this is non-milestone timing evidence and it never counts toward M1, M2 or M3.

## Result

- By median the idle gap changed little: paced over back to back is 0.997 to 1.088 over the 30 cells, and the largest
  difference is +0.162 ms (inferred). The highest ratio is `premul25` 256x256 with the heap overlay, +0.087 ms, of
  which the copy part is the larger share (0.048 to 0.117 ms) (inferred).
- The largest single iteration was larger when paced in 22 of the 30 cells (inferred). One largest value per set is a
  weak statistic; the per-run table below shows how the large ones are spread.
- Which sizes fit the 16.667 ms period by median is the same in both sets (inferred).
- At 960x540 with the heap overlay, paced: `opaque` fits by median (15.906 ms) and not by largest iteration
  (28.186 ms); `premul100` does not fit (17.050 ms); `premul25` fits by median (8.749 ms) and not by largest iteration
  (18.538 ms, one run of five).

## Which sizes fit when paced

Frame period 16.667 ms (inferred from the 60 Hz of the active mode 1920x1080@60, observed 2026-12-30). "Fits" means the
time is at most that period (inferred). "By median" is the median over 5 runs of each run's median of 100 iterations;
"by ns_max" is the largest single iteration over all 5 runs.

Table: sizes whose one-frame blend total fits the frame period, paced gap_us=16667, observed 2026-12-30, fits inferred.

| kind | source (path) | fit by median | fit by ns_max |
| --- | --- | --- | --- |
| opaque | mapped (`shadow-frame`) | 64x64, 256x256 | 64x64, 256x256 |
| opaque | heap (`shadow-frame-heapsrc`) | 64x64, 256x256, 960x540, 1920x120 | 64x64, 256x256, 1920x120 |
| premul100 | mapped (`shadow-frame`) | 64x64, 256x256 | 64x64, 256x256 |
| premul100 | heap (`shadow-frame-heapsrc`) | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| premul25 | mapped (`shadow-frame`) | 64x64, 256x256 | 64x64, 256x256 |
| premul25 | heap (`shadow-frame-heapsrc`) | 64x64, 256x256, 960x540, 1920x120 | 64x64, 256x256, 1920x120 |

No 1920x1080 case fits in either set. Only these five sizes were run. A fit is for the CPU work alone; it does not say
that a frame can be presented at 60 Hz (inferred).

## Paced against back to back

Table: one-frame blend total (refresh, blend, copy), back to back (no gap) against paced gap_us=16667, 5 runs each on cpu3, observed 2026-12-30; ratio, difference and fits inferred.

| size | kind | source | back to back median ms | paced median ms | ratio paced / back to back (inferred) | difference ms (inferred) | back to back ns_max ms | paced ns_max ms | paced median fits | paced ns_max fits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | mapped | 0.594 | 0.594 | 1.001 | +0.001 | 0.736 | 0.664 | yes | yes |
| 64x64 | opaque | heap | 0.125 | 0.125 | 1.002 | +0.000 | 0.176 | 0.310 | yes | yes |
| 64x64 | premul100 | mapped | 0.650 | 0.651 | 1.002 | +0.001 | 0.821 | 0.938 | yes | yes |
| 64x64 | premul100 | heap | 0.138 | 0.139 | 1.006 | +0.001 | 0.204 | 0.320 | yes | yes |
| 64x64 | premul25 | mapped | 0.566 | 0.567 | 1.002 | +0.001 | 0.713 | 0.724 | yes | yes |
| 64x64 | premul25 | heap | 0.069 | 0.070 | 1.012 | +0.001 | 0.128 | 0.181 | yes | yes |
| 256x256 | opaque | mapped | 9.425 | 9.444 | 1.002 | +0.019 | 10.312 | 12.678 | yes | yes |
| 256x256 | opaque | heap | 1.888 | 1.929 | 1.022 | +0.041 | 2.203 | 4.414 | yes | yes |
| 256x256 | premul100 | mapped | 10.305 | 10.331 | 1.003 | +0.026 | 11.179 | 14.443 | yes | yes |
| 256x256 | premul100 | heap | 2.097 | 2.130 | 1.016 | +0.033 | 2.532 | 5.210 | yes | yes |
| 256x256 | premul25 | mapped | 8.965 | 8.997 | 1.004 | +0.032 | 10.625 | 11.431 | yes | yes |
| 256x256 | premul25 | heap | 0.987 | 1.074 | 1.088 | +0.087 | 1.252 | 2.039 | yes | yes |
| 960x540 | opaque | mapped | 75.577 | 75.739 | 1.002 | +0.162 | 77.276 | 78.415 | no | no |
| 960x540 | opaque | heap | 15.904 | 15.906 | 1.000 | +0.002 | 25.853 | 28.186 | yes | no |
| 960x540 | premul100 | mapped | 82.170 | 82.120 | 0.999 | -0.049 | 85.018 | 85.318 | no | no |
| 960x540 | premul100 | heap | 16.900 | 17.050 | 1.009 | +0.150 | 17.782 | 23.544 | no | no |
| 960x540 | premul25 | mapped | 71.635 | 71.633 | 1.000 | -0.001 | 74.586 | 77.074 | no | no |
| 960x540 | premul25 | heap | 8.677 | 8.749 | 1.008 | +0.072 | 9.812 | 18.538 | yes | no |
| 1920x120 | opaque | mapped | 33.353 | 33.430 | 1.002 | +0.076 | 35.114 | 35.622 | no | no |
| 1920x120 | opaque | heap | 6.756 | 6.844 | 1.013 | +0.088 | 7.449 | 15.142 | yes | yes |
| 1920x120 | premul100 | mapped | 36.183 | 36.257 | 1.002 | +0.074 | 38.397 | 38.321 | no | no |
| 1920x120 | premul100 | heap | 7.314 | 7.393 | 1.011 | +0.079 | 7.777 | 16.004 | yes | yes |
| 1920x120 | premul25 | mapped | 31.614 | 31.632 | 1.001 | +0.018 | 33.601 | 32.601 | no | no |
| 1920x120 | premul25 | heap | 3.552 | 3.646 | 1.027 | +0.094 | 4.036 | 6.853 | yes | yes |
| 1920x1080 | opaque | mapped | 302.465 | 302.626 | 1.001 | +0.161 | 305.084 | 304.348 | no | no |
| 1920x1080 | opaque | heap | 63.068 | 63.075 | 1.000 | +0.007 | 65.233 | 65.063 | no | no |
| 1920x1080 | premul100 | mapped | 328.639 | 328.560 | 1.000 | -0.079 | 330.799 | 334.645 | no | no |
| 1920x1080 | premul100 | heap | 66.648 | 66.662 | 1.000 | +0.014 | 68.433 | 68.089 | no | no |
| 1920x1080 | premul25 | mapped | 286.867 | 286.842 | 1.000 | -0.025 | 290.813 | 288.316 | no | no |
| 1920x1080 | premul25 | heap | 33.976 | 33.858 | 0.997 | -0.118 | 36.325 | 36.126 | no | no |

The refresh, blend and copy parts of each set are in the two fit outputs,
[`b2b-frame-fit.txt`](precompose-bench-paced-sl1680-2026-12-30/b2b-frame-fit.txt) (no gap) and
[`gap16667-frame-fit.txt`](precompose-bench-paced-sl1680-2026-12-30/gap16667-frame-fit.txt) (gap_us=16667), and their
runs tables in `b2b-runs.txt` and `gap16667-runs.txt`. The two sets are never combined.

## The cells close to the limit

Table: `shadow-frame-heapsrc` one-frame blend total per run, `ns_median / ns_max` in ms, back to back and paced gap_us=16667, observed 2026-12-30.

| size, kind (heap) | set | run 1 | run 2 | run 3 | run 4 | run 5 |
| --- | --- | --- | --- | --- | --- | --- |
| 960x540 opaque | back to back | 16.085 / 25.853 | 15.884 / 16.702 | 15.989 / 16.940 | 15.904 / 16.740 | 15.876 / 16.333 |
| 960x540 opaque | gap_us=16667 | 16.066 / 18.417 | 15.881 / 16.833 | 15.895 / 28.186 | 15.906 / 19.806 | 15.906 / 21.481 |
| 960x540 premul100 | back to back | 16.877 / 17.221 | 16.999 / 17.782 | 17.014 / 17.553 | 16.900 / 17.622 | 16.881 / 17.646 |
| 960x540 premul100 | gap_us=16667 | 17.143 / 22.796 | 16.923 / 18.887 | 17.012 / 18.872 | 17.050 / 22.928 | 17.089 / 23.544 |
| 960x540 premul25 | back to back | 8.682 / 9.372 | 8.693 / 9.498 | 8.677 / 9.812 | 8.630 / 9.385 | 8.630 / 9.383 |
| 960x540 premul25 | gap_us=16667 | 8.749 / 18.538 | 8.685 / 9.263 | 8.750 / 8.881 | 8.759 / 10.616 | 8.740 / 10.569 |
| 1920x120 opaque | back to back | 6.780 / 7.314 | 6.756 / 7.288 | 6.819 / 7.449 | 6.736 / 7.030 | 6.729 / 7.003 |
| 1920x120 opaque | gap_us=16667 | 6.909 / 7.387 | 6.820 / 7.130 | 6.844 / 7.161 | 6.829 / 15.142 | 6.844 / 6.969 |
| 1920x120 premul100 | back to back | 7.314 / 7.753 | 7.316 / 7.667 | 7.361 / 7.698 | 7.265 / 7.659 | 7.260 / 7.777 |
| 1920x120 premul100 | gap_us=16667 | 7.420 / 7.602 | 7.367 / 15.795 | 7.362 / 16.004 | 7.393 / 8.246 | 7.423 / 9.982 |

All of the following is inferred from the table.

- **960x540 opaque:** every run's median is under the period in both sets. The largest iteration is over it in 4 of 5
  back-to-back runs and 5 of 5 paced runs. Back to back, run 1 has one value of 25.853 ms and the other four are at
  most 16.940 ms.
- **960x540 premul100:** every run's median and largest iteration is over the period in both sets. The paced medians
  (16.923 to 17.143 ms) and the back-to-back ones (16.877 to 17.014 ms) overlap.
- **960x540 premul25:** fits back to back in every run. Paced, run 1 has one iteration of 18.538 ms; the other four
  runs stay at or under 10.616 ms.
- **1920x120:** fits in every run of both sets. Paced, single iterations came within 0.7 to 1.5 ms of the period
  (16.004 and 15.142 ms), against at most 7.777 ms back to back.
- The [fit-bounds page](precompose-bench-fit-bounds-sl1680-2026-12-30.md) had back-to-back medians of 15.873 ms
  (`opaque`) and 16.764 ms (`premul100`) at 960x540, from another build and session.

## The parts at 960x540 and 256x256

Table: median ms of the refresh, blend and copy parts, back to back and paced gap_us=16667, 5 runs each, observed 2026-12-30; ratio inferred.

| size, kind | path | back to back ms | paced ms | ratio (inferred) |
| --- | --- | --- | --- | --- |
| 960x540 opaque | `shadow-frame-refresh` | 3.716 | 3.857 | 1.038 |
| 960x540 opaque | `shadow-frame-blend` | 70.913 | 70.905 | 1.000 |
| 960x540 opaque | `shadow-frame-copy` | 0.942 | 0.960 | 1.019 |
| 960x540 opaque | `shadow-frame-heapsrc-refresh` | 3.849 | 3.860 | 1.003 |
| 960x540 opaque | `shadow-frame-heapsrc-blend` | 11.080 | 11.084 | 1.000 |
| 960x540 opaque | `shadow-frame-heapsrc-copy` | 0.954 | 0.942 | 0.987 |
| 960x540 premul100 | `shadow-frame-refresh` | 3.840 | 3.860 | 1.005 |
| 960x540 premul100 | `shadow-frame-blend` | 77.350 | 77.313 | 1.000 |
| 960x540 premul100 | `shadow-frame-copy` | 0.962 | 0.951 | 0.988 |
| 960x540 premul100 | `shadow-frame-heapsrc-refresh` | 3.848 | 3.869 | 1.005 |
| 960x540 premul100 | `shadow-frame-heapsrc-blend` | 12.143 | 12.223 | 1.007 |
| 960x540 premul100 | `shadow-frame-heapsrc-copy` | 0.931 | 0.950 | 1.020 |
| 960x540 premul25 | `shadow-frame-refresh` | 3.836 | 3.858 | 1.006 |
| 960x540 premul25 | `shadow-frame-blend` | 66.904 | 66.874 | 1.000 |
| 960x540 premul25 | `shadow-frame-copy` | 0.890 | 0.884 | 0.994 |
| 960x540 premul25 | `shadow-frame-heapsrc-refresh` | 3.855 | 3.870 | 1.004 |
| 960x540 premul25 | `shadow-frame-heapsrc-blend` | 3.960 | 3.990 | 1.008 |
| 960x540 premul25 | `shadow-frame-heapsrc-copy` | 0.856 | 0.878 | 1.025 |
| 256x256 premul25 | `shadow-frame-refresh` | 0.451 | 0.459 | 1.017 |
| 256x256 premul25 | `shadow-frame-blend` | 8.450 | 8.454 | 1.000 |
| 256x256 premul25 | `shadow-frame-copy` | 0.066 | 0.084 | 1.276 |
| 256x256 premul25 | `shadow-frame-heapsrc-refresh` | 0.450 | 0.461 | 1.023 |
| 256x256 premul25 | `shadow-frame-heapsrc-blend` | 0.488 | 0.495 | 1.013 |
| 256x256 premul25 | `shadow-frame-heapsrc-copy` | 0.048 | 0.117 | 2.441 |

## Was the core idle

`--gap-us 16667` is a minimum sleep (`std::thread::sleep`); timer slack and wake-up add to it (read from source,
[drm-harness README](../../tools/drm-harness/README.md)). The bench does not prove that the core went idle or lowered
its clock, and neither does this session. Two readings around the sets are consistent with it having done so.

The cpuidle counters of cpu3 (`/sys/devices/system/cpu/cpu3/cpuidle`, driver `psci_idle`, governor `teo`) were read
before the first set, between the sets and after the second (`cpuidle-0.txt` to `cpuidle-2.txt`, observed 2026-12-30).
They cover a whole set, not only the gaps.

| set | wall time | `WFI` entries | `WFI` time | `cpu-sleep-0` entries | `cpu-sleep-0` time |
| --- | --- | --- | --- | --- | --- |
| back to back | 850 s | 273 | 0.32 s | 6 | 0.28 s |
| paced | 1101 s | 25694 | 248.82 s | 227 | 1.77 s |

The paced set has 15000 sleeps (5 runs, 30 cases, 100 iterations), 250 s at 16667 us (inferred). So cpu3 spent about
that long in an idle state, almost all of it `WFI`, the shallow one (inferred). Which state a given gap used is not
measured, and nothing is said about a deeper state on a longer gap.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `0a795bd7` (no change to harness or scripts) | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 sums equal on host and board ([`binaries.sha256`](precompose-bench-paced-sl1680-2026-12-30/binaries.sha256)) | observed 2026-12-30 |
| Board / kernel | Toradex Luna SL1680, `Linux 6.12.11`; up 5 days, not rebooted | observed 2026-12-30 |
| Command | `taskset -c 3 ./drm-harness precompose-bench --device /dev/dri/card0 --soc syna,dolphin-evk --output 1920x1080 --sizes 64x64,256x256,960x540,1920x120,1920x1080 --paths shadow-frame,shadow-frame-heapsrc`, plus `--gap-us 16667` for the paced set; all kinds, 100 iterations; 120 `BENCH` lines per log | observed 2026-12-30 |
| Runner | `precompose-bench-board-run.sh --runs 5 --cpu 3 --interval 0.5` with `precompose-board-conditions.sh`, once with `--label b2b` and then with `--label gap16667`, without `--pin-governor`, in a `mktemp -d` directory in the session user's home | observed 2026-12-30 |
| How it was started | a small shell wrapper (read the cpuidle counters, run set 1, read them, run set 2, read them) started with `nohup setsid`; the ssh session that started it was held open with keepalives and checked once a minute for the end, because an earlier set on this board was stopped when its session ended ([one-frame page](precompose-bench-sl1680-2026-12-30.md)) | observed 2026-12-30 |
| Order | all back-to-back runs first, then all paced runs; the sets were not interleaved | observed 2026-12-30 |
| Runs | back to back: 5 of 5 exit 0, 16:55:19 to 17:09:29 UTC, about 2.8 min each. Paced: 5 of 5 exit 0, 17:09:29 to 17:27:50 UTC, about 3.7 min each. All stderr files empty | observed 2026-12-30 |
| Pixel checks | the harness checks the mapping after the timing of every one-frame case and fails the run on a mismatch (read from source); no run failed | observed 2026-12-30 |
| Output / mode | 1920x1080 XR24 (log header); HDMI-A-1 connected, its CRTC mode `1920x1080@60` (`composition-drm` example `props`, read-only; `props-before.txt`) | observed 2026-12-30 |
| Display client | none seen: no compositor or other display client in the process list before or after (`clients-*.txt`, most kernel threads removed), and `docker ps` listed only the `usbmuxd` and `tailscale` containers (`docker-*.txt`). A fan control shell script (`fanctl.sh`) was running. File descriptors of other users' processes were not read, so this is not exhaustive. Nothing was stopped | observed 2026-12-30 |
| cpufreq governor | `schedutil` (policy0, cpu0-3) before, between and after. `scaling_governor` is `-rw-r--r-- root root`, not writable by the session user, and was not written; no pin was tried. `performance` is **not measured** | observed 2026-12-30 |
| Clock, back to back | min 800000, max 2100000 kHz; snapshots before and after 2100000 kHz. During: 1675 of 1675 samples, every 0.5 s, at 2100000 kHz | observed 2026-12-30 |
| Clock, paced | snapshots before and after 2100000 kHz. During: 2154 of 2171 samples at 2100000 kHz, 2 at 1800000, 12 at 1400000 and 3 at 800000 kHz. A sample does not say what the clock was inside an iteration (inferred) | observed 2026-12-30 |
| Temperature (`bsm_thermal`) | before 36.0 °C, after 38.0 °C; during back to back 36.0 to 39.0 °C, paced 37.0 to 38.0 °C | observed 2026-12-30 |
| Mapping attribute | dumb-buffer mapping attribute: not measured | not measured |

## Verdict lines and logs

In [`precompose-bench-paced-sl1680-2026-12-30/`](precompose-bench-paced-sl1680-2026-12-30/): for each label `b2b` and
`gap16667` the logs `<label>-run1.log` to `-run5.log` with `.err` and `-summary.txt` files, the runner's meta, snapshot,
sample and `.DONE` files, `-runs.txt` and `-frame-fit.txt`; and the session files named above.

```
precompose-bench-runs.py (b2b):              Verdict: OK, 5 runs, 120 cases
precompose-bench-runs.py (gap16667):         Verdict: OK, 5 runs, 120 cases
each log (precompose-bench-summary.py):      Verdict: OK, 120 cases parsed from a well-formed v1 log; timings only, not a display result.
b2b.DONE and gap16667.DONE:                  status=ok runs_ok=5 runs=5 restore=not-pinned exit=0
```

## Not measured

- The `performance` governor.
- Whether and how deeply the core was idle in a given gap, and the clock inside an iteration.
- Other gaps than 0 and 16667 us, other cores, other sizes and shapes, a running display client.
- The dumb-buffer mapping attribute, hardware counters and cache behaviour.
- Display: commit to latch and any presented composed frame.

## Left as found

The governor read back as `schedutil` and was never written; the `props` dump of the planes, CRTCs and connectors was
identical before and after; no `drm-harness`, runner or wrapper process left; the temporary directory removed; both
containers still running; no package or module installed; no display client stopped; no reboot (observed 2026-12-30).
`getty@tty1` was active after the session. `systemctl --failed` lists one user session scope that failed on 2026-12-25,
before this session.
