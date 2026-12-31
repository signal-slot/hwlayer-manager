# precompose-bench mapping cost and direct opaque copy on the Verdin AM62P (Cortex-A53, Torizon OS), observed 2026-12-30

`drm-harness precompose-bench` with `--paths blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc`
on the Verdin AM62P (resource `verdin-am62p`) under its running Torizon OS, on one Cortex-A53 core (cpu0) with the
`performance` governor: one set of 5 runs, `--output 1920x1080`. Plan #504, item `map-am62p`. These are the figures `M`
(`map-unmap`, one destination and one overlay) and `K` (`direct`, `direct-heapsrc`, opaque only) of
`docs/drm-blender-shadow-options.md` §11, for this board. Earlier page of this board with the one-frame paths:
[`precompose-bench-verdin-am62p-2026-12-30.md`](precompose-bench-verdin-am62p-2026-12-30.md).

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. All ratios, shares, sums and fits on this page are **inferred** (computed from observed medians), and
so is every explanation.

**These are CPU times only. Nothing was displayed, and commit and latch are not included.** The 1920x1080 buffer is a
full-size buffer that was not displayed: the panel is 1024x600, no 1920x1080 mode was set and nothing was committed. A
CPU blend or copy is not hardware composition. This is a non-milestone timing of a CPU blend on dumb buffers, and it
never counts toward M1, M2 or M3.

Corrected 2026-12-31: derived figures on this page were recomputed from the raw `ns_median` values; logs and measured medians are unchanged.

## Result in short

- **`M` (`map-unmap`):** 0.17 to 0.18 ms at 64x64, 0.22 ms at 256x256, 0.22 to 0.23 ms at 1920x120, 0.31 ms at 960x540, 0.40 ms at 1920x1080
  (observed 2026-12-30). That is 1.0 to 2.4 % of a 16.667 ms frame period (inferred).
- **`K`, mapped overlay (`direct`):** 0.090, 1.425, 4.952, 11.530 and 50.524 ms for the five sizes (observed). That is
  0.10 to 0.12 of the one-frame blend plus copy, and 0.056 to 0.059 of the in-place `blend+sync` (inferred).
- **`K`, heap overlay (`direct-heapsrc`):** 0.005, 0.086, 0.588, 1.349 and 5.266 ms (observed). That is 0.03 to 0.07 of
  the one-frame blend plus copy (inferred).
- By the median, `direct` fits a 16.667 ms frame period up to 960x540 and not at 1920x1080; `direct-heapsrc` fits it at
  all five sizes, 1920x1080 included (inferred). Neither figure includes mapping, sync, filling the heap copy, commit
  or latch.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `c1921aaa974e` | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `0123eb23d6ec8eb4741b16faf847c83070c0720111cdd8ed89efc5b3f23b8c30`, equal on host and board. `precompose-bench-board-run.sh` `7c9978d14b056bf9149f5c0b5db288bc350c0ae18d89b2bdede164d4b116ee8a`, `precompose-board-conditions.sh` `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f`, equal on both sides | observed 2026-12-30 |
| Transfer | scp over the leased ssh into one `mktemp -d` directory under the board's `/tmp`; removed at the end; nothing installed | observed 2026-12-30 |
| Board / OS / kernel | Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker, kernel 6.6.138-7.6.1. Not rebooted: same boot id before and after | observed 2026-12-30 |
| Torizon check before and after | `scripts/am62p-torizon-check.sh` at 10:33:04Z and 11:52:03Z, verdict `TORIZON UP` both times ([before](precompose-bench-map-direct-verdin-am62p-2026-12-30/raw/torizon-check-before.txt), [after](precompose-bench-map-direct-verdin-am62p-2026-12-30/raw/torizon-check-after.txt); boot id lines removed) | observed 2026-12-30 |
| Connector | `LVDS-1`, connected, mode `1024x600` (58.843 Hz, from the earlier page) | observed 2026-12-30 (mode), inferred (rate) |
| Display client | **running**: the `slint-fx-demo` container (process `shader-effects`), not stopped. CPU load over the set 88.5 % of one core (process ticks every 10 s, 470 samples). Not pinned; the samples found it last on cpu1 (84), cpu2 (185) or cpu3 (201), never on the bench's cpu0. A `tailscale` container was also up | observed 2026-12-30 |
| Command | `taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc ti,am62p5 --output 1920x1080 --sizes 64x64,256x256,1920x120,960x540,1920x1080 --paths blend,blend+sync,shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc`; 100 iterations (default); 205 cases per log | observed 2026-12-30 |
| How it was run | [`raw/wrap.sh`](precompose-bench-map-direct-verdin-am62p-2026-12-30/raw/wrap.sh) as a transient systemd unit (`sudo systemd-run --collect --uid=torizon`, on cpu1-3): it pins the governor with `sudo`, runs `precompose-bench-board-run.sh --cpu 0` and restores on every exit. The runner's meta file therefore says `pin=not requested` and `restore=not-pinned`; the PIN and RESTORE lines are the wrapper's | observed 2026-12-30 |
| cpufreq governor | before: `schedutil` on the only policy (policy0 = cpu0-3). `PIN performance` (passwordless `sudo` is allowed to the session user). After: `RESTORE schedutil ok` (rc 0), read back `schedutil` after the unit ended | observed 2026-12-30 |
| Clock | 1400000 kHz before and after; all 4591 one-second samples of cpu0 `scaling_cur_freq` 1400000 | observed 2026-12-30 |
| Temperature (SoC thermal zones main0, main1, main2) | before pinning 77.3 to 78.3 °C; during 77.1 to 83.8 °C; after restore 81.9 to 82.3 °C. No throttling seen in the clock samples | observed 2026-12-30 |
| Mapping attribute | not measured | not measured |
| Left as found | governor `schedutil`; no bench, sampler or unit left; temporary directory removed; `slint-fx-demo` up with the same start time and restart count; no reboot, no other boot chain, no display, DRM or udev setting changed | observed 2026-12-30 |

