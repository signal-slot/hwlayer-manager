# One-frame CPU blend after shorter idle gaps on the NanoPC-T6 (RK3588), Cortex-A76 and Cortex-A55, observed 2026-12-30

`drm-harness precompose-bench --paths shadow-frame,shadow-frame-heapsrc` on the NanoPC-T6 (resource `nanopc-t6`), on one
Cortex-A76 core (cpu4) and one Cortex-A55 core (cpu0), with a minimum sleep of 0, 1000, 4000, 8000, 12000 and 16667 us
before each timed iteration, under the `ondemand` governor as found. Plan #504, item `gap-sweep-t6`. It follows
[`precompose-bench-paced-nanopc-t6-2026-12-30.md`](precompose-bench-paced-nanopc-t6-2026-12-30.md) (not modified), which
tested only 0 and 16667 us. No earlier `precompose-bench-gap-sweep-*` page was in the tree when this one was written.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers are not written here.

**CPU time only.** Nothing was displayed or committed. These are CPU blends, not hardware composition. This is
non-milestone timing evidence and never counts toward M1, M2 or M3.

## What a gap is here

- `--gap-us N` sleeps at least N microseconds before every timed iteration, outside the timed interval; timer slack and
  wake-up add to it. A gap of 0 means the option was not given (read from source, `tools/drm-harness/README.md`).
- A gap is a **minimum sleep**. It **does not prove an idle core**, nor a lower clock, before any particular iteration.
- "Leaves the gap 0 spread" means: the median of the 5 per-run medians at that gap is above the largest or below the
  smallest of the 5 per-run medians at gap 0. The page gives the smallest tested gap where that happens. With 5 runs and a
  spread of a few tenths of a percent, differences under 1 % trip it (inferred).

## Summary

Computed from the tables below (inferred). Ratios are to the gap 0 median of the same session.

- **A76, 64x64:** the median first leaves the gap 0 spread upward at 4000 us for heap opaque, heap premul100 and both
  premul25 cases, at 8000 us for mapped premul100 and at 16667 us for mapped opaque. No case does at 1000 us. The largest
  ratio is 4.87 (heap premul100 at 8000 and 12000 us, about +0.2 ms). Medians at this size jump between levels from gap
  to gap.
- **A76, 256x256:** opaque and premul100 already leave at **1000 us**, the shortest gap tested, from both sources: heap
  opaque 1.36, mapped premul100 1.37, heap premul100 1.20 (mapped opaque leaves by under 1 % at 1000 us and steps to 1.39
  at 4000 us). premul25 leaves at 8000 us (heap) and 12000 us (mapped).
- **A76, 1920x120 and 960x540:** the medians fall on two levels about 1.35 times apart in several mapped cases (for
  example 960x540 premul100: about 32.9 and 44.8 ms per run), and the 5 gap 0 runs hold both. The flags and ratios there
  (0.73 to 1.37) say which level most runs landed on; they do not show a gap threshold.
- **A55:** from 256x256 up every median is within 1 % of gap 0 at every gap, so the flags there are not a practical
  effect. At 64x64 single cases step up: heap opaque 2.41 at 12000 us, mapped premul100 1.87 at 16667 us, mapped premul25
  1.70 at 8000 and 16667 us; the other 64x64 medians stay within 1.04.
- **Largest iteration** (`ns_max`): A76 64x64 and 256x256 grow with the gap, up to 4.61 times the gap 0 value (64x64 heap
  premul25 at 16667 us). A55 256x256 opaque mapped stays at 1.00 to 1.01 times at 1000 and 4000 us, is about 1.85 times from
  8000 us, and is over the frame period at 8000, 12000 and 16667 us.

### Why gap 0 differs from the paced page on the A76

