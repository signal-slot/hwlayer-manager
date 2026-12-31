# precompose-bench on the Verdin AM62P (Torizon OS): the largest overlay that fits one frame, observed 2026-12-30

`drm-harness precompose-bench --soc ti,am62p5 --output 1920x1080` on the Verdin AM62P (resource `verdin-am62p`) under
its running Torizon OS, on one Cortex-A53 core (cpu0) with the `performance` governor: eight 16:9 sizes from 288x162 to
720x405, kinds `opaque`, `premul100` and `premul25`, paths `shadow-frame` and `shadow-frame-heapsrc`, 5 runs. Plan #504,
item `bounds-am62p-b`. It narrows the gaps left by
[`precompose-bench-verdin-am62p-2026-12-30.md`](precompose-bench-verdin-am62p-2026-12-30.md), which is not modified.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred** (fits,
quotients, differences and conclusions computed here), **not measured**. Board identifiers are not written here.

**The 1920x1080 buffer gives a CPU blend timing, not a displayed frame.** The panel is 1024x600, no mode was set and
nothing was committed. Commit and latch are not included. A CPU blend is not hardware composition: this is a
non-milestone timing on dumb buffers and it never counts toward M1, M2 or M3.

Corrected 2026-12-31: derived figures on this page were recomputed from the raw `ns_median` values; logs and measured medians are unchanged.

## Largest size that fits

Two periods are compared (both inferred): the frame period 16.667 ms of a hypothetical 60 Hz display, and the panel's
frame period 16.994 ms (58.843 Hz, from the mode timing on the earlier page). **Every entry of Table 1 is the same
against both** (inferred). "Fits" means the time is at most the period.

Table 1: one-frame blend totals in ms (observed 2026-12-30), largest size that fits and smallest that does not (inferred).

"Median" is the median over 5 runs of each run's `ns_median` (100 iterations); `ns_max` is the largest single iteration
of all 5 runs.

| kind | overlay source (path) | median: largest that fits | median: smallest that does not | ns_max: largest that fits | ns_max: smallest that does not |
| --- | --- | --- | --- | --- | --- |
| opaque | mapped (`shadow-frame`) | 320x180 (14.484) | 352x198 (17.384) | 288x162 (13.824) | 320x180 (17.287) |
| opaque | heap (`shadow-frame-heapsrc`) | 576x324 (15.223) | 640x360 (18.752) | 512x288 (13.863) | 576x324 (17.229) |
| premul100 | mapped (`shadow-frame`) | 320x180 (15.211) | 352x198 (18.286) | 288x162 (14.413) | 320x180 (23.689) |
| premul100 | heap (`shadow-frame-heapsrc`) | 576x324 (16.168) | 640x360 (19.819) | 512x288 (14.268) | 576x324 (18.513) |
| premul25 | mapped (`shadow-frame`) | 352x198 (15.841) | 384x216 (18.802) | 320x180 (15.284) | 352x198 (18.935) |
| premul25 | heap (`shadow-frame-heapsrc`) | 640x360 (13.852) | 720x405 (17.611) | 640x360 (16.158) | 720x405 (20.209) |

- Every limit is bracketed: each cell has a tested size on both sides, and all tested sizes up to the largest that fits
  also fit (inferred).
- Only these eight sizes were run. Where the limit lies between a fitting size and the next one is not measured. All are
  16:9; other shapes of the same area are not measured.
- `premul25` blends a quarter of the rectangle, while refresh and copy move all of it (read from source).
- The `ns_max` limits hold for these 500 iterations per case with the display demo running, almost always on the other cores.
  They are not a bound on the worst case (inferred).
- A fit is for the CPU work alone. It does not say that a frame can be presented at the display's rate (inferred).

## The cells close to a limit

Table 2: one-frame blend total per run, ms, observed 2026-12-30: each run's `ns_median` / `ns_max`; "spread" is
`(max-min)/median` of the five medians (inferred).

