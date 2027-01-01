# precompose-bench on the Raspberry Pi 5 (BCM2712, Cortex-A76), observed 2026-12-26

`drm-harness precompose-bench --soc raspberrypi,5-model-b` on the Raspberry Pi 5 Model B: the mapped (`blend`,
`blend+sync`), `heap` and `shadow` paths of [`precomposition-design.md`](../precomposition-design.md) §9, five runs
back to back on one pinned core. This board had no row before. Plan #495, item `bench-rpi5`. Tags: **observed
2026-12-26**, **read from source**, **inferred**, **not measured**. Board identifiers (host name, addresses, serials,
UART path, machine and boot ids) are not written here.

**A CPU blend is not hardware composition and never counts toward M1, M2 or M3.** These are timings of a CPU loop, not
a display result; no KVM or picture was used.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Commit and harness | `0d0a37e4d93f` (tip of this item, contains `path=shadow`); `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; 2560888 bytes, sha256 `b858c2caf77b63d8a3a90b05acae3b818049570293454625565f025dfeaac0de`, equal on host and on the board | observed 2026-12-26 |
| Board / kernel | Raspberry Pi 5 Model B, kernel `6.18.50+rpt-rpi-2712`, 64-bit userland (`getconf LONG_BIT` 64); compatible `raspberrypi,5-model-b brcm,bcm2712`; 4 CPUs, `CPU part 0xd0b` (Cortex-A76), one cluster; not rebooted | observed 2026-12-26 |
| Card and output | `/dev/dri/card1` (`vc4-drm`; `card0` is v3d). HDMI-A-1 connected at 1920x1080, HDMI-A-2 disconnected; log header `output=1920x1080 format=XR24`; no `--output`, no mode forced | observed 2026-12-26 |
| Command | `taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,5-model-b > run-N.log`, defaults (sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; all six path lines; 100 iterations), 5 runs back to back, N = 1..5 | observed 2026-12-26 |
| Runs | 17:51:01 to 17:55:34, 17:55:34 to 18:00:07, 18:00:07 to 18:04:41, 18:04:41 to 18:09:14, 18:09:14 to 18:13:48 UTC (about 4 min 33 s each); every exit code 0, every stderr empty, 72 `BENCH` lines each ([`raw/`](precompose-bench-rpi5-2026-12-26/raw/)) | observed 2026-12-26 |
| Display client | none running (`pgrep` for weston, labwc, wayfire, Xorg, sway, cage found only the harness itself during the runs); nothing stopped; the bench needs no DRM master | observed 2026-12-26 |
| cpufreq governor | `ondemand` before (policy0, cpus 0-3, available `conservative ondemand userspace powersave performance schedutil`); pinned `performance`; `ondemand` after | observed 2026-12-26 |
| Governor PIN / RESTORE | `PIN performance` (cpu 2); `RESTORE ondemand ok` ([`raw/pin.txt`](precompose-bench-rpi5-2026-12-26/raw/pin.txt), [`raw/restore.txt`](precompose-bench-rpi5-2026-12-26/raw/restore.txt)); governor `ondemand` read again by a later `cat` after the board directory was removed | observed 2026-12-26 |
| Clock | `scaling_cur_freq` before 1600000 kHz (limits 1500000-2400000), after 2400000 kHz (idle `ondemand` right after the last run); during the five runs all 2726 samples (every 0.5 s) at 2400000 kHz, i.e. the A76 ran at its 2.4 GHz maximum | observed 2026-12-26 |
| SoC temperature | `cpu-thermal` 49.6 °C before (17:51), 47.4 °C after (18:13); range during the runs 45.75-51.25 °C (all five sample files) | observed 2026-12-26 |
| Dumb-buffer mapping attribute | **mapping attribute: not measured** (no stock interface shows it, [`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md)). Read while the bench held its mapping: the two 8112 kB `/dev/dri/card1` mappings have `VmFlags: rd wr sh mr mw me ms de mm` (`mm` = `VM_MIXEDMAP`, `de` = `VM_DONTEXPAND`); none of these names a memory type); `CONFIG_PTDUMP_DEBUGFS` is not set (config has `DEBUG_FS=y`, `PROC_PAGE_MONITOR=y`) and `/sys/kernel/debug/kernel_page_tables` does not exist; the `dma-coherent` property is absent on the `gpu` node that is the card's `of_node` | observed 2026-12-26 |
| Attribute predicted | Normal non-cacheable (write-combine) for the non-coherent vc4 dumb buffer; the heap-to-mapped gap below fits it but is not a read of the attribute | inferred |
| Restored | governor back to `ondemand` (RESTORE ok); the `mktemp -d` directory on the board (binary, script, logs) removed, `/tmp` holds only systemd-private directories; no package, module, reboot, boot, DRM or udev setting touched | observed 2026-12-26 |

