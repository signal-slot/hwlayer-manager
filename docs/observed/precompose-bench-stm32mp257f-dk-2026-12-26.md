# precompose-bench on the STM32MP257F-DK Cortex-A35 with the shadow path, observed 2026-12-26

`drm-harness precompose-bench --soc st,stm32mp257f-dk` on the STM32MP257F-DK (2x Cortex-A35, LTDC), five back-to-back runs
with all six paths: the in-place mapped blend (`blend`, `blend+sync`), the heap control (`heap`) and the shadow-buffer
path of [`precomposition-design.md`](../precomposition-design.md) §9.5 (`shadow-blend`: blend into a cached heap shadow,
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
| Tested commit | `0ca9ac7373fe` (integration tip this item started from; contains `path=shadow`) | observed 2026-12-26 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, sha256 `b858c2caf77b63d8a3a90b05acae3b818049570293454625565f025dfeaac0de`, equal on host and board | observed 2026-12-26 |
| Transfer | `scp` over the lease's ssh into a `mktemp -d` directory; removed at the end | observed 2026-12-26 |
| Board / kernel | STM32MP257F-DK, ST OpenSTLinux image, kernel `6.6.129`, devicetree compatible `st,stm32mp257f-dk`; 2 CPUs; not rebooted | observed 2026-12-26 |
| Command | `taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc st,stm32mp257f-dk > run-N.log` (defaults: 100 iterations, sizes 64x64, 256x256, 1920x120, 1920x1080, kinds opaque, premul100, premul25, all six paths; 72 cases). Output 1920x1080 XR24 from the connected HDMI connector (card0, LTDC). 5 runs, each in its own log; the 2 h limit was not approached, iterations were not cut | observed 2026-12-26 |
| Runs | board time 03:10:20Z-03:20:07Z, 03:20:07Z-03:29:53Z, 03:29:53Z-03:39:39Z, 03:39:39Z-03:49:26Z, 03:49:26Z-03:59:12Z (about 9 min 46 s each); every exit 0, stderr empty ([`raw/times.txt`](precompose-bench-stm32mp257f-dk-2026-12-26/raw/times.txt)) | observed 2026-12-26 |
| Governor | before (snapshot taken before `pin`, 03:10:16Z, [`raw/snap-before.txt`](precompose-bench-stm32mp257f-dk-2026-12-26/raw/snap-before.txt)): `schedutil`; pinned `performance` for the runs (`PIN performance`, [`raw/pin.txt`](precompose-bench-stm32mp257f-dk-2026-12-26/raw/pin.txt)); after `restore`: `RESTORE schedutil ok` ([`raw/restore.txt`](precompose-bench-stm32mp257f-dk-2026-12-26/raw/restore.txt)), and [`raw/snap-after.txt`](precompose-bench-stm32mp257f-dk-2026-12-26/raw/snap-after.txt) (04:00:33Z) shows `schedutil` | observed 2026-12-26 |
| Clock | policy0 (cpu0 and cpu1): `scaling_cur_freq` 1500000 kHz in snap-before and snap-after; all 5751 samples (every 0.5 s during the runs) read 1500000 kHz. `cpuinfo_cur_freq` 1200000 kHz in snap-before (idle, schedutil, read before pin) and 1500000 kHz in snap-after. The policy range is 1200000-1500000 kHz | observed 2026-12-26 |
| Temperature | before (snap-before, before pin and the first run): soc-thermal 45.0 °C, cpu-thermal 45.6 °C; after (snap-after, after the 5th run and restore): 45.3 °C and 45.9 °C; range over all samples during the runs: soc-thermal 45.1-48.5 °C, cpu-thermal 45.9-49.2 °C. No throttling is visible in the clock samples | observed 2026-12-26 |
| Mapping attribute | not measured (see below) | not measured |
| Display service | not stopped (the bench needs no DRM master); `weston-graphical-session` active during run 1 and after. Weston's CPU load was not measured | observed 2026-12-26 (state); not measured (load) |
| Restored | governor (`schedutil`, read back), temporary directory removed. debugfs was already mounted and was left as found. Nothing installed, no module loaded, no reboot, no boot, DRM or udev setting changed | observed 2026-12-26 |

Raw sample files (`<epoch> <kHz> <temp zone0> <temp zone1>`, millidegrees), the snapshots and the mapping-attribute
commands' output ([`raw/mapping-attribute.txt`](precompose-bench-stm32mp257f-dk-2026-12-26/raw/mapping-attribute.txt))
are in [`raw/`](precompose-bench-stm32mp257f-dk-2026-12-26/raw/). Every "before" figure on this page is from snap-before.txt.

## Mapping attribute

mapping attribute: not measured. Procedure of [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md),
run as root while the bench held its mapping (run 1), observed 2026-12-26:

- `zcat /proc/config.gz`: `CONFIG_PROC_PAGE_MONITOR=y`, `CONFIG_DEBUG_KERNEL=y`, `CONFIG_DEBUG_FS=y`; `CONFIG_PTDUMP_DEBUGFS` not set
  (`CONFIG_GENERIC_PTDUMP=y`). `/sys/kernel/debug/kernel_page_tables` not present.
- Display node `display-controller@48010000` (`readlink -f /sys/class/drm/card0/device/of_node`): property `dma-coherent` absent.
- `smaps` of the running bench: two shared mappings named `/dmabuf:` (8100 kB, the 1920x1080 XR24 buffer, and 900 kB), both
  `VmFlags: rd wr sh mr mw me ms pf io de dd`. These flags say "special device VMA"; they do not name a memory type.
- `/sys/kernel/debug/dri/0/framebuffer` exists; it was not read (it shows no attribute).

So no interface of this kernel shows the user mapping's attribute: **not measured**. Absence of `dma-coherent` supports
a non-cacheable (Normal-NC / write-combine) user mapping for a `dma_mmap_wc` driver — **inferred**, together with the 7-11
times heap : mapped gap below; the source prediction is not a reading.

## Results

Median over 5 runs of the per-run medians (100 iterations each), 1920x1080 XR24, `taskset -c 0`, performance governor.
Full table with min-max and spread per path: [`runs-table.md`](precompose-bench-stm32mp257f-dk-2026-12-26/runs-table.md)
(`precompose-bench-runs.py`, `Verdict: OK, 5 runs, 72 cases`); per-run tables `summary-1.md` to `summary-5.md`, each
`Verdict: OK`.

Table 1: CPU blend per frame by path, 5 runs, medians in ms, observed 2026-12-26. The last two columns are the ratios of
medians computed here (inferred; the runs script prints `n/a` for them because the harness gives each path its own case
name). The spread column is that of `shadow`.

| overlay | kind | covered px | blend+sync ms | heap ms | shadow-blend ms | shadow-copy ms | shadow ms | shadow spread % | blend+sync ns/px | shadow ns/px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 4096 | 1.316 | 0.181 | 0.719 | 0.005 | 0.724 | 0.69 | 321.34 | 176.84 | 0.550 | 0.137 |
| 64x64 | premul100 | 4096 | 1.358 | 0.191 | 0.765 | 0.006 | 0.770 | 1.32 | 331.60 | 187.96 | 0.567 | 0.141 |
| 64x64 | premul25 | 1024 | 0.763 | 0.069 | 0.609 | 0.006 | 0.615 | 0.38 | 745.46 | 600.32 | 0.805 | 0.091 |
| 256x256 | opaque | 65536 | 20.890 | 2.928 | 11.454 | 0.156 | 11.616 | 0.25 | 318.76 | 177.25 | 0.556 | 0.140 |
| 256x256 | premul100 | 65536 | 21.555 | 3.083 | 12.106 | 0.168 | 12.279 | 0.34 | 328.90 | 187.36 | 0.570 | 0.143 |
| 256x256 | premul25 | 16384 | 12.036 | 1.080 | 9.646 | 0.158 | 9.806 | 0.71 | 734.62 | 598.50 | 0.815 | 0.090 |
| 1920x120 | opaque | 230400 | 72.437 | 10.302 | 40.332 | 0.679 | 40.980 | 0.25 | 314.40 | 177.86 | 0.566 | 0.142 |
| 1920x120 | premul100 | 230400 | 74.658 | 10.950 | 42.571 | 0.682 | 43.264 | 0.54 | 324.04 | 187.78 | 0.579 | 0.147 |
| 1920x120 | premul25 | 57600 | 41.994 | 3.882 | 33.983 | 0.494 | 34.473 | 0.37 | 729.06 | 598.49 | 0.821 | 0.092 |
| 1920x1080 | opaque | 2073600 | 744.983 | 92.798 | 363.930 | 4.913 | 368.832 | 0.33 | 359.27 | 177.87 | 0.495 | 0.125 |
| 1920x1080 | premul100 | 2073600 | 765.506 | 98.051 | 384.419 | 5.199 | 389.696 | 0.36 | 369.17 | 187.93 | 0.509 | 0.128 |
| 1920x1080 | premul25 | 518400 | 401.432 | 35.502 | 306.376 | 5.054 | 311.423 | 0.16 | 774.37 | 600.74 | 0.776 | 0.088 |

Table 2: 1920x1080 overlay, per path, median of 5 per-run medians with the min-max of the per-run medians and spread
((max-min)/median), observed 2026-12-26.

| kind | path | median ms | min-max ms | spread % | ns/covered px |
| --- | --- | --- | --- | --- | --- |
| opaque | blend | 745.134 | 745.040-745.442 | 0.05 | 359.34 |
| opaque | blend+sync | 744.983 | 744.833-745.451 | 0.08 | 359.27 |
| opaque | heap | 92.798 | 92.663-93.020 | 0.38 | 44.75 |
| opaque | shadow-blend | 363.930 | 363.700-364.919 | 0.34 | 175.51 |
| opaque | shadow-copy | 4.913 | 4.881-5.170 | 5.88 | 2.37 |
| opaque | shadow | 368.832 | 368.625-369.861 | 0.33 | 177.87 |
| premul100 | blend | 765.468 | 765.131-765.644 | 0.07 | 369.15 |
| premul100 | blend+sync | 765.506 | 765.290-765.763 | 0.06 | 369.17 |
| premul100 | heap | 98.051 | 97.880-98.113 | 0.24 | 47.29 |
| premul100 | shadow-blend | 384.419 | 383.816-385.237 | 0.37 | 185.39 |
| premul100 | shadow-copy | 5.199 | 5.162-5.514 | 6.77 | 2.51 |
| premul100 | shadow | 389.696 | 389.015-390.437 | 0.36 | 187.93 |
| premul25 | blend | 401.549 | 401.441-401.600 | 0.04 | 774.59 |
| premul25 | blend+sync | 401.432 | 401.347-401.636 | 0.07 | 774.37 |
| premul25 | heap | 35.502 | 35.451-35.584 | 0.38 | 68.48 |
| premul25 | shadow-blend | 306.376 | 306.207-306.436 | 0.08 | 591.00 |
| premul25 | shadow-copy | 5.054 | 5.019-5.350 | 6.56 | 9.75 |
| premul25 | shadow | 311.423 | 311.272-311.758 | 0.16 | 600.74 |

## What this shows

Does a cached shadow buffer plus copy beat the in-place mapped blend on the A35? **Yes, by about a factor of two for
opaque and premul100, and by about 22 % for premul25** (Table 1: `shadow` : `blend+sync` 0.495 for 1920x1080 opaque, 0.509
premul100, 0.776 premul25; 0.55-0.58 for the smaller opaque/premul100 cases, 0.81-0.82 for premul25). Full-screen
opaque: 368.8 ms shadow against 745.0 ms mapped, spread 0.33 % and 0.08 %. — observed 2026-12-26 (medians); the ratios
are computed, inferred.

- **The copy is cheap.** `shadow-copy` of the full 1920x1080 rectangle takes 4.9 ms (2.4 ns/px; spread 5.9 %), so nearly all
  of `shadow` is `shadow-blend`: 363.9 of 368.8 ms. — observed.
- **`shadow-blend` is about four times slower than `heap` for opaque and premul100** (363.9 ms against 92.8 ms for
  full-screen opaque; 175-187 ns/px against 44-48) although both blend into cached heap memory. The difference is the
  source overlay (read from source): for `heap` it is heap memory, for `shadow-blend` the overlay is read from a mapped
  dumb buffer. For full-screen opaque, `shadow-blend` takes about half of the in-place mapped blend's time (about 364 of
  745 ms), about 271 ms more than `heap`; the other about 381 ms of the in-place blend goes with its mapped destination.
  — observed (medians); that split of the time between source and destination, and that the reads are slow because the
  mapping is not cached, are **inferred** (mapping attribute: not measured).
