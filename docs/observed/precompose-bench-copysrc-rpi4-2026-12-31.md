# precompose-bench on the Raspberry Pi 4: one frame with the overlay copied to heap first, observed 2026-12-31

`drm-harness precompose-bench` on the Raspberry Pi 4 Model B (BCM2711, Cortex-A72, vc4), one core (cpu2): the three
one-frame paths in one log, 5 runs, under the governor as found (`ondemand`). `shadow-frame` blends from the mapped
overlay, `shadow-frame-heapsrc` from a heap overlay prepared before the timing, and `shadow-frame-copysrc` copies the
mapped overlay to heap inside the timed iteration and blends from that copy (option S3 of
[`drm-blender-shadow-options.md`](../drm-blender-shadow-options.md), read from source). Plan #504, item `copysrc-rpi4`.
Build and run follow [`precompose-bench-paced-rpi4-2026-12-30.md`](precompose-bench-paced-rpi4-2026-12-30.md)
(not modified), back to back (no `--gap-us`).

Tags: **observed 2026-12-31** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios, fits,
differences and explanations computed or concluded here), **not measured**. Board identifiers are not written here.

**`--output 1920x1080` gives full-size buffers, not a displayed frame**: the sink is 1080x1080 and the bench commits
nothing (read from source). This is CPU time on dumb buffers only. A CPU blend is not hardware composition: this is a
non-milestone timing and it never counts toward M1, M2 or M3.

## Summary

Frame period: 16.667 ms, a hypothetical 1920x1080 at 60 Hz (inferred). Ratios and fits below are inferred from
observed times.

- **Is `shadow-frame-copysrc` faster than `shadow-frame`? Yes, in all 15 cases.** Its median total is 0.214 to 0.364
  times that of `shadow-frame`, and in every case the ranges of the five per-run medians do not overlap. It is 1.231 to
  1.489 times `shadow-frame-heapsrc`.
- **Does it fit where `shadow-frame-heapsrc` fits and `shadow-frame` does not? Not everywhere.** By median there are 5
  such cases; `copysrc` fits in 3 (1920x120 `opaque` and `premul100`, 960x540 `premul25`) and **not** in 2: 960x540
  `opaque` (18.573 ms; heap 14.535) and `premul100` (20.319 ms; heap 16.152). By largest iteration there are 4 such
  cases (1920x120 all three kinds, 960x540 `premul25`) and `copysrc` fits in all 4.
- **Overlay copy against refresh** (two parts of the same `copysrc` iterations, ratio of medians): 0.996 to 1.008 at
  1920x1080, 1.000 to 1.006 at 960x540, 1.092 to 1.102 at 1920x120, and 0.871 to 1.038 at 64x64 and 256x256. The
  assumption of equal cost holds to 1 % at the two largest sizes and to about 10 % at 1920x120; at 64x64 the two differ
  by at most 5 µs.
- **1920x1080** fits with no path (33 to 350 ms by median).
- **`performance`: not measured.** The governor file is writable by root only; it was not changed and `sudo` was not used.

## Which sizes fit

Sizes tested: 64x64, 256x256, 1920x120, 960x540, 1920x1080. All fits inferred, frame period 16.667 ms.

| total | kind | sizes that fit by median | sizes that fit by largest iteration |
| --- | --- | --- | --- |
| `shadow-frame` | opaque | 64x64, 256x256 | 64x64, 256x256 |
| `shadow-frame` | premul100 | 64x64, 256x256 | 64x64, 256x256 |
| `shadow-frame` | premul25 | 64x64, 256x256, 1920x120 | 64x64, 256x256 |
| `shadow-frame-heapsrc` | opaque | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120 |
| `shadow-frame-heapsrc` | premul100 | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120 |
| `shadow-frame-heapsrc` | premul25 | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120, 960x540 |
| `shadow-frame-copysrc` | opaque | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| `shadow-frame-copysrc` | premul100 | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| `shadow-frame-copysrc` | premul25 | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120, 960x540 |