This session's A76 gap 0 median for 256x256 opaque mapped is 3.89 ms (all 5 runs); the paced page had 5.35 ms back to
back under `ondemand` and 5.38 ms under `performance` (observed 2026-12-30). Here the per-run medians of that case are
about 3.89 ms in all runs at 0 and 1000 us, and mostly 5.35 to 5.45 or 6.4 to 6.5 ms from 4000 us. So the A76 has
several speed levels for the same work, and a run lands on one of them (inferred). The cause is **not measured**: the sampled
`scaling_cur_freq` is not the actual core or memory clock, and memory frequency and buffer placement were not recorded.
"Starts at 1000 us" therefore holds for this session and this method (one run per set, 5 s pause before each), and the
A76 ratios should not be carried to another session.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `1b021158`, harness and scripts unchanged | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `73fa61471501a11508d1977b548d1a64317562f0b2ed89afe7d826287420d4d0` on host and board (the same value as on the paced page). Runner sha256 `7c9978d14b056bf9149f5c0b5db288bc350c0ae18d89b2bdede164d4b116ee8a`, conditions script `d8a07f39a5164cf1bbc02128e6b3b9e98667f6dc59becb7664538efc8f0aac1f`, the same on both | observed 2026-12-30 |
| Board / kernel | NanoPC-T6, `6.18.55-current-rockchip64`; not rebooted in this session | observed 2026-12-30 |
| DRM device, mode, period | `/dev/dri/card0`; mode 1920x1080, pixel clock 148500 kHz, total 2200x1125 (DRM debugfs `state`, read after the sets) | observed 2026-12-30 |
| Frame period | 148500000 / (2200 x 1125) = 60.000 Hz, frame period 16.667 ms | inferred |
| Paths | `shadow-frame` (mapped overlay source) and `shadow-frame-heapsrc` (heap source): refresh, blend into the shadow and copy back in one timed iteration | read from source |
| Command | `drm-harness precompose-bench --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes 64x64,256x256,1920x120,960x540 --paths shadow-frame,shadow-frame-heapsrc`, plus `--gap-us N` for the non-zero gaps; default 100 iterations; kinds opaque, premul100, premul25; 96 `BENCH` lines per log | observed 2026-12-30 |
| Method | [`raw/run-sweep.sh`](precompose-bench-gap-sweep-nanopc-t6-2026-12-30/raw/run-sweep.sh), started with `nohup setsid`: 5 rounds; in each, A76 then A55, one run of every gap, the gap order rotated by one place per round. A "set" below is one run through `precompose-bench-board-run.sh --runs 1` (`taskset -c 4` or `-c 0`, no governor pinning, sample interval 0.5 s), after a 5 s pause; runner and sampler started on cpu6. 60 sets, first log 22:23:07Z, last set ended 23:22:30Z | observed 2026-12-30 |
| Governor | `ondemand` on all three policies, never written | observed 2026-12-30 |
| Display client | none: `display-manager` inactive in every listing; no holder of `card0`, `card1` or `renderD128` before or after any set, only the bench itself during them. Nothing was stopped | observed 2026-12-30 |
| Result | 60 sets `status=ok`, all exit 0, runner stderr empty; every run passed the bench's pixel checks (it fails the run otherwise) | observed 2026-12-30, read from source |
| Temperature | 7 SoC thermal zones, 49.9 to 55.5 °C before, during and after all 60 sets; per set below | observed 2026-12-30 |
| Mapping attribute | not measured | not measured |
| Left as found | governors `ondemand` on all three policies; temporary directory removed; no bench or driver process left; nothing installed, no reboot | observed 2026-12-30 |

## Verdict lines

`python3 -I scripts/precompose-bench-runs.py` on the 5 logs of each gap and core (`bench-<core>-g<gap>-runs.txt`):

```
a76-g0:     Verdict: OK, 5 runs, 96 cases
a76-g1000:  Verdict: OK, 5 runs, 96 cases
a76-g4000:  Verdict: OK, 5 runs, 96 cases
a76-g8000:  Verdict: OK, 5 runs, 96 cases
a76-g12000: Verdict: OK, 5 runs, 96 cases
a76-g16667: Verdict: OK, 5 runs, 96 cases
a55-g0:     Verdict: OK, 5 runs, 96 cases
a55-g1000:  Verdict: OK, 5 runs, 96 cases
a55-g4000:  Verdict: OK, 5 runs, 96 cases
a55-g8000:  Verdict: OK, 5 runs, 96 cases
a55-g12000: Verdict: OK, 5 runs, 96 cases
a55-g16667: Verdict: OK, 5 runs, 96 cases
```

`precompose-bench-summary.py` on each of the 60 logs: `Verdict: OK, 96 cases parsed from a well-formed v1 log; timings
only, not a display result.` `precompose-frame-fit.py --refresh-hz 60` (`-frame-fit.txt`) exited 0 for all twelve groups.

## Sizes that fit the frame period

Frame period 16.667 ms, by median of the 5 runs (observed times, fits inferred). Sizes are the sizes asked.

| core | kind | mapped source fits at every gap | heap source fits at every gap |
| --- | --- | --- | --- |
| A76 | opaque, premul100 | 64x64, 256x256 | 64x64, 256x256, 1920x120, 960x540 |
| A76 | premul25 | 64x64, 256x256, 1920x120 | 64x64, 256x256, 1920x120, 960x540 |
| A55 | opaque, premul100, premul25 | 64x64, 256x256 | 64x64, 256x256, 1920x120 |

One size changes with the gap: A76 1920x120 premul100 mapped fits by median at 8000 us only (the two levels above).
By `ns_max`, A55 256x256 opaque mapped does not fit at 8000 us and more, and A55 1920x120 premul100 heap had one iteration
over the period at 1000 us.

## Tables

"mapped" and "heap" are the overlay source. A `^` or `v` after a median marks it above or below the gap 0 spread.

Table 1: one-frame blend total on Cortex-A76 (cpu4), governor as found (`ondemand`): median total in ms by gap (gap 0 is back to back; gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667), 5 runs each, observed 2026-12-30. The "leaves gap 0" column is inferred.

