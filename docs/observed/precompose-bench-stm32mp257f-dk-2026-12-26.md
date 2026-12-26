# precompose-bench on the STM32MP257F-DK Cortex-A35 with the shadow path, observed 2026-12-26

`drm-harness precompose-bench --soc st,stm32mp257f-dk` on the STM32MP257F-DK (2x Cortex-A35, LTDC), five back-to-back runs
with all six paths: the in-place mapped blend (`blend`, `blend+sync`), the heap control (`heap`) and the shadow-buffer
path of [`precomposition-design.md`](precomposition-design.md) §9.5 (`shadow-blend`: blend into a cached heap shadow,
`shadow-copy`: copy of the covered rectangle into the mapped dumb buffer, `shadow`: both in the same iteration). Plan #495,
item `bench-mp257`. Earlier single-run page without the shadow path:
[`precompose-bench-stm32mp257f-dk-2026-12-24.md`](precompose-bench-stm32mp257f-dk-2026-12-24.md).

Tags: **observed 2026-12-26** (seen in this session, board `date -u`), **read from source**, **inferred**,
**not measured**. No board identifiers (host names, addresses, serial numbers, ids) are written here.

**A CPU blend is not hardware composition and never counts toward M1, M2 or M3.** This is a timing of the blend on a
dumb buffer and heap memory, not a display result; nothing was committed or shown.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `878ca09084d8` (tip of `main` this item started from; contains `path=shadow`) | observed 2026-12-26 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, 2560888 bytes, sha256 `b858c2ca…aac0de`, equal on host and board, full value `b858c2caf77b63d8a3a90b05acae3b818049570293454625565f025dfeaac0de` | observed 2026-12-26 |
| Transfer | `scp` over the lease's ssh into a `mktemp -d` directory; removed at the end | observed 2026-12-26 |
| Board / kernel | STM32MP257F-DK, ST OpenSTLinux image, kernel `6.6.129`, devicetree compatible `st,stm32mp257f-dk`; 2 CPUs; not rebooted | observed 2026-12-26 |
| Command | `taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc st,stm32mp257f-dk > run-N.log` (defaults: 100 iterations, sizes 64x64, 256x256, 1920x120, 1920x1080, kinds opaque, premul100, premul25, all six paths; 72 cases). Output 1920x1080 XR24 from the connected HDMI connector (card0, LTDC). 5 runs, each in its own log; the 2 h limit that would call for fewer iterations was not approached | observed 2026-12-26 |
| Runs | board time 01:02:17Z-01:12:03Z, 01:12:03Z-01:21:49Z, 01:21:49Z-01:31:36Z, 01:31:36Z-01:41:22Z, 01:41:22Z-01:51:09Z (about 9 min 46 s each); every exit 0, stderr empty | observed 2026-12-26 |
| governor | `schedutil` before; `performance` pinned for the runs (`PIN performance`, [`raw/pin.txt`](precompose-bench-stm32mp257f-dk-2026-12-26/raw/pin.txt)); after `restore`: `RESTORE schedutil ok` ([`raw/restore.txt`](precompose-bench-stm32mp257f-dk-2026-12-26/raw/restore.txt)), snapshot after shows `schedutil` | observed 2026-12-26 |
| Clock | policy0 (cpu0 and cpu1) `scaling_cur_freq` 1500000 kHz before, 1150 samples per run (every 0.5 s, 5750 in all) all 1500000 kHz, 1500000 kHz after; range 1200000-1500000 kHz is the policy's. `cpuinfo_cur_freq` 1200000 before (idle, schedutil) and 1500000 after | observed 2026-12-26 |
| Temperature | before (after `pin`'s snapshot, before the first run) soc-thermal 46.9 °C, cpu-thermal 47.2 °C; after the 5th run and restore 46.1 °C and 46.8 °C; range over the runs (all samples) soc-thermal 46.3-48.2 °C, cpu-thermal 47.0-49.0 °C. No throttling is visible in the clock samples | observed 2026-12-26 |
| Mapping attribute | not measured (see below) | not measured |
| Display service | not stopped (the bench needs no DRM master); `weston-graphical-session` and `seatd-weston` `active` before and after. Weston's CPU load was not measured | observed 2026-12-26 (state); not measured (load) |
| Restored | governor (`schedutil`, read back), temporary directory removed. debugfs was already mounted and was left as found. Nothing installed, no module loaded, no reboot, no boot, DRM or udev setting changed | observed 2026-12-26 |

Raw sample files (`<epoch> <kHz> <temp zone0> <temp zone1>`, millidegrees) and the snapshots are in
[`raw/`](precompose-bench-stm32mp257f-dk-2026-12-26/raw/).

## Mapping attribute

mapping attribute: not measured. Procedure of [`dumb-buffer-mapping-attribute-readout-source.md`](dumb-buffer-mapping-attribute-readout-source.md),
run as root while the bench held its mapping (run 1), observed 2026-12-26:

- `zcat /proc/config.gz`: `CONFIG_PROC_PAGE_MONITOR=y`, `CONFIG_DEBUG_KERNEL=y`, `CONFIG_DEBUG_FS=y`; `CONFIG_PTDUMP_DEBUGFS` not set.
  `/sys/kernel/debug/kernel_page_tables` not present.
- Display node `display-controller@48010000` (`readlink -f /sys/class/drm/card0/device/of_node`): property `dma-coherent` absent.
- `smaps` of the running bench, `/dev/dri/card0`: an 8100 kB shared mapping (the 1920x1080 XR24 buffer) with
  `VmFlags: rd wr sh mr mw me ms pf io de dd`, and a 256 kB one with the same flags. These flags say "special device
  VMA"; they do not name a memory type.
- `/sys/kernel/debug/dri/0/framebuffer` exists; it was not read (it shows no attribute).

So no interface of this kernel shows the user mapping's attribute: **not measured**. Absence of `dma-coherent` supports
a non-cacheable (Normal-NC / write-combine) user mapping for a `dma_mmap_wc` driver — **inferred**, together with the 7-8
times heap : mapped gap below; the source prediction is not a reading.

## Results

Median over 5 runs of the per-run medians (100 iterations each), 1920x1080 XR24, `taskset -c 0`, performance governor.
Full table with min-max and spread per path: [`runs-table.md`](precompose-bench-stm32mp257f-dk-2026-12-26/runs-table.md)
(`precompose-bench-runs.py`, `Verdict: OK, 5 runs, 72 cases`); per-run tables `summary-1.md` to `summary-5.md`, each
`Verdict: OK`.

Table 1: CPU blend per frame by path, 5 runs, medians in ms, observed 2026-12-26. The last two columns are the ratios of
medians computed here (inferred; the runs script prints `n/a` for them because the harness gives each path its own case
name).

| overlay | kind | covered px | blend+sync ms | heap ms | shadow-blend ms | shadow-copy ms | shadow ms | shadow spread % | blend+sync ns/px | shadow ns/px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 4096 | 1.317 | 0.181 | 0.719 | 0.005 | 0.725 | 0.08 | 321.59 | 176.93 | 0.550 | 0.137 |
| 64x64 | premul100 | 4096 | 1.361 | 0.191 | 0.764 | 0.006 | 0.77 | 0.09 | 332.18 | 188.02 | 0.566 | 0.140 |
| 64x64 | premul25 | 1024 | 0.763 | 0.069 | 0.61 | 0.006 | 0.615 | 0.32 | 745.04 | 601.05 | 0.806 | 0.090 |
| 256x256 | opaque | 65536 | 20.882 | 2.941 | 11.448 | 0.157 | 11.631 | 0.59 | 318.63 | 177.47 | 0.557 | 0.141 |
| 256x256 | premul100 | 65536 | 21.544 | 3.092 | 12.125 | 0.186 | 12.316 | 2.25 | 328.73 | 187.93 | 0.572 | 0.144 |
| 256x256 | premul25 | 16384 | 12.009 | 1.086 | 9.647 | 0.161 | 9.815 | 0.65 | 732.96 | 599.08 | 0.817 | 0.090 |
| 1920x120 | opaque | 230400 | 72.424 | 10.264 | 40.381 | 0.67 | 41.001 | 0.35 | 314.34 | 177.96 | 0.566 | 0.142 |
| 1920x120 | premul100 | 230400 | 74.67 | 10.96 | 42.57 | 0.666 | 43.26 | 0.18 | 324.09 | 187.76 | 0.579 | 0.147 |
| 1920x120 | premul25 | 57600 | 41.986 | 3.887 | 33.996 | 0.493 | 34.48 | 0.35 | 728.93 | 598.61 | 0.821 | 0.093 |
| 1920x1080 | opaque | 2073600 | 745.117 | 92.853 | 363.873 | 4.905 | 368.729 | 0.14 | 359.33 | 177.82 | 0.495 | 0.125 |
| 1920x1080 | premul100 | 2073600 | 765.35 | 97.994 | 384.368 | 5.169 | 389.586 | 0.07 | 369.09 | 187.88 | 0.509 | 0.128 |
| 1920x1080 | premul25 | 518400 | 401.466 | 35.472 | 306.219 | 5.043 | 311.258 | 0.08 | 774.43 | 600.42 | 0.775 | 0.088 |

Table 2: 1920x1080 overlay, per path, median of 5 per-run medians with the min-max of the per-run medians and spread
((max-min)/median), blend and shadow paths, observed 2026-12-26.

| kind | path | median ms | min-max ms | spread % | ns/covered px |
| --- | --- | --- | --- | --- | --- |
| opaque | blend | 745.112 | 745.107-745.321 | 0.03 | 359.33 |
| opaque | blend+sync | 745.117 | 744.934-745.600 | 0.09 | 359.33 |
| opaque | heap | 92.853 | 92.728-92.986 | 0.28 | 44.78 |
| opaque | shadow-blend | 363.873 | 363.748-364.014 | 0.07 | 175.48 |
| opaque | shadow-copy | 4.905 | 4.873-5.164 | 5.93 | 2.37 |
| opaque | shadow | 368.729 | 368.670-369.186 | 0.14 | 177.82 |
| premul100 | blend | 765.263 | 764.965-765.545 | 0.08 | 369.05 |
| premul100 | blend+sync | 765.350 | 765.180-765.418 | 0.03 | 369.09 |
| premul100 | heap | 97.994 | 97.951-98.124 | 0.18 | 47.26 |
| premul100 | shadow-blend | 384.368 | 384.149-384.436 | 0.07 | 185.36 |
| premul100 | shadow-copy | 5.169 | 5.162-5.182 | 0.38 | 2.49 |
| premul100 | shadow | 389.586 | 389.332-389.617 | 0.07 | 187.88 |
| premul25 | blend | 401.407 | 401.263-401.518 | 0.06 | 774.32 |
| premul25 | blend+sync | 401.466 | 401.408-401.501 | 0.02 | 774.43 |
| premul25 | heap | 35.472 | 35.395-35.562 | 0.47 | 68.43 |
| premul25 | shadow-blend | 306.219 | 306.127-306.293 | 0.05 | 590.70 |
| premul25 | shadow-copy | 5.043 | 5.017-5.145 | 2.54 | 9.73 |
| premul25 | shadow | 311.258 | 311.183-311.427 | 0.08 | 600.42 |

## What this shows

Does a cached shadow buffer plus copy beat the in-place mapped blend on the A35? **Yes, by about a factor of two for
opaque and premul100, and by 18-22 % for premul25** (Table 1: `shadow` : `blend+sync` 0.495 for 1920x1080 opaque, 0.509
premul100, 0.775 premul25; 0.55-0.58 for the smaller opaque/premul100 cases, 0.77-0.82 for premul25). Full-screen
opaque: 368.7 ms shadow against 745.1 ms mapped, spread 0.14 % and 0.09 %. — observed 2026-12-26 (medians); the ratios
are computed, inferred.

- **The copy is cheap, the shadow blend is not the heap blend.** `shadow-copy` of the full 1920x1080 rectangle takes 4.9
  ms (2.4 ns/px; spread 5.9 %),
  so nearly all of `shadow` is `shadow-blend`: 363.9 of 368.7 ms. — observed.
- **`shadow-blend` is about four times slower than `heap`** (363.9 ms against 92.9 ms for full-screen opaque; 176-188
  ns/px against 45-47) although both blend into cached heap memory. The difference between them is the source
  overlay: for `heap` it is heap memory, for `shadow-blend` the overlay is read from a mapped buffer. So on this board
  reading the mapped buffer costs about half of the in-place mapped blend's time (about 363 of 745 ms), and writing to
  it the other half; the copy itself is almost free. — observed (medians); that the reads are slow because the mapping is not cached is
  **inferred** (mapping attribute: not measured).
- **`premul25` gains least** (0.78-0.82) because its source is read in full across the whole overlay (4 times the
  covered pixels) from the mapped buffer, which costs the same in both paths. — inferred from the table.
- **`blend` and `blend+sync` differ by under 0.1 %**, so the sync brackets cost nothing measurable. — observed.
- **Run-to-run spread is small**: under 1 % of the per-run medians for every `blend`, `blend+sync`, `heap`, `shadow-blend` and
  `shadow` row at 1920x1080 (0.02-0.47 %), up to 2.25 % at 256x256 premul100 `shadow`; `shadow-copy` shows 0.4-5.9 %
  (a 5 ms measurement). The earlier single-run page (2026-12-24, schedutil, 1500 MHz) agrees with these `blend` and
  `heap` medians within about 1 %. — observed.
- **Frame budget** (16.7 ms at 60 Hz, opaque, from Table 1, inferred): the in-place mapped blend fits up to about 50000
  covered pixels; shadow plus copy up to about 90000 (256x256 takes 11.6 ms; 64x64 0.7 ms); the heap blend (not a display path) fits 256x256 at
  2.9 ms. No full-screen path fits (368 ms shadow, 745 ms mapped).
- A CPU blend is not hardware composition (see above): this page never counts toward M1, M2 or M3.

## Open

- Not measured: the mapping attribute itself, Weston's load during the runs, cache-maintenance cost, the separate-buffer
  form of §2, and the runs at the lower clock of 1200 MHz.
- `precomposition-design.md` §9 is updated by the design-s9 item, not here.

## Files

[`precompose-bench-stm32mp257f-dk-2026-12-26/`](precompose-bench-stm32mp257f-dk-2026-12-26/): `run-1.log` to `run-5.log`,
`summary-1.md` to `summary-5.md`, `runs-table.md`, `raw/` (samples, snapshots, pin/restore lines).