Table 1: one-frame shadow blend totals, median / largest iteration in ms, observed 2026-12-31; ratios of medians inferred. "Median" is the median of the 5 runs' `ns_median`; "largest" is the largest `ns_max` of the 5 runs (one iteration of 500).

| size | kind | shadow-frame blend total | shadow-frame-heapsrc blend total | shadow-frame-copysrc blend total | copysrc / shadow-frame | copysrc / heapsrc |
| --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.642 / 0.809 | 0.113 / 0.155 | 0.143 / 0.233 | 0.223 | 1.271 |
| 64x64 | premul100 | 0.682 / 0.816 | 0.122 / 0.168 | 0.152 / 0.219 | 0.222 | 1.242 |
| 64x64 | premul25 | 0.272 / 0.379 | 0.066 / 0.094 | 0.098 / 0.170 | 0.358 | 1.476 |
| 256x256 | opaque | 10.301 / 11.032 | 1.788 / 3.378 | 2.201 / 6.665 | 0.214 | 1.231 |
| 256x256 | premul100 | 10.955 / 13.277 | 1.894 / 5.730 | 2.405 / 2.985 | 0.219 | 1.270 |
| 256x256 | premul25 | 4.329 / 5.159 | 1.014 / 1.504 | 1.492 / 2.202 | 0.345 | 1.472 |
| 1920x120 | opaque | 36.450 / 38.405 | 6.243 / 8.403 | 8.016 / 10.751 | 0.220 | 1.284 |
| 1920x120 | premul100 | 38.750 / 45.671 | 7.068 / 8.631 | 8.915 / 10.312 | 0.230 | 1.261 |
| 1920x120 | premul25 | 15.454 / 19.073 | 3.727 / 5.376 | 5.549 / 7.485 | 0.359 | 1.489 |
| 960x540 | opaque | 82.733 / 87.395 | 14.535 / 17.262 | 18.573 / 21.149 | 0.224 | 1.278 |
| 960x540 | premul100 | 87.825 / 94.650 | 16.152 / 18.746 | 20.319 / 22.964 | 0.231 | 1.258 |
| 960x540 | premul25 | 35.305 / 39.770 | 8.790 / 11.227 | 12.859 / 15.328 | 0.364 | 1.463 |
| 1920x1080 | opaque | 329.079 / 338.092 | 56.504 / 61.104 | 72.393 / 77.159 | 0.220 | 1.281 |
| 1920x1080 | premul100 | 349.508 / 357.948 | 62.000 / 68.872 | 78.061 / 83.786 | 0.223 | 1.259 |
| 1920x1080 | premul25 | 140.216 / 148.725 | 33.194 / 36.653 | 49.432 / 55.923 | 0.353 | 1.489 |

Table 2: fits of the shadow blend totals in the frame period 16.667 ms, by median then by largest iteration, observed 2026-12-31; fits inferred.

| size | kind | shadow-frame | shadow-frame-heapsrc | shadow-frame-copysrc |
| --- | --- | --- | --- | --- |
| 64x64 | opaque | yes, yes | yes, yes | yes, yes |
| 64x64 | premul100 | yes, yes | yes, yes | yes, yes |
| 64x64 | premul25 | yes, yes | yes, yes | yes, yes |
| 256x256 | opaque | yes, yes | yes, yes | yes, yes |
| 256x256 | premul100 | yes, yes | yes, yes | yes, yes |
| 256x256 | premul25 | yes, yes | yes, yes | yes, yes |
| 1920x120 | opaque | no, no | yes, yes | yes, yes |
| 1920x120 | premul100 | no, no | yes, yes | yes, yes |
| 1920x120 | premul25 | yes, no | yes, yes | yes, yes |
| 960x540 | opaque | no, no | yes, no | no, no |
| 960x540 | premul100 | no, no | yes, no | no, no |
| 960x540 | premul25 | no, no | yes, yes | yes, yes |
| 1920x1080 | opaque | no, no | no, no | no, no |
| 1920x1080 | premul100 | no, no | no, no | no, no |
| 1920x1080 | premul25 | no, no | no, no | no, no |

