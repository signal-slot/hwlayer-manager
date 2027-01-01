# precompose-bench on the reTerminal CM4 (BCM2711, Cortex-A72): default, one-frame, map and direct paths, observed 2026-12-31

The first `drm-harness precompose-bench` page of the reTerminal (Raspberry Pi Compute Module 4). One core (cpu2), output
1920x1080, five sizes, three kinds, three sets of 5 runs, under the governor as found (`ondemand`). Set `default`: the
default paths. Set `g0`: the opt-in paths, back to back. Set `g16667`: the three one-frame paths with `--gap-us 16667`.
Plan #505, item `bench-reterminal`. The Raspberry Pi 4 pages it is compared with (none modified):
[`2026-12-30`](precompose-bench-rpi4-2026-12-30.md), [`2026-12-27`](precompose-bench-rpi4-2026-12-27.md),
[map and direct](precompose-bench-map-direct-rpi4-2026-12-30.md),
[copysrc](precompose-bench-copysrc-rpi4-2026-12-31.md), [paced](precompose-bench-paced-rpi4-2026-12-30.md).

Tags: **observed 2026-12-31** (seen in this session; board `date -u`), **read from source**, **inferred** (ratios, fits,
differences and conclusions computed here), **not measured**. Board identifiers are not written here.

These are CPU times on dumb buffers. **Nothing was committed or displayed**, and commit and latch are not included. A CPU
blend is not hardware composition. These are non-milestone timings; this page never counts toward M1, M2 or M3.

## Summary

Frame period: 16.667 ms, a hypothetical 1920x1080 at 60 Hz (inferred).

- **All three sets completed**: 5 of 5 runs each, `status=ok`, every `.err` empty (observed 2026-12-31).
- **In-place `blend+sync`** of a 960x540 opaque overlay: 111.718 ms; of a 1920x1080 opaque overlay: 519.751 ms
  (observed 2026-12-31).
- **One-frame totals, back to back** (inferred fits): `shadow-frame` (mapped overlay) fits up to 256x256, and 1920x120
  for `premul25` only. `shadow-frame-heapsrc` fits up to 960x540 for `opaque` and `premul25` and up to 1920x120 for
  `premul100`. `shadow-frame-copysrc` fits up to 1920x120, and 960x540 for `premul25`. 1920x1080 fits with no path.
- **Against the Raspberry Pi 4** (inferred): the CM4 median is 1.03 to 1.06 times the Pi 4's on `blend`, `blend+sync`,
  `shadow` and `shadow-frame`, and mostly 1.1 to 1.2 times on the heap-source, copysrc and map paths. It is **not** equal,
  and the ratio differs by path: `direct`, `direct-heapsrc` and `shadow-refresh` have median ratios of 1.00 to 1.06.
  The CM4 ran at 1500 MHz, the Pi 4 at 1800 MHz; no cause was measured.
- **One median fit differs from the Pi 4** (inferred): 960x540 `premul100` `shadow-frame-heapsrc` takes 18.424 ms here
  and 16.152 ms there, so it does not fit here. By largest iteration two more fits differ: 960x540 `premul25`
  `shadow-frame-copysrc` back to back (21.955 ms here, 15.328 ms there), and 256x256 `opaque` `shadow-frame` paced
  (16.406 ms here fits, 16.794 ms there does not).

## Which sizes fit

Sizes tested: 64x64, 256x256, 1920x120, 960x540, 1920x1080. Frame period: 16.667 ms. "Largest iteration" is the largest
`ns_max` of the 5 runs, one iteration of 350.

Table 1: one-frame shadow blend totals that fit 16.667 ms, back to back, observed 2026-12-31; fits inferred.

| total | kind | sizes that fit by median | sizes that fit by largest iteration |
| --- | --- | --- | --- |
| `shadow-frame` | opaque | 64x64, 256x256 | 64x64, 256x256 |
| `shadow-frame` | premul100 | 64x64, 256x256 | 64x64, 256x256 |
| `shadow-frame` | premul25 | 64x64, 256x256, 1920x120 | 64x64, 256x256 |
| `shadow-frame-heapsrc` | opaque | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120 |
| `shadow-frame-heapsrc` | premul100 | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| `shadow-frame-heapsrc` | premul25 | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120, 960x540 |
| `shadow-frame-copysrc` | opaque | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| `shadow-frame-copysrc` | premul100 | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| `shadow-frame-copysrc` | premul25 | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120 |

Table 2: one-frame shadow blend totals that fit 16.667 ms, gap_us=16667, observed 2026-12-31; fits inferred.

| total | kind | sizes that fit by median | sizes that fit by largest iteration |
| --- | --- | --- | --- |
| `shadow-frame` | opaque | 64x64, 256x256 | 64x64, 256x256 |
| `shadow-frame` | premul100 | 64x64, 256x256 | 64x64, 256x256 |
| `shadow-frame` | premul25 | 64x64, 256x256, 1920x120 | 64x64, 256x256 |
| `shadow-frame-heapsrc` | opaque | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120 |
| `shadow-frame-heapsrc` | premul100 | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| `shadow-frame-heapsrc` | premul25 | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120, 960x540 |
| `shadow-frame-copysrc` | opaque | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| `shadow-frame-copysrc` | premul100 | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120 |
| `shadow-frame-copysrc` | premul25 | 64x64, 256x256, 1920x120, 960x540 | 64x64, 256x256, 1920x120, 960x540 |

