# STM32MP257 twoplane: predicted pictures for Q-01 (default, both --swap-z phases, --plane-alpha 32768)

Date: 2026-12-26. **No board result is claimed.** The Q-01 colours are **not measured on a picture**; this page is a host-side prediction for the session-E KVM stills. Every row is **portability evidence only, never M1, M2 or M3**. Tags: **read from source** (a fact a file states) or **inferred** (a conclusion or arithmetic from it). Every row of the tables carries the tag and the date 2026-12-26, the day it was read or computed.

Sources, not repeated here: [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md) (ST 6.6 `ltdc.c`, pin `548f960c`; its line numbers are quoted as `ltdc.c:N`; the file is not in this tree, so those lines were not re-read today), the session-C runbook (`git show 3ec4792b:docs/stm32mp257-session-c-runbook.md`, section 3, for the commands, not restored), `scripts/alpha-mode-expect.py`, `scripts/camera-check.py`. `twoplane.rs:N` is `crates/composition-drm/examples/twoplane.rs` at commit `179e2526`.

## The commands (read from source, 2026-12-26)

Runbook section 3, "Part 1, Q1" (three pictures' worth of runs; the picture times are the runbook's):

| Run | Command | Pictures | Phases |
| --- | --- | --- | --- |
| Q1a | `twoplane /dev/dri/card0 --frames 600 --swap-z` | about 2 s and about 7 s after the start | normal, swapped |
| Q1b | `twoplane /dev/dri/card0 --frames 600 --plane-alpha 32768` | about 2 s (and about 7 s as a stability check) | normal |

The "twoplane default" of the item text is Q1a's first phase (no option changes the picture before the swap). The swap happens at frame `frames / 2` = 300, about 5 s in (`twoplane.rs:1606-1610`; session A: `swapped_at=300`).

## What the harness sets (read from source, 2026-12-26)

| Fact | Value | Where |
| --- | --- | --- |
| Colours | background `#202020`, red `#ff0000`, green `#00ff00`, blue `#0000ff`, white `#ffffff`, yellow `#ffff00`, magenta `#ff00ff`; translucent pixel alpha `0x80` | `twoplane.rs:116-125` |
| Layers | layer 0: full-output opaque background (format XRGB8888 first choice), z `[0, 1]` at the start; layer 1: ARGB8888 overlay, `alpha = --plane-alpha` (default 65535), `blend = look.blend` | `twoplane.rs:1470-1480`, `1595`, `1655-1680` |
| **Blend mode the harness sets** | `--blend` not given, so: no alpha format gives `Opaque`; else `Premultiplied` if any overlay plane offers it; else `Coverage`; else `Opaque`. The generic profile reports `Premultiplied` only on every LTDC plane (no `pixel blend mode` property, see below), so the default is **premultiplied** | `twoplane.rs:1493-1502`; offering: `stm32mp257-ltdc-blend-source.md` section 3 (`ltdc.c`: `drm_plane_create_blend_mode_property` is never called); board record `docs/platform-capabilities.md` row "Blend modes" (observed 2026-11-28, the planes list premultiplied only) |
| Background plane blend | `Opaque` if the format is known opaque (XRGB8888 is) | `twoplane.rs:1509-1514` |
| Buffer contents | with `Premultiplied` and an alpha format, the translucent half stores `round(c * alpha / 255)` per channel: magenta at `0x80` is stored **`#800080`**; the opaque half is stored `#ffff00` | `twoplane.rs:345-352`, `636-653` |
| `--profile` | only `generic` or `imx95`; the `Stm32Ltdc` profile (which claims `Coverage` and would make the harness write non-premultiplied buffers) cannot be selected from twoplane, and `--blend coverage` is refused on this board by the planner (`NoPlane ... BLEND`, `committed=0`, observed 2026-11-28 in `docs/platform-capabilities.md` row "Harness re-run alongside the KVM attempt") | `twoplane.rs:201-206`; `crates/composition-drm/src/profile.rs:195-203` |
| Plane use | layer 0 on plane 34 (primary, zpos 0), layer 1 on plane 42 (overlay, zpos 1), plane 49 unused; after the swap, layer 1 on plane 34 at zpos 0 and layer 0 on plane 42 at zpos 1 | observed 2026-11-28 in `docs/stm32mp257-ltdc-session-2026-11-28.md` lines 90-95 (the plan printout); the swap `z = [1, 0]` is `twoplane.rs:1606-1610` |