## Runs

| Run | start to end (UTC) | exit | log |
| --- | --- | --- | --- |
| 1 | 10:33:10 to 10:48:52 | 0 | [log](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-run1.log), [summary](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-run1-summary.md) |
| 2 | 10:48:52 to 11:04:33 | 0 | [log](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-run2.log), [summary](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-run2-summary.md) |
| 3 | 11:04:33 to 11:20:13 | 0 | [log](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-run3.log), [summary](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-run3-summary.md) |
| 4 | 11:20:13 to 11:35:51 | 0 | [log](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-run4.log), [summary](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-run4-summary.md) |
| 5 | 11:35:51 to 11:51:29 | 0 | [log](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-run5.log), [summary](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-run5-summary.md) |

`python3 -I scripts/precompose-bench-runs.py` on the five logs: exit 0, `Verdict: OK, 5 runs, 205 cases`
([`a53-runs.md`](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-runs.md), every path with min-max and spread). Each log's `precompose-bench-summary.py`
verdict: `Verdict: OK, 205 cases parsed from a well-formed v1 log; timings only, not a display result.`
`precompose-frame-fit.py` output, with a hypothetical 60 Hz and with the panel's rate:
[`a53-frame-fit-60hz.md`](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-frame-fit-60hz.md), [`a53-frame-fit-panel.md`](precompose-bench-map-direct-verdin-am62p-2026-12-30/a53-frame-fit-panel.md)
(its "separate sum" columns are `n/a`: the separate `shadow-*` paths were not run).

Every time below is the median over the 5 runs of each run's `ns_median`, in ms; "spread %" is `(max-min)/median` over
those 5 values.

## Mapping cost (`map`)

How to read it (read from source): per iteration the bench maps the base and the overlay, touches both, and unmaps.
`map-unmap` is the two maps plus the two unmaps (`M`); the unmap follows the touch, so it includes tearing down the
touched pages. `map-touch` is one word read in each overlay page and one word written in each page of the rectangle in
the base, so it is page faults plus the accesses: an **upper bound** on the fault cost. `map` is all of it. Nothing is
blended.

Table 1: mapping times, observed 2026-12-30 (no blend; "max" is the largest `ns_max` of `map-unmap` over the runs)

| size | kind | map-unmap ms | spread % | map-touch ms | spread % | map ms | spread % | map-unmap max ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.174 | 3.9 | 0.085 | 0.9 | 0.258 | 4.2 | 0.447 |
| 64x64 | premul100 | 0.169 | 2.5 | 0.085 | 4.1 | 0.254 | 3.1 | 0.579 |
| 64x64 | premul25 | 0.175 | 4.5 | 0.089 | 1.6 | 0.264 | 4.1 | 0.314 |
| 256x256 | opaque | 0.219 | 6.3 | 0.443 | 2.8 | 0.667 | 4.1 | 0.344 |
| 256x256 | premul100 | 0.223 | 5.0 | 0.434 | 0.9 | 0.661 | 2.2 | 0.422 |
| 256x256 | premul25 | 0.216 | 4.1 | 0.431 | 3.4 | 0.653 | 3.9 | 0.407 |
| 1920x120 | opaque | 0.225 | 9.2 | 0.340 | 1.9 | 0.570 | 4.2 | 0.455 |
| 1920x120 | premul100 | 0.230 | 4.4 | 0.341 | 0.9 | 0.578 | 2.9 | 0.929 |
| 1920x120 | premul25 | 0.223 | 4.7 | 0.340 | 1.2 | 0.568 | 2.5 | 0.656 |
| 960x540 | opaque | 0.306 | 3.6 | 1.453 | 1.8 | 1.768 | 1.0 | 0.569 |
| 960x540 | premul100 | 0.311 | 3.2 | 1.458 | 1.4 | 1.774 | 1.1 | 0.660 |
| 960x540 | premul25 | 0.307 | 3.1 | 1.455 | 1.3 | 1.775 | 1.2 | 0.947 |
| 1920x1080 | opaque | 0.402 | 1.7 | 3.152 | 0.8 | 3.563 | 0.8 | 0.866 |
| 1920x1080 | premul100 | 0.404 | 1.5 | 3.165 | 1.1 | 3.577 | 0.9 | 0.931 |
| 1920x1080 | premul25 | 0.403 | 1.6 | 3.160 | 0.4 | 3.566 | 0.8 | 0.915 |

