# precompose-bench on the i.MX 8M Nano EVK with the heap and shadow paths, 5 runs, observed 2026-12-31

`drm-harness precompose-bench --soc fsl,imx8mn` run five times back to back on the NXP i.MX 8M Nano EVK (4x
Cortex-A53, LCDIF) with all six paths: `blend`, `blend+sync`, `heap`, and `shadow-blend`, `shadow-copy` and `shadow`
(blend into a cached heap shadow of the output, then copy the covered rectangle into the mapped dumb buffer). Plan #495,
item `bench-imx8mn`. It extends the one-run, mapped-paths-only page
[`precompose-bench-imx8m-nano-evk-2026-12-24.md`](../precompose-bench-imx8m-nano-evk-2026-12-24.md) and does not
replace it.

Tags: **observed 2026-12-31** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. These are non-milestone timings of a CPU blend. A CPU blend is not hardware composition: it never
counts toward M1, M2 or M3, and no row here is a display result. Board identifiers (host name, addresses, serial numbers, console path, machine and boot ids) are not
written here.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `5cb496875ff1` (tip of `main` this item started from; contains `path=shadow`) | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, with `CARGO_PROFILE_RELEASE_OPT_LEVEL=z`, `_LTO=true`, `_CODEGEN_UNITS=1`, `_STRIP=symbols` in the environment as in the earlier run (no repository file changed); 1323752 bytes, sha256 `9519bb6f…3555c`, equal on host and board ([`binaries.sha256`](precompose-bench-imx8m-nano-evk-2026-12-31/binaries.sha256)) | observed 2026-12-31 |
| Transfer | The board has no ssh; the console drove it. The xz of the harness (552620 bytes, sha256 `16ba25a4…03d9`), `precompose-board-conditions.sh` (`d8a07f39…ac1f`) and `display-guard.sh` (`1c56835a…e518`) were fetched by `curl` on the board through a temporary HTTPS tunnel to a web server on the build machine that served only those three files under a random path, closed after the download; sha256 equal on both sides. The run script (22 lines, [`run.sh`](precompose-bench-imx8m-nano-evk-2026-12-31/run.sh)) was typed on the console, sha256 equal to the host's copy. The logs came back as one tar.xz put by `curl` through a second temporary tunnel (closed afterwards), sha256 `94e010f3…1707` equal on both sides, every member equal to the board's own sha256 list | observed 2026-12-31 |
| Board / kernel | NXP i.MX8MNano EVK, NXP i.MX Distro with Wayland and XWayland `6.18-wrynose`, kernel `6.18.20-2.0.0-gb096ce610e95` (the same kernel string as the earlier run); devicetree compatible `fsl,imx8mn-evk fsl,imx8mn`; 4 CPUs, one cpufreq policy (policy0 covers cpu0-3) ([`env-before.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/env-before.txt)) | observed 2026-12-31 |
| State found | The console answered with a U-Boot prompt, not a login: an earlier user of the board had left it stopped in the boot loader (`U-Boot 2026.04`, a build dated Dec 28 2026; its `bootcmd` stops when a marker word is set in memory, and it was set). The session typed `run linux_bootcmd`, the board's own stored Linux boot, and nothing else in U-Boot (no environment change, no save). Linux then came up from the eMMC as before. No power cycle and no reboot from Linux | observed 2026-12-31 |
| Card and output | `/dev/dri/card1` (`display-subsystem`), connector `HDMI-A-1` connected. The attached sink is not the one of the earlier run: its modes are 800x800, 1280x720, 720x480, 640x480 and it has no 1920x1080 mode. To keep the cases of the earlier run, the output size was given on the command line (`--output 1920x1080`); the bench commits nothing and needs no mode, so the dumb buffers are 1920x1080 as before | observed 2026-12-31 |
| Command | `./drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mn --output 1920x1080 > runN.log 2> runN.err` (defaults otherwise: 100 timed iterations per case, sizes 64x64, 256x256, 1920x120, 1920x1080, three kinds, the six default paths), N = 1..5 back to back from `run.sh`, each to its own log | observed 2026-12-31 |
| CPU pinning | none (`taskset` exists on the board but was not used, as in the earlier run); the bench ran unpinned on the 4 cores | observed 2026-12-31 |
| Runs | run1 18:57:03-19:06:39, run2 19:06:39-19:16:16, run3 19:16:16-19:25:53, run4 19:25:53-19:35:30, run5 19:35:30-19:45:06 (UTC); all exit 0, stderr empty (0 bytes); 74 lines each (header, 72 `BENCH`, trailer) ([`runs.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/runs.txt)) | observed 2026-12-31 |
| Display service | `display-guard.sh stop` at 18:57:03: `DISPLAY-GUARD stopped weston.service`, `stop-exit=0` (`weston.socket` stayed active). `display-guard.sh restore` at 19:45:06: `DISPLAY-GUARD restored weston.service active`, `restore-exit=0`; `systemctl is-active weston.service` printed `active` 5 s later and again at 19:46:13 and 19:46:23 (`ActiveState=active`, `SubState=running`). The first start attempt of the restore exited with status 1 and systemd restarted the unit one second later (`NRestarts=1`); the same first-attempt failure and restart happened at this boot before the session touched weston, so it is the board's behaviour with this sink, not an effect of the bench ([`guard-stop.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/guard-stop.txt), [`guard-restore.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/guard-restore.txt), [`weston-after.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/weston-after.txt)) | observed 2026-12-31 |
| cpufreq governor | `ondemand` before; `PIN performance` (read back) for the runs; `RESTORE ondemand ok`, `restore-exit=0`, `ondemand` after ([`pin-out.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/pin-out.txt), [`restore-out.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/restore-out.txt), [`snap-before.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/snap-before.txt), [`snap-pinned.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/snap-pinned.txt), [`snap-after.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/snap-after.txt)) | observed 2026-12-31 |
| Clock | 1400000 kHz before (`ondemand`, scaling 1200000-1500000); 1500000 kHz once pinned; 5630 samples every 0.5 s over the five runs, all at 1500000 kHz; 1400000 kHz after the restore ([`sample.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/sample.txt)) | observed 2026-12-31 |
| SoC temperature | one zone, `cpu-thermal`: 47.0 °C before, 49.0 °C at the start of run 1, range 48.0-52.0 °C over the runs, 50.0 °C after (9 s after run 5 ended) | observed 2026-12-31 |
| Mapping attribute | **not measured** (see "Mapping attribute" below) | not measured |
| Left as found | governor restored and read back; sampler killed; weston active; the board's `mktemp -d` directory (binary, scripts, logs) removed and checked gone; console logged out to the login prompt. No package installed, no module loaded, no reboot, no power cycle, no boot, DRM or cpufreq setting changed other than the governor pin that was restored. The board was found stopped in U-Boot and is left running its Linux (see "State found") | observed 2026-12-31 |

