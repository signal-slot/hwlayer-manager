# Session E: camera-check EXPECT files

Host-side files for judging the STM32MP257F-DK KVM stills with `scripts/camera-check.py`. Every colour is a **prediction** (inferred, 2026-12-26), not a measurement. Results are portability evidence only, never M1, M2 or M3. No board addresses, serials or credentials are in these files.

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
