# Times of the software blend on the Armadillo-X2 (i.MX8M Plus), observed 2026-12-22

The blend of [`precomposition-design.md`](precomposition-design.md) timed on a
board for the first time, with the example `blend_bench` of
`crates/composition-drm`. **This is software composition. Nothing here is
evidence of hardware composition, and it counts toward none of M1 to M3.**

Tags: **observed** (this session), **read from source**, **inferred**.

## Result

- The pixels were right in every scene. — observed
- Between dumb buffers the blend took about 0.75 us per pixel, 40 times or more
  what it took between buffers in ordinary memory on the same CPU. Only an
  overlay of 256x64 that does not change kept 60 frames per second, and it took
  12.7 ms of CPU time per frame. — observed
- Changing the overlay cost another 210 to 220 ms per frame, for reading the
  whole 1920x1080 overlay again to find its transparent parts. — observed
- So this version is not usable on this board beyond a small, still overlay.

## Times

Median of the frames of a scene in run 1, in microseconds; run 2 differed by
less than 1 % in every blend time. "In memory" is the same blend between
buffers in ordinary memory. — observed

| Scene | Pixels blended | Frames per second | Blend, dumb buffers | Blend, in memory | Scan for transparent parts, in memory |
| --- | --- | --- | --- | --- | --- |
| no overlay | 0 | 60.1 | - | - | - |
| 256x64, still | 16384 | 56.4 (see below) | 12704 | 325 | 8307 |
| 256x64, changing | 16384 | 4.3 | 230885 (with the scan) | 312 | 8686 |
| full-screen layer, 5 % covered, still | 108544 | 9.9 | 82840 | 2513 | 8130 |
| full-screen layer, 5 % covered, changing | 108544 | 3.3 | 291831 (with the scan) | 2500 | 8076 |
| full screen, half-transparent | 2073600 | 0.6 | 1554569 | 35538 | 1760 |

- The still 256x64 scene lost its time in the first frame, whose blend includes
  the scan (maximum 231 ms); its other frames fit into the refresh period
  (95th percentile 13.2 ms). — inferred from the maximum and the percentile
- The full-screen blend in ordinary memory, 35.5 ms, does not fit into a
  refresh period of 16.7 ms either. — observed

## Why

The arithmetic is not the cost: the same code is 40 times faster in ordinary
memory. The loops loaded one pixel at a time from both buffers (read from
source, `crates/composition-blend/src/pixel.rs` at commit `5dd39e2a`), and the
kernel appears to map dumb buffers of this driver without a cache, so that
each load goes to memory on its own (inferred from the times, not checked in
the kernel source).

The loops now copy blocks of 64 pixels to the stack, blend there and copy
back. Its effect on this board is **not measured**.

## Session

| Item | Value |
| --- | --- |
| Commit of the benchmark | `5dd39e2a`, `scripts/cross-aarch64.sh --locked -p composition-drm --example blend_bench`, stripped, sha256 `58b18a8d...3d1cf` |
| Board | Armadillo-X2, kernel `6.12.105-0-at`, cpufreq governor `ondemand` (left as found) |
| Output | `HDMI-A-1`, 1920x1080 at 60 Hz, driver `imx-drm`, one primary plane |
| Command | `scripts/x2-session.sh --bin blend_bench -- '{dir}/blend_bench' '{card}' --profile imx8mp --frames 240`, twice |
| Time | 10:23 to 10:41 UTC, board freshly booted |
| State after | `x2-display-state.sh compare`: `SAME` in both runs; deployed files removed |

The `missed` figures of that version are not used here: it counted the
kernel's sequence numbers, which advanced by 2 per refresh on this driver
(239 "missed" at 60 frames per second without an overlay). The example now
counts from the time stamps. — observed

No picture was taken: the pixels were compared in the buffer that was shown.
