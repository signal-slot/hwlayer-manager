# STM32MP257 NV12 quadrants: predicted RGB per COLOR_ENCODING / COLOR_RANGE (Q-04)

Date: 2026-12-26. **No board result is claimed.** The NV12 colours on plane 42 are **not measured**; this page is a host-side prediction for the Q-04 KVM still. Every row is **portability evidence only, never M1, M2 or M3**. Tags: **read from source** (a fact the driver or `plane_commit` states) or **inferred** (a conclusion or arithmetic from it).

Sources, all existing pages, not repeated: [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md) (ST 6.6 tree, `548f960c`), [`stm32mp257-ltdc-yuv-csc-short.md`](stm32mp257-ltdc-yuv-csc-short.md) (mainline v6.18) and [`stm32mp257-nv12-colour-props-gap.md`](stm32mp257-nv12-colour-props-gap.md) (the engine does not set the properties).

## Driver facts used

| Fact | Value | Tag | Where |
| --- | --- | --- | --- |
| Encodings and ranges offered | BT.601 and BT.709; limited and full. **BT.2020 is not offered** (`/* BT2020 not supported */`), so there are four combinations, not six. | read from source | `ltdc.c` 2215-2224 and 782-800 (ST 6.6); 1632-1635 and 486 (v6.18) |
| **Driver default** | **BT.601, limited range**: the `default_encoding` / `default_range` arguments of `drm_plane_create_color_properties`, and also the fallback for an out-of-set value | read from source | `ltdc.c` 2215-2224 and 986-996 (ST 6.6); 1636-1637 and 668-679 (v6.18) |
| Coefficients | Four pairs of `LTDC_L1CYR0R/1R` words, identical in both trees (table in the two pages above) | read from source | `ltdc.c` 783-797 (ST 6.6); 470-485 (v6.18) |
| Limited range | `LxPCR_YREN` (luma rescale) is set exactly when the range is limited | read from source | `ltdc.c` 969-973 (ST 6.6); 651-652 (v6.18) |
| Hardware formula, rounding | Not in the driver. The model below (scale 1/256, luma `(Y-16)*255/219` when limited) is the one of the two pages above. Expect ±1 to ±2 | inferred | |
| Properties present | Planes 34 and 42 only; plane 49 has neither. Plane 42 is the only NV12 plane | observed 2026-11-27 / 2026-11-28 (quoted in the YUV source page) | `docs/platform-capabilities.md` (STM32MP257 section) |
| Current values on plane 42 | Not recorded in any listing. The board item must read them (`modetest -p` or `drm_info`) and set them explicitly for each run | gap, observed 2026-11-28 | `stm32mp257-ltdc-yuv-source.md`, "What the board advertises" |

## Source data: plane_commit's quadrants

`plane_commit` with `format=NV12,pattern=quadrants` writes BT.601 limited-range data: top left red (82, 90, 240), top right green (144, 54, 34), bottom left blue (41, 240, 110), bottom right white (235, 128, 128), as (Y, Cb, Cr). One CbCr pair serves a 2x2 block from its top-left pixel, so each quadrant is flat and chroma interpolation does not matter (read from source: `crates/composition-drm/examples/plane_commit.rs`, header). The data is therefore *correct* for BT.601 limited, and every other combination is a deliberate mismatch.

## The snippet

Run with `python3 -I snippet.py`; standard library only. The coefficients are the four words of the tables above, split into `(b_cb, r_cr, g_cb, g_cr)`.

```python
import itertools, math
Q = {"red": (82, 90, 240), "green": (144, 54, 34), "blue": (41, 240, 110), "white": (235, 128, 128)}
CO = {  # (b_cb, r_cr, g_cb, g_cr) from ltdc_ycbcr2rgb_coeffs, scale 1/256
    ("BT.601", "limited"): (516, 409, 100, 208),
    ("BT.601", "full"):    (454, 359, 88, 183),
    ("BT.709", "limited"): (541, 459, 55, 137),
    ("BT.709", "full"):    (475, 403, 48, 120),
}
def clamp(v): return max(0, min(255, round(v)))
def decode(ycc, enc, rng):
    y, cb, cr = ycc
    b_cb, r_cr, g_cb, g_cr = CO[(enc, rng)]
    yp = (y - 16) * 255 / 219 if rng == "limited" else y   # YREN set only when limited
    r = yp + r_cr / 256 * (cr - 128)
    g = yp - (g_cb / 256 * (cb - 128) + g_cr / 256 * (cr - 128))
    b = yp + b_cb / 256 * (cb - 128)
    return tuple(clamp(v) for v in (r, g, b))
combos = list(CO)
res = {c: {q: decode(v, *c) for q, v in Q.items()} for c in combos}
for c in combos:
    print(c, res[c])
for a, b in itertools.combinations(combos, 2):
    print(a, b, {q: round(math.dist(res[a][q], res[b][q]), 1) for q in Q})
```

## Predicted RGB after the decode (inferred)

