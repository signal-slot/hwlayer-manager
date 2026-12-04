# STM32MP257 LTDC: pixel formats per layer, read from source

Date of reading: 2026-11-29. Source: `drivers/gpu/drm/stm/ltdc.c` (2943 lines) and `ltdc.h` of `STMicroelectronics/linux`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (2026-06-01, "ARM: configs: Skip disable ARCH_VIRT for STM32MP2"), fetched with `git fetch --depth 1 --filter=blob:none` from `https://github.com/STMicroelectronics/linux.git` and read with `git show`. The tree's `Makefile` says 6.6.129, the version the board reports in [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc); that the board's `ltdc.c` equals this commit is **inferred**. All `ltdc.c:N` are lines at that commit. Nothing here is a board measurement. Modifiers and `IN_FORMATS` are out of scope (see the modifier note).

## 1. Format lists per hardware variant

The variant is chosen by the `LTDC_IDR` hardware version in `ltdc_get_caps` (`ltdc.c:2478-2596`); a version not listed fails with `-ENODEV` (`ltdc.c:2593-2595`). All claims in this table: read from source.

| HW version (`ltdc.c`) | Format list | `ycbcr_input` | Flexible format | Where |
| --- | --- | --- | --- | --- |
| 1.02.00 / 1.03.00 (`HWVER_10200`, `HWVER_10300`) | `ltdc_drm_fmt_a0`: AR24 XR24 RG24 RG16 AR15 XR15 AR12 XR12 C8 | no | no | `ltdc.c:329-339`, `2479-2505`, `2506-2531` |
| 2.01.01 (`HWVER_20101`) | `ltdc_drm_fmt_a1`: AR24 XR24 RG24 RG16 RA24 RX24 AR15 XR15 AR12 XR12 C8 | no | no | `ltdc.c:341-353`, `2532-2551` |
| 4.01.00 / 4.01.01 (`HWVER_40100`, `HWVER_40101`), the block with `ycbcr_input`, `crc`, `dynamic_zorder`, `plane_rotation` | `ltdc_drm_fmt_a2`: AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 BG16 RG24 BG24 AR15 XR15 AR12 XR12 C8 (17) | yes | yes (`pix_fmt_flex = true`) | `ltdc.c:355-373`, `2552-2592` |

- `ltdc_drm_fmt_a2` is exactly the 17-entry RGB list that `docs/platform-capabilities.md` (STM32MP257 section) shows for plane 49 (same order; observed 2026-11-28). That the STM32MP257 reports a 4.x hardware version is **inferred** (the source does not say which `LTDC_IDR` value the SoC has; the 17 formats seen on the board and `ycbcr_input` on plane 34 fit only the 4.x row).
- The driver's hardware pixel-format table differs per version: `ltdc_pix_fmt_a0`, `_a1`, `_a2` map the 3-bit hardware code to the enum (`ltdc.c:296-327`). `a2` has only seven native codes: ARGB8888, ABGR8888, RGBA8888, BGRA8888, RGB565, BGR565, RGB888 (`ltdc.c:318-327`). `to_ltdc_pixelformat` maps each DRM fourcc to the enum, with X-variants sharing the A-variant's code (`ltdc.c:817-868`). A note in the function states there are no DRM formats for AL44 and AL88 (`ltdc.c:864`).
- Formats with no native code on the version (BGR888, ARGB1555, ARGB4444, C8 on `a2`) are programmed with the flexible format registers `LTDC_L1FPF0R`/`LTDC_L1FPF1R` by `ltdc_set_flexible_pixel_format` (`ltdc.c:870-921`, called from `ltdc.c:1807-1809`). On versions without `pix_fmt_flex`, a format not found in the table logs "Pixel format ... not supported" and falls back to code 0, ARGB8888 (`ltdc.c:1811-1815`). All read from source.
- Plane alpha property is created on every plane (`drm_plane_create_alpha_property`, `ltdc.c:2228`); blending factors depend on `fb->format->has_alpha` (`ltdc.c:1825-1828`). Read from source.

## 2. Per layer or plane type (STM32MP25)

`ltdc_plane_create(ddev, type, index)` builds each plane's list (`ltdc.c:2145-2233`). The primary is `index` 0 (`ltdc.c:2252`), overlays are `index` 1 to `nb_layers - 1` (`ltdc.c:2299-2300`). `nb_layers` is `LTDC_LCR` clamped to 1..`LTDC_MAX_LAYER`, minus one if the `l3` layer is firewall-reserved on `st,stm32mp25-ltdc` (`ltdc.c:2415`, `2458-2460`). Source/observation columns compare with the plane table of `docs/platform-capabilities.md` (STM32MP257 section) (observed 2026-11-28, modetest `-p`).

| Plane (observed id) | RGB list | YUV interleaved (YUYV YVYU UYVY VYUY) | YUV semi-planar (NV12 NV21) and planar (YU12 YV12) | Source rule | Source vs observation | Tag |
| --- | --- | --- | --- | --- | --- | --- |
| Primary, layer 0 (34) | all 17 of `a2` | added if the layer's `LTDC_L1C1R` bit `LXCR_C1R_YIA` is set | never: on `st,stm32mp25-ltdc` the semi-planar and planar lists are added only for `index != 0` | `ltdc.c:2169-2179`, `2182-2188`, `2194-2206` | agree: 17 RGB + 4 interleaved = 21, no NV12/YU12 | read from source (rule); inferred (that `YIA` is set on layer 0, since it is a register read) |
| Overlay, layer 1 (42) | all 17 | added if `YIA` | NV12 NV21 added if `LXCR_C1R_YSPA`; YU12 YV12 (`DRM_FORMAT_YUV420`, `YVU420`) added if `LXCR_C1R_YFPA` | `ltdc.c:2194-2205`, lists at `375-390` | agree: 25 formats with NV12 NV21 YU12 YV12 | read from source (rule); inferred (`YSPA`, `YFPA` set) |
| Overlay, layer 2 (49) | all 17 | added only if `YIA` | only if `YSPA`/`YFPA` | same code | agree on the RGB part (17). Observation shows no YUV, so layer 2's `LXCR_C1R_YIA`, `YSPA`, `YFPA` read zero on the board. The source cannot say why: it is a hardware register | read from source (rule); inferred (reason) |