By median the two tables are the same. By largest iteration the only difference is 960x540 `premul25`
`shadow-frame-copysrc`: 21.955 ms back to back (does not fit), 16.342 ms paced (fits) (inferred).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `e427ef16` (tip of `main` in the task's clone) | observed 2026-12-31 |
| Harness | `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, rustc 1.100.1; sha256 of the binary and both board scripts equal on host and board ([`raw/binaries.sha256`](precompose-bench-reterminal-2026-12-31/raw/binaries.sha256)) | observed 2026-12-31 |
| Board | Seeed reTerminal, Raspberry Pi Compute Module 4 Rev 1.0 (BCM2711), 4 CPUs, all `CPU part 0xd08` (Cortex-A72), 64-bit; devicetree `soc` in the log headers: `brcm,bcm2711` | observed 2026-12-31 |
| Kernel | `6.12.47+rpt-rpi-v8`; not rebooted | observed 2026-12-31 |
| DRM device | `/dev/dri/card0` (`vc4`, read on the [2026-12-27 page](reterminal-cm4-precompose-fill-multi-2026-12-27.md)); the bench needs no mode or DRM master (read from source) | observed 2026-12-31 |
| Command | `taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card0 --output 1920x1080 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --iterations 70`, plus `--paths` (and `--gap-us 16667`) as in the set | observed 2026-12-31 |
| Runner | `precompose-bench-board-run.sh --runs 5 --cpu 2 --interval 0.2`, without `--pin-governor`; runner and sampler on cpu0; the three sets one after another from [`raw/drive.sh.txt`](precompose-bench-reterminal-2026-12-31/raw/drive.sh.txt), started detached with `nohup setsid` | observed 2026-12-31 |
| Iterations | 70 in every set. Chosen from one 10-iteration run of each set (47, 33 and 34 s) so that the 15 runs would stay under 75 minutes; these three probe logs are not kept | observed 2026-12-31 (times), inferred (choice) |
| Time | `default` 04:00:31 to 04:27:28 UTC, `g0` to 04:40:23, `g16667` to 04:55:49: 55 minutes | observed 2026-12-31 |
| Results | `default` 90 lines per log, `g0` 310, `g16667` 195. The bench exits non-zero when its pixel check fails (read from source), so every case passed it (inferred) | observed 2026-12-31 |
| Mapping attribute | mapping attribute: not measured | not measured |

## Governor, clock, temperature and throttling

The governor was `ondemand` before the sets, after each set and at the end (its file is `-rw-r--r-- root`); root was not
used to change it. `performance`: **not measured**. The clock range is 600000 to 1500000 kHz.

| set | cpu2 samples (0.2 s) at 1500000 kHz | lowest clock | temperature `cpu-thermal` min / median / max | tag |
| --- | --- | --- | --- | --- |
| `default` | 7851 of 7851 | 1500000 kHz | 42.4 / 45.8 / 47.7 °C | observed 2026-12-31 |
| `g0` | 3742 of 3742 | 1500000 kHz | 44.3 / 46.7 / 48.2 °C | observed 2026-12-31 |
| `g16667` | 4333 of 4485 | 600000 kHz | 44.3 / 46.3 / 48.2 °C | observed 2026-12-31 |

`vcgencmd get_throttled` was `0x0` in all 332 readings taken every 10 s over the three sets
([`raw/throttle.txt`](precompose-bench-reterminal-2026-12-31/raw/throttle.txt)) and in the readings before and after (observed 2026-12-31). Temperature
before 43.3 °C, after 47.2 °C (`vcgencmd`, observed 2026-12-31). In the paced set 152 samples read below the maximum;
which iterations ran at a lower clock was not measured. A 0.2 s sample can miss short changes.

## Set `default`

Table 3: in-place blend, heap blend and shadow (blend and copy) paths, median over 5 runs of the per-run `ns_median`, observed 2026-12-31.

| size | kind | blend ms | blend+sync ms | heap ms | shadow ms |
| --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.881 | 0.883 | 0.089 | 0.641 |
| 64x64 | premul100 | 0.924 | 0.927 | 0.099 | 0.687 |
| 64x64 | premul25 | 0.309 | 0.311 | 0.032 | 0.254 |
| 256x256 | opaque | 14.062 | 14.066 | 1.401 | 10.246 |
| 256x256 | premul100 | 14.750 | 14.756 | 1.561 | 10.970 |
| 256x256 | premul25 | 4.924 | 4.929 | 0.493 | 4.045 |
| 1920x120 | opaque | 48.260 | 48.270 | 4.877 | 36.333 |
| 1920x120 | premul100 | 50.695 | 50.702 | 5.645 | 39.036 |
| 1920x120 | premul25 | 16.999 | 17.003 | 1.743 | 14.295 |
| 960x540 | opaque | 111.729 | 111.718 | 11.096 | 82.206 |
| 960x540 | premul100 | 117.189 | 117.207 | 12.738 | 88.549 |
| 960x540 | premul25 | 38.931 | 38.937 | 4.060 | 32.693 |
| 1920x1080 | opaque | 519.783 | 519.751 | 43.986 | 327.367 |
| 1920x1080 | premul100 | 541.559 | 541.594 | 50.192 | 352.878 |
| 1920x1080 | premul25 | 174.538 | 174.535 | 16.038 | 130.165 |

## Set `g0`: heap-source shadow, refresh, map and direct

Table 4: shadow blend with a heap source, shadow refresh, mapping cost and direct opaque copy (not a blend path), median over 5 runs in ms, observed 2026-12-31.

| size | kind | shadow-heapsrc ms | shadow-refresh ms | map-unmap ms | map-touch ms | map ms | direct ms | direct-heapsrc ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.094 | 0.031 | 0.105 | 0.064 | 0.169 | 0.023 | 0.005 |
| 64x64 | premul100 | 0.105 | 0.042 | 0.106 | 0.064 | 0.170 | - | - |
| 64x64 | premul25 | 0.038 | 0.034 | 0.108 | 0.064 | 0.172 | - | - |
| 256x256 | opaque | 1.527 | 0.528 | 0.119 | 0.323 | 0.442 | 0.362 | 0.088 |
| 256x256 | premul100 | 1.703 | 0.530 | 0.119 | 0.323 | 0.442 | - | - |
| 256x256 | premul25 | 0.590 | 0.483 | 0.117 | 0.323 | 0.440 | - | - |
| 1920x120 | opaque | 5.499 | 1.794 | 0.127 | 0.227 | 0.354 | 1.276 | 0.316 |
| 1920x120 | premul100 | 6.208 | 1.778 | 0.126 | 0.228 | 0.354 | - | - |
| 1920x120 | premul25 | 2.180 | 1.795 | 0.127 | 0.228 | 0.356 | - | - |
| 960x540 | opaque | 12.427 | 4.090 | 0.146 | 1.010 | 1.157 | 2.867 | 0.815 |
| 960x540 | premul100 | 13.974 | 4.195 | 0.145 | 1.011 | 1.158 | - | - |
| 960x540 | premul25 | 5.289 | 4.034 | 0.146 | 1.011 | 1.157 | - | - |
| 1920x1080 | opaque | 47.846 | 16.428 | 0.197 | 2.096 | 2.292 | 11.488 | 3.344 |
| 1920x1080 | premul100 | 53.984 | 16.432 | 0.197 | 2.060 | 2.256 | - | - |
| 1920x1080 | premul25 | 19.553 | 16.376 | 0.197 | 2.060 | 2.260 | - | - |

## Set `g0`: one-frame paths

Output of `precompose-frame-fit.py --refresh-hz 60` over the 5 logs, observed 2026-12-31:

Table: precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-31T04:27:28Z to 2026-12-31T04:37:48Z

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.034 | n/a | 0.636 | 0.005 | 0.675 | 0.90 | 0.806 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.036 | n/a | 0.089 | 0.005 | 0.130 | 4.77 | 0.219 | 16.667 | yes | yes | 0.125 | +4.24 |
| 64x64 | 64x64 | opaque | copysrc | 0.036 | 0.030 | 0.089 | 0.005 | 0.161 | 4.09 | 0.204 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.036 | n/a | 0.682 | 0.005 | 0.723 | 0.77 | 0.859 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.031 | n/a | 0.100 | 0.005 | 0.136 | 0.29 | 0.390 | 16.667 | yes | yes | 0.146 | -7.04 |
| 64x64 | 64x64 | premul100 | copysrc | 0.035 | 0.031 | 0.099 | 0.005 | 0.171 | 4.12 | 0.215 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.031 | n/a | 0.248 | 0.005 | 0.284 | 0.06 | 0.375 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.034 | n/a | 0.032 | 0.005 | 0.072 | 8.49 | 0.129 | 16.667 | yes | yes | 0.072 | -0.41 |
| 64x64 | 64x64 | premul25 | copysrc | 0.034 | 0.030 | 0.032 | 0.005 | 0.102 | 5.83 | 0.214 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.518 | n/a | 10.148 | 0.087 | 10.755 | 0.06 | 12.714 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.518 | n/a | 1.429 | 0.088 | 2.034 | 2.15 | 2.414 | 16.667 | yes | yes | 2.055 | -1.01 |
| 256x256 | 256x256 | opaque | copysrc | 0.522 | 0.488 | 1.411 | 0.091 | 2.517 | 0.87 | 3.202 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.519 | n/a | 10.883 | 0.087 | 11.490 | 0.09 | 12.850 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.528 | n/a | 1.613 | 0.089 | 2.232 | 0.64 | 2.937 | 16.667 | yes | yes | 2.233 | -0.06 |
| 256x256 | 256x256 | premul100 | copysrc | 0.518 | 0.479 | 1.579 | 0.093 | 2.675 | 1.10 | 3.425 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.529 | n/a | 3.957 | 0.087 | 4.574 | 0.03 | 5.247 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.471 | n/a | 0.510 | 0.090 | 1.071 | 1.64 | 1.601 | 16.667 | yes | yes | 1.073 | -0.20 |
| 256x256 | 256x256 | premul25 | copysrc | 0.528 | 0.484 | 0.501 | 0.091 | 1.606 | 0.91 | 2.238 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 1.668 | n/a | 35.773 | 0.606 | 38.071 | 0.27 | 39.882 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 1.676 | n/a | 4.895 | 0.588 | 7.184 | 1.25 | 7.778 | 16.667 | yes | yes | 7.289 | -1.44 |
| 1920x120 | 1920x120 | opaque | copysrc | 1.676 | 1.841 | 4.886 | 0.604 | 9.006 | 2.74 | 11.073 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 1.666 | n/a | 38.587 | 0.604 | 40.896 | 0.14 | 42.837 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 1.658 | n/a | 5.880 | 0.552 | 8.147 | 2.08 | 10.184 | 16.667 | yes | yes | 7.984 | +2.04 |
| 1920x120 | 1920x120 | premul100 | copysrc | 1.673 | 1.835 | 6.005 | 0.565 | 10.172 | 2.59 | 11.533 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 1.671 | n/a | 13.948 | 0.443 | 16.064 | 1.50 | 17.832 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 1.677 | n/a | 2.150 | 0.462 | 4.300 | 1.90 | 5.825 | 16.667 | yes | yes | 3.975 | +8.19 |
| 1920x120 | 1920x120 | premul25 | copysrc | 1.687 | 1.808 | 2.123 | 0.446 | 6.102 | 2.88 | 8.027 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 4.102 | n/a | 80.805 | 1.550 | 86.509 | 0.13 | 88.436 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 4.033 | n/a | 11.125 | 1.330 | 16.494 | 1.84 | 19.081 | 16.667 | yes | no | 16.517 | -0.14 |
| 960x540 | 960x540 | opaque | copysrc | 4.110 | 4.133 | 11.131 | 1.297 | 20.684 | 0.54 | 23.184 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 3.996 | n/a | 87.268 | 1.543 | 92.852 | 0.12 | 95.102 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 4.125 | n/a | 12.981 | 1.310 | 18.424 | 0.40 | 19.830 | 16.667 | no | no | 18.159 | +1.46 |
| 960x540 | 960x540 | premul100 | copysrc | 4.149 | 4.210 | 13.179 | 1.377 | 22.927 | 1.02 | 25.591 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 4.098 | n/a | 31.600 | 1.484 | 37.206 | 0.30 | 39.963 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 4.004 | n/a | 4.394 | 1.254 | 9.665 | 4.74 | 12.615 | 16.667 | yes | yes | 9.327 | +3.63 |
| 960x540 | 960x540 | premul25 | copysrc | 4.141 | 4.111 | 4.470 | 1.261 | 14.007 | 1.76 | 21.955 | 16.667 | yes | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 16.083 | n/a | 323.248 | 3.953 | 343.283 | 0.10 | 346.222 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 16.372 | n/a | 44.076 | 3.641 | 64.048 | 2.20 | 67.303 | 16.667 | no | no | 64.246 | -0.31 |
| 1920x1080 | 1920x1080 | opaque | copysrc | 16.424 | 16.664 | 44.005 | 3.673 | 80.788 | 2.28 | 86.168 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 16.169 | n/a | 349.391 | 3.928 | 369.517 | 0.22 | 380.093 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 16.266 | n/a | 50.630 | 3.572 | 70.573 | 0.67 | 74.075 | 16.667 | no | no | 70.396 | +0.25 |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 16.502 | 16.401 | 50.490 | 3.569 | 87.084 | 2.10 | 90.817 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 16.200 | n/a | 126.559 | 4.073 | 146.798 | 0.32 | 153.860 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 16.266 | n/a | 16.459 | 3.604 | 36.375 | 3.57 | 39.102 | 16.667 | no | no | 35.912 | +1.29 |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 16.456 | 16.314 | 16.450 | 3.594 | 52.881 | 1.96 | 56.227 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; opaque copysrc: 64x64, 256x256, 1920x120; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul100 copysrc: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256, 1920x120; premul25 heap: 64x64, 256x256, 1920x120, 960x540; premul25 copysrc: 64x64, 256x256, 1920x120, 960x540.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

The "separate sum" of the `mapped` rows is `n/a` because `shadow` was run in another set.

## Set `g16667`: one-frame paths, paced

Output of `precompose-frame-fit.py --refresh-hz 60` over the 5 logs, observed 2026-12-31:

Table: precompose-bench one-frame path (refresh, source, blend, copy) over 5 runs, observed 2026-12-31T04:40:23Z to 2026-12-31T04:52:44Z, paced: gap_us=16667 (idle sleep before each iteration)

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame source ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | 64x64 | opaque | mapped | 0.031 | n/a | 0.636 | 0.005 | 0.672 | 0.07 | 1.124 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | heap | 0.040 | n/a | 0.089 | 0.006 | 0.135 | 0.85 | 0.303 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | opaque | copysrc | 0.040 | 0.032 | 0.090 | 0.006 | 0.166 | 47.76 | 0.381 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | mapped | 0.040 | n/a | 0.682 | 0.006 | 0.728 | 30.11 | 1.209 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | heap | 0.031 | n/a | 0.100 | 0.005 | 0.137 | 0.77 | 0.177 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul100 | copysrc | 0.040 | 0.034 | 0.100 | 0.006 | 0.179 | 105.81 | 0.430 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | mapped | 0.062 | n/a | 0.340 | 0.009 | 0.410 | 33.78 | 0.636 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | heap | 0.042 | n/a | 0.071 | 0.008 | 0.121 | 54.55 | 0.208 | 16.667 | yes | yes | n/a | n/a |
| 64x64 | 64x64 | premul25 | copysrc | 0.062 | 0.044 | 0.072 | 0.009 | 0.190 | 50.42 | 0.253 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | mapped | 0.530 | n/a | 10.149 | 0.090 | 10.768 | 18.44 | 16.406 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | heap | 0.483 | n/a | 1.426 | 0.093 | 2.007 | 68.97 | 3.979 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | opaque | copysrc | 0.482 | 0.508 | 1.416 | 0.093 | 2.511 | 61.22 | 5.030 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | mapped | 0.539 | n/a | 10.895 | 0.092 | 11.527 | 17.42 | 15.010 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | heap | 0.476 | n/a | 1.636 | 0.094 | 2.202 | 68.96 | 4.462 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul100 | copysrc | 0.537 | 0.499 | 1.607 | 0.094 | 2.741 | 61.68 | 5.058 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | mapped | 0.480 | n/a | 3.945 | 0.094 | 4.523 | 28.24 | 6.525 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | heap | 0.532 | n/a | 0.510 | 0.105 | 1.153 | 69.52 | 2.447 | 16.667 | yes | yes | n/a | n/a |
| 256x256 | 256x256 | premul25 | copysrc | 0.484 | 0.504 | 0.509 | 0.106 | 1.611 | 5.99 | 3.023 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | mapped | 1.696 | n/a | 35.787 | 0.543 | 38.044 | 1.05 | 47.969 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | opaque | heap | 1.706 | n/a | 4.907 | 0.583 | 7.201 | 1.08 | 8.505 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | opaque | copysrc | 1.707 | 1.798 | 4.882 | 0.569 | 8.987 | 0.86 | 11.885 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | mapped | 1.713 | n/a | 38.530 | 0.602 | 40.883 | 1.94 | 47.462 | 16.667 | no | no | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | heap | 1.700 | n/a | 5.884 | 0.569 | 8.153 | 1.69 | 9.718 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul100 | copysrc | 1.719 | 1.804 | 5.890 | 0.592 | 9.973 | 2.42 | 13.289 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | mapped | 1.682 | n/a | 13.899 | 0.458 | 16.063 | 1.79 | 20.329 | 16.667 | yes | no | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | heap | 1.712 | n/a | 2.078 | 0.459 | 4.262 | 1.54 | 6.327 | 16.667 | yes | yes | n/a | n/a |
| 1920x120 | 1920x120 | premul25 | copysrc | 1.708 | 1.821 | 2.105 | 0.481 | 6.130 | 27.25 | 8.672 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 4.169 | n/a | 80.685 | 1.657 | 86.612 | 0.34 | 103.844 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 4.097 | n/a | 11.127 | 1.315 | 16.558 | 1.07 | 18.872 | 16.667 | yes | no | n/a | n/a |
| 960x540 | 960x540 | opaque | copysrc | 4.199 | 4.115 | 11.107 | 1.342 | 20.706 | 1.41 | 23.514 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 4.188 | n/a | 87.217 | 1.567 | 93.002 | 0.47 | 94.959 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 4.134 | n/a | 12.931 | 1.312 | 18.362 | 0.50 | 20.680 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | copysrc | 3.999 | 4.129 | 13.042 | 1.384 | 22.536 | 0.74 | 25.096 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 4.120 | n/a | 31.514 | 1.453 | 37.082 | 0.67 | 39.385 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 4.038 | n/a | 4.339 | 1.270 | 9.664 | 3.00 | 12.081 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | copysrc | 4.141 | 4.090 | 4.361 | 1.237 | 13.919 | 2.49 | 16.342 | 16.667 | yes | yes | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | mapped | 16.407 | n/a | 323.319 | 4.131 | 343.791 | 0.55 | 361.586 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | heap | 16.102 | n/a | 44.227 | 3.486 | 63.843 | 2.02 | 67.470 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | opaque | copysrc | 16.554 | 16.366 | 43.985 | 3.766 | 80.868 | 1.69 | 83.594 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | mapped | 16.083 | n/a | 349.291 | 3.961 | 369.257 | 0.35 | 372.420 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | heap | 16.077 | n/a | 50.532 | 3.503 | 70.156 | 1.99 | 75.278 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul100 | copysrc | 16.487 | 16.190 | 50.251 | 3.631 | 86.687 | 1.36 | 92.132 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | mapped | 16.692 | n/a | 126.399 | 4.073 | 147.262 | 1.20 | 149.333 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | heap | 16.351 | n/a | 16.289 | 3.640 | 36.368 | 3.03 | 40.614 | 16.667 | no | no | n/a | n/a |
| 1920x1080 | 1920x1080 | premul25 | copysrc | 16.521 | 16.526 | 16.237 | 3.798 | 53.129 | 1.21 | 56.098 | 16.667 | no | no | n/a | n/a |

Sizes whose median total fits the frame period 16.667 ms (60 Hz), by size asked for, gap_us=16667: opaque mapped: 64x64, 256x256; opaque heap: 64x64, 256x256, 1920x120, 960x540; opaque copysrc: 64x64, 256x256, 1920x120; premul100 mapped: 64x64, 256x256; premul100 heap: 64x64, 256x256, 1920x120; premul100 copysrc: 64x64, 256x256, 1920x120; premul25 mapped: 64x64, 256x256, 1920x120; premul25 heap: 64x64, 256x256, 1920x120, 960x540; premul25 copysrc: 64x64, 256x256, 1920x120, 960x540.

Sums, differences and fits are inferred (computed) from observed medians. A CPU blend timing is not a display result and never counts toward M1, M2 or M3.

Paced over back to back (ratio of median totals, inferred): at 1920x120 and above 0.98 to 1.00 for all three paths; at
256x256, 0.99 to 1.08; at 64x64, 1.00 to 1.86. The spread of a total over the 5 runs is up to 106 % in this set at the
small sizes. Why was not measured.

## Comparison with the Raspberry Pi 4

Each figure is a median over runs of the per-run `ns_median`, in ms; ratio = CM4 / Pi 4 (inferred, computed from the
committed logs of both boards by [`raw/compare.py.txt`](precompose-bench-reterminal-2026-12-31/raw/compare.py.txt); covered pixels are equal in every
compared case). The same output is in [`compare-rpi4.md`](precompose-bench-reterminal-2026-12-31/compare-rpi4.md).

What differs besides the board (observed on the pages named; no effect of any of these was measured):

| | this page | Raspberry Pi 4 pages |
| --- | --- | --- |
| clock | maximum 1500 MHz | maximum 1800 MHz; every sample 1800 MHz on the pages used here, except the paced set (142 of 4673 below) |
| kernel | `6.12.47+rpt-rpi-v8` | `6.12.62+rpt-rpi-v8` |
| governor | `ondemand` | `ondemand`, except `heap`: `performance` (2026-12-27 page) |
| iterations, runs | 70, 5 | 100, 5; `heap`: 100, 6 |
| output | 1920x1080 | 1920x1080; `heap`: 1080x1080, so only 64x64 and 256x256 are compared |
| harness | commit `e427ef16`, DRM `card0` | older commits and other binaries, `card1` |

Pi 4 source per path: `blend`, `blend+sync`, `map*`, `direct*` from the map and direct page; `heap` from 2026-12-27;
`shadow`, `shadow-heapsrc`, `shadow-refresh` from set A of 2026-12-30; the back-to-back one-frame paths from the copysrc
page; the paced ones from the paced page. **A paced `shadow-frame-copysrc` on the Pi 4 is not measured in the pages used**, so
it has no ratio.

Table 5: CM4 / Pi 4 ratios per path over all compared cases, blend and other paths, observed 2026-12-31 (CM4) and on the dates of the Pi 4 pages; ratios inferred.

| path | cases | lowest ratio | median ratio | highest ratio |
| --- | --- | --- | --- | --- |
| `blend` | 15 | 1.031 | 1.040 | 1.047 |
| `blend+sync` | 15 | 1.031 | 1.040 | 1.047 |
| `heap` | 6 | 1.186 | 1.197 | 1.202 |
| `shadow` | 15 | 1.045 | 1.048 | 1.061 |
| `shadow-heapsrc` | 15 | 1.154 | 1.181 | 1.205 |
| `shadow-refresh` | 15 | 0.902 | 1.019 | 1.405 |
| `shadow-frame` | 15 | 1.039 | 1.049 | 1.059 |
| `shadow-frame-heapsrc` | 15 | 1.056 | 1.138 | 1.178 |
| `shadow-frame-copysrc` | 15 | 1.045 | 1.116 | 1.144 |
| `map-unmap` | 15 | 1.139 | 1.190 | 1.236 |
| `map-touch` | 15 | 1.178 | 1.200 | 1.214 |
| `map` | 15 | 1.158 | 1.196 | 1.207 |
| `direct` | 5 | 1.021 | 1.061 | 1.075 |
| `direct-heapsrc` | 5 | 0.972 | 1.003 | 1.043 |
| `shadow-frame, gap_us=16667` | 15 | 1.013 | 1.048 | 1.449 |
| `shadow-frame-heapsrc, gap_us=16667` | 15 | 0.803 | 1.132 | 1.225 |

The highest ratios of `shadow-refresh` and of the two gap_us=16667 rows, and the lowest of `shadow-refresh` and of the
gap_us=16667 `shadow-frame-heapsrc`, are 64x64 cases of well under 1 ms (table 6).

Table 6: blend and other path medians in ms, CM4 / Pi 4 = ratio, observed 2026-12-31 (CM4) and on the dates of the Pi 4 pages; ratios inferred; paced rows are gap_us=16667.

| path | size | opaque: CM4 / Pi 4 = ratio | premul100: CM4 / Pi 4 = ratio | premul25: CM4 / Pi 4 = ratio |
| --- | --- | --- | --- | --- |
| `blend` | 64x64 | 0.881 / 0.848 = 1.038 | 0.924 / 0.884 = 1.045 | 0.309 / 0.296 = 1.042 |
| `blend` | 256x256 | 14.062 / 13.564 = 1.037 | 14.750 / 14.145 = 1.043 | 4.924 / 4.731 = 1.041 |
| `blend` | 1920x120 | 48.260 / 46.477 = 1.038 | 50.695 / 48.560 = 1.044 | 16.999 / 16.341 = 1.040 |
| `blend` | 960x540 | 111.729 / 107.271 = 1.042 | 117.189 / 111.951 = 1.047 | 38.931 / 37.438 = 1.040 |
| `blend` | 1920x1080 | 519.783 / 504.263 = 1.031 | 541.559 / 522.591 = 1.036 | 174.538 / 168.364 = 1.037 |
| `blend+sync` | 64x64 | 0.883 / 0.851 = 1.038 | 0.927 / 0.887 = 1.045 | 0.311 / 0.299 = 1.043 |
| `blend+sync` | 256x256 | 14.066 / 13.565 = 1.037 | 14.756 / 14.149 = 1.043 | 4.929 / 4.733 = 1.041 |
| `blend+sync` | 1920x120 | 48.270 / 46.482 = 1.038 | 50.702 / 48.564 = 1.044 | 17.003 / 16.342 = 1.040 |
| `blend+sync` | 960x540 | 111.718 / 107.272 = 1.041 | 117.207 / 111.963 = 1.047 | 38.937 / 37.446 = 1.040 |
| `blend+sync` | 1920x1080 | 519.751 / 504.247 = 1.031 | 541.594 / 522.579 = 1.036 | 174.535 / 168.367 = 1.037 |
| `heap` | 64x64 | 0.089 / 0.074 = 1.199 | 0.099 / 0.083 = 1.202 | 0.032 / 0.027 = 1.195 |
| `heap` | 256x256 | 1.401 / 1.181 = 1.186 | 1.561 / 1.312 = 1.190 | 0.493 / 0.412 = 1.199 |
| `shadow` | 64x64 | 0.641 / 0.613 = 1.046 | 0.687 / 0.653 = 1.052 | 0.254 / 0.243 = 1.045 |
| `shadow` | 256x256 | 10.246 / 9.792 = 1.046 | 10.970 / 10.436 = 1.051 | 4.045 / 3.871 = 1.045 |
| `shadow` | 1920x120 | 36.333 / 34.763 = 1.045 | 39.036 / 36.999 = 1.055 | 14.295 / 13.670 = 1.046 |
| `shadow` | 960x540 | 82.206 / 78.501 = 1.047 | 88.549 / 83.572 = 1.060 | 32.693 / 31.182 = 1.048 |
| `shadow` | 1920x1080 | 327.367 / 311.927 = 1.049 | 352.878 / 332.532 = 1.061 | 130.165 / 123.614 = 1.053 |
| `shadow-heapsrc` | 64x64 | 0.094 / 0.080 = 1.181 | 0.105 / 0.088 = 1.186 | 0.038 / 0.032 = 1.173 |
| `shadow-heapsrc` | 256x256 | 1.527 / 1.267 = 1.205 | 1.703 / 1.455 = 1.170 | 0.590 / 0.510 = 1.156 |
| `shadow-heapsrc` | 1920x120 | 5.499 / 4.598 = 1.196 | 6.208 / 5.243 = 1.184 | 2.180 / 1.889 = 1.154 |
| `shadow-heapsrc` | 960x540 | 12.427 / 10.476 = 1.186 | 13.974 / 11.783 = 1.186 | 5.289 / 4.516 = 1.171 |
| `shadow-heapsrc` | 1920x1080 | 47.846 / 40.265 = 1.188 | 53.984 / 45.705 = 1.181 | 19.553 / 16.924 = 1.155 |
| `shadow-refresh` | 64x64 | 0.031 / 0.034 = 0.902 | 0.042 / 0.030 = 1.405 | 0.034 / 0.034 = 1.002 |
| `shadow-refresh` | 256x256 | 0.528 / 0.513 = 1.029 | 0.530 / 0.471 = 1.125 | 0.483 / 0.470 = 1.028 |
| `shadow-refresh` | 1920x120 | 1.794 / 1.747 = 1.027 | 1.778 / 1.762 = 1.009 | 1.795 / 1.743 = 1.030 |
| `shadow-refresh` | 960x540 | 4.090 / 4.100 = 0.997 | 4.195 / 4.018 = 1.044 | 4.034 / 4.013 = 1.005 |
| `shadow-refresh` | 1920x1080 | 16.428 / 16.127 = 1.019 | 16.432 / 16.312 = 1.007 | 16.376 / 16.140 = 1.015 |
| `shadow-frame` | 64x64 | 0.675 / 0.642 = 1.051 | 0.723 / 0.682 = 1.059 | 0.284 / 0.272 = 1.044 |
| `shadow-frame` | 256x256 | 10.755 / 10.301 = 1.044 | 11.490 / 10.955 = 1.049 | 4.574 / 4.329 = 1.057 |
| `shadow-frame` | 1920x120 | 38.071 / 36.450 = 1.044 | 40.896 / 38.750 = 1.055 | 16.064 / 15.454 = 1.039 |
| `shadow-frame` | 960x540 | 86.509 / 82.733 = 1.046 | 92.852 / 87.825 = 1.057 | 37.206 / 35.305 = 1.054 |
| `shadow-frame` | 1920x1080 | 343.283 / 329.079 = 1.043 | 369.517 / 349.508 = 1.057 | 146.798 / 140.216 = 1.047 |
| `shadow-frame-heapsrc` | 64x64 | 0.130 / 0.113 = 1.155 | 0.136 / 0.122 = 1.114 | 0.072 / 0.066 = 1.083 |
| `shadow-frame-heapsrc` | 256x256 | 2.034 / 1.788 = 1.138 | 2.232 / 1.894 = 1.178 | 1.071 / 1.014 = 1.056 |
| `shadow-frame-heapsrc` | 1920x120 | 7.184 / 6.243 = 1.151 | 8.147 / 7.068 = 1.153 | 4.300 / 3.727 = 1.154 |
| `shadow-frame-heapsrc` | 960x540 | 16.494 / 14.535 = 1.135 | 18.424 / 16.152 = 1.141 | 9.665 / 8.790 = 1.100 |
| `shadow-frame-heapsrc` | 1920x1080 | 64.048 / 56.504 = 1.134 | 70.573 / 62.000 = 1.138 | 36.375 / 33.194 = 1.096 |
| `shadow-frame-copysrc` | 64x64 | 0.161 / 0.143 = 1.122 | 0.171 / 0.152 = 1.127 | 0.102 / 0.098 = 1.045 |
| `shadow-frame-copysrc` | 256x256 | 2.517 / 2.201 = 1.144 | 2.675 / 2.405 = 1.112 | 1.606 / 1.492 = 1.076 |
| `shadow-frame-copysrc` | 1920x120 | 9.006 / 8.016 = 1.124 | 10.172 / 8.915 = 1.141 | 6.102 / 5.549 = 1.100 |
| `shadow-frame-copysrc` | 960x540 | 20.684 / 18.573 = 1.114 | 22.927 / 20.319 = 1.128 | 14.007 / 12.859 = 1.089 |
| `shadow-frame-copysrc` | 1920x1080 | 80.788 / 72.393 = 1.116 | 87.084 / 78.061 = 1.116 | 52.881 / 49.432 = 1.070 |
| `map-unmap` | 64x64 | 0.105 / 0.090 = 1.169 | 0.106 / 0.093 = 1.139 | 0.108 / 0.091 = 1.178 |
| `map-unmap` | 256x256 | 0.119 / 0.097 = 1.228 | 0.119 / 0.096 = 1.236 | 0.117 / 0.097 = 1.211 |
| `map-unmap` | 1920x120 | 0.127 / 0.105 = 1.208 | 0.126 / 0.104 = 1.213 | 0.127 / 0.104 = 1.220 |
| `map-unmap` | 960x540 | 0.146 / 0.123 = 1.193 | 0.145 / 0.123 = 1.182 | 0.146 / 0.123 = 1.190 |
| `map-unmap` | 1920x1080 | 0.197 / 0.167 = 1.183 | 0.197 / 0.167 = 1.182 | 0.197 / 0.166 = 1.186 |
| `map-touch` | 64x64 | 0.064 / 0.053 = 1.214 | 0.064 / 0.053 = 1.201 | 0.064 / 0.053 = 1.210 |
| `map-touch` | 256x256 | 0.323 / 0.269 = 1.202 | 0.323 / 0.268 = 1.205 | 0.323 / 0.268 = 1.204 |
| `map-touch` | 1920x120 | 0.227 / 0.193 = 1.178 | 0.228 / 0.191 = 1.191 | 0.228 / 0.191 = 1.192 |
| `map-touch` | 960x540 | 1.010 / 0.847 = 1.192 | 1.011 / 0.844 = 1.198 | 1.011 / 0.843 = 1.200 |
| `map-touch` | 1920x1080 | 2.096 / 1.728 = 1.213 | 2.060 / 1.722 = 1.196 | 2.060 / 1.723 = 1.196 |
| `map` | 64x64 | 0.169 / 0.143 = 1.182 | 0.170 / 0.147 = 1.158 | 0.172 / 0.145 = 1.187 |
| `map` | 256x256 | 0.442 / 0.366 = 1.207 | 0.442 / 0.366 = 1.207 | 0.440 / 0.366 = 1.202 |
| `map` | 1920x120 | 0.354 / 0.300 = 1.181 | 0.354 / 0.301 = 1.177 | 0.356 / 0.297 = 1.200 |
| `map` | 960x540 | 1.157 / 0.970 = 1.192 | 1.158 / 0.966 = 1.198 | 1.157 / 0.966 = 1.198 |
| `map` | 1920x1080 | 2.292 / 1.899 = 1.207 | 2.256 / 1.890 = 1.193 | 2.260 / 1.889 = 1.196 |
| `direct` | 64x64 | 0.023 / 0.023 = 1.021 | - | - |
| `direct` | 256x256 | 0.362 / 0.342 = 1.061 | - | - |
| `direct` | 1920x120 | 1.276 / 1.186 = 1.075 | - | - |
| `direct` | 960x540 | 2.867 / 2.693 = 1.065 | - | - |
| `direct` | 1920x1080 | 11.488 / 11.061 = 1.039 | - | - |
| `direct-heapsrc` | 64x64 | 0.005 / 0.005 = 1.003 | - | - |
| `direct-heapsrc` | 256x256 | 0.088 / 0.089 = 0.993 | - | - |
| `direct-heapsrc` | 1920x120 | 0.316 / 0.325 = 0.972 | - | - |
| `direct-heapsrc` | 960x540 | 0.815 / 0.782 = 1.043 | - | - |
| `direct-heapsrc` | 1920x1080 | 3.344 / 3.209 = 1.042 | - | - |
| `shadow-frame, gap_us=16667` | 64x64 | 0.672 / 0.643 = 1.044 | 0.728 / 0.685 = 1.064 | 0.410 / 0.283 = 1.449 |
| `shadow-frame, gap_us=16667` | 256x256 | 10.768 / 10.355 = 1.040 | 11.527 / 10.999 = 1.048 | 4.523 / 4.464 = 1.013 |
| `shadow-frame, gap_us=16667` | 1920x120 | 38.044 / 36.543 = 1.041 | 40.883 / 38.797 = 1.054 | 16.063 / 15.562 = 1.032 |
| `shadow-frame, gap_us=16667` | 960x540 | 86.612 / 82.897 = 1.045 | 93.002 / 87.694 = 1.061 | 37.082 / 35.357 = 1.049 |
| `shadow-frame, gap_us=16667` | 1920x1080 | 343.791 / 329.245 = 1.044 | 369.257 / 349.691 = 1.056 | 147.262 / 140.298 = 1.050 |
| `shadow-frame-heapsrc, gap_us=16667` | 64x64 | 0.135 / 0.110 = 1.225 | 0.137 / 0.128 = 1.063 | 0.121 / 0.151 = 0.803 |
| `shadow-frame-heapsrc, gap_us=16667` | 256x256 | 2.007 / 1.809 = 1.110 | 2.202 / 1.919 = 1.147 | 1.153 / 1.058 = 1.089 |
| `shadow-frame-heapsrc, gap_us=16667` | 1920x120 | 7.201 / 6.318 = 1.140 | 8.153 / 7.152 = 1.140 | 4.262 / 3.789 = 1.125 |
| `shadow-frame-heapsrc, gap_us=16667` | 960x540 | 16.558 / 14.603 = 1.134 | 18.362 / 16.013 = 1.147 | 9.664 / 8.791 = 1.099 |
| `shadow-frame-heapsrc, gap_us=16667` | 1920x1080 | 63.843 / 56.345 = 1.133 | 70.156 / 61.990 = 1.132 | 36.368 / 33.275 = 1.093 |

## Verdict lines

Printed by the scripts over the logs of this page (observed 2026-12-31):

- `precompose-bench-runs.py`, set `default` ([`default-runs.md`](precompose-bench-reterminal-2026-12-31/default-runs.md)): `Verdict: OK, 5 runs, 90 cases`
- set `g0` ([`g0-runs.md`](precompose-bench-reterminal-2026-12-31/g0-runs.md)): `Verdict: OK, 5 runs, 310 cases`
- set `g16667` ([`g16667-runs.md`](precompose-bench-reterminal-2026-12-31/g16667-runs.md)): `Verdict: OK, 5 runs, 195 cases`
- `precompose-bench-summary.py`, each of the 15 logs ([`bench-summary-verdicts.txt`](precompose-bench-reterminal-2026-12-31/bench-summary-verdicts.txt)):
  `Verdict: OK, <n> cases parsed from a well-formed v1 log; timings only, not a display result.`
- runner, each set: `status=ok`, `runs_ok=5`, `restore=not-pinned`, `exit=0`

## Left as found

Observed 2026-12-31, before and after the sets ([`raw/state.txt`](precompose-bench-reterminal-2026-12-31/raw/state.txt) and a last read after clean-up):

- Governor `ondemand`, not changed; `throttled=0x0`; system state `running`.
- Display clients: none (`pgrep` for the usual compositors, display servers and `drm-harness`); `display-manager`
  inactive; the Slint launcher unit inactive and disabled. Nothing was stopped, so nothing was restored.
- Connectors after: `DSI-1` connected and enabled, `HDMI-A-1` connected and enabled, `HDMI-A-2` disconnected. What
  either showed is not measured.
- No `drm-harness`, runner, sampler or driver process left; the temporary directory (on disk, in the login user's home)
  removed. Package list length (1215 lines) and loaded module count (99) unchanged; nothing installed, no module loaded,
  no reboot, no boot, DRM, udev or seat setting changed.

## Logs

In [`precompose-bench-reterminal-2026-12-31/`](precompose-bench-reterminal-2026-12-31/): `<set>-run<1..5>.log`, `<set>-runs.md`, `g0-frame-fit.md`, `g16667-frame-fit.md`,
`bench-summary-verdicts.txt`, `compare-rpi4.md`, and `raw/` (runner meta, `.DONE` and snapshots per set, clock and
temperature samples, state and throttle readings, driver and comparison scripts, hashes).

## Not measured

The `performance` governor; a display-locked schedule; anything shown on a display; commit to latch; the mapping's cache
attribute; other sizes, outputs and cores; `shadow` with a gap.
