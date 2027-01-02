# presented-stills-compare

Do two or more KVM stills of `drm-harness rotate`, one per blender mode, show
the same picture? The moving white bars make the files differ, so the script
leaves the bars out and compares what stays still.

```
presented-stills-compare.py [--tol-mean N] [--tol-spread N] [--tol-edge N] STILL STILL [STILL ...]
```

Python 3 standard library only. Reads baseline JPEG (`jpeg_decode.py`) and PNG
(the decoder of `still-pattern-check.py`). A 1920x1080 still takes about 2 s.

## The scene it expects

From `tools/drm-harness/src/scenarios.rs` (`rotate`) and `draw.rs`: a blue base
over the whole output, a red overlay (opaque, or premultiplied half-alpha) at a
quarter of the output, half its size, and one full-height bar moving in each
layer (32 px of 1920; white, grey with the `camera` palette). Through a
translucent overlay the base's bar also shows, in a lighter shade.

## What is compared

For every pair of stills, one line each:

| line | compared | option (default) |
|---|---|---|
| `region=base` | mean colour (largest channel difference) and spread (largest channel standard deviation) outside the overlay | `--tol-mean` (1), `--tol-spread` (1), colour steps |
| `region=overlay` | the same inside the overlay | same |
| `region=edges` | the four edges of the overlay rectangle | `--tol-edge` (2), picture pixels |

Left out of both regions: the bars, 16 px beside every bar and overlay edge, and
the bottom 8 rows of the base. A `STILL:` line per still gives the rectangle and
the bar columns found. The last line is `VERDICT: PASS` or `VERDICT: FAIL`.
Exit: 0 PASS, 1 FAIL, 2 usage or input error (unreadable or damaged file, fewer
than two stills, stills of different sizes).

A still **without the scene** gives
`FAIL still=PATH the scene is not visible: REASON`, and is not paired. The
reasons are: a base that is not blue, a middle that is not red, no rectangle
near a quarter to three quarters of the picture, stripes that are not a bar, or
a region where less than 90 % of the pixels share its colour.

## Why these defaults

Observed on 2027-01-01 on the committed 1920x1080 stills of the scene (Pi 5,
OK3572-C, SL1680; also one Armadillo-X2 pair, one reTerminal and one
STM32MP257F-DK still):

- With the exclusions above, every region's spread was 0.000.
- Stills of one board's session had the same region means (to the 0.1 printed).
- The exclusions matter. With 4 px beside edges and bars, the spread of one
  session's base varied between 1.3 and 3.3 with the bar position. With 16 px but
  the bottom rows kept, it was still up to 3.2: the captures differ from the
  base colour by several steps in rows 1072..1079. With 8 px, overlay spreads
  were 0.6 to 0.9 (JPEG ringing from the edge).
- Means differ between boards (overlay red 194 to 209, base red 3 to 19).
  Compare stills of **one board and one KVM session** only.

So 1 colour step for mean and spread is a margin above the 0 measured, and 2 px
for edges allows a pixel of JPEG or scaler blur on each side (measured: 0).
A KVM that scales or recompresses more may need wider values; say so on the
page that uses them.

## What a PASS does not show

- A still is **one frame** through a capture device. It says nothing about the
  other frames, tearing, timing or flicker.
- The capture is lossy (JPEG, colour conversion, chroma subsampling).
  **Differences of a few colour steps are not visible in it**; byte equality of
  the blend is what the host tests and the vkms CRC test are for.
- The excluded pixels are not judged: the 16 px band along the overlay's edges
  and beside the bars (a defect only there passes, unless it moves an edge), the
  bottom 8 rows, and the bars themselves, including the base bar seen through a
  translucent overlay.
- A bar is found by its column means, not by its full height. A narrow bright
  defect tall enough to move them by more than 32 steps (about a fifth of the
  overlay's height on a red overlay) is left out as a bar, if the overlay has no
  more than two such runs, also where an opaque overlay has only one bar.
- It does not show which blender mode was running. The log does.

## Limit: both bars at one edge

If the overlay's bar is at a side edge of the overlay **and** the base's bar
crosses that same edge, the two look like one bar and the edge is found up to a
bar's width inside. The result is a false `FAIL region=edges`, with
`overlay-bar=none` or a narrow overlay bar in that still's `STILL:` line. Take
another still.

## Test

`sh scripts/presented-stills-compare.test.sh` builds synthetic PNGs (no
fixtures).