## Results

Raw: `run1.log` to `run5.log` in
[`precompose-bench-imx8m-nano-evk-2026-12-31/`](precompose-bench-imx8m-nano-evk-2026-12-31/).
`python3 -I scripts/precompose-bench-summary.py runN.log` for each run: exit 0,
`Verdict: OK, 72 cases parsed from a well-formed v1 log; timings only, not a display result.` for all five
(`run1-summary.md` ... `run5-summary.md`). `python3 -I scripts/precompose-bench-runs.py run1.log ... run5.log`: exit 0,
`Verdict: OK, 5 runs, 72 cases` ([`runs-table.md`](precompose-bench-imx8m-nano-evk-2026-12-31/runs-table.md), all 72
rows). In that table the ratio columns read `n/a` because each path has its own case name; the ratios below are
computed from its medians. "Spread" is the script's spread of the five per-run medians, in percent of their median.

Table 1: blend, heap and shadow time per frame in ms on the i.MX 8M Nano A53 at 1.5 GHz, median of 5 per-run medians / spread %, observed 2026-12-31; the two ratio columns are inferred (computed from the medians).

| overlay kind | blend ms | blend+sync ms | heap ms | shadow-blend ms | shadow-copy ms | shadow ms | shadow : blend+sync | heap : blend+sync |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 opaque | 1.209 / 0.68 | 1.212 / 0.22 | 0.232 / 18.17 | 0.677 / 0.28 | 0.005 / 4.91 | 0.682 / 0.31 | 0.563 | 0.191 |
| 64x64 premul100 | 1.266 / 0.16 | 1.271 / 0.26 | 0.263 / 0.36 | 0.741 / 0.18 | 0.005 / 2.40 | 0.747 / 0.18 | 0.587 | 0.207 |
| 64x64 premul25 | 0.646 / 0.31 | 0.649 / 0.22 | 0.083 / 0.64 | 0.523 / 0.14 | 0.006 / 9.06 | 0.528 / 0.27 | 0.814 | 0.128 |
| 256x256 opaque | 19.271 / 0.16 | 19.280 / 0.14 | 3.887 / 0.41 | 10.949 / 0.15 | 0.266 / 10.83 | 11.215 / 0.37 | 0.582 | 0.202 |
| 256x256 premul100 | 20.156 / 0.17 | 20.162 / 0.17 | 4.407 / 3.18 | 11.930 / 2.61 | 0.266 / 12.27 | 12.182 / 2.64 | 0.604 | 0.219 |
| 256x256 premul25 | 10.401 / 2.25 | 10.406 / 1.96 | 1.321 / 1.74 | 8.347 / 1.71 | 0.206 / 4.72 | 8.550 / 1.83 | 0.822 | 0.127 |
| 1920x120 opaque | 80.706 / 0.91 | 80.717 / 0.30 | 13.433 / 0.41 | 38.424 / 0.29 | 0.754 / 4.93 | 39.174 / 0.35 | 0.485 | 0.166 |
| 1920x120 premul100 | 84.433 / 0.05 | 84.444 / 0.42 | 15.421 / 1.45 | 41.851 / 0.18 | 0.751 / 3.52 | 42.603 / 0.20 | 0.505 | 0.183 |
| 1920x120 premul25 | 39.972 / 0.12 | 39.977 / 0.10 | 4.829 / 1.14 | 29.352 / 0.12 | 0.609 / 4.75 | 29.961 / 0.13 | 0.749 | 0.121 |
| 1920x1080 opaque | 727.962 / 0.17 | 727.935 / 0.10 | 122.779 / 0.55 | 348.449 / 0.20 | 5.828 / 2.66 | 354.291 / 0.21 | 0.487 | 0.169 |
| 1920x1080 premul100 | 761.829 / 0.13 | 761.932 / 0.08 | 139.191 / 0.15 | 378.974 / 0.14 | 5.868 / 2.72 | 384.851 / 0.16 | 0.505 | 0.183 |
| 1920x1080 premul25 | 360.978 / 0.12 | 361.058 / 0.27 | 43.602 / 0.15 | 265.439 / 0.53 | 5.715 / 2.38 | 271.166 / 0.53 | 0.751 | 0.121 |