| size | kind | source | path | gap 0 median (min-max of runs) | 1000 | 4000 | 8000 | 12000 | 16667 | leaves gap 0 spread at |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | shadow-frame | 0.388 (0.244-0.496) | 0.248 | 0.391 | 0.391 | 0.246 | 0.499^ | 16667 us, above |
| 64x64 | opaque | heap | shadow-frame-heapsrc | 0.051 (0.051-0.160) | 0.051 | 0.164^ | 0.169^ | 0.070 | 0.247^ | 4000 us, above |
| 64x64 | premul100 | mapped | shadow-frame | 0.260 (0.258-0.425) | 0.258 | 0.260 | 0.440^ | 0.426^ | 0.609^ | 8000 us, above |
| 64x64 | premul100 | heap | shadow-frame-heapsrc | 0.054 (0.054-0.055) | 0.055 | 0.073^ | 0.264^ | 0.264^ | 0.074^ | 4000 us, above |
| 64x64 | premul25 | mapped | shadow-frame | 0.106 (0.105-0.106) | 0.106 | 0.195^ | 0.170^ | 0.195^ | 0.256^ | 4000 us, above |
| 64x64 | premul25 | heap | shadow-frame-heapsrc | 0.027 (0.027-0.027) | 0.027 | 0.046^ | 0.045^ | 0.046^ | 0.046^ | 4000 us, above |
| 256x256 | opaque | mapped | shadow-frame | 3.889 (3.866-3.893) | 3.894^ | 5.398^ | 5.377^ | 5.384^ | 5.377^ | 1000 us, above |
| 256x256 | opaque | heap | shadow-frame-heapsrc | 0.794 (0.791-0.794) | 1.083^ | 0.970^ | 0.963^ | 0.981^ | 2.621^ | 1000 us, above |
| 256x256 | premul100 | mapped | shadow-frame | 4.114 (4.098-4.118) | 5.628^ | 5.641^ | 5.641^ | 5.654^ | 4.136^ | 1000 us, above |
| 256x256 | premul100 | heap | shadow-frame-heapsrc | 0.854 (0.851-0.855) | 1.022^ | 1.041^ | 1.048^ | 1.053^ | 1.165^ | 1000 us, above |
| 256x256 | premul25 | mapped | shadow-frame | 3.104 (1.682-3.109) | 2.559 | 2.537 | 2.549 | 3.118^ | 2.955 | 12000 us, above |
| 256x256 | premul25 | heap | shadow-frame-heapsrc | 0.574 (0.571-0.702) | 0.604 | 0.584 | 0.717^ | 0.884^ | 0.709^ | 8000 us, above |
| 1920x120 | opaque | mapped | shadow-frame | 18.794 (13.696-18.881) | 18.845 | 18.857 | 18.841 | 18.804 | 18.844 | none |
| 1920x120 | opaque | heap | shadow-frame-heapsrc | 3.303 (2.751-3.761) | 3.306 | 3.508 | 2.770 | 3.326 | 3.318 | none |
| 1920x120 | premul100 | mapped | shadow-frame | 19.751 (14.522-22.324) | 19.710 | 20.147 | 14.534 | 20.054 | 20.233 | none |
| 1920x120 | premul100 | heap | shadow-frame-heapsrc | 3.534 (2.947-3.747) | 3.531 | 3.572 | 3.569 | 3.620 | 3.559 | none |
| 1920x120 | premul25 | mapped | shadow-frame | 8.871 (5.891-8.892) | 10.872^ | 8.916^ | 8.900^ | 8.898^ | 9.460^ | 1000 us, above |
| 1920x120 | premul25 | heap | shadow-frame-heapsrc | 1.974 (1.970-2.431) | 1.983 | 1.683v | 2.001 | 2.003 | 2.003 | 4000 us, below |
| 960x540 | opaque | mapped | shadow-frame | 42.519 (42.474-44.102) | 42.569 | 30.997v | 42.566 | 42.593 | 42.534 | 4000 us, below |
| 960x540 | opaque | heap | shadow-frame-heapsrc | 7.678 (7.606-7.687) | 7.571v | 7.646 | 7.638 | 7.638 | 7.673 | 1000 us, below |
| 960x540 | premul100 | mapped | shadow-frame | 32.981 (32.713-44.645) | 44.406 | 44.953^ | 45.074^ | 45.097^ | 44.980^ | 4000 us, above |
| 960x540 | premul100 | heap | shadow-frame-heapsrc | 8.121 (6.856-8.212) | 8.182 | 8.227^ | 8.359^ | 8.273^ | 8.351^ | 4000 us, above |
| 960x540 | premul25 | mapped | shadow-frame | 20.156 (19.989-20.179) | 20.092 | 20.172 | 20.167 | 20.137 | 20.171 | none |
| 960x540 | premul25 | heap | shadow-frame-heapsrc | 4.579 (4.552-5.609) | 4.575 | 4.668 | 4.645 | 4.720 | 4.757 | none |

Table 2: the same sets on Cortex-A76 (cpu4): ratio of each median to the gap 0 median (inferred), for gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667; observed 2026-12-30.

| size | kind | source | 1000 | 4000 | 8000 | 12000 | 16667 |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.64 | 1.01 | 1.01 | 0.64 | 1.29 |
| 64x64 | opaque | heap | 1.00 | 3.21 | 3.30 | 1.38 | 4.84 |
| 64x64 | premul100 | mapped | 0.99 | 1.00 | 1.69 | 1.64 | 2.34 |
| 64x64 | premul100 | heap | 1.01 | 1.34 | 4.87 | 4.87 | 1.37 |
| 64x64 | premul25 | mapped | 1.00 | 1.85 | 1.61 | 1.85 | 2.43 |
| 64x64 | premul25 | heap | 1.01 | 1.73 | 1.71 | 1.74 | 1.74 |
| 256x256 | opaque | mapped | 1.00 | 1.39 | 1.38 | 1.38 | 1.38 |
| 256x256 | opaque | heap | 1.36 | 1.22 | 1.21 | 1.24 | 3.30 |
| 256x256 | premul100 | mapped | 1.37 | 1.37 | 1.37 | 1.37 | 1.01 |
| 256x256 | premul100 | heap | 1.20 | 1.22 | 1.23 | 1.23 | 1.36 |
| 256x256 | premul25 | mapped | 0.82 | 0.82 | 0.82 | 1.00 | 0.95 |
| 256x256 | premul25 | heap | 1.05 | 1.02 | 1.25 | 1.54 | 1.24 |
| 1920x120 | opaque | mapped | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 1920x120 | opaque | heap | 1.00 | 1.06 | 0.84 | 1.01 | 1.00 |
| 1920x120 | premul100 | mapped | 1.00 | 1.02 | 0.74 | 1.02 | 1.02 |
| 1920x120 | premul100 | heap | 1.00 | 1.01 | 1.01 | 1.02 | 1.01 |
| 1920x120 | premul25 | mapped | 1.23 | 1.01 | 1.00 | 1.00 | 1.07 |
| 1920x120 | premul25 | heap | 1.00 | 0.85 | 1.01 | 1.01 | 1.01 |
| 960x540 | opaque | mapped | 1.00 | 0.73 | 1.00 | 1.00 | 1.00 |
| 960x540 | opaque | heap | 0.99 | 1.00 | 0.99 | 0.99 | 1.00 |
| 960x540 | premul100 | mapped | 1.35 | 1.36 | 1.37 | 1.37 | 1.36 |
| 960x540 | premul100 | heap | 1.01 | 1.01 | 1.03 | 1.02 | 1.03 |
| 960x540 | premul25 | mapped | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 960x540 | premul25 | heap | 1.00 | 1.02 | 1.01 | 1.03 | 1.04 |

