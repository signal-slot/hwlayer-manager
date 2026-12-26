# STM32MP257F-DK session E: camera-check EXPECT files

## Q-02 and Q-03 transforms (quadrants pattern)

Written 2026-12-26. **Predictions turned into EXPECT files; no board was used and nothing here is a measurement.** The colours come from `docs/stm32mp257-transform-prediction.md` (sections 2 and 4, predicted 2026-12-26). A file passing a real KVM still is the first observation; until then these files only encode the prediction.

| File | Plane, window (on 1920x1080) | Transform | Top left | Top right | Bottom left | Bottom right |
| --- | --- | --- | --- | --- | --- | --- |
| `q02-p34-rotate180.json` | 34, `0,0 1920x1080` | rotate-180 | white | blue | green | red |
| `q02-p34-reflectx.json` | 34, `0,0 1920x1080` | reflect-x | green | red | white | blue |
| `q03-p42-reflectx.json` | 42, `640,300 640x480` | reflect-x | green | red | white | blue |
| `q03-p42-reflecty.json` | 42, `640,300 640x480` | reflect-y | blue | white | red | green |
| `q03-p42-reflectxy.json` | 42, `640,300 640x480` | reflect-x+reflect-y | white | blue | green | red |
| `q03-p49-reflectx.json` | 49, `800,420 320x240` | reflect-x | green | red | white | blue |
| `q03-p49-reflecty.json` | 49, `800,420 320x240` | reflect-y | blue | white | red | green |
| `q03-p49-reflectxy.json` | 49, `800,420 320x240` | reflect-x+reflect-y | white | blue | green | red |

- **Format.** camera-check's JSON EXPECT (`panel` `full`, `rotation` 0 for an upright KVM still, `tolerance` 40, four `regions`). Run `python3 scripts/camera-check.py GRAB FILE.json`; exit 0 = PASS, 1 = FAIL, 2 = input error.
- **Regions.** The middle half (in each direction) of each of the four quadrants of the layer's window, as fractions of the full panel. Each region is far from the other three colours (nearest pair about 360 in RGB), so a wrong transform fails all four regions, not one.
- **Source picture.** `plane_commit` with `pattern=quadrants` (red, green / blue, white), full alpha, no `bars` layer, a `zpos` on every layer.
- **One layer per request.** Judge plane 42 and plane 49 in separate requests so plane 49 does not cover plane 42's regions. The files check only the window, not the area around it. A different layout (another mode or window) needs the rects recomputed.
- **Rotate-180 and reflect-x+reflect-y** give the same picture (prediction page, E5), so `q02-p34-rotate180.json` and the `reflectxy` files list the same colours; they differ only in the window.
- **Offline test.** Each file was run against synthetic PPM pictures made with python3's standard library (the window with the transform applied on a grey background): it passes its own transform (exit 0), and fails the untransformed pattern and the most likely wrong transform (exit 1): reflect-x for rotate-180 (one flip missing), the other single flip for reflect-x and reflect-y, and reflect-x alone for reflect-x+reflect-y.
- **Tag.** All colours: predicted 2026-12-26 (inferred from the prediction page, itself read from `plane_commit` source). Not M1, M2 or M3.
