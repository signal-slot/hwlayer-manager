# Overlay sizes the `--precompose` rows blend (A1-A6), read from source

Status: written 2026-12-25 from the repository at `dac627e8`. Tags: *read from source* (file cited), *observed
2026-12-24* (the Armadillo-X2 run of
[`board-regression-armadillo-x2-precompose-2026-12-24.md`](board-regression-armadillo-x2-precompose-2026-12-24.md) and
its directory `board-regression/armadillo-x2-precompose-2026-12-24/`, read only), *inferred*. Nothing was run for
this page. It feeds the 60 Hz question of §9 of `precomposition-design.md` (16.7 ms per frame at 60 Hz).

## 1. Result

Every row A1-A6 blends **one overlay: layer 1, opaque, XRGB8888, `BlendMode::Opaque`, size (w/2) x (h/2), placed at
(w/4, h/4), into layer 0** (the full-screen bottom buffer). At 1920x1080 that is **960x540 = 518400 covered pixels per
blended frame**. There is no premultiplied or translucent overlay in any `--precompose` row and no layer above 1.
The X2's per-frame counts equal this exactly in all rows.

## 2. Table (1920x1080 output)

| row | scenario, harness code | overlay above layer 0 | alpha mode | covered pixels per frame (1920x1080) | blends per row | source |
| --- | --- | --- | --- | --- | --- | --- |
| A1 startup | `two_planes` | layer 1, 960x540 at (480, 270), red with yellow 8 px frame | opaque, XRGB8888 | 518400 | 1 | `scenarios.rs` `two_planes` (`top_size = Size::new(w/2, h/2)`, `at(w/4, h/4, ..)`, `XRGB`); board-scenarios.md §6.3 A1 (layer 1 into mask {1}) |
| A2 steady state | `rotate` | layer 1, 960x540 at (480, 270), red with a 32 px white bar swept every frame (K buffers) | opaque, XRGB8888 | 518400 | one per frame, N = frames (default 600; the X2 run used 4800) | `scenarios.rs` `rotate` (`top_size`, `top_at`, `sizes`, `formats = [XRGB, XRGB]`); board-scenarios.md §6.3 A2 |
| A3 stop / restart | `two_planes` again | as A1 | opaque | 518400 | 1 per run (TERM, restart after TERM, restart after KILL; KILL commits one blend) | same as A1; §6.3 A3 |
| A4 lease loss | `revoke` | layer 1, 960x540 at (480, 270), red with a 32 px white bar (K buffers) | opaque, XRGB8888 | 518400 | one per frame until the revoke (a blend after the blend of the last frame is allowed, §6.4) | `scenarios.rs` `revoke` (`top_size`, `layers_for`, `XRGB`) |
| A5 modeset | `modeset` -> `commit_for` | layer 1, `(w/2) x (h/2)` of the current mode, at (w/4, h/4), red with yellow frame, new buffers after the switch | opaque, XRGB8888 | 518400 on each of the two 1920x1080 modes the X2 used (60 and 50 Hz); other modes: see §3 | one per commit (many per phase, see §4) | `scenarios.rs` `commit_for` (`top_size = Size::new(w/2, h/2)`, `XRGB`); `modeset` calls it per phase |
| A6 recovery | `recovery` -> `commit_for` and `offer` | layer 1, `(w/2) x (h/2)` at (w/4, h/4): red/yellow frame before, `RECOVERED` yellow rectangle with blue frame after | opaque, XRGB8888 | 518400 | one per commit, in both engine runs | `scenarios.rs` `recovery` (`top_size` at line 2223), `commit_for`, `offer` (line 2092) |