## Results

Table 1: blend time per overlay, observed 2026-12-26 (Raspberry Pi 5, A76 core 2 at 2400000 kHz under `performance`, median of the five per-run medians, 100 blends each, ms). Every ms column is a path; the ns/px and ratio columns
are computed, tagged inferred. Full per-row min-max, spread and ns/px:
[`runs-table.md`](precompose-bench-rpi5-2026-12-26/runs-table.md) (`python3 -I scripts/precompose-bench-runs.py run-1.log
… run-5.log`, exit 0, `Verdict: OK, 5 runs, 72 cases`). The ratio columns of that tool read `n/a` because the harness
gives each path its own case name; they were computed from its medians (inferred).

| overlay | covered px | blend ms | blend+sync ms | heap ms | shadow-blend ms | shadow-copy ms | shadow ms (min-max) | blend+sync ns/px | shadow ns/px | shadow : blend+sync | heap : blend+sync |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | 0.787 | 0.788 | 0.035 | 0.258 | 0.003 | 0.262 (0.262-0.262) | 192.5 | 63.9 | 0.332 | 0.044 |
| 64x64-premul100 | 4096 | 0.796 | 0.797 | 0.038 | 0.273 | 0.003 | 0.277 (0.277-0.277) | 194.6 | 67.6 | 0.347 | 0.047 |
| 64x64-premul25 | 1024 | 0.229 | 0.230 | 0.013 | 0.099 | 0.003 | 0.102 (0.102-0.105) | 224.3 | 99.9 | 0.445 | 0.056 |
| 256x256-opaque | 65536 | 12.437 | 12.436 | 0.550 | 4.113 | 0.035 | 4.147 (4.147-4.148) | 189.8 | 63.3 | 0.333 | 0.044 |
| 256x256-premul100 | 65536 | 12.570 | 12.570 | 0.589 | 4.351 | 0.035 | 4.386 (4.384-4.387) | 191.8 | 66.9 | 0.349 | 0.047 |
| 256x256-premul25 | 16384 | 3.623 | 3.624 | 0.202 | 1.566 | 0.042 | 1.607 (1.607-1.608) | 221.2 | 98.1 | 0.444 | 0.056 |
| 1920x120-opaque | 230400 | 48.938 | 48.935 | 1.920 | 14.439 | 0.076 | 14.514 (14.513-14.519) | 212.4 | 63.0 | 0.297 | 0.039 |
| 1920x120-premul100 | 230400 | 49.404 | 49.401 | 2.053 | 15.264 | 0.076 | 15.340 (15.336-15.350) | 214.4 | 66.6 | 0.311 | 0.042 |
| 1920x120-premul25 | 57600 | 14.009 | 14.010 | 0.702 | 5.477 | 0.116 | 5.593 (5.591-5.595) | 243.2 | 97.1 | 0.399 | 0.050 |
| 1920x1080-opaque | 2073600 | 440.771 | 440.715 | 17.297 | 131.247 | 1.384 | 132.633 (132.569-132.649) | 212.5 | 64.0 | 0.301 | 0.039 |
| 1920x1080-premul100 | 2073600 | 444.946 | 444.925 | 18.802 | 138.873 | 1.397 | 140.265 (140.228-140.354) | 214.6 | 67.6 | 0.315 | 0.042 |
| 1920x1080-premul25 | 518400 | 126.105 | 126.104 | 6.407 | 49.356 | 1.269 | 50.623 (50.619-50.661) | 243.3 | 97.7 | 0.401 | 0.051 |


