# Times of the software blend on the Armadillo-X2 (i.MX8M Plus), observed 2026-12-22

The blend of [`precomposition-design.md`](precomposition-design.md) timed on a
board for the first time, with the example `blend_bench` of
`crates/composition-drm`. **This is software composition. Nothing here is
evidence of hardware composition, and it counts toward none of M1 to M3.**

Tags: **observed** (this session), **read from source**, **inferred**.

## Result

- The pixels were right in every scene, in all three versions and with
  imported DMA-BUFs. — observed
- The first version loaded single pixels from the dumb buffers. The second one
  copies blocks of 64 pixels to the stack, blends there and copies back; it is
  6.8 to 9.9 times faster in the scenes where the overlay does not change. —
  observed
- With the second version an overlay that does not change keeps 60 frames per
  second: 1.9 ms of CPU time per frame for 256x64 pixels, 10.2 ms for a
  full-screen layer of which 5 % is covered. — observed
- An overlay that changes in every frame does not with the second version: 12
  frames per second. About 64 to 65 ms of its 67 to 74 ms go into reading the
  whole 1920x1080 overlay again to find its transparent parts. — observed
  (difference of the scenes)
- With the third version, which searches only the parts the client names as
  redrawn, it does: 2.3 ms per frame for 256x64 pixels, 12.1 ms for the
  full-screen layer. A client that names none stays at 12. — observed
- A half-transparent layer over the full screen stays far from 60 frames per
  second (157 ms per frame), and would in ordinary memory too (43 ms). —
  observed
- Between imported DMA-BUFs the blend took no longer than between dumb buffers
  in any scene, and the frame rates were within 2 %. The DMA-BUFs were this
  driver's own, exported and imported again. — observed

## Times

Median of the frames of a scene in run 1, in microseconds; run 2 of the same
version differed by less than 1 % in every blend time between dumb buffers or
DMA-BUFs. — observed

Imported DMA-BUFs (`--dmabuf`), commit `15963eae`. The dumb buffer column is
from the second version for the still and full-screen scenes and from the
third for the others.

| Scene | Redrawn parts named | Frames per second | Blend, DMA-BUFs: median | 95th percentile | Blend, dumb buffers: median |
| --- | --- | --- | --- | --- | --- |
| 256x64, still | nothing redrawn | 59.2 | 1377 | 1421 | 1865 |
| 256x64, changing | yes | 59.2 | 1874 | 1943 | 2335 |
| 256x64, changing | no | 12.0 | 66842 | 67667 | 66978 |
| full-screen layer, 5 % covered, still | nothing redrawn | 59.0 | 9443 | 9765 | 10158 |
| full-screen layer, 5 % covered, changing | yes | 59.0 | 11649 | 12821 | 12143 |
| full-screen layer, 5 % covered, changing | no | 12.0 | 73708 | 74226 | 73908 |
| full screen, half-transparent | - | 5.9 | 153913 | 155665 | 156550 |

- The DMA-BUF times include the wait for fences and the
  `DMA_BUF_IOCTL_SYNC` calls. No fence was pending on purpose. — read from
  source
- The two columns come from different builds: the blend loops were changed in
  between (`5e61af53`), and dumb buffers were not timed again. So the
  difference is not evidence that DMA-BUFs are faster.
- In run 2 the full-screen layer that changes, with its parts named, missed 2
  refreshes in 240 frames (58.3 frames per second); in run 1 none. The cause
  was not looked into. — observed
- Buffers of another driver (GPU, video decoder, camera) were not used. They
  may be mapped with a cache, or not be mappable at all, and their times may
  differ.

Third version (blocks, and the scan limited to named parts), commit
`f20b533d`. The still and full-screen scenes are as in the second version
within 1 %.

| Scene | Redrawn parts named | Frames per second | Blend with the scan: median | 95th percentile |
| --- | --- | --- | --- | --- |
| 256x64, changing | yes | 59.0 | 2335 | 2392 |
| 256x64, changing | no | 12.0 | 66978 | 67408 |
| full-screen layer, 5 % covered, changing | yes | 59.1 | 12143 | 12918 |
| full-screen layer, 5 % covered, changing | no | 12.0 | 73908 | 74383 |