Table 2: blend, heap and shadow ns per covered pixel (spread % in brackets), opaque overlays, 5 runs, observed 2026-12-31; the last column is inferred.

| overlay | covered px | blend | blend+sync | heap | shadow-blend | shadow-copy | shadow | shadow : blend+sync (inferred) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 | 4096 | 295.17 (0.68) | 295.78 (0.22) | 56.63 (18.17) | 165.34 (0.28) | 1.25 (4.91) | 166.62 (0.31) | 0.563 |
| 256x256 | 65536 | 294.05 (0.16) | 294.19 (0.14) | 59.31 (0.41) | 167.07 (0.15) | 4.07 (10.83) | 171.12 (0.37) | 0.582 |
| 1920x120 | 230400 | 350.28 (0.91) | 350.33 (0.30) | 58.30 (0.41) | 166.77 (0.29) | 3.27 (4.93) | 170.02 (0.35) | 0.485 |
| 1920x1080 | 2073600 | 351.06 (0.17) | 351.05 (0.10) | 59.21 (0.55) | 168.04 (0.20) | 2.81 (2.66) | 170.86 (0.21) | 0.487 |

Premultiplied rows per pixel are in `runs-table.md`; for `premul25` the copy moves four times as many pixels as are
`covered` (read from source), so its `shadow-copy` ns/px is not comparable across kinds. Each of the three shadow lines has its own median,
so `shadow` is not exactly the sum of the other two.