Table 3: parts of the shadow-frame-copysrc blend path, medians in ms, observed 2026-12-31; "source / refresh" inferred. `source` is the copy of the overlay from its mapping to heap. Each column has its own median, so the parts need not add up to the total.

| size | kind | refresh | source | blend | copy | total | source / refresh |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.0338 | 0.0301 | 0.074 | 0.0053 | 0.143 | 0.888 |
| 64x64 | premul100 | 0.0339 | 0.0295 | 0.083 | 0.0053 | 0.152 | 0.871 |
| 64x64 | premul25 | 0.0334 | 0.0321 | 0.027 | 0.0053 | 0.098 | 0.963 |
| 256x256 | opaque | 0.4576 | 0.4748 | 1.173 | 0.0899 | 2.201 | 1.038 |
| 256x256 | premul100 | 0.5056 | 0.4716 | 1.328 | 0.0925 | 2.405 | 0.933 |
| 256x256 | premul25 | 0.4986 | 0.4752 | 0.421 | 0.0949 | 1.492 | 0.953 |
| 1920x120 | opaque | 1.6306 | 1.7809 | 4.070 | 0.5030 | 8.016 | 1.092 |
| 1920x120 | premul100 | 1.6328 | 1.7899 | 4.971 | 0.5088 | 8.915 | 1.096 |
| 1920x120 | premul25 | 1.6374 | 1.8039 | 1.660 | 0.3982 | 5.549 | 1.102 |
| 960x540 | opaque | 4.0520 | 4.0511 | 9.247 | 1.1878 | 18.573 | 1.000 |
| 960x540 | premul100 | 4.0374 | 4.0626 | 10.999 | 1.2022 | 20.319 | 1.006 |
| 960x540 | premul25 | 4.0352 | 4.0516 | 3.626 | 1.1211 | 12.859 | 1.004 |
| 1920x1080 | opaque | 16.0279 | 16.1633 | 36.663 | 3.4671 | 72.393 | 1.008 |
| 1920x1080 | premul100 | 16.1730 | 16.1030 | 42.276 | 3.4403 | 78.061 | 0.996 |
| 1920x1080 | premul25 | 16.1190 | 16.1048 | 13.684 | 3.4534 | 49.432 | 0.999 |

Run by run, `source` over `refresh` is 0.851 to 1.093 at 64x64, 0.919 to 1.039 at 256x256, 1.070 to 1.105 at 1920x120,
0.999 to 1.012 at 960x540 and 0.993 to 1.010 at 1920x1080 (inferred).

The options note says S3 beats S1 when the overlay copy costs less than the mapped-source blend minus the heap-source
blend. With the `source` part and the two blend parts of this log that holds in all 15 cases (inferred; for example
960x540 `opaque`: 4.051 ms against 68.044 ms).

**Opaque overlays.** The bench path refreshes the shadow for `opaque` too (observed: its `refresh` part above). The
options note says a blender would not need to (R(D) = 0 for an opaque overlay). Such a path was **not measured**; the
960x540 `opaque` miss of `copysrc` (18.573 ms) does not settle what it would give.