| size, kind, source | run 1 | run 2 | run 3 | run 4 | run 5 | spread |
| --- | --- | --- | --- | --- | --- | --- |
| 320x180 opaque, mapped | 14.394 / 15.743 | 14.557 / 17.287 | 14.501 / 16.394 | 14.432 / 15.960 | 14.484 / 16.011 | 1.13 % |
| 320x180 premul100, mapped | 15.139 / 15.916 | 15.592 / 23.689 | 15.137 / 16.775 | 15.230 / 17.062 | 15.211 / 16.901 | 2.99 % |
| 320x180 premul25, mapped | 13.169 / 13.900 | 13.326 / 15.284 | 13.066 / 14.837 | 13.134 / 14.548 | 13.231 / 15.142 | 1.97 % |
| 352x198 opaque, mapped | 17.401 / 19.918 | 17.384 / 18.769 | 17.344 / 18.574 | 17.393 / 20.059 | 17.375 / 19.037 | 0.33 % |
| 352x198 premul100, mapped | 18.235 / 19.986 | 18.306 / 19.627 | 18.247 / 20.458 | 18.286 / 20.346 | 18.292 / 19.882 | 0.39 % |
| 352x198 premul25, mapped | 15.756 / 17.878 | 15.844 / 17.286 | 15.837 / 18.935 | 15.841 / 17.542 | 15.849 / 16.935 | 0.58 % |
| 576x324 opaque, heap | 15.099 / 17.061 | 15.218 / 16.254 | 15.240 / 17.229 | 15.400 / 17.112 | 15.223 / 16.332 | 1.98 % |
| 576x324 premul100, heap | 16.195 / 18.513 | 16.357 / 17.910 | 16.135 / 17.189 | 16.140 / 17.940 | 16.168 / 17.477 | 1.37 % |
| 640x360 premul25, heap | 13.907 / 16.158 | 13.852 / 15.236 | 14.014 / 15.392 | 13.847 / 14.834 | 13.852 / 14.869 | 1.21 % |
| 720x405 premul25, heap | 17.612 / 18.370 | 17.522 / 19.111 | 17.598 / 18.989 | 17.724 / 20.209 | 17.611 / 19.212 | 1.15 % |

- **By median no fit depends on the run:** in every row all five medians are on the same side of both periods. The
  closest is 576x324 `premul100` heap, whose highest run median is 0.310 ms under 16.667 ms (inferred).
- **By `ns_max` some do.** 320x180 `opaque` mapped fails only through run 2 (17.287 ms); 576x324 `opaque` heap fails in
  runs 1, 3 and 4 and not in 2 and 5. 320x180 `premul100` mapped exceeds 16.667 ms in four runs, and 16.994 ms in two;
  its 23.689 ms in run 2 is a single run's outlier, and without that run it would still not fit (17.062 ms). The cause
  of the long iterations is not measured. (inferred)

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `6e24d3593fbe` (tip of `main` in the task's clone; a fetch from the remote failed, so a newer tip is not ruled out); harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 of harness, runner and conditions script equal on host and board ([`binaries.sha256`](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/raw/binaries.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory in the session user's home (on disk), removed at the end; nothing installed | observed 2026-12-30 |
| Board / OS / kernel | Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), kernel 6.6.138-7.6.1. Up 6 minutes when this session first logged in; not rebooted by this session: same boot id before and after the set | observed 2026-12-30 |
| Torizon check | `scripts/am62p-torizon-check.sh` before the set and at 18:51:04Z after the clean-up: `TORIZON UP` both times, R5F `offline` ([before](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/raw/torizon-check-before.txt), [after](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/raw/torizon-check-after.txt); boot id lines removed) | observed 2026-12-30 |
| Connector | `LVDS-1`, connected, mode `1024x600` | observed 2026-12-30 |
| Display client | **running**: the `slint-fx-demo` container (process `shader-effects`), not stopped. CPU load over the set 87.5 % of one core (process ticks every 10 s, 60 samples). It is not pinned; the samples found it last on cpu1 (12), cpu2 (25), cpu3 (22) and once on the bench's cpu0. A `tailscale` container was also up | observed 2026-12-30 |
| Command | `taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc ti,am62p5 --output 1920x1080 --sizes 288x162,320x180,352x198,384x216,512x288,576x324,640x360,720x405 --paths shadow-frame,shadow-frame-heapsrc`; 100 iterations (default); 192 cases per log | observed 2026-12-30 |
| How it was run | [`raw/wrap.sh`](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/raw/wrap.sh) as a transient systemd unit (`sudo systemd-run --collect --uid=torizon`, on cpu1-3), because a `nohup setsid` start does not survive the ssh session here (earlier page). It pins the governor with `sudo`, runs `precompose-bench-board-run.sh --cpu 0` and restores on exit, so the runner's own files say `pin=not requested` and `restore=not-pinned` | observed 2026-12-30 |
| Short run first | the same command with `--iterations 10`, before pinning: exit 0, 21 s. It only served to estimate the duration and is not used in any figure | observed 2026-12-30 |
| Mapping attribute | not measured | not measured |

