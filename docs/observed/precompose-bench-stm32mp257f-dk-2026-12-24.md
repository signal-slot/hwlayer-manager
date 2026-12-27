# precompose-bench on the STM32MP257F-DK Cortex-A35, observed 2026-12-24

`drm-harness precompose-bench --soc st,stm32mp257f-dk` on the STM32MP257F-DK (2x Cortex-A35, LTDC): the CPU blend time per
frame and per covered pixel of [`precomposition-design.md`](../precomposition-design.md) §9, with the new `path=heap`
control case (the same blend over ordinary heap memory) next to the two mapped-buffer paths. Plan #492, item
`bench-mp257`. Raw lines: [`bench.log`](precompose-bench-stm32mp257f-dk-2026-12-24/bench.log); table from
`python3 -I scripts/precompose-bench-summary.py` (exit 0): [`bench-summary.md`](precompose-bench-stm32mp257f-dk-2026-12-24/bench-summary.md).

Tags: **observed 2026-12-24** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. No board identifiers (host names, addresses, serial numbers, ids) are written here.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `002d157f52a0` (tip of `main` this item started from; includes the `path=heap` commit `4d0668b4`) | observed 2026-12-24 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, 2473688 bytes, sha256 `7322091b…f0689`, equal on host and board ([`binaries.sha256`](precompose-bench-stm32mp257f-dk-2026-12-24/binaries.sha256)) | observed 2026-12-24 |
| Transfer | `scp` over the lease's ssh to a `mktemp -d` directory under `/tmp`; removed at the end | observed 2026-12-24 |
| Board / kernel | STM32MP257F-DK, ST OpenSTLinux Starter Package image, kernel `6.6.129`; devicetree compatible `st,stm32mp257f-dk` and `st,stm32mp257`; 2 CPUs; not rebooted | observed 2026-12-24 |
| Command | `./drm-harness precompose-bench --device /dev/dri/card0 --soc st,stm32mp257f-dk > bench.log` (defaults: 100 iterations, sizes 64x64, 256x256, 1920x120, 1920x1080, paths blend, blend+sync, heap). Output 1920x1080 from the connected HDMI-A-1 connector (not `--output`) | observed 2026-12-24 |
| Run | board time 14:03:05Z to 14:10:42Z (7 min 37 s), exit 0, stderr empty. The 40-minute limit that would call for `--iterations 20` was not approached | observed 2026-12-24 |
| cpufreq | governor `schedutil` (not changed); available 1200000, 1500000 kHz; 1500000 kHz before, 20 samples during (all 1500000), and after | observed 2026-12-24 |
| Display service | Not stopped: the bench needs no DRM master and the runbook asks for a stop only for DRM-master runs. `weston-graphical-session.service` and `seatd-weston.service` were `active` before and after. Weston's CPU load during the timing was not measured | observed 2026-12-24 (state); not measured (load) |
| Temperature, load | not recorded | not measured |

No package installed, no module loaded, no reboot, no setting changed. ([`env.txt`](precompose-bench-stm32mp257f-dk-2026-12-24/env.txt))

## Results: heap against mapped buffer

Median of 100 blends per case, observed 2026-12-24 (header `date=2026-12-24T14:03:05Z`, output 1920x1080, XR24). The
per-pixel columns are `ns_median / covered`. "heap : blend" is the heap median over the mapped `blend` median; the last
column is its inverse.

| overlay | kind | covered px | blend ms | blend+sync ms | heap ms | blend ns/px | heap ns/px | heap : blend | blend : heap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 4096 | 1.314 | 1.315 | 0.181 | 320.9 | 44.1 | 0.137 | 7.3 |
| 64x64 | premul100 | 4096 | 1.353 | 1.359 | 0.191 | 330.4 | 46.7 | 0.141 | 7.1 |
| 64x64 | premul25 | 1024 | 0.757 | 0.761 | 0.070 | 739.6 | 67.9 | 0.092 | 10.9 |
| 256x256 | opaque | 65536 | 20.849 | 20.862 | 2.928 | 318.1 | 44.7 | 0.140 | 7.1 |
| 256x256 | premul100 | 65536 | 21.497 | 21.506 | 3.092 | 328.0 | 47.2 | 0.144 | 7.0 |
| 256x256 | premul25 | 16384 | 11.995 | 11.999 | 1.081 | 732.1 | 66.0 | 0.090 | 11.1 |
| 1920x120 | opaque | 230400 | 72.092 | 72.101 | 10.246 | 312.9 | 44.5 | 0.142 | 7.0 |
| 1920x120 | premul100 | 230400 | 74.304 | 74.325 | 10.942 | 322.5 | 47.5 | 0.147 | 6.8 |
| 1920x120 | premul25 | 57600 | 41.804 | 41.812 | 3.874 | 725.8 | 67.3 | 0.093 | 10.8 |
| 1920x1080 | opaque | 2073600 | 742.974 | 743.565 | 92.237 | 358.3 | 44.5 | 0.124 | 8.1 |
| 1920x1080 | premul100 | 2073600 | 762.002 | 762.090 | 97.412 | 367.5 | 47.0 | 0.128 | 7.8 |
| 1920x1080 | premul25 | 518400 | 400.639 | 401.027 | 35.447 | 772.8 | 68.4 | 0.088 | 11.3 |

