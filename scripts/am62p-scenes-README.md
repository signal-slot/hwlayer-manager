# am62p-scenes

Helper for the AM62P R5F board test (`tests/board/am62p_r5f`, branch
`work/am62p-board-test`; see `docs/board-test-am62p-r5f.md` there). The test
runs eight scenes, prints one `SCENE` line for each and ends with a `RESULT`
line. This script does two things with them. Python 3, standard library only.
It does not need the branch merged: the scenes' colours and geometry are
written into the script, with the `scenes.c` line they come from (commit
`361e31f`). If `scenes.c` changes, change the script.

```
python3 scripts/am62p-scenes.py expect --scene N|NAME --width W --height H
        [--tolerance N] [--rotation N] [--panel full|corners] [--corners x,y,...]
python3 scripts/am62p-scenes.py summary CONSOLE|-
```

Exit status: 0 = ok, 1 = `summary` found a failed scene or `RESULT FAIL`,
2 = usage or input error.

## expect

Prints the `scripts/camera-check.py` EXPECT JSON of one scene (number 1..8 or
name). Use it with a photograph of that scene:

```
python3 scripts/am62p-scenes.py expect --scene 2 --width 1280 --height 800 > expect-2.json
python3 scripts/camera-check.py scene-2.jpg expect-2.json
```

| # | Name | Application plane | Safety plane (red) |
| --- | --- | --- | --- |
| 1 | `safety-only` | off (background) | whole panel |
| 2 | `app-under-safety` | blue `(0,0,255)` | rectangle left |
| 3 | `app-replaced` | green `(0,255,0)` | rectangle left |
| 4 | `safety-flipped` | green | rectangle right |
| 5 | `app-off` | off, black expected | rectangle right |
| 6, 7, 8 | the refused scenes | as scene 5 (nothing was written) | as scene 5 |

The rectangle is a third of the width and half the height, centred vertically,
`width/12` from the left or right edge (`scenes_rect()`). Each EXPECT has
regions in the red rectangle, in the opposite rectangle position, and above
and below the rectangle; they are cut well inside the areas so that blur and
the firmware's integer division stay out. In scene 1 they are in the middle and
at both sides. `--width` and `--height` only have to describe a panel big
enough for the scenes: the regions are fractions of the panel.

Options:

- `--tolerance` (default 60): camera-check's RGB distance. Loose, because a
  camera does not return sRGB-exact colours.
- `--rotation` (default 180): the board camera's picture is upside down. Use 0
  for a KVM picture.
- `--panel full` (default): the picture's own corners after rotation.
  `--panel corners --corners TLx,TLy,TRx,TRy,BRx,BRy,BLx,BLy` gives the panel's
  corners in the rotated picture, as fractions of it. A panel with a black
  background cannot be found automatically, so a camera picture with a dark
  surround needs `corners`.

The background of scenes 1 and 5 to 8 is expected black. If the controller's
background is not black, the board shows it: change the colour in the JSON and
record it in the report.

## expect --hold: the M3-03 HOLD states

The M3-03 app (`tests/board/am62p_r5f_m3_03`, scenes 9 to 12) prints a line
before each photographed state (`hold()` in `src/m3_03_scenes.c`):

```
HOLD 9 producer-stop-c: expect app yellow, safety rect left
HOLD 9 producer-stop-a: expect app blue, safety rect left; the magenta half-drawn frame must not appear
```

```
python3 scripts/am62p-scenes.py expect --hold "HOLD 9 producer-stop-c: expect app yellow, safety rect left" \
        --width 1280 --height 800 > expect-9c.json
python3 scripts/camera-check.py hold-9c.jpg expect-9c.json
```

`--hold` replaces `--scene` (exactly one of them); the other options are the
same. Text before `HOLD` (a trace prefix) and CR are ignored; the `; note` is
read and dropped. The EXPECT has the same regions as scenes 2 to 5: the red
rectangle on its side and the application colour in the opposite rectangle
position and above and below (`full` and `off` are accepted too). Colours
(`m3_03.h`, RGB565 full channels expanded to 255): yellow `(255,255,0)`,
white `(255,255,255)`, plus blue and green as above; magenta `(255,0,255)` is
a constant of the script only.

