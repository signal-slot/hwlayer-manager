# precompose-bench on the NanoPC-T6 (RK3588): largest overlay whose one-frame blend fits 16.667 ms, Cortex-A76 and Cortex-A55, `performance` and `ondemand`, observed 2026-12-30

`drm-harness precompose-bench` on the NanoPC-T6 (resource `nanopc-t6`), Cortex-A76 cpu4 and Cortex-A55 cpu0. It adds the
sizes between those of [`precompose-bench-nanopc-t6-2026-12-30.md`](precompose-bench-nanopc-t6-2026-12-30.md) (not
modified), in-place `blend+sync` at each of them, and one-frame figures with the governor as found. Plan #504, item
`bounds-t6`.

Tags: **observed 2026-12-30** (seen in this session; board `date -u`), **inferred** (ratios, fits, differences),
**not measured**. Board identifiers are not written here.

**CPU time only.** Nothing was displayed, and commit and latch are not included. A CPU blend is not hardware composition.
This is non-milestone timing evidence and never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `82646a38`, harness and scripts unchanged. Later commits add other opt-in harness paths; they were not built or run here | observed 2026-12-30 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; sha256 `988ea7f69dd184c748354a51864033c47a9838c6a91099544352bfb6b21ddd88` of the file on the board. A rebuild of `82646a38` gave the same sha256. The two scripts on the board have the sha256 of the repository copies | observed 2026-12-30 |
| Interruption | the session that started the sets was interrupted. The sets ran detached to completion; a second session collected the files, rebuilt the binary and removed the directory | observed 2026-12-30 |
| Transfer | one temporary directory on the board's disk, removed at the end | observed 2026-12-30 |
| Board / kernel | NanoPC-T6, `6.18.55-current-rockchip64` | observed 2026-12-30 |
| DRM device and mode | `/dev/dri/card0`; HDMI-A-1 connected and enabled, mode 1920x1080, pixel clock 148500 kHz, total 2200x1125 (DRM debugfs `state`, read after the sets) | observed 2026-12-30 |
| Refresh rate and frame period | 148500000 / (2200 x 1125) = 60.000 Hz, frame period 16.667 ms | inferred |
| Method | [`raw/run-sets.sh`](precompose-bench-fit-bounds-nanopc-t6-2026-12-30/raw/run-sets.sh): four sets one after the other, each `precompose-bench-board-run.sh` started detached and waited for by its `.DONE` file; 5 runs per set, default 100 iterations, all kinds, interval 0.5 s | observed 2026-12-30 |
| Set A | `--pin-governor --paths blend+sync,shadow-frame,shadow-frame-heapsrc`. A76 sizes 640x360, 800x450, 960x540, 1280x720, 1600x900; A55 sizes 384x216, 512x288, 640x360, 800x450, 960x540 | observed 2026-12-30 |
| Set B | the same sizes, no `--pin-governor`, `--paths shadow-frame,shadow-frame-heapsrc` | observed 2026-12-30 |
| Run times (UTC) | A76 A 07:52:18 to 08:18:52; A76 B 08:18:59 to 08:26:58; A55 A 08:27:00 to 08:39:40; A55 B 08:39:50 to 08:46:22. 20 runs, all exit 0, stderr empty | observed 2026-12-30 |
| Display client | none: `display-manager` inactive; `fuser` listed no holder of `card0`, `card1` or `renderD128` before and after each set, and only the bench itself about 60 s into each set | observed 2026-12-30 |
| Other load | 1-minute load average 0.25 before the first set, 0.89 to 1.63 during and between sets (the bench is one thread; runner and sampler start on cpu6) | observed 2026-12-30 |
| Mapping attribute | not measured | not measured |
| Left as found | governors `ondemand` on all three policies, read back after the directory was removed; no bench process left; no package, module, reboot, DRM, boot or udev change | observed 2026-12-30 |

### Governor, clock and temperature per set

