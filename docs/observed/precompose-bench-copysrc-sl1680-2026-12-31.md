# precompose-bench on the Toradex Luna SL1680: one frame with the overlay copied to heap first, observed 2026-12-31

What does one pre-composed frame cost on the CPU when the mapped overlay is first copied to heap memory, and does it
then fit the frame period? `drm-harness precompose-bench` with the one-frame paths `shadow-frame` (blend from the
mapped overlay), `shadow-frame-heapsrc` (from a heap copy made before the timing) and `shadow-frame-copysrc`
(refresh, overlay copy, blend, copy back, all timed; option S3 of
[`docs/drm-blender-shadow-options.md`](../drm-blender-shadow-options.md)) on the Luna SL1680 (resource `luna`,
4x Cortex-A73): 5 runs pinned to cpu3, governor as found (`schedutil`), back to back. Plan #504, item
`copysrc-luna`. Method and build follow the [paced page](precompose-bench-paced-sl1680-2026-12-30.md) of this board.

Tags: **observed 2026-12-31** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios,
differences, fits and conclusions computed here), **not measured**. Board identifiers are not written here.

This is CPU time on dumb buffers only. Nothing was committed or shown. A CPU blend is not hardware composition: this is
non-milestone timing evidence and it never counts toward M1, M2 or M3.

## Result

All points are inferred from the observed tables below.

- **Is `shadow-frame-copysrc` faster than `shadow-frame`?** Yes, in all 15 cells and in each of the 5 runs. Its median
  total is 0.166 to 0.269 times that of `shadow-frame`.
- **Does it fit where `shadow-frame-heapsrc` fits and `shadow-frame` does not?** Not everywhere. By median, heap fits
  and mapped does not in five cells; `copysrc` fits in four of them (the three 1920x120 kinds and 960x540 `premul25`)
  and misses 960x540 `opaque` (20.219 ms). By largest iteration there are four such cells (the same four), and
  `copysrc` fits in all of them.
- **At 960x540, median / largest iteration** (period 16.667 ms): `opaque` 20.219 / 21.531 ms, does not fit
  (`heapsrc` 15.886 / 16.722 ms, fits by median only); `premul100` 21.318 / 22.560 ms, does not fit (`heapsrc`
  16.911 / 17.661 ms, does not fit either); `premul25` 12.981 / 14.486 ms, fits (`heapsrc` 8.665 / 9.490 ms).
- **Does the overlay copy cost the same as the refresh?** About the same up to 256x256 (1.007 to 1.043 times) and at
  1920x1080 (1.018 to 1.030). At 1920x120 and 960x540 the copy costs more: 1.098 to 1.229 times, at most 0.48 ms
  more (960x540).
- No 1920x1080 case fits on any of the three paths.

## Which sizes fit

Frame period 16.667 ms (inferred from the 60 Hz of the active mode 1920x1080@60, observed 2026-12-31). "Fits" means the
time is at most that period (inferred). The median is over 5 runs of each run's median of 100 iterations; `ns_max` is
the largest single iteration over all 5 runs.

| kind | path | sizes fitting by median | sizes fitting by ns_max |
| --- | --- | --- | --- |
| opaque | `shadow-frame` | 64x64, 256x256 | 64x64, 256x256 |
| opaque | `shadow-frame-heapsrc` | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120 |
| opaque | `shadow-frame-copysrc` | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| premul100 | `shadow-frame` | 64x64, 256x256 | 64x64, 256x256 |
| premul100 | `shadow-frame-heapsrc` | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| premul100 | `shadow-frame-copysrc` | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| premul25 | `shadow-frame` | 64x64, 256x256 | 64x64, 256x256 |
| premul25 | `shadow-frame-heapsrc` | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120, 960x540 |
| premul25 | `shadow-frame-copysrc` | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120, 960x540 |

## The three totals

Table: one-frame total (refresh, overlay copy where timed, blend, copy back) as `median / ns_max` in ms, 5 runs on cpu3, observed 2026-12-31; fits inferred. "Fits" columns list `shadow-frame` / `-heapsrc` / `-copysrc`.