- **`premul25` gains least** (0.78-0.82) because its source is read in full across the whole overlay (4 times the covered
  pixels) from the mapped buffer, which costs the same in both paths. — inferred from the table.
- **`blend` and `blend+sync` differ by under 0.1 % at 1920x1080**, so the sync brackets cost nothing measurable there;
  the largest difference over all 12 cases is 0.8 % (64x64 premul25, about 6 µs). — observed.
- **Run-to-run spread is small**: 0.04-0.38 % of the per-run medians for every `blend`, `blend+sync`, `heap`,
  `shadow-blend` and `shadow` row at 1920x1080; `shadow-copy` shows 5.9-6.8 % (a 5 ms measurement). The earlier
  single-run page (2026-12-24, schedutil, 1500 MHz) agrees with these `blend` and `heap` medians within about 1 %. — observed.
- **Frame budget** (16.7 ms at 60 Hz, opaque, from Table 1, inferred): the in-place mapped blend fits up to about 50000
  covered pixels; shadow plus copy up to about 90000 (256x256 takes 11.6 ms; 64x64 0.7 ms); the heap blend (not a display
  path) fits 256x256 at 2.9 ms. No full-screen path fits (369 ms shadow, 745 ms mapped).
- A CPU blend is not hardware composition (see above): this page never counts toward M1, M2 or M3.

## Open

- Not measured: the mapping attribute itself, Weston's load during the runs, cache-maintenance cost, the separate-buffer
  form of §2, and the runs at the lower clock of 1200 MHz.
- `precomposition-design.md` §9 is updated by the design-s9 item, not here.

## Files

[`precompose-bench-stm32mp257f-dk-2026-12-26/`](precompose-bench-stm32mp257f-dk-2026-12-26/): `run-1.log` to `run-5.log`,
`summary-1.md` to `summary-5.md`, `runs-table.md`, `raw/` (samples, snapshots, pin/restore lines, times, mapping-attribute output).