The harness's own EXPECT lines use the **KMS premultiplied equation** (`Look::over`, `twoplane.rs:355-377`): `out = pa*s + (1 - pa*fa)*under`, with `s` the stored (premultiplied) channel, `pa` = plane alpha / 65535, `fa` = pixel alpha / 255. What the LTDC does is a different equation (next section), so EXPECT and the predicted picture differ in the translucent regions.

## What the hardware does (the blend, premultiplied and non-premultiplied)

| Fact | Value | Tag | Where |
| --- | --- | --- | --- |
| Blend factors | Alpha-format plane: `BF1 = PAxCA`, `BF2 = 1-PAxCA`; format without alpha: `BF1 = CA`, `BF2 = 1-CA`. Fixed by the driver, not a property | read from source | `ltdc.c:1825-1828`, constants `229-231`, `260-263` (blend-source page, section 3) |
| Equation | `out = Cs*(Ap*CA) + Cd*(1 - Ap*CA)`: **straight (non-premultiplied)**. The factor names give it; the source has no formula | inferred | blend-source page, section 3 |
| Agreement with a measurement | Output-CRC measurements of sessions A and B fit straight alpha on plane 42 (Q2 row, platform-capabilities "Q2, straight or premultiplied alpha", observed 2026-11-27, CRC not picture) | observed 2026-11-27 (CRC); read here as evidence for the inference above | `docs/platform-capabilities.md` row "Q2" |
| Constant alpha | `CACR = alpha >> 8`: 65535 gives 255, **32768 gives 128 (0x80)**; the factor is 128/255 = 0.50196, not 0.5 | read from source (register write); the divisor 255 inferred | `ltdc.c:227`, `1818-1820`, `259` |
| zpos | mutable on every plane (hardware 4.x, `dynamic_zorder`), written as `BOR = normalized_zpos`; the bottom layer's blend is not forced opaque by a separate rule, so layer 0's `CA = 0xff` with `BF2 = 0` replaces the black `BCCR` | read from source | `ltdc.c:1836-1839`, `2258-2261`, `2305-2308`; `BCCR` black `ltdc.c:1263` |
| Direction of `BOR` (a larger value on top) | The source does not state it; DRM's "higher on top" and the field name suggest it. **Q1a's swapped phase decides it** | inferred | blend-source page, section 4 |
| Rounding of the 8-bit blend | Not in the driver; allow one level of difference per channel | inferred | |

Under straight blending a premultiplied buffer is darkened twice: once when `twoplane` stores `c * alpha / 255`, once when the hardware multiplies by `Ap * CA` again. If instead the controller blended premultiplied, the picture would equal twoplane's EXPECT. That is the question these pictures answer.

## Geometry at 1920x1080 (read from source, 2026-12-26; the mode is observed 2026-11-28)

The mode on HDMI-A-1 was 1920x1080@60.000 Hz (`docs/platform-capabilities.md`, row "Harness re-run alongside the KVM attempt", observed 2026-11-28). With `w = 1920`, `h = 1080` and `Scene::new` (`twoplane.rs:431-466`) in integer arithmetic (computed with a short script, 2026-12-26):

| Region | Rectangle x, y, width, height |
| --- | --- |
| red block | 192, 135, 384, 540 |
| green block | 768, 135, 384, 540 |
| blue block | 1344, 135, 384, 540 |
| overlay (dst) | 960, 270, 384, 540 (buffer 384x540, so 1:1) |
| overlay upper half, opaque yellow | overlay rows 0-269 |
| overlay lower half, translucent magenta | overlay rows 270-539 |
| bar strip | y 864 to 1025; bar 48 wide, moves 16 per frame |
| counter squares | 16x16 squares in the overlay's upper right, from overlay x 196, gap 4 |

The overlay covers green's right half (x 960 to 1151) and background to its right (x 1152 to 1343). The sample points of `samples()` (`twoplane.rs:500-531`), which become the EXPECT regions of `twoplane-expect.py`: background (96, 756); red block (384, 405); blue block (1536, 405); green uncovered (864, 405); opaque over green (1056, 405); opaque over background (1248, 405); translucent over green (1056, 607); translucent over background (1248, 675).

## Predicted RGB per region

"EXPECT" is what `twoplane` prints (premultiplied equation, `twoplane.rs:355-377`; the colours equal `scripts/alpha-mode-expect.py` model `premultiplied`). "Predicted picture" is the straight hardware blend of the stored buffer with `CA` as in the table above, rounded to nearest (inferred, 2026-12-26; the last digit may differ by one). Distance is the Euclidean RGB distance that `camera-check.py` computes (`scripts/camera-check.py`, report columns `measured`, `expected`, `distance`), PASS when it is at most the tolerance, default 40.