The kind makes no material difference, as expected for a path that blends nothing (inferred).

Table 2: `map-unmap` as a share, in percent, of the frame period and of the 64x64 and 256x256 one-frame totals of the
same kind (inferred from observed 2026-12-30 medians; `mapped` = `shadow-frame`, `heap` = `shadow-frame-heapsrc`
one-frame totals; `M` is the row's size, the total is the column's)

| size of M | kind | map-unmap ms | of 16.667 ms | of 16.994 ms | of 64x64 mapped | of 64x64 heap | of 256x256 mapped | of 256x256 heap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 0.174 | 1.04 | 1.02 | 17.8 | 55.9 | 1.1 | 3.2 |
| 64x64 | premul100 | 0.169 | 1.02 | 1.00 | 16.4 | 52.3 | 1.0 | 3.0 |
| 64x64 | premul25 | 0.175 | 1.05 | 1.03 | 19.3 | 75.2 | 1.2 | 4.3 |
| 256x256 | opaque | 0.219 | 1.32 | 1.29 | 22.5 | 70.5 | 1.3 | 4.0 |
| 256x256 | premul100 | 0.223 | 1.34 | 1.31 | 21.6 | 68.9 | 1.3 | 3.9 |
| 256x256 | premul25 | 0.216 | 1.30 | 1.27 | 23.8 | 92.7 | 1.4 | 5.3 |
| 1920x120 | opaque | 0.225 | 1.35 | 1.33 | 23.1 | 72.4 | 1.4 | 4.1 |
| 1920x120 | premul100 | 0.230 | 1.38 | 1.35 | 22.3 | 71.1 | 1.3 | 4.0 |
| 1920x120 | premul25 | 0.223 | 1.34 | 1.31 | 24.6 | 95.7 | 1.5 | 5.5 |
| 960x540 | opaque | 0.306 | 1.84 | 1.80 | 31.4 | 98.3 | 1.9 | 5.6 |
| 960x540 | premul100 | 0.311 | 1.87 | 1.83 | 30.1 | 96.2 | 1.8 | 5.4 |
| 960x540 | premul25 | 0.307 | 1.84 | 1.81 | 33.8 | 131.8 | 2.1 | 7.6 |
| 1920x1080 | opaque | 0.402 | 2.41 | 2.36 | 41.2 | 129.1 | 2.5 | 7.3 |
| 1920x1080 | premul100 | 0.404 | 2.42 | 2.38 | 39.2 | 125.0 | 2.3 | 7.1 |
| 1920x1080 | premul25 | 0.403 | 2.42 | 2.37 | 44.4 | 173.0 | 2.7 | 10.0 |

The frame period 16.667 ms is a hypothetical 1920x1080 at 60 Hz; 16.994 ms is the panel at 58.843 Hz. Taking `M` and
the one-frame total at the same size: 64x64, 16 to 19 % (mapped) and 52 to 75 % (heap); 256x256, 1.3 to 1.4 % and 3.9
to 5.3 % (inferred).

## Direct opaque copy (`direct`, `direct-heapsrc`)

How to read it (read from source): `direct` writes `source | 0xFF000000` row by row over the rectangle in the mapped
base; the destination is not loaded by the Rust source (the machine code was not checked). The buffers are mapped once
outside the timing and there are **no sync brackets**, like the shadow paths. `opaque` only. The `-heapsrc` copy of the
overlay into heap memory is not timed.

Table 3: `direct` (mapped overlay) against the `shadow-frame` blend parts, opaque, observed 2026-12-30 (ratios inferred)