## Governor, clock and temperature

| Moment (UTC) | governor | clock kHz | temperature, SoC zones main0, main1, main2 | Tag |
| --- | --- | --- | --- | --- |
| before pinning, 18:30:27 | `schedutil` | 1400000 | 78.5, 77.7, 78.3 °C | observed 2026-12-30 |
| pinned, before run 1, 18:30:28 | `performance` | 1400000 | 78.3, 77.9, 78.9 °C | observed 2026-12-30 |
| during, 578 samples, one per second | not sampled | 1400000 in all (the maximum) | 77.5 to 81.6 °C over the three zones | observed 2026-12-30 |
| pinned, after run 5, 18:40:20 | `performance` | 1400000 | 80.4, 80.0, 80.2 °C | observed 2026-12-30 |
| after restore, 18:40:20 | `schedutil` | 1400000 | 80.4, 79.8, 80.2 °C | observed 2026-12-30 |

SoC temperature over the whole set: 77.5 to 81.6 °C (observed 2026-12-30).

`time_in_state` of the policy, read just before pinning and just before the restore, grew only at 1400000 kHz
([before](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/raw/time-in-state-before.txt), [after](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/raw/time-in-state-after-pinned.txt), observed 2026-12-30), so
the clock did not leave its maximum during the set (inferred). Pin and restore lines: `PIN performance`,
`RESTORE schedutil ok`.

## Runs, pixel checks and verdict lines

| Run | start to end (UTC) | exit | log |
| --- | --- | --- | --- |
| 1 | 18:30:28 to 18:32:26 | 0 | [log](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-run1.log), [summary](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-run1-summary.md) |
| 2 | 18:32:26 to 18:34:25 | 0 | [log](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-run2.log), [summary](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-run2-summary.md) |
| 3 | 18:34:25 to 18:36:23 | 0 | [log](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-run3.log), [summary](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-run3-summary.md) |
| 4 | 18:36:23 to 18:38:21 | 0 | [log](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-run4.log), [summary](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-run4-summary.md) |
| 5 | 18:38:21 to 18:40:20 | 0 | [log](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-run5.log), [summary](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-run5-summary.md) |

All 5 runs exited 0 with empty stderr ([`a53.DONE`](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/raw/a53.DONE): `status=ok`, `runs_ok=5`), observed 2026-12-30.
A one-frame case fails the run unless the mapping holds exactly one blend of the overlay over the unblended base after
the timing (read from source, `tools/drm-harness/src/precompose.rs`), so every case passed its pixel check.

```
precompose-bench-runs.py:               Verdict: OK, 5 runs, 192 cases
each log (precompose-bench-summary.py): Verdict: OK, 192 cases parsed from a well-formed v1 log; timings only, not a display result.
```