Run-to-run spread (observed 2026-12-31): under 1 % for every blend, heap and shadow row of the 1920-wide overlays
except `1920x120-premul100-heap` (1.45 %) and `1920x120-premul25-heap` (1.14 %); up to 3.2 % for the 256x256 rows and under 0.7 % for the 64x64 rows but one;
2.4-12.3 % for the `shadow-copy` rows (absolute under 0.2 ms). One outlier: `64x64-opaque-heap` 18.17 %, because run 3
gave a median of 0.274 ms against 0.232 ms in the four other runs (its minimum does not move: 0.2315-0.2319 ms over the five).

### Against the one-run figures of 2026-12-24

Table 3: mapped blend and blend+sync now (median of 5 runs) against the single run of 2026-12-24 on the same board, median frame time in ms; the 2026-12-24 columns are from that page's `bench.log`, the 2026-12-31 columns are observed 2026-12-31, the ratios are inferred.

| overlay kind | blend 12-24 | blend 12-31 | ratio | blend+sync 12-24 | blend+sync 12-31 | ratio |
| --- | --- | --- | --- | --- | --- | --- |
| 64x64 opaque | 1.583 | 1.209 | 0.764 | 1.251 | 1.212 | 0.968 |
| 64x64 premul100 | 1.305 | 1.266 | 0.971 | 1.309 | 1.271 | 0.971 |
| 64x64 premul25 | 0.665 | 0.646 | 0.972 | 0.667 | 0.649 | 0.972 |
| 256x256 opaque | 19.928 | 19.271 | 0.967 | 19.930 | 19.280 | 0.967 |
| 256x256 premul100 | 20.799 | 20.156 | 0.969 | 20.811 | 20.162 | 0.969 |
| 256x256 premul25 | 10.754 | 10.401 | 0.967 | 10.752 | 10.406 | 0.968 |
| 1920x120 opaque | 83.836 | 80.706 | 0.963 | 83.853 | 80.717 | 0.963 |
| 1920x120 premul100 | 87.214 | 84.433 | 0.968 | 87.235 | 84.444 | 0.968 |
| 1920x120 premul25 | 41.266 | 39.972 | 0.969 | 41.291 | 39.977 | 0.968 |
| 1920x1080 opaque | 755.833 | 727.962 | 0.963 | 755.970 | 727.935 | 0.963 |
| 1920x1080 premul100 | 786.570 | 761.829 | 0.969 | 786.436 | 761.932 | 0.969 |
| 1920x1080 premul25 | 372.299 | 360.978 | 0.970 | 372.280 | 361.058 | 0.970 |

- **The mapped blend is 2.8-3.7 % faster than on 2026-12-24 in every case except `64x64-opaque-blend`** (1920x1080
  opaque: 351.1 against 364.5 ns per covered pixel; the smallest gain is 2.8 %, `64x64-premul25`, the largest 3.7 %,
  `1920x120-opaque`), far outside this session's run-to-run spread of 0.1-0.2 % for the 1920x1080 opaque rows. The
  one exception, `64x64-opaque-blend`, is 23.6 % faster (ratio 0.764): that is the earlier run's first-case artefact,
  see below, not a gain of the path. Computed as 1 - (median of the five per-run `ns_median`) / (`ns_median` of
  2026-12-24) over the 24 `blend` and `blend+sync` cases. — inferred (computed from one earlier run and five runs
  now).
- What changed between the two sessions: the governor (`ondemand` then, pinned `performance` now; the sampled clock was
  1500000 kHz in both), the harness build (another commit, same size-optimised profile), the boot loader the Linux was
  started from (a build dated after the earlier run), and the attached sink with `--output` given by hand (same
  1920x1080 buffers). Which of these accounts for the 3 % is **not measured**.
- **The first-case artefact of the earlier run is gone:** `64x64-opaque-blend` was 1.583 ms then (27 % above its
  `blend+sync` twin); it is 1.209 ms now, level with the twin (1.212 ms), in all five runs (spread 0.68 %). The earlier
  page read that cell as a warm-up artefact; five runs agree. — observed (numbers), inferred (reading).
- The shape is unchanged: `blend` and `blend+sync` differ by under 0.5 % in every case, and the per-pixel cost still
  steps up between 256x256 (294 ns) and 1920x120 (350 ns), by 19 %. The step does not appear in `heap` (59.3 against
  58.3 ns) or in `shadow-blend` (167.1 against 166.8 ns), so it belongs to writing the base through the mapping, not to
  the blend arithmetic or to reading the overlay. — observed (numbers), inferred (attribution).