| size | kind | shadow-frame blend total | shadow-frame-heapsrc blend total | shadow-frame-copysrc blend total | frame period ms | median fits | ns_max fits |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.593 / 0.806 | 0.125 / 0.190 | 0.158 / 0.207 | 16.667 | yes / yes / yes | yes / yes / yes |
| 64x64 | premul100 | 0.646 / 0.784 | 0.134 / 0.186 | 0.167 / 0.244 | 16.667 | yes / yes / yes | yes / yes / yes |
| 64x64 | premul25 | 0.564 / 0.815 | 0.068 / 0.123 | 0.102 / 0.181 | 16.667 | yes / yes / yes | yes / yes / yes |
| 256x256 | opaque | 9.423 / 10.262 | 1.894 / 2.144 | 2.381 / 2.849 | 16.667 | yes / yes / yes | yes / yes / yes |
| 256x256 | premul100 | 10.272 / 11.306 | 2.025 / 2.390 | 2.524 / 2.988 | 16.667 | yes / yes / yes | yes / yes / yes |
| 256x256 | premul25 | 8.944 / 9.817 | 0.982 / 1.242 | 1.482 / 1.950 | 16.667 | yes / yes / yes | yes / yes / yes |
| 1920x120 | opaque | 33.353 / 34.617 | 6.741 / 7.265 | 8.599 / 9.538 | 16.667 | no / yes / yes | no / yes / yes |
| 1920x120 | premul100 | 36.201 / 37.152 | 7.278 / 7.768 | 9.078 / 9.936 | 16.667 | no / yes / yes | no / yes / yes |
| 1920x120 | premul25 | 31.601 / 33.665 | 3.579 / 4.024 | 5.631 / 6.361 | 16.667 | no / yes / yes | no / yes / yes |
| 960x540 | opaque | 75.731 / 78.649 | 15.886 / 16.722 | 20.219 / 21.531 | 16.667 | no / yes / no | no / no / no |
| 960x540 | premul100 | 82.098 / 83.947 | 16.911 / 17.661 | 21.318 / 22.560 | 16.667 | no / no / no | no / no / no |
| 960x540 | premul25 | 71.443 / 72.950 | 8.665 / 9.490 | 12.981 / 14.486 | 16.667 | no / yes / yes | no / yes / yes |
| 1920x1080 | opaque | 302.891 / 308.074 | 62.765 / 64.735 | 81.370 / 83.872 | 16.667 | no / no / no | no / no / no |
| 1920x1080 | premul100 | 328.306 / 332.187 | 65.608 / 67.482 | 84.432 / 87.047 | 16.667 | no / no / no | no / no / no |
| 1920x1080 | premul25 | 286.515 / 289.901 | 33.846 / 35.886 | 52.603 / 54.543 | 16.667 | no / no / no | no / no / no |

## The parts of the new path

Table: median ms of the parts of `shadow-frame-copysrc` (refresh, overlay copy, blend, copy back) and its total, observed 2026-12-31. Each line has its own median, so the parts need not add up to the total.

| size | kind | refresh | source (overlay copy) | blend | copy | total |
| --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.032 | 0.033 | 0.089 | 0.005 | 0.158 |
| 64x64 | premul100 | 0.032 | 0.033 | 0.097 | 0.005 | 0.167 |
| 64x64 | premul25 | 0.032 | 0.033 | 0.032 | 0.005 | 0.102 |
| 256x256 | opaque | 0.454 | 0.474 | 1.391 | 0.056 | 2.381 |
| 256x256 | premul100 | 0.455 | 0.474 | 1.526 | 0.063 | 2.524 |
| 256x256 | premul25 | 0.458 | 0.474 | 0.474 | 0.073 | 1.482 |
| 1920x120 | opaque | 1.651 | 1.814 | 4.873 | 0.210 | 8.599 |
| 1920x120 | premul100 | 1.641 | 1.817 | 5.355 | 0.211 | 9.078 |
| 1920x120 | premul25 | 1.653 | 2.031 | 1.680 | 0.259 | 5.631 |
| 960x540 | opaque | 3.843 | 4.319 | 11.071 | 0.936 | 20.219 |
| 960x540 | premul100 | 3.835 | 4.307 | 12.207 | 0.948 | 21.318 |
| 960x540 | premul25 | 3.850 | 4.324 | 3.919 | 0.867 | 12.981 |
| 1920x1080 | opaque | 17.614 | 18.041 | 43.988 | 1.720 | 81.370 |
| 1920x1080 | premul100 | 17.768 | 18.081 | 46.958 | 1.714 | 84.432 |
| 1920x1080 | premul25 | 17.722 | 18.255 | 14.989 | 1.715 | 52.603 |

The refresh, blend and copy parts of the two other paths are in
[`copysrc-frame-fit.txt`](precompose-bench-copysrc-sl1680-2026-12-31/copysrc-frame-fit.txt).

## Comparisons, and the overlay copy against the refresh

Table: `shadow-frame-copysrc` blend total against the other two totals, and its overlay copy against its refresh part, medians, observed 2026-12-31; ratios and differences inferred. The last column is the range of the copy-over-refresh ratio of the single runs.

