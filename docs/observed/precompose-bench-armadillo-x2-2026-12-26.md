# precompose-bench on the Armadillo-X2 with the shadow path, 5 runs, observed 2026-12-26

`drm-harness precompose-bench --soc fsl,imx8mp` run five times back to back on the Armadillo-X2 (i.MX8M Plus, 4x
Cortex-A53, LCDIFv3) with all six paths: `blend`, `blend+sync`, `heap`, and the new `shadow-blend`, `shadow-copy` and
`shadow` (blend into a cached heap shadow of the output, then copy the covered rectangle row by row into the mapped dumb
buffer). Plan #495, item `bench-x2`. It extends [`precompose-bench-armadillo-x2-2026-12-25.md`](precompose-bench-armadillo-x2-2026-12-25.md)
(one run, three paths) and does not replace it.

Tags: **observed 2026-12-26**, **read from source**, **inferred**, **not measured**. A CPU blend is not hardware
composition: it never counts toward M1, M2 or M3, and no row here is a display result.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at `main` 41463b2cf25f (with `path=shadow`); sha256 `b858c2ca…aac0de`, equal on host and board ([`binaries.sha256`](precompose-bench-armadillo-x2-2026-12-26/binaries.sha256)) | observed 2026-12-26 |
| Board | kernel `6.12.105-0-at`; devicetree compatible `atmark,yakushima-es1`, `fsl,imx8mp`; 4 CPUs, one cpufreq policy (policy0 covers cpu0-3) | observed 2026-12-26 |
| Command | `./drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mp > runN.log` (defaults: six paths, 100 iterations, output 1920x1080 from HDMI-A-1), N = 1..5 back to back, from a script, each to its own log | observed 2026-12-26 |
| CPU pinning | none: the board has no `taskset` (not in busybox, not installed). The bench ran unpinned on the 4 cores; the clock sampler watched cpu1's policy | observed 2026-12-26 |
| Runs | run1 18:49:36-18:56:29, run2 18:56:29-19:03:22, run3 19:03:22-19:10:16, run4 19:10:16-19:17:09, run5 19:17:09-19:24:03 (UTC, 2026-12-26); all exit 0, stderr empty; 74 lines each (header, 72 `BENCH`, trailer) ([`runs.txt`](precompose-bench-armadillo-x2-2026-12-26/runs.txt)) | observed 2026-12-26 |
| Display client | none on this board; nothing stopped | observed 2026-12-26 |
| cpufreq governor | `ondemand` before; `PIN performance` (read back) for the runs; `RESTORE ondemand ok`, `ondemand` after ([`pin-out.txt`](precompose-bench-armadillo-x2-2026-12-26/pin-out.txt), [`snap-before.txt`](precompose-bench-armadillo-x2-2026-12-26/snap-before.txt), [`snap-after.txt`](precompose-bench-armadillo-x2-2026-12-26/snap-after.txt)) | observed 2026-12-26 |
| Clock | 1600000 kHz before (already at maximum, `ondemand`, scaling 1200000-1600000), 1600000 kHz after; 4075 samples every 0.5 s during the runs, all at 1600000 kHz ([`sample.txt`](precompose-bench-armadillo-x2-2026-12-26/sample.txt)) | observed 2026-12-26 |
| SoC temperature | before 49.0 °C (soc-thermal) and 52.0 °C (cpu-thermal); after 51.0 °C and 53.0 °C; range over the runs 49.0-53.0 °C (soc-thermal) and 52.0-56.0 °C (cpu-thermal) | observed 2026-12-26 |
| Mapping attribute | **not measured** (see "Mapping attribute" below) | not measured |
| Left as found | governor restored and read back (`RESTORE ondemand ok`); sampler killed; the board's temporary directory (binary, script, logs) removed; no install, reboot, module load or setting change | observed 2026-12-26 |

## Results

