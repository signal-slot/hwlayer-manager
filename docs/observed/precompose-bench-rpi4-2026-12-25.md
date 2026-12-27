# precompose-bench on the Raspberry Pi 4 (BCM2711, Cortex-A72), observed 2026-12-25

`drm-harness precompose-bench --soc raspberrypi,4-model-b` on the Raspberry Pi 4 Model B: CPU blend time per frame and
per covered pixel of [`precomposition-design.md`](../precomposition-design.md) §9, with the `path=heap` control (same
rectangles blended in ordinary heap memory) next to the two dumb-buffer paths. Plan #492, item `bench-rpi4`. Tags:
**observed 2026-12-25**, **read from source**, **inferred**, **not measured**. Board identifiers (host name, addresses,
credentials) are not written here.

**A CPU blend is not hardware composition and never counts toward M1, M2 or M3.** These are timings of a CPU loop, not a
display result.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at `main` tip `2985e821`; 2473688 bytes, sha256 `7322091b…f0689`, equal on host and board ([`binaries.sha256`](precompose-bench-rpi4-2026-12-25/binaries.sha256)) | observed 2026-12-25 |
| Board / kernel | Raspberry Pi 4 Model B, kernel `6.12.62+rpt-rpi-v8`, **64-bit** userland and kernel (`getconf LONG_BIT` 64, `aarch64`), so the aarch64 build was used; devicetree compatible `raspberrypi,4-model-b brcm,bcm2711`; 4 CPUs, all `CPU part 0xd08` (Cortex-A72); not rebooted | observed 2026-12-25 |
| Command | `./drm-harness precompose-bench --device /dev/dri/card1 --soc raspberrypi,4-model-b > bench.log` (card1 is `vc4`, per the [2026-12-21 page](../board-regression-rpi4-2026-12-21.md)). Defaults: output taken from the connected connector (HDMI-A-1), XR24, 100 iterations per case, paths blend, blend+sync, heap. No `--output`, no CPU pinning (one core type) | observed 2026-12-25 |
| Output size | The connector's only mode is **1080x1080**, so the bench output is 1080x1080 (log header `output=1080x1080`). The "1920x1080" overlay cases are therefore clipped to 1080 wide: covered = 1166400 (opaque, premul100) and 291600 (premul25), not 2073600 / 518400 as on other boards. 1920x120 covers 129600. Absolute frame times are not comparable with the 1920x1080 pages; ns per pixel is | observed 2026-12-25 |
| Run | 05:46:12 to 05:48:47 UTC (2 min 35 s), exit 0, stderr empty ([`run.txt`](precompose-bench-rpi4-2026-12-25/run.txt)) | observed 2026-12-25 |
| Display client | No weston, labwc, wayfire, Xorg, sway, cage or drm-harness process was running before the run (`pgrep` exit 1); nothing was stopped, no display-guard used | observed 2026-12-25 |
| cpufreq | governor `ondemand`, not changed; 600000-1800000 kHz. Before 1100000 kHz (cpu0 `scaling_cur_freq`); sampled once a second during the run: 155 of 155 samples 1800000 kHz; after 1800000 kHz. The A72 ran at its 1.8 GHz maximum | observed 2026-12-25 |
| Temperature, load | not recorded | not measured |

No install, reboot or setting change; the temporary directory on the board was removed. Raw log:
[`bench.log`](precompose-bench-rpi4-2026-12-25/bench.log) (sha256 `0098e3e4…2097c`). Summary from
`python3 -I scripts/precompose-bench-summary.py bench.log`, **exit 0, `Verdict: OK, 36 cases parsed from a well-formed v1
log; timings only, not a display result.`**: [`bench-summary.md`](precompose-bench-rpi4-2026-12-25/bench-summary.md).

## Results

Median of 100 blends per cell (12 cases x 3 paths = 36 lines); ns per pixel is `ns_median / covered`; ratio is
`blend (or blend+sync) ns_median / heap ns_median`. A72 at 1.8 GHz, observed 2026-12-25.

