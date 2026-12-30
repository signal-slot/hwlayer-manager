# precompose-bench on the Raspberry Pi 4: one-frame cost after an idle gap, observed 2026-12-30

`drm-harness precompose-bench --gap-us` on the Raspberry Pi 4 Model B (BCM2711, Cortex-A72, vc4), one core (cpu2): the
one-frame paths `shadow-frame` (mapped overlay source) and `shadow-frame-heapsrc` (cacheable heap source), each a
refresh, blend and copy in one timed iteration, back to back (gap 0) and with a 16667 us sleep before each iteration
(`gap_us=16667`). 5 runs per set, both sets in one session, under the governor as found (`ondemand`). Plan #504, item
`paced-rpi4`. Build, board and size options follow
[`precompose-bench-rpi4-2026-12-30.md`](precompose-bench-rpi4-2026-12-30.md) and
[`precompose-bench-fit-bounds-rpi4-2026-12-30.md`](precompose-bench-fit-bounds-rpi4-2026-12-30.md) (not modified).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios, fits,
differences and explanations computed or concluded here), **not measured**. Board identifiers are not written here.

**The gap is a minimum sleep before each iteration** (timer slack and wake-up add to it, read from source). **The bench
does not show that the core went idle** or lowered its clock. It is not a display-locked schedule: an iteration has no
relation to vblank. **`--output 1920x1080` gives full-size buffers, not a displayed frame**: the sink is 1080x1080 and
the bench commits nothing (read from source). This is CPU time only. A CPU blend is not hardware composition: this is a
non-milestone timing on dumb buffers and it never counts toward M1, M2 or M3.

## Summary

Frame period: 16.667 ms, a hypothetical 1920x1080 at 60 Hz (inferred). Comparisons below are inferred from observed times.

- **Medians mostly do not change.** For sizes 960x540 and 1920x1080 the paced median total is 0.996 to 1.001 times the
  back-to-back one, and for 1920x120 1.001 to 1.010.
- **Some short iterations are slower paced.** At 256x256 the ratio is 1.005 to 1.093, at 64x64 0.977 to 2.313. The
  largest is 64x64 `premul25` with a heap source: 0.065 to 0.151 ms. In several 64x64, 256x256 and 1920x120 cases one or
  more of the five paced runs has a median 1.3 to 2.5 times the others (see "Paced run to run").
- **Largest iterations** of the small sizes grow in several cases: up to 3.6 times at 64x64 (0.566 ms) and 1.8 times at 256x256.
- **Fits.** By median no case changes. By largest iteration one case changes: 256x256 `opaque`, mapped source, 14.839
  to 16.794 ms (does not fit paced; 0.127 ms over the period).
- **`performance`: not measured.** The governor file is writable by root only, and it was not changed.

## Which sizes fit when paced (gap_us=16667)

Sizes tested: 64x64, 256x256, 1920x120, 960x540, 1920x1080. All fits inferred.

| overlay source | kind | sizes that fit by median | sizes that fit by largest iteration |
| --- | --- | --- | --- |
| mapped (`shadow-frame`) | opaque | 64x64, 256x256 | 64x64 |
| mapped (`shadow-frame`) | premul100 | 64x64, 256x256 | 64x64, 256x256 |
| mapped (`shadow-frame`) | premul25 | 64x64, 256x256, 1920x120 | 64x64, 256x256 |
| heap (`shadow-frame-heapsrc`) | opaque | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120 |
| heap (`shadow-frame-heapsrc`) | premul100 | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120 |
| heap (`shadow-frame-heapsrc`) | premul25 | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120, 960x540 |

