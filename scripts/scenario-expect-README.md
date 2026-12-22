# scenario-expect

Writes the `camera-check.py` EXPECT JSON for the picture a `tools/drm-harness`
scenario leaves on the screen, for the Linux board rows A1-A6 of
`docs/board-scenarios.md` (driven by `scripts/board-scenarios.sh`). Python 3,
standard library only, same style as `twoplane-expect.py`.

```
python3 scripts/scenario-expect.py --scenario NAME [--step STEP] [--after SCENARIO]
        [--phase before|after] [--modeset-compare changed|drawing]
        [--width W] [--height H] [--rotation N] [--tolerance N] [--threshold N]
        [--panel full|auto|corners] [--corners x,y,x,y,x,y,x,y]
        [--palette harness|camera] [--match distance|nearest [--inset F] [--ratio R]]
python3 scripts/scenario-expect.py --judge PICTURE EXPECT.json [--compare PICTURE2]
        [--rotation N] [--panel full|auto] [--json]
python3 scripts/scenario-expect.py --list
sh scripts/scenario-expect.test.sh
```

The JSON is printed to stdout. Exit status 0 = ok, 2 = input error.

## Palette

`--palette harness|camera` picks the scene colours the expected regions use.
`harness` (default; the output is byte for byte what it was before the option
existed) is the table of `tools/drm-harness/src/draw.rs`. `camera` keeps every
colour below full scale, for a camera that clips (yellow and white were only
21.0 apart on the Verdin AM62P camera, 2026-12-15): BLUE `00,18,60`, RED
`A0,08,08`, GREEN `08,90,08`, YELLOW `A0,90,00`, WHITE `80,80,80`, BLACK
`00,00,00`, GREY `38,38,38`, RED_HALF (premultiplied, alpha 0x80) `50,04,04`.
Use the palette the scenes were drawn with (`board-scenarios.sh` writes it to
`OUT/palette`). Mixed colours (`zorder-alpha` 50% steps, the `move` checker
mean) are computed from the chosen palette. The NV12 video and the dark grey
bar of `video-ui` are fixed colours in both. The bar tolerance of `rotate` and
`revoke` still uses the harness BLUE-to-WHITE distance (wider than the camera
palette needs). An unknown name exits 2.

## Region rule (`--match`) and `--judge`

`--match distance|nearest` names how the coloured regions are judged.

- `distance` (default) is `camera-check.py`'s rule: the mean colour of a
  16 x 16 sample grid over the region must lie within the tolerance of the
  expected colour. The JSON is byte for byte what it is without the option,
  so every existing EXPECT, baseline and page judges as before.
- `nearest` is for a camera whose response is far from the drawn colours but
  keeps them apart (the Verdin AM62P camera put the camera palette about 100
  away from its values on 2026-12-19). The JSON gets a `match` block:
  `rule` `nearest`, `palette`, `inset`, `ratio` and `candidates` (the
  palette's entries by name, then each expected colour of the picture that is
  no palette entry, named `expect of REGION`: the `zorder-alpha` mixes, the
  `move` checker mean, the `video-ui` video and dark grey bar). Per region,
  `--judge` takes a robust colour: the per-channel median of a 32 x 32 sample
  grid over the region shrunk by `inset` (the fraction of its width and of its
  height cut off each side; default 0.2, so the middle 60 % by 60 %), which
  leaves edges and glare at the region's border out and lets glare spots
  inside it weigh little. The region passes only if its expected colour is
  the nearest candidate (RGB distance) **and** nearest / second-nearest
  distance is below `ratio` (default 0.75, the separation margin: the
  expected entry must be more than a quarter nearer than any other). The
  tolerance plays no part. `compare` and `absent` entries are judged as
  `camera-check.py` judges them. `--inset` (0 to below 0.5) and `--ratio`
  (above 0, at most 1) change the defaults and need `--match nearest`.

Choose `nearest` only with the palette the scenes were drawn in and no
colours file: it judges against the palette, not against measured colours.
A picture passes `nearest` with any camera response that keeps each colour
nearest its own entry, so it is weaker than `distance` against a uniform
colour shift; a wrong plane colour still fails when it is nearer another
entry.

