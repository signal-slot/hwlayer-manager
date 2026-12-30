# precompose-bench on the Raspberry Pi 4: the largest overlay that fits one frame, observed 2026-12-30

`drm-harness precompose-bench --soc raspberrypi,4-model-b --output 1920x1080` on the Raspberry Pi 4 Model B (BCM2711,
Cortex-A72, vc4), one core (cpu2), sizes 384x216, 512x288, 640x360, 800x450, 960x540 and 1280x720, kinds `opaque`,
`premul100` and `premul25`, paths `blend+sync`, `shadow-frame` and `shadow-frame-heapsrc`, 5 runs under the governor as
found (`ondemand`). Plan #504, item `bounds-rpi4`. It narrows the gaps left by
[`precompose-bench-rpi4-2026-12-30.md`](precompose-bench-rpi4-2026-12-30.md), which is not modified.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios, fits,
differences and conclusions computed here), **not measured**. Board identifiers are not written here.

**The 1920x1080 buffer gives a blend timing, not a displayed frame.** The board shows 1080x1080, and the bench commits
nothing (read from source). This is CPU time only: commit and latch are not included.
A CPU blend is not hardware composition: this is a non-milestone timing on dumb buffers and it never counts toward M1, M2 or M3.

## Largest size that fits

Two periods are compared (both inferred): the frame period 16.667 ms of 60 Hz, and 16.648 ms from the mode the board
shows, 1080x1080 @ 60.069 Hz ([`probe.txt`](precompose-bench-fit-bounds-rpi4-2026-12-30/probe.txt), observed 2026-12-30; the earlier page wrote 16.647 ms from
60.07 Hz). **Every entry below is the same against 16.667, 16.648 and 16.647 ms** (inferred). "Fits" means the time is
at most the period.

Table 1: one-frame blend totals in ms (observed 2026-12-30), largest size that fits and smallest that does not (inferred).

The mapped overlay is `shadow-frame`, the heap overlay `shadow-frame-heapsrc`. "Median" is
the median over 5 runs of each run's `ns_median`; `ns_max` is the largest single iteration of all 5 runs.

| kind | overlay source | median: largest that fits | median: smallest that does not | ns_max: largest that fits | ns_max: smallest that does not |
| --- | --- | --- | --- | --- | --- |
| opaque | mapped | 384x216 (12.993) | 512x288 (23.324) | none tested | 384x216 (17.084) |
| opaque | heap | 960x540 (14.478) | 1280x720 (25.564) | 960x540 (16.485) | 1280x720 (27.931) |
| premul100 | mapped | 384x216 (13.838) | 512x288 (24.722) | 384x216 (15.631) | 512x288 (26.509) |
| premul100 | heap | 960x540 (16.177) | 1280x720 (28.085) | 640x360 (13.708) | 800x450 (17.788) |
| premul25 | mapped | 640x360 (15.777) | 800x450 (24.731) | 512x288 (11.654) | 640x360 (18.676) |
| premul25 | heap | 1280x720 (15.358) | none tested | 960x540 (11.219) | 1280x720 (17.923) |

- By median, all tested sizes up to the largest that fits also fit, and all larger ones do not (inferred).
- Only these six sizes were run. Where the limit lies between a fitting size and the next one is not measured. All are
  16:9; other shapes of the same area are not measured.
- `premul100` heap is close by median at 960x540: 0.47 ms under 16.648 ms (inferred).
- 1280x720 is wider than the 1080x1080 mode. In the 1920x1080 buffer it is not clipped, so its comparison with that
  mode's period says nothing about what this panel could show (inferred).
