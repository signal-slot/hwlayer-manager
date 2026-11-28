# Does scenario-expect.py fit the eight AM62P scenes? (desk study)

Date: 2026-11-29. **Everything here is read from source**: `scripts/scenario-expect.py`, `scripts/scenario-expect-README.md` and the scene table in `docs/board-test-am62p-r5f.md`. The script was not run on images (`--help` is not an option: the script exits 2 with `unknown argument --help`). No hardware claim is made.

## What the script is, from its source

- **Inputs.** Command-line options only, no expectations file: `--scenario NAME` (required, one of `combos two-planes zorder-alpha move rotate revoke stop modeset recovery`, the scenarios of `tools/drm-harness`), `--step`, `--after`, `--phase`, `--modeset-compare`, `--width/--height` (default 1920x1080, only move margins), `--rotation` (0/90/180/270), `--tolerance`, `--threshold`, `--panel full|auto|corners` with `--corners x,y,...` (eight fractions TL,TR,BR,BL), and `--list`.
- **Expectations it can state.** Per-region flat colours: a region is a panel-normalised rectangle `[u0,v0,u1,v1]` with an `expect` RGB and a global `tolerance`. The colours and rectangles are hard-coded from the drm-harness sources (blue/red two-plane layout, z-order and alpha steps, checkerboard, bars, a green/yellow recovery picture). It can also state `compare` entries per region: `same` (combos) or `changed` (stop, modeset) against a second photograph, with a `threshold`. There is no option to give its own colour, rectangle or layout.
- **Output.** A camera-check EXPECT JSON on stdout (`rotation`, `panel`, `tolerance`, `regions`, optionally `compare`), judged afterwards with `camera-check.py PICTURE EXPECT.json [--compare PICTURE2]`. Exit status 0 = ok, 2 = input error (message on stderr). The script itself looks at no image.

## The eight scenes

| # | Scene | What should show | Expressible? | Reason |
| --- | --- | --- | --- | --- |
| 1 | `safety-only` | red everywhere | no | No built-in picture is all red; colours cannot be passed in. Hand-written JSON works (below), but then the script is not used. |
| 2 | `app-under-safety` | blue, red rectangle on the left | no | `two-planes` is blue with a red rectangle in the **middle** (u 0.35..0.65); the AM62P rectangle is a third wide at the left. Wrong layout. |
| 3 | `app-replaced` | green, red rectangle on the left | no | Green and red exist, but not in this layout (`recovery` has green/yellow in the middle). |
| 4 | `safety-flipped` | green, red rectangle on the right | no | Same: no rectangle on the right. |
| 5 | `app-off` | black background, red rectangle on the right | no | Black plus red on the right is not a built-in picture. |
| 6 | `refused-no-safety` | unchanged from 5 | partly | `--scenario combos` writes `compare same` on centre and four corner probes. The probes (u 0.82..0.92, v 0.08..0.18 and the like) lie outside the rectangle of scene 5 (u about 0.58..0.92, v 0.25..0.75), so the rectangle itself is not compared. |
| 7 | `refused-blank` | unchanged from 5 | partly | As scene 6. |
| 8 | `refused-foreign-safety` | unchanged from 5 | partly | As scene 6. |

(Rectangle geometry for scenes 5 to 8 is from the doc's text: a third of the width, half the height, centred vertically, 1/12 of the width from the edge.)

## Input the board session must prepare

No expectations file is needed for scenes 6 to 8: the generated JSON is the file. Photograph 5 is the reference, photograph 6 (7, 8) the one judged. A minimal use, with the corners of the panel in the camera image (fractions TL,TR,BR,BL; the values here are placeholders to be measured):

```
python3 scripts/scenario-expect.py --scenario combos --rotation 180 \
    --panel corners --corners 0.1,0.1,0.9,0.1,0.9,0.9,0.1,0.9 > e6.json
python3 scripts/camera-check.py scene6.jpg e6.json --compare scene5.jpg
```

For scene 1, the format that the script emits can be written by hand (fields as in `build()`; whether camera-check accepts exactly this was not checked here):

```json
{"rotation": 180,
 "panel": {"corners": [[0.1,0.1],[0.9,0.1],[0.9,0.9],[0.1,0.9]], "unit": "frac"},
 "tolerance": 40,
 "regions": [{"name": "red everywhere", "rect": [0.2, 0.2, 0.8, 0.8], "expect": [224, 16, 16]}]}
```

The red value is the harness's `RED`, not the AM62P's: the board's own colour comes from `scenes.c` and the camera shifts it.

## Verdict

- **Use scenario-expect.py for scenes 6, 7, 8 only**, as a "background unchanged from scene 5" check (`--scenario combos`, with `--compare` against photograph 5). It does not look at the red rectangle, so `camera-check.py` with an AM62P-specific EXPECT still has to judge that the rectangle did not move.
- **Use only camera-check.py (with its own AM62P EXPECT) for scenes 1 to 5.** The script has no way to state their colours or the left/right rectangle.
- Extending the script (colour and rectangle options) would be the only way to cover 1 to 5 with it; that is outside this study.
