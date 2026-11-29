# Board frames

Frame files for the real-device cross-check (`docs/wp5-04-crosscheck-plan.md`
section 3.3, section 5 item 2). They are `xcheck 1` files like
`frames/section7/*`: topology, buffers, frames. No frame was taken on a board
for these files; each frame carries a comment naming where its numbers come
from. They give no hardware claim. `tests/input_files.rs` walks `frames/`
recursively, so both files are parsed and round-tripped by `cargo test`.

Replay with the fake driver (from `tools/liftoff-crosscheck/`, after
`build-liftoff.sh`):

```sh
cargo run -- run frames/board/imx95-m1.xcheck --driver <driver>
cargo run -- run frames/board/rpi5-bcm2712.xcheck --driver <driver>
```

Labels used in the frame comments:

- **observed shape**: rectangles, alpha, blend and format imitate the named
  line of an i.MX95 M1 log (`docs/m1-imx95/logs/`, run of 2026-11-27).
- **source-shape**: a value the logs do not print (source buffer size, the
  `move` rectangle's size and y) taken from the scenario code that produced the
  log, `tools/drm-harness/src/scenarios.rs` (fractions of the output: small =
  w/8 x h/8, top = w/4 x h/4, half = w/2 x h/2, video = w/4 x h/4 rounded to even).
- **synthetic**: assumed (the `zpos-*` frames; the RPi5 shapes).

## imx95-m1.xcheck (34 frames)

Topology copied unchanged from `topologies/imx95-observed.xcheck`, origin line
kept (observed 2026-11-28; CRTCs 39/50, only 39 has an output line; planes 31,
42, 51-83). 1280x800.

| Frame | Source | Label |
|---|---|---|
| `two-planes` | two-planes.log 18-19 | observed shape |
| `rotate` | rotate-b3.log 18-19 (buffer rotation, not a transform) | observed shape |
| `move-0`, `move-900`, `move-1800`, `move-2700` | move.log 18, 918, 1818, 2718 (top_x 0/240/480/720) | observed shape; size and y source-shape |
| `a-over-b`, `b-over-a` | zorder-alpha.log 18-19, 24-25 | observed shape |
| `alpha-plane`, `alpha-pixel` | zorder-alpha.log 30-31, 36-37 | observed shape |
| `combo-1-layer-full`, `combo-2-layers` .. `combo-6-layers` | combos.log 17-22 | observed shape |
| `combo-1-layer-partial`, `combo-plane-alpha-50`, `combo-argb-opaque`, `combo-blend-premultiplied`, `combo-blend-coverage`, `combo-upscale-2x`, `combo-off-screen`, `combo-partly-off-screen`, `combo-nv12`, `combo-nv12-upscale-2x` | combos.log 24-29, 32-35 | observed shape; the 16 accepted M1 cases with the six above |
| `combo-7-layers-beyond-planes`, `combo-downscale-2x`, `combo-rotate-90`, `combo-unsupported-format-HWLX` | combos.log 23, 30, 31, 36 | observed shape; the 4 cases M1's planner refused |
| `zpos-distinct-3`, `zpos-inverted-3`, `zpos-sparse-3`, `zpos-bg-on-top-2` | none | synthetic: distinct z per layer, for the zpos-writability question (plan section 5 item 1) |

The 16 accepted cases are the 20 `combo` lines of combos.log minus the 4 above.
`combo-off-screen` is accepted in M1 with one plane (layer 1 gets none).

## rpi5-bcm2712.xcheck (35 frames)

Topology of `topologies/bcm2712.xcheck` (observed 2026-11-28 recorded
topology, constraints source-tagged), 1920x1080, same fractions of the output.
Every frame is **synthetic shape adapted from i.MX95 M1, observed topology**
(comment names the M1 frame). Same frame names as above, with differences:
`combo-7-layers` is an accepted case here (13 planes on the output), and
`combo-14-layers-beyond-planes` replaces the plane-count refusal. zpos frames
use overlay values 1..17 (primary zpos is fixed 0).

## Notes

- Fake-driver results (both model settings) are not a finding of this item;
  they only show that every frame parses and gets a result line.
- Source buffer sizes for the combos are derived from the harness source, not
  printed in the log; if the M1 harness changed since 2026-11-27 they could
  differ (the log's `dst` sizes of 160x100 and 640x400 match the formulas).