`--judge PICTURE EXPECT.json [--compare PICTURE2] [--rotation N]
[--panel full|auto] [--json]` judges a picture with `camera-check.py`'s
picture reading, panel and rotation handling (it loads `camera-check.py`
from this directory). An EXPECT without a `match` block, or with rule
`distance`, gives exactly `camera-check.py`'s report and exit status. With
rule `nearest` each coloured region prints one line:

```
PASS  red top plane    median (255.0,  0.0,  0.0) nearest RED (160.0,  8.0,  8.0) distance   95.7 second YELLOW distance  172.5 ratio 0.55 max 0.75 expected RED inset 0.20
```

followed by the compare and absent lines and `VERDICT: PASS|FAIL`. Exit 0
PASS, 1 FAIL, 2 input error (also: an expected colour that is no candidate
of the `match` block, a malformed `match` block).

```
python3 scripts/scenario-expect.py --scenario two-planes --palette camera --match nearest \
        --rotation 180 --panel corners --corners 0.1,0.1,0.9,0.1,0.9,0.9,0.1,0.9 > e.json
python3 scripts/scenario-expect.py --judge hold.jpg e.json
```

`board-regression.sh judge|expect --match nearest` (or `RUNDIR/match`)
writes such EXPECTs and judges with `--judge`.

## Scenarios

Colours and rectangles are read from `tools/drm-harness/src/draw.rs` (`colour`)
and `scenarios.rs`; the comments in the script name the function for each.