Governors are those of policy0 (cpu0-3), policy4 (cpu4-5) and policy6 (cpu6-7). "Clock during" is the benched core's
`scaling_cur_freq` about every 0.5 s. Temperatures are the 7 SoC thermal zones. All values observed 2026-12-30.

| set | governor before / after | clock before, policy0/4/6 kHz | clock during kHz | clock after, policy0/4/6 kHz | temperature before / during / after °C |
| --- | --- | --- | --- | --- | --- |
| A76 A | `ondemand` x3 / `ondemand` x3 | 1800000/408000/408000 | 3086 samples, all 2400000 | 408000/600000/408000 | 49.0-49.9 / 49.0-56.4 / 54.5-55.5 |
| A76 B | `ondemand` x3 / `ondemand` x3 | 1800000/408000/408000 | 928 samples: 927 at 2400000, 1 at 408000 | 408000/2400000/600000 | 53.6-54.5 / 53.6-57.3 / 54.5-55.5 |
| A55 A | `ondemand` x3 / `ondemand` x3 | 1800000/2400000/408000 | 1475 samples, all 1800000 | 408000/408000/600000 | 54.5-55.5 / 53.6-56.4 / 53.6-54.5 |
| A55 B | `ondemand` x3 / `ondemand` x3 | 1800000/408000/600000 | 761 samples, all 1800000 | 1800000/408000/408000 | 52.7-53.6 / 52.7-55.5 / 53.6-54.5 |

PIN and RESTORE lines (set B wrote nothing):

```
A76 set A (policy4):  PIN performance
                      RESTORE ondemand ok
A55 set A (policy0):  PIN performance
                      RESTORE ondemand ok
```

### Verdict lines

`python3 -I scripts/precompose-bench-runs.py` (`bench-SET-runs.txt`):

```
a76-perf:     Verdict: OK, 5 runs, 135 cases
a76-asfound:  Verdict: OK, 5 runs, 120 cases
a55-perf:     Verdict: OK, 5 runs, 135 cases
a55-asfound:  Verdict: OK, 5 runs, 120 cases
```

`precompose-bench-summary.py` on each of the 20 logs (`-summary.txt`): `Verdict: OK, N cases parsed from a well-formed v1
log; timings only, not a display result.` with N = 135 (set A) or 120 (set B). `precompose-frame-fit.py --refresh-hz 60`
exited 0 for all four sets (`bench-SET-frame-fit.txt`).

Raw files are in [`precompose-bench-fit-bounds-nanopc-t6-2026-12-30/`](precompose-bench-fit-bounds-nanopc-t6-2026-12-30/): the 20 logs, their summaries, the runs and fit outputs, and `raw/` (runner metadata,
`.DONE` files, snapshots, PIN, RESTORE and state files, samples, client listings, governor readbacks, driver script).

## Largest tested size that fits, smallest that does not

Frame period 16.667 ms. "median" uses the median of the 5 per-run medians of the total; "ns_max" the largest single
iteration of all 5 runs. Each cell is `largest fitting / smallest not fitting`. Sets A and B give the same cells, so one
table covers both; `*` marks a case that decides nothing (below). Values observed 2026-12-30, fits inferred.

| core | kind | source | by median | by ns_max |
| --- | --- | --- | --- | --- |
| A76 | opaque | mapped | none / 640x360* | none / 640x360 |
| A76 | opaque | heap | 1280x720 / 1600x900 | 1280x720 / 1600x900 |
| A76 | premul100 | mapped | none / 640x360 (* in set A) | none / 640x360 |
| A76 | premul100 | heap | 1280x720 / 1600x900 | 960x540 / 1280x720 |
| A76 | premul25 | mapped | 800x450 / 960x540 (800x450 * in set B) | 640x360 / 800x450 |
| A76 | premul25 | heap | 1600x900 / none tested | 1600x900 / none tested |
| A55 | opaque | mapped | 384x216 / 512x288 | 384x216 / 512x288 |
| A55 | opaque | heap | 640x360 / 800x450 | 640x360 / 800x450 |
| A55 | premul100 | mapped | 384x216 / 512x288 | 384x216 / 512x288 |
| A55 | premul100 | heap | 640x360 / 800x450 | 640x360 / 800x450 |
| A55 | premul25 | mapped | 384x216 / 512x288 | 384x216 / 512x288 |
| A55 | premul25 | heap | 800x450 / 960x540 | 800x450 / 960x540 |

