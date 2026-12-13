# Board frames

Frame files for the real-device cross-check (`docs/wp5-04-crosscheck-plan.md`
section 3.3, section 5 item 2). They are `xcheck 1` files like
`frames/section7/*`: topology, buffers, frames. No frame was taken on a board
for these files; each frame carries a comment naming where its numbers come
from. They give no hardware claim. `tests/input_files.rs` walks `frames/`
recursively, so every file is parsed and round-tripped by `cargo test`.

Replay with the fake driver (from `tools/liftoff-crosscheck/`, after
`build-liftoff.sh`):

```sh
cargo run -- run frames/board/imx95-m1.xcheck --driver <driver>
cargo run -- run frames/board/rpi5-bcm2712.xcheck --driver <driver>
cargo run -- run frames/board/rpi4-bcm2711.xcheck --driver <driver>
cargo run -- run frames/board/stm32mp257f-dk.xcheck --driver <driver>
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

## rpi4-bcm2711.xcheck (35 frames)

Topology of `topologies/bcm2711-rpi4.xcheck` (observed 2026-12-03 recorded
topology from `docs/linux-board-scenarios-rpi4-2026-12-03.md` and its `A1/`
raw logs; constraints source-tagged), 1080x1080, same fractions of the output.
16 planes reach the output (primary 89, overlays 125-268, cursor 686) — the
probe's cut view, which `MAX_PLANES` = 16 holds exactly, so no plane is dropped.
Every frame is **synthetic shape adapted from i.MX95 M1 via
`rpi5-bcm2712.xcheck`, observed topology** (comment names the M1 frame), except
`two-planes` and `rotate`, which also carry the rectangles this board's own A1
run assigned (`A1/master.log` lines 21-22, observed 2026-12-03). Same frame
names as above, with differences: `combo-7-layers` is an accepted case here
(16 planes on the output), and `combo-16-layers-beyond-planes` replaces
`combo-14-layers-beyond-planes` as the plane-count case — 16 layers is one more
than the 15 planes usable for layers once the cursor is set aside (cross-check
v1 exercises no cursor plane); a 17-layer frame cannot be written (the format
refuses a 17th layer, `MAX_LAYERS` = 16) and the harness builds its own
beyond-planes combo only when `plane_count < MAX_LAYERS`, which a 16-plane
output never is. zpos frames use overlay values 1..17 (primary zpos is fixed 0).
The square output makes several rectangles square (small = 135x135, top =
270x270, so `combo-rotate-90`'s turned size equals its source), and the move
span 810 does not divide by 4, so the quarter points take the harness's
truncated integer quotient (top_x 0/202/405/607).

Fake-driver replay, 2026-12-08: after `build-liftoff.sh`,
`cargo run -- run frames/board/rpi4-bcm2711.xcheck --driver <driver>` ran to
completion. All 35 frames parsed and got a result line under both model
settings (`model=structural` and `model=full`) — 70 result lines; 7 model /
libliftoff divergences printed. Per the Notes below these are not a finding of
this item; they only show that every frame parses and gets a result line. The
expected per-frame verdicts on real BCM2711 hardware are predicted, from source,
in `docs/liftoff-board-expect-bcm2711-source.md`; the replay is host evidence
and is not compared to that prediction as a hardware result.

## stm32mp257f-dk.xcheck (35 frames)

Topology of `topologies/stm32mp257f-dk.xcheck` (observed 2026-12-13, fresh
read-only probe of the board, `fixtures/stm32mp257f-dk-2026-12-13.probe.txt`,
kernel 6.6.129, driver `stm`, `/dev/dri/card0`; scaling and transforms read
from source, `docs/stm32mp257-ltdc-source-full.md` and
`docs/stm32mp257-ltdc-transform-source.md`, as in `topologies/stm32mp257.xcheck`),
output 41 (HDMI-A connector behind the ADV7535 bridge), 1920x1080 @ 60 Hz, so
the rectangles are those of the rpi5 file unchanged. 3 planes reach the output
(primary 34, overlays 42 and 49; the probe's `KEPT` line has
`dropped_reachable=-`, so no plane is dropped for `MAX_PLANES`); no cursor
plane. Every frame is **synthetic shape adapted from i.MX95 M1 via
`rpi5-bcm2712.xcheck`, observed topology** (comment names the M1 frame). Same
frame names as the rpi5 file, with differences: `combo-3-layers` is the largest
accepted-shape combo here, `combo-4-layers` .. `combo-7-layers` keep their rpi5
names and shapes but are plane-count cases on this board, and
`combo-4-layers-beyond-planes` (background plus three small layers, one layer
more than the 3 planes) replaces `combo-14-layers-beyond-planes` as the named
plane-count case. Every plane has a writable zpos 0..2 (primary included), so
the zpos frames use layer z inside 0..2: `zpos-distinct-3` 0/1/2,
`zpos-inverted-3` 2/1/0, `zpos-bg-on-top-2` 1/0, and `zpos-sparse-3` 0/1/2 —
three distinct values in 0..2 leave no gap, so it equals `zpos-distinct-3` in
z (bottom at the range minimum, top at the maximum) and is kept for the
frame-set name. NV12 is listed on plane 42 only. `combo-rotate-90` is a
TEST_ONLY frame: plane 34 advertises rot90, but a committed 90/270 on this board
reaches a null dereference (no `rotation-memory`; read from source / inferred,
`docs/stm32mp257-plane34-rotation-defect.md`).

Fake-driver replay, 2026-12-13: after `build-liftoff.sh` (libliftoff
c4226a79), `cargo run -- run frames/board/stm32mp257f-dk.xcheck --driver <driver>`
ran to completion. All 35 frames parsed and got a result line under both model
settings — 70 result lines. `model=structural`: both-reject 9,
invalid-assignment(core) 26; `model=full`: both-reject 9,
core-error(BackendRejected) 26. The 9 both-reject frames are
`combo-4-layers` .. `combo-7-layers`, `combo-4-layers-beyond-planes`,
`combo-argb-opaque`, `combo-blend-coverage`, `combo-downscale-2x` and
`combo-unsupported-format-HWLX`. The 26 others all carry an `opaque` layer
while the recorded planes list only `premul` blend (no `pixel blend mode`
property; the probe's `[premultiplied]` is composition-drm's fill-in), so the
fake driver places no opaque layer and core's structural model accepts what its
full model refuses; this is the topology's recorded blend list showing through,
the lead `L1-opaque-blend-without-blend-property` of
`docs/liftoff-crosscheck-rerun-2026-11-29.md`, not a new finding of this item.
Host evidence only; the real-kernel verdicts are predicted in
`docs/liftoff-board-expect-stm32mp257-source.md` and settled by the board run.

## Notes

- Fake-driver results (both model settings) are not a finding of this item;
  they only show that every frame parses and gets a result line.
- Source buffer sizes for the combos are derived from the harness source, not
  printed in the log; if the M1 harness changed since 2026-11-27 they could
  differ (the log's `dst` sizes of 160x100 and 640x400 match the formulas).
