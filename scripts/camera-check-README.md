# camera-check

Host checker for camera pictures of a panel showing the two-plane test patterns
(SoW M1 condition 3: two hardware planes visible at once, z-order, alpha).
Python 3, standard library only. Pillow is used to decode if installed (any
format); without it 8-bit PNG, binary PPM (P6) and baseline JPEG (through
`jpeg_decode.py` in this directory) load, and anything else stops with an error
telling you to install Pillow or convert to PNG. No network.

```
python3 scripts/camera-check.py PICTURE EXPECT.json [--compare PICTURE2] [--rotation N] [--json]
python3 scripts/camera-check.py --self-test
```

Exit status: 0 = `VERDICT: PASS`, 1 = `VERDICT: FAIL`, 2 = usage or input error.
The self-test builds synthetic pictures in memory (including the 180-degree
rotation) and prints `PASS`.

## What it does

1. Rotates the picture clockwise by `rotation` (default 180, the board camera's
   picture is upside down). `--rotation` overrides the file.
2. Finds the panel: `"panel": "auto"` (default) takes the bright area, i.e. pixels
   above the midpoint of the darkest and brightest luminance, and uses its extreme
   points along the diagonals as TL, TR, BR, BL. Or give the corners explicitly.
   **Corners are in the rotated (upright) picture**, order TL, TR, BR, BL, in pixels
   (`"unit": "px"`, default) or as fractions 0..1 of the picture (`"unit": "frac"`).
   Auto detection needs a dark surround and a panel whose *background is lit*
   (brighter than the midpoint of darkest and brightest pixel). With a black panel
   background, or patterns with black or dark areas at the panel edge, it finds the
   plane union instead of the panel: use explicit corners. All examples below do,
   with pixel corners of the 260x140 synthetic picture the self-test uses; replace
   them by the panel corners read from your picture (after rotation).
   `"panel": "full"` (or `--panel full` on the command line, which overrides the
   file) takes the picture's own corners after rotation, the same as explicit corners
   `[[0, 0], [w-1, 0], [w-1, h-1], [0, h-1]]`. It is meant for KVM (HDMI capture)
   pictures, which show the whole screen edge to edge with no surround, and
   rotation 0 (`"rotation": 0` or `--rotation 0`; the default is 180 for the board
   camera). `--panel auto` forces auto detection.