- The closest calls by `ns_max` (inferred): A76 heap premul100 1280x720 reaches 16.806 ms in set A, 0.14 ms over, while its
  median 14.370 ms fits. A76 heap premul25 1600x900 reaches 16.481 ms in set A, 0.19 ms under.
- The bounds are tested sizes, not a threshold: the true limit lies somewhere between the two sizes of a cell.

### Cases that decide nothing

Rule (inferred): a case decides nothing when the range of its 5 per-run medians (max minus min) is larger than the
distance of their median from 16.667 ms. All are on the A76; no A55 case meets the rule. Values observed 2026-12-30.

| set | path, case | median ms | per-run medians ms | distance to period ms |
| --- | --- | --- | --- | --- |
| A | shadow-frame opaque 640x360 | 18.909 | 18.685 to 21.850 (all over) | 2.242 |
| A | shadow-frame premul100 640x360 | 19.784 | 19.627 to 23.881 (all over) | 3.117 |
| A | blend+sync premul25 640x360 | 17.317 | 17.275 to 20.047 (all over) | 0.650 |
| B | shadow-frame opaque 640x360 | 18.868 | 13.715 to 18.943 (both sides) | 2.201 |
| B | shadow-frame premul25 800x450 | 14.020 | 9.282 to 14.090 (all under) | 2.647 |

## Findings

- **One-frame total against in-place blend+sync** (Tables 2 and 5, inferred). With the mapped source the total is 0.30 to
  0.51 of blend+sync on the A76 and 0.64 to 0.99 on the A55 (about 0.99 for premul25, about 0.65 for the others). With the
  heap source it is 0.05 to 0.12 on the A76 and 0.23 to 0.27 on the A55.
- **blend+sync fit** (inferred): only A55 premul25 384x216 fits by median and ns_max (10.146 and 10.420 ms). No tested A76
  size fits; A76 premul25 640x360, 0.65 ms over, decides nothing.
- **Set B against set A** (Tables 3 and 6, inferred): A55 totals differ by -0.3 to +0.9 %. A76 totals differ by -4.1 to
  +2.0 %; the largest (opaque 1600x900 mapped, -4.1 %) is within that case's run-to-run spread of 6.55 % in set B. No
  fit by median or ns_max changes. `ondemand` reached the maximum clock at all but one sample (the first of A76 set B), so
  these runs show no cost of leaving the governor as found. They are back-to-back iterations; a single frame after an idle
  period was not measured.

## Cortex-A76 (cpu4)