### What this shows

- **Shadow plus copy beats the in-place mapped blend on this board: about half the time for opaque and premul100
  overlays at 1920 wide (1920x1080 opaque: 354.3 ms against 727.9 ms, ratio 0.487; premul100 0.505), 0.56-0.60 at
  64x64 and 256x256, and 0.75-0.82 for the translucent top-quarter overlay (`premul25`).** The comparison is
  `path=shadow` against `path=blend+sync` of the same case (`blend` is within 0.5 % of it). The lead holds in all five
  runs: the spread of both rows is under 0.6 % at 1920 wide and under 2.7 % elsewhere. — observed (numbers), inferred
  (ratios).
- **The copy is cheap: 2.8 ns per covered pixel, 5.8 ms for a full 1920x1080 frame** (1.6 % of the shadow time), so the
  shadow's cost is nearly all in its blend. — observed (times), inferred (share).
- **The shadow blend is still 2.8 times slower than the heap blend** (348.4 ms against 122.8 ms; 168.0 against
  59.2 ns/px, opaque 1920x1080). The two differ only in where the overlay is read from (a mapped dumb buffer against
  heap), so about 109 ns per pixel is the cost of reading the overlay through the mapping; the remaining 183 ns between
  `shadow-blend` and the in-place `blend` (351.1 ns) is the cost of reading and writing the base through the mapping.
  — observed (numbers), inferred (ratio, differences, attribution to the mapping; the attribute was not read).
- **The heap blend takes 0.17-0.22 of the mapped blend for opaque and premul100 overlays and 0.12-0.13 for `premul25`**
  (59 ns per covered pixel opaque, 122.8 ms for a full frame). — observed (numbers), inferred (ratios).
- **Frame budget at 60 Hz (16.7 ms).** In-place mapped: 64x64 fits (1.2 ms), 256x256 opaque and premul100 do not (19.3
  and 20.2 ms; `premul25`, 10.4 ms, fits). Shadow with the overlay read from a mapped buffer: 256x256 fits (11.2 ms
  opaque, 12.2 ms premul100), 1920x120 does not (39.2 ms). Heap: 256x256 takes 3.9 ms and 1920x120 13.4 ms (opaque) or
  15.4 ms (premul100), a full screen 122.8 ms. No form fits a full-screen overlay. — inferred from Table 1.
- **Against the Armadillo-X2 (i.MX 8M Plus, same core, 1.6 GHz) of
  [`precompose-bench-armadillo-x2-2026-12-26.md`](precompose-bench-armadillo-x2-2026-12-26.md):** opaque 1920x1080 per
  covered pixel, Nano against X2: `blend+sync` 351.0 against 238.3 ns, `heap` 59.2 against 28.8 ns, `shadow` 170.9
  against 134.8 ns; shadow : blend+sync 0.487 against 0.566. The Nano is slower in every path, most of all in the heap
  path (2.1 times), which touches no mapped buffer; why is **not measured**. — inferred (two boards, separate sessions).
- **A CPU blend is not hardware composition**, and nothing here is a display result: nothing was committed or shown, and
  it never counts toward M1, M2 or M3.

### Mapping attribute

Mapping attribute: **not measured**. What was read on the board, read-only, by the procedure of
[`dumb-buffer-mapping-attribute-readout-source.md`](../dumb-buffer-mapping-attribute-readout-source.md), the `smaps`
step while run 1 held its mappings (20 s after its start):