3. For each region (`rect` = `[u0, v0, u1, v1]` in panel-normalised coordinates,
   u right, v down, 0..1) it averages a 16x16 grid of samples and prints the mean
   colour, the Euclidean RGB distance to `expect` and PASS/FAIL (`tolerance`,
   default 40 from the top level, overridable per region). With `"stat":
   "median"` (see [Region statistic](#region-statistic)) it takes the
   per-channel median of the same grid instead of the mean.
4. With `--compare PICTURE2` the same regions are measured in both pictures and
   each `compare` entry asserts `"expect": "changed"` (distance >= `threshold`) or
   `"same"` (distance < `threshold`), default threshold 30. Optional
   `regions_after` are checked against expected colours in the second picture.
   The camera must not move between the two pictures; the second picture is always
   measured with the corners found in the first (auto detection runs on the first
   picture only).

### Absent colours

An optional top-level `"absent"` list asserts that a colour must **not** appear
(e.g. a stale frame's magenta after a cache flush). Entry fields:
`colour` `[r,g,b]`; exactly one of `region` (name of a region above, whose
`rect` is used) or `rect` `[u0,v0,u1,v1]` (with optional `name` for the report);
`tolerance` (RGB distance counting a sample as that colour, default the top-level
tolerance); `threshold` (maximum matching fraction of a 32x32 sample grid,
default 0.02: PASS only if the fraction is below it); `picture` `"a"` (default)
or `"b"` (second picture, needs `--compare`). A file with only `absent` entries
is valid. Files without the key behave exactly as before. Report line:
`PASS absent NAME colour (...) fraction 0.000 threshold 0.020 tol 40.0`.

```
{"absent": [{"colour": [255, 0, 255], "region": "last_frame"}]}
```
(Not one of the numbered examples; the self-test counts four JSON blocks.)

### Region statistic

An optional `"stat"` key, at the top level or per region (the region's wins),
names the statistic taken over the region's 16x16 sample grid: `"mean"` (the
default) or `"median"` (per channel: the median of the 256 red values, of the
256 green and of the 256 blue). The distance to `expect`, the tolerance and
the verdict rule are the same for both. Any other value is an input error
(exit 2). Files without the key judge exactly as before: same report, same
`--json`. A region judged by the median ends its report line with
` stat median` and its `--json` entry has `"stat": "median"`; mean lines and
entries carry nothing new. The statistic also applies to the region's colour
in `compare` and to `regions_after`.

The median is for a picture with a small moving part over a plane, such as the
32 px white bar of the `rotate` scene (A2), which `scenario-expect.py` judges
with `"stat": "median"`. The bar (scenarios.rs `rotate()`, full height of its
plane buffer, at x = (n * 8) % (width - 31)) sweeps the whole width, so no fixed
region can leave it out. In the narrowest A2 region (0.22 of the width, 16
sample columns, spacing 0.22 w / 16 px) it covers at most
ceil(32 / (0.22 w) * 16) + 1 sample columns: 3 at w = 1920 (2 in fact), 4 at
w = 800 and 1024, 6 at w = 480. That is under half of the 16 columns (at most
7) for every w >= 480 (the bound holds down to w = 388), so at most 112 of the
256 samples are bar and the per-channel median (the mean of the 128th and
129th values) is taken from plane samples wherever the bar is. The mean moves
by up to the bar's share of the way to white, which is what made A2's picture
verdict depend on the bar position (Pi 5, 2026-12-21: 58.1 and 58.6 FAIL, 39.3
PASS, tolerance 48.0; median 21.1 PASS on all three).
`scripts/camera-check-a2-bar.test.sh` checks this at every bar position for
five modes.

Regions without `expect` are only measured, for use in `compare`. Keep regions
inside one plane's area, away from edges (camera blur, rotation errors).
Use colours measured from a calibration picture of the same camera if possible;
the camera's colour response is not sRGB-exact, so choose saturated, well-separated
colours and a generous tolerance, and check the distance column for margin.

## Arguments

| argument | meaning |
|---|---|
| `PICTURE` | image to judge (first positional) |
| `EXPECT.json` | expectation file (second positional); exactly two positionals, else exit 2 |
| `--compare PICTURE2` | second picture for `compare` and `regions_after` entries; required if the file has `compare` |
| `--rotation N` | clockwise rotation (integer; 0, 90, 180 or 270 take effect), overrides `"rotation"` in the file (default 180) |
| `--panel full\|auto` | overrides `"panel"` in the file; any other value is an input error |
| `--json` | print the full result as JSON instead of the text report |
| `--self-test` | run the built-in checks on synthetic pictures and print `PASS` |
| `-h`, `--help` | print the script's usage text, exit 0 |

An unknown `-option` is an input error.

## Input image

Any picture of the screen: a camera photo of a panel, or a KVM frame. With
Pillow installed any format loads; without it 8-bit PNG, binary PPM (P6) and
baseline JPEG (`jpeg_decode.py`; progressive, arithmetic, CMYK and 12-bit JPEG
are refused with exit 2 and a message naming the type). The image is converted to 8-bit RGB. The script does not record the
picture's size or colour range.

## EXPECT JSON

Top-level keys, as read in `run()` and `prepare()`:

| key | default | meaning |
|---|---|---|
| `rotation` | `180` | degrees clockwise, applied first |
| `panel` | `"auto"` | `"auto"`, `"full"`, a list of four corners, or `{"corners": [...], "unit": "px"\|"frac"}` |
| `tolerance` | `40` | default RGB distance limit for regions with `expect` |
| `stat` | `"mean"` | default region statistic, `"mean"` or `"median"` (see [Region statistic](#region-statistic)) |
| `regions` | `[]` | list of `{"name", "rect": [u0,v0,u1,v1], "expect": [r,g,b], "tolerance", "stat"}`; `name` and `rect` are required, `expect`, `tolerance` and `stat` optional |
| `regions_after` | none | like `regions`, judged in the second picture (needs `--compare`) |
| `compare` | `[]` | list of `{"region", "expect": "changed"\|"same", "threshold"}`; `region` must name an entry of `regions` |

Duplicate region names, a `rect` outside `0<=u0<u1<=1`, `0<=v0<v1<=1`, a region
that maps outside the picture, `compare` without `--compare`, and a file that
defines nothing to check are input errors (exit 2).

### Where the files come from

The checker does not write EXPECT files. Two generators do. Both only state
what a picture should show, not what any board showed:

- `scripts/twoplane-expect.py` turns the `EXPECT` lines printed by the
  `twoplane` and `plane_commit` examples into one JSON file per phase (see
  [`twoplane-expect-README.md`](twoplane-expect-README.md)). Defaults:
  rotation 0, panel `full`, tolerance 40.
- `scripts/scenario-expect.py` writes the file for the picture a
  `tools/drm-harness` scenario leaves for rows A1-A6 (see
  [`scenario-expect-README.md`](scenario-expect-README.md)). By default it
  writes `"rotation": 0` and the four frac corners `0,0 .. 1,1`, which equals
  `full`, so the files suit KVM pictures. For a camera use its
  `--panel corners` option.

`scenario-expect.py` adds `compare` entries for these scenarios:

- `stop`, and `modeset` with `--modeset-compare changed` (its default): each
  listed region must be `changed` between the hold picture and the later
  picture, threshold 60 unless `--threshold` is given.
- `combos`: `same`, threshold 30 (nothing is committed).

`--modeset-compare drawing` writes no `compare` but the two-planes colours,
for a sink that scales both modes to the same picture. Judge the picture taken
in each mode with the same file, without `--compare`. How `board-scenarios.sh`
chooses between the two is not covered here (the wiring is a separate item).

## Verdict output

Text report, one line per judged entry, then the verdict:

```
PASS  A_only           measured (220.0, 20.0, 20.0) expected (220.0, 20.0, 20.0) distance    0.0 tol  60.0
PASS  blue bottom plane measured ( 19.0, 41.0,126.0) expected (  0.0, 32.0,128.0) distance   21.1 tol  48.0 stat median
PASS  after:NAME       ...                                   (regions_after entries)
FAIL  compare NAME     want changed distance   12.0 threshold  60.0  A (r,g,b) B (r,g,b)
VERDICT: FAIL
```

The columns are the mean colour (the median with `stat median`, which the line
then names at its end), the expected colour, the Euclidean RGB distance and the
tolerance; compare lines show the threshold and the two
means. The last line is `VERDICT: PASS` only if every line passed. Regions
without `expect` print nothing. With `--json` the output is
`{"regions": [...], "regions_after": [...], "compare": [...], "pass": bool}`
(`regions_after` and `compare` only when present), entries with the fields of
the text line (`name`, `measured`, `expected`, `distance`, `tolerance`, `ok`,
and `stat` only when it is not mean; compare: `name`, `expect`, `distance`, `threshold`, `ok`, `a`, `b`). Errors
print `error: ...` on stderr and nothing on stdout.

| exit | meaning |
|---|---|
| 0 | `VERDICT: PASS` (also `--help`, and a passing `--self-test`) |
| 1 | `VERDICT: FAIL` (a failing self-test also exits 1) |
| 2 | usage or input error: bad option, unreadable picture or JSON, invalid expectation |

## Thresholds

All values are read from `camera-check.py` and `scenario-expect.py`. None is a
measurement on a board, a camera or a KVM.

| value | where | set by |
|---|---|---|
| region tolerance 40 | `camera-check.py`, `run()` | `tolerance` at top level or per region |
| compare threshold 30 | `camera-check.py`, `run()` | `threshold` per `compare` entry |
| 16 x 16 samples per region | `SAMPLES` | fixed |
| region statistic mean | `camera-check.py`, `STATS` | `stat` at top level or per region (`median`) |
| statistic `median` for `rotate` (A2), for the moving bar: at most ceil(32/(0.22w)*16)+1 of 16 sample columns are bar, under half for w >= 480 | `scenario-expect.py`, `build_regions()` | fixed |
| auto panel: bright = luminance (0.299 R + 0.587 G + 0.114 B) at or above the midpoint of the darkest and brightest sample; less than 20 apart is an error ("no bright area"); sampling step `max(w,h)//400` | `auto_corners()` | fixed |
| tolerance 40 for coloured scenario files | `scenario-expect.py`, `DEFAULT_TOL` | `--tolerance` |
| tolerance for `rotate` and `revoke`: `max(40, round(363*32/(0.22*width)) + 20)`, sized for the worst case of the moving white bar | `bar_tolerance()` | `--tolerance` |
| compare threshold 60 (`stop`, `modeset` changed), 30 (`combos` same) | `scenario-expect.py` | `--threshold` |

The tolerances 60 and 50 in the examples below are example choices, not
measured limits. A pass only says the mean colours are within the stated
distance of the expected colours; it does not say the tolerance suits a given
board. Look at the distance column of a known pattern before trusting one.

## Example: two overlapping solid planes, top colour in the overlap

Plane A (red, bottom plane) covers u 0.10..0.60, v 0.30..0.90. Plane B (blue, top
plane) covers u 0.40..0.90, v 0.10..0.70. The overlap is u 0.40..0.60, v 0.30..0.70
and must show blue.

```json
{
  "rotation": 180,
  "panel": {"corners": [[30, 20], [229, 20], [229, 119], [30, 119]]},
  "tolerance": 60,
  "regions": [
    {"name": "A_only",  "rect": [0.15, 0.75, 0.30, 0.85], "expect": [220, 20, 20]},
    {"name": "B_only",  "rect": [0.70, 0.15, 0.85, 0.30], "expect": [20, 20, 220]},
    {"name": "overlap", "rect": [0.45, 0.35, 0.55, 0.65], "expect": [20, 20, 220]},
    {"name": "outside", "rect": [0.02, 0.02, 0.08, 0.08], "expect": [0, 0, 0]}
  ]
}
```

## Example: swapped z-order

Same layout with A above B: the overlap must now be red. Only that expectation
changes.

```json
{
  "rotation": 180,
  "panel": {"corners": [[30, 20], [229, 20], [229, 119], [30, 119]]},
  "tolerance": 60,
  "regions": [
    {"name": "A_only",  "rect": [0.15, 0.75, 0.30, 0.85], "expect": [220, 20, 20]},
    {"name": "B_only",  "rect": [0.70, 0.15, 0.85, 0.30], "expect": [20, 20, 220]},
    {"name": "overlap", "rect": [0.45, 0.35, 0.55, 0.65], "expect": [220, 20, 20]},
    {"name": "outside", "rect": [0.02, 0.02, 0.08, 0.08], "expect": [0, 0, 0]}
  ]
}
```

## Example: 50% plane alpha

B (blue) has plane alpha 50% over A (red). With premultiplied or straight alpha
the overlap is `0.5*B + 0.5*A` = (120, 20, 120). Over the bare background B alone
is `0.5*B` = (10, 10, 110). Both depend on the driver's blend mode, so a failure
here may mean a different blend formula (record the measured colour).
The overlap tolerance of 50 separates a 50% blend from either opaque colour
(distance about 140 from each).

```json
{
  "rotation": 180,
  "panel": {"corners": [[30, 20], [229, 20], [229, 119], [30, 119]]},
  "tolerance": 60,
  "regions": [
    {"name": "A_only",  "rect": [0.15, 0.75, 0.30, 0.85], "expect": [220, 20, 20]},
    {"name": "B_only",  "rect": [0.70, 0.15, 0.85, 0.30], "expect": [10, 10, 110]},
    {"name": "overlap", "rect": [0.45, 0.35, 0.55, 0.65], "expect": [120, 20, 120], "tolerance": 50}
  ]
}
```

## Example: move test (two pictures)

Move one plane between pictures while the other plane's buffer is unchanged.
Here B moved right by 0.05 of the panel width; the strip B uncovers/covers at
u 0.91..0.94 must change and the A-only region must not.

```json
{
  "rotation": 180,
  "panel": {"corners": [[30, 20], [229, 20], [229, 119], [30, 119]]},
  "regions": [
    {"name": "A_only",  "rect": [0.15, 0.75, 0.30, 0.85]},
    {"name": "B_edge",  "rect": [0.91, 0.20, 0.94, 0.60]}
  ],
  "compare": [
    {"region": "A_only", "expect": "same",    "threshold": 30},
    {"region": "B_edge", "expect": "changed", "threshold": 60}
  ]
}
```

```
python3 scripts/camera-check.py before.png move.json --compare after.png
```

Note that this only shows what is on the panel. That a single flattened framebuffer
was not used is shown by the commit's plane assignment and by the producers
updating only one buffer; the picture is the visual half of that evidence.
Take the two pictures with the same camera position and exposure.

## Using a KVM capture instead of a camera

Status: this section is a procedure, not a result. As of this writing no KVM
frame from the STM32MP257F-DK has been checked with `camera-check.py`; the
capture there did not work and the script ran only its self-test
(see [`docs/platform-capabilities.md` (STM32MP257 section)](../docs/platform-capabilities.md#stm32mp257-ltdc)).
Nothing below says a KVM frame passed or failed.

On boards with a NanoKVM (HDMI capture) the picture of the physical output is a
frame of the HDMI signal, not a photograph of a panel. It shows the screen edge
to edge, with no perspective, no surround, no camera blur and no room light. It
is scaled to the KVM's capture size and may carry compression artifacts.

**Passing a frame.** Save the frame as a file and pass it like a camera picture:
`python3 scripts/camera-check.py frame.png expect.json --panel full --rotation 0`.
PNG, PPM and baseline JPEG load without Pillow (Pillow is used first when
installed). A progressive JPEG needs Pillow, or convert it to PNG first. If the KVM serves only a stream, save
one frame per phase; the file names go into the report with the verdict. Take
the frame while the harness holds the pattern, and note the host UTC time.

**Options that suit a direct capture.**

- `--panel full` (or `"panel": "full"` in the file): the frame's own corners.
  Do not use `auto` on a full frame. It needs a dark surround and a lit
  background, and a KVM frame has neither.
- `--rotation 0` (or `"rotation": 0`): the default of 180 is for the board
  camera that sees the panel upside down. A KVM frame is upright.
- Regions are fractions of the frame, so the capture size does not matter: the
  same `rect` values work at any scale. Scaling and compression blur plane
  edges, so keep regions well inside one plane's area, away from edges, and
  on solid areas (for example the middle of a quadrant), not on thin lines or
  text. The tighter edge margin of a direct capture allows regions closer to
  the edge than for a camera, but not on it.
- Tolerance: the capture has no room light or camera colour response, so
  solid colours should land near the commanded value. Compression and a
  possible limited-range conversion in the KVM still shift them. Start from
  the camera tolerance (60), look at the distance column of a first run on a
  known solid pattern, and only then tighten. Do not tighten before a
  calibration frame of the same KVM exists. Record the measured colours of
  that frame; do not assume them.
- For `--compare` (move tests) the KVM does not move, so the same-corner rule
  holds trivially. A `changed` threshold of 60 or more is still a good choice
  while compression noise is unmeasured.

**What a capture cannot show.**

- The panel itself. The sink is the KVM, so panel timing, backlight, the
  panel's own colour response, DSI or LVDS signalling and anything after the
  HDMI encoder are not covered. A KVM frame tells what the display pipeline
  sent to its HDMI output, not what a panel would show.
- Which connector it came from, if the board has more than one output. State
  in the log which connector the harness drove.
- Exact pixel values. Scaling and compression make the picture a check of
  colour regions and layout, not a bit-exact readback.
- That one plane per layer was used. As above, a picture alone cannot exclude
  a flattened buffer.

**The picture-and-log rule stays.** A KVM frame is the visual half of the
evidence only. Keep the harness log (plane assignment, commit status, latched
or presented counts) with each frame, as in
[`docs/m3-am62p-test-plan.md`](../docs/m3-am62p-test-plan.md) section 3. A pass
needs a log that shows the intended planes and a verdict `PASS` for the frame; a
picture without the log, or a log without the picture, is not a pass.

**Open points (the script is not changed here).**

- The script has no crop option. A KVM frame that includes a border or an
  overlay outside the screen area (for example a letterboxed capture, or a
  capture size with a different aspect ratio than the mode) would need
  explicit corners, which works today in pixels or `frac`. Whether a KVM frame
  needs that is not known until one is captured.
- If the KVM scales a mode to its own capture size, region fractions still hold
  but the scaling filter is unmeasured.
- The script does not report the frame size or the colour range assumption.
  If a KVM turns out to give limited-range RGB, an optional range
  conversion would be a code change; it is not needed or proposed until a
  calibration frame shows the offset.
- Self-test coverage of `--panel full` exists on synthetic frames only; it is not
  evidence about a real KVM.

## Notes

- Without Pillow the PNG decoder is pure Python and slow: a full-resolution camera
  PNG can take tens of seconds. Install Pillow or downscale first.
- The self-test runs every JSON example of this file on synthetic pictures of the
  layouts described, with a black panel background.
  It expects exactly four `json` fenced blocks in this file, so show any other
  JSON or output in an unlabelled fence.

- Colours are 8-bit RGB, distances are Euclidean in RGB (max about 441).
- `--json` prints the full result for the report.
- The first line of output for each region is the evidence to paste into
  `docs/m1-imx95-report.md`, together with the picture file names.