### Q1a, normal phase (default, about 2 s): plane alpha 65535, overlay on top

Plane 34 carries the background at `BOR 0`; plane 42 the overlay at `BOR 1` (z `[0, 1]`, `twoplane.rs:1595`). Tag for every row: **inferred**, 2026-12-26, from the sections above.

| Region | EXPECT | Predicted picture | Distance | At tolerance 40 |
| --- | --- | --- | --- | --- |
| background | `#202020` | `#202020` | 0 | PASS |
| red block | `#ff0000` | `#ff0000` | 0 | PASS |
| blue block | `#0000ff` | `#0000ff` | 0 | PASS |
| green block uncovered | `#00ff00` | `#00ff00` | 0 | PASS |
| overlay opaque over green | `#ffff00` | `#ffff00` (`Ap*CA = 1.0`) | 0 | PASS |
| overlay opaque over background | `#ffff00` | `#ffff00` | 0 | PASS |
| overlay translucent over green | `#807f80` | **`#407f40`** (`0.502*#800080 + 0.498*#00ff00` = 64, 127, 64) | 90.5 | **FAIL** |
| overlay translucent over background | `#901090` | **`#501050`** (`0.502*#800080 + 0.498*#202020` = 80, 16, 80) | 90.5 | **FAIL** |

### Q1a, swapped phase (about 7 s): the two layers exchanged

After frame 300 layer 1 (overlay) is on plane 34 at zpos 0 and layer 0 (background) on plane 42 at zpos 1 (`twoplane.rs:1606-1610`). Plane 42 now holds the XRGB8888 background with `BF1 = CA = 1.0`, `BF2 = 0` (`ltdc.c:1825-1828`), so it hides plane 34 completely. **All eight regions equal their unblended colours; the overlay is not visible, and neither are its counter squares.**

| Region | EXPECT (twoplane, phase swapped) | Predicted picture | Distance | At 40 |
| --- | --- | --- | --- | --- |
| background, red, blue, green uncovered | block or background colour | the same | 0 | PASS |
| overlay opaque over green | `#00ff00` (the green block) | `#00ff00` | 0 | PASS |
| overlay opaque over background | `#202020` | `#202020` | 0 | PASS |
| overlay translucent over green | `#00ff00` | `#00ff00` | 0 | PASS |
| overlay translucent over background | `#202020` | `#202020` | 0 | PASS |

(EXPECT from `expected_at(..., overlay_on_top = false)`, `twoplane.rs:480-492` and `596-613`.) Rows tagged **inferred**, 2026-12-26. The dependence on `BOR` direction is the open point: if a larger `BOR` were blended first, the overlay would stay visible in the "swapped" picture and the normal phase would show it hidden; each of the two stills would then fail against the other's EXPECT. **A grab taken before the swap that does not show the overlay is not a plane-order finding**: check the grab time against the `SWAPZ at frame 300` line of the log.

### Q1b, `--plane-alpha 32768`, normal phase, overlay on top

`CACR = 0x80` on plane 42 only (`ltdc.c:1818-1820`); plane 34 keeps `0xff`. Overlay factor for the opaque half is `128/255 = 0.50196`, for the translucent half `0.50196 * 0.50196 = 0.2520`. Tag for every row: **inferred**, 2026-12-26.

| Region | EXPECT | Predicted picture | Distance | At 40 |
| --- | --- | --- | --- | --- |
| background, red, blue, green uncovered | as in Q1a | as in Q1a | 0 | PASS |
| overlay opaque over green | `#80ff00` | `#80ff00` (`0.502*#ffff00 + 0.498*#00ff00`; 127.99 rounds to 128) | 0 | PASS |
| overlay opaque over background | `#909010` | `#909010` (red 128 + 15.9 = 144, green the same, blue 15.9 = 16); allow `#8f8f0f` | 0 to 1.7 | PASS |
| overlay translucent over green | `#40bf40` | **`#20bf20`** (`0.2520*#800080 + 0.7480*#00ff00` = 32, 191, 32) | 45.3 | **FAIL, marginal** |
| overlay translucent over background | `#581858` | **`#381838`** (`0.2520*#800080 + 0.7480*#202020` = 56, 24, 56) | 45.3 | **FAIL, marginal** |

