# still-pattern-check

Judges KVM stills (PNG) on the host. A picture is only evidence together with
its log; this tool is the picture half for AFBC and cursor runs. It adds to
`camera-check` and replaces nothing.

Decoder: **built-in pure-Python PNG decoder** (8-bit gray, palette, RGB, RGBA,
gray+alpha; all five filter types; zlib from the standard library). Pillow is
used instead when it is installed (any format it reads). No network.

```
still-pattern-check.py regions PNG SPEC.json [--mode WxH]
still-pattern-check.py locate  PNG --color R,G,B|#rrggbb [--tol N] [--min-pixels N]
                               [--expect-box x,y,w,h±tol] [--mode WxH]
```

Exit: 0 `VERDICT: PASS`, 1 `VERDICT: FAIL`, 2 usage or input error (message on
stderr), matching camera-check.

## regions

Spec JSON: `{"unit": "frac"|"px", "tolerance": 40, "max_stddev": 60,
"regions": [{"name": "blk0", "rect": [x, y, w, h], "expect": [r,g,b]}]}`.
`frac` rects are fractions of the frame; `px` rects are in display-mode pixels.
Per region: `PATTERN: PASS|FAIL region=NAME mean=r,g,b expected=r,g,b dist=.. tol=.. stddev=..`.
A region passes if the mean is within `tolerance` (RGB distance) of `expect`
and the per-channel standard deviation is at most `max_stddev` (null disables):
a correct decode of known coloured blocks is flat, garbage is noisy, black
misses the colour. Both settings can be overridden per region.

## locate

Finds pixels within `--tol` of the colour; prints
`LOCATE: bbox=x,y,w,h centroid=cx,cy count=N ...` in display-mode pixels.
With `--expect-box` every bbox component must be within the tolerance
(`LOCATE: PASS|FAIL expect-box=...`). Without a match: `LOCATE: none`, FAIL.
Use it for cursor position and scaled size.

## --mode

KVM stills may be captured at a resolution that differs from the display mode.
`--mode WxH` is the display mode: `px` regions, `--expect-box` and the reported
bbox/centroid are in that mode's pixels and are scaled by picture/mode.

## Test

`scripts/still-pattern-check.test.sh` generates synthetic PNGs (no fixtures):
pass, black, garbage, all filter types, rescaling, cursor box.