Facts for the whole table:

- The `XRGB`-like formats (fourcc with `X` in byte 0 or 1, `is_xrgb`, `ltdc.c:927-930`) are removed from non-primary planes only when `caps.non_alpha_only_l1` is set (`ltdc.c:2172-2176`). That flag is `true` only for 1.02.00 and 1.03.00 (`ltdc.c:2494`, `2521`) and `false` for 2.01.01 and 4.x (`ltdc.c:2540`, `2561`). So on the STM32MP25 the overlays keep XR24 etc. Read from source. Agrees with observation: planes 42 and 49 list XR24.
- YUV is gated on `caps.ycbcr_input`, true only for 4.x (`ltdc.c:2182`, `2563`). The comment says MP25 has no semi-planar or planar YUV on layer 1 (meaning index 0) and MP21 has none on any layer (`ltdc.c:2190-2193`); in code the guard is `(mp25 && index) || st,stm32-ltdc`. In code the guard adds the semi-planar and planar lists for `st,stm32-ltdc` on all layers, for MP25 only on index > 0, and for `st,stm32mp21-ltdc` never, matching the comment. Read from source.
- YUV planes get `COLOR_ENCODING` (BT.601, BT.709) and `COLOR_RANGE` (limited, full) properties, defaults BT.601 and limited, if any of `YIA`, `YSPA`, `YFPA` is set (`ltdc.c:2215-2224`). Read from source. Agrees: planes 34 and 42 show `COLOR_ENCODING` and `COLOR_RANGE`, plane 49 shows none.
- The YUV formats are programmed by `ltdc_set_ycbcr_config` (`ltdc.c:932-975`): interleaved orderings via the `LxPCR_YF`/`LxPCR_CBF` bits, NV12/NV21 as `YCM_SP`, YU12/YV12 as `YCM_FP`; limited range sets `LxPCR_YREN`. NV12 and YU12/YV12 additionally write auxiliary buffer addresses (`ltdc.c:1872-1925`; NV21 is in the case list at `1875-1876` with NV12). Read from source.
- No format list has a restriction on one plane being YUV-only: every plane always lists the RGB set, YUV is an addition. RGB-only is plane 49 on the board (observed) and every plane on versions before 4.x (read from source). Semi-planar-only (without interleaved) cannot occur: the interleaved set depends on `YIA` alone, semi-planar on `YSPA` alone, so a layer with `YSPA` and no `YIA` would list NV12 without YUYV (inferred; not seen).
- C8 is in every list (`ltdc.c:338`, `352`, `372`); the observed lists show it as `C8`/`C8??` on all three planes. Agree. For C8 the driver also sets the colour look-up table enable (`ltdc.c:1969-1973`). Read from source.

## 3. How the lists are chosen

| Step | Where | Tag |
| --- | --- | --- |
| `ltdc_get_caps` picks `pix_fmt_hw`, `pix_fmt_drm`, `pix_fmt_nb`, `pix_fmt_flex`, `non_alpha_only_l1`, `ycbcr_input`, `ycbcr_output` from `LTDC_IDR` | `ltdc.c:2474-2596` | read from source |
| `ltdc_plane_create` allocates for the RGB count plus the three YUV lists, copies the RGB list (minus `X` formats where `non_alpha_only_l1`), then appends YUV lists from the layer's `LTDC_L1C1R` ability bits | `ltdc.c:2160-2207` | read from source |
| Compatible strings matter only for YUV semi-planar/planar (`st,stm32mp25-ltdc`, `st,stm32-ltdc`) and for firewall handling (`st,stm32mp21-ltdc`, `st,stm32mp25-ltdc`) | `ltdc.c:2194-2195`, `2417-2418` | read from source |
| `ltdc.h` holds the capability struct: `pix_fmt_hw`, `pix_fmt_drm`, `pix_fmt_nb`, `pix_fmt_flex`, `non_alpha_only_l1`, `ycbcr_input`, `ycbcr_output`, `plane_scaling[]` | `ltdc.h:19-34` (struct `ltdc_caps`) | read from source |
| Only the STM32MP25 plane lists differ per plane (layer 0 versus 1 and 2); older variants give every plane the same list | derived from the two rows above | inferred |

## 4. Not covered and caveats

- Modifiers and `IN_FORMATS` (the single `DRM_FORMAT_MOD_LINEAR` seen at `ltdc.c:518-519`, passed to `drmm_universal_plane_alloc` at `ltdc.c:2209-2211`) are left to the modifier item.
- The `LXCR_C1R_*` ability bits are hardware register values, so which layer has which YUV ability on the STM32MP257 is knowable only from the board (observed 2026-11-28), not from this source.
- This file does not change `Stm32Ltdc` in `crates/composition-drm`; the comparison of the observed lists with that profile is in an earlier item.