| size | kind | copysrc / shadow-frame | shadow-frame minus copysrc ms | copysrc minus heapsrc ms | overlay copy ms | refresh ms | copy / refresh | per run |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.267 | +0.435 | +0.033 | 0.033 | 0.032 | 1.007 | 1.004 to 1.022 |
| 64x64 | premul100 | 0.259 | +0.479 | +0.033 | 0.033 | 0.032 | 1.007 | 1.004 to 1.019 |
| 64x64 | premul25 | 0.180 | +0.463 | +0.033 | 0.033 | 0.032 | 1.007 | 1.007 to 1.015 |
| 256x256 | opaque | 0.253 | +7.042 | +0.487 | 0.474 | 0.454 | 1.043 | 1.036 to 1.066 |
| 256x256 | premul100 | 0.246 | +7.748 | +0.499 | 0.474 | 0.455 | 1.041 | 1.040 to 1.057 |
| 256x256 | premul25 | 0.166 | +7.462 | +0.500 | 0.474 | 0.458 | 1.036 | 1.007 to 1.058 |
| 1920x120 | opaque | 0.258 | +24.754 | +1.858 | 1.814 | 1.651 | 1.098 | 1.076 to 1.144 |
| 1920x120 | premul100 | 0.251 | +27.124 | +1.800 | 1.817 | 1.641 | 1.108 | 1.099 to 1.154 |
| 1920x120 | premul25 | 0.178 | +25.970 | +2.052 | 2.031 | 1.653 | 1.229 | 1.181 to 1.259 |
| 960x540 | opaque | 0.267 | +55.512 | +4.333 | 4.319 | 3.843 | 1.124 | 1.119 to 1.173 |
| 960x540 | premul100 | 0.260 | +60.780 | +4.407 | 4.307 | 3.835 | 1.123 | 1.113 to 1.156 |
| 960x540 | premul25 | 0.182 | +58.462 | +4.315 | 4.324 | 3.850 | 1.123 | 1.120 to 1.154 |
| 1920x1080 | opaque | 0.269 | +221.521 | +18.605 | 18.041 | 17.614 | 1.024 | 0.992 to 1.070 |
| 1920x1080 | premul100 | 0.257 | +243.874 | +18.824 | 18.081 | 17.768 | 1.018 | 0.995 to 1.051 |
| 1920x1080 | premul25 | 0.184 | +233.912 | +18.757 | 18.255 | 17.722 | 1.030 | 1.014 to 1.043 |

All of the following is inferred.

- What `copysrc` costs over `heapsrc` is close to its overlay copy up to 960x540 (within 0.10 ms). At 1920x1080 it
  is 0.50 to 0.74 ms more than the copy; there the refresh part also differs between the two paths (17.13 to 17.18 ms
  on `heapsrc`, 17.61 to 17.77 ms on `copysrc`, in the tables and logs). The reason is not measured.
- A model that takes the overlay copy to cost what the refresh costs (`R(U)` = `R(D)`, section 7 of the options
  note), with the refresh of the same path, is low by 0.16 to 0.38 ms at 1920x120, 0.47 to 0.48 ms at 960x540 and
  0.31 to 0.53 ms at 1920x1080.

## The 960x540 cells per run

Table: one-frame blend total per run at 960x540, `ns_median / ns_max` in ms, observed 2026-12-31.