The first frame of each scene still searches the whole overlay (maximum 66 ms
and 73 ms) and is late. — inferred from the maximum and the percentile

Second version (blocks), commit `01f8d5fb`. "In memory" is the same work
between buffers in ordinary memory.

| Scene | Pixels blended | Frames per second | Blend, dumb buffers | Blend, in memory | Scan for transparent parts, in memory |
| --- | --- | --- | --- | --- | --- |
| no overlay | 0 | 60.1 | - | - | - |
| 256x64, still | 16384 | 59.1 (see below) | 1865 | 381 | 10893 |
| 256x64, changing | 16384 | 12.0 | 67017 (with the scan) | 380 | 10890 |
| full-screen layer, 5 % covered, still | 108544 | 59.1 (see below) | 10158 | 2884 | 10583 |
| full-screen layer, 5 % covered, changing | 108544 | 12.0 | 73915 (with the scan) | 2896 | 10630 |
| full screen, half-transparent | 2073600 | 6.0 | 156550 | 43209 | 3368 |

First version (single pixels), commit `5dd39e2a`.

| Scene | Frames per second | Blend, dumb buffers | Blend, in memory | Scan for transparent parts, in memory |
| --- | --- | --- | --- | --- |
| no overlay | 60.1 | - | - | - |
| 256x64, still | 56.4 (see below) | 12704 | 325 | 8307 |
| 256x64, changing | 4.3 | 230885 (with the scan) | 312 | 8686 |
| full-screen layer, 5 % covered, still | 9.9 | 82840 | 2513 | 8130 |
| full-screen layer, 5 % covered, changing | 3.3 | 291831 (with the scan) | 2500 | 8076 |
| full screen, half-transparent | 0.6 | 1554569 | 35538 | 1760 |

- The still scenes lose time in the first frame only, whose blend includes the
  scan (maximum 66 ms and 73 ms in the second version); the 95th percentile,
  1.9 ms and 10.6 ms, fits into the refresh period of 16.7 ms. — inferred from
  the maximum and the percentile
- In ordinary memory the second version is slower than the first, by 15 to 22 %
  in the blends and more in the scan: there the copies only cost. — observed

## Why

The arithmetic is not the main cost: the same code is much faster in ordinary
memory. The kernel appears to map dumb buffers of this driver without a cache,
so that each load goes to memory on its own (inferred from the times, not
checked in the kernel source). Block copies
presumably use wider loads, hence fewer (inferred).

What was left for a changing overlay was the scan of the parts that did not
change. In the third version `composition-drm` takes the redrawn parts from
the client (`draw_dumb_buffer_in`) and scans only those. "Changing" in the
tables of the first two versions is what the example now calls `-unknown`.

## Session

| Item | Value |
| --- | --- |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm --example blend_bench`, stripped |
| First version | commit `5dd39e2a`, sha256 `58b18a8d...3d1cf` |
| Second version | commit `01f8d5fb`, sha256 `5f49a120...84e4d` |
| Third version | commit `f20b533d`, sha256 `7a3ac014...fe1e0` |
| With DMA-BUFs | commit `15963eae`, sha256 `a1b85319...0741a` |
| Board | Armadillo-X2, kernel `6.12.105-0-at`, cpufreq governor `ondemand` (left as found) |
| Output | `HDMI-A-1`, 1920x1080 at 60 Hz, driver `imx-drm`, one primary plane |
| Command | `scripts/x2-session.sh --bin blend_bench -- '{dir}/blend_bench' '{card}' --profile imx8mp --frames 240`, twice; with `--dmabuf` for the DMA-BUFs |
| Time | first version 10:23 to 10:41 UTC, board freshly booted; second version 14:22 to 14:23 UTC, board up for 1 h 50 min; third version 15:02 to 15:04 UTC, board up for 2 h 30 min; DMA-BUFs 20:59 to 21:00 UTC, board up for 1 min |
| State after | `x2-display-state.sh compare`: `SAME` in all eight runs; deployed files removed |

The `missed` figures of the first version are not used here: it counted the
kernel's sequence numbers, which advanced by 2 per refresh on this driver
(239 "missed" at 60 frames per second without an overlay). The later
versions count from the time stamps: 0 without an overlay. — observed

No picture was taken: the pixels were compared in the buffer that was shown.