Table 1: one-frame path (refresh, blend, copy), set A (`performance`), 5 runs, medians in ms, frame period 16.667 ms, observed 2026-12-30T07:52:18Z to 2026-12-30T08:13:32Z; fits inferred.

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 640x360 | 640x360 | opaque | mapped | 0.989 | 17.677 | 0.247 | 18.909 | 16.74 | 23.191 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 0.984 | 2.136 | 0.228 | 3.352 | 14.30 | 3.960 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 0.986 | 18.563 | 0.238 | 19.784 | 21.50 | 26.797 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 0.981 | 2.312 | 0.227 | 3.523 | 14.93 | 4.309 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 0.989 | 7.682 | 0.244 | 8.901 | 1.59 | 11.126 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 0.986 | 0.787 | 0.231 | 2.013 | 23.67 | 2.646 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 1.537 | 27.528 | 0.405 | 29.464 | 14.88 | 36.408 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 1.547 | 3.340 | 0.372 | 5.268 | 2.39 | 6.284 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 1.559 | 29.043 | 0.427 | 31.044 | 0.47 | 38.047 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 1.541 | 3.629 | 0.421 | 5.587 | 14.21 | 6.696 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 1.520 | 12.035 | 0.395 | 13.937 | 0.57 | 17.695 | 16.667 | yes | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 1.571 | 1.236 | 0.380 | 3.194 | 1.65 | 4.235 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 2.320 | 39.746 | 0.640 | 42.697 | 7.09 | 54.486 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 2.222 | 4.831 | 0.590 | 7.650 | 3.80 | 8.844 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 2.211 | 42.349 | 0.640 | 45.215 | 0.27 | 56.287 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 2.212 | 5.279 | 0.604 | 8.098 | 13.44 | 9.425 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 2.276 | 17.305 | 0.587 | 20.127 | 0.42 | 25.267 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 2.239 | 1.785 | 0.535 | 4.559 | 1.44 | 5.895 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | opaque | mapped | 4.076 | 70.664 | 1.059 | 75.889 | 3.00 | 92.723 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | opaque | heap | 4.008 | 8.560 | 0.967 | 13.550 | 11.12 | 15.861 | 16.667 | yes | yes | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | mapped | 4.073 | 75.545 | 1.054 | 81.797 | 3.83 | 97.863 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul100 | heap | 4.012 | 9.385 | 0.973 | 14.370 | 0.45 | 16.806 | 16.667 | yes | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | mapped | 4.079 | 30.781 | 1.025 | 35.888 | 0.32 | 45.097 | 16.667 | no | no | n/a | n/a |
| 1280x720 | 1280x720 | premul25 | heap | 4.091 | 3.178 | 0.951 | 8.229 | 10.92 | 10.820 | 16.667 | yes | yes | n/a | n/a |
| 1600x900 | 1600x900 | opaque | mapped | 6.521 | 116.265 | 1.565 | 126.576 | 2.56 | 146.317 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | opaque | heap | 6.516 | 13.320 | 1.525 | 21.407 | 0.93 | 24.625 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul100 | mapped | 6.428 | 118.334 | 1.567 | 128.387 | 6.62 | 154.358 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul100 | heap | 6.454 | 14.624 | 1.517 | 22.623 | 0.97 | 26.471 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul25 | mapped | 6.459 | 48.257 | 1.542 | 56.246 | 3.71 | 70.416 | 16.667 | no | no | n/a | n/a |
| 1600x900 | 1600x900 | premul25 | heap | 6.484 | 4.939 | 1.506 | 12.948 | 23.95 | 16.481 | 16.667 | yes | yes | n/a | n/a |

Table 2: in-place blend+sync against the one-frame total (shadow-frame = mapped source, shadow-frame-heapsrc = heap source), set A, medians in ms, observed 2026-12-30T07:52:18Z to 2026-12-30T08:13:32Z; ratios inferred. blend+sync reads the mapped overlay, so the heap ratio also includes the change of source.