- `smaps` of the bench process shows two mappings of `/dev/dri/card1`, sized 8100 kB (the 1920x1080 buffer) and 900 kB
  (a 1920x120 overlay), both `rw-s`, `Rss: 0 kB`, with `VmFlags: rd wr sh mr mw me ms pf io de dd`: a special device
  VMA (`io`, `pf`). This is a VMA fact, not a memory type
  ([`smaps.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/smaps.txt)). — observed 2026-12-31.
- `/proc/config.gz`: `CONFIG_PROC_PAGE_MONITOR=y`, `CONFIG_DEBUG_KERNEL=y`, `CONFIG_DEBUG_FS=y`,
  `# CONFIG_PTDUMP_DEBUGFS is not set`. debugfs is mounted (already, not by this session);
  `/sys/kernel/debug/kernel_page_tables` does not exist. — observed 2026-12-31.
- No `dma-coherent` property anywhere in the device tree (`find` over all of `/sys/firmware/devicetree/base`, no hit),
  so none on `display-subsystem`, the node behind `card1`, or on the LCDIF. — observed 2026-12-31.
- `/sys/kernel/debug/dri/1/framebuffer` lists only the 800x800 fbcon framebuffer (a `drm_gem_dma` object with
  `dma_addr=` and a hashed `vaddr=`); the bench's dumb buffers are not framebuffers and are not listed; `gem_names` is
  empty ([`debugfs-dri.txt`](precompose-bench-imx8m-nano-evk-2026-12-31/debugfs-dri.txt), bus address removed). It
  shows no attribute. — observed 2026-12-31.
- The source predicts a write-combine / Normal-NC user mapping for a non-coherent device through `dma_mmap_wc`
  ([`dumb-buffer-mapping-cache-source.md`](../dumb-buffer-mapping-cache-source.md)); with no `dma-coherent` property the
  device is non-coherent. The 109 ns/px overlay read cost and the free sync are consistent with that, but the attribute
  itself was not read: no stock interface of this kernel shows it. — inferred.

## Rerun attempt, 2027-01-01: not run

A second session on 2027-01-01 (about 04:45 to 04:50 UTC, host clock) was meant to repeat the five runs from the tip
`c3d4730b7db5`. It did not run, and every figure on this page is still the one of 2026-12-31.

- The console gave no login and no shell prompt. It printed the lines of a program called `jog` about every 17 s
  (`jog: frames=… ms_per_frame=56.75` or `56.80`, `(draw 0, gpu 51, screen 2)`, and `jog: sound: 64 frames without
  data, 1 late`), from `frames=9600` to `frames=11100`. Three Enter keys and one Ctrl-Z were typed and got no answer and
  no echo; nothing else was sent. The same program is described in
  [`imx8mn-nano-evk-metrics-2026-12-29.md`](imx8mn-nano-evk-metrics-2026-12-29.md). — observed 2027-01-01.
- 9600 frames at 56.8 ms are about 9 minutes, so `jog` started at about 04:36 UTC, when the board's previous holder
  gave it back: it was put there on purpose by other work, not left by this plan. — inferred.
- Reaching Linux would have needed a reset or a power cycle, which this item may not do, so the bench, the transfer and
  the mapping-attribute readout were not repeated; the board was given back as found, with `jog` still printing.
  precompose-bench rerun of 2027-01-01, mapped, heap and shadow paths: **not measured**. — observed 2027-01-01.
- The harness built from `c3d4730b7db5` with the same command and environment is byte for byte the binary measured on
  2026-12-31: 1323752 bytes, sha256 `9519bb6f…3555c`, as in `binaries.sha256`. `precompose-board-conditions.sh`
  (`d8a07f39…ac1f`) and `display-guard.sh` (`1c56835a…e518`) are unchanged too, and `git diff 5cb496875ff1
  c3d4730b7db5` touches no file under `crates/` and only `README.md` under `tools/`. The figures of 2026-12-31 are
  therefore those of the harness at this tip. — observed 2027-01-01 (hashes and diff), inferred (conclusion).

## Not measured

A repeat of the five runs on 2027-01-01 (the board was running another program, see above); the mapping attribute
itself; core-pinned runs (`taskset` not used); the cause of the 3 % gain over the earlier run and
of the step above 256x256 in the mapped paths; why the Nano's heap blend is twice the X2's; the step from these timings
to a real scanout write; display behaviour (no KVM was used); the A1-A6 rows, not rerun.

## Files

[`precompose-bench-imx8m-nano-evk-2026-12-31/`](precompose-bench-imx8m-nano-evk-2026-12-31/): `run1.log` to `run5.log`,
`run1-summary.md` to `run5-summary.md`, `runs-table.md`, `runs.txt`, `sample.txt`, `snap-before.txt`,
`snap-pinned.txt`, `snap-after.txt`, `pin-out.txt`, `restore-out.txt`, `guard-stop.txt`, `guard-restore.txt`,
`weston-after.txt`, `env-before.txt`, `smaps.txt`, `debugfs-dri.txt`, `run.sh`, `binaries.sha256`.
