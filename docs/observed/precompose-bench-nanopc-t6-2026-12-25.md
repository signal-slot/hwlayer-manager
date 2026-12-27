# precompose-bench on the NanoPC-T6 (RK3588, Cortex-A76 and Cortex-A55), observed 2026-12-25

`drm-harness precompose-bench` on the NanoPC-T6, run twice: pinned to one Cortex-A76 core and to one Cortex-A55 core.
This is the first run with the `path=heap` control case (the same rectangles blended in ordinary heap memory), so each
row can be read as blend through the DRM dumb-buffer mapping against blend in heap. Plan #492, item `bench-rk3588`.
Reference page for the format: [`precompose-bench-imx8m-nano-evk-2026-12-24.md`](../precompose-bench-imx8m-nano-evk-2026-12-24.md).

Tags: **observed 2026-12-25** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, machine and boot ids) are not
written here.

A CPU blend is not hardware composition. This run is a timing of a CPU blend on a dumb buffer, not a display result:
nothing was committed or shown, and it never counts toward M1, M2 or M3.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `002d157f52a0` (tip of `main` this item started from; includes the `path=heap` change) | observed 2026-12-25 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, default release profile; sha256 `7322091b329a…f0689`, equal on host and on the board | observed 2026-12-25 |
| Transfer | scp over the leased ssh into a `mktemp -d` directory under `/tmp`; sha256 checked there | observed 2026-12-25 |
| Board / kernel | NanoPC-T6, Armbian, `Linux 6.18.55-current-rockchip64 #1 SMP PREEMPT Sat Oct 3 10:39:03 UTC 2026`; devicetree compatible `friendlyarm,nanopc-t6 rockchip,rk3588`; 8 CPUs; not rebooted | observed 2026-12-25 |
| CPU clusters | cpu0-3: `CPU part 0xd05` (Cortex-A55), `cpu_capacity` 397; cpu4-7: `CPU part 0xd0b` (Cortex-A76), `cpu_capacity` 1024 | observed 2026-12-25 |
| DRM device | `/dev/dri/card0` (`rockchip-drm`); `card1` is `panthor`, not used. `HDMI-A-1` connected, `HDMI-A-2` disconnected; output 1920x1080 XR24 taken from the connector, no `--output` given | observed 2026-12-25 |
| Display client | none stopped. `weston`, `gdm`, `lightdm` and `sddm` were `inactive` before the run (as on [2026-12-19](../board-regression-nanopc-t6-2026-12-19.md)); the bench needs no DRM master. Whether another process held the device open was not determined (`fuser` printed nothing; not checked further) | observed 2026-12-25 (units), not measured (holders) |
| Command | `taskset -c 4 ./drm-harness precompose-bench --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 > bench-a76.log` and the same with `taskset -c 0` into `bench-a55.log` (defaults: sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque, premul100, premul25; paths blend, blend+sync, heap; 100 iterations) | observed 2026-12-25 |
| Run A76 (cpu4) | 04:40:08 to 04:45:16 UTC, exit 0, stderr empty, 36 `BENCH` lines | observed 2026-12-25 |
| Run A55 (cpu0) | 04:45:16 to 04:49:51 UTC, exit 0, stderr empty, 36 `BENCH` lines | observed 2026-12-25 |
| Board `date -u` | `Fri Dec 25 04:28:46 UTC 2026` at the first (discarded) start, `04:40:08` before the kept run, `04:50:09` after | observed 2026-12-25 |
| cpufreq governor | `ondemand` on all cores (not changed). A76 policy available 408000 … 2400000 kHz, A55 policy 408000 … 1800000 kHz | observed 2026-12-25 |
| Frequency before | cpu0 (A55) 1800000 kHz; cpu4 (A76) 408000 kHz (idle) | observed 2026-12-25 |
| Frequency during | `scaling_cur_freq` of the pinned core every 0.5 s: A76 607 samples, 606 at 2400000 kHz and the first one (taken before the bench started) at 408000; A55 547 samples, all at 1800000 kHz. After: cpu0 1800000, cpu4 408000 | observed 2026-12-25 |
| Temperature, load | not recorded | not measured |

An earlier identical run of the same binary, 04:29 to 04:39 UTC, completed but its files were lost by a mistake of this
session before they were copied; it was repeated and only the repeat is reported. No other difference.