| size | kind | blend+sync ms | blend+sync spread % | blend+sync ns_max ms | shadow-frame ms | ratio to blend+sync | shadow-frame-heapsrc ms | ratio to blend+sync |
|---|---|---|---|---|---|---|---|---|
| 640x360 | opaque | 56.274 | 5.19 | 73.680 | 18.909 | 0.34 | 3.352 | 0.06 |
| 640x360 | premul100 | 56.989 | 0.23 | 76.993 | 19.784 | 0.35 | 3.523 | 0.06 |
| 640x360 | premul25 | 17.317 | 16.01 | 22.458 | 8.901 | 0.51 | 2.013 | 0.12 |
| 800x450 | opaque | 91.955 | 7.62 | 116.758 | 29.464 | 0.32 | 5.268 | 0.06 |
| 800x450 | premul100 | 95.904 | 6.04 | 117.963 | 31.044 | 0.32 | 5.587 | 0.06 |
| 800x450 | premul25 | 27.627 | 16.24 | 35.540 | 13.937 | 0.50 | 3.194 | 0.12 |
| 960x540 | opaque | 138.705 | 9.65 | 168.229 | 42.697 | 0.31 | 7.650 | 0.06 |
| 960x540 | premul100 | 140.495 | 8.61 | 169.813 | 45.215 | 0.32 | 8.098 | 0.06 |
| 960x540 | premul25 | 39.768 | 1.65 | 51.142 | 20.127 | 0.51 | 4.559 | 0.11 |
| 1280x720 | opaque | 254.729 | 1.46 | 297.055 | 75.889 | 0.30 | 13.550 | 0.05 |
| 1280x720 | premul100 | 256.376 | 2.08 | 300.160 | 81.797 | 0.32 | 14.370 | 0.06 |
| 1280x720 | premul25 | 72.245 | 2.75 | 90.190 | 35.888 | 0.50 | 8.229 | 0.11 |
| 1600x900 | opaque | 406.035 | 5.39 | 468.692 | 126.576 | 0.31 | 21.407 | 0.05 |
| 1600x900 | premul100 | 410.244 | 0.12 | 470.934 | 128.387 | 0.31 | 22.623 | 0.06 |
| 1600x900 | premul25 | 114.502 | 8.49 | 141.455 | 56.246 | 0.49 | 12.948 | 0.11 |

Table 3: set B (governor as found, `ondemand`) against set A, one-frame total medians in ms, observed 2026-12-30T08:18:59Z to 2026-12-30T08:25:23Z (set A: 2026-12-30T07:52:18Z to 2026-12-30T08:13:32Z); B:A differences inferred.

| size | kind | mapped A | mapped B | mapped B vs A % | mapped B spread % | mapped B ns_max ms | heap A | heap B | heap B vs A % | heap B spread % | heap B ns_max ms |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 640x360 | opaque | 18.909 | 18.868 | -0.2 | 27.71 | 27.684 | 3.352 | 3.380 | +0.8 | 13.89 | 4.044 |
| 640x360 | premul100 | 19.784 | 19.837 | +0.3 | 10.82 | 24.545 | 3.523 | 3.551 | +0.8 | 1.60 | 4.199 |
| 640x360 | premul25 | 8.901 | 8.888 | -0.1 | 14.04 | 11.163 | 2.013 | 2.021 | +0.4 | 23.16 | 2.618 |
| 800x450 | opaque | 29.464 | 29.557 | +0.3 | 0.40 | 36.319 | 5.268 | 5.285 | +0.3 | 3.04 | 6.192 |
| 800x450 | premul100 | 31.044 | 31.005 | -0.1 | 3.93 | 37.973 | 5.587 | 5.576 | -0.2 | 16.72 | 6.560 |
| 800x450 | premul25 | 13.937 | 14.020 | +0.6 | 34.29 | 17.620 | 3.194 | 3.168 | -0.8 | 49.54 | 4.047 |
| 960x540 | opaque | 42.697 | 42.700 | +0.0 | 0.52 | 52.442 | 7.650 | 7.688 | +0.5 | 2.76 | 8.983 |
| 960x540 | premul100 | 45.215 | 45.082 | -0.3 | 0.53 | 56.025 | 8.098 | 8.045 | -0.7 | 0.42 | 9.497 |
| 960x540 | premul25 | 20.127 | 20.123 | -0.0 | 0.69 | 27.926 | 4.559 | 4.636 | +1.7 | 2.03 | 5.997 |
| 1280x720 | opaque | 75.889 | 75.921 | +0.0 | 6.38 | 93.245 | 13.550 | 13.521 | -0.2 | 0.35 | 15.813 |
| 1280x720 | premul100 | 81.797 | 80.468 | -1.6 | 3.03 | 100.672 | 14.370 | 14.662 | +2.0 | 3.48 | 17.284 |
| 1280x720 | premul25 | 35.888 | 35.859 | -0.1 | 0.90 | 44.943 | 8.229 | 8.144 | -1.0 | 31.60 | 10.606 |
| 1600x900 | opaque | 126.576 | 121.393 | -4.1 | 6.55 | 147.226 | 21.407 | 21.204 | -0.9 | 1.16 | 24.907 |
| 1600x900 | premul100 | 128.387 | 128.238 | -0.1 | 4.10 | 152.954 | 22.623 | 22.312 | -1.4 | 0.51 | 25.992 |
| 1600x900 | premul25 | 56.246 | 56.085 | -0.3 | 4.70 | 70.154 | 12.948 | 12.802 | -1.1 | 1.42 | 16.349 |