Table 3: the same sets on Cortex-A76 (cpu4): largest iteration (`ns_max`) of all 5 runs in ms, gap 0 and gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667; observed 2026-12-30.

| size | kind | source | 0 | 1000 | 4000 | 8000 | 12000 | 16667 |
|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.676 | 0.522 | 0.503 | 0.539 | 0.573 | 0.758 |
| 64x64 | opaque | heap | 0.288 | 0.064 | 0.290 | 0.289 | 0.318 | 0.328 |
| 64x64 | premul100 | mapped | 0.463 | 0.302 | 0.631 | 0.815 | 0.841 | 0.863 |
| 64x64 | premul100 | heap | 0.127 | 0.072 | 0.212 | 0.379 | 0.469 | 0.311 |
| 64x64 | premul25 | mapped | 0.136 | 0.120 | 0.262 | 0.297 | 0.338 | 0.338 |
| 64x64 | premul25 | heap | 0.044 | 0.038 | 0.146 | 0.147 | 0.161 | 0.204 |
| 256x256 | opaque | mapped | 3.972 | 3.989 | 8.917 | 11.317 | 11.496 | 11.146 |
| 256x256 | opaque | heap | 0.902 | 1.195 | 1.126 | 1.188 | 2.695 | 2.733 |
| 256x256 | premul100 | mapped | 4.205 | 6.916 | 6.929 | 6.908 | 8.571 | 9.756 |
| 256x256 | premul100 | heap | 0.930 | 1.219 | 1.256 | 1.259 | 2.318 | 2.936 |
| 256x256 | premul25 | mapped | 3.221 | 3.206 | 3.217 | 3.200 | 3.843 | 3.896 |
| 256x256 | premul25 | heap | 0.758 | 0.778 | 0.813 | 1.313 | 1.174 | 1.370 |
| 1920x120 | opaque | mapped | 23.066 | 23.017 | 23.183 | 29.075 | 27.639 | 30.745 |
| 1920x120 | opaque | heap | 3.864 | 3.879 | 3.862 | 3.868 | 3.881 | 3.872 |
| 1920x120 | premul100 | mapped | 24.464 | 25.678 | 25.557 | 25.198 | 25.582 | 29.618 |
| 1920x120 | premul100 | heap | 4.184 | 4.163 | 4.179 | 4.166 | 4.240 | 4.187 |
| 1920x120 | premul25 | mapped | 11.091 | 11.122 | 11.112 | 11.109 | 11.098 | 12.098 |
| 1920x120 | premul25 | heap | 2.555 | 2.551 | 2.564 | 2.559 | 2.562 | 3.291 |
| 960x540 | opaque | mapped | 52.196 | 52.148 | 52.077 | 52.157 | 52.134 | 69.523 |
| 960x540 | opaque | heap | 8.882 | 8.974 | 8.932 | 8.960 | 9.042 | 8.965 |
| 960x540 | premul100 | mapped | 55.145 | 55.105 | 55.291 | 55.254 | 55.359 | 55.182 |
| 960x540 | premul100 | heap | 9.932 | 9.791 | 9.837 | 9.767 | 9.823 | 9.841 |
| 960x540 | premul25 | mapped | 25.174 | 25.166 | 25.172 | 25.340 | 25.140 | 25.351 |
| 960x540 | premul25 | heap | 5.962 | 5.884 | 6.058 | 5.996 | 6.012 | 7.342 |

Table 4: one-frame blend total on Cortex-A55 (cpu0), governor as found (`ondemand`): median total in ms by gap (gap 0 is back to back; gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667), 5 runs each, observed 2026-12-30. The "leaves gap 0" column is inferred.