The full 1920x1080 overlay fits in no case paced: 140 to 350 ms mapped, 33 to 62 ms heap (medians).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `b106544d` (tip of `main` in the task's clone; a fetch from the remote failed, so a newer tip is not ruled out); harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 of the binary and both scripts equal on host and board ([`raw/binaries.sha256`](precompose-bench-paced-rpi4-2026-12-30/raw/binaries.sha256)) | observed 2026-12-30 |
| Transfer | scp into one `mktemp -d` directory in the session user's home (on disk), removed at the end | observed 2026-12-30 |
| Board / kernel | Raspberry Pi 4 Model B Rev 1.4, `Linux 6.12.62+rpt-rpi-v8`; not rebooted | observed 2026-12-30 |
| DRM device and sink | `/dev/dri/card1` (`vc4-drm`); first HDMI mode in sysfs 1080x1080 | observed 2026-12-30 |
| Command | `taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,4-model-b --output 1920x1080 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths shadow-frame,shadow-frame-heapsrc [--gap-us 16667]`, 100 iterations, all three kinds | observed 2026-12-30 |
| Runner | `precompose-bench-board-run.sh --runs 1 --cpu 2 --interval 0.2` once per run, without `--pin-governor`; the runner and its sampler on cpu0 | observed 2026-12-30 |
| Order | 10 runs, one of each set per round, the order alternating by round (g0 first in rounds 1, 3, 5), 17:47:01 to 18:14:54 UTC ([`raw/drive.sh.txt`](precompose-bench-paced-rpi4-2026-12-30/raw/drive.sh.txt), [`raw/progress.txt`](precompose-bench-paced-rpi4-2026-12-30/raw/progress.txt)), started detached with `nohup setsid` | observed 2026-12-30 |
| Run time | about 142 s back to back, about 193 s paced | observed 2026-12-30 |
| Results | 10 of 10 runs `status=ok`, `runs_ok=1`, exit 0, every `.err` empty. The bench exits non-zero when its pixel check fails (read from source), so every case passed it (inferred) | observed 2026-12-30 |
| Display client | none before and after every run (`pgrep -x` for weston, labwc, wayfire, Xorg, Xwayland, sway, cage, kwin_wayland, gnome-shell, lightdm, drm-harness); not scanned during a run. Nothing was stopped | observed 2026-12-30 |
| Idle states | cpuidle driver `none`, no `cpu2/cpuidle` directory; what the plain idle instruction does was not measured | observed 2026-12-30 |
| Mapping attribute | mapping attribute: not measured | not measured |

## Governor, clock, temperature and throttling

The governor was `ondemand` before, during (read at each run start and end, and in every snapshot) and after the
session. Its file is `-rw-r--r-- root`; the session user did not try to write it, and `sudo` was not used.
`performance`: **not measured**. `ondemand` settings read: `up_threshold` 50, `sampling_rate` 100000,
`sampling_down_factor` 50. All four cores share one cpufreq policy (policy0, 600000 to 1800000 kHz).

Table: clock, temperature and throttle flags over the blend runs, back to back against gap_us=16667, observed 2026-12-30.

| set | clock samples (0.2 s) below 1800000 kHz | time at 1800000 kHz (`time_in_state` over the runs) | temperature `cpu-thermal`, min / median / max | `get_throttled` before and after each run |
| --- | --- | --- | --- | --- |
| gap 0 | 0 of 3440 | 100.0 % | 67.2 / 78.4 / 81.8 °C | `0x0` |
| gap_us=16667 | 142 of 4673 (600000 to 1200000 kHz) | 97.0 % | 71.6 / 77.4 / 80.8 °C | `0x0` |

Before the session: `ondemand`, 67.7 °C. After it: `ondemand`, 77.4 °C, `throttled=0x0` (observed 2026-12-30).

That `ondemand` lowering the clock during the sleeps explains the slower short iterations is **inferred**: only paced
runs show samples below the top clock, and the slow cases are the short ones. The clock during a single timed iteration
was not measured, a sample every 0.2 s can miss short changes, and the sampler and other cores also load the shared
policy. Caches and the wake-up path were not measured.

## Fit and ratio tables

"Median" is the median of the 5 runs' `ns_median`; "largest" is the largest `ns_max` of the 5 runs (one iteration of
500). "Beyond spread" means the ranges of the five per-run medians of the two sets do not overlap.

Table 1: one-frame shadow blend total, median / largest iteration in ms, gap 0 against gap_us=16667, observed 2026-12-30; ratios (paced over back to back) and "beyond spread" inferred.

