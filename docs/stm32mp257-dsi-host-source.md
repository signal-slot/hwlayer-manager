# STM32MP257 DSI host (dw-mipi-dsi-stm): enable path, lane and mode handling, hand-off to the ADV7535

Date: 2026-11-29. **Nothing here is a board measurement and no board was touched.** Every statement is tagged **read from source** or **inferred**.

## Scope and what this note is

`docs/stm32mp257-dsi-modeset-source.md` (merged) already read `dw_mipi_dsi-stm.c` and `dw-mipi-dsi.c` in full at one pinned commit and has 26 rows with file:line. This note does not repeat those rows. It is the shorter view the porting work needs: the enable path, the lane and PLL setup, the pixel-clock limits `mode_valid` puts on LTDC modes, and the hand-off to the ADV7535, each pointing at the rows and lines of that note.

**Limit of this note, stated up front:** in this session `curl` to `raw.githubusercontent.com` was refused (the command needed an approval nobody could give), and no local copy of the three files exists in `$CONNECTED_DEPS_DIR` (the `linux-*` and `st-*` directories there hold other files only). So **no source line was re-read in this session.** Every file:line below is carried from `docs/stm32mp257-dsi-modeset-source.md`, whose author read it at the pinned commit; I did not verify it. Statements that depend on a file nobody read (`adv7511_drv.c`, `drm_bridge.c`) are tagged **inferred** or listed as open.

## Pinned source (as used by the merged note)

ST's `STMicroelectronics/linux`, tag `v6.6-stm32mp-r3.1`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (kernel 6.6.129). Files: `drivers/gpu/drm/stm/dw_mipi_dsi-stm.c` (glue, cited `glue:LINE`) and `drivers/gpu/drm/bridge/synopsys/dw-mipi-dsi.c` (core, cited `core:LINE`). Mainline v6.18 was not read; whether it has the `st,stm32mp25-dsi` path is **open**. The ST 6.6 tree was chosen because the board image runs kernel 6.6.129 (`docs/stm32mp257-ltdc-source-diff-6.6.md`).

## 1. How the DSI host is enabled on MP25

| # | Statement | Where (carried) | Tag |
| --- | --- | --- | --- |
| 1 | The compatible `st,stm32mp25-dsi` selects plat data with 4 data lanes, the 1.41 `mode_valid` and the 1.41 PHY ops. The glue has no encoder, `mode_set` or bridge enable of its own. | `glue:1243-1259` | read from source |
| 2 | The glue is only a PHY and clock provider. The bridge hooks (`atomic_pre_enable`, `atomic_enable`, `atomic_post_disable`, `mode_set`, `mode_valid`, `attach`) are the Synopsys core's; there is no `atomic_disable`. | `core:1072-1082` | read from source |
| 3 | `atomic_pre_enable` programs the host registers, then calls the PHY `init` (PLL and `txbyte` clock) and `power_on` (`WCR_DSIEN`); the link ends pre-enable in command mode. | `core:958-1018`, `glue:399-442`, `glue:817-848` | read from source |
| 4 | `atomic_enable` switches the link to video mode (`PHY_TXREQUESTCLKHS` set). | `core:1030-1039`, `core:590-610` | read from source |
| 5 | Disable is `atomic_post_disable`: command mode, PHY `power_off` (`txbyte` and PLL off, `DSIEN` cleared), host disable. Each enable cycle reprograms PLL, lane rate and PHY from the mode. | `core:916-942`, `glue:828-848` | read from source |
| 6 | A bootloader-started link is detected at probe (`DSI_PWR_UP` already `POWERUP`) and `txbyte` is kept enabled. | `glue:1396-1409` | read from source |

## 2. Lane and PLL setup

| # | Statement | Where (carried) | Tag |
| --- | --- | --- | --- |
| 7 | Lane limit for the 1.41 hardware is 80000 to 2500000 kbps per lane. The version is read from `DSI_VERSION` at probe and only 1.30, 1.31 and 1.41 are accepted. | `glue:1344-1368`, `glue:127-128` | read from source |
| 8 | `get_lane_mbps` (1.41): `pll_out_khz = clock * bpp / (lanes * 2)` (+20 % in burst mode), clamped to the lane limits with a `DRM_WARN`, then a PLL search; `lane_mbps = 2 * achieved_pll_out / 1000`. | `glue:444-484` | read from source |
| 9 | PLL parameters: ODF from the `dppa_map` table, then brute force over IDF 1..16 and NDIV 64..625 for the least error. | `glue:338-397`, `glue:198-207` | read from source |
| 10 | The clock `set_rate` writes `WPCR1`, `WRPCR0`, `WRPCR1`, `DSI_PCTLR` and pulses `WRPCR2_UPD`; the clock `enable` sets `WRPCR2_PLLEN` after the clock lane reaches stop state (a 200 ms timeout only logs). | `glue:670-732`, `glue:514-557` | read from source |
| 11 | The lane count used in the maths is the one the peer passes at attach (all lanes if dual DSI); the glue's maximum is 4. | `core:1041-1057`, `glue:1257` | read from source |
| 12 | Which lane count the DK's device tree gives the ADV7535 input, and so what the host actually uses, was not read in this session. | no file | inferred (4 lanes assumed from the glue maximum; open) |

