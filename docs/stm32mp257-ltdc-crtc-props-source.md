# STM32MP257 LTDC: CRTC properties (gamma, CTM, background colour), read from source

Date: 2026-11-29. Status: **read from source.** No board, KVM or console was used. Nothing here is `observed`.

## Pinned source

| Item | Value |
|---|---|
| Tree | ST, `STMicroelectronics/linux`, branch `v6.18-stm32mp` |
| Commit | `3056405e0479330b0889c2a971452bfd10014b70` (the pin of [stm32mp257-ltdc-vblank-source.md](stm32mp257-ltdc-vblank-source.md)) |
| Files read | `drivers/gpu/drm/stm/ltdc.c`, `drivers/gpu/drm/stm/ltdc.h` only |

**Caveat on citations.** The files were read through a web-fetch tool that returns text without line numbers, and the fetch cut `ltdc.c` (about 91 KB) into two chunks. The last ~11 KB, which ends inside `ltdc_get_caps`, was not read. A direct download to the host was refused in this session. Citations below are therefore `file, function` with the quoted line, not `file:line`. A reader with a checkout can locate each with `grep -n` on the quoted token. The board kernel is not this commit (see the vblank note), so every claim is about this commit only.

Tags: `read from source` = the quoted code says it. `inferred` = reasoned from that code.

## Q1. CRTC properties attached

| Finding | Where | Tag |
|---|---|---|
| `drm_mode_crtc_set_gamma_size(crtc, CLUT_SIZE);` | `ltdc.c`, `ltdc_crtc_init` | read from source |
| `drm_crtc_enable_color_mgmt(crtc, 0, false, CLUT_SIZE);` means degamma size 0, no CTM, gamma size `CLUT_SIZE`. | `ltdc.c`, `ltdc_crtc_init` | read from source |
| So the CRTC gets `GAMMA_LUT` and `GAMMA_LUT_SIZE`. No `DEGAMMA_LUT`, no `CTM`. | same | inferred from the arguments above (core behaviour of `drm_crtc_enable_color_mgmt` not read) |
| No `drm_property_create*` or `drm_object_attach_property` call for a CRTC; no background-colour property; no vendor CRTC property, in the part of `ltdc.c` read and in `ltdc.h`. | `ltdc.c`, `ltdc.h` | read from source (negative result; the unread tail of `ltdc.c` is not covered) |
| Not CRTC properties, listed to avoid confusion: connector dithering (`drm_connector_attach_dithering_property`), plane colour encoding and range (`drm_plane_create_color_properties`), plane alpha, zpos, rotation. | `ltdc.c`, `ltdc_crtc_init`, `ltdc_plane_create` | read from source |

## Q2. Gamma LUT size and where it is written

