# STM32MP257 LTDC: colour keying and whether KMS exposes it, read from source

Date of reading: 2026-11-29 (host UTC). **Nothing here is a board measurement.** Every row is tagged **read from source** (stated by the code read) or **inferred** (a conclusion drawn from it). Same style as [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md), which lists the other plane properties.

## Pinned source

| Item | Value | Tag |
| --- | --- | --- |
| Tree | ST's public tree `STMicroelectronics/linux`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (the commit the other STM32MP257 baselines pin), file `drivers/gpu/drm/stm/ltdc.c`, 2943 lines, fetched with `curl` from `raw.githubusercontent.com` at that commit. All `ltdc.c:N` below are lines of that file. One tree only; mainline was not read. | read from source |
| Board kernel | The board's `ltdc.c` is taken to match the pinned file for this question (the board runs 6.6.x). | inferred |

## 1. Are the per-layer colour-key registers programmed?

| Fact | Where | Tag |
| --- | --- | --- |
| The key register is named: `#define LTDC_L1CKCR (ldev->caps.layer_regs[6]) /* L1 color keying configuration */` | `ltdc.c:103` | read from source |
| The enable bit is named: `#define LXCR_COLKEN BIT(1) /* Color Keying Enable */`, a bit of the layer control register `LTDC_L1CR` | `ltdc.c:212` | read from source |
| `LXCR_MASK` is `LXCR_LEN \| LXCR_COLKEN \| LXCR_CLUTEN \| LXCR_HMEN \| LXCR_SCEN`: the mask of every `L1CR` write includes the colour-key enable bit | `ltdc.c:216` | read from source |
| The per-layer register table has a colour-key slot (index 6) in all three variants: offset `0x90` (a0), `0x94` (a1), `0x118` (a2, the 4.x block that the MP257 uses per the other baseline) | `ltdc.c:400`, `434`, `468` | read from source |
| `LTDC_L1CKCR` is listed as a readable and a writeable register of the regmap (so the driver can reach it and a register dump shows it) | `ltdc.c:569`, `685` | read from source |
| Outside those lists and the table, `LTDC_L1CKCR` is never used, and `LXCR_COLKEN` is used only inside `LXCR_MASK`. No call writes a key value and none sets `COLKEN`. | whole file (`grep` of `COLKEN`, `CKCR`, `colorkey`, `color key`) | read from source |
| `ltdc_plane_atomic_update` builds `lxcr` only from `LXCR_CLUTEN` (format C8), `LXCR_HMEN` (reflect X) and `LXCR_SCEN` (scaling), then writes `LTDC_L1CR` with mask `LXCR_MASK` and value `lxcr` or `lxcr \| LXCR_LEN`. | `ltdc.c:1973-1982`, `2008`, `2010` | read from source |
| Because `COLKEN` is in the mask but never in the value, every plane update **writes `COLKEN` as 0**. The disable paths do the same: `ltdc_plane_atomic_disable` writes `LXCR_MASK` with 0, and the CRTC disable and the suspend loop write `LXCR_MASK` with 0 for every layer. | `ltdc.c:2074`, `1296`, `1150` | read from source |
| So the driver does **not program** colour keying, and it **clears** the enable bit on each plane update, so a key left active by firmware before the driver ran would not survive the first update of that layer. | | inferred |
| That an update always happens before a layer is shown on this board (so no stale key is ever visible) follows from the points above for any layer the driver enables; for a layer the driver never touches it is not shown by the source. | | inferred |

## 2. Does any KMS property expose it?

| Fact | Where | Tag |
| --- | --- | --- |
| Properties created on every plane in `ltdc_plane_create`: colour encoding and range (`drm_plane_create_color_properties`, only when the layer can take YCbCr input) and alpha | `ltdc.c:2217`, `2228` | read from source |
| Properties created in the CRTC init path: zpos on the primary and on each overlay (mutable, or immutable via `drm_plane_create_zpos_immutable_property` when the hardware has no dynamic z-order) and rotation | `ltdc.c:2259`, `2261`, `2265`, `2273`, `2306`, `2308`, `2311` | read from source |
| That is the full list: a `grep` for `create_.*property` finds only the calls above. No colour-key property, no blend-mode property and no scaling-filter property is created. The scaler is driven by size alone (`LXCR_SCEN` set when source and destination sizes differ). | whole file; `ltdc.c:1979-1982` | read from source |
| The DRM core has no generic colour-key plane property in that kernel series, so KMS userspace has no way to set a key through this driver. This statement about the core was not read from the core sources in this task. | | inferred |
| Nothing about the key is reachable from userspace short of writing the register directly (no such path was looked for), or a new driver patch. | | inferred |

## 3. What the engine could rely on

| Point | Tag |
| --- | --- |
| Not on colour keying. The engine should treat the Stm32Ltdc layers as having **no** colour-key capability: nothing in KMS lets it request one, so a feature "transparent where pixel equals K" must be unsupported on this backend, to be rejected or emulated, never silently assumed. | inferred |
| Transparency it can rely on instead: per-plane constant alpha (truncated to 8 bits) and per-pixel alpha on formats that carry it, with the single premultiplied blend that the missing blend-mode property implies. See [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md). | read from source (alpha, no blend-mode property); inferred (the engine consequence) |
| An application that needs keyed transparency can produce per-pixel alpha itself in an ARGB format; that this is within the layer's format list is not checked here. | inferred |
| The hardware has the key register (section 1), so a vendor patch could expose it. Whether the MP25 block implements the same key behaviour is not established by this source. | inferred |
| Because every plane update clears `COLKEN`, the engine does not need to defend against a stale key from the boot stages for layers it uses. | inferred |

## Not reached

- Mainline Linux was not read for this question; that it matches the ST tree here is not checked.
- The DRM core property list was not re-read; the claim that the core has no generic colour-key property is inferred.
- The reference-manual description of `LTDC_LxCKCR` (reset value, key range, whether the MP25 block keeps it) was not read.
- No register dump of a running board, so the runtime value of `COLKEN` is not observed.
- Whether any user-space path (debugfs register write, for example) can set the key was not looked for.
