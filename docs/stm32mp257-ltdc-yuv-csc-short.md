# STM32MP257 LTDC: YCbCr-to-RGB coefficients, mainline v6.18, one file (short)

Date: 2026-11-29. Time-boxed reading of one file. **Nothing here is a board measurement**: the board's NV12 colours are **not measured**. Every row is tagged **read from source** (stated by the code) or **inferred**. The ST 6.6 tree reading, with the coefficient words, the `LTDC_L1PCR` modes, the format-to-mode map and the encoding-mismatch effects, is [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md); this note does not repeat it. It adds the mainline counterpart and a table of expected colours for `plane_commit`'s quadrants.

## Pin

| Item | Value | Tag |
| --- | --- | --- |
| Tag | `torvalds/linux` **v6.18** (mainline, not ST's tree) | read from source |
| File | `drivers/gpu/drm/stm/ltdc.c` only (2113 lines). `ltdc.h` not read. | read from source |
| Copy used | A local copy of that file kept in the farm's dependency cache. The tag is **not** stamped in the copy. I could not re-fetch it (network commands were refused here). It is the v6.18 file by two matches against the mainline checkout recorded in [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md): the MP251/MP255 `bus` clock test sits at `ltdc.c:1954-1955`, and `LTDC_L1BLCR` is defined at `ltdc.c:100`. | inferred (two line matches, not a tag check) |
| Line numbers | Counted with `grep -n` / `sed -n` on that copy | read from source |

## COLOR_ENCODING and COLOR_RANGE offered

| Fact | Value | Tag | Where |
| --- | --- | --- | --- |
| Properties created | `drm_plane_create_color_properties()` on a plane, only if `ycbcr_input` and the layer's `LTDC_L1C1R` reports `YIA`, `YSPA` or `YFPA` | read from source | `ltdc.c` 1629-1631; capability bits 216-218; register read 1605 |
| Encodings offered | `BIT(DRM_COLOR_YCBCR_BT601) \| BIT(DRM_COLOR_YCBCR_BT709)`. No BT.2020. | read from source | `ltdc.c` 1632-1633; comment `/* BT2020 not supported */` 486 |
| Ranges offered | `BIT(DRM_COLOR_YCBCR_LIMITED_RANGE) \| BIT(DRM_COLOR_YCBCR_FULL_RANGE)` | read from source | `ltdc.c` 1634-1635 |
| Defaults | `DRM_COLOR_YCBCR_BT601` and `DRM_COLOR_YCBCR_LIMITED_RANGE` | read from source | `ltdc.c` 1636-1637 |
| Out-of-set values | Encoding other than BT.601/BT.709: `drm_err` "not supported, use bt601 by default", BT.601 used. Range other than limited/full: `drm_err`, limited used. | read from source | `ltdc.c` 668-679 (the two `if`s and fallbacks) |
| Debug print on every YUV commit | `ltdc_set_ycbcr_coeffs` calls `drm_err(plane->dev, "Color encoding=%d, range=%d\n", ...)` unconditionally, so each YUV commit writes one kernel-log line at error level | read from source | `ltdc.c` 681 |
| Enum numeric values | Not in `ltdc.c` (they come from the DRM core headers, not read) | not read | |

## Coefficients and registers written

| Encoding, range | `LTDC_L1CYR0R` | `LTDC_L1CYR1R` | Tag | Where |
| --- | --- | --- | --- | --- |
| BT.601, limited | `0x02040199` (b_cb 516, r_cr 409) | `0x006400D0` (g_cb 100, g_cr 208) | read from source | `ltdc.c` 470-473 |
| BT.601, full | `0x01C60167` (454, 359) | `0x005800B7` (88, 183) | read from source | `ltdc.c` 474-477 |
| BT.709, limited | `0x021D01CB` (541, 459) | `0x00370089` (55, 137) | read from source | `ltdc.c` 478-481 |
| BT.709, full | `0x01DB0193` (475, 403) | `0x00300078` (48, 120) | read from source | `ltdc.c` 482-485 |
| BT.2020, any | no entry | no entry | read from source | `ltdc.c` 486 (comment) |

All eight words equal the ones recorded for ST's 6.6 tree in [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md) (**read from source**, both files compared by eye).

| Fact | Detail | Tag | Where |
| --- | --- | --- | --- |
| Table type | `ltdc_ycbcr2rgb_coeffs[DRM_COLOR_ENCODING_MAX][DRM_COLOR_RANGE_MAX][2]`; `[0]` goes to `CYR0R`, `[1]` to `CYR1R` | read from source | `ltdc.c` 469, 682-685 |
| Register offsets | `LTDC_L1CYR0R` = layer register slot 21, `LTDC_L1CYR1R` = slot 22; `0x16c` and `0x170` in `ltdc_layer_regs_a2`. Written at `+ plane->index * LAY_OFS`, so each plane has its own pair. | read from source | `ltdc.c` 110-111, 449-450, 666, 682-685 |
| Which hardware version | `ycbcr_input = true` (and `ycbcr_output`) in the `HWVER_40100` / `HWVER_40101` case with `ltdc_layer_regs_a2`; `false` at the two older cases | read from source | `ltdc.c` 1855-1856 (cases), 1865-1866 (true), 1829 and 1847 (false) |
| Conversion enable and range | `ltdc_set_ycbcr_config` writes `LTDC_L1PCR`: the format mode bits, `LxPCR_YREN` (bit 9) **only if** `color_range == LIMITED`, and `LxPCR_YCEN` (bit 3) always | read from source | `ltdc.c` 614-657 (`YREN` 651-652, `YCEN` 654-655); bit defines 221, 229 |
| NV12 mode | `(YCM_SP << 4) \| LxPCR_CBF`. NV21: `YCM_SP` only. | read from source | `ltdc.c` 634-638 |
| When it runs | In plane update, if `ycbcr_input` and `fb->format->is_yuv`: sets `LTDC_L1AFBLNR` for NV12/NV21, then `ltdc_set_ycbcr_coeffs`, then `ltdc_set_ycbcr_config`. For a non-YUV framebuffer `LTDC_L1PCR` is written 0. | read from source | `ltdc.c` 1382-1383 (the `if`s), 1385-1387 and 1459 (AFBLNR), 1463, 1466, 1468-1469 |
| Formulas of the hardware | Not in the driver. `value / 256` and `Y` rescale by 255/219 when limited are the model of the older note and `scripts/ltdc-picture-expect.py`. | inferred | |

## Which layer takes YUV

| Fact | Detail | Tag | Where |
| --- | --- | --- | --- |
| Formats added | Per layer, from `LTDC_L1C1R` bits: `YIA` adds YUYV, YVYU, UYVY, VYUY; `YSPA` adds NV12, NV21; `YFPA` adds YUV420, YVU420 | read from source | `ltdc.c` 353-368 (lists), 1604-1619 |
| Layers | One primary (layer index 0) and overlays created in a loop, each through the same `ltdc_plane_create`; the code has no per-index YUV rule, the capability is the layer's own hardware register value | read from source | `ltdc.c` 1657, 1693, 1605 |
| Which index has the bits | Hardware register, not stated in the file | not read | |
| On the board | Plane 42 (Overlay, layer 1) is the only plane with NV12, NV21, YU12, YV12; planes 34 and 42 carry COLOR_ENCODING/COLOR_RANGE, plane 49 has neither, per the topology note and the older YUV note | observed 2026-11-28 (not re-observed here) | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc); [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md) |