| size | kind | source | shadow-frame blend total, gap 0 | shadow-frame blend total, gap_us=16667 | ratio of medians | ratio of largest | beyond spread |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | mapped | 0.645 / 1.004 | 0.643 / 0.947 | 0.998 | 0.944 | no |
| 64x64 | opaque | heap | 0.113 / 0.174 | 0.110 / 0.318 | 0.977 | 1.822 | no |
| 64x64 | premul100 | mapped | 0.686 / 0.859 | 0.685 / 1.368 | 0.998 | 1.593 | no |
| 64x64 | premul100 | heap | 0.121 / 0.159 | 0.128 / 0.566 | 1.058 | 3.555 | yes |
| 64x64 | premul25 | mapped | 0.275 / 0.505 | 0.283 / 0.873 | 1.027 | 1.729 | yes |
| 64x64 | premul25 | heap | 0.065 / 0.103 | 0.151 / 0.329 | 2.313 | 3.200 | yes |
| 256x256 | opaque | mapped | 10.302 / 14.839 | 10.355 / 16.794 | 1.005 | 1.132 | yes |
| 256x256 | opaque | heap | 1.738 / 2.274 | 1.809 / 2.338 | 1.041 | 1.028 | yes |
| 256x256 | premul100 | mapped | 10.946 / 15.312 | 10.999 / 15.915 | 1.005 | 1.039 | yes |
| 256x256 | premul100 | heap | 1.910 / 2.747 | 1.919 / 4.324 | 1.005 | 1.574 | no |
| 256x256 | premul25 | mapped | 4.369 / 5.387 | 4.464 / 8.074 | 1.022 | 1.499 | yes |
| 256x256 | premul25 | heap | 0.968 / 1.458 | 1.058 / 2.634 | 1.093 | 1.807 | yes |
| 1920x120 | opaque | mapped | 36.498 / 42.609 | 36.543 / 50.998 | 1.001 | 1.197 | no |
| 1920x120 | opaque | heap | 6.260 / 7.872 | 6.318 / 8.577 | 1.009 | 1.090 | yes |
| 1920x120 | premul100 | mapped | 38.777 / 45.727 | 38.797 / 44.777 | 1.001 | 0.979 | no |
| 1920x120 | premul100 | heap | 7.102 / 8.567 | 7.152 / 9.357 | 1.007 | 1.092 | no |
| 1920x120 | premul25 | mapped | 15.511 / 17.071 | 15.562 / 19.602 | 1.003 | 1.148 | no |
| 1920x120 | premul25 | heap | 3.752 / 5.983 | 3.789 / 7.568 | 1.010 | 1.265 | yes |
| 960x540 | opaque | mapped | 82.797 / 90.244 | 82.897 / 90.364 | 1.001 | 1.001 | no |
| 960x540 | opaque | heap | 14.595 / 17.154 | 14.603 / 17.100 | 1.001 | 0.997 | no |
| 960x540 | premul100 | mapped | 87.846 / 92.602 | 87.694 / 92.100 | 0.998 | 0.995 | yes |
| 960x540 | premul100 | heap | 16.038 / 20.039 | 16.013 / 18.759 | 0.998 | 0.936 | no |
| 960x540 | premul25 | mapped | 35.306 / 40.434 | 35.357 / 43.397 | 1.001 | 1.073 | yes |
| 960x540 | premul25 | heap | 8.826 / 15.125 | 8.791 / 11.680 | 0.996 | 0.772 | no |
| 1920x1080 | opaque | mapped | 329.092 / 340.456 | 329.245 / 339.207 | 1.000 | 0.996 | yes |
| 1920x1080 | opaque | heap | 56.437 / 60.548 | 56.345 / 63.686 | 0.998 | 1.052 | no |
| 1920x1080 | premul100 | mapped | 349.724 / 358.955 | 349.691 / 358.325 | 1.000 | 0.998 | no |
| 1920x1080 | premul100 | heap | 62.159 / 66.553 | 61.990 / 68.404 | 0.997 | 1.028 | no |
| 1920x1080 | premul25 | mapped | 140.399 / 148.592 | 140.298 / 152.151 | 0.999 | 1.024 | no |
| 1920x1080 | premul25 | heap | 33.395 / 36.741 | 33.275 / 37.240 | 0.996 | 1.014 | no |

Table 2: fits of the shadow blend total in the frame period 16.667 ms, by median then by largest iteration, gap 0 against gap_us=16667, observed 2026-12-30; fits inferred.

| size | kind | source | gap 0 | gap_us=16667 | paced changes a fit |
| --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | mapped | yes, yes | yes, yes | no |
| 64x64 | opaque | heap | yes, yes | yes, yes | no |
| 64x64 | premul100 | mapped | yes, yes | yes, yes | no |
| 64x64 | premul100 | heap | yes, yes | yes, yes | no |
| 64x64 | premul25 | mapped | yes, yes | yes, yes | no |
| 64x64 | premul25 | heap | yes, yes | yes, yes | no |
| 256x256 | opaque | mapped | yes, yes | yes, no | largest: yes to no |
| 256x256 | opaque | heap | yes, yes | yes, yes | no |
| 256x256 | premul100 | mapped | yes, yes | yes, yes | no |
| 256x256 | premul100 | heap | yes, yes | yes, yes | no |
| 256x256 | premul25 | mapped | yes, yes | yes, yes | no |
| 256x256 | premul25 | heap | yes, yes | yes, yes | no |
| 1920x120 | opaque | mapped | no, no | no, no | no |
| 1920x120 | opaque | heap | yes, yes | yes, yes | no |
| 1920x120 | premul100 | mapped | no, no | no, no | no |
| 1920x120 | premul100 | heap | yes, yes | yes, yes | no |
| 1920x120 | premul25 | mapped | yes, no | yes, no | no |
| 1920x120 | premul25 | heap | yes, yes | yes, yes | no |
| 960x540 | opaque | mapped | no, no | no, no | no |
| 960x540 | opaque | heap | yes, no | yes, no | no |
| 960x540 | premul100 | mapped | no, no | no, no | no |
| 960x540 | premul100 | heap | yes, no | yes, no | no |
| 960x540 | premul25 | mapped | no, no | no, no | no |
| 960x540 | premul25 | heap | yes, yes | yes, yes | no |
| 1920x1080 | opaque | mapped | no, no | no, no | no |
| 1920x1080 | opaque | heap | no, no | no, no | no |
| 1920x1080 | premul100 | mapped | no, no | no, no | no |
| 1920x1080 | premul100 | heap | no, no | no, no | no |
| 1920x1080 | premul25 | mapped | no, no | no, no | no |
| 1920x1080 | premul25 | heap | no, no | no, no | no |

