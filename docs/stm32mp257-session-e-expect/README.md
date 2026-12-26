# STM32MP257F-DK session E: camera-check EXPECT files

Portability evidence only; not M1, M2 or M3. The files are inputs to
`scripts/camera-check.py` (JSON, panel `full`, rotation 0, as for the KVM stills).

## Q-05: plane 34 upscaled (`src=960x540` to `dst=0,0,1920,1080`)

Prediction: `docs/stm32mp257-upscale-prediction.md`. Judge with:

```sh
python3 scripts/camera-check.py GRAB docs/stm32mp257-session-e-expect/q05-scaled.json --rotation 0 --panel full
python3 scripts/camera-check.py GRAB docs/stm32mp257-session-e-expect/q05-unscaled.json --rotation 0 --panel full
```

| File | Outcome | Picture it expects |
|---|---|---|
| `q05-scaled.json` | (a) scaler works | eight bars (white, yellow, cyan, green, magenta, red, blue, black) across the full mode, 240 px each |
| `q05-unscaled.json` | (c) accepted, not scaled | the same bars at 1:1 in the top-left 960x540 (120 px each); content elsewhere is not judged |

- Tolerance 25 (RGB distance, region mean). Each region is the middle of a bar
  (scaled: 0.06 of the width in a 0.125 bar; unscaled: 0.024 in a 0.0625 bar), so
  the ~2 px bilinear edge ramps are never sampled. Filtering is judged by eye on
  the grab; write the ramp width in pixels on the session page.
- (b) refused commit (`TEST_ONLY`/`COMMIT` errno 22): there is no picture to
  judge. The session records the errno and the `CRTC active` and `RECOVER` lines
  instead; both files are expected to FAIL then, which is not a result.
- Both files FAIL together if the picture is neither (a) nor (c) (garbage,
  shifted); look at the grab.
- Offline check: each file passes its own synthetic image and fails the other
  (1920x1080 PPM from the standard library; not committed).