Exit 2 for a line that is not a HOLD line, a scene outside 9..12, a colour
that is not blue, green, yellow, white or off (so also `other`), a side that is
not left, right or full, or **a line that expects magenta**: magenta is
scene 9a's half-drawn frame and must never be expected on the panel.

**What this checks.** `camera-check.py` has no "must not appear" colour, so
the EXPECT is a positive expectation of the frame that stays on the panel
(the last frame): the notes "the magenta frame must not appear", "the yellow
frame must not appear", "the other application colour must not stay on" are
not in the JSON. A forbidden colour on the panel still fails, because the
regions that must show the expected colour then differ from it by more than the
tolerance (the tests check a magenta picture against every HOLD line). A
colour that shows only for a moment between two photographs is not seen. Scene
12b (`cache-no-flush`, the negative control) is only a hold line like the
others: what the camera shows there is judged against the console, not
against this EXPECT alone.

One exception: for `HOLD 12 cache-flush` (12a, cache cleaned) the EXPECT
also has an `absent` list (see `camera-check-README.md`): the other one of
blue and green, the colour of the frame on the panel before, must stay below
the default threshold in every region that expects the new colour (the same
regions as the positive check). It catches the old frame staying on the
panel (a missed flip or latch); it is not a cache-miss detector, because in
12a the buffer drawn already holds the new colour from scene 11, so a missed
clean cannot show there. For
12b (`cache-no-flush`) no `absent` entry is emitted on purpose: without the
clean the source study (`docs/m3-03-cache-coherency-source.md`) allows white
(uncached buffer), bands of the old colour or black (cached buffer), so no
colour is illegitimate there. All other HOLD lines give the same JSON as
before.

**A photograph is judged together with the console and the register log,
never alone.** A passing picture does not make a scene pass, and a failing
one is read with the firmware's own `SCENE` lines and the registers before
anything is concluded.

## summary

Reads a console capture (the remoteproc trace buffer, or the UART; `-` for
standard input) and prints a Markdown table, one row for each scene: status
(expected), commits, latched, delta (expected), presented, released
(expected), verdict. Then the `RESULT` line. Text before `SCENE` or `RESULT`
on a line and CR line ends are ignored, other lines too.

The verdict of a row is `ok` only if the firmware's own verdict is `ok` and
its numbers agree: status as expected, latched equal to commits, delta as
expected, and for a scene that was presented, `presented yes` and releases as
expected (a refused scene must print `-`). A
`SCENE n name: commits changed while held` line adds a note and makes the
row `FAIL`.

Exit 2, with a message and no table, for a malformed `SCENE` or `RESULT` line, a
scene that is not one of the eight, the same scene twice, a missing scene, or
a missing `RESULT` line. Exit 1 for a table with a `FAIL` row or `RESULT FAIL`.

## Test

```
sh scripts/am62p-scenes.test.sh
sh scripts/am62p-scenes-m3-03.test.sh
```

Draws a synthetic picture of each scene from the firmware's integer geometry
(upside down, with a colour error), checks it against the tool's EXPECT with
`camera-check.py` (including 1280×800), checks that a wrong picture fails, and
runs `summary` on `testdata/am62p-scenes/host-run.log` (the host run's console
of the board test doc, on a 96×48 fake panel) and on variants of it: prefixed
lines, a failed scene, a missing scene, malformed lines and so on.

`am62p-scenes-m3-03.test.sh` takes the nine HOLD lines of the host run of
`scripts/check-am62p-m3-03-c.sh` (`testdata/am62p-scenes/m3-03-holds.log`; at
least one for each of scenes 9 to 12), makes the EXPECT of each, and checks
with `camera-check.py` that a synthetic picture of its colour and side passes
and that the other side and a magenta application plane fail. It also checks
the scene 12 `absent` entries: an old-frame-colour band on a cache-flush picture
fails, a clean picture passes, and cache-no-flush and other holds have none. It also covers
yellow, magenta (refused) and white, `--hold` against `--scene` for the same
colour and side, and malformed lines (exit 2).
