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