## Cortex-A55 (cpu0)

Table 4: one-frame path (refresh, blend, copy), set A (`performance`), 5 runs, medians in ms, frame period 16.667 ms, observed 2026-12-30T08:27:00Z to 2026-12-30T08:37:08Z; fits inferred.

| size asked | dst | kind | source | shadow-frame refresh ms | shadow-frame blend ms | shadow-frame copy ms | shadow-frame total ms | total spread % | total ns_max ms | frame period ms | median fits | max fits | separate sum ms | total vs sum % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | 384x216 | opaque | mapped | 1.905 | 9.259 | 0.069 | 11.232 | 0.15 | 11.464 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | opaque | heap | 1.903 | 1.998 | 0.069 | 3.971 | 0.07 | 4.142 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | mapped | 1.904 | 9.910 | 0.070 | 11.890 | 0.13 | 12.051 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul100 | heap | 1.905 | 2.172 | 0.069 | 4.147 | 0.13 | 4.322 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | mapped | 1.905 | 8.106 | 0.069 | 10.086 | 0.16 | 10.309 | 16.667 | yes | yes | n/a | n/a |
| 384x216 | 384x216 | premul25 | heap | 1.907 | 0.746 | 0.067 | 2.726 | 0.10 | 2.877 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | opaque | mapped | 3.369 | 16.425 | 0.115 | 19.915 | 0.21 | 20.312 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | opaque | heap | 3.376 | 3.538 | 0.113 | 7.032 | 0.16 | 7.316 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul100 | mapped | 3.374 | 17.576 | 0.115 | 21.072 | 0.11 | 21.545 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul100 | heap | 3.374 | 3.849 | 0.115 | 7.346 | 0.20 | 7.567 | 16.667 | yes | yes | n/a | n/a |
| 512x288 | 512x288 | premul25 | mapped | 3.369 | 14.398 | 0.115 | 17.893 | 0.09 | 18.260 | 16.667 | no | no | n/a | n/a |
| 512x288 | 512x288 | premul25 | heap | 3.373 | 1.325 | 0.117 | 4.824 | 0.08 | 5.086 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | opaque | mapped | 5.254 | 25.672 | 0.179 | 31.110 | 0.16 | 40.503 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | opaque | heap | 5.256 | 5.532 | 0.188 | 10.986 | 0.23 | 11.451 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul100 | mapped | 5.248 | 27.480 | 0.177 | 32.930 | 0.16 | 33.438 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul100 | heap | 5.237 | 6.031 | 0.202 | 11.485 | 0.24 | 11.893 | 16.667 | yes | yes | n/a | n/a |
| 640x360 | 640x360 | premul25 | mapped | 5.250 | 22.492 | 0.176 | 27.950 | 0.14 | 28.459 | 16.667 | no | no | n/a | n/a |
| 640x360 | 640x360 | premul25 | heap | 5.254 | 2.077 | 0.202 | 7.547 | 0.19 | 7.903 | 16.667 | yes | yes | n/a | n/a |
| 800x450 | 800x450 | opaque | mapped | 8.275 | 40.132 | 0.335 | 48.783 | 0.35 | 49.543 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | opaque | heap | 8.289 | 8.681 | 0.392 | 17.362 | 0.68 | 17.883 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | mapped | 8.288 | 42.945 | 0.327 | 51.614 | 0.15 | 52.315 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul100 | heap | 8.328 | 9.525 | 0.447 | 18.332 | 0.33 | 18.797 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | mapped | 8.281 | 35.165 | 0.326 | 43.810 | 0.14 | 44.410 | 16.667 | no | no | n/a | n/a |
| 800x450 | 800x450 | premul25 | heap | 8.243 | 3.276 | 0.460 | 11.992 | 0.28 | 12.319 | 16.667 | yes | yes | n/a | n/a |
| 960x540 | 960x540 | opaque | mapped | 11.776 | 57.782 | 0.626 | 70.170 | 0.24 | 71.044 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | opaque | heap | 11.664 | 12.643 | 0.722 | 25.034 | 0.16 | 25.554 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | mapped | 11.716 | 61.824 | 0.628 | 74.167 | 0.11 | 74.765 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul100 | heap | 11.587 | 13.803 | 0.742 | 26.151 | 0.14 | 26.927 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | mapped | 11.597 | 50.608 | 0.608 | 62.858 | 0.22 | 72.447 | 16.667 | no | no | n/a | n/a |
| 960x540 | 960x540 | premul25 | heap | 11.503 | 4.728 | 0.747 | 16.996 | 0.22 | 17.419 | 16.667 | no | no | n/a | n/a |