## One-frame fit

Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 60 a53-run1.log ... a53-run5.log`. The two
separate-sum columns read `n/a` because the separate paths were not run. The output for the panel's rate is
[`a53-frame-fit-panel.md`](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-frame-fit-panel.md).

Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T18:30:28Z to 2026-12-30T18:38:21Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 288x162 | 288x162 | opaque | mapped | 1.960 | 9.369 | 0.206 | 11.690 | 3.55 | 13.824 | 16.667 | yes | yes | n/a | n/a |
| 288x162 | 288x162 | opaque | heap | 1.952 | 1.668 | 0.185 | 3.811 | 1.89 | 4.799 | 16.667 | yes | yes | n/a | n/a |
| 288x162 | 288x162 | premul100 | mapped | 1.949 | 9.998 | 0.206 | 12.310 | 1.74 | 14.413 | 16.667 | yes | yes | n/a | n/a |
| 288x162 | 288x162 | premul100 | heap | 1.935 | 1.913 | 0.193 | 4.064 | 1.17 | 5.109 | 16.667 | yes | yes | n/a | n/a |
| 288x162 | 288x162 | premul25 | mapped | 1.933 | 8.280 | 0.195 | 10.501 | 4.04 | 12.572 | 16.667 | yes | yes | n/a | n/a |
| 288x162 | 288x162 | premul25 | heap | 1.940 | 0.676 | 0.181 | 2.825 | 1.18 | 3.775 | 16.667 | yes | yes | n/a | n/a |
| 320x180 | 320x180 | opaque | mapped | 2.442 | 11.687 | 0.271 | 14.484 | 1.13 | 17.287 | 16.667 | yes | no | n/a | n/a |
| 320x180 | 320x180 | opaque | heap | 2.450 | 2.104 | 0.254 | 4.815 | 1.92 | 6.049 | 16.667 | yes | yes | n/a | n/a |
| 320x180 | 320x180 | premul100 | mapped | 2.466 | 12.432 | 0.268 | 15.211 | 2.99 | 23.689 | 16.667 | yes | no | n/a | n/a |
| 320x180 | 320x180 | premul100 | heap | 2.442 | 2.405 | 0.259 | 5.091 | 2.49 | 6.114 | 16.667 | yes | yes | n/a | n/a |
| 320x180 | 320x180 | premul25 | mapped | 2.451 | 10.296 | 0.251 | 13.169 | 1.97 | 15.284 | 16.667 | yes | yes | n/a | n/a |
| 320x180 | 320x180 | premul25 | heap | 2.438 | 0.832 | 0.237 | 3.527 | 2.33 | 5.737 | 16.667 | yes | yes | n/a | n/a |
| 352x198 | 352x198 | opaque | mapped | 2.931 | 14.095 | 0.311 | 17.384 | 0.33 | 20.059 | 16.667 | no | no | n/a | n/a |
| 352x198 | 352x198 | opaque | heap | 2.943 | 2.547 | 0.288 | 5.798 | 2.92 | 6.948 | 16.667 | yes | yes | n/a | n/a |
| 352x198 | 352x198 | premul100 | mapped | 2.948 | 15.021 | 0.300 | 18.286 | 0.39 | 20.458 | 16.667 | no | no | n/a | n/a |
| 352x198 | 352x198 | premul100 | heap | 2.944 | 2.863 | 0.300 | 6.142 | 1.98 | 7.580 | 16.667 | yes | yes | n/a | n/a |
| 352x198 | 352x198 | premul25 | mapped | 3.025 | 12.298 | 0.292 | 15.841 | 0.58 | 18.935 | 16.667 | yes | no | n/a | n/a |
| 352x198 | 352x198 | premul25 | heap | 2.930 | 1.012 | 0.281 | 4.240 | 1.82 | 5.382 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | mapped | 3.496 | 16.738 | 0.353 | 20.579 | 1.31 | 24.457 | 16.667 | no | no | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 3.475 | 3.002 | 0.342 | 6.860 | 1.60 | 8.227 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 3.499 | 17.817 | 0.362 | 21.626 | 1.25 | 26.349 | 16.667 | no | no | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 3.472 | 3.411 | 0.333 | 7.246 | 2.10 | 9.032 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 3.486 | 14.937 | 0.348 | 18.802 | 1.30 | 21.611 | 16.667 | no | no | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 3.454 | 1.223 | 0.323 | 5.030 | 8.67 | 9.171 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 6.178 | 29.506 | 0.598 | 36.460 | 0.45 | 46.775 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 6.224 | 5.261 | 0.588 | 12.140 | 1.15 | 13.863 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 6.180 | 31.567 | 0.556 | 38.422 | 0.80 | 48.324 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 6.112 | 5.941 | 0.587 | 12.710 | 1.38 | 14.268 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 6.192 | 26.255 | 0.555 | 33.228 | 0.44 | 38.328 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 6.181 | 2.112 | 0.535 | 8.891 | 2.90 | 10.800 | 16.667 | yes | yes | n/a | n/a |
| 576x324 | 576x324 | opaque | mapped | 7.907 | 37.407 | 0.687 | 45.961 | 0.75 | 55.374 | 16.667 | no | no | n/a | n/a |
| 576x324 | 576x324 | opaque | heap | 7.818 | 6.630 | 0.672 | 15.223 | 1.98 | 17.229 | 16.667 | yes | no | n/a | n/a |
| 576x324 | 576x324 | premul100 | mapped | 7.820 | 39.842 | 0.679 | 48.354 | 0.62 | 57.586 | 16.667 | no | no | n/a | n/a |
| 576x324 | 576x324 | premul100 | heap | 7.860 | 7.486 | 0.718 | 16.168 | 1.37 | 18.513 | 16.667 | yes | no | n/a | n/a |
| 576x324 | 576x324 | premul25 | mapped | 7.835 | 33.373 | 0.703 | 41.991 | 0.54 | 47.197 | 16.667 | no | no | n/a | n/a |
| 576x324 | 576x324 | premul25 | heap | 7.773 | 2.707 | 0.656 | 11.193 | 0.84 | 13.701 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 9.661 | 46.045 | 0.805 | 56.735 | 1.02 | 98.102 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 9.628 | 8.145 | 0.812 | 18.752 | 2.13 | 27.348 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 9.692 | 49.102 | 0.829 | 59.811 | 0.47 | 74.778 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 9.662 | 9.240 | 0.804 | 19.819 | 1.36 | 22.203 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 9.618 | 41.118 | 0.820 | 51.609 | 1.15 | 57.933 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 9.670 | 3.327 | 0.792 | 13.852 | 1.21 | 16.158 | 16.667 | yes | yes | n/a | n/a |
| 720x405 | 720x405 | opaque | mapped | 12.320 | 58.437 | 1.008 | 71.862 | 0.39 | 79.843 | 16.667 | no | no | n/a | n/a |
| 720x405 | 720x405 | opaque | heap | 12.451 | 10.295 | 1.021 | 23.754 | 1.37 | 33.385 | 16.667 | no | no | n/a | n/a |
| 720x405 | 720x405 | premul100 | mapped | 12.472 | 62.191 | 0.984 | 75.536 | 0.79 | 94.088 | 16.667 | no | no | n/a | n/a |
| 720x405 | 720x405 | premul100 | heap | 12.476 | 11.578 | 1.028 | 25.068 | 0.59 | 27.137 | 16.667 | no | no | n/a | n/a |
| 720x405 | 720x405 | premul25 | mapped | 12.347 | 52.045 | 0.990 | 65.428 | 0.48 | 72.111 | 16.667 | no | no | n/a | n/a |
| 720x405 | 720x405 | premul25 | heap | 12.299 | 4.218 | 1.023 | 17.611 | 1.15 | 20.209 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 288x162, 320x180; opaque heap: 288x162, 320x180, 352x198, 384x216, 512x288, 576x324; premul100 mapped: 288x162, 320x180; premul100 heap: 288x162, 320x180, 352x198, 384x216, 512x288, 576x324; premul25 mapped: 288x162, 320x180, 352x198; premul25 heap: 288x162, 320x180, 352x198, 384x216, 512x288, 576x324, 640x360.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

## Against the earlier page

No size here was run on the earlier page. Per pixel of the rectangle (`dst`), the one-frame medians here are 246 to 251
ns (mapped) and 81 to 84 ns (heap) for `opaque`, and 259 to 264 and 86 to 88 ns for `premul100` (inferred). For its
256x256 and 960x540 cases (set A) the earlier page has 245 to 250 and 81 to 83 ns, and 258 to 263 and 86 to 89 ns. The
two sessions agree (inferred).

## What an earlier session had left

An earlier session for the same measurement was cancelled without a report. The board had been booted at 18:21 UTC,
after that, by something other than this session (cause not measured). Found at 18:28 UTC: no runner, `drm-harness` or
sampler process, no bench directory, log, state or `.DONE` file in the home directory, `/tmp` or `/var/tmp`, and the
governor at `schedutil`. `/tmp` on this board is a tmpfs, so anything kept there was lost with the boot. Nothing was
reused or removed, and all five runs are new (observed 2026-12-30).

## Not measured

- Sizes between those run, and other shapes; the dumb-buffer mapping attribute; hardware counters.
- The one-frame time under `schedutil`, after an idle gap, on another core, or with the display demo stopped.
- Display: nothing was committed or shown. Commit to latch, and any presented composed frame.

## Left as found

Governor read back as `schedutil`; no bench, runner, sampler or unit left; the temporary directory removed;
`slint-fx-demo` untouched, with the same start time and restart count; no failed unit; no package or module installed, no
R5F firmware loaded, no reboot, no other boot chain, no display setting changed (observed 2026-12-30).

## Files

[`precompose-bench-fit-bounds-verdin-am62p-2026-12-30/`](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/): `a53-run1.log` to `a53-run5.log` with summaries, [`a53-runs.md`](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-runs.md),
[`a53-frame-fit-60hz.md`](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-frame-fit-60hz.md), [`a53-frame-fit-panel.md`](precompose-bench-fit-bounds-verdin-am62p-2026-12-30/a53-frame-fit-panel.md), and `raw/` (runner meta, `.DONE`, snapshots, samples, pin, state and restore files,
stderr, demo load, `time_in_state`, Torizon checks, wrapper).
