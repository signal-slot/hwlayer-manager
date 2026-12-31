# precompose-bench on the Toradex Luna SL1680: the largest overlay that fits one frame, observed 2026-12-30

`drm-harness precompose-bench --soc syna,dolphin-evk` on the Luna SL1680 (resource `luna`, 4x Cortex-A73), sizes
384x216, 512x288, 640x360, 800x450, 960x540 and 1280x720, paths `blend+sync`, `shadow-frame` and
`shadow-frame-heapsrc`: 5 runs on one core (cpu3), governor as found (`schedutil`). Plan #504, item `bounds-luna`. It
gives the 16:9 fit limits that [`precompose-bench-map-direct-sl1680-2026-12-30.md`](precompose-bench-map-direct-sl1680-2026-12-30.md)
and [`precompose-bench-sl1680-2026-12-30.md`](precompose-bench-sl1680-2026-12-30.md) did not measure; neither is modified.
Method and layout follow the [Armadillo-X2 page](precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios, fits,
differences and conclusions computed here), **not measured**. Board identifiers are not written here.

This is CPU time only. Nothing was displayed, and commit and latch are not included. A CPU blend is
not hardware composition: this is a non-milestone timing of a CPU blend on dumb buffers and it never counts toward M1, M2 or M3.

Corrected 2026-12-31: derived figures on this page were recomputed from the raw `ns_median` values; logs and measured medians are unchanged.

## Largest size that fits

Frame period 16.667 ms (inferred from the 60 Hz of the active mode 1920x1080@60, observed 2026-12-30). "Fits" means the
time is at most that period (inferred). "By median" is the median over 5 runs of each run's median of 100 iterations;
"by ns_max" is the largest single iteration over all 5 runs.

| kind | source (path) | largest fit by median | smallest not fitting by median | largest fit by ns_max | smallest not fitting by ns_max |
| --- | --- | --- | --- | --- | --- |
| opaque | mapped (`shadow-frame`) | 384x216 | 512x288 | 384x216 | 512x288 |
| opaque | heap (`shadow-frame-heapsrc`) | 960x540 | 1280x720 | 800x450 | 960x540 |
| premul100 | mapped (`shadow-frame`) | 384x216 | 512x288 | 384x216 | 512x288 |
| premul100 | heap (`shadow-frame-heapsrc`) | 800x450 | 960x540 | 800x450 | 960x540 |
| premul25 | mapped (`shadow-frame`) | 384x216 | 512x288 | 384x216 | 512x288 |
| premul25 | heap (`shadow-frame-heapsrc`) | 1280x720 | none tested | 1280x720 | none tested |

- Only the six sizes were run. Where the limit lies between a fitting size and the next one is not measured. All are
  16:9 (read from source: the `--sizes` given); other shapes of the same area are not measured.
- `premul25` blends a quarter of the pixels (`covered`), while the refresh and copy move the whole rectangle (read from
  source). No size above 1280x720 was run, so its heap limit is not bounded from above.
- A fit is for the CPU work alone. It does not say that a frame can be presented at 60 Hz. (inferred)

## The cells close to the limit

Table: `shadow-frame-heapsrc` one-frame total per run, ms, observed 2026-12-30. `ns_median` / `ns_max` of each run's 100 iterations.

| size, kind (heap) | run 1 | run 2 | run 3 | run 4 | run 5 | spread of medians |
| --- | --- | --- | --- | --- | --- | --- |
| 960x540 opaque | 15.844 / 16.106 | 15.888 / 16.476 | 16.013 / 17.234 | 15.873 / 16.812 | 15.873 / 16.659 | 1.06 % |
| 960x540 premul100 | 16.698 / 17.054 | 16.764 / 17.471 | 16.843 / 17.138 | 16.738 / 17.127 | 16.879 / 17.396 | 1.08 % |
| 1280x720 premul25 | 14.854 / 16.211 | 14.872 / 15.419 | 14.956 / 16.338 | 14.913 / 15.635 | 14.952 / 15.498 | 0.69 % |

- **960x540 opaque, heap:** the spread does not decide the fit by median. All five medians are under 16.667 ms; the
  highest is 0.654 ms under. By the largest iteration it does decide: runs 3 and 4 exceed the period (17.234 and 16.812
  ms) and runs 1, 2 and 5 do not, so three of the five runs taken alone would read "fits" (inferred). The set as a
  whole does not fit by `ns_max`.
