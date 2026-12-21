# ltdc-nv12-colour-expect

Offline helper for the STM32MP257F-DK session C item "NV12 colours on plane 42
with COLOR_ENCODING and COLOR_RANGE recorded". Python 3, standard library only.
No board and no KVM access. Everything it prints is a **prediction (inferred)**,
never an observation.

## Coefficient source

The four coefficient pairs (BT.601 and BT.709, limited and full range) are the
`LTDC_L1CYR0R` / `LTDC_L1CYR1R` words of
[`docs/stm32mp257-ltdc-yuv-csc-short.md`](../docs/stm32mp257-ltdc-yuv-csc-short.md)
(table "Coefficients and registers written", `ltdc.c` of mainline v6.18, equal to
ST's 6.6 words). The hardware's own formula is not in the driver: the model is
luma rescaled by 255/219 when limited, chroma factors = word / 256, clamp, round
to nearest. Expect about +-2 of rounding. The expected quadrant colours agree with
the table "Expected RGB of the NV12 test colours" of that note.

## Use

```sh
# expected RGB, four combinations, for plane_commit's NV12 quadrants
python3 scripts/ltdc-nv12-colour-expect.py table --pattern quadrants
# the same for one Y,Cb,Cr
python3 scripts/ltdc-nv12-colour-expect.py table --yuv 82,90,240

# judge a captured frame (PPM P6, or 8-bit non-interlaced PNG)
python3 scripts/ltdc-nv12-colour-expect.py judge frame.png --pattern quadrants \
    --plane 640,300,640x480            # the plane's destination on the frame
python3 scripts/ltdc-nv12-colour-expect.py judge frame.ppm --yuv 82,90,240 \
    --region X,Y,W,H [--tolerance 12]
```

`--pattern quadrants` is `plane_commit ... format=NV12,pattern=quadrants`
(red, green, blue, white converted to BT.601 limited Y,Cb,Cr; see
`3ec4792b:docs/stm32mp257-session-c-runbook.md` section 4, layer `N`). The judged region
is the central half of each quadrant of the plane; the plane must be unrotated
and unreflected. The frame must be at output resolution (a scaled KVM capture
needs the plane rectangle scaled the same way).

The judge averages each region, then for each of the four combinations takes the
largest per-channel difference over all colours. It prints them best first, a
`VERDICT:` line naming the best combination, and a `TIE:` line when several are
within the tolerance (white never separates the encodings; red, green and blue
do, by 15 to 40 levels).

Exit status: 0 = best combination within tolerance, 1 = none within tolerance,
2 = input error.

## Limits

- A mismatch between the data's encoding (BT.601 limited) and the plane's
  setting is what the table shows; the judge says which setting the picture
  looks like, and the plane's `COLOR_ENCODING`/`COLOR_RANGE` values must still be
  read from `props` and recorded separately.
- Camera or KVM colour casts larger than the tolerance give "no combination".
  Do not widen the tolerance to hide a defect.

## Test

`bash scripts/ltdc-nv12-colour-expect.test.sh` builds synthetic frames (PPM and
PNG) for each of the four combinations and checks that the judge picks that
combination, plus the tie, no-match and input-error exits.