Raw: `run1.log` to `run5.log` in [`precompose-bench-armadillo-x2-2026-12-26/`](precompose-bench-armadillo-x2-2026-12-26/).
`python3 -I scripts/precompose-bench-summary.py runN.log` for each run: exit 0, `Verdict: OK, 72 cases parsed from a
well-formed v1 log; timings only, not a display result.` for all five (`run1-summary.md` ... `run5-summary.md`).
`python3 -I scripts/precompose-bench-runs.py run1.log ... run5.log`: exit 0, `Verdict: OK, 5 runs, 72 cases`
([`runs-table.md`](precompose-bench-armadillo-x2-2026-12-26/runs-table.md), all 72 rows). In that table the ratio columns
read `n/a` because each path has its own case name; the ratios below are computed from its medians by hand.

Table 1: blend, heap and shadow time per 1920x1080 frame in ms, median of 5 per-run medians / spread %, observed 2026-12-26; ratios inferred.

| overlay kind | blend ms | blend+sync ms | heap ms | shadow-blend ms | shadow-copy ms | shadow ms | shadow : blend+sync | heap : blend+sync |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1920x1080 opaque | 494.193 / 0.01 | 494.209 / 0.01 | 59.705 / 0.17 | 276.012 / 0.27 | 3.493 / 1.25 | 279.526 / 0.27 | 0.566 | 0.121 |
| 1920x1080 premul100 | 513.579 / 0.01 | 513.590 / 0.01 | 66.370 / 0.06 | 294.025 / 0.34 | 3.463 / 1.53 | 297.526 / 0.34 | 0.579 | 0.129 |
| 1920x1080 premul25 | 295.537 / 0.02 | 295.571 / 0.02 | 24.109 / 0.19 | 240.523 / 0.08 | 3.862 / 1.45 | 244.438 / 0.12 | 0.827 | 0.082 |

Table 2: blend, heap and shadow ns per covered pixel (spread % in brackets), opaque overlays, 5 runs, observed 2026-12-26; the copy of small overlays takes 4-600 µs, so its relative spread is large (absolute under 0.2 ms).

| overlay | covered px | blend | blend+sync | heap | shadow-blend | shadow-copy | shadow | shadow : blend+sync (inferred) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | 4096 | 237.74 (0.10) | 238.38 (0.10) | 28.05 (0.11) | 131.38 (0.05) | 0.95 (3.23) | 132.33 (0.05) | 0.555 |
| 256x256 | 65536 | 237.33 (0.04) | 237.38 (0.02) | 28.62 (1.15) | 131.99 (0.33) | 1.69 (29.57) | 133.72 (0.64) | 0.563 |
| 1920x120 | 230400 | 237.10 (0.02) | 237.13 (0.04) | 28.81 (0.88) | 132.35 (0.19) | 2.59 (22.60) | 134.93 (0.30) | 0.569 |
| 1920x1080 | 2073600 | 238.33 (0.01) | 238.33 (0.01) | 28.79 (0.17) | 133.11 (0.27) | 1.68 (1.25) | 134.80 (0.27) | 0.566 |

Premultiplied rows (all sizes) are in `runs-table.md`; for `premul25` the copy moves four times as many pixels as are
`covered` (read from source), so its `shadow-copy` ns/px is not comparable across kinds. Run-to-run spread of every blend, heap and
shadow row is under 1.6 %, except the copy of the small overlays (3-36 %, absolute under 0.2 ms).

### Against the one-run figures of 2026-12-25

Same board, same clock (1600000 kHz both days), 1920x1080 opaque: `blend` 238.33 ns/px now against 237.0, `blend+sync`
238.33 against 237.0, `heap` 28.79 against 28.9; full frame `blend` 494.2 ms against 491.4 ms, `heap` 59.7 ms against
59.9 ms. The mapped blend is +0.6 % (+0.6 to +0.8 % over all sizes and kinds) from the earlier single run, the heap
blend within 1.2 % (0.3 % for 1920x1080 opaque). The earlier day ran under `ondemand` at 1600000 kHz; this one under
pinned `performance` at the same clock, so the pin made no difference visible here. The board was at 49 to 53 °C
(soc-thermal; cpu-thermal 52 to 56 °C) during the runs and not throttled (clock stayed at maximum). — observed
(numbers), inferred (percentages, the pin).