| kind | path | run 1 | run 2 | run 3 | run 4 | run 5 |
| --- | --- | --- | --- | --- | --- | --- |
| opaque | shadow-frame | 75.723 / 76.936 | 75.791 / 78.649 | 75.731 / 76.740 | 75.723 / 76.677 | 75.766 / 76.665 |
| opaque | shadow-frame-heapsrc | 15.883 / 16.136 | 15.886 / 16.649 | 15.894 / 16.503 | 15.864 / 16.722 | 15.894 / 16.335 |
| opaque | shadow-frame-copysrc | 20.331 / 21.348 | 20.186 / 21.486 | 20.182 / 21.385 | 20.219 / 21.367 | 20.321 / 21.531 |
| premul100 | shadow-frame | 82.054 / 83.286 | 82.111 / 83.947 | 82.098 / 83.771 | 82.083 / 83.057 | 82.125 / 83.357 |
| premul100 | shadow-frame-heapsrc | 16.890 / 17.181 | 16.918 / 17.419 | 16.899 / 17.469 | 16.912 / 17.661 | 16.911 / 17.269 |
| premul100 | shadow-frame-copysrc | 21.318 / 22.357 | 21.174 / 21.669 | 21.344 / 22.501 | 21.306 / 22.183 | 21.462 / 22.560 |
| premul25 | shadow-frame | 71.406 / 72.659 | 71.443 / 72.446 | 71.435 / 72.277 | 71.465 / 72.950 | 71.491 / 72.401 |
| premul25 | shadow-frame-heapsrc | 8.632 / 9.362 | 8.674 / 9.490 | 8.665 / 9.310 | 8.654 / 9.368 | 8.672 / 9.275 |
| premul25 | shadow-frame-copysrc | 13.123 / 14.269 | 12.937 / 13.902 | 13.000 / 14.486 | 12.947 / 14.021 | 12.981 / 14.167 |

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `b49112df` (no change to harness or scripts) | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 sums equal on build host and board ([`binaries.sha256`](precompose-bench-copysrc-sl1680-2026-12-31/binaries.sha256)); built 2026-12-30 | observed 2026-12-31 |
| Board / kernel | Toradex Luna SL1680, `Linux 6.12.11`; up 5 days, not rebooted | observed 2026-12-31 |
| Command | `taskset -c 3 ./drm-harness precompose-bench --device /dev/dri/card0 --soc syna,dolphin-evk --output 1920x1080 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc`; all kinds, 100 iterations; 195 `BENCH` lines per log | observed 2026-12-31 |
| Runner | `precompose-bench-board-run.sh --runs 5 --cpu 3 --interval 0.5` with `precompose-board-conditions.sh`, label `copysrc`, without `--pin-governor`, in a `mktemp -d` directory in the session user's home | observed 2026-12-31 |
| How it was started | `nohup setsid` on the board; the ssh session that started it was held open with keepalives until the `.DONE` file appeared, because this board's logind ends a detached job with its session (`KillUserProcesses=yes`, `Linger=no`) | observed 2026-12-31 |
| Before the set | one short check run of the same three paths (`--iterations 5 --sizes 64x64`, 39 lines, exit 0) at 23:57 UTC on 2026-12-30; its log was not kept and no figure here comes from it | observed 2026-12-30 |
| Runs | 5 of 5 exit 0, 00:00:14 to 00:18:00 UTC, about 3.6 min each; all stderr files empty | observed 2026-12-31 |
| Pixel checks | the harness checks the target, the refresh source and the heap copy after the timing of every case and fails the run on a mismatch (read from source); no run failed | observed 2026-12-31 |
| Output / mode | 1920x1080 XR24 (log header); HDMI-A-1 connected, its CRTC mode `1920x1080@60` (`composition-drm` example `props`, read-only; `props-before.txt`) | observed 2026-12-31 |
| Display client | none seen: no compositor or other display client in the process list before or after (`clients-*.txt`, kernel threads removed; host name, UART path and login user of the ssh line replaced by placeholders). File descriptors of other users' processes were not read, so this is not exhaustive | observed 2026-12-31 |
| Containers and other processes | `docker ps` listed only `usbmuxd` and `tailscale` before and after; a fan control shell script (`fanctl.sh`) was running. Nothing was stopped | observed 2026-12-31 |
| cpufreq governor | `schedutil` (policy0, cpu0-3) before and after. `scaling_governor` is `-rw-r--r-- root root`, not writable by the session user, and was not written; `performance` is **not measured** | observed 2026-12-31 |
| Clock | min 800000, max 2100000 kHz; 2100000 kHz in both snapshots and in all 2101 samples (every 0.5 s). A sample does not say what the clock was inside an iteration | observed 2026-12-31 |
| Temperature (`bsm_thermal`) | before 36.0 °C, after 38.0 °C; samples 36.0 to 39.0 °C | observed 2026-12-31 |
| Mapping attribute | dumb-buffer mapping attribute: not measured | not measured |

## Verdict lines and logs

In [`precompose-bench-copysrc-sl1680-2026-12-31/`](precompose-bench-copysrc-sl1680-2026-12-31/): `copysrc-run1.log` to `-run5.log` with `.err` and `-summary.txt` files, the runner's meta, snapshot,
sample and `.DONE` files, `copysrc-runs.txt`, `copysrc-frame-fit.txt`, and the session files named above.

```
precompose-bench-runs.py:                    Verdict: OK, 5 runs, 195 cases
each log (precompose-bench-summary.py):      Verdict: OK, 195 cases parsed from a well-formed v1 log; timings only, not a display result.
copysrc.DONE:                                status=ok runs_ok=5 runs=5 restore=not-pinned exit=0
```

## Not measured

- The `performance` governor, other cores, an idle gap before the frame (`--gap-us`), other sizes and shapes.
- A running display client.
- The dumb-buffer mapping attribute, hardware counters and cache behaviour.
- Display: commit to latch and any presented composed frame.

## Left as found

The governor read back as `schedutil` and was never written; `getty@tty1` was active; the `props` dump of planes, CRTCs
and connectors was identical before and after; no `drm-harness` or runner process left; the temporary directory
removed; both containers still running; no package or module installed; no display client stopped; no reboot (observed
2026-12-31). `systemctl --failed` lists one user session scope that the earlier page of this board already reports.
