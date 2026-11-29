# wp0-later-synthetic

`wp0-later-synthetic.py` draws synthetic 640x480 pictures (binary PPM, standard
library only) of the three SoW WP0 "Later" scenes, to self-test
`camera-check.py` and its expectation files. `wp0-later-synthetic.test.sh`
draws good and deliberately wrong pictures and runs `camera-check.py` with the
expectations in `testdata/wp0-later-synthetic/`: good must pass, wrong must
fail. Run `bash scripts/wp0-later-synthetic.test.sh`. Synthetic pictures are
test fixtures, never hardware observations; they do not show that any board
behaves as drawn.

    wp0-later-synthetic.py OUT.ppm --scene S [--variant V] [--step T] [--mode WxH]

## Colours

From `tools/drm-harness/src/draw.rs` (`colour::`): BLUE 0,32,128; RED
224,16,16; GREEN 16,192,16; WHITE; GREY 96,96,96; YELLOW 240,224,0;
`RED_HALF_PREMULTIPLIED` is alpha 0x80 with premultiplied 112,8,8, blended
source-over. The video layer goes through limited-range BT.601 YCbCr and back
(as `ltdc-picture-synthetic.py --nv12`). The panel is black outside layers.

## Geometry (fractions of the mode; pixels at 640x480)

| Scene | Layers, bottom to top |
|---|---|
| `video-ui` good | video 40,40-600,440 (left half green, right half yellow); UI band bottom quarter, blue; UI patch 80,100-280,220 red at half alpha over the video |
| `video-ui` `ui-under-video` | wrong: UI band and patch first, video on top (hidden where they overlap the video) |
| `priority-hold` | application rectangle, then the priority rectangle 16,16-112,112 yellow. `before`: blue app 160,200-320,320; `after`: red app 360,260-520,380 |
| `priority-hold` `priority-missing` | wrong: no priority rectangle |
| `producer-crash` `stale` | plane 80,60-560,420 green with a white band at x 192-224 (last frame kept), blue UI strip on top |
| `producer-crash` `fallback` | plane grey (fallback), strip |
| `producer-crash` `recovered` | plane green, white band at x 448-480 (new frame), strip |
| `producer-crash` `plane-gone` | wrong: only the strip, plane lost |

Expectations (one per file in `testdata/wp0-later-synthetic/`): `video-ui`
(single picture); `priority-hold` (before, `--compare` after: priority same,
app moved); `producer-crash-stale` / `producer-crash-fallback` (stale or
fallback picture, `--compare` the recovered one). Wrong cases tested: UI under
video, priority missing (both pictures, or after only), not recovered (second
picture equals the first), plane gone, and fallback judged as stale.

These are this tool's conventions for the scenes, not the output of the
harness scenarios (a separate item); adjust geometry and expectations if the
harness draws differently.