| `--scenario` | picture at hold time | regions |
|---|---|---|
| `two-planes` | `two_planes()`: BLUE full screen with white frame; RED (w/2 x h/2) with yellow frame in the middle | blue corner, red centre |
| `zorder-alpha` | `zorder_alpha()`, four held steps, picked with `--step` (default `a-over-b`): `a-over-b`, `b-over-a`, `plane-alpha-50`, `pixel-alpha-premultiplied` | a only, b only, overlap, black outside |
| `move` | `move_top()`: GREY/BLACK checkerboard, yellow rectangle moving across the middle band | the checker above and below the band (mean grey 48) |
| `rotate` | `rotate()`: BLUE background, RED rectangle, a 32 px white bar sweeping | wide blue and red regions, judged by the per-channel median (`"stat": "median"`, see [The bar and the median](#the-bar-and-the-median-rotate)) |
| `revoke` | `revoke()`: as `rotate`, frozen at the last frame after the revoke | same as `rotate`, plus two thin edge strips: the top edge of the bottom plane must be BLUE (not the white frame) and the top edge of the red plane RED (not the yellow frame), so A3's two-planes frame FAILs (the colours alone also PASSed it, seen on a NanoPC-T6 on 2026-12-08) |
| `combos` | `combos()`: only TEST_ONLY, nothing is committed | `compare` **same** against the picture before the run |
| `stop` | after the harness stopped: no pattern | regions of `--after` (default `two-planes`), `compare` **changed** against the hold picture |
| `modeset` | `modeset()`: `modeset-before` and `modeset-after` both draw the two-planes picture, on the original and on the new mode | `--modeset-compare changed` (default): as `stop`, `compare` **changed** against the picture before the switch, no colours. `drawing`: the `two-planes` colours, no compare |
| `recovery` | `recovery()`: `recovery-before` draws the two-planes picture (`TWO_PLANES`); the new run after the loss draws `RECOVERED`: GREEN full screen, YELLOW rectangle with BLUE frame, same layout. `--phase before` or `after` (default) picks the picture | colour regions: blue/red (before) or green/yellow (after) |

### `pending-loss`

`revoke --provoke pending-loss` (row A4's provoked run in `board-scenarios.sh`)
gets a grey-only EXPECT: five grey (0x606060) regions, no compare, default
tolerance 40; `--panel`, `--tolerance` etc. as for the other scenarios.

- *Read from source* (`scenarios.rs` `revoke()`, `pending_pair`): before the
  loss the sweep frames are drawn; then one more frame is committed with both
  planes filled `colour::GREY` over their whole size (the top plane too, so it
  is GREY on GREY), and the lease is revoked before any event is read.
- *Not fixed by the source*: what the screen shows after the revoke. The
  harness's `pending_outcome` reason and the picture can disagree: a flip the
  engine reports as `dropped(device_lost)` may still have been scanned out. A
  different picture (the last sweep frame, or what the kernel or fbcon puts
  there) is a fail to be read against that reason, not necessarily a bug.
- *Observed* (not by this change): on the RPi5 on 2026-12-08 the run gave
  `dropped(device_lost)` for the pending flip and the picture about 22 s into
  the hold was a uniform grey screen, which camera-check judged PASS against
  this EXPECT. So grey does not mean the flip was reported latched. This is
  inferred from that one board: the kernel probably scanned the grey frame out
  while the engine reported it dropped, because the lease was revoked before
  the event was read.

`move`, `rotate` and `revoke` have no `--seconds` hold: the picture is taken
during the run, so give them a `--frames` large enough to last (the bar and the
rectangle move, so only static areas are judged; the tolerance for the bar
scenarios grows as `--width` shrinks). `--width`/`--height` (default 1920x1080)
only move the margins, which keep three frame widths (24 px) from every edge.

### The bar and the median (`rotate`)

`rotate` (row A2) writes `"stat": "median"` on both of its regions: camera-check
takes the per-channel median of the region's 16 x 16 sample grid instead of the
mean (see `camera-check-README.md`, "Region statistic"). Regions and tolerance
are unchanged. The white bar (BAND = 32 px, the full height of each plane
buffer, x = (n * 8) % (width - 31) on each plane) sweeps the whole width, so no
fixed region can leave it out, and the mean moved the A2 picture verdict with
the bar position (Pi 5, 2026-12-21: blue 58.6 FAIL and 39.3 PASS, 16 s apart in
one hold, tolerance 48.0). The blue region is 0.22 of the width over 16 sample
columns; the bar covers at most ceil(32 / (0.22 w) * 16) + 1 of them (6 at
w = 480, 4 at 800 and 1024, 3 at 1920, where it is 2 in fact), under half for
every w >= 480. The red region (0.4 of the width) loses at most
ceil(32 / (0.4 w) * 16) + 1 columns (4 at w = 480). So the median comes from
plane samples wherever the bar is, and the wrapper's rule that any failing
picture fails the row (`board-regression.sh` `picture_leg()`) cannot be
tripped by the bar position. `scripts/camera-check-a2-bar.test.sh` sweeps every
bar position for five modes and judges the three committed Pi 5 A2 pictures;
`scripts/a2-passrate.sh` judges a directory of shots under both statistics.

With `--match nearest` the regions keep the key, but `--judge` replaces the
region rows with its own rule (already a median, over a 32 x 32 grid), so the
nearest output is the same as before.

`revoke` (row A4) uses the same `bars()` regions over the same bar, frozen at
the last frame, and still judges by the mean: it is not changed here. It could
take the same `"stat": "median"` later (its two edge strips would need their
own look: the bar covers up to BAND px of each strip).

The `changed` entries use threshold 60 (`--threshold`); each listed region must
differ, so after the stop the screen must not show the pattern's colours there.
For `modeset`, `changed` assumes the picture differs between the modes. A sink
that scales both modes to the full screen shows the same picture twice, so use
`--modeset-compare drawing`: the two-planes colours must be seen in the picture
taken in each mode (judge both pictures with the same file, no `--compare`).
`--after` only applies to `stop`, `--phase` only to `recovery` and
`--modeset-compare` only to `modeset`.

## WP0 'Later' scenarios

`video-ui`, `priority-hold` and `producer-crash` are read from
`tools/drm-harness/src/wp0_later.rs`; the code lines are named in `wp0()` of the
script (W x H is the mode). All have colour regions, no compare; `--tolerance`
overrides. `--frames N` (priority-hold only, default 120) selects the frame the
hold ends on, which decides the background.

| `--scenario` | picture at capture | regions |
|---|---|---|
| `video-ui` | blue background; red NV12 video (Y=81 U=90 V=240) of about W/2 x H/2 (up to 7 rows less) at (W/4, H/4); ARGB UI: white bar on top (H/10), dark grey bar at the bottom, yellow square over the video's top left corner | red video, blue, white bar, grey bar, yellow square; tolerance 80 (YUV conversion) |
| `priority-hold` | last frame: grey background (blue for 90 frames), yellow box W/4 x H/4 at the right edge, vertically centred, red tell-tale W/5 x H/6 in the upper right | background, yellow box, red tell-tale; tolerance 40 |
| `producer-crash` | picture held after the restart: blue background, yellow rectangle at (W/4, H/4, W/2, H/2) | blue, yellow; tolerance 40 |

## Using it

The default `--rotation` is 0 (KVM pictures; camera-check's own default for a
camera is 180) and the default panel is the whole picture, as a KVM shows the
screen only. Use `--panel corners` for a camera, or `auto` if the panel
background is lit; patterns with a black background need explicit corners.

```
python3 scripts/scenario-expect.py --scenario two-planes > e.json
python3 scripts/camera-check.py hold.png e.json
python3 scripts/scenario-expect.py --scenario stop > s.json
python3 scripts/camera-check.py hold.png s.json --compare stopped.png
```

Colours are the colours the harness writes; the display and capture chain may
shift them, so check the distance column and record the measured colour if a
board needs a wider `--tolerance`. Plane alpha and pixel alpha rows depend on
the driver's blend formula (see `camera-check-README.md`).

## Output and exit status

stdout is one JSON object: `rotation`, `panel` (fractional corners; `full` is
the unit square), `tolerance`, `regions` (each with a `name` and a fractional
`rect`, plus the colour to look for, and for `rotate` `"stat": "median"`) and, for `stop`, `combos` and `modeset`
with the default compare, a `compare` list. `--list` prints the scenario names,
one per line, and exits 0. Exit status: 0 ok, 2 input error (message on stderr
as `scenario-expect: ...`: unknown scenario, argument or option value, bad
`--panel corners`, size below 64, unknown `--match`, `--inset`/`--ratio`
out of range or without `--match nearest`). The script has no `--help`; an unknown
argument, including `--help`, is an input error.

## Callers

`scenario-expect.py` is a generator only. Two scripts call it or feed it:

- `board-scenarios.sh` never runs `scenario-expect.py`. Its option
  `--modeset-compare changed|drawing` (row A5 only, default unset) only sets
  `PICTURE_MODESET_COMPARE` with that value for the hook call of row A5.
- `picture-hook.sh` (the `--hook` of `board-scenarios.sh`, see
  `picture-hook-README.md`) is the caller of `scenario-expect.py`. For row A5,
  when `PICTURE_MODESET_COMPARE` is `changed` or `drawing`, it runs
  `scenario-expect.py --scenario modeset --modeset-compare VALUE --panel full`
  after each capture and before judging it, and writes the result next to the
  picture as `<picture>.expect.json`. Any other value is an input error.
  Otherwise (variable unset, or rows A1-A4 and A6) it uses
  `$PICTURE_EXPECT_DIR/ROW.json` (ROW is A1-A6) when that file exists, which the
  caller writes before the run, for example
  `python3 scripts/scenario-expect.py --scenario two-planes > "$dir/A1.json"`;
  when it does not exist the hook logs "not judged".

The hook then runs `camera-check.py PICTURE EXPECT.json`. It never passes
`--compare`, and `camera-check.py` raises an error for an EXPECT file with a
`compare` list but no second picture, so the hook logs
`error (camera-check status 2)` for such files (`stop`, and `modeset` with
`changed`). Judge those by running `camera-check.py ... --compare` yourself.
The row to scenario mapping for the `ROW.json` files is the caller's choice;
`docs/board-scenarios.md` lists the rows.

## Row A5 (`--modeset-compare`)

A5 is the `modeset` scenario. `--modeset-compare changed` (default of the
generator) expects the picture to differ from the one before the switch; the
hook cannot judge it, because it takes one picture per hold and the check needs
two (it logs `error (camera-check status 2)`). `drawing` expects the two-planes
colours in the picture of each mode; use it for a sink that scales both modes
to the full screen, so the hook can judge the colours in each hold:
`board-scenarios.sh --modeset-compare drawing --hook scripts/picture-hook.sh`.

## Relation to `twoplane-expect.py`

`twoplane-expect.py` turns the `EXPECT` lines that `twoplane` and
`plane_commit` print into `expect-<phase>.json` files. `scenario-expect.py`
takes no input: it knows the `tools/drm-harness` pictures and writes the same
camera-check EXPECT format from the scenario name and screen size. Use
`twoplane-expect.py` for the `twoplane` programs and `scenario-expect.py` for
`drm-harness` rows.
