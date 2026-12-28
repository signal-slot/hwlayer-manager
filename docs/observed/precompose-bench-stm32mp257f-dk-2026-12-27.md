# precompose-bench on the STM32MP257F-DK Cortex-A35 with stock Weston running, observed 2026-12-27

`drm-harness precompose-bench --soc st,stm32mp257f-dk` on the STM32MP257F-DK (2x Cortex-A35, LTDC): five back-to-back
default-path runs on core 0, the same core and command as
[`precompose-bench-stm32mp257f-dk-2026-12-26.md`](precompose-bench-stm32mp257f-dk-2026-12-26.md). This time Weston's CPU
time was sampled from `/proc` during the runs. Weston is the stock image's `weston-graphical-session`, running as found.
Plan #501, item `bench-stm32-weston`.

Tags: **observed 2026-12-27** (seen in this session; board `date -u`, all runs between 22:57Z and 23:47Z), **read from
source**, **inferred**, **not measured**. No board identifiers (host names, addresses, serial numbers, tty paths, ids) are
written here.

**A CPU blend is not hardware composition and never counts toward M1, M2 or M3.** This is a timing of the blend on a
dumb buffer and heap memory, not a display result. Nothing was committed or shown.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `2361f6da31f9` (tip of `main` this item started from) | observed 2026-12-27 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, 2567672 bytes, sha256 `444b1d869418557a5d84affed62a3ff8cfc1c34d7898fe9a2dd4cb251da6126a`, the same on host and board | observed 2026-12-27 |
| Transfer | `scp` over the lease's ssh into a `mktemp -d` directory, together with `precompose-board-conditions.sh`, `proc-sample.sh`, `weston-units-snapshot.sh` and the driver script [`raw/run.sh`](precompose-bench-stm32mp257f-dk-2026-12-27/raw/run.sh). The directory was removed at the end | observed 2026-12-27 |
| Board / kernel | STM32MP257F-DK, ST OpenSTLinux image, kernel `6.6.129`, 2 CPUs (one cpufreq policy, cpus 0-1). Not rebooted (up 4 h 34 min at the start) | observed 2026-12-27 |
| Command | `taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --soc st,stm32mp257f-dk > run-N.log`, defaults only (100 iterations; sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; the six default paths; 72 cases). Log header `output=1920x1080 format=XR24`. The bench needs no DRM master, so Weston kept the display | observed 2026-12-27 |
| Runs | board time 22:57:38Z-23:07:25Z, 23:07:25Z-23:17:12Z, 23:17:12Z-23:26:59Z, 23:26:59Z-23:36:46Z, 23:36:46Z-23:46:33Z (about 9 min 47 s each). Every exit 0, every stderr empty ([`raw/times.txt`](precompose-bench-stm32mp257f-dk-2026-12-27/raw/times.txt), `raw/err-N.txt`) | observed 2026-12-27 |
| Weston | Shipped and running: units `weston-graphical-session` and `seatd-weston` `active`/`running`/`enabled`, unit `weston` not present, DRM holders `seatd` and `weston`, socket `wayland-0` ([`raw/units-before.txt`](precompose-bench-stm32mp257f-dk-2026-12-27/raw/units-before.txt)). Clients seen with `ps`: `weston-desktop-shell`, `weston-keyboard`, and the stock `demo_launcher.py`. Nothing was started or stopped. `weston-units-snapshot.sh compare` before/after: `SAME` ([`raw/units-compare.txt`](precompose-bench-stm32mp257f-dk-2026-12-27/raw/units-compare.txt)). The same Weston process ran before, during and after | observed 2026-12-27 |
| Governor | Before the session the board showed `performance`, left by a bench of an earlier failed attempt at this item that was still running (started 22:52Z with the same binary sha256; its state file recorded `governor=schedutil`). I stopped that bench after about 4 min, ran its `restore` (`RESTORE schedutil ok`) and removed its directory before this session started. Found state, then: `schedutil`. This session: snapshot before `pin` `schedutil` ([`raw/snap-before.txt`](precompose-bench-stm32mp257f-dk-2026-12-27/raw/snap-before.txt), 22:57:38Z), `PIN performance` ([`raw/pin.txt`](precompose-bench-stm32mp257f-dk-2026-12-27/raw/pin.txt)), `RESTORE schedutil ok` ([`raw/restore.txt`](precompose-bench-stm32mp257f-dk-2026-12-27/raw/restore.txt)), `schedutil` in [`raw/snap-after.txt`](precompose-bench-stm32mp257f-dk-2026-12-27/raw/snap-after.txt) (23:46:33Z) and in a final `cat` after the directory was removed | observed 2026-12-27 |
| Clock | policy0: `scaling_cur_freq` and `cpuinfo_cur_freq` 1200000 kHz in snap-before (idle, `schedutil`, before pin) and in snap-after (after restore). All 5754 samples taken every 0.5 s during the runs read 1500000 kHz (the policy's maximum; range 1200000-1500000 kHz) | observed 2026-12-27 |
| Temperature | before (snap-before): soc-thermal 44.5 °C, cpu-thermal 45.2 °C. After (snap-after, after the 5th run and restore): 47.1 °C and 47.3 °C. Range over all samples during the runs: soc-thermal 44.8-47.8 °C, cpu-thermal 45.6-48.8 °C. The clock samples show no throttling | observed 2026-12-27 |
| Mapping attribute | not measured (not read again this session; see the 2026-12-26 page for why no interface of this kernel shows it) | not measured |
| Restored | governor `schedutil` (read back), Weston units and DRM holders `SAME`, the board directory removed (`/tmp` holds no `tmp.*` directory). Nothing installed, no module loaded, no reboot or reset, no boot, DRM or udev setting changed | observed 2026-12-27 |

Raw files are in [`raw/`](precompose-bench-stm32mp257f-dk-2026-12-27/raw/). `sample-all.txt` has one line per sample:
`<epoch> <kHz> <temp zone0> <temp zone1>`, temperatures in millidegrees. `proc-weston.txt` and `proc-weston-idle.txt` are
the `proc-sample.sh` output for Weston's process. `times.txt` holds Weston's utime/stime/last-CPU from `/proc/<pid>/stat`
with `/proc/uptime` at each run boundary. Every "before" figure on this page comes from snap-before.txt.

## Mapping attribute

mapping attribute: not measured. It was not read again. On 2026-12-26 no interface of this kernel showed it
(`CONFIG_PTDUMP_DEBUGFS` not set, `VmFlags` name no memory type, `dma-coherent` absent on the display node).

## Results

Median over 5 runs of the per-run medians (100 iterations each), 1920x1080 XR24, `taskset -c 0`, `performance`, Weston
running. Full table with min-max and spread for every path:
[`runs-table.txt`](precompose-bench-stm32mp257f-dk-2026-12-27/runs-table.txt) (`python3 -I scripts/precompose-bench-runs.py
run-1.log … run-5.log`, exit 0, `Verdict: OK, 5 runs, 72 cases`). The per-run tables are `summary-1.txt` to `summary-5.txt`
(`precompose-bench-summary.py`, each exit 0, `Verdict: OK, 72 cases parsed from a well-formed v1 log`).

Table 1: CPU blend per frame by path, 5 runs with Weston running, medians in ms, observed 2026-12-27. The ratio column is
computed here from the medians (inferred). The runs script prints `n/a` for it because the harness gives each path its own
case name.

| overlay | kind | covered px | blend+sync ms | heap ms | shadow-blend ms | shadow-copy ms | shadow ms | shadow spread % | shadow : blend+sync |
|---|---|---|---|---|---|---|---|---|---|
| 64x64 | opaque | 4096 | 1.317 | 0.181 | 0.720 | 0.005 | 0.725 | 1.11 | 0.550 |
| 64x64 | premul100 | 4096 | 1.362 | 0.191 | 0.766 | 0.006 | 0.772 | 0.13 | 0.567 |
| 64x64 | premul25 | 1024 | 0.763 | 0.069 | 0.609 | 0.006 | 0.615 | 0.43 | 0.806 |
| 256x256 | opaque | 65536 | 20.921 | 2.942 | 11.500 | 0.172 | 11.682 | 1.20 | 0.558 |
| 256x256 | premul100 | 65536 | 21.580 | 3.093 | 12.130 | 0.176 | 12.316 | 0.63 | 0.571 |
| 256x256 | premul25 | 16384 | 12.017 | 1.083 | 9.655 | 0.164 | 9.824 | 0.94 | 0.818 |
| 1920x120 | opaque | 230400 | 72.529 | 10.275 | 40.367 | 0.714 | 41.060 | 0.23 | 0.566 |
| 1920x120 | premul100 | 230400 | 74.757 | 10.959 | 42.544 | 0.720 | 43.333 | 0.47 | 0.580 |
| 1920x120 | premul25 | 57600 | 41.996 | 3.890 | 33.959 | 0.521 | 34.498 | 0.38 | 0.821 |
| 1920x1080 | opaque | 2073600 | 745.784 | 92.823 | 364.517 | 4.929 | 369.509 | 0.55 | 0.495 |
| 1920x1080 | premul100 | 2073600 | 765.911 | 98.056 | 385.001 | 5.232 | 390.454 | 0.41 | 0.510 |
| 1920x1080 | premul25 | 518400 | 401.927 | 35.482 | 306.695 | 5.086 | 311.973 | 0.29 | 0.776 |

Table 2: 1920x1080 overlay per path, with Weston running: median of 5 per-run medians, min-max of the per-run medians
and spread ((max-min)/median), observed 2026-12-27. The last two columns compare with the 2026-12-26 medians (Table 2 of
that page): the difference is computed here (inferred).

| kind | path | median ms | min-max ms | spread % | ns/covered px | 2026-12-26 median ms | difference % |
| --- | --- | --- | --- | --- | --- | --- | --- |
| opaque | blend | 745.831 | 745.280-745.984 | 0.09 | 359.68 | 745.134 | +0.09 |
| opaque | blend+sync | 745.784 | 745.352-746.303 | 0.13 | 359.66 | 744.983 | +0.11 |
| opaque | heap | 92.823 | 92.706-92.868 | 0.18 | 44.76 | 92.798 | +0.03 |
| opaque | shadow-blend | 364.517 | 363.762-364.899 | 0.31 | 175.79 | 363.930 | +0.16 |
| opaque | shadow-copy | 4.929 | 4.897-5.781 | 17.93 | 2.38 | 4.913 | +0.33 |
| opaque | shadow | 369.509 | 368.671-370.713 | 0.55 | 178.20 | 368.832 | +0.18 |
| premul100 | blend | 765.953 | 765.470-766.112 | 0.08 | 369.38 | 765.468 | +0.06 |
| premul100 | blend+sync | 765.911 | 765.403-766.036 | 0.08 | 369.36 | 765.506 | +0.05 |
| premul100 | heap | 98.056 | 97.859-98.130 | 0.28 | 47.29 | 98.051 | +0.01 |
| premul100 | shadow-blend | 385.001 | 384.314-385.191 | 0.23 | 185.67 | 384.419 | +0.15 |
| premul100 | shadow-copy | 5.232 | 5.169-5.769 | 11.46 | 2.52 | 5.199 | +0.63 |
| premul100 | shadow | 390.454 | 389.487-391.080 | 0.41 | 188.30 | 389.696 | +0.19 |
| premul25 | blend | 401.775 | 401.682-402.012 | 0.08 | 775.03 | 401.549 | +0.06 |
| premul25 | blend+sync | 401.927 | 401.723-401.976 | 0.06 | 775.32 | 401.432 | +0.12 |
| premul25 | heap | 35.482 | 35.383-35.535 | 0.43 | 68.45 | 35.502 | -0.06 |
| premul25 | shadow-blend | 306.695 | 306.423-306.839 | 0.14 | 591.62 | 306.376 | +0.10 |
| premul25 | shadow-copy | 5.086 | 5.051-5.702 | 12.78 | 9.81 | 5.054 | +0.63 |
| premul25 | shadow | 311.973 | 311.512-312.403 | 0.29 | 601.80 | 311.423 | +0.18 |

Over all 72 rows, the median difference from 2026-12-26 is +0.12 %. The range is -0.26 % to +0.57 %, except the
`shadow-copy` rows (under 6 ms), which reach +10 %. Each such row has one slow run in five (spread 2.8-25 %). Computed from
the two `runs-table.md` files (inferred).

## Weston's load

Table 3: Weston's CPU time per run, from `/proc/<pid>/stat` utime+stime (clock ticks of 10 ms) at each run boundary, over
wall time from `/proc/uptime`, observed 2026-12-27 ([`raw/times.txt`](precompose-bench-stm32mp257f-dk-2026-12-27/raw/times.txt)).
"Last CPU" is field 39 of `stat` (the CPU the process last ran on) at the start and end of the run.

| window | wall s | Weston CPU ticks (ms) | % of one A35 core | % of both A35 cores | last CPU (start → end) |
| --- | --- | --- | --- | --- | --- |
| idle, 60 s before `pin` (`proc-weston-idle.txt`) | 60.73 | 1 (10) | 0.016 | 0.008 | → 0 |
| run 1 | 586.88 | 5 (50) | 0.0085 | 0.0043 | 0 → 1 |
| run 2 | 586.84 | 4 (40) | 0.0068 | 0.0034 | 1 → 1 |
| run 3 | 587.27 | 4 (40) | 0.0068 | 0.0034 | 1 → 1 |
| run 4 | 587.07 | 5 (50) | 0.0085 | 0.0043 | 1 → 1 |
| run 5 | 587.03 | 5 (50) | 0.0085 | 0.0043 | 1 → 1 |
| all five runs | 2935.11 | 23 (230) | 0.0078 | 0.0039 | 0 → 1 |

`proc-sample.sh` (0.5 s interval, 5761 samples during the runs) agrees: utime+stime went from 157+27 to 168+39 ticks
between its first and last sample. It was stopped with `kill`, so it printed no `cpu_total_ms` summary line. `getconf
CLK_TCK` is missing on the image and the script used its 100 Hz fallback. That fallback is the arm64 `USER_HZ` of `/proc`
(read from source). Weston's RSS stayed at 45120 KiB. Resolution is one tick, 10 ms, so each per-run figure is ±10 ms.

## What this shows

- **Stock Weston on this image costs nothing measurable while the bench runs:** 230 ms of CPU in 2935 s, 0.008 % of one
  core (observed). This Weston was idle. The desktop shell and the demo launcher were shown, no client animated, and the
  bench commits nothing to the display, so Weston had nothing to repaint (inferred). Weston's load under a repainting
  client is **not measured**.
- **Weston does not change the bench figures:** every 1920x1080 median is within -0.06 % to +0.19 % of the 2026-12-26
  median, apart from `shadow-copy` (+0.3 to +0.6 %). The differences are no larger than one session's run-to-run spread
  (inferred). Note that the 2026-12-26 session also ran with `weston-graphical-session` active (its Session table says
  so), so this compares two Weston-running sessions. It is not a with/without comparison. Without Weston: **not measured**.
- Weston ran on cpu1 during the runs (last CPU 1 at every boundary after run 1 started), the core the bench was not pinned
  to (observed at the boundaries; between them not measured).
- The 1920x1080 opaque results are 745.8 ms `blend+sync` and 369.5 ms `shadow`, `shadow : blend+sync` 0.495 (Table 1). The
  2026-12-26 conclusion stands: shadow plus copy halves the mapped blend for opaque and premul100 and saves about 22 %
  for premul25. No full-screen path fits a 60 Hz frame (inferred from the medians).
- A CPU blend is not hardware composition (see above): this page never counts toward M1, M2 or M3.

## Open

- Not measured: Weston's load with a client that repaints (for example a running demo), the bench without Weston, the
  mapping attribute, the 1200 MHz clock, and the separate-buffer form of §2.
- `precomposition-design.md` Table 9.1a and §9.5 are updated by item `design-501-rows`, not here.

## Files

[`precompose-bench-stm32mp257f-dk-2026-12-27/`](precompose-bench-stm32mp257f-dk-2026-12-27/): `run-1.log` to `run-5.log`,
`summary-1.txt` to `summary-5.txt`, `runs-table.txt`, and `raw/`: snapshots, pin/state/restore lines, clock and temperature
samples, Weston's `proc-sample.sh` output and run-boundary `/proc` readings, Weston unit snapshots and their compare, the
driver script, and empty stderr files.