Alpha: in all rows the layer is built with `Layer::new(..)`, whose default is `BlendMode::Opaque` with full plane alpha, and
the buffers are XRGB8888 (`scenarios.rs`: "Opaque pictures are drawn in a format without alpha ... `ARGB` is only for the layers
that test pixel alpha or blend modes", used by `zorder-alpha` and `modes`, not by A1-A6). So the blend is a copy of the
source rectangle (read from source: `precompose.rs` `Kind::Opaque` doc "what rows A1-A6 compose (a copy)"). No coverage map
is built for it (`blend_once`: opaque returns before the map). — read from source.

## 3. Scaling with the output size

Covered pixels = `(w/2) * (h/2)` with integer division, always one quarter of the output (read from source, the `top_size`
lines above). The overlay is not clipped, since it lies inside the output.

| output | overlay | covered pixels |
| --- | --- | --- |
| 1920x1080 | 960x540 | 518400 |
| 1280x720 | 640x360 | 230400 |
| 3840x2160 | 1920x1080 | 2073600 |
| 1024x600 | 512x300 | 153600 |
| 800x480 | 400x240 | 96000 |
| w x h (any) | (w/2) x (h/2) | about w*h/4 |

Rows other than 1920x1080 are computed from the formula (inferred: the formula is read from source, the sizes are my arithmetic).
The X2's modes in the run were 1920x1080@60 and 1920x1080@50 only (observed 2026-12-24; A5 line of its page), so the count did not change in A5.

## 4. Check against the X2 counts (observed 2026-12-24)

Pixels per blend = the `composed N (layer 1 into layer 0, P pixels)` total divided by N, from each row's `result.txt`
(`board-regression/armadillo-x2-precompose-2026-12-24/A*/result.txt`):

| row | observed N | observed P (total) | P / N | read from source | match |
| --- | --- | --- | --- | --- | --- |
| A1 (master, kernel-lease) | 1 each | 518400 each | 518400 | 518400 | yes |
| A2 | 4800 | 2488320000 | 518400 | 518400 | yes |
| A3 (TERM, KILL, two restarts) | 1 each | 518400 each | 518400 | 518400 | yes |
| A4 | 83 | 43027200 | 518400 | 518400 | yes |
| A5 | 580 | 300672000 | 518400 | 518400 | yes |
| A6 | 1200 | 622080000 | 518400 | 518400 | yes |

All divisions are exact. The harness counts the pixels `composition-blend` reports as written (`precompose.rs`:
`pixels: u64::from(pixels)` per blend); an opaque 960x540 overlay writes every one of its pixels, so written equals covered. The
observed counts confirm the source reading: size 960x540, opaque, one blend per commit, no second overlay.

## 5. Nearest `precompose-bench` case per row

The bench cases are overlay sizes 64x64, 256x256, 1920x120, 1920x1080 times kinds `opaque`, `premul100`, `premul25`
(`precompose.rs`: `BENCH_SIZES`, `Kind`). The kind of every row is **`opaque`** (XRGB8888, `Opaque`, a copy).
The bench has no 960x540 case. Pixel counts of the bench's opaque cases: 4096, 65536, 230400, 2073600.

| row | covered pixels | nearest proxy by kind and size | why / caveat |
| --- | --- | --- | --- |
| A1-A6 (all identical, 518400) | 518400 | **1920x1080 opaque** (2073600 covered, 4.0x the pixels): the nearest case at or above the row, so it bounds the row's cost from above; scale its time by 1/4 | The cost per covered pixel was linear from 64x64 to 1920x1080 on the X2 (observed 2026-12-24: 235-237 ns per pixel), so the row's time is read as the 1920x1080 opaque time / 4. Below: **1920x120 opaque** (230400, 0.44x) and **256x256 opaque** (65536, 0.13x) bracket it from underneath, so the row lies between 1920x120 opaque x 2.25 and 1920x1080 opaque / 4 |
| (same rows, wrong-kind coincidence) | 518400 | `1920x1080 premul25` also covers exactly 518400 pixels | **not a proxy**: it is a translucent premultiplied blend with a coverage map rebuilt over the whole 1920x1080 source, which costs 567 ns per covered pixel on the X2 against about 237 for opaque (observed 2026-12-24). Use it only as a different-kind upper bound, never as the A1-A6 cost |

Check against the X2 rows' own `blend_us` (observed 2026-12-24): the rows' 960x540 opaque blends took a median 123.7-124.3 ms
(238.7-240.8 ns per pixel); the 1920x1080 opaque bench case took 491.5 ms / 4 = 122.9 ms for the same pixel count. The proxy
reads within about 1 % of the row. (Both numbers are from the X2 page; the 1 % is my arithmetic.)

## 6. What this does and does not give the 60 Hz question

- The covered pixel count to test against 16.7 ms is **518400 per frame at 1920x1080 for every row** (one overlay, opaque). A2
  and A4 blend once per frame; A1, A3, A5, A6 commit one frame per phase but the harness re-commits (A5, A6: hundreds of commits
  per run, observed 2026-12-24), each blending afresh.
- Per-frame blend time follows from a per-pixel cost per board and per path (heap or mapped). **Not measured here**; the
  X2 numbers are only that board's (observed 2026-12-24, about 123 ms for 518400 pixels, so about 7x the 16.7 ms; inferred
  from them, the A53 mapped path does not fit at 1920x1080, and the other boards are not measured).
- A scene with a smaller overlay scales linearly with its covered pixels (the overlay row of §3 is the scaling to use).
- Not covered: rows outside A1-A6 (`zorder-alpha` and the modes-style scenarios use ARGB, translucent or smaller layers (`scenarios.rs` lines 441-860), but
  they have no `--precompose` variant in board-scenarios.md §6 and are not read here); a premultiplied overlay would apply
  only if a later scenario uses one, and then the `premul100` cases (cost about 4 % above opaque on the X2) and `premul25` apply.
- This page does not claim M1, M2 or M3: a flattened frame is not hardware composition.

## 7. For the items that use this page

- Use 518400 pixels (1920x1080) and kind `opaque` for A1-A6; scale with `(w/2)*(h/2)` for other outputs.
- The bench lacks a 960x540 case; `--sizes 960x540` is accepted by the bench (`--sizes <WxH,...>`, `precompose.rs` help text)
  and would measure the row size directly, if a board item wants an exact proxy (suggestion, not done here).