The per-run spread of a total, (max - min) / median of the per-run medians, is at most 8.4 % (64x64 `premul25`, heap;
inferred). Single iterations go higher: 256x256 `opaque` `copysrc` 6.665 ms and `premul100` heap 5.730 ms against
medians near 2 ms (observed; cause not measured).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `b49112df` (tip of `main` in the task's clone when the work started; a newer remote tip was not checked) | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 of the binary and both scripts equal on host and board ([`raw/binaries.sha256`](precompose-bench-copysrc-rpi4-2026-12-31/raw/binaries.sha256)) | observed 2026-12-31 |
| Transfer | scp into one `mktemp -d` directory in the session user's home (on disk), removed at the end | observed 2026-12-31 |
| Board / OS / kernel | Raspberry Pi 4 Model B Rev 1.4, Debian 13, `Linux 6.12.62+rpt-rpi-v8`; not rebooted by this session | observed 2026-12-31 |
| DRM device and sink | `/dev/dri/card1`; first HDMI mode in sysfs 1080x1080 | observed 2026-12-31 |
| Command | `taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,4-model-b --output 1920x1080 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc`, 100 iterations, all three kinds | observed 2026-12-31 |
| Runner | `precompose-bench-board-run.sh --runs 5 --cpu 2 --interval 0.2`, without `--pin-governor`; runner and sampler on cpu0; started detached with `nohup setsid` ([`raw/drive.sh.txt`](precompose-bench-copysrc-rpi4-2026-12-31/raw/drive.sh.txt)) | observed 2026-12-31 |
| Before the set | one short check, `--sizes 64x64 --iterations 5`, same three paths: exit 0 (its log is not kept here) | observed 2026-12-31 |
| Time | 00:01:59 to 00:16:24 UTC, about 173 s per run | observed 2026-12-31 |
| Results | 5 of 5 runs `status=ok`, `runs_ok=5`, exit 0, every `.err` empty. The bench exits non-zero when its pixel check fails (read from source), so every case passed it (inferred) | observed 2026-12-31 |
| Display client | none before and after the set (`pgrep -x` for weston, labwc, wayfire, Xorg, Xwayland, sway, cage, kwin_wayland, gnome-shell, lightdm, drm-harness); not scanned during it. Nothing was stopped | observed 2026-12-31 |
| Mapping attribute | mapping attribute: not measured | not measured |

## Governor, clock, temperature and throttling

The governor was `ondemand` before and after the set (its file is `-rw-r--r-- root`). `performance`: **not measured**.

| | before | after | tag |
| --- | --- | --- | --- |
| governor | `ondemand` | `ondemand` | observed 2026-12-31 |
| clock (`scaling_cur_freq`, state file) | 800000 kHz (idle) | 1800000 kHz | observed 2026-12-31 |
| temperature `cpu-thermal` (`vcgencmd`) | 65.2 °C | 79.3 °C | observed 2026-12-31 |
| `get_throttled` | `0x0` | `0x0` | observed 2026-12-31 |
| load average (1 min) | 0.08 | 1.10 | observed 2026-12-31 |

During the set all 4197 samples (0.2 s interval) read 1800000 kHz; temperature min / median / max 65.7 / 76.4 /
80.3 °C (observed 2026-12-31; [`raw/copysrc-samples.txt`](precompose-bench-copysrc-rpi4-2026-12-31/raw/copysrc-samples.txt)).
A sample every 0.2 s can miss short changes; the clock of a single iteration was not measured.

## Verdict lines

Printed by the scripts over the logs of this page (observed 2026-12-31):

- `scripts/precompose-bench-runs.py` (`bench-copysrc-runs.txt`): `Verdict: OK, 5 runs, 195 cases`.
- `scripts/precompose-bench-summary.py`, each of the 5 logs (`bench-summary-verdicts.txt`):
  `Verdict: OK, 195 cases parsed from a well-formed v1 log; timings only, not a display result.`

## Logs

In [`precompose-bench-copysrc-rpi4-2026-12-31/`](precompose-bench-copysrc-rpi4-2026-12-31/):
`bench-copysrc-run<1..5>.log`, `bench-copysrc-runs.txt`, `bench-copysrc-frame-fit.txt`
(`precompose-frame-fit.py --refresh-hz 60`; its separate-sum columns read `n/a` because the separate paths were not
run), `bench-summary-verdicts.txt`, and `raw/` (state, runner meta, `.DONE` and snapshots in
`copysrc-conditions.txt`; clock and temperature samples; driver script; hashes).

## Not measured

The `performance` governor; a display-locked schedule; an idle gap before the frame; a path that skips the refresh for an
opaque overlay; anything shown on the display; commit to latch; the mapping's cache attribute; the separate shadow paths;
other sizes and cores.

## Left as found

Governor `ondemand`; `throttled=0x0`; no `drm-harness`, runner, sampler or driver process left; the temporary directory
removed; system state `running`; no package or module installed, no display client stopped, no reboot, no mode, EDID,
boot, udev or DRM setting changed (observed 2026-12-31).
