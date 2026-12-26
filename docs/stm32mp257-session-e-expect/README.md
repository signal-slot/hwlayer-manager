# STM32MP257F-DK session E: camera-check EXPECT files

Host-side files for judging the session-E KVM stills with `scripts/camera-check.py`. Every file is a **prediction** (inferred), not a board result; nothing here is M1, M2 or M3 evidence. The format is the one of `scripts/camera-check-README.md` (JSON; the script reads any file name, so the `.expect` extension is only this directory's convention).

## Q-04: NV12 quadrants on plane 42

Source: [`../stm32mp257-nv12-colour-prediction.md`](../stm32mp257-nv12-colour-prediction.md) (predicted RGB, inferred; BT.2020 is not offered, so four pairs). `plane_commit` writes BT.601 limited data, so the 601 limited file is the data's own encoding and the driver default; the other three are deliberate mismatches.

| File | `COLOR_ENCODING` | `COLOR_RANGE` | red | green | blue | white |
| --- | --- | --- | --- | --- | --- | --- |
| `q04-bt601-limited.expect` | BT.601 (default) | Limited range (default) | 255, 1, 0 | 0, 254, 0 | 0, 0, 255 | 255, 255, 255 |
| `q04-bt601-full.expect` | BT.601 | Full range | 239, 15, 15 | 12, 237, 13 | 16, 15, 240 | 235, 235, 235 |
| `q04-bt709-limited.expect` | BT.709 | Limited range | 255, 25, 0 | 0, 215, 0 | 0, 15, 255 | 255, 255, 255 |
| `q04-bt709-full.expect` | BT.709 | Full range | 255, 37, 11 | 0, 202, 7 | 13, 28, 249 | 235, 235, 235 |

Layout of each file: `"rotation": 0`, `"panel": "full"` (a KVM still shows the screen edge to edge), `"tolerance": 15` (the prediction page's handoff). Four regions, each 0.3 x 0.3 of the picture and clear of the cross where the quadrants meet:

| Region | `rect` (u0, v0, u1, v1) |
| --- | --- |
| `q04_red_quadrant` (top left) | 0.1, 0.1, 0.4, 0.4 |
| `q04_green_quadrant` (top right) | 0.6, 0.1, 0.9, 0.4 |
| `q04_blue_quadrant` (bottom left) | 0.1, 0.6, 0.4, 0.9 |
| `q04_white_reference` (bottom right) | 0.6, 0.6, 0.9, 0.9 |

The white quadrant is the neutral reference: read its measured colour first. A grey cast there is the KVM's own error and has to be taken into account before the chroma of the other three is judged. Limited versus full range shows in white alone (255 against 235).

The session sets `COLOR_ENCODING` and `COLOR_RANGE` explicitly on plane 42 (their current values are not recorded), takes one still per pair, and runs it against **all four** files. The nearest prediction, that is the file with distances inside 15, is the evidence; if no file passes, report the measured colours and distances and do not widen the tolerance. A pass only means the colours are within 15 of that prediction.

Command (no `--rotation` or `--panel` needed, the files carry them; `STILL` is the KVM still after `scripts/strip-photo-meta.py`):

```
for p in bt601-limited bt601-full bt709-limited bt709-full; do
  python3 scripts/camera-check.py STILL docs/stm32mp257-session-e-expect/q04-$p.expect; echo "$p exit $?"
done
```

Exit 0 = VERDICT PASS, 1 = FAIL, 2 = input error. Add `--json` for the numbers. Without Pillow, `camera-check.py` reads PNG, PPM and baseline JPEG only.

Offline check (2026-12-26): a synthetic PNG of each prediction passes its own file and fails every other file, so the four are mutually separable at tolerance 15 on the prediction (a real still has camera error on top).

## Q-01: twoplane default, both `--swap-z` phases, `--plane-alpha 32768`

Source of the colours: [`../stm32mp257-twoplane-alpha-prediction.md`](../stm32mp257-twoplane-alpha-prediction.md) (1920x1080, the sample points of `twoplane.rs` `samples()`). Each file is camera-check JSON (`.json`) with `rotation 0`, `panel full` and `tolerance 15`, and eight regions of 48x48 pixels around the prediction's sample points: background, red block, blue block, green uncovered, opaque over green, opaque over background, translucent over green, translucent over background. The files run as `python3 scripts/camera-check.py STILL.jpg docs/stm32mp257-session-e-expect/FILE.json`.

Tolerance 15: the prediction page names no other value for these files. It warns that KVM colour shifts of 20 to 35 on saturated colours were seen on another board (BCM2712), so a FAIL on an unblended region (background, blocks) first points at the capture, not the driver; compare those first.

| File | Picture | Grab time |
| --- | --- | --- |
| `q01-default.json` | `twoplane --frames 600 --swap-z`, phase 1 (also the plain default run), overlay on top, plane alpha 65535 | about 2 s, before the swap |
| `q01-swapz-phase1.json` | same picture as `q01-default` (kept as its own file for the session page) | before the `SWAPZ at frame 300` log line |
| `q01-swapz-phase2.json` | layers exchanged: overlay hidden, all eight regions are the unblended colours | after the `SWAPZ at frame 300` log line |
| `q01-alpha32768.json` | `--plane-alpha 32768`, overlay on top | about 2 s |

**Which blend result the session uses.** The prediction gives two results for the translucent half: the *straight hardware* blend of the premultiplied buffer (`#407f40`, `#501050`; Q1b `#20bf20`, `#381838`) and the *premultiplied hardware* result, which equals twoplane's own EXPECT (`#807f80`, `#901090`; Q1b `#40bf40`, `#581858`). The session sets no `--blend`; on this board the planes offer only premultiplied, so twoplane runs with blend mode **premultiplied** and writes a premultiplied buffer. The plain files (`q01-default`, `q01-swapz-phase1`, `q01-alpha32768`) carry the **straight-hardware** colours, the prediction's expected picture. The `-premulhw` files (`q01-default-premulhw`, `q01-swapz-phase1-premulhw`, `q01-alpha32768-premulhw`) carry the premultiplied-hardware alternative. A still that passes a plain file supports straight alpha; one that passes a `-premulhw` file contradicts the CRC evidence and must be reported. `q01-swapz-phase2` has one version: that picture is the same under both readings. The opaque regions and the unblended regions are the same in both versions.

Margins: Q1a straight against premultiplied differ by 90.5 in each translucent region (clear at 15). Q1b differ by 45.3 (clear at 15, and the plain Q1b file also separates from Q1a: `#20bf20` against `#407f40`, 78.4).

If the camera still shows the overlay in phase 2 (or hides it in phase 1), `BOR` orders the other way; judge by the grab time against the log line.

### Offline check (2026-12-26)

Synthetic 1920x1080 PPM images painted from the prediction (standard library only) pass their own file and fail a swapped z order and the other blend reading:

| Image | File | Verdict |
| --- | --- | --- |
| Q1a straight | `q01-default`, `q01-swapz-phase1` | PASS |
| Q1a premultiplied-hw | `q01-default-premulhw` | PASS |
| phase 2 (overlay hidden) | `q01-swapz-phase2` | PASS |
| Q1b straight | `q01-alpha32768` | PASS |
| Q1b premultiplied-hw | `q01-alpha32768-premulhw` | PASS |
| phase 2 image | `q01-swapz-phase1`, `q01-default`, `q01-alpha32768` | FAIL |
| phase 1 image | `q01-swapz-phase2` | FAIL |
| Q1a / Q1b straight image | the `-premulhw` file | FAIL |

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