| size | direct ms | spread % | direct max ms | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | blend+copy ms | shadow-frame total ms | direct : blend+copy | direct : total |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | 0.090 | 6.4 | 0.177 | 0.173 | 0.793 | 0.006 | 0.799 | 0.975 | 0.112 | 0.092 |
| 256x256 | 1.425 | 0.9 | 2.800 | 2.754 | 13.307 | 0.308 | 13.615 | 16.377 | 0.105 | 0.087 |
| 1920x120 | 4.952 | 1.0 | 6.249 | 9.599 | 45.793 | 0.631 | 46.424 | 56.051 | 0.107 | 0.088 |
| 960x540 | 11.530 | 0.7 | 13.089 | 21.944 | 103.284 | 1.727 | 105.011 | 127.048 | 0.110 | 0.091 |
| 1920x1080 | 50.524 | 0.4 | 54.306 | 87.166 | 412.177 | 5.235 | 417.412 | 504.811 | 0.121 | 0.100 |

Table 4: `direct-heapsrc` against the `shadow-frame-heapsrc` blend parts, opaque, observed 2026-12-30 (ratios inferred)

| size | direct-heapsrc ms | spread % | direct-heapsrc max ms | shadow-frame-heapsrc refresh ms | shadow-frame-heapsrc blend ms | shadow-frame-heapsrc copy ms | blend+copy ms | shadow-frame-heapsrc total ms | direct-heapsrc : blend+copy | direct-heapsrc : total |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | 0.005 | 2.4 | 0.012 | 0.172 | 0.132 | 0.006 | 0.138 | 0.311 | 0.040 | 0.018 |
| 256x256 | 0.086 | 14.9 | 0.299 | 2.763 | 2.409 | 0.298 | 2.706 | 5.488 | 0.032 | 0.016 |
| 1920x120 | 0.588 | 9.3 | 1.379 | 9.502 | 7.836 | 0.644 | 8.480 | 18.050 | 0.069 | 0.033 |
| 960x540 | 1.349 | 6.9 | 2.524 | 21.849 | 18.048 | 1.633 | 19.680 | 41.505 | 0.069 | 0.033 |
| 1920x1080 | 5.266 | 2.6 | 7.276 | 87.105 | 70.713 | 5.357 | 76.070 | 163.364 | 0.069 | 0.032 |

Table 5: both direct paths against the in-place blend (`blend`, `blend+sync`, mapped overlay), opaque, observed
2026-12-30 (ratios inferred)

| size | blend ms | blend+sync ms | spread % | direct ms | direct : blend+sync | direct-heapsrc ms | direct-heapsrc : blend+sync |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | 1.516 | 1.522 | 2.4 | 0.090 | 0.059 | 0.005 | 0.004 |
| 256x256 | 24.780 | 24.830 | 0.6 | 1.425 | 0.057 | 0.086 | 0.003 |
| 1920x120 | 85.331 | 85.454 | 0.5 | 4.952 | 0.058 | 0.588 | 0.007 |
| 960x540 | 196.326 | 196.226 | 0.6 | 11.530 | 0.059 | 1.349 | 0.007 |
| 1920x1080 | 899.637 | 900.097 | 0.5 | 50.524 | 0.056 | 5.266 | 0.006 |

`blend+sync` has no heap-overlay variant, so the last column compares across overlay sources.

Fit against a frame period of 16.667 ms (inferred, by the median): `direct` fits at 64x64, 256x256, 1920x120 and 960x540,
not at 1920x1080; `direct-heapsrc` fits at all sizes up to 1920x1080. The same holds against 16.994 ms. The one-frame
`shadow-frame` fits are in the two frame-fit files: opaque mapped 64x64 and 256x256, opaque heap 64x64 and 256x256.
A pipeline that maps per frame would pay `M` and the faults on top of these; no path times that together with a direct
copy, and adding the medians would be an inference.

## Against the earlier page of the same day

The `shadow-frame` totals agree with set A of
[`precompose-bench-verdin-am62p-2026-12-30.md`](precompose-bench-verdin-am62p-2026-12-30.md), for example opaque
64x64 0.975 against 0.977 ms and 1920x1080 504.8 against 505.6 ms (inferred comparison of observed medians).

## Not measured

- The dumb-buffer mapping attribute.
- A displayed 1920x1080 frame; commit, latch and scanout.
- A direct copy with mapping or sync inside the timing, and the cost of filling the heap overlay copy.
- Runs with the display demo stopped; another governor or core; hardware performance counters.

## Files

[`precompose-bench-map-direct-verdin-am62p-2026-12-30/`](precompose-bench-map-direct-verdin-am62p-2026-12-30/): `a53-run1..5.log` with summaries, `a53-runs.md`, the two frame-fit files, and `raw/` (stderr,
runner meta and `.DONE`, snapshots, PIN and RESTORE lines, state file, clock and temperature samples, display client
load samples, board state and Torizon checks before and after, the wrapper and the state script).

A CPU blend is not hardware composition: nothing here was shown on the display, and it never counts toward M1, M2 or M3.