Table 5: in-place blend+sync against the one-frame total (shadow-frame = mapped source, shadow-frame-heapsrc = heap source), set A, medians in ms, observed 2026-12-30T08:27:00Z to 2026-12-30T08:37:08Z; ratios inferred. blend+sync reads the mapped overlay, so the heap ratio also includes the change of source.

| size | kind | blend+sync ms | blend+sync spread % | blend+sync ns_max ms | shadow-frame ms | ratio to blend+sync | shadow-frame-heapsrc ms | ratio to blend+sync |
|---|---|---|---|---|---|---|---|---|
| 384x216 | opaque | 17.398 | 0.94 | 17.736 | 11.232 | 0.65 | 3.971 | 0.23 |
| 384x216 | premul100 | 18.094 | 0.79 | 18.543 | 11.890 | 0.66 | 4.147 | 0.23 |
| 384x216 | premul25 | 10.146 | 0.32 | 10.420 | 10.086 | 0.99 | 2.726 | 0.27 |
| 512x288 | opaque | 30.915 | 0.59 | 31.481 | 19.915 | 0.64 | 7.032 | 0.23 |
| 512x288 | premul100 | 32.090 | 0.70 | 32.842 | 21.072 | 0.66 | 7.346 | 0.23 |
| 512x288 | premul25 | 18.034 | 0.30 | 27.323 | 17.893 | 0.99 | 4.824 | 0.27 |
| 640x360 | opaque | 48.109 | 0.56 | 57.509 | 31.110 | 0.65 | 10.986 | 0.23 |
| 640x360 | premul100 | 50.036 | 0.55 | 50.995 | 32.930 | 0.66 | 11.485 | 0.23 |
| 640x360 | premul25 | 28.124 | 0.31 | 28.421 | 27.950 | 0.99 | 7.547 | 0.27 |
| 800x450 | opaque | 75.498 | 0.27 | 84.828 | 48.783 | 0.65 | 17.362 | 0.23 |
| 800x450 | premul100 | 78.387 | 0.53 | 79.503 | 51.614 | 0.66 | 18.332 | 0.23 |
| 800x450 | premul25 | 44.042 | 0.31 | 53.350 | 43.810 | 0.99 | 11.992 | 0.27 |
| 960x540 | opaque | 108.595 | 0.72 | 118.333 | 70.170 | 0.65 | 25.034 | 0.23 |
| 960x540 | premul100 | 112.754 | 0.58 | 122.384 | 74.167 | 0.66 | 26.151 | 0.23 |
| 960x540 | premul25 | 63.393 | 0.28 | 63.874 | 62.858 | 0.99 | 16.996 | 0.27 |