| size | kind | source | path | gap 0 median (min-max of runs) | 1000 | 4000 | 8000 | 12000 | 16667 | leaves gap 0 spread at |
|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | shadow-frame | 0.560 (0.559-0.562) | 0.561 | 0.563^ | 0.563^ | 0.563^ | 0.564^ | 4000 us, above |
| 64x64 | opaque | heap | shadow-frame-heapsrc | 0.204 (0.204-0.204) | 0.205^ | 0.208^ | 0.209^ | 0.492^ | 0.208^ | 1000 us, above |
| 64x64 | premul100 | mapped | shadow-frame | 0.593 (0.591-0.594) | 0.595^ | 0.598^ | 0.598^ | 0.597^ | 1.110^ | 1000 us, above |
| 64x64 | premul100 | heap | shadow-frame-heapsrc | 0.214 (0.214-0.214) | 0.215^ | 0.218^ | 0.218^ | 0.218^ | 0.218^ | 1000 us, above |
| 64x64 | premul25 | mapped | shadow-frame | 0.501 (0.500-0.503) | 0.503 | 0.505^ | 0.851^ | 0.505^ | 0.852^ | 4000 us, above |
| 64x64 | premul25 | heap | shadow-frame-heapsrc | 0.141 (0.141-0.141) | 0.142^ | 0.145^ | 0.145^ | 0.146^ | 0.145^ | 1000 us, above |
| 256x256 | opaque | mapped | shadow-frame | 8.953 (8.939-8.956) | 8.954 | 8.961^ | 8.955 | 8.959^ | 8.950 | 4000 us, above |
| 256x256 | opaque | heap | shadow-frame-heapsrc | 3.201 (3.195-3.204) | 3.201 | 3.202 | 3.205^ | 3.206^ | 3.205^ | 8000 us, above |
| 256x256 | premul100 | mapped | shadow-frame | 9.471 (9.450-9.476) | 9.460 | 9.465 | 9.460 | 9.460 | 9.451 | none |
| 256x256 | premul100 | heap | shadow-frame-heapsrc | 3.344 (3.337-3.348) | 3.345 | 3.347 | 3.349^ | 3.353^ | 3.352^ | 8000 us, above |
| 256x256 | premul25 | mapped | shadow-frame | 8.000 (7.984-8.005) | 7.996 | 8.004 | 8.006^ | 7.997 | 8.005^ | 8000 us, above |
| 256x256 | premul25 | heap | shadow-frame-heapsrc | 2.182 (2.176-2.188) | 2.181 | 2.183 | 2.185 | 2.187 | 2.185 | none |
| 1920x120 | opaque | mapped | shadow-frame | 31.217 (31.208-31.233) | 31.231 | 31.246^ | 31.226 | 31.205v | 31.202v | 4000 us, above |
| 1920x120 | opaque | heap | shadow-frame-heapsrc | 11.053 (11.040-11.060) | 11.039v | 11.048 | 11.039v | 11.040v | 11.032v | 1000 us, below |
| 1920x120 | premul100 | mapped | shadow-frame | 32.962 (32.947-32.977) | 32.968 | 32.969 | 32.962 | 32.941v | 32.938v | 12000 us, below |
| 1920x120 | premul100 | heap | shadow-frame-heapsrc | 11.537 (11.524-11.543) | 11.537 | 11.550^ | 11.536 | 11.540 | 11.534 | 4000 us, above |
| 1920x120 | premul25 | mapped | shadow-frame | 27.929 (27.913-27.936) | 27.920 | 27.939^ | 27.928 | 27.906v | 27.899v | 4000 us, above |
| 1920x120 | premul25 | heap | shadow-frame-heapsrc | 7.488 (7.481-7.502) | 7.483 | 7.483 | 7.489 | 7.485 | 7.492 | none |
| 960x540 | opaque | mapped | shadow-frame | 70.766 (70.719-70.858) | 70.769 | 70.788 | 70.802 | 70.742 | 70.835 | none |
| 960x540 | opaque | heap | shadow-frame-heapsrc | 25.695 (25.593-25.767) | 25.630 | 25.642 | 25.585v | 25.608 | 25.765 | 8000 us, below |
| 960x540 | premul100 | mapped | shadow-frame | 74.753 (74.725-74.870) | 74.924^ | 74.792 | 74.821 | 74.720v | 74.906^ | 1000 us, above |
| 960x540 | premul100 | heap | shadow-frame-heapsrc | 26.749 (26.723-26.786) | 26.748 | 26.746 | 26.726 | 26.752 | 26.772 | none |
| 960x540 | premul25 | mapped | shadow-frame | 63.194 (63.103-63.309) | 63.166 | 63.203 | 63.138 | 63.121 | 63.123 | none |
| 960x540 | premul25 | heap | shadow-frame-heapsrc | 17.263 (17.231-17.270) | 17.264 | 17.236 | 17.222v | 17.239 | 17.199v | 8000 us, below |

Table 5: the same sets on Cortex-A55 (cpu0): ratio of each median to the gap 0 median (inferred), for gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667; observed 2026-12-30.

| size | kind | source | 1000 | 4000 | 8000 | 12000 | 16667 |
|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 1.00 | 1.01 | 1.01 | 1.00 | 1.01 |
| 64x64 | opaque | heap | 1.01 | 1.02 | 1.02 | 2.41 | 1.02 |
| 64x64 | premul100 | mapped | 1.00 | 1.01 | 1.01 | 1.01 | 1.87 |
| 64x64 | premul100 | heap | 1.00 | 1.02 | 1.02 | 1.02 | 1.02 |
| 64x64 | premul25 | mapped | 1.00 | 1.01 | 1.70 | 1.01 | 1.70 |
| 64x64 | premul25 | heap | 1.01 | 1.03 | 1.03 | 1.04 | 1.03 |
| 256x256 | opaque | mapped | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 256x256 | opaque | heap | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 256x256 | premul100 | mapped | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 256x256 | premul100 | heap | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 256x256 | premul25 | mapped | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 256x256 | premul25 | heap | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 1920x120 | opaque | mapped | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 1920x120 | opaque | heap | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 1920x120 | premul100 | mapped | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 1920x120 | premul100 | heap | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 1920x120 | premul25 | mapped | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 1920x120 | premul25 | heap | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 960x540 | opaque | mapped | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 960x540 | opaque | heap | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 960x540 | premul100 | mapped | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 960x540 | premul100 | heap | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 960x540 | premul25 | mapped | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| 960x540 | premul25 | heap | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |

Table 6: the same sets on Cortex-A55 (cpu0): largest iteration (`ns_max`) of all 5 runs in ms, gap 0 and gap_us=1000, gap_us=4000, gap_us=8000, gap_us=12000, gap_us=16667; observed 2026-12-30.

| size | kind | source | 0 | 1000 | 4000 | 8000 | 12000 | 16667 |
|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | mapped | 0.697 | 0.621 | 0.620 | 0.621 | 0.634 | 1.667 |
| 64x64 | opaque | heap | 0.244 | 0.231 | 0.263 | 0.571 | 0.795 | 0.524 |
| 64x64 | premul100 | mapped | 0.652 | 0.738 | 1.164 | 1.171 | 1.703 | 1.774 |
| 64x64 | premul100 | heap | 0.380 | 0.282 | 0.575 | 0.571 | 0.865 | 0.591 |
| 64x64 | premul25 | mapped | 0.644 | 0.648 | 0.562 | 1.077 | 0.916 | 1.259 |
| 64x64 | premul25 | heap | 0.213 | 0.185 | 0.199 | 0.341 | 0.527 | 0.483 |
| 256x256 | opaque | mapped | 9.157 | 9.194 | 9.212 | 16.898 | 16.897 | 16.830 |
| 256x256 | opaque | heap | 3.368 | 3.381 | 3.322 | 3.309 | 3.338 | 8.063 |
| 256x256 | premul100 | mapped | 9.638 | 9.664 | 9.686 | 9.658 | 9.647 | 9.587 |
| 256x256 | premul100 | heap | 3.509 | 3.479 | 4.001 | 3.542 | 7.422 | 3.557 |
| 256x256 | premul25 | mapped | 8.248 | 8.253 | 8.212 | 16.133 | 8.133 | 11.495 |
| 256x256 | premul25 | heap | 2.313 | 2.378 | 2.311 | 2.281 | 2.296 | 2.301 |
| 1920x120 | opaque | mapped | 31.471 | 31.479 | 39.247 | 31.563 | 40.576 | 57.613 |
| 1920x120 | opaque | heap | 11.253 | 11.268 | 11.230 | 11.252 | 11.483 | 11.503 |
| 1920x120 | premul100 | mapped | 33.363 | 45.007 | 59.267 | 37.147 | 33.304 | 34.423 |
| 1920x120 | premul100 | heap | 11.772 | 16.832 | 11.781 | 11.742 | 11.790 | 11.720 |
| 1920x120 | premul25 | mapped | 28.233 | 28.192 | 28.191 | 28.264 | 29.872 | 28.249 |
| 1920x120 | premul25 | heap | 7.674 | 7.682 | 7.661 | 7.832 | 7.668 | 8.070 |
| 960x540 | opaque | mapped | 80.394 | 80.390 | 71.414 | 80.101 | 80.198 | 71.389 |
| 960x540 | opaque | heap | 26.240 | 26.225 | 26.159 | 35.534 | 26.150 | 26.218 |
| 960x540 | premul100 | mapped | 84.389 | 84.373 | 84.529 | 79.228 | 84.041 | 75.774 |
| 960x540 | premul100 | heap | 27.134 | 27.170 | 27.154 | 27.153 | 27.080 | 30.758 |
| 960x540 | premul25 | mapped | 63.816 | 64.017 | 63.785 | 72.722 | 63.660 | 64.005 |
| 960x540 | premul25 | heap | 17.650 | 17.650 | 17.633 | 17.602 | 17.668 | 17.500 |

## Conditions around each set

Governor, clock and temperature before and after every set, the sampled clock of the benched core during it
(`scaling_cur_freq` about every 0.5 s) and the 7 SoC thermal zones. All observed 2026-12-30.