Coefficients read from source; formula and rounding inferred. The first column is the driver default and the combination the data was made for. The numbers equal the table in `stm32mp257-ltdc-yuv-csc-short.md`, which was computed independently with `scripts/ltdc-picture-expect.py`.

| Quadrant | Y, Cb, Cr | **601 limited (default)** | 601 full | 709 limited | 709 full |
| --- | --- | --- | --- | --- | --- |
| top left, red | 82, 90, 240 | 255, 1, 0 | 239, 15, 15 | 255, 25, 0 | 255, 37, 11 |
| top right, green | 144, 54, 34 | 0, 254, 0 | 12, 237, 13 | 0, 215, 0 | 0, 202, 7 |
| bottom left, blue | 41, 240, 110 | 0, 0, 255 | 16, 15, 240 | 0, 15, 255 | 13, 28, 249 |
| bottom right, white | 235, 128, 128 | 255, 255, 255 | 235, 235, 235 | 255, 255, 255 | 235, 235, 235 |

## How far apart the combinations are

Euclidean RGB distance between two predictions of the same quadrant, the metric of `scripts/camera-check.py` (`dist`, a region passes when `distance <= tolerance`, default tolerance 40). Output of the snippet; **inferred**.

| Pair | red | green | blue | white | Largest |
| --- | --- | --- | --- | --- | --- |
| 601 limited / 601 full | 26.0 | 24.5 | 26.6 | 34.6 | 34.6 |
| 601 limited / 709 limited | 24.0 | 39.0 | 15.0 | 0.0 | 39.0 |
| 601 limited / 709 full | 37.6 | **52.5** | 31.4 | 34.6 | **52.5** |
| 601 full / 709 limited | 24.1 | 28.2 | 21.9 | 34.6 | 34.6 |
| 601 full / 709 full | 27.5 | 37.5 | 16.1 | 0.0 | 37.5 |
| 709 limited / 709 full | 16.3 | 14.8 | 19.3 | 34.6 | 34.6 |

### Separability at the default tolerance 40 (inferred)

A pair is separable by one EXPECT file when the picture of one combination, judged against the other's EXPECT colours, has a region with distance above the tolerance. Take the prediction as the measured colour, camera error ignored (it only makes the margin worse).

- **Separable at 40: only 601 limited / 709 full**, and only by the green quadrant (52.5). Margin 12.5, which a KVM colour shift can eat.
- **Not separable at 40: the other five pairs.** Their largest distance is 34.6 to 39.0, below 40. In particular, 601 limited versus 709 limited (green 39.0, one level inside the tolerance) and every limited/full pair differ by less than 40 everywhere. At tolerance 40, a picture showing 601 full or 709 limited **passes** an EXPECT built from the 601 limited default.
- White alone separates limited from full (255 against 235, distance 34.6) but not at 40; it never separates 601 from 709 (0.0).
- With a tighter tolerance the pairs open up: every pair's largest distance is at least 34.6, so at tolerance 15 every pair is separable by at least one quadrant, with a margin of 19.6 or more. Tolerance 15 sits above the ±2 rounding of the model but below the spread between combinations; whether the KVM's colour accuracy fits within it is **not known** until the Q-04 still is taken.

## Which EXPECT colours the board item should use (inferred recommendation)

1. **Judge each run against its own prediction**, not against the default alone: set `COLOR_ENCODING` and `COLOR_RANGE` explicitly (the properties' current values are not recorded), and use the column of this page for those values as the `expect` of the four regions (one region per quadrant, inside the quadrant, away from the cross where the quadrants meet).
2. **Primary run: 601 limited**, the driver default and the data's own encoding. EXPECT: red (255, 1, 0), green (0, 254, 0), blue (0, 0, 255), white (255, 255, 255). At the default tolerance 40 this only says "the plane shows roughly the right colours"; it cannot tell the default from 601 full or 709 limited.
3. **To tell combinations apart, use a tolerance of about 15** (`"tolerance": 15` in the EXPECT file), and re-run the same still against the EXPECT of each combination (the `camera-check.py` exit status and distances show which one the picture is nearest to). The nearest prediction, not a pass at 40, is the evidence. If the still passes at 15 for no combination, report the measured colours and the distances; do not widen the tolerance to force a pass.
4. If a second run is spent, take **601 limited and 709 full**: the one pair separable even at 40 (green).
5. The camera's own colour response is a separate error source; a grey or white reference in the same still (the white quadrant) shows how far the KVM is from neutral before the chroma is judged.

If the picture matches none of the four columns, the prediction's reading is to blame first (the ST 6.6 kernel on the board may differ from `548f960c`, or the hardware's luma rescale or rounding differ from the model), not the coefficients, which are read from source. That follows the closing note of `stm32mp257-ltdc-yuv-source.md`.

## Not done here

No board work, no code, no edit of existing pages or of the Q-04 row in `docs/stm32mp257-open-questions.md`. The result of the still goes into the session page and the rollup item, with an observed tag and date.
