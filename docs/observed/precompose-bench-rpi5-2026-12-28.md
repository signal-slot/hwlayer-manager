# precompose-bench on the Raspberry Pi 5, A76 cores 0, 1 and 3, observed 2026-12-28

`drm-harness precompose-bench --soc raspberrypi,5-model-b` on the Raspberry Pi 5 Model B, default paths, five runs
back to back on each of the three A76 cores the [2026-12-26 page](precompose-bench-rpi5-2026-12-26.md) did not
measure (that page pinned core 2 only). Plan #501, item `bench-rpi5-cores`. Tags: **observed 2026-12-28**,
**inferred**, **not measured**. Board identifiers (host name, addresses, serials, UART path, machine and boot ids) are
not written here.

**A CPU blend is not hardware composition and never counts toward M1, M2 or M3.** These are timings of a CPU loop, not
a display result; no KVM or picture was used.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Commit and harness | `2361f6da31f9` (tip of `main` when the item started, no change to `tools/drm-harness`); `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; 2567672 bytes, sha256 `444b1d869418557a5d84affed62a3ff8cfc1c34d7898fe9a2dd4cb251da6126a`, equal on host and on the board | observed 2026-12-28 |
| Board / kernel | Raspberry Pi 5 Model B, kernel `6.18.50+rpt-rpi-2712`; compatible `raspberrypi,5-model-b brcm,bcm2712`; 4 Cortex-A76 cores in one cpufreq policy (policy0, cpus 0-3); not rebooted | observed 2026-12-28 |
| Card and output | `/dev/dri/card1` is the vc4 card (`vc4-drm` driver; `card0` is v3d); log header `output=1920x1080 format=XR24`; no `--output`, no mode forced | observed 2026-12-28 |
| Command | `taskset -c <cpu> ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,5-model-b > run-N.log`, `<cpu>` = 0, 1, 3, defaults only (sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; six path lines; 100 iterations), 5 runs back to back per core | observed 2026-12-28 |
| Runs | cpu0 17:13:17 to 17:36:04 UTC, cpu1 17:36:04 to 17:58:50, cpu3 17:58:50 to 18:21:37 (about 4 min 33 s per run); every exit code 0, every stderr empty, 72 `BENCH` lines per log ([`raw/`](precompose-bench-rpi5-2026-12-28/raw/)) | observed 2026-12-28 |
| Display client | none running: `pgrep` for weston, labwc, wayfire, Xorg, sway, cage found nothing before and after the sessions; only the harness itself ran; nothing stopped | observed 2026-12-28 |
| cpufreq governor | before `ondemand` (policy0, available `conservative ondemand userspace powersave performance schedutil`); pinned `performance` for each core's session; after `ondemand` (after each core and after the last, read again once the board directory was removed) | observed 2026-12-28 |
| Governor PIN / RESTORE | `PIN performance` then `RESTORE ondemand ok` for each of the three cores ([`pin.txt`, `restore.txt`, `state.txt` under `raw/raw0`, `raw/raw1`, `raw/raw3`](precompose-bench-rpi5-2026-12-28/raw/)) | observed 2026-12-28 |
| Clock | `scaling_cur_freq` (kHz, limits 1500000-2400000): cpu0 before 1700000, pinned 2400000, after 2400000; cpu1 before/pinned/after 2400000; cpu3 before/pinned/after 2400000 (the earlier session's `ondemand` had not yet decayed). During the runs every sample (every 0.5 s: 2726 for cpu0, 2724 for cpu1, 2724 for cpu3) read 2400000 kHz | observed 2026-12-28 |
| SoC temperature | `cpu-thermal`: cpu0 47.95 °C before, 46.30 after, range 44.65-50.70; cpu1 47.40 before, 46.85 after, range 44.65-50.70; cpu3 47.40 before, 47.40 after, range 44.10-50.70 | observed 2026-12-28 |
| Dumb-buffer mapping attribute | **mapping attribute: not measured** (no stock interface shows it) | not measured |
| Restored | governor `ondemand` as found (RESTORE ok x3); the `mktemp -d` directory on the board (binary, script, logs) removed; no package, module, reboot, boot, DRM or udev setting touched | observed 2026-12-28 |

## Results per core, 1920x1080 opaque

Per core, median of the five per-run medians (100 blends each), run-to-run min-max and spread, from
`precompose-bench-runs.py` (`python3 -I scripts/precompose-bench-runs.py run-1.log … run-5.log`, exit 0). Full
tables: `cpuN/runs-table.txt`; per-run summaries: `cpuN/run-K-summary.txt` in
[`the directory`](precompose-bench-rpi5-2026-12-28/). The ratio columns of that tool read `n/a` (each path has its own
case name). All figures observed 2026-12-28 (ms; covered px 2073600).

### cpu 0

`Verdict: OK, 5 runs, 72 cases`

Table 0: blend time at 1920x1080 opaque on core 0, observed 2026-12-28 (median of five per-run medians, 100 blends each, 2400000 kHz under `performance`).

| path | median ms | min-max ms | spread % | ns/covered px |
| --- | --- | --- | --- | --- |
| blend | 440.795 | 440.759-440.863 | 0.02 | 212.57 |
| blend+sync | 440.820 | 440.768-440.845 | 0.02 | 212.59 |
| heap | 17.330 | 17.301-17.342 | 0.24 | 8.36 |
| shadow-blend | 131.394 | 131.329-131.406 | 0.06 | 63.36 |
| shadow-copy | 1.406 | 1.398-1.412 | 0.96 | 0.68 |
| shadow | 132.800 | 132.737-132.832 | 0.07 | 64.04 |

### cpu 1

`Verdict: OK, 5 runs, 72 cases`

Table 1: blend time at 1920x1080 opaque on core 1, observed 2026-12-28 (median of five per-run medians, 100 blends each, 2400000 kHz under `performance`).

| path | median ms | min-max ms | spread % | ns/covered px |
| --- | --- | --- | --- | --- |
| blend | 440.642 | 440.628-440.656 | 0.01 | 212.50 |
| blend+sync | 440.632 | 440.608-440.650 | 0.01 | 212.50 |
| heap | 17.318 | 17.305-17.356 | 0.29 | 8.35 |
| shadow-blend | 131.344 | 131.320-131.360 | 0.03 | 63.34 |
| shadow-copy | 1.392 | 1.390-1.397 | 0.50 | 0.67 |
| shadow | 132.734 | 132.714-132.761 | 0.04 | 64.01 |

### cpu 3

`Verdict: OK, 5 runs, 72 cases`

Table 3: blend time at 1920x1080 opaque on core 3, observed 2026-12-28 (median of five per-run medians, 100 blends each, 2400000 kHz under `performance`).

| path | median ms | min-max ms | spread % | ns/covered px |
| --- | --- | --- | --- | --- |
| blend | 440.662 | 440.644-440.666 | 0.01 | 212.51 |
| blend+sync | 440.663 | 440.649-440.674 | 0.01 | 212.51 |
| heap | 17.321 | 17.291-17.547 | 1.47 | 8.35 |
| shadow-blend | 131.431 | 131.305-131.485 | 0.14 | 63.38 |
| shadow-copy | 1.374 | 1.370-1.378 | 0.56 | 0.66 |
| shadow | 132.787 | 132.678-132.845 | 0.13 | 64.04 |

## Comparison of the four cores, 1920x1080 opaque

Medians in ms. cpu 2 is cited from the [2026-12-26 page](precompose-bench-rpi5-2026-12-26.md) (observed 2026-12-26, the
same harness path, a different day); the other three are observed 2026-12-28. The ratio column is computed from the
medians (inferred).

| core | blend+sync | heap | shadow | shadow : blend+sync (inferred) | tag |
| --- | --- | --- | --- | --- | --- |
| cpu 0 | 440.820 | 17.330 | 132.800 | 0.301 | observed 2026-12-28 |
| cpu 1 | 440.632 | 17.318 | 132.734 | 0.301 | observed 2026-12-28 |
| cpu 2 | 440.715 | 17.297 | 132.633 | 0.301 | observed 2026-12-26 |
| cpu 3 | 440.663 | 17.321 | 132.787 | 0.301 | observed 2026-12-28 |

## What this shows

- **The four A76 cores agree (observed, inferred reading).** blend+sync spans 440.63-440.82 ms (0.04 %) and shadow
  132.63-132.80 ms (0.13 %) across the four cores; the largest difference is smaller than the run-to-run spread of
  the cheaper rows. So the 2026-12-26 core-2 figures hold for the whole cluster; cpu 0, which also takes the board's
  interrupts, shows no measurable penalty.
- **Conditions:** 2.4 GHz in every sample under `performance`, 44.1-50.7 °C.
- **Not measured:** the mapping attribute; `ondemand` against `performance`; a separate-buffer form; a display result.

## Not done

Nothing outside the contract: `precomposition-design.md` and the other pages are untouched; the bench used default
paths only.