Against the sink's 16.648 ms period (60.069 Hz, 2026-12-30 bounds page) every fit in Table 2 is the same (inferred).

## Paced run to run

Table 3: per-run medians in ms of one-frame shadow blend totals with a large paced spread, runs 1 to 5, gap_us=16667, observed 2026-12-30.

| case | run 1 | run 2 | run 3 | run 4 | run 5 |
| --- | --- | --- | --- | --- | --- |
| 64x64-premul100 (mapped) | 0.684 | 0.684 | 0.685 | 0.685 | 1.104 |
| 64x64-premul100 (heap) | 0.128 | 0.128 | 0.136 | 0.324 | 0.128 |
| 64x64-premul25 (mapped) | 0.514 | 0.282 | 0.476 | 0.281 | 0.283 |
| 64x64-premul25 (heap) | 0.153 | 0.165 | 0.151 | 0.071 | 0.074 |
| 256x256-premul100 (mapped) | 13.836 | 10.986 | 10.990 | 10.999 | 11.027 |
| 256x256-premul100 (heap) | 1.903 | 1.925 | 1.919 | 3.856 | 1.918 |
| 256x256-premul25 (mapped) | 4.412 | 5.848 | 5.824 | 4.411 | 4.464 |
| 256x256-premul25 (heap) | 1.879 | 1.054 | 1.058 | 1.059 | 1.050 |
| 1920x120-premul25 (heap) | 5.877 | 3.781 | 3.788 | 3.793 | 3.789 |

The back-to-back spread of a total, (max - min) / median of the per-run medians, is at most 6.7 % (inferred).

## Parts

Table 4: part medians of the shadow-frame blend paths, gap_us=16667 over gap 0, lowest to highest over kinds and sources, observed 2026-12-30; ratios inferred.

| size | refresh | blend | copy |
| --- | --- | --- | --- |
| 64x64 | 0.899 to 2.051 | 1.002 to 2.689 | 1.014 to 2.203 |
| 256x256 | 0.940 to 1.138 | 1.002 to 1.027 | 1.019 to 1.303 |
| 1920x120 | 1.028 to 1.042 | 0.986 to 1.003 | 0.975 to 1.059 |
| 960x540 | 0.991 to 1.031 | 0.976 to 1.001 | 0.994 to 1.022 |
| 1920x1080 | 0.998 to 1.001 | 0.992 to 1.001 | 0.993 to 1.008 |

## Verdict lines

Printed by the scripts over the logs of this page (observed 2026-12-30):

- `scripts/precompose-bench-runs.py`, each set (`bench-g0-runs.txt`, `bench-g16667-runs.txt`):
  `Verdict: OK, 5 runs, 120 cases`.
- `scripts/precompose-bench-summary.py`, each of the 10 logs (`bench-summary-verdicts.txt`):
  `Verdict: OK, 120 cases parsed from a well-formed v1 log; timings only, not a display result.`

## Logs

In [`precompose-bench-paced-rpi4-2026-12-30/`](precompose-bench-paced-rpi4-2026-12-30/): `bench-g0-run<1..5>.log` and `bench-g16667-run<1..5>.log` (driver label `g<gap>-r<N>` is run N);
per set `-runs.txt` and `-frame-fit.txt` (`precompose-frame-fit.py --refresh-hz 60`; its separate-sum columns read
`n/a` because the separate paths were not run); and `raw/`: per set `-conditions.txt` (driver state lines with
`time_in_state`, the runner's meta, `.DONE` and snapshot files) and `-samples.txt` (clock and temperature samples).
Logs with different gaps were never combined.

## Not measured

The `performance` governor; a display-locked schedule; gaps other than 0 and 16667 us; the clock of a single iteration;
idle-state entry or exit; anything shown on the display; commit to latch; the mapping's cache attribute; the separate
shadow paths and in-place `blend+sync` when paced; other sizes and cores.

## Left as found

Governor `ondemand`; no `drm-harness`, runner, sampler or driver process left; the temporary directory removed; system
state `running`, no failed unit; no package or module installed, no reboot, no mode, EDID, boot, udev or DRM setting
changed (observed 2026-12-30).
