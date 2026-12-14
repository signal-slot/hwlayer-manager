# cursor-expect

Turns a `plane_commit` cursor layer (`crates/composition-drm/examples/plane_commit.rs`,
`--allow-cursor`) plus the CRTC mode and the KVM still size into the box the
cursor should occupy **in still pixels**. It is the expected side of a cursor
position or scaling cell; the located side comes from `still-pattern-check.py`.
Python 3, standard library only. No image is read.

**Its numbers are computed from the layer spec, not measured.** Tag them
"inferred" (or "read from source") on a page; only the located box in a still,
with the log, is "observed (board, date)".

## Usage

```
python3 -I scripts/cursor-expect.py (--layer SPEC | --line 'LAYER ...')
        --mode WxH --still WxH [--tolerance N]
sh scripts/cursor-expect.test.sh
```

`SPEC` is the `--layer` text (`plane=ID,format=FMT,src=WxH,dst=X,Y,WxH`, other
keys allowed and ignored); `--line` takes a `LAYER ...` line as plane_commit
prints it. `--tolerance N` (whole number, default 0) widens the box by N still
pixels on each side, kept inside the still.

## Output

```
EXPECT-BOX x0 y0 x1 y1 scale_x scale_y
CLIPPED dst=X,Y,WxH runs past the mode      (only when clipped)
SCALED src=WxH dst=WxH                      (only when src != dst size)
```

`x1`,`y1` are exclusive. The box is the `dst` rectangle clipped to the mode,
then multiplied by `still/mode` (floor for the low edge, ceil for the high
edge). The cursor is judged by its `dst`, so a scaled cursor (src != dst) is
expected at its scaled size; the `SCALED` line only flags it. Compare with a
located box by checking that its corners lie inside the expected box widened by
the tolerance you choose.

## Errors

Exit 2 with a message on stderr for: an unknown argument or missing value, a
missing or malformed `plane`/`format`/`src`/`dst`, a still that is not a
uniform scale of the mode (aspect differs by over 2%), a zero size, and a
cursor entirely off the mode (no box exists).