## 3. `mode_valid` and the pixel-clock limit on LTDC modes

| # | Statement | Where (carried) | Tag |
| --- | --- | --- | --- |
| 13 | The host's `mode_valid` rejects an unknown format, `lane_kbps = clock * bpp / lanes` (+20 % burst) above 2500000 (`MODE_CLOCK_HIGH`) or below 80000 (`MODE_CLOCK_LOW`). | `glue:1126-1150` | read from source |
| 14 | For non-burst video modes only, the achievable pixel clock must be within `clock_tolerance` (default 5 per mille, a module parameter) of `mode->clock`; hsync must be at least a 4-byte packet; HFP or HBP must cover the HS-LP-HS turnaround. Burst modes skip this. | `glue:1152-1222`, `glue:1020-1023` | read from source |
| 15 | The LTDC-side limit is a separate check in the LTDC encoder and is in `docs/stm32mp257-ltdc-mode-valid-source.md`, not here. | no file | inferred (two independent limits both apply) |
| 16 | Worked bound, 24 bpp over 4 lanes: 148.5 MHz gives about 0.9 Gbit/s per lane, under the 2.5 Gbit/s cap; the cap would be reached near 400 MHz of pixel clock before burst margin. Arithmetic from rows 8 and 13, not a measured value. | derived from `glue:1126-1150` | inferred |
| 17 | Whether a rejected mode disappears from the connector's mode list is DRM core behaviour (not read). | `core:1041-1057` (hook only) | inferred |

## 4. Hand-off to the ADV7535

| # | Statement | Where | Tag |
| --- | --- | --- | --- |
| 18 | The core's bridge `attach` and its `mode_valid` hook are what the next bridge in the chain sees; the DSI flags and format the host uses are the ones the peer's DSI device registers (`mipi_dsi_device` lanes, format, mode flags). The exact fields are in the core's host `attach`, which the merged note lists as not reached. | `core:1072-1082` (hooks only) | inferred |
| 19 | Order in the chain: for enable the host's `pre_enable` runs before the downstream bridge's `enable`; for disable the downstream's disable runs before this host's `post_disable`. The core carries a comment saying the downstream disable and panel disable have already run when `post_disable` starts. | `core:916-942` | read from source (the comment); inferred (the chain order generally, `drm_bridge.c` not read) |
| 20 | The ADV7535 driver (`adv7511_drv.c`) was not read, so how it registers as a DSI device, its lane count and its mode filtering are **not** covered here. The board shows a two-bridge chain, DSI host then ADV7535, ending at HDMI-A-1 (see `docs/platform-capabilities.md` (STM32MP257 section), Q8); that is the only chain evidence. | no file | inferred |
| 21 | EDID-side mode filtering by the ADV7535 is in `docs/stm32mp257-adv7535-edid-source.md`, not here. | no file | inferred |

## What this means for the portability work (inferred)

- DSI limits are far above LTDC modes in this project: 1080p60 is well within the per-lane cap (row 16), so the host `mode_valid` is unlikely to be the binding constraint for the modes the board offers (inferred from rows 13 and 16; no board test).
- A mode change or a lost-then-restored output goes through a full host `post_disable` then `pre_enable` (rows 3 and 5), which is relevant to A5 and A6 but is not shown to be the cause of anything. Whether the A6 failure involves this host is **open**; this note gives no evidence for or against.

## Left open

- Re-read the cited lines against the pinned commit (the fetch was refused here), and fix any drifted line number.
- `adv7511_drv.c` at the same commit: DSI attach, lanes, `mode_valid`, enable order.
- The core's host `attach` and `drm_bridge.c` chain ordering.
- DK device tree: lane count and DSI flags on the ADV7535 input.
- Mainline v6.18: does it have the MP25 DSI path, and does it differ from ST 6.6.