- A fit is for the CPU work alone. It does not say that a frame can be presented at 60 Hz (inferred).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `bbb75c2ddf19` (tip of `main` in the task's clone; a fetch from the remote failed, so a newer tip is not ruled out); harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; the board's sha256 sums equalled the host's ([`binaries.sha256`](precompose-bench-fit-bounds-rpi4-2026-12-30/binaries.sha256), [`board.sha256`](precompose-bench-fit-bounds-rpi4-2026-12-30/board.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory in the session user's home (on disk), removed at the end | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 4 Model B, `Linux 6.12.62+rpt-rpi-v8`; not rebooted | observed 2026-12-30 |
| DRM device and mode | `/dev/dri/card1` (`vc4`), CRTC 1080x1080 @ 60.069 Hz (`probe`, built from the same commit, reads only, run after the bench) | observed 2026-12-30 |
| Display client | none before and after the set (`pgrep -x` for weston, labwc, wayfire, Xorg, Xwayland, sway, cage, kwin_wayland, gnome-shell, lightdm, drm-harness: [`state-before.txt`](precompose-bench-fit-bounds-rpi4-2026-12-30/state-before.txt), [`state-after.txt`](precompose-bench-fit-bounds-rpi4-2026-12-30/state-after.txt)); not scanned during the runs. Nothing was stopped | observed 2026-12-30 |
| Other load | the board's background services, Docker among them, were left running; 1-minute load 0.07 before the set | observed 2026-12-30 |
| Runner | `precompose-bench-board-run.sh`, 5 runs, `--cpu 2 --pin-governor`, started detached with `nohup setsid` from a wrapper ([`session.sh.txt`](precompose-bench-fit-bounds-rpi4-2026-12-30/session.sh.txt)) | observed 2026-12-30 |
| Bench arguments | `--device /dev/dri/card1 --soc raspberrypi,4-model-b --output 1920x1080 --paths blend+sync,shadow-frame,shadow-frame-heapsrc --sizes 384x216,512x288,640x360,800x450,960x540,1280x720`; 100 iterations (default) | observed 2026-12-30 |
| CPU pinning | `taskset -c 2` for the bench; the sampler was not pinned | observed 2026-12-30 |
| Mapping attribute | not measured | not measured |

## Governor, clock, temperature and throttling

The session user cannot write the governor file, so `performance` was **not** pinned: the pin step printed
`PIN skipped scaling_governor not writable` ([`a-pin.txt`](precompose-bench-fit-bounds-rpi4-2026-12-30/a-pin.txt)), and `sudo` was not used. The restore step
printed `RESTORE ondemand ok` ([`a-restore.txt`](precompose-bench-fit-bounds-rpi4-2026-12-30/a-restore.txt)). Both observed 2026-12-30.

| Moment (UTC) | governor | clock kHz | temperature `cpu-thermal` | `vcgencmd get_throttled` | Tag |
| --- | --- | --- | --- | --- | --- |
| before, 16:11:19 | `ondemand` | 1800000 | 67.7 °C | `0x0` | observed 2026-12-30 |
| 1114 samples, one per second, 16:11:20 to 16:29:59 | not sampled | 1800000 in all (the maximum) | 67.7 to 80.3 °C, median 77.4 °C | not sampled | observed 2026-12-30 |
| after, 16:29:59 | `ondemand` | 1800000 | 78.9 °C | `0x0` | observed 2026-12-30 |

The throttle word keeps a sticky bit for any event since boot, so `0x0` after the set means none occurred (inferred
from the firmware's documented meaning of the word, not checked here). The one-second samples cannot show a clock change
shorter than that (inferred). The time of a frame that starts after an idle period, at a lower `ondemand` clock, is not
measured.

## One-frame fit

Output of `python3 -I scripts/precompose-frame-fit.py --refresh-hz 60 a-run1.log ... a-run5.log`. The two separate-sum
columns read `n/a` because the separate paths were not run. The output with `--refresh-hz 60.069` is
[`a-frame-fit-mode.md`](precompose-bench-fit-bounds-rpi4-2026-12-30/a-frame-fit-mode.md).

Table: precompose-bench one-frame path (refresh, blend, copy) over 5 runs, observed 2026-12-30T16:11:20Z to 2026-12-30T16:26:15Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 0.577 | 12.290 | 0.118 | 12.993 | 0.25 | 17.084 | 16.667 | yes | no | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 0.622 | 1.516 | 0.121 | 2.266 | 1.44 | 2.848 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 0.609 | 13.104 | 0.120 | 13.838 | 0.17 | 15.631 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 0.608 | 1.700 | 0.126 | 2.437 | 1.84 | 4.089 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 0.622 | 4.790 | 0.114 | 5.527 | 0.21 | 6.656 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 0.608 | 0.538 | 0.118 | 1.268 | 1.07 | 1.436 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 1.084 | 21.918 | 0.298 | 23.324 | 0.37 | 25.484 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 1.045 | 2.680 | 0.341 | 4.073 | 1.43 | 5.240 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 1.038 | 23.368 | 0.298 | 24.722 | 0.47 | 26.509 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 1.090 | 3.131 | 0.342 | 4.571 | 0.92 | 5.634 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 1.102 | 8.534 | 0.278 | 9.925 | 0.51 | 11.654 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 1.097 | 0.989 | 0.335 | 2.441 | 0.78 | 3.477 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 1.748 | 34.341 | 0.682 | 36.780 | 0.11 | 43.067 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 1.756 | 4.167 | 0.628 | 6.567 | 0.70 | 7.761 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 1.684 | 36.621 | 0.683 | 38.993 | 0.10 | 44.605 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 1.748 | 5.002 | 0.641 | 7.406 | 1.15 | 13.708 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 1.743 | 13.367 | 0.648 | 15.777 | 0.30 | 18.676 | 16.667 | yes | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 1.682 | 1.686 | 0.514 | 3.893 | 0.71 | 5.246 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 2.780 | 53.655 | 1.039 | 57.473 | 0.05 | 66.222 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 2.763 | 6.469 | 0.884 | 10.118 | 0.25 | 11.843 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 2.782 | 57.228 | 1.031 | 61.062 | 0.07 | 65.134 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 2.792 | 7.626 | 0.895 | 11.323 | 0.12 | 17.788 | 16.667 | yes | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 2.787 | 20.949 | 0.984 | 24.731 | 0.11 | 26.928 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 2.792 | 2.596 | 0.825 | 6.215 | 0.23 | 8.817 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 4.037 | 77.227 | 1.330 | 82.627 | 0.08 | 88.761 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 4.007 | 9.268 | 1.182 | 14.478 | 0.16 | 16.485 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 4.009 | 82.389 | 1.351 | 87.743 | 0.12 | 94.771 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 4.018 | 10.959 | 1.186 | 16.177 | 0.38 | 18.778 | 16.667 | yes | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 4.002 | 30.107 | 1.263 | 35.399 | 0.13 | 41.923 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 3.932 | 3.634 | 1.123 | 8.706 | 0.50 | 11.219 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | opaque | mapped | 7.210 | 137.214 | 2.047 | 146.502 | 0.05 | 154.568 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | opaque | heap | 7.195 | 16.458 | 1.875 | 25.564 | 0.58 | 27.931 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | mapped | 7.198 | 146.372 | 2.031 | 155.603 | 0.02 | 169.015 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | heap | 7.152 | 19.051 | 1.874 | 28.085 | 0.34 | 31.054 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | mapped | 7.211 | 53.463 | 1.994 | 62.678 | 0.15 | 68.492 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | heap | 7.148 | 6.324 | 1.880 | 15.358 | 0.38 | 17.923 | 16.667 | yes | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 384x216; opaque heap: 384x216, 512x288, 640x360, 800x450, 960x540; premul100 mapped: 384x216; premul100 heap: 384x216, 512x288, 640x360, 800x450, 960x540; premul25 mapped: 384x216, 512x288, 640x360; premul25 heap: 384x216, 512x288, 640x360, 800x450, 960x540, 1280x720.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

## In-place blend+sync against the one-frame total

Table 2: in-place CPU blend (`blend+sync`) against the one-frame shadow totals, observed 2026-12-30. Medians over 5 runs
of `ns_median`; `ns_max` is the largest over all runs; fits (16.667 ms) and ratios are inferred.

| size | kind | blend+sync ms | ns_max ms | fits (median / ns_max) | shadow-frame ms | frame / blend+sync | frame-heapsrc ms | heapsrc / blend+sync |
|---|---|---|---|---|---|---|---|---|
| 384x216 | opaque | 17.160 | 21.604 | no / no | 12.993 | 0.757 | 2.266 | 0.132 |
| 384x216 | premul100 | 17.895 | 19.595 | no / no | 13.838 | 0.773 | 2.437 | 0.136 |
| 384x216 | premul25 | 5.981 | 6.520 | yes / yes | 5.527 | 0.924 | 1.268 | 0.212 |
| 512x288 | opaque | 30.504 | 33.495 | no / no | 23.324 | 0.765 | 4.073 | 0.134 |
| 512x288 | premul100 | 31.831 | 33.619 | no / no | 24.722 | 0.777 | 4.571 | 0.144 |
| 512x288 | premul25 | 10.629 | 11.937 | yes / yes | 9.925 | 0.934 | 2.441 | 0.230 |
| 640x360 | opaque | 47.555 | 53.028 | no / no | 36.780 | 0.773 | 6.567 | 0.138 |
| 640x360 | premul100 | 49.637 | 54.974 | no / no | 38.993 | 0.786 | 7.406 | 0.149 |
| 640x360 | premul25 | 16.605 | 18.450 | yes / no | 15.777 | 0.950 | 3.893 | 0.234 |
| 800x450 | opaque | 74.515 | 78.939 | no / no | 57.473 | 0.771 | 10.118 | 0.136 |
| 800x450 | premul100 | 77.759 | 83.504 | no / no | 61.062 | 0.785 | 11.323 | 0.146 |
| 800x450 | premul25 | 26.102 | 27.965 | no / no | 24.731 | 0.947 | 6.215 | 0.238 |
| 960x540 | opaque | 107.292 | 120.922 | no / no | 82.627 | 0.770 | 14.478 | 0.135 |
| 960x540 | premul100 | 111.961 | 118.384 | no / no | 87.743 | 0.784 | 16.177 | 0.144 |
| 960x540 | premul25 | 37.449 | 42.205 | no / no | 35.399 | 0.945 | 8.706 | 0.232 |
| 1280x720 | opaque | 190.729 | 201.200 | no / no | 146.502 | 0.768 | 25.564 | 0.134 |
| 1280x720 | premul100 | 199.034 | 207.393 | no / no | 155.603 | 0.782 | 28.085 | 0.141 |
| 1280x720 | premul25 | 66.568 | 70.404 | no / no | 62.678 | 0.942 | 15.358 | 0.231 |

- In place, only `premul25` fits by median, up to 640x360 (16.605 ms; 0.043 ms under 16.648 ms), and by `ns_max` up to
  512x288. No `opaque` or `premul100` size fits (inferred).
- The one-frame total is 0.76 to 0.79 of `blend+sync` for `opaque` and `premul100` with the mapped overlay and 0.13 to
  0.15 with the heap overlay; for `premul25` it is 0.92 to 0.95 and 0.21 to 0.24 (inferred).
- The two sides are not the same work (read from source,
  [`precompose-bench-summary-README.md`](../../scripts/precompose-bench-summary-README.md)): `blend+sync` blends in place
  over its own earlier result, reads the overlay from a mapped buffer and includes the sync brackets.

## Against the earlier page

At 960x540 with the same `--output 1920x1080`, the six one-frame medians differ by less than 1 % from set A of
[`precompose-bench-rpi4-2026-12-30.md`](precompose-bench-rpi4-2026-12-30.md) (inferred). The other five sizes were not
run there.

## Pixel checks, logs and verdict lines

All 5 runs exited 0 with empty stderr ([`a.DONE`](precompose-bench-fit-bounds-rpi4-2026-12-30/a.DONE): `status=ok`, `runs_ok=5`, `restore=ok`;
[`a-meta.txt`](precompose-bench-fit-bounds-rpi4-2026-12-30/a-meta.txt)), observed 2026-12-30. A one-frame case fails the run unless the mapping holds exactly one
blend of the overlay over the unblended base after the timing, so both `shadow-frame` paths passed their pixel check in
every case. `blend+sync` is only checked for having written pixels (read from source,
`tools/drm-harness/src/precompose.rs`).

In [`precompose-bench-fit-bounds-rpi4-2026-12-30/`](precompose-bench-fit-bounds-rpi4-2026-12-30/): `a-run1.log` to `a-run5.log` with their `.err` files, the runner's meta, snapshot, sample, pin, state,
restore and `.DONE` files, the output of `precompose-bench-runs.py` ([`a-runs.md`](precompose-bench-fit-bounds-rpi4-2026-12-30/a-runs.md)) and of the fit tool
([`a-frame-fit-60hz.md`](precompose-bench-fit-bounds-rpi4-2026-12-30/a-frame-fit-60hz.md), [`a-frame-fit-mode.md`](precompose-bench-fit-bounds-rpi4-2026-12-30/a-frame-fit-mode.md)).

```
precompose-bench-runs.py:               Verdict: OK, 5 runs, 162 cases
each log (precompose-bench-summary.py): Verdict: OK, 162 cases parsed from a well-formed v1 log; timings only, not a display result.
```

## Not measured

- The dumb-buffer mapping attribute, hardware counters and cache behaviour.
- Display: nothing was committed or shown, and no picture was judged.
- Commit to latch, and any presented composed frame.
- The `performance` governor, and the one-frame time after an idle period.
- The separately measured parts and sizes between those run.

## Left as found

Governor read back as `ondemand`; no `drm-harness`, runner, sampler or wrapper process left; the temporary directory
removed; 21 services running, no failed unit, `ssh` and the tty1 getty active, the HDMI output still enabled; no package
installed, no module loaded, no reboot, no mode, boot, udev or DRM setting changed (observed 2026-12-30).