No package installed, no module loaded, no reboot, no power cycle, no setting changed. The session's `mktemp`
directory was removed; `/tmp` afterwards holds only what was there before (two systemd-private directories and
`yakogl-kexec`, not from this session). Raw side files: [`raw/`](precompose-bench-nanopc-t6-2026-12-25/raw/)
(start/end times, exit codes, frequency samples).

## Results

Median of 100 blends per case; ns per covered pixel is `ns_median / covered`. `blend+sync` is the mapped buffer with
the dma-buf sync brackets (the one to quote); `heap` is the same blend in heap memory. The last column is
heap time : blend+sync time (heap = 1). Full tables with min-max:
[`bench-a76-summary.md`](precompose-bench-nanopc-t6-2026-12-25/bench-a76-summary.md) and
[`bench-a55-summary.md`](precompose-bench-nanopc-t6-2026-12-25/bench-a55-summary.md) (both
`python3 -I scripts/precompose-bench-summary.py`, exit 0, `Verdict: OK, 36 cases parsed from a well-formed v1 log`).
Raw: [`bench-a76.log`](precompose-bench-nanopc-t6-2026-12-25/bench-a76.log),
[`bench-a55.log`](precompose-bench-nanopc-t6-2026-12-25/bench-a55.log). All figures observed 2026-12-25, one run each.

| case | covered px | core | blend+sync ms | heap ms | blend+sync ns/px | heap ns/px | heap : blend+sync |
|---|---|---|---|---|---|---|---|
| 64x64-opaque | 4096 | A76 | 0.650 | 0.038 | 158.6 | 9.4 | 1 : 16.9 |
| 64x64-opaque | 4096 | A55 | 0.855 | 0.099 | 208.7 | 24.2 | 1 : 8.6 |
| 64x64-premul100 | 4096 | A76 | 0.650 | 0.041 | 158.6 | 10.0 | 1 : 15.8 |
| 64x64-premul100 | 4096 | A55 | 0.901 | 0.109 | 220.0 | 26.7 | 1 : 8.2 |
| 64x64-premul25 | 1024 | A76 | 0.194 | 0.014 | 189.4 | 14.0 | 1 : 13.6 |
| 64x64-premul25 | 1024 | A55 | 0.500 | 0.038 | 488.8 | 37.0 | 1 : 13.2 |
| 256x256-opaque | 65536 | A76 | 10.239 | 0.603 | 156.2 | 9.2 | 1 : 17.0 |
| 256x256-opaque | 65536 | A55 | 13.733 | 1.573 | 209.5 | 24.0 | 1 : 8.7 |
| 256x256-premul100 | 65536 | A76 | 16.530 | 0.653 | 252.2 | 10.0 | 1 : 25.3 |
| 256x256-premul100 | 65536 | A55 | 14.300 | 1.721 | 218.2 | 26.3 | 1 : 8.3 |
| 256x256-premul25 | 16384 | A76 | 6.362 | 0.222 | 388.3 | 13.5 | 1 : 28.7 |
| 256x256-premul25 | 16384 | A55 | 8.017 | 0.593 | 489.3 | 36.2 | 1 : 13.5 |
| 1920x120-opaque | 230400 | A76 | 60.921 | 2.107 | 264.4 | 9.1 | 1 : 28.9 |
| 1920x120-opaque | 230400 | A55 | 47.918 | 5.524 | 208.0 | 24.0 | 1 : 8.7 |
| 1920x120-premul100 | 230400 | A76 | 61.237 | 2.282 | 265.8 | 9.9 | 1 : 26.8 |
| 1920x120-premul100 | 230400 | A55 | 49.807 | 6.011 | 216.2 | 26.1 | 1 : 8.3 |
| 1920x120-premul25 | 57600 | A76 | 18.387 | 0.771 | 319.2 | 13.4 | 1 : 23.9 |
| 1920x120-premul25 | 57600 | A55 | 28.029 | 2.070 | 486.6 | 35.9 | 1 : 13.5 |
| 1920x1080-opaque | 2073600 | A76 | 599.698 | 19.047 | 289.2 | 9.2 | 1 : 31.5 |
| 1920x1080-opaque | 2073600 | A55 | 432.981 | 50.149 | 208.8 | 24.2 | 1 : 8.6 |
| 1920x1080-premul100 | 2073600 | A76 | 605.199 | 20.918 | 291.9 | 10.1 | 1 : 28.9 |
| 1920x1080-premul100 | 2073600 | A55 | 450.073 | 55.103 | 217.0 | 26.6 | 1 : 8.2 |
| 1920x1080-premul25 | 518400 | A76 | 170.987 | 6.969 | 329.8 | 13.4 | 1 : 24.5 |
| 1920x1080-premul25 | 518400 | A55 | 253.439 | 18.962 | 488.9 | 36.6 | 1 : 13.4 |