Verbatim, the full-screen opaque lines:

```
BENCH case=1920x1080-opaque-blend dst=1920x1080 src=1920x1080 covered=2073600 path=blend ns_min=741420650 ns_median=742973800 ns_max=773216750
BENCH case=1920x1080-opaque-heap dst=1920x1080 src=1920x1080 covered=2073600 path=heap ns_min=92135150 ns_median=92237150 ns_max=96804075
```

What the numbers say (one run):

- **The heap blend is 6.8-11.3 times faster than the same blend over the mapped buffer** (about 7-8 times for opaque and
  premul100, about 11 times for premul25); the full-screen opaque blend takes 92 ms on the heap against 743 ms mapped.
  — observed.
- **About 44.5 ns per covered pixel on the heap for opaque, 47 for premul100, 66-68 for premul25**; mapped: 313-358,
  322-368 and 726-773. At 1.5 GHz, 44.5 ns is about 67 cycles per pixel on the heap against about 537 mapped (computed
  from the table; opaque, 1920x1080).
- **So most of the mapped time is not the arithmetic.** Taking the heap time as the arithmetic plus ordinary cached
  access, about 88 % of the full-screen opaque time (651 of 743 ms) is attributable to the mapped buffer, and the
  arithmetic is at most about 12 %. — inferred from the table. Why the mapped access is slow (non-cacheable or
  write-combined mapping, uncached destination reads) was **not measured** here; no counter was read and the driver's
  mapping attribute was not read from source for this board in this item.
- **`blend` and `blend+sync` differ by under 0.6 %** in every case, and the sync brackets cost nothing measurable.
  — observed. (As on the X2 this is consistent with a mapping on which sync has nothing to flush; not read from source
  here, inferred.)
- **`premul25` costs about 2.3 times more per covered pixel than `premul100`** on both mapped and heap paths, since the
  coverage map is walked over the whole source (inferred, as on the X2 page).
- **Min-max spread** is within about 1-4 % for the large cases (max up to 8 % above the median in single heap and
  `blend` cases). Variance between runs is not known. — observed (one run).
- The per-pixel mapped cost steps up by about 12 % from 1920x120 to the 1920x1080 overlay; cause not measured.

## Frame budget

One frame at 60 Hz is 16.7 ms. On this board's mapped buffer (blend, opaque) a blend fits only up to about 50000 covered
pixels (64x64 takes 1.3 ms; 256x256 takes 20.8 ms and does not); over heap memory it fits up to about 370000 pixels
(256x256 takes 2.9 ms, 1920x120 takes 10.2 ms, full screen 92 ms does not). — inferred from the table.

## Not hardware composition

A CPU blend is not hardware composition. This is a timing of the blend on dumb buffers (and heap memory), not a display
result: nothing was committed or shown. It never counts toward M1, M2 or M3; no row of this page satisfies an
acceptance condition of those milestones.

## Open

- Not measured: the cache-maintenance cost itself (the sync brackets are free here, the reason is not measured), a
  repeat run, a pinned governor, temperature, the mapping attribute of the `stm` driver's dumb buffers.
- `precomposition-design.md` §9 is updated by the s9-update item, not here.

## Files

[`precompose-bench-stm32mp257f-dk-2026-12-24/`](precompose-bench-stm32mp257f-dk-2026-12-24/): `bench.log`,
`bench-summary.md`, `binaries.sha256`, `env.txt`.
