# x2-scenarios-expect

States the picture a KVM capture should show for each SoW §10 scene A1-A6
([`docs/board-scenarios.md`](../docs/board-scenarios.md),
[`docs/linux-board-scenarios.md`](../docs/linux-board-scenarios.md)) on a
target with one full-screen primary plane per CRTC, no overlay and no scaling
(the Armadillo-X2, i.MX8M Plus LCDIFv3). It writes the expectation in the
format [`camera-check.py`](camera-check-README.md) takes, so a session can
compare captures mechanically. Python 3, standard library only. No board.

**The output is an expectation, not a measurement.** No KVM frame of the X2
has been judged with it.

## Usage

```
python3 -I scripts/x2-scenarios-expect.py [--row A1,A2,...] [--out DIR] [--json]
        [--width W] [--height H] [--rotation N] [--tolerance N]
python3 -I scripts/x2-scenarios-expect.py --list
sh scripts/x2-scenarios-expect.test.sh
python3 scripts/camera-check.py FRAME DIR/expect-A1-master.json --panel full --rotation 0
```

Without `--out` it prints a table. `--out DIR` also writes
`DIR/expect-<ROW>-<phase>.json` for each phase that has colours (rotation 0,
the full frame as the panel, tolerance 40; 48 for the moving bars at 1920 wide).
`--json` prints every phase, with the EXPECT body of the composed ones.
`--width`/`--height` (default 1920x1080) only matter for the bar tolerance and
the margins; regions are fractions of the frame.

## What each phase is

| Row | Phase | Kind | Picture |
| --- | --- | --- | --- |
| A1 | master, kernel-lease | composed | `two-planes`: blue bottom layer, red rectangle in the middle |
| A2 | hold | composed | `rotate`: blue and red with one moving white bar in each layer; wide regions |
| A3 | hold, restart | composed | `two-planes` as A1 |
| A3 | post-stop | unknown | what the screen shows after the harness exits is not in the harness source |
| A4 | revoke | not-expressible | `revoke()` requires two buffers scanning before the revoke; composition leaves one |
| A5 | before | composed | `two-planes` on the original mode |
| A5 | after | unknown | `modeset()` is BLOCKED on a one-mode connector; the X2 sink's modes are not in the source |
| A6 | before | composed | `two-planes` (blue, red) |
| A6 | after | composed | the recovered run: green bottom layer, yellow rectangle (differs from before) |

*Composed* means the harness commits two layers and the planner must compose
them into the primary's single buffer
([`docs/imx8mp-route3-precomposition.md`](../docs/imx8mp-route3-precomposition.md)).
The layers are opaque, unscaled and drawn 1:1, so the final picture is the one
two planes would make (inferred). Colours and rectangles are those of
[`scenario-expect.py`](scenario-expect-README.md), read from
`tools/drm-harness/src` (`draw.rs`, `scenarios.rs`); this script imports them,
so the two cannot drift. Nothing in the harness source says what an *unknown*
phase shows, and none is guessed. A phase with a reason in the output is not to
be run as a pass/fail picture check.

## Caveats

- The harness has no composition path today (inferred: no composition code
  under `tools/drm-harness/src`; the `--profile imx8mp` item is separate). On
  the X2 its log checks (`check_distinct_and_order`: one plane per layer) may
  fail, or a run may stop before it commits, while the picture is the composed
  one. Record the picture verdict and the log verdict apart; a row whose logs
  fail is FAIL whatever the picture shows.
- A KVM frame runs behind the HDMI output (about 20-25 s on another board);
  credit a frame to a run by what it shows. A moving-bar phase (A2) is only
  checked for the static colours; use two frames and `--compare` for movement.
- Tolerance and colours are unmeasured on this KVM; calibrate first as
  `camera-check-README.md` says.
- Exit status: 0 ok, 2 input error.

## Checked against the 2026-11-30 X2 results

The expectations were checked against the two results of the 2026-11-30 X2
board session in [`docs/imx8mp-x2-board.md`](../docs/imx8mp-x2-board.md)
(search "observed 2026-11-30"; criterion in
[`docs/imx8mp-x2-alpha-check.md`](../docs/imx8mp-x2-alpha-check.md)). Nothing
in them contradicts the script, so no expectation changed:

- **AR24/AB24 alpha does not change the HDMI picture** (alpha 0x00 to 0xff
  show the stored colour, as XR24; observed 2026-11-30). The expected pictures
  assume no alpha either: every A1-A6 scene draws its layers in XRGB8888 and
  opaque (`two-planes`, `rotate`, `revoke`, `recovery` in
  `tools/drm-harness/src/scenarios.rs`; read from source). The scenes that use
  ARGB8888 or plane alpha (`zorder-alpha`, `combos`) are not A1-A6 rows and
  have no expectation here. A translucent layer on this primary would show
  opaque, so such a scene would need software composition first (inferred).
- **A pitch change needs `ALLOW_MODESET`** (refused with `EINVAL` without it,
  accepted with it, in `TEST_ONLY` and in a real commit; observed 2026-11-30).
  No A1-A6 scene changes the pitch of a live buffer: A5 changes the mode,
  which is a modeset anyway (and is *unknown* here for other reasons), and the
  other rows keep one size (inferred from the harness source).

Both are board results; this script still holds expectations, not
measurements.