- **960x540 premul100, heap:** the spread does not decide the fit in this set. All five medians are over the period, the
  lowest by only 0.031 ms, and all five `ns_max` are over it (inferred). The margin of the median of medians, 0.097 ms,
  is smaller than the 0.180 ms between the lowest and highest run, so another session could read differently for single
  runs (inferred). The [earlier page](precompose-bench-sl1680-2026-12-30.md) has 16.923 ms, also over.
- 960x540 opaque, heap, read 15.713 ms on that earlier page and 15.873 ms here (+1.0 %, inferred), from another build
  and session. The cause of the difference is not measured.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `1eabbd76` (no change to harness or scripts) | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; the board's sha256 sums equalled the host's ([`binaries.sha256`](precompose-bench-fit-bounds-sl1680-2026-12-30/binaries.sha256)) | observed 2026-12-30 |
| Runner | `precompose-bench-board-run.sh` with `precompose-board-conditions.sh`, `--runs 5 --cpu 3 --pin-governor --interval 0.5`, in a `mktemp -d` directory in the session user's home, inside one ssh session held open with keepalives (not detached: the earlier page of this board records that a detached set was stopped when its session ended) | observed 2026-12-30 |
| Board / kernel | Toradex Luna SL1680, `Linux 6.12.11`; up 5 days, not rebooted | observed 2026-12-30 |
| Command | `taskset -c 3 ./drm-harness precompose-bench --device /dev/dri/card0 --soc syna,dolphin-evk --sizes 384x216,512x288,640x360,800x450,960x540,1280x720 --paths blend+sync,shadow-frame,shadow-frame-heapsrc`; all kinds, 100 iterations; 162 `BENCH` lines per log | observed 2026-12-30 |
| Runs | 5 of 5 exit 0, stderr empty, back to back, 14:30:45 to 14:53:22 UTC, about 4.5 min each; runner `status=ok` | observed 2026-12-30 |
| Pixel checks | the harness checks the mapping after the timing of every one-frame case and fails the run on a mismatch (read from source); no run failed. `blend+sync` cases are not claimed to be pixel checked | observed 2026-12-30 |
| Output / mode | 1920x1080 XR24 (log header); HDMI-A-1 connected; its CRTC mode `1920x1080@60` ([`props-before.txt`](precompose-bench-fit-bounds-sl1680-2026-12-30/props-before.txt), `composition-drm` example `props`, read-only) | observed 2026-12-30 |
| Display client | no compositor or other display client seen in `ps` before or after ([`clients-before.txt`](precompose-bench-fit-bounds-sl1680-2026-12-30/clients-before.txt), [`clients-after.txt`](precompose-bench-fit-bounds-sl1680-2026-12-30/clients-after.txt), most kernel threads removed), and `docker ps` listed only the `usbmuxd` and `tailscale` containers. File descriptors of other users' processes were not read, so this is not exhaustive. The primary plane (40) held a framebuffer on the CRTC (owner not measured). No display service unit was found. Nothing was stopped | observed 2026-12-30 |
| cpufreq governor | before and after: `schedutil` (policy0, cpu0-3). The session user cannot write it: `PIN skipped scaling_governor not writable`, at the end `RESTORE schedutil ok`. `performance` is **not measured** | observed 2026-12-30 |
| Clock | snapshots before and after 2100000 kHz (min 800000, max 2100000). During: all 2676 samples of cpu3, every 0.5 s, read 2100000 kHz. A change shorter than that would not show (inferred) | observed 2026-12-30 |
| Temperature (`bsm_thermal`) | before 36.0 °C, after 38.0 °C, during 36.0 to 39.0 °C | observed 2026-12-30 |
| Mapping attribute | dumb-buffer mapping attribute: not measured | not measured |