Table 6: set B (governor as found, `ondemand`) against set A, one-frame total medians in ms, observed 2026-12-30T08:39:50Z to 2026-12-30T08:45:04Z (set A: 2026-12-30T08:27:00Z to 2026-12-30T08:37:08Z); B:A differences inferred.

| size | kind | mapped A | mapped B | mapped B vs A % | mapped B spread % | mapped B ns_max ms | heap A | heap B | heap B vs A % | heap B spread % | heap B ns_max ms |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 384x216 | opaque | 11.232 | 11.234 | +0.0 | 0.12 | 11.414 | 3.971 | 3.973 | +0.0 | 0.10 | 4.231 |
| 384x216 | premul100 | 11.890 | 11.883 | -0.1 | 0.13 | 12.167 | 4.147 | 4.148 | +0.0 | 0.15 | 4.338 |
| 384x216 | premul25 | 10.086 | 10.085 | -0.0 | 0.16 | 10.282 | 2.726 | 2.730 | +0.1 | 0.29 | 2.884 |
| 512x288 | opaque | 19.915 | 19.918 | +0.0 | 0.05 | 20.308 | 7.032 | 7.032 | +0.0 | 0.15 | 7.326 |
| 512x288 | premul100 | 21.072 | 21.087 | +0.1 | 0.11 | 21.487 | 7.346 | 7.345 | -0.0 | 0.09 | 7.637 |
| 512x288 | premul25 | 17.893 | 17.888 | -0.0 | 0.08 | 18.289 | 4.824 | 4.820 | -0.1 | 0.20 | 5.000 |
| 640x360 | opaque | 31.110 | 31.123 | +0.0 | 0.17 | 31.712 | 10.986 | 10.987 | +0.0 | 0.11 | 11.583 |
| 640x360 | premul100 | 32.930 | 32.917 | -0.0 | 0.14 | 33.417 | 11.485 | 11.483 | -0.0 | 0.51 | 12.042 |
| 640x360 | premul25 | 27.950 | 27.948 | -0.0 | 0.11 | 28.390 | 7.547 | 7.538 | -0.1 | 0.42 | 7.774 |
| 800x450 | opaque | 48.783 | 48.722 | -0.1 | 0.21 | 49.659 | 17.362 | 17.343 | -0.1 | 0.76 | 17.867 |
| 800x450 | premul100 | 51.614 | 51.578 | -0.1 | 0.31 | 52.309 | 18.332 | 18.284 | -0.3 | 0.54 | 18.791 |
| 800x450 | premul25 | 43.810 | 43.831 | +0.0 | 0.20 | 44.440 | 11.992 | 12.101 | +0.9 | 0.60 | 13.290 |
| 960x540 | opaque | 70.170 | 70.460 | +0.4 | 0.25 | 71.064 | 25.034 | 25.268 | +0.9 | 0.40 | 25.763 |
| 960x540 | premul100 | 74.167 | 74.397 | +0.3 | 0.27 | 75.099 | 26.151 | 26.293 | +0.5 | 0.16 | 26.702 |
| 960x540 | premul25 | 62.858 | 62.962 | +0.2 | 0.04 | 63.800 | 16.996 | 17.142 | +0.9 | 0.15 | 17.507 |

## Not measured

The mapping attribute of the dumb buffers; display of any of these frames; commit to latch; producer time; the other A76
and A55 cores; sizes between the tested ones and aspect ratios other than 16:9; the separate `shadow-refresh`, blend and copy
paths (so the fit tool's separate-sum columns read n/a); `blend+sync` under `ondemand`; hardware performance counters.

A CPU blend is not hardware composition. These figures are non-milestone and the page never counts toward M1, M2 or M3.