## Expected RGB of the NV12 test colours

`plane_commit --layer ...format=NV12,pattern=quadrants` (`crates/composition-drm/examples/plane_commit.rs`) fills the four quadrants (top left red, top right green, bottom left blue, bottom right white). It converts each RGB with its own integer **BT.601 limited-range** formula (`fn yuv`, lines 387-393: `Y = ((66R+129G+25B+128)>>8)+16`, and the matching Cb, Cr). The CbCr pair of a 2x2 block comes from its top-left pixel (`fill_nv12_quadrants`, 478-497). So the YUV triples are fixed; only the plane's properties change the result. The YUV values and the RGB values below were computed with the model of `scripts/ltdc-picture-expect.py` (`yuv_of`, `yuv_to_rgb`) using the coefficients above.

Rows marked "matches data" are the cases where the plane is set to BT.601 limited, the encoding the data was made in. The other columns are what the plane would show for a mismatch.

| Quadrant | Source RGB | Y, Cb, Cr in the buffer | 601 limited (default, matches data) | 601 full | 709 limited | 709 full | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tl red | 255, 0, 0 | 82, 90, 240 | 255, 1, 0 | 239, 15, 15 | 255, 25, 0 | 255, 37, 11 | inferred (coefficients read from source; hardware formula and rounding inferred) |
| tr green | 0, 255, 0 | 144, 54, 34 | 0, 254, 0 | 12, 237, 13 | 0, 215, 0 | 0, 202, 7 | inferred |
| bl blue | 0, 0, 255 | 41, 240, 110 | 0, 0, 255 | 16, 15, 240 | 0, 15, 255 | 13, 28, 249 | inferred |
| br white | 255, 255, 255 | 235, 128, 128 | 255, 255, 255 | 235, 235, 235 | 255, 255, 255 | 235, 235, 235 | inferred |

Expect ±2 of rounding in the default column. The board's colours are **not measured**. A 601-versus-709 or limited-versus-full mix-up shows as the differences in the other columns, 15 to 40 levels, which is outside any sensible camera tolerance. White does not distinguish the encodings; red, green and blue do.

Pure-primary flat triples for the default plane (601 limited) are in the older note's table; they are not repeated.

## Not read

- `ltdc.h`; the DRM core's definitions of the property enum values and of how `drm_plane_create_color_properties` registers them.
- The hardware's conversion formula, rounding and internal precision (reference manual, not read by instruction).
- Which layer index sets `YIA`/`YSPA`/`YFPA` in `LTDC_L1C1R` (a register value; the board's plane list is the only evidence).
- The regmap readable/writeable tables and any gating of `CYR0R/1R` in them (`ltdc.c` was read only at the lines cited; a search for `LTDC_L1CYR` finds only 110-111 and 682-685 in this copy, so no regmap line was seen).
- The output-side converter (`ycbcr_output`, `ltdc.c` 1008-1031), not relevant to the RGB paths.
- Whether the tag matches the board kernel. The board runs ST's 6.6.129; the 6.6 coefficients equal these, but other differences between the trees are covered in [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md).
