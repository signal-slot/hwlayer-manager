# ltdc-scale-expect

Offline judge for the STM32MP257 session C question "does plane 34 really
upscale?" (`3ec4792b:docs/stm32mp257-session-c-runbook.md`). Python standard library
only; it reads a captured frame and touches no board.

```
python3 -I scripts/ltdc-scale-expect.py FRAME.ppm --dst X,Y,WxH --src WxH \
    [--pattern quadrants|checker] [--cell N] [--tol 70] [--blur 3] \
    [--background R,G,B] [--min-match 0.93]
```

- `FRAME.ppm`: binary 8-bit PPM (P6) of the panel. Convert a KVM JPEG or PNG
  first (the frame must be the panel, not the whole camera view).
- `--dst`: the destination rectangle on screen, in frame pixels.
- `--src`: the size of the source buffer. It must differ from the
  destination size, otherwise scaling cannot be told apart (exit 64).
- `--pattern quadrants`: plane_commit's pattern, red green / blue white
  (top-left, top-right, bottom-left, bottom-right). `--pattern checker`:
  white and red cells of `--cell` source pixels, starting white at the origin.
- `--background`: colour outside planes (default black). It must differ from
  every pattern colour by more than `--tol`.

## Verdicts

| First line | Exit | Meaning |
|---|---|---|
| `UPSCALED` | 0 | the pattern, stretched over the destination, matches |
| `UNSCALED` | 1 | the pattern at source size at the destination origin matches (cropped if the source is larger than the destination; background beyond it) |
| `ABSENT` | 2 | the destination shows only the background |
| `INCONCLUSIVE` | 3 | nothing matches: wrong rectangle, rotation or reflection, colour shift. Not a pass |

Usage and input errors exit 64. The following lines list the match fraction
of each hypothesis.

## How it judges

For each hypothesis it predicts the colour at sample points inside the
destination (about 30000 samples) and counts samples within `--tol` per
channel of the frame. Samples within `--blur` frame pixels of a predicted
region boundary are skipped, so KVM blur and scaler filtering at edges do not
count. A hypothesis wins at a match fraction of `--min-match` or more; the
order tested is absent, upscaled, unscaled.

Limits: it does not detect a rotation or reflection (use
`ltdc-picture-expect.py` for transforms), a source drawn off-origin when
unscaled, or a partially scaled result; those give `INCONCLUSIVE`. Raise
`--tol` for a washed-out camera, never to turn a failure into a pass.

## Test

`bash scripts/ltdc-scale-expect.test.sh` draws synthetic frames (with a 3-tap
blur) for each verdict, a cropped case, an `INCONCLUSIVE` case and the usage
errors. A synthetic frame checks this tool; it is not a board observation.