Verbatim, the 1920x1080 opaque lines of the A76 run:

```
BENCH case=1920x1080-opaque-blend dst=1920x1080 src=1920x1080 covered=2073600 path=blend ns_min=396223319 ns_median=598258460 ns_max=674586868
BENCH case=1920x1080-opaque-blend+sync dst=1920x1080 src=1920x1080 covered=2073600 path=blend+sync ns_min=397560258 ns_median=599698064 ns_max=647564745
BENCH case=1920x1080-opaque-heap dst=1920x1080 src=1920x1080 covered=2073600 path=heap ns_min=18996063 ns_median=19046520 ns_max=19211304
```

## What the numbers say

- **The mapped buffer is the cost, not the arithmetic.** In heap the blend takes about 9-10 ns per covered pixel for
  opaque and premul100 and 13-14 ns for premul25 on the A76 (about 22-24 cycles per pixel at 2.4 GHz, computed), and
  24-27 ns and 36-37 ns on the A55 (about 43-48 cycles at 1.8 GHz). Through the dumb-buffer mapping the same blend costs
  156-292 ns on the A76 and 208-489 ns on the A55: 8 to 32 times more. A full 1920x1080 opaque frame takes 19.0 ms in
  heap on the A76 against 599.7 ms mapped. (observed numbers; "mapped buffer is the cost" is inferred, because the
  cache attribute of the mapping was not read on this board in this session.)
- **The A76 is faster than the A55 in heap (2.6 times) and slower than the A55 on the mapped buffer for the large
  cases** (1920x1080 opaque 599.7 ms against 433.0 ms). A faster core with a slower mapped blend fits a mapping whose
  destination reads are not cached, where the core speed does not help; this was not checked with a counter or the
  mapping attributes. (observed numbers, inferred cause)
- **Sync costs nothing measurable:** `blend` and `blend+sync` agree within a few percent in every case (the
  exceptions are the noisy A76 rows below). (observed)
- **The A76 mapped timings are noisy:** the min-max of the 1920x1080 cases spans 396-675 ms (median 598 ms) and of
  256x256-premul100 10.4-21.3 ms, while the A55 spans about 2 %. The heap timings are within 1-4 %. Cause not measured
  (the `ondemand` governor was at 2400000 kHz in every sample, so it is not a frequency change); the A76 medians of
  the mapped rows are therefore weak figures. (observed, cause not measured)
- **Cost by kind:** in heap, premul25 costs about 1.5 times as much per covered pixel as opaque on both cores
  (13-14 against 9 ns on the A76, 36-37 against 24 ns on the A55). On the mapped buffer the A55 shows 2.3 times
  (489 against 209 ns); the A76 shows 1.1 to 2.5 times depending on the size, within its noisy spread. (observed)
- **Frame budget at 60 Hz (16.7 ms), 1920x1080 output.** Mapped, A55 core: the 64x64 (0.86-0.90 ms) and 256x256
  (13.7-14.3 ms, opaque and premul100) overlays are under 16.7 ms; 256x256 premul25 (8.0 ms) too; 1920x120 (47.9-49.8 ms)
  and full screen are not. Mapped, A76 core: 64x64 and 256x256 opaque (10.2 ms) are under; 256x256 premul100 (16.5 ms)
  is at the limit; 1920x120 (60.9-61.2 ms) and full screen are not. In heap, every case except full screen is under
  6.1 ms on both cores; full screen is 19.0-20.9 ms on the A76 and 50.1-55.1 ms on the A55 (opaque and premul100),
  premul25 full screen 7.0 and 19.0 ms. Whether the board-scenarios overlay sizes fit is for the §9 update
  (plan item `s9-update`). (computed from the table, inferred)
- **Not measured:** cache-maintenance cost separate from the blend on this board (the sync brackets are free here,
  which is consistent with an uncached or write-combined mapping but is not proof); a repeat run; the governor at
  `performance`; temperature; the cache attribute of the mapping (`docs/dumb-buffer-mapping-cache-source.md` is a
  separate item and was not used).

## Open

- Repeat runs for the A76 spread.
- A cached-buffer or counter measurement to confirm the reason for the heap : mapped gap.
- Not part of this page: rows A1-A6, `precomposition-design.md` §9, and any change of `composition-blend`.