| overlay (clipped to 1080x1080) | covered px | blend (ms) | blend ns/px | blend+sync (ms) | blend+sync ns/px | heap (ms) | heap ns/px | blend : heap | blend+sync : heap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 64x64 opaque | 4096 | 0.824 | 201.2 | 0.826 | 201.7 | 0.074 | 18.1 | 11.1 | 11.1 |
| 64x64 premul100 | 4096 | 0.860 | 210.0 | 0.862 | 210.4 | 0.083 | 20.1 | 10.4 | 10.4 |
| 64x64 premul25 | 1024 | 0.289 | 282.5 | 0.292 | 284.9 | 0.027 | 26.3 | 10.7 | 10.8 |
| 256x256 opaque | 65536 | 13.153 | 200.7 | 13.157 | 200.8 | 1.167 | 17.8 | 11.3 | 11.3 |
| 256x256 premul100 | 65536 | 13.736 | 209.6 | 13.741 | 209.7 | 1.302 | 19.9 | 10.6 | 10.6 |
| 256x256 premul25 | 16384 | 4.567 | 278.7 | 4.570 | 279.0 | 0.412 | 25.1 | 11.1 | 11.1 |
| 1920x120 opaque | 129600 | 25.311 | 195.3 | 25.322 | 195.4 | 2.298 | 17.7 | 11.0 | 11.0 |
| 1920x120 premul100 | 129600 | 26.497 | 204.5 | 26.500 | 204.5 | 2.578 | 19.9 | 10.3 | 10.3 |
| 1920x120 premul25 | 32400 | 8.906 | 274.9 | 8.908 | 274.9 | 0.811 | 25.0 | 11.0 | 11.0 |
| 1920x1080 opaque | 1166400 | 274.629 | 235.5 | 274.699 | 235.5 | 20.617 | 17.7 | 13.3 | 13.3 |
| 1920x1080 premul100 | 1166400 | 285.201 | 244.5 | 285.282 | 244.6 | 23.740 | 20.4 | 12.0 | 12.0 |
| 1920x1080 premul25 | 291600 | 91.878 | 315.1 | 91.814 | 314.9 | 7.595 | 26.0 | 12.1 | 12.1 |

## What the numbers say

- **The mapped buffer is the cost, not the arithmetic (observed, one run).** Heap blends the same rectangles in about
  18-26 ns per covered pixel (about 32-47 cycles at 1.8 GHz); the dumb-buffer paths take 195-245 ns for opaque and
  premul100 and 275-315 ns for premul25. The heap : blend ratio is 10.3-13.3 in every case. The arithmetic is not
  what dominates; the buffer access is. Why the mapping is slow (uncached or write-combined read of the destination)
  was not measured here (inferred; the cache attributes of the vc4 dumb-buffer mmap were not read in this item).
- **Sync costs nothing measurable (observed).** blend+sync is within 0.1 % of blend in every case, including 64x64
  (0.826 against 0.824 ms): no fixed per-call cost shows, unlike the OK3572-C. What the sync does on vc4 was not read
  here (not measured).
- **Per-pixel cost rises a little for the clipped full-screen cases (observed):** 235-245 ns against 195-210 for the
  smaller rectangles; the cause is not measured.
- **premul25 costs about 1.3 times more per covered pixel than premul100 on the mapped path, and 1.25 times on heap
  (observed)**; far less than the 2-2.8x on the other boards. Why is not investigated.
- **Frame budget (observed arithmetic, 60 Hz = 16.7 ms).** Mapped: 64x64 fits (0.8 ms); 256x256 fits (4.6-13.7 ms, with 3 ms to spare at most); 1920x120 fits only for premul25 (8.9 ms; 25-26 ms for opaque and premul100 does not); the clipped full-screen 1080x1080 takes 92-285 ms and
  does not. Heap: everything fits except the clipped full-screen opaque and premul100 (20.6 and 23.7 ms); the
  clipped full-screen premul25 (7.6 ms) fits. A full 1920x1080 frame was not measured on this board (the output is 1080x1080).
  This says nothing about a hardware composition and nothing toward M1-M3.
- **Comparison with other boards (inferred, separate sessions):** at 195-245 ns the mapped opaque blend is in the
  range of the Armadillo-X2 A53 (237 ns) and faster than the i.MX8M Nano (364 ns), despite a wider core and 1.8 GHz;
  the heap path is similar to the OK3572-C (20-22 ns).

## Not done

Pinning per CPU, a second run for spread, a 1920x1080 output (the connector offers only 1080x1080; `--output` was not
used), the cache attributes of the vc4 mapping, the cache-maintenance and 60 Hz answers for §9 (item s9-update).