| set (core-gap us-round) | governor before / after, policy0, 4, 6 | clock before, policy0/4/6 MHz | clock during, benched core MHz (samples) | clock after, policy0/4/6 MHz | temperature before / during / after °C | display client (display-manager; DRM node holders before / during / after) |
|---|---|---|---|---|---|---|
| a76-g0-r1 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (42), 408 (1) | 600/2400/408 | 49.9-50.8 / 49.9-52.7 / 51.8-52.7 | inactive; none / bench only / none |
| a76-g0-r2 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (42), 408 (1) | 600/2400/408 | 51.8-52.7 / 51.8-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g0-r3 | `ondemand` / `ondemand` | 1800/408/600 | 2400 (40), 408 (1) | 600/2400/408 | 51.8-52.7 / 51.8-55.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g0-r4 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (42), 408 (1) | 600/2400/600 | 51.8-52.7 / 51.8-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g0-r5 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (40), 408 (1) | 600/2400/600 | 51.8-52.7 / 51.8-55.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g1000-r1 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (49), 408 (1) | 600/2400/408 | 50.8-51.8 / 50.8-53.6 / 52.7-52.7 | inactive; none / bench only / none |
| a76-g1000-r2 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (47), 408 (1) | 600/2400/816 | 51.8-52.7 / 51.8-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g1000-r3 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (46), 408 (1) | 600/2400/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g1000-r4 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (47), 408 (1) | 600/2400/408 | 52.7-53.6 / 52.7-55.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g1000-r5 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (46), 408 (1) | 600/2400/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g4000-r1 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (59), 600 (1), 408 (2) | 1800/2400/408 | 51.8-51.8 / 50.8-53.6 / 52.7-53.6 | inactive; none / bench only / none |
| a76-g4000-r2 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (59), 600 (2), 408 (2) | 600/2400/408 | 51.8-53.6 / 51.8-54.5 / 52.7-53.6 | inactive; none / bench only / none |
| a76-g4000-r3 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (60), 600 (1), 408 (2) | 600/2400/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g4000-r4 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (58), 408 (2) | 600/2400/408 | 52.7-53.6 / 52.7-55.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g4000-r5 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (55), 816 (3), 600 (3), 408 (1) | 600/2400/408 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g8000-r1 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (75), 816 (1), 600 (3), 408 (4) | 408/2400/600 | 51.8-52.7 / 50.8-53.6 / 52.7-53.6 | inactive; none / bench only / none |
| a76-g8000-r2 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (74), 816 (2), 600 (4), 408 (3) | 600/2400/408 | 52.7-53.6 / 51.8-53.6 / 53.6-53.6 | inactive; none / bench only / none |
| a76-g8000-r3 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (74), 816 (2), 600 (3), 408 (3) | 600/2400/600 | 52.7-53.6 / 52.7-54.5 / 52.7-53.6 | inactive; none / bench only / none |
| a76-g8000-r4 | `ondemand` / `ondemand` | 1800/408/816 | 2400 (76), 816 (1), 600 (2), 408 (3) | 408/2400/600 | 52.7-54.5 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a76-g8000-r5 | `ondemand` / `ondemand` | 1800/408/600 | 2400 (77), 816 (1), 600 (2), 408 (2) | 600/2400/408 | 52.7-53.6 / 52.7-54.5 / 53.6-53.6 | inactive; none / bench only / none |
| a76-g12000-r1 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (91), 816 (2), 600 (2), 408 (6) | 408/2400/600 | 51.8-52.7 / 50.8-53.6 / 52.7-52.7 | inactive; none / bench only / none |
| a76-g12000-r2 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (91), 816 (2), 600 (4), 408 (5) | 600/2400/408 | 52.7-53.6 / 51.8-53.6 / 52.7-53.6 | inactive; none / bench only / none |
| a76-g12000-r3 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (91), 816 (3), 600 (3), 408 (3) | 600/2400/408 | 52.7-53.6 / 51.8-53.6 / 52.7-53.6 | inactive; none / bench only / none |
| a76-g12000-r4 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (92), 816 (1), 600 (3), 408 (6) | 408/2400/408 | 52.7-53.6 / 51.8-53.6 / 52.7-53.6 | inactive; none / bench only / none |
| a76-g12000-r5 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (90), 816 (3), 600 (2), 408 (6) | 408/2400/600 | 52.7-53.6 / 51.8-54.5 / 52.7-53.6 | inactive; none / bench only / none |
| a76-g16667-r1 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (103), 816 (3), 600 (9), 408 (10) | 408/2400/600 | 51.8-52.7 / 50.8-53.6 / 51.8-52.7 | inactive; none / bench only / none |
| a76-g16667-r2 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (100), 816 (5), 600 (8), 408 (12) | 600/2400/408 | 51.8-52.7 / 51.8-53.6 / 51.8-52.7 | inactive; none / bench only / none |
| a76-g16667-r3 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (100), 816 (5), 600 (7), 408 (11) | 600/2400/600 | 52.7-52.7 / 51.8-53.6 / 52.7-53.6 | inactive; none / bench only / none |
| a76-g16667-r4 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (106), 816 (5), 600 (4), 408 (9) | 600/816/600 | 51.8-52.7 / 51.8-53.6 / 52.7-52.7 | inactive; none / bench only / none |
| a76-g16667-r5 | `ondemand` / `ondemand` | 1800/408/408 | 2400 (100), 816 (3), 600 (9), 408 (11) | 408/2400/408 | 52.7-52.7 / 51.8-53.6 / 52.7-53.6 | inactive; none / bench only / none |
| a55-g0-r1 | `ondemand` / `ondemand` | 1800/408/600 | 1800 (94) | 1800/408/408 | 51.8-52.7 / 51.8-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g0-r2 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (95) | 1800/408/600 | 52.7-53.6 / 52.7-55.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g0-r3 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (95) | 1800/408/600 | 52.7-52.7 / 51.8-55.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g0-r4 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (95) | 1800/408/408 | 51.8-52.7 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g0-r5 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (95) | 1800/408/408 | 52.7-52.7 / 51.8-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g1000-r1 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (100) | 1800/408/408 | 51.8-53.6 / 51.8-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g1000-r2 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (100) | 1800/408/600 | 51.8-52.7 / 51.8-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g1000-r3 | `ondemand` / `ondemand` | 1800/408/816 | 1800 (100) | 1800/408/408 | 52.7-53.6 / 52.7-55.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g1000-r4 | `ondemand` / `ondemand` | 1800/408/600 | 1800 (100) | 1800/408/816 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g1000-r5 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (100) | 1800/408/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g4000-r1 | `ondemand` / `ondemand` | 1800/408/600 | 1800 (113), 600 (1) | 1800/408/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g4000-r2 | `ondemand` / `ondemand` | 1800/408/600 | 1800 (113), 600 (1) | 1800/408/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g4000-r3 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (113), 600 (1) | 1800/408/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g4000-r4 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (113), 600 (1) | 1800/408/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g4000-r5 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (113), 600 (1) | 1800/408/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g8000-r1 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (130), 600 (3) | 1800/408/408 | 52.7-53.6 / 51.8-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g8000-r2 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (129), 816 (1), 600 (3) | 1800/408/408 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g8000-r3 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (131), 600 (2) | 1800/408/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g8000-r4 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (130), 600 (3) | 1800/408/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g8000-r5 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (130), 600 (3) | 1800/408/600 | 52.7-53.6 / 52.7-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g12000-r1 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (147), 600 (4), 408 (1) | 1800/408/816 | 52.7-53.6 / 51.8-54.5 / 52.7-53.6 | inactive; none / bench only / none |
| a55-g12000-r2 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (147), 600 (4), 408 (1) | 1800/408/600 | 52.7-53.6 / 51.8-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g12000-r3 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (147), 600 (3), 408 (2) | 1800/408/600 | 52.7-53.6 / 51.8-54.5 / 52.7-53.6 | inactive; none / bench only / none |
| a55-g12000-r4 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (146), 600 (5) | 1800/408/408 | 52.7-53.6 / 51.8-54.5 / 52.7-54.5 | inactive; none / bench only / none |
| a55-g12000-r5 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (146), 600 (4), 408 (1) | 1800/408/408 | 52.7-53.6 / 51.8-54.5 / 53.6-54.5 | inactive; none / bench only / none |
| a55-g16667-r1 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (164), 600 (7), 408 (2) | 1800/408/408 | 52.7-53.6 / 51.8-53.6 / 52.7-53.6 | inactive; none / bench only / none |
| a55-g16667-r2 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (164), 600 (6), 408 (4) | 1800/408/408 | 52.7-53.6 / 51.8-54.5 / 52.7-53.6 | inactive; none / bench only / none |
| a55-g16667-r3 | `ondemand` / `ondemand` | 1800/408/600 | 1800 (166), 600 (5), 408 (3) | 1800/408/408 | 52.7-53.6 / 51.8-54.5 / 52.7-53.6 | inactive; none / bench only / none |
| a55-g16667-r4 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (165), 600 (7), 408 (2) | 1800/408/408 | 51.8-53.6 / 51.8-54.5 / 52.7-53.6 | inactive; none / bench only / none |
| a55-g16667-r5 | `ondemand` / `ondemand` | 1800/408/408 | 1800 (166), 816 (1), 600 (5), 408 (2) | 1800/408/408 | 52.7-53.6 / 51.8-53.6 / 52.7-53.6 | inactive; none / bench only / none |