## One-frame fit

Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 60 bench-run?.log` (exit 0). The two separate-sum
columns read `n/a` because the separate paths were not run.

Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T14:30:45Z to 2026-12-30T14:48:51Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 0.567 | 11.280 | 0.068 | 11.915 | 0.04 | 12.854 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 0.568 | 1.757 | 0.070 | 2.396 | 0.98 | 2.771 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 0.570 | 12.363 | 0.085 | 13.014 | 0.09 | 13.950 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 0.568 | 1.936 | 0.076 | 2.588 | 0.77 | 3.092 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 0.569 | 10.687 | 0.090 | 11.345 | 0.20 | 12.336 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 0.568 | 0.600 | 0.082 | 1.251 | 1.22 | 1.584 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 1.026 | 20.120 | 0.324 | 21.474 | 0.20 | 22.347 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 1.022 | 3.153 | 0.321 | 4.521 | 1.36 | 5.046 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 1.010 | 22.036 | 0.315 | 23.367 | 0.16 | 24.215 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 1.022 | 3.589 | 0.318 | 4.948 | 2.23 | 5.497 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 1.020 | 19.037 | 0.313 | 20.372 | 0.11 | 21.285 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 1.016 | 1.109 | 0.302 | 2.430 | 1.10 | 2.864 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 1.633 | 31.530 | 0.554 | 33.726 | 0.10 | 34.794 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 1.631 | 4.948 | 0.534 | 7.131 | 2.18 | 7.769 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 1.603 | 34.374 | 0.530 | 36.526 | 0.13 | 37.788 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 1.630 | 5.524 | 0.531 | 7.695 | 1.99 | 8.121 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 1.626 | 29.770 | 0.473 | 31.881 | 0.11 | 34.351 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 1.619 | 1.802 | 0.412 | 3.861 | 1.21 | 4.413 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 2.548 | 49.280 | 0.746 | 52.590 | 0.08 | 55.911 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 2.609 | 7.703 | 0.746 | 11.058 | 2.06 | 12.039 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 2.616 | 53.738 | 0.759 | 57.097 | 0.15 | 58.303 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 2.605 | 8.568 | 0.749 | 11.929 | 1.82 | 12.672 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 2.607 | 46.528 | 0.669 | 49.821 | 0.08 | 50.983 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 2.621 | 2.797 | 0.637 | 6.073 | 0.90 | 6.871 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 3.838 | 70.948 | 0.943 | 75.762 | 0.10 | 77.136 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 3.850 | 11.072 | 0.950 | 15.873 | 1.06 | 17.234 | 16.667 | yes | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 3.845 | 77.341 | 0.957 | 82.155 | 0.08 | 83.461 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 3.727 | 12.118 | 0.911 | 16.764 | 1.08 | 17.471 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 3.844 | 66.902 | 0.878 | 71.644 | 0.05 | 73.937 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 3.842 | 3.926 | 0.864 | 8.642 | 0.60 | 9.469 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | opaque | mapped | 7.043 | 126.052 | 1.402 | 134.541 | 0.09 | 136.822 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | opaque | heap | 6.712 | 19.624 | 1.362 | 27.725 | 0.52 | 29.111 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | mapped | 7.185 | 137.378 | 1.442 | 145.994 | 0.10 | 147.579 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | heap | 7.134 | 21.171 | 1.382 | 29.648 | 0.93 | 30.780 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | mapped | 7.096 | 118.828 | 1.406 | 127.340 | 0.16 | 128.926 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | heap | 6.718 | 6.823 | 1.339 | 14.913 | 0.69 | 16.338 | 16.667 | yes | yes | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 384x216; opaque heap: 384x216, 512x288, 640x360, 800x450, 960x540; premul100 mapped: 384x216; premul100 heap: 384x216, 512x288, 640x360, 800x450; premul25 mapped: 384x216; premul25 heap: 384x216, 512x288, 640x360, 800x450, 960x540, 1280x720.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

## One-frame total against in-place blend+sync

Table: in-place CPU blend (`blend+sync`) against the one-frame shadow total, observed 2026-12-30. Medians over 5 runs of
`ns_median`; `ns_max` is the largest over all runs; fits and ratios are inferred.

| size | kind | blend+sync ms | ns_max ms | fits (median / ns_max) | shadow-frame ms | frame / blend+sync | frame-heapsrc ms | heapsrc / blend+sync |
|---|---|---|---|---|---|---|---|---|
| 384x216 | opaque | 18.553 | 19.527 | no / no | 11.915 | 0.642 | 2.396 | 0.129 |
| 384x216 | premul100 | 19.599 | 21.187 | no / no | 13.014 | 0.664 | 2.588 | 0.132 |
| 384x216 | premul25 | 12.479 | 13.160 | yes / yes | 11.345 | 0.909 | 1.251 | 0.100 |
| 512x288 | opaque | 32.994 | 33.889 | no / no | 21.474 | 0.651 | 4.521 | 0.137 |
| 512x288 | premul100 | 34.850 | 35.578 | no / no | 23.367 | 0.670 | 4.948 | 0.142 |
| 512x288 | premul25 | 22.175 | 23.851 | no / no | 20.372 | 0.919 | 2.430 | 0.110 |
| 640x360 | opaque | 51.409 | 52.465 | no / no | 33.726 | 0.656 | 7.131 | 0.139 |
| 640x360 | premul100 | 54.047 | 55.637 | no / no | 36.526 | 0.676 | 7.695 | 0.142 |
| 640x360 | premul25 | 34.580 | 35.711 | no / no | 31.881 | 0.922 | 3.861 | 0.112 |
| 800x450 | opaque | 80.621 | 83.075 | no / no | 52.590 | 0.652 | 11.058 | 0.137 |
| 800x450 | premul100 | 84.755 | 86.802 | no / no | 57.097 | 0.674 | 11.929 | 0.141 |
| 800x450 | premul25 | 54.173 | 56.198 | no / no | 49.821 | 0.920 | 6.073 | 0.112 |
| 960x540 | opaque | 116.040 | 117.816 | no / no | 75.762 | 0.653 | 15.873 | 0.137 |
| 960x540 | premul100 | 121.991 | 124.290 | no / no | 82.155 | 0.673 | 16.764 | 0.137 |
| 960x540 | premul25 | 77.915 | 80.864 | no / no | 71.644 | 0.920 | 8.642 | 0.111 |
| 1280x720 | opaque | 206.381 | 208.463 | no / no | 134.541 | 0.652 | 27.725 | 0.134 |
| 1280x720 | premul100 | 217.056 | 220.314 | no / no | 145.994 | 0.673 | 29.648 | 0.137 |
| 1280x720 | premul25 | 138.517 | 141.107 | no / no | 127.340 | 0.919 | 14.913 | 0.108 |

- `blend+sync` fits the frame period only for `premul25` at 384x216 (inferred).
- With the mapped overlay the one-frame total is 0.64 to 0.68 of `blend+sync` for `opaque` and `premul100` and 0.91 to
  0.92 for `premul25`; with the heap overlay it is 0.10 to 0.14 (inferred).
- The two sides are not the same work (read from source,
  [`precompose-bench-summary-README.md`](../../scripts/precompose-bench-summary-README.md)): `blend+sync` blends in place
  over its own earlier result and reads the overlay from a mapped buffer, and the one-frame path blends over a freshly
  refreshed rectangle.

## Logs and verdict lines

In [`precompose-bench-fit-bounds-sl1680-2026-12-30/`](precompose-bench-fit-bounds-sl1680-2026-12-30/): `bench-run1.log` to `bench-run5.log` with `.err` (all empty) and `-summary.txt` files, the runner's
meta, snapshot, sample, pin, restore, state and `.DONE` files, the whole output of `precompose-bench-runs.py`
([`bench-runs.txt`](precompose-bench-fit-bounds-sl1680-2026-12-30/bench-runs.txt)) and of the fit tool ([`frame-fit.txt`](precompose-bench-fit-bounds-sl1680-2026-12-30/frame-fit.txt)).

```
precompose-bench-runs.py:                    Verdict: OK, 5 runs, 162 cases
each log (precompose-bench-summary.py):      Verdict: OK, 162 cases parsed from a well-formed v1 log; timings only, not a display result.
```

## Not measured

- The `performance` governor.
- The dumb-buffer mapping attribute, hardware counters and cache behaviour.
- Display: nothing was committed or shown, and no picture was judged. Commit to latch, and any presented composed frame.
- The other three cores, sizes between or above those run, other shapes or output modes, a running display client, and
  the one-frame time after an idle period.

## Left as found

Governor read back as `schedutil`; the `props` dump of the planes, CRTCs and connectors was identical before and after;
no `drm-harness` or runner process left; the temporary directory removed; both containers still running; no package or
module installed; no reboot (observed 2026-12-30). No display unit was found on the board, so none was stopped or restarted; `getty@tty1` was active
after the session. `systemctl --failed` lists one user session scope that failed on 2026-12-25, before this session.