These agree with the runbook's table "Predicted verdicts under straight alpha" (derived there from the CRC measurements) and with `python3 scripts/alpha-mode-expect.py --plane-alpha 32768` (rows `mismatch hw=straight buffer=premultiplied`: `#20bf20` and `#381838`; run 2026-12-26). The two computations are independent in route (factors here, CRC fit there) but share the straight-alpha assumption, so they do not confirm each other.

### If the hardware blended premultiplied (the alternative, inferred)

The picture would equal EXPECT everywhere: Q1a translucent `#807f80` and `#901090`, Q1b translucent `#40bf40` and `#581858`, all PASS. The opaque regions and the swapped phase are the same under both readings.

## Which colour pairs camera-check should tell apart (read from source, 2026-12-26)

`camera-check.py PICTURE EXPECT.json [--rotation N] [--panel full|auto]` reads the expected colour per region from the EXPECT file and reports the distance of the measured mean (16x16 sample grid, `stat` `mean` or `median`) to it; a region passes at distance <= `tolerance` (default 40, set per file or per region). It has no option for a colour pair: a pair is told apart when the picture of one reading, judged against the other reading's EXPECT, has a region above the tolerance (the same method as the NV12 page). The pairs, with predicted distances (inferred, 2026-12-26):

| Question | Pair of colours | Distance | Told apart at 40? |
| --- | --- | --- | --- |
| Is the overlay hidden after the swap? (z order) | yellow `#ffff00` against green `#00ff00` (over green) and against `#202020` (over background) | 255 and 158 | **Yes, clearly** |
| Does plane alpha act at all? (Q1b) | overlay opaque over green `#80ff00` against `#ffff00` | 127 | **Yes** |
| Is the plane alpha factor 0.5 and not 1? | Q1b translucent over green `#20bf20` against Q1a's `#407f40` | 78.4 | **Yes** |
| Straight against premultiplied blend, Q1a | translucent over green `#407f40` against `#807f80`; over background `#501050` against `#901090` | 90.5 and 90.5 | **Yes**, margin 50 |
| Straight against premultiplied blend, Q1b | translucent over green `#20bf20` against `#40bf40`; over background `#381838` against `#581858` | 45.3 and 45.3 | **Only marginally**: margin 5.3 at 40, which a KVM colour shift can erase; use a tolerance of 30 for the pair, or rely on Q1a |
| Opaque over background against background (Q1b) | `#909010` against `#202020` | 159 | Yes |

The Q1a pair is the one that decides straight against premultiplied. Q1b adds the check that the plane alpha is applied, but its straight-versus-premultiplied separation is weak at the default tolerance. Judge by the measured colour and its distance from the predicted colour, not by the PASS or FAIL against EXPECT alone: **in Q1a and Q1b the translucent regions are predicted to FAIL against twoplane's own EXPECT**, so a FAIL there confirms the straight reading, and a PASS contradicts the CRC evidence and must be reported as such.

An observed-on-another-board reference for the size of the KVM colour error: the BCM2712 capture of 2026-11-28 shifted `#202020` to `#2c2c2c`, red `#ff0000` to `#dd000f`, and the yellow `#ffff00` to `#eafa15` (`docs/platform-capabilities.md`, BCM2712 KVM rows; observed 2026-11-28, a different board and capture path). Errors of 20 to 35 on a saturated colour are possible, which is more than the 5.3 margin of Q1b.

Use `--rotation 0 --panel full` (the runbook's choice for the KVM stills). Also compare the grab times with the log: the first grab must come after the first commit and before the swap, the second after the swap and before the end (runbook section 3).

## What would show a different reading

| Picture | Reading | Tag |
| --- | --- | --- |
| Q1a normal: translucent regions at `#807f80`, `#901090` | the controller blends premultiplied, against the factor names and the CRC fit | inferred |
| Q1a swapped: overlay still visible | `BOR` orders the other way, or the swap did not reach the registers | inferred |
| Q1b: opaque over green still `#ffff00` | the plane alpha is not applied | inferred |
| Q1b: translucent over green near `#407f40` | the plane alpha is ignored for the AR24 plane | inferred |
| Any of the eight regions off by more than one or two levels in an unblended region | KVM colour shift, not the driver (compare the white bar and the background first) | inferred |

## Not done here

No board work, no change to `tools/drm-harness`, `scripts`, `docs/stm32mp257-open-questions.md` or `docs/platform-capabilities.md`, and the session-C runbook is not restored to the tree. The Q-01 row is updated by the roll-up item after session E, with an observed tag and date.