## cpuidle and clock by gap

Sum over the 5 sets of each gap of the change in the benched core's `state1` (`cpu-sleep`) `usage` and `time`, and the
sampled clock. A gap sleeps 12000 times per core and gap (24 timed loops x 100 iterations x 5 runs). Observed 2026-12-30.

| core | sleep asked us | cpu-sleep entries | time in cpu-sleep s | samples below the top clock |
| --- | --- | --- | --- | --- |
| A76 | 0 | 487 | 10.0 | 5 of 211 |
| A76 | 1000 | 1338 | 9.5 | 5 of 240 |
| A76 | 4000 | 18430 | 53.1 | 19 of 310 |
| A76 | 8000 | 16228 | 105.1 | 36 of 412 |
| A76 | 12000 | 17510 | 153.1 | 51 of 506 |
| A76 | 16667 | 19557 | 207.2 | 111 of 620 |
| A55 | 0 | 1583 | 8.2 | 0 of 474 |
| A55 | 1000 | 1263 | 5.5 | 0 of 500 |
| A55 | 4000 | 20707 | 51.9 | 5 of 570 |
| A55 | 8000 | 23977 | 103.4 | 15 of 665 |
| A55 | 12000 | 30611 | 152.2 | 25 of 758 |
| A55 | 16667 | 36555 | 201.0 | 44 of 869 |

With 1000 us there are far fewer `cpu-sleep` entries than sleeps, so most of those sleeps did not reach that state
(inferred). The A76 256x256 slowdown at 1000 us therefore does not need it. These counters are per set, not per
iteration.

## Raw files

In [`precompose-bench-gap-sweep-nanopc-t6-2026-12-30/`](precompose-bench-gap-sweep-nanopc-t6-2026-12-30/): logs `bench-<core>-g<gap>-run<N>.log` (run N is round N), their summaries, runs and fit outputs,
and `raw/` (per set, labelled `<core>-g<gap>-r<round>`: runner metadata, `.DONE`, stderr, snapshots, samples, client,
governor and cpuidle listings; the driver script and its progress list).

## Not measured

A presented frame, commit to latch, producer time, the mapping attribute, gaps between 0 and 1000 us, the `performance`
governor at these gaps, the other A76 and A55 cores, actual core and memory clocks, the core's state before each single
iteration, and hardware performance counters.

A CPU blend is not hardware composition. These figures are non-milestone and the page never counts toward M1, M2 or M3.
