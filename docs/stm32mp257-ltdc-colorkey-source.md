# STM32MP257 LTDC: colour keying and whether KMS exposes it, read from source

Date of reading: 2026-11-29 (host UTC). **Nothing here is a board measurement.** Every row is tagged **read from source** (stated by the code read) or **inferred** (a conclusion drawn from it). Same style as [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md); the plane properties it lists are the context for this question.

## Pinned source

| Item | Value | Tag |
| --- | --- | --- |
| Tree | Mainline Linux, tag `v6.6` (the kernel series the board runs, per the other baselines), file `drivers/gpu/drm/stm/ltdc.c`, fetched as `https://raw.githubusercontent.com/torvalds/linux/v6.6/drivers/gpu/drm/stm/ltdc.c`. One tree only; ST's `linux-stm32` tree was not read. | read from source |
| Line numbers | The file was read through a fetch tool that returns no line numbers; the numbers below were **hand-counted and can be off by a few lines**. The identifiers and quoted text are what to anchor on. The file is about 2103 lines. | read from source |
| ST tree | That ST's public tree behaves the same for colour keying is not checked. ST's tree adds MP25 code (for example the firewall layer removal in the other baselines), so a colour-key difference cannot be ruled out from this file alone. | inferred |
| Board kernel | The board's `ltdc.c` is taken to match the pinned file for this question. | inferred |

## 1. Are the per-layer colour-key registers programmed?

| Fact | Where (`ltdc.c`, approx.) | Tag |
| --- | --- | --- |
| The register is named: `#define LTDC_L1CKCR (ldev->caps.layer_regs[6]) /* L1 color keying configuration */` | `:92` | read from source |
| The enable bit is named: `#define LXCR_COLKEN BIT(1) /* Color Keying Enable */` (a bit of the layer control register `LTDC_L1CR`) | `:187` | read from source |
| The per-layer register table has a "L1 color keying configuration" slot (index 6) in all three variants: offset `0x90` in `ltdc_layer_regs_a0`, `0x94` in `ltdc_layer_regs_a1`, `0x118` in `ltdc_layer_regs_a2` (the 4.x block that the MP257 uses, per the other baseline) | `:373`, `:401`, `:429` | read from source |
| `LTDC_L1CKCR` and `LXCR_COLKEN` occur only in those definitions and tables. No other line of the file uses either of them. | whole file | read from source |
| `ltdc_plane_atomic_update` writes window position, pixel format, constant alpha (`LTDC_L1CACR`), blending factors, frame buffer address and pitch, and `LTDC_L1PCR`; it never writes `LTDC_L1CKCR`. The layer control write is `regmap_write_bits(ldev->regmap, LTDC_L1CR + lofs, LXCR_LEN \| LXCR_CLUTEN \| LXCR_HMEN, val)` with `val` built from `LXCR_CLUTEN` (format C8), `LXCR_LEN` and `LXCR_HMEN` (reflect X) only. The mask excludes `LXCR_COLKEN`. | `:1260-1504`, `:1469-1477` | read from source |
| Disable paths clear `LXCR_LEN`, `LXCR_CLUTEN` (and `LXCR_HMEN` per plane); they do not touch `LXCR_COLKEN` | `:1514-1515`, `:808-810` | read from source |
| So the driver **does not program** colour keying: the key value register is never written and the enable bit is never set by the driver. | | inferred |
| The reset state of `LTDC_L1CKCR` and `LXCR_COLKEN` is not given by the driver. That the bit is clear after reset, so that no key is active, is a hardware-manual fact that was not read. | | inferred |

## 2. Does any KMS property expose it?

| Fact | Where | Tag |
| --- | --- | --- |
| Properties created on a plane: `drm_plane_create_color_properties` (COLOR_ENCODING and COLOR_RANGE, only when the layer can take YCbCr input) and `drm_plane_create_alpha_property` in `ltdc_plane_create` | `:1628-1634`, `:1639` | read from source |
| Properties created in `ltdc_crtc_init`: zpos (mutable on the primary and the overlays; the immutable-zpos call sits on the same path), and rotation | `:1670-1675`, `:1706-1712` | read from source |
| No colour-key property is created, no blend-mode property and no scaling-filter property. Nothing in the file names a driver-private plane property, because the colour-key names above are the only matches for `colorkey`, `color key`, `COLKEN` or `CKCR`. | `:1561-1712` | read from source |
| The DRM core has no generic colour-key plane property either (a standard property list of that kernel: alpha, zpos, rotation, blend mode, colour encoding/range, scaling filter, plus CRTC-level ones), so KMS userspace on this driver has no way to set a key. This statement about the core was not read from `drm_blend.c` or the core property headers in this task. | | inferred |
| A userspace client that wanted a keyed overlay would have to be given a new driver property or a vendor patch; neither exists in the pinned tree. | | inferred |

## 3. What the engine could rely on

| Point | Tag |
| --- | --- |
| Not on colour keying. The engine should treat the Stm32Ltdc layers as having **no** colour-key capability: nothing in KMS lets it request one, so a feature "transparent where pixel equals K" must be unsupported on this backend, to be rejected or emulated, never silently assumed. | inferred |
| What it can rely on for transparency instead (all in the other baselines): per-plane constant alpha, truncated to 8 bits, and per-pixel alpha on formats that carry it, with the single premultiplied blend that the missing blend-mode property implies. See [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md). | read from source (alpha, no blend-mode property); inferred (the engine consequence) |
| An application that needs keyed transparency can produce per-pixel alpha itself in an ARGB format (a CPU or GPU pass over the buffer); that this is within the layer's format list is not checked here. | inferred |
| The hardware itself has the key register (section 1), so a vendor kernel patch could expose it. Whether the MP257 hardware really implements the same colour-key block as the older LTDC is not established by this source. | inferred |
| Because the driver leaves the bit untouched, a stale key left by earlier firmware (boot logo, bootloader) is a theoretical risk that the driver would not clear. The source shows no reset of the register. Whether any boot stage sets it is unknown. | inferred |

## Not reached

- ST's `linux-stm32` tree (the tree whose branch the other baselines pin) was not read for this question; a colour-key patch there is not excluded.
- Line numbers are hand-counted from a fetch that returned unnumbered text; they may be off by a few lines.
- The DRM core property list was not re-read; the claim that the core has no generic colour-key property is inferred.
- The reference-manual description of `LTDC_LxCKCR` (reset value, key range, whether the MP25 block keeps it) was not read.
- No register dump of a running board, so whether `COLKEN` is clear at runtime is not known.
- Whether any boot stage (bootloader, firmware) sets a key is not known.
