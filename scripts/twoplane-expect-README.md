# twoplane-expect

Turns the `EXPECT` lines printed by the two-plane test patterns
(`twoplane`, and `plane_commit` for phase `commit`) into the `EXPECT.json`
files that [`camera-check.py`](camera-check-README.md) judges a board picture
against. Everything below is read from `twoplane-expect.py` and
`twoplane-expect.test.sh`. Python 3, standard library only.

```sh
python3 -I scripts/twoplane-expect.py twoplane.log --out expect/
python3 -I scripts/twoplane-expect.py - --out expect/ --phase normal < twoplane.log
sh scripts/twoplane-expect.test.sh
```

## Input

One file, or `-` / no argument for stdin. Only these lines count; all other
lines (e.g. `GEOMETRY`) are ignored:

```
EXPECT phase=normal "green block" x=40 y=50 fx=0.2000 fy=0.5000 rgb=#00ff00
EXPECT phase=swapped skipped reason=fixed-zpos
SWAPZ skipped: a plane of the plan has a fixed zpos
```

- The phase name is any non-empty `[a-z0-9_-]` string (`normal`, `swapped`,
  `commit`). A different name after `EXPECT phase=` is an input error.
- `fx`, `fy` (fractions of the screen) and `rgb=#rrggbb` are required; `x` and
  `y` (pixels) are read but not used.
- A phase is skipped if one of its `EXPECT` lines carries the token `skipped`,
  or (for `swapped`) if a `SWAPZ skipped` line is present. Skipped phases get
  no file and are listed on stdout.

## Arguments

| Argument | Default | Meaning |
|---|---|---|
| `FILE` or `-` | stdin | twoplane output |
| `--out DIR` | required | directory for `expect-<phase>.json` (created) |
| `--size F` | `0.02` | region side as a fraction of the panel, in (0, 1] |
| `--tolerance N` | `40` | colour tolerance copied to the JSON |
| `--rotation N` | `0` | rotation copied to the JSON |
| `--panel full\|corners` | `full` | panel description to write |
| `--corners x,y,x,y,x,y,x,y` | none | TL,TR,BR,BL as fractions; required with `--panel corners` |
| `--phase NAME` | all phases that ran | write only this phase; repeatable |

## Output

For each phase that ran, `DIR/expect-<phase>.json`, and a stdout line
`wrote <path> (N regions)`; then `skipped phase <name>` per skipped phase.

```json
{"rotation": 0,
 "panel": {"corners": [[0, 0], [1, 0], [1, 1], [0, 1]], "unit": "frac"},
 "tolerance": 40,
 "regions": [{"name": "green block", "rect": [0.19, 0.49, 0.21, 0.51],
              "expect": [0, 255, 0]}]}
```

`rect` is the sample point (`fx`, `fy`) widened by `size/2` each way, clamped
to 0..1 and rounded to 4 places; `expect` is the colour as `[r, g, b]`.
`panel.unit` is always `frac`: corners are fractions of the picture.

## With camera-check.py and a KVM picture

A KVM (HDMI capture) picture is the whole screen edge to edge, so the default
`--panel full` (corners = the whole picture) and `--rotation 0` are right:

```sh
python3 -I scripts/twoplane-expect.py twoplane.log --out expect/
python3 -I scripts/camera-check.py kvm.png expect/expect-normal.json
```

The JSON this script writes carries the explicit fractional corners of the
whole picture, which select the same area as camera-check's own
`"panel": "full"` (or `--panel full` on its command line, which overrides the
file). To use the string form, edit the `panel` value of the file to `"full"`.
For a picture taken by the board camera instead, give the panel's corners
(`--panel corners --corners ...`) and the camera's `--rotation` (camera-check's
default is 180), or edit the JSON; see
[`camera-check-README.md`](camera-check-README.md) for the corner conventions
and the verdict lines (`VERDICT: PASS` / `VERDICT: FAIL`). The self-test paints
a picture from canned lines and checks both verdicts.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | all requested files written |
| 2 | input error: no `--out`, unreadable input or output, bad option value or phase name, malformed `EXPECT` line, no `EXPECT` for a phase that ran (e.g. only skipped phases), a `--phase` that is neither present nor skipped, bad `--size`/`--panel`/`--corners` |
| 3 | a `--phase` you named was skipped by the producer; its reason goes to stderr, other named phases are still written |

Errors are printed to stderr as `twoplane-expect: <message>`.