### What this shows

- **Shadow plus copy beats the in-place mapped blend on this board: 0.57 of the time for the opaque and 0.58 for the
  premul100 overlay (1920x1080 opaque: 279.5 ms against 494.2 ms), 0.83 for the translucent top-quarter overlay (244.4
  against 295.6 ms).** The comparison is `path=shadow` against `path=blend+sync` of the same case; the lead is the same at
  64x64 through 1920x1080 (0.555-0.569 opaque). — observed (numbers), inferred (ratios).
- **The copy is cheap: 1.7 ns per covered pixel, 3.5 ms for a full 1920x1080 frame** (1.2 % of the shadow time), so the
  shadow's cost is nearly all in the blend. — observed (times), inferred (share).
- **The shadow blend is still 4.6x slower than the heap blend** (276.0 ms against 59.7 ms; 133 against 29 ns/px).
  The difference is that the shadow path reads the overlay from a mapped buffer and the heap path reads it from heap, so
  about 104 ns per pixel is the cost of reading the overlay through the mapping. The base is read from the cached
  shadow in both. — observed (numbers), inferred (ratio, difference, attribution to the mapping).
- **Neither form fits 60 Hz (16.7 ms) for a full-screen overlay. A 256x256 overlay fits one frame period on the shadow
  path and in place** (opaque: shadow 8.8 ms, over half a frame; in-place mapped 15.6 ms; heap 1.9 ms, no copy
  included); **a 1920x120 one fits only as a heap blend** (heap 6.6 ms; shadow 31.1 ms, in-place mapped 54.6 ms). A real
  design would keep overlay sources in cacheable memory, which is what `path=heap` measures. — observed (timings),
  inferred (fit, design).
- **A CPU blend is not hardware composition**, and nothing here is a display result: it never counts toward M1, M2 or M3.

### Mapping attribute

Mapping attribute: **not measured**. What was tried on the board while the bench held its mapping, by the procedure of
[`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md), read-only:

- `smaps` of the bench process shows two mappings of `/dev/dri/card1`, sized 900 kB and 8100 kB, both `rw-s` with
  `VmFlags: rd wr sh mr mw ms pf io de dd`: a special device VMA (`io`, `pf`). This is a VMA fact, not a memory type. — observed 2026-12-26.
- `/proc/config.gz` has `CONFIG_PROC_PAGE_MONITOR=y`, `CONFIG_DEBUG_KERNEL=y` and `# CONFIG_DEBUG_FS is not set`;
  `CONFIG_PTDUMP_DEBUGFS` is absent, `/sys/kernel/debug` does not exist, so `kernel_page_tables` is not present. — observed 2026-12-26.
- No `dma-coherent` property anywhere in the device tree (searched all of `/sys/firmware/devicetree/base`), including
  the display subsystem and the three lcd-controller nodes. — observed 2026-12-26.
- The source predicts a write-combine / Normal-NC user mapping for a non-coherent device through `dma_mmap_wc`
  ([`dumb-buffer-mapping-cache-source.md`](../dumb-buffer-mapping-cache-source.md)); with no `dma-coherent` property the
  device is non-coherent. That the 104 ns/px overlay read cost is that mapping is consistent with it but the attribute
  itself was not read. — inferred.

## Not measured

The mapping attribute itself; core-pinned runs (no `taskset` on the board); the step from these timings to a real
scanout write; display behaviour; the other rows A1-A6, not rerun.

## Files

[`precompose-bench-armadillo-x2-2026-12-26/`](precompose-bench-armadillo-x2-2026-12-26/): `run1.log` to `run5.log`,
`run1-summary.md` to `run5-summary.md`, `runs-table.md`, `runs.txt`, `sample.txt`, `snap-before.txt`, `snap-after.txt`,
`pin-out.txt`, `binaries.sha256`.