Run-to-run spread, 1920x1080 opaque (2073600 covered px), five runs, from `runs-table.md`, observed 2026-12-26:

| path | median ms | min-max ms | spread % | ns/covered px |
| --- | --- | --- | --- | --- |
| blend | 440.771 | 440.723-440.810 | 0.02 | 212.56 |
| blend+sync | 440.715 | 440.689-440.740 | 0.01 | 212.54 |
| heap | 17.297 | 17.291-17.313 | 0.13 | 8.34 |
| shadow-blend | 131.247 | 131.203-131.265 | 0.05 | 63.29 |
| shadow-copy | 1.384 | 1.383-1.390 | 0.54 | 0.67 |
| shadow | 132.633 | 132.569-132.649 | 0.06 | 63.96 |

Ratios for this case (inferred, computed from the medians): shadow : blend+sync = 0.301; heap : blend+sync = 0.039.
The largest spread of any of the 72 rows is 5.9 % (a sub-millisecond row); the 1920x1080 rows stay within 1.7 %.

## What this shows

- **Shadow plus copy beats the in-place mapped blend on this board (observed, five runs; ratios inferred).** At
  1920x1080 opaque the shadow path takes 132.6 ms against 440.7 ms for the mapped blend+sync, 0.30 times; for premul100
  0.32 times and for premul25 0.40 times. The same ratio holds at every size (0.30-0.45), so the advantage does not
  depend on the overlay size. The copy of the covered rectangle into the mapped buffer is cheap: 1.4 ms for a 1920x1080
  opaque overlay (0.67 ns per covered pixel), 1 % of the shadow time. Nearly all of the shadow time is the blend that
  reads the overlay from its mapped buffer (shadow-blend 131.2 ms).
- **But the shadow blend is still 7.6 times slower than the all-heap blend** (131.2 ms against 17.3 ms for 1920x1080
  opaque; 8.3 ns per pixel in heap against 63 with the overlay read from the mapped buffer). So what remains of the
  mapped-buffer cost is reading the overlay source from the mapping; writing the result into the mapping costs
  almost nothing (observed difference; the attribution to an uncached or write-combined read is inferred, because the
  mapping attribute was not read).
- **Frame budget at 60 Hz (16.7 ms), computed from Table 1 (inferred).** Full size 1920x1080 opaque: shadow 132.6 ms,
  mapped 440.7 ms, heap-only 17.3 ms; none fits. Shadow path: 64x64 and 256x256 fit (0.10-4.4 ms), 1920x120 fits
  (opaque 14.5, premul100 15.3, premul25 5.6 ms), 1920x1080 does not. Mapped blend: 64x64 (0.23-0.8 ms) and 256x256
  (3.6-12.6 ms) fit, 1920x120 (14.0 ms premul25 only; 48.9-49.4 ms opaque and premul100) mostly does not. This says
  nothing about hardware composition.
- **Sync costs nothing measurable (observed):** blend and blend+sync agree within 0.02 % at the large sizes.
- **The kind matters per pixel:** premul25 costs 1.14 times opaque per covered pixel mapped (243 against 213 ns at
  1920x1080) and 1.5 times in heap (12.4 against 8.3 ns) (observed medians, computed).
- **Stable:** the A76 was at 2.4 GHz in every sample, the temperature stayed 45.75-51.25 °C, and run-to-run spread is
  below 1 % for the large rows (the 1920x120 and 1920x1080 `shadow-copy` rows reach 3.8 %), so the five-run medians
  are firm for this board and these conditions.
- **Not measured:** the attribute of the dumb-buffer mapping (see Session); the other three A76 cores; `ondemand`
  versus `performance` (all five runs ran under `performance`); a separate-buffer form; a case that overlaps the
  frame budget on a real 60 Hz display.

## Not done

Nothing outside the contract: no row of `precomposition-design.md` was edited (item `design-s9` does that).
