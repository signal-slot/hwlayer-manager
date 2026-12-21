# Board frames

> Note, 2026-12-21: the raw logs, captures and pictures, and the superseded or internal pages, that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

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

## verdin-am62p.xcheck (35 frames)

Topology of `topologies/am62p-verdin.xcheck` (observed 2026-12-14, fresh
read-only probe of the Verdin AM62P, `fixtures/am62p-verdin-2026-12-14.probe.txt`,
kernel 6.6.138-7.6.1, Torizon OS 7.6.1, driver `tidss`, `/dev/dri/card0`;
scaling and the zpos range read from source, `docs/am62p-dss-limits-source.md`),
output 38 (LVDS-1 panel), 1024x600 @ 58.843 Hz. This is the A53 Linux path of
the AM62P; the frames are A53 portability inputs and never M3 frames (M3 is the
R5F path). 2 planes reach the output (primary 31, the lite `vidl1` pipe, and
overlay 41, the full `vid` pipe; which pipe is which is inferred from
`.vid_order`); no cursor plane. Every frame is **synthetic shape adapted from
i.MX95 M1 via `rpi5-bcm2712.xcheck` and `stm32mp257f-dk.xcheck`, observed
topology** (comment names the M1 frame), with the rectangles rebuilt from the
same fractions of the output as in `rpi4-bcm2711.xcheck` (full 1024x600, half
512x300, top 256x150, small 128x75, NV12 video 256x150; integer quotients
truncated; `combo-N-layers` at steps of W/(N+1), H/(N+1); off-screen at W+16;
partly-off-screen at W minus half a small layer). Same frame names as the DK
file, with differences: `combo-2-layers` is the largest accepted-shape combo
here, `combo-3-layers` .. `combo-7-layers` are plane-count cases on this board,
and `combo-3-layers-beyond-planes` (background plus two small layers, one layer
more than the 2 planes; its rectangles equal `combo-3-layers`') replaces
`combo-4-layers-beyond-planes` as the named plane-count case.

zpos: tidss gives both planes a writable zpos 0..1 (read from source), but the
`drm` crate types a 0..1 range as Boolean, so composition-drm (and the probe)
read zpos as fixed 0 / 1 (observed 2026-12-14; see the topology's comments).
`zpos-bg-on-top-2` uses z 1/0, inside 0..1. The three-layer `zpos-*` frames
keep three layers for the frame set: on 2 planes they are plane-count cases,
and their third z value (2) is above the plane range 0..1, as the layer z 3 of
the DK's beyond-planes frame. `zpos-sparse-3` equals `zpos-distinct-3` in z.
Plane 41 carries `scaling=up:0x100000/down:0x40000` (16x up, 4x down, read from
source); plane 31 (lite) carries none. `real` applies the first explicit
`scaling=` to every plane, so the kernel's `TEST_ONLY` is what refuses a scaled
layer on 31. No rotation property, so `combo-rotate-90` asks a transform no
plane offers. NV12 is listed on both planes (observed 2026-12-14). As in the
other board files, every layer is `blend=opaque` except the premultiplied top
layer of `alpha-pixel` and `combo-blend-premultiplied` and the coverage layer of
`combo-blend-coverage`, while tidss offers no `None` blend mode (observed
2026-12-14): see
`docs/liftoff-board-verdin-am62p-2026-12-14.md` for what that does to
libliftoff's side.

Board run: `docs/liftoff-board-verdin-am62p-2026-12-14.md` (TEST_ONLY only,
observed 2026-12-14). No fake-driver replay of this file was made.

## reterminal-cm4.xcheck (35 frames)

Topology of `topologies/bcm2711-reterminal.xcheck` (observed 2026-12-14,
fresh read-only probe of the Seeed reTerminal, CM4 / BCM2711 / HVS5, kernel
6.12.47+rpt-rpi-v8, driver `vc4` on `/dev/dri/card0`; raw probe text in
`docs/liftoff-board-reterminal-2026-12-14/probe.txt` and `probe-raw.txt`;
transforms and `max_source` read from source as in `bcm2711-rpi4.xcheck`).
The board had two active CRTCs: 102 (HDMI-A-1, 1920x1080) and 90 (DSI-1
panel, 720x1280). Both are recorded; every frame uses `output=102`. Because
the probe's `MAX_PLANES` = 16 cut runs over both outputs, it keeps primary 91,
overlays 127-248 (12) and cursor 688 for output 102 (plus 79 and 677 for
output 90), and drops the reachable overlays 259-292. CRTC 102 reaches 18
planes in the raw view. That plane view differs from the Pi 4's, so this is a
new topology file and `bcm2711-rpi4.xcheck` is unchanged. `zpos_now` is the
raw view's current value (127..248 = 1..12, cursors 17).

Frames: the 35 names of `rpi4-bcm2711.xcheck` in the same order, so
`scripts/liftoff-real-compare.py` matches them frame by frame with the Pi 4
result. Frames 0-33 carry the rectangles of `rpi5-bcm2712.xcheck` unchanged
(same 1920x1080 output; **synthetic shape adapted from i.MX95 M1, observed
topology**). Frame 34 `combo-16-layers-beyond-planes` is the Pi 4 frame
rebuilt for 1920x1080 (steps 1920/17 = 112 and 1080/17 = 63, truncated;
240x135 layers; synthetic). With 14 planes on output 102 in the cut view (13
for layers), `combo-7-layers` is an accepted-shape case and the 16-layer frame
is beyond the planes the Rust planners see. libliftoff sees all 18.

Board run: `docs/liftoff-board-reterminal-2026-12-14.md` (TEST_ONLY only,
plain mode, observed 2026-12-14). No fake-driver replay of this file was
made.

## nanopc-t6-rk3588-cluster-scaling.xcheck (11 frames) — run on a board, TEST_ONLY

The Cluster 4x scaling check of leads L-c and L-d
(`docs/liftoff-harness-leads-status.md`;
`docs/liftoff-board-nanopc-t6-2026-12-15-leads.md` §3 and §8), written
2026-12-18. Board run: a zeroed, dumb-backed AFBC frame-layer buffer passed ADDFB2 and
`TEST_ONLY` on Cluster0, and the kernel accepted up to 8x up and down scaling
on Cluster0 at `TEST_ONLY`, so it does not enforce the Cluster 4x figure there
(observed (nanopc-t6, 2026-12-18),
`../../../../docs/liftoff-board-nanopc-t6-cluster-afbc-2026-12-18.md`; only
Cluster0 was tried, a `TEST_ONLY` accept is not a picture). For `c/real/driver_real.c` only (`TEST_ONLY`); it carries
`liftoff-afbc-layers on` (`c/real/PROTOCOL-real.md`, "AFBC frame-layer
opt-in"), which the fake driver refuses as an unknown record, so this file
has no fake-driver replay.

Topology: the header and plane records of `nanopc-t6-rk3588.xcheck`
(observed 2026-12-13, fresh probe; scaling, `max_source` and `zpos_now` read
from source) unchanged except the origin line. Output 81 is the CRTC driving
HDMI-A-1 (observed). The plane records carry the per-plane scaling the Rust
side reads (Cluster 33/39/45/51 up/down `0x40000`, Esmart 57-75 `0x80000`;
read from source), so no separate `scaling=` map is needed.

Why AFBC: the Cluster planes list ARGB/XRGB only with Arm AFBC modifiers and
the Esmart planes only linear (`docs/liftoff-board-nanopc-t6-2026-12-14.md`
§3.3), so libliftoff offers an AFBC layer to Cluster planes only. Modifier
`0x0800000000000041` (AFBC 16x16 + SPARSE): listed with AR24 and XR24 on the
Cluster planes (observed 2026-12-13), picked for them by
`scripts/afbc-modifier-pick.py` from the 2026-12-13 probe fixture, and the
value of the 2026-12-15 AFBC composition-buffer run.

| Frame | Layer (one per frame, dst at 0,0 on output 81) | Label |
|---|---|---|
| `afbc-up-x1`, `afbc-up-x2`, `afbc-up-x4`, `afbc-up-x5`, `afbc-up-x8` | AFBC AR24 128x128 to 128, 256, 512, 640, 1024 square | synthetic |
| `afbc-down-x2`, `afbc-down-x4`, `afbc-down-x8` | AFBC AR24 1024x1024 to 512, 256, 128 square | synthetic |
| `afbc-down-x5` | AFBC AR24 1280x1280 to 256x256 | synthetic |
| `afbc-xr24-up-x4` | AFBC XR24 128x128 to 512x512 | synthetic |
| `linear-up-x4` | linear AR24 128x128 to 512x512 (control: Esmart only) | synthetic |

The down cases are there because the topology gives Cluster a 4x downscale
limit (read from source). 4x is the Cluster limit of the topology; 5x and 8x
lie beyond it. The Rust leg of `liftoff-crosscheck real` cannot make AFBC
buffers (`src/real.rs`, linear only), so it skips the ten AFBC frames
(`buffer-<id>-not-made`) and compares only `linear-up-x4`. This check is
about libliftoff and the kernel. `c/real/selftest.sh` checks the file's
`--dry-run` lines with and without the directive.

## Notes

- Fake-driver results (both model settings) are not a finding of this item;
  they only show that every frame parses and gets a result line.
- Source buffer sizes for the combos are derived from the harness source, not
  printed in the log; if the M1 harness changed since 2026-11-27 they could
  differ (the log's `dst` sizes of 160x100 and 640x400 match the formulas).