| Finding | Where | Tag |
|---|---|---|
| `#define CLUT_SIZE	256` | `ltdc.c` defines | read from source |
| The LUT is written by `ltdc_plane_update_clut(plane, state)`, per layer: `lofs = plane->index * LAY_OFS`, register `LTDC_L1CLUTWR` (`layer_regs[20]`, offset differs per layer-register table a0/a1/a2). | `ltdc.c`, `ltdc_plane_update_clut` | read from source |
| It returns early unless `crtc->state->color_mgmt_changed` and `crtc->state->gamma_lut` are set, and if `lut_size > CLUT_SIZE`. | same | read from source |
| Loop: `val = ((lut->red << 8) & 0xff0000) \| (lut->green & 0xff00) \| (lut->blue >> 8) \| (i << 24);` then `regmap_write(..., LTDC_L1CLUTWR + lofs, val)`. This reduces the 16-bit LUT entries to 8 bits per channel. | same | read from source |
| The caller is `ltdc_plane_update` (reached from the plane's `atomic_update` and `atomic_enable`), under `/* set color look-up table */`, **only when `fb->format->format == DRM_FORMAT_C8`**. The CLUT is enabled the same way: `lxcr = fb->format->format == DRM_FORMAT_C8 ? LXCR_CLUTEN : 0;`. | `ltdc.c`, `ltdc_plane_update` | read from source |
| `ltdc_crtc_atomic_flush` does not write the LUT. It sets `SRCR_VBR` when `!ldev->caps.plane_reg_shadow`, then arms or sends the vblank event. `ltdc_crtc_atomic_enable` does not write the LUT either. | `ltdc.c`, `ltdc_crtc_atomic_flush`, `ltdc_crtc_atomic_enable` | read from source |
| So the answer to "atomic_flush or atomic_enable" is **neither**: the write is in the plane update path, and the CRTC gamma LUT reaches the hardware only through a C8 plane's CLUT. An RGB or YUV plane does not apply it. | combination of the rows above | inferred |
| `LTDC_GACR` (gamma correction) and `GC1R_GCT` are defined; neither is written in the part read. There is no `GCR_GAMEN` define. | `ltdc.c` defines | read from source |
| No capability flag or hardware-version test guards the CLUT code or the gamma registration; `struct ltdc_caps` in `ltdc.h` has no gamma or CLUT field. | `ltdc.c`, `ltdc_crtc_init`, `ltdc_plane_update_clut`; `ltdc.h`, `struct ltdc_caps` | read from source |
| Whether the reload register (`L1RCR`, VBR) makes a CLUT write visible without a plane update: the CLUT write sits in the plane path, which already ends with the plane's own reload write on MP25 class (vblank note, row 6). A CRTC-only gamma change with no plane in the commit has no plane update to carry it. | `ltdc.c`; vblank note | inferred |

## Q3. Background colour (BCCR)

| Finding | Where | Tag |
|---|---|---|
| `/* Sets the background color value */` then `regmap_write(ldev->regmap, LTDC_BCCR, BCCR_BCBLACK);` once, at the end of `ltdc_crtc_atomic_enable`. | `ltdc.c`, `ltdc_crtc_atomic_enable` | read from source |
| `BCCR_BCBLACK` is `0x00`; `BCCR_BCBLUE`, `BCCR_BCGREEN`, `BCCR_BCRED`, `BCCR_BCWHITE` are defined. `LTDC_BCCR` is offset `0x002C`. | `ltdc.c` defines | read from source |
| The value is a constant. No property or other path changes it, so userspace cannot set it. `GC1R_BCP` ("Background Colour Programmable") is defined and unused. | `ltdc.c` | read from source (no use found in the part read) |
| Each layer's default colour is also fixed to black: `regmap_write(..., LTDC_L1DCCR + lofs, DCCR_DCBLACK);` under `/* Sets the default color to black */`. | `ltdc.c`, `ltdc_plane_update` | read from source |
| `ltdc_plane_atomic_disable` writes constant alpha 0 (`LTDC_L1CACR`, `LXCACR_CONSTA`) with the comment "Reset the layer transparency to hide any related background color". | `ltdc.c`, `ltdc_plane_atomic_disable` | read from source |
| Effect: where no plane covers a pixel, or a plane is transparent there, the output is black. | `BCCR_BCBLACK` write | inferred |

## Q4. What this means for the `Stm32Ltdc` profile

| Question | Answer | Tag |
|---|---|---|
| Can the engine rely on CRTC colour management? | No. There is no CTM and no degamma. `GAMMA_LUT` exists, but at this commit it only feeds the CLUT of C8 planes, and the CLUT needs a plane update to be written. An engine that composes XRGB8888, ARGB8888 or NV12 layers should treat the CRTC as having **no** colour management. | inferred |
| Can the engine use a background colour? | No. It is black and fixed. Anything that wants a different backdrop must draw it as a layer; with three planes on this board that costs a plane. | inferred |
| Profile consequence | `Stm32Ltdc` should claim no CRTC colour-management and no background-colour support. The current claims in `crates/composition-drm/src/profile.rs` were not read for this note (out of scope), so whether it already says that is `not read`. | inferred |
| Mainline versus ST | Not compared here. The vblank note records that mainline `atomic_flush` calls `ltdc_crtc_update_clut` and the ST one does not, so the path may differ in other trees. | read from the vblank note, not re-read |

## Open questions for a board session

1. Does the board's `modetest -p` / `drm_info` list `GAMMA_LUT` and `GAMMA_LUT_SIZE` on the CRTC, and no `CTM`, `DEGAMMA_LUT` or background property? (This would turn Q1 from read-from-source to observed.)
2. What is the value of `GAMMA_LUT_SIZE`? Source says 256.
3. Does setting `GAMMA_LUT` with an XRGB8888 plane change the picture? Source says it should not.
4. With a C8 plane, does a `GAMMA_LUT` change take effect in a commit that touches only the CRTC, or only after the plane is updated?
5. Is the screen black where no plane covers it, with no plane at all and with a fully transparent plane?
6. Does the board kernel (a Torizon build, not this commit) match the ST branch on these points? Compare its `ltdc.c` before relying on any row.
7. For the unread tail of `ltdc.c` (after `ltdc_get_caps`): does it attach any CRTC property? A re-read with line numbers is needed to close the negative result in Q1.
