# precompose-bench on the Armadillo-X2 with the heap control, observed 2026-12-25

`drm-harness precompose-bench --soc fsl,imx8mp` repeated on the Armadillo-X2 (i.MX8M Plus, 4x Cortex-A53, LCDIFv3) with
the new third path `path=heap`: the same rectangles, kinds and coverage map blended in ordinary `Vec<u32>` heap memory.
It tells whether the cost of [`board-regression-armadillo-x2-precompose-2026-12-24.md`](../board-regression-armadillo-x2-precompose-2026-12-24.md)
(237 ns per covered pixel, 491 ms per full frame) is the blend arithmetic or the mapped dumb buffer. Plan #492, item
`bench-x2`. Rows A1-A6 were not rerun.

Tags: **observed 2026-12-25**, **read from source**, **inferred**, **not measured**. A CPU blend is not hardware
composition: it never counts toward M1, M2 or M3, and no row here is a display result.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at `main` 002d157f52a0 (with the heap path); sha256 `7322091b…f0689`, equal on host and board ([`binaries.sha256`](precompose-bench-armadillo-x2-2026-12-25/binaries.sha256)) | observed 2026-12-25 |
| Board | kernel `6.12.105-0-at`; devicetree compatible `atmark,yakushima-es1fsl,imx8mp`; 4 CPUs | observed 2026-12-25 |
| Command | `./drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mp > bench.log` (defaults: three paths, 100 iterations, output 1920x1080 from HDMI-A-1; no `--output` needed) | observed 2026-12-25 |
| Run | `date -u` 04:22:10 before, 04:27:26 after; exit 0, stderr empty; 38 lines (header, 36 `BENCH`, trailer) | observed 2026-12-25 |
| Display client | none on this board; nothing stopped | observed 2026-12-25 |
| cpufreq | `ondemand`; 1600000 kHz before; 622 of 623 samples (every 0.5 s, cpu0) at 1600000 kHz during the run; 1200000 kHz after (idle) ([`env.txt`](precompose-bench-armadillo-x2-2026-12-25/env.txt)) | observed 2026-12-25 |
| Temperature, load | not recorded | not measured |

No install, reboot, module load or setting change; the board's `/tmp` directory of the session was removed.

## Results

Raw: [`bench.log`](precompose-bench-armadillo-x2-2026-12-25/bench.log). Summary script
`python3 -I scripts/precompose-bench-summary.py bench.log`: exit 0, `Verdict: OK, 36 cases parsed from a well-formed v1
log; timings only, not a display result.` ([`bench-summary.md`](precompose-bench-armadillo-x2-2026-12-25/bench-summary.md)).

Table 1: medians of 100, ns per covered pixel = `ns_median / covered`. `heap : blend` is heap time divided by mapped
`blend` time of the same case; `blend / heap` is its inverse. Frame times for the largest overlay are in the last two columns.

| overlay | kind | covered px | blend ns/px | blend+sync ns/px | heap ns/px | blend / heap | heap : blend | blend ms | heap ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 4096 | 235.9 | 236.5 | 28.0 | 8.4 | 0.119 | 0.966 | 0.115 |
| 64x64 | premul100 | 4096 | 245.2 | 245.8 | 31.0 | 7.9 | 0.127 | 1.004 | 0.127 |
| 64x64 | premul25 | 1024 | 565.4 | 568.2 | 45.9 | 12.3 | 0.081 | 0.579 | 0.047 |
| 256x256 | opaque | 65536 | 235.6 | 235.7 | 28.6 | 8.2 | 0.121 | 15.441 | 1.874 |
| 256x256 | premul100 | 65536 | 244.4 | 244.5 | 31.7 | 7.7 | 0.130 | 16.019 | 2.078 |
| 256x256 | premul25 | 16384 | 565.0 | 565.2 | 44.4 | 12.7 | 0.079 | 9.257 | 0.727 |
| 1920x120 | opaque | 230400 | 235.2 | 235.3 | 28.9 | 8.1 | 0.123 | 54.197 | 6.661 |
| 1920x120 | premul100 | 230400 | 244.2 | 244.3 | 32.0 | 7.6 | 0.131 | 56.264 | 7.383 |
| 1920x120 | premul25 | 57600 | 564.3 | 564.5 | 45.8 | 12.3 | 0.081 | 32.505 | 2.637 |
| 1920x1080 | opaque | 2073600 | 237.0 | 237.0 | 28.9 | 8.2 | 0.122 | 491.393 | 59.898 |
| 1920x1080 | premul100 | 2073600 | 245.8 | 245.8 | 32.1 | 7.7 | 0.130 | 509.770 | 66.492 |
| 1920x1080 | premul25 | 518400 | 566.5 | 566.5 | 46.9 | 12.1 | 0.083 | 293.663 | 24.329 |

What the numbers say:

- **Heap blending takes 0.08-0.13 of the mapped time** (about 8x faster for opaque and premul100, 12x for premul25).
  The full-frame opaque blend takes 59.9 ms in heap against 491.4 ms in the mapped buffer. — observed.
- **The mapped dumb buffer, not the arithmetic, is most of the cost here.** About 29 ns per pixel (about 46 cycles at
  1.6 GHz) remains with the buffer in heap; about 208 ns of the 237 ns (opaque) is added by the mapped buffer. That
  the heap path also reads and writes a destination of the same shape was not varied further. — observed (numbers),
  inferred (attribution).
- **Why the mapping is slow is not measured here.** Reading a non-cacheable (or write-combined) mapping per pixel is the
  likely cause; the 2026-12-24 page reads from source that the LCDIF dumb buffers are mapped non-cacheable. This page
  did not read or change any mapping attribute. — inferred.
- **Sync still costs nothing:** `blend+sync` differs from `blend` by under 0.5 % in every case. — observed.
- **60 Hz:** one frame period is 16.7 ms. Heap blend of a 256x256 overlay (1.9-2.1 ms opaque/premul100) and 1920x120
  (6.7-7.4 ms) fits; a full-screen 1920x1080 heap blend (59.9-66.5 ms) does not; the mapped blend fits only up to about
  64x64 (1.0 ms). A heap blend is only a lower bound: the result would still have to reach the scanout buffer. — inferred.
- **Cycles:** heap 29 ns/px at 1.6 GHz is about 46 cycles per pixel; arithmetic cost is not zero, but it is not the
  dominant term on this board. — inferred.

## Repeatability against 2026-12-24

The `blend` and `blend+sync` medians against
[`bench-summary.md`](../board-regression/armadillo-x2-precompose-2026-12-24/bench-summary.md) (24 mapped cases): `blend`
differs by -0.12 % to +0.06 % in every case (largest: 1920x1080-premul100, 245.8 against 246.1 ns/px; for example
1920x1080-opaque 237.0 against 237.0). Same board, same clock (1600000 kHz sampled both times), one run each. The heap
control does not change those figures; the earlier numbers repeat. — observed (both runs), one repeat only.

## Not measured

Cache attributes of the mapping on this board in this session, a cached shadow-buffer plus copy path, temperature, the
governor pinned at `performance`, the step from the heap time to a real scanout write.

## Files

[`precompose-bench-armadillo-x2-2026-12-25/`](precompose-bench-armadillo-x2-2026-12-25/): `bench.log`,
`bench-summary.md`, `binaries.sha256`, `env.txt`.
