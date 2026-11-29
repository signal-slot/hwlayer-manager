# twoplane-expect

`scripts/twoplane-expect.py` turns the `EXPECT` lines printed by the
`twoplane` and `plane_commit` examples of `crates/composition-drm` into
EXPECT JSON files for `scripts/camera-check.py`, one file per phase that ran.
`twoplane` drives the two-plane scene of the `backends/twoplane` backend
([`docs/twoplane-backend.md`](../docs/twoplane-backend.md)). This script only
reads the text the example printed. It never links the backend or touches a
device. It needs Python 3 and the standard library only.

**The output comes from the text it is given. It is not a board result.**
It says which colours a picture should show. It says nothing about whether a
board showed them. A board result exists only after `camera-check.py` has
judged a real capture against these files and the verdict is recorded with a
date.

```
python3 -I scripts/twoplane-expect.py [FILE|-] --out DIR [--size F] [--tolerance N]
        [--rotation N] [--panel full|corners] [--corners x,y,x,y,x,y,x,y]
        [--phase NAME]...
sh scripts/twoplane-expect.test.sh
```

## Arguments

| argument | default | meaning |
|---|---|---|
| `FILE` or `-` (positional, at most one) | stdin | the example's stdout. `-` or no value reads stdin. A second positional or an unknown `--option` is an input error. |
| `--out DIR` | none, **required** | directory for the JSON files, created if missing |
| `--size F` | `0.02` | side of each sampled square as a fraction of the picture, in (0, 1]. The rectangle is the sample point +/- F/2, clipped to 0..1. |
| `--tolerance N` | `40` | per-region colour tolerance written into the JSON. Parsed as a number, so a given value is written as a float (`12` becomes `12.0`). |
| `--rotation N` | `0` | `rotation` written into the JSON (integer). `camera-check.py`'s own default, when a file has no `rotation`, is 180, for the board camera. |
| `--panel full\|corners` | `full` | `full`: the whole picture is the panel (a KVM frame). `corners`: take the panel from `--corners` (a camera picture). Any other value is an input error. |
| `--corners x,y,x,y,x,y,x,y` | none | eight fractions in the order TL, TR, BR, BL. Required with `--panel corners`, ignored with `full`. |
| `--phase NAME` (repeatable) | all phases | write only the named phases. `NAME` must match `[a-z0-9_-]+`. See [Phases and `--phase`](#phases-and---phase). |

Every option takes its value as the next argument (`--out DIR`, not
`--out=DIR`). A missing or unparsable value is an input error.

## Input

The script reads lines of this form and ignores every other line
(`GEOMETRY ...` and so on):

```
EXPECT phase=<phase> "<region name>" x=<px> y=<px> fx=<frac> fy=<frac> rgb=#rrggbb
```

- `<phase>` is any non-empty string of `[a-z0-9_-]`. `twoplane` prints
  `normal` and `swapped`; `plane_commit` prints `commit`. A line starting
  `EXPECT phase=` with another spelling (for example `phase=../x`) is an
  input error.
- `fx` and `fy` place the region as fractions of the picture. `x` and `y`
  are read but not used.
- `rgb` must be `#` and six hex digits. A missing `fx`, `fy` or `rgb`, or a
  bad value, is an input error (`bad EXPECT line`).
- Leading and trailing white space on a line is ignored.

A phase is **skipped** when:

- one of its `EXPECT` lines carries the token `skipped`, for example
  `EXPECT phase=commit skipped reason=no plane with alpha`, or the marker
  `twoplane --swap-z` prints when the swap cannot run,
  `EXPECT phase=swapped skipped reason=fixed-zpos`; or
- for `swapped` only, a `SWAPZ skipped` line is present. Text after a `:` on
  that line is kept as the reason, for example
  `SWAPZ skipped: a plane of the plan has a fixed zpos`.

A skipped phase gets no file, even if it also has normal `EXPECT` lines.

## Phases and `--phase`

Without `--phase`, the script writes a file for every phase that has `EXPECT`
lines and was not skipped. If no such phase exists (no `EXPECT` lines at all,
or every phase skipped), that is an input error.

With `--phase NAME` (any number of times), the script writes only the named
phases:

- a named phase that ran gets its file;
- a named phase that was skipped gets no file. Its reason goes to stderr as
  `twoplane-expect: phase NAME was skipped by the producer (REASON); no
  expectations written for it` (`no reason given` if the input had none), and
  the exit status is 3. The other named phases are still written;
- a named phase that is neither in the input nor skipped is an input error
  (`phase NAME not in the input`), checked before any file is written.

Use `--phase` when the caller needs a specific picture, for example
`--phase swapped` after a `twoplane --swap-z` run. Exit 3 then tells the caller
that the swap did not run and there is nothing to photograph for it. That is
different from a broken input (exit 2).

## Output

One file `DIR/expect-<phase>.json` per written phase, in the order the phases
first appear in the input. Each file holds exactly these keys:

| key | value |
|---|---|
| `rotation` | the `--rotation` value (integer) |
| `panel` | `{"corners": [[x, y], [x, y], [x, y], [x, y]], "unit": "frac"}`, TL, TR, BR, BL. With `--panel full` the corners are `[0,0], [1,0], [1,1], [0,1]`. |
| `tolerance` | the `--tolerance` value |
| `regions` | one entry per `EXPECT` line of the phase, in input order: `name` (the quoted region name), `rect` (`[u0, v0, u1, v1]` fractions, rounded to four places) and `expect` (`[r, g, b]`, 0-255) |

The files are indented JSON with a trailing newline. An existing file of the
same name is overwritten. Other files in `DIR` are left alone.

On stdout the script prints one `wrote PATH (N regions)` line per file, then
one `skipped phase NAME` line per skipped phase in the input, sorted. The
skipped lines are printed with or without `--phase`. Errors and skipped-phase
reasons for `--phase` go to stderr, prefixed `twoplane-expect: `.

Example: the region `"overlay opaque over green" ... fx=0.5000 fy=0.5000
rgb=#00ff00` with the default `--size 0.02` becomes

```
{"name": "overlay opaque over green", "rect": [0.49, 0.49, 0.51, 0.51], "expect": [0, 255, 0]}
```

## Using the files with camera-check.py

[`camera-check-README.md`](camera-check-README.md) describes how a picture is
judged. These are the parts that matter here.

**KVM pictures (NanoKVM HDMI capture).** A KVM frame is the whole screen,
upright, edge to edge. The defaults suit it: `--panel full` and
`--rotation 0`. `--panel full` writes the four frac corners `0,0 .. 1,1`.
`camera-check.py` treats these the same as `"panel": "full"`: the frame's own
corners after rotation. The file does not hold the string `"full"`, but the
result is the same. To make this explicit, or to judge a file written with
`--panel corners` against a KVM frame, pass `--panel full` (and
`--rotation 0`) to `camera-check.py`. Its command-line options override the
file.

```
python3 -I scripts/twoplane-expect.py twoplane.txt --out expect --phase normal
python3 -I scripts/camera-check.py frame.png expect/expect-normal.json --panel full --rotation 0
```

Regions are fractions, so the KVM capture size does not matter. Do not use
`camera-check.py --panel auto` on a KVM frame: it needs a dark surround that a
full frame does not have. Take the frame while the example holds the pattern
and note the host time with the verdict.

**Camera pictures.** Pass `--panel corners --corners ...` with the panel
corners as fractions of the camera picture. Pass `--rotation 180` if the
camera sees the panel upside down, as the board camera does. You can also keep
the defaults and override `--rotation` on the `camera-check.py` command line.

**Both phases of a `twoplane --swap-z` run.** Take one picture per phase and
judge each against its own file (`expect-normal.json`, `expect-swapped.json`).
If `swapped` was skipped, there is no `expect-swapped.json`. A picture taken
then cannot be judged as the swapped scene.

## Exit codes

| code | meaning |
|---|---|
| 0 | every requested phase written (without `--phase`: at least one phase written) |
| 2 | input error: no `--out`, unknown argument or second input, bad or missing option value, `--size` outside (0, 1], unknown `--panel`, `--panel corners` without eight `--corners` values, bad `--phase` name, a `--phase` that is not in the input, unreadable input, unwritable output, bad phase name in an `EXPECT` line, malformed `EXPECT` line, or no `EXPECT` lines for a phase that ran (including every phase skipped) |
| 3 | at least one phase named with `--phase` was skipped by the producer. Files for the other named phases that ran are written. |

## Test

`sh scripts/twoplane-expect.test.sh` builds canned `EXPECT` text under a
`mktemp` directory in `$TMPDIR` and checks:

- normal only, normal plus swapped, and both skip forms (`skipped` token,
  `SWAPZ skipped` line);
- the `commit` phase, a skipped `commit`, mixed phases, and stdin input;
- the JSON content: keys, region names and order, colours, `rect`, and that
  `python3 -m json.tool` accepts the files;
- `--size`, `--tolerance`, `--rotation` and `--panel corners --corners`;
- the `EXPECT phase=swapped skipped reason=...` marker: without `--phase`,
  with `--phase normal` (exit 0), with `--phase swapped` (exit 3, no file,
  reason on stderr), with both phases (exit 3, `normal` written), and a
  `SWAPZ skipped` line with `--phase swapped` (exit 3);
- every exit-2 case it names (no `--out`, missing input, no `EXPECT`, bad rgb,
  only skipped phases, bad phase name, a `--phase` not in the input, and the
  bad-argument cases);
- a round trip through `camera-check.py`: a picture painted from the canned
  text gives PASS, and one with a wrong colour gives FAIL.

The pictures are synthetic. The test checks the converter on the host and is
not a board measurement. It needs no device.
