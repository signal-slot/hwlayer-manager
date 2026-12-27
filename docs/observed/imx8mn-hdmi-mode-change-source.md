# i.MX 8M Nano EVK HDMI path: what an A5 modeset away from 800x800 does, read from source

Date: 2026-12-27. **Nothing here is measured. No board, no VM and no running kernel was used.**
This is **portability evidence only**; it is not an M1-M3 result.

Tags: `read from source (lf-6.18.20-2.0.0, 2026-12-27)` (the cited file and line say it),
`inferred` (a conclusion drawn from what was read), `not measured` (only the board can say).

## Tree

| Item | Value |
|---|---|
| Vendor tree | NXP `linux-imx`, tag `lf-6.18.20-2.0.0`, commit `b096ce610e956cc2596006343df8a2a26ed6e019` (shallow, blobless, sparse clone of `drivers/gpu/drm`, `drivers/gpu/imx`, `drivers/clk/imx`, `arch/arm64/boot/dts/freescale`). The board reports `6.18.20-2.0.0` (`imx8mn-board-facts-2026-12-24.md`) |
| Not read | the board's compiled DTB and overlays (a bootloader could change them), the kernel config, the EDID, the userspace that drove the A5 commit |

Paths are relative to the tree root. `dts/` is `arch/arm64/boot/dts/freescale/`,
`drm/` is `drivers/gpu/drm/`. Below, "the tag" means `lf-6.18.20-2.0.0`.

Observation being explained (from `board-regression-imx8m-nano-evk-precompose-2026-12-26.md`, not
re-checked here): A5 modesets from 800x800@60 to 1280x720, 720x480 or 640x480; the atomic commit
PASSes; the NanoKVM shows a frame only at 800x800; the camera saw the panel dark at 1280x720.

## (1) Display pipeline

| Fact | Where (the tag) | Tag |
|---|---|---|
| `imx8mn-evk.dts` includes `imx8mn.dtsi` and `imx8mn-evk.dtsi` | `dts/imx8mn-evk.dts:8-9` | read from source |
| `imx8mn-evk.dtsi` includes `imx8mn-nxp-display.dtsi` after `imx8mn.dtsi` | `dts/imx8mn-evk.dtsi:7-8` | read from source |
| The NXP display include deletes the mainline `lcdif` and `mipi_dsi` nodes and recreates them | `dts/imx8mn-nxp-display.dtsi:6-7` | read from source |
| LCDIF: `compatible = "fsl,imx8mn-lcdif"`, port `lcdif_to_dsim` | `dts/imx8mn-nxp-display.dtsi:17-18`, `:37-40` | read from source |
| DSI host: `compatible = "fsl,imx8mn-mipi-dsim"`, input `port@0` from LCDIF | `dts/imx8mn-nxp-display.dtsi:44-47`, `:63-66` | read from source |
| Bridge: `adv_bridge: adv7535@3d`, `compatible = "adi,adv7535"`, `adi,dsi-lanes = <4>`, on the DSI host's `port@1` (`attach-bridge`) | `dts/imx8mn-evk.dtsi:281-293`, `:421-431` | read from source |
| LCDIF and DSI host are `status = "okay"` in the EVK file | `dts/imx8mn-evk.dtsi:417-423` | read from source |
| `fsl,imx8mn-lcdif` is matched by the vendor LCDIF driver (`imx8mm_pdata`); the DRM side is `drm/imx/lcdif/` | `drivers/gpu/imx/lcdif/lcdif-common.c:77` | read from source |
| `fsl,imx8mn-mipi-dsim` is matched by `drm/imx/sec_mipi_dsim-imx.c`, plat data `imx8mm_mipi_dsim_plat_data` (4 lanes max, 1.5 Gb/s max, PLL `pll_1432x`); the host logic is `drm/bridge/sec-dsim.c` | `drm/imx/sec_mipi_dsim-imx.c:282-296`, `:304-306` | read from source |
| The ADV7535 driver is `drm/bridge/adv7511/adv7511_drv.c` (`adi,adv7535` -> `adv7535_chip_info`, `has_dsi`) | `drm/bridge/adv7511/adv7511_drv.c:1501-1523`, `:1539` | read from source |
| No overlay for the plain EVK adds another HDMI path; the `imx8mn-evk-*.dts` variants listed in the directory (rm67191, rm67199, rm692c9 panels, audio, rpmsg) are not the HDMI configuration | `dts/` directory listing | read from source (file names only; their contents were not read) |

**Answer (1):** LCDIF -> Samsung/NXP DSIM (`sec-dsim`) -> ADV7535 (MIPI-DSI to HDMI), four DSI
lanes, as expected. `inferred`: the board's boot DTB is the plain `imx8mn-evk.dts`.

## (2) Lane count, pixel clock, DSI bit clock and burst mode on a mode change

Lane count and DSI flags are **fixed at probe**, not per mode:

| Fact | Where (the tag) | Tag |
|---|---|---|
| ADV7535 reads `adi,dsi-lanes` (2-4) at probe; the DSI device is created with `lanes = num_dsi_lanes`, RGB888, flags `VIDEO | VIDEO_SYNC_PULSE | NO_EOT_PACKET | VIDEO_HSE` (non-burst, sync pulse) | `drm/bridge/adv7511/adv7533.c:186-189`, `:201-216` | read from source |
| The DSIM host stores lanes, format and flags at attach; 3 lanes would be forced to 2; the host rejects burst+sync-pulse together | `drm/bridge/sec-dsim.c:450-461`, `:496-502` | read from source |
| The ADV7535 programs its lane count and a lane-dependent clock divider (`{6,4,3}` for 2/3/4 lanes) in `adv7533_dsi_power_on` - lane-dependent only, not pixel-clock-dependent | `drm/bridge/adv7511/adv7533.c:75-92` | read from source |
| DSI bit clock per lane = `pix_clk(kHz) * bpp / lanes` (24 bpp, 4 lanes: **6 x pixel clock**); limit 1.5 Gb/s | `drm/bridge/sec-dsim.c:1262-1264`, `:1274`; `drm/imx/sec_mipi_dsim-imx.c:286` | read from source |
| The D-PHY PLL (P, M, S) is searched against the 12 MHz PHY reference for that bit clock (Fvco 1050-2100 MHz, Fpref 2-30 MHz, S 0-5; the 12 MHz reference comes from `PHY_REF_CLK 12000` and the DT `assigned-clock-rates = <266000000>, <12000000>`) | `drm/bridge/sec-dsim.c:1128-1245`; `drm/imx/sec_mipi_pll_1432x.h:38-46`; `drm/imx/sec_mipi_dsim-imx.c:41`; `dts/imx8mn-nxp-display.dtsi:53-57` | read from source |
| The result is stored in `dsim->pms`, `dsim->bit_clk`, `dsim->pix_clk` by `sec_mipi_dsim_check_pll_out`, which runs in the **encoder `atomic_check`** for the new adjusted mode | `drm/bridge/sec-dsim.c:1280-1294`; `drm/imx/sec_mipi_dsim-imx.c:176-190` | read from source |
| For sync-pulse mode the horizontal blanking word counts come from a **table keyed by mode name and refresh** (`1280x720`@60/50, `720x480`@60, `640x480`@60, ... for 4 and 2 lanes); a mode not in the table (such as `800x800`) gets them computed from porches | `drm/bridge/sec-dsim.c:348-365`, `:384-415`, `:1301-1308`, `:888-925` | read from source |
| D-PHY timing is looked up by bit clock in a table (80-2100 MHz); a miss returns without writing PHY timing (`WARN_ON`) | `drm/bridge/sec-dsim.c:1016-1043`; `drm/imx/sec_mipi_dphy_ln14lpp.h:22-224` | read from source |

Does a mode change after the first enable reprogram them?

| Fact | Where (the tag) | Tag |
|---|---|---|
| DSIM bridge `atomic_enable` returns early when `dsim->enabled`; otherwise it programs main mode, DPI timing, PLL, D-PHY, FIFO pointers, clock control, then standby | `drm/bridge/sec-dsim.c:1357-1389` | read from source |
| `atomic_disable` (not in self-refresh) switches the data transfer, clocks and PLL off and clears `enabled` | `drm/bridge/sec-dsim.c:1420-1454` | read from source |
| The DSIM `mode_set` hook only copies the videomode; the comment says all register work is moved to `enable` because the block is runtime-suspended | `drm/bridge/sec-dsim.c:1457-1472` | read from source |
| The encoder wrapper has the same `enabled` guard, with `mipi_reset` deassert/assert | `drm/imx/sec_mipi_dsim-imx.c:112-170` | read from source |
| LCDIF `atomic_enable` calls `lcdif_set_mode`, which stops the pixel clock, `clk_set_rate(clk_pix, pixelclock)`, restarts it and writes the transfer count and VDCTRL timings; the controller itself is enabled later, at plane update | `drm/imx/lcdif/lcdif-crtc.c:169-202`; `drivers/gpu/imx/lcdif/lcdif-common.c:430-450` | read from source |
| ADV7535: `atomic_enable` runs `adv7511_power_on` (which re-runs `adv7533_dsi_power_on`: fixed registers, lanes, divider, timing generator, HDMI output enable) and then `adv7511_mode_set` (sync polarity, timing generator again); `atomic_disable` powers it off and marks the regmap cache dirty | `drm/bridge/adv7511/adv7511_drv.c:795-835`, `:339-385`, `:659-765`; `drm/bridge/adv7511/adv7533.c:68-133` | read from source |
| The DRM core runs `commit_modeset_disables` then `commit_modeset_enables` for a CRTC that needs a modeset, so the disable hooks above run before the enable hooks on a mode change | `drm/drm_atomic_helper.c:1565`, `:1758` (functions; ordering is the standard helper sequence, the body was not traced here) | read from source (names); ordering inferred |

**Answer (2):** lanes (4), pixel format and burst/sync-pulse flags are the probe-time values and
do not change with the mode. Pixel clock, DSI bit clock (6 x pixel clock), PLL PMS, D-PHY timing,
horizontal blanking word counts and the ADV7535 timing generator are all recomputed or reprogrammed
for the new mode, because a modeset goes disable -> enable and the `enabled` guards are cleared by
the disable. The boot settings are not kept. (inferred from the guards plus the helper sequence;
`not measured`.)

## (3) Mode filtering and the pixel clocks

### Filters

| Fact | Where (the tag) | Tag |
|---|---|---|
| ADV7535 `mode_valid` (`adv7533_mode_valid`): rejects only if `clock * bpp > max_lane_freq_khz * lanes`; the ADV7535 has `max_lane_freq_khz = 891000`, `max_mode_clock_khz = 148500` (the ADV7533 has 800000 and 80000) | `drm/bridge/adv7511/adv7533.c:136-147`; `drm/bridge/adv7511/adv7511_drv.c:1501-1523`, `:845-855` | read from source |
| 1280x720@60: 74250 x 24 = 1,782,000 <= 891000 x 4 = 3,564,000, so it passes; 720x480 and 640x480 pass by a larger margin | arithmetic on the row above | inferred |
| DSIM bridge `mode_valid`: **when the last bridge has `OP_DETECT` and `OP_EDID`** (the ADV7511 driver sets both) it calls `sec_mipi_dsim_check_pll_out` and rejects the mode with `MODE_CLOCK_RANGE` unless the D-PHY PLL hits the bit clock **exactly** (`pms_delta == 0`). The comment says modes whose pixel clock the PHY PLL cannot make exactly "will be removed" | `drm/bridge/sec-dsim.c:1636-1665`; `drm/bridge/adv7511/adv7511_drv.c:1376-1378` | read from source |
| The encoder-level `sec_dsim_mode_valid` additionally rejects a mode if `clk_round_rate(pixel clk)` differs from the mode clock, but only if the DSIM node has a `pixel` clock; the DT node lists clocks `cfg`, `pll-ref`, `apb-root` only, so this check is inactive | `drm/imx/sec_mipi_dsim-imx.c:214-237`, `:477`; `dts/imx8mn-nxp-display.dtsi:49-52` | read from source |
| LCDIF CRTC `mode_valid`: for a mode that **matches a CEA-861 VIC or a DMT mode exactly**, the pixel clock must round to exactly `mode->clock * 1000` (`clk_round_rate`) or the mode is `MODE_BAD`. Any other mode (such as a custom `800x800`) returns `MODE_OK` without a clock check | `drm/imx/lcdif/lcdif-crtc.c:230-262`; `drivers/gpu/imx/lcdif/lcdif-common.c:589-595` | read from source |
| Sync polarity: the DSIM bridge forces negative HSYNC/VSYNC to positive in the adjusted mode; the ADV7535 sets its own output polarity from the *unadjusted* mode flags | `drm/bridge/sec-dsim.c:1572-1581`; `drm/bridge/adv7511/adv7511_drv.c:659-675`, `:819` | read from source |
| Special-case: `1280x720` at 60 Hz with 4 lanes and sync pulse gets `hsync_start/hsync_end/htotal += 2` in the adjusted mode | `drm/bridge/sec-dsim.c:1598-1613` | read from source |

### Can the clocks be made?

Pixel clock path: `disp_pixel` is a composite with `CLK_SET_RATE_PARENT`, parents include
`video_pll_out`; the DT assigns `disp_pixel` the parent `VIDEO_PLL1_OUT` at 594 MHz
(`drivers/clk/imx/clk-imx8mn.c:108`, `:505`; `dts/imx8mn-nxp-display.dtsi:24-32`, read from
source). The video PLL is a PLL1443x (fractional), whose `determine_rate` computes P/M/S/K for an
arbitrary request, with a table entry for 594 MHz (`drivers/clk/imx/clk-pll14xx.c:67`,
`:158-246`, `:273-283`, read from source). So the LCDIF pixel clock can follow the mode, and
the video PLL is retuned by `lcdif_set_mode`'s `clk_set_rate`.

| Mode | Pixel clock | LCDIF side | DSI bit clock (4 lanes, 24 bpp) | D-PHY PLL with fin = 12 MHz, p <= 6 (Fpref >= 2 MHz) | Tag |
|---|---|---|---|---|---|
| 1280x720@60 | 74.25 MHz | 594 / 8, integer (the boot PLL value) | 445.5 MHz | s = 2, Fvco = 1782 MHz, m/p = 148.5 -> p=2, m=297, exact | inferred (arithmetic from read code) |
| 720x480@60 (CEA, 27.000 MHz) | 27.000 MHz | 594 / 22, integer | 162 MHz | s = 3, Fvco = 1296 MHz, m/p = 108 -> p=1, m=108, exact | inferred |
| 720x480@60 (second entry, 27.027 MHz if it is the 1000/1001 variant; the advertised clocks were not read from the board) | 27.027 MHz | PLL must go fractional | 162.162 MHz | Fvco = 1297.3 MHz, m/p = 108.108: no exact (m, p<=6) | inferred; mode clock not read |
| 640x480@60 | 25.175 MHz | not an integer divide of 594; needs a fractional video PLL setting; `clk_round_rate` must equal 25175000 exactly | 151.05 MHz | s = 3, Fvco = 1208.4 MHz, m/p = 100.7: needs p a multiple of 10, but Fpref >= 2 MHz limits p <= 6; s = 2 gives 604 MHz < 1050; s = 4 gives 2416 MHz > 2100: **no exact solution** | inferred |
| 800x800@60 (boot mode) | not read (the EDID, not the tree, gives it) | `MODE_OK` unconditionally unless it equals a CEA/DMT entry | 6 x pixel clock | not computed | not measured |

## (4) What best explains no HDMI output after the commit

Ranked by how well the source supports them. None is confirmed.

1. **Source predicts `640x480@60` and the 27.027 MHz `720x480` should have been filtered out of the
   connector mode list, yet the board advertises both.** (read from source for the filter at
   `drm/bridge/sec-dsim.c:1648-1658`; the PLL arithmetic is inferred.) Either the board's compiled
   tree/DTB differs from `lf-6.18.20-2.0.0` (e.g. `adi,*`/`pref-rate` properties, or a
   different bridge ops set), or the list is not what a modetest run on the same boot shows. This does
   not explain 1280x720 (exact on both sides), so it is a consistency check, not the cause. Check
   first.
2. **A5 asks for a CEA mode that the pipeline can program, but the ADV7535 side is reprogrammed
   from a state not seen at boot.** `adv7533_dsi_power_on` runs before `adv7511_mode_set` in the
   enable path and uses `adv->curr_mode`, which still holds the previous (800x800) mode until
   `adv7511_mode_set` replaces it (read from source: `adv7511_drv.c:795-819`, `:659-765`,
   `adv7533.c:68-100`); the AVI infoframe aspect bits are chosen from that stale mode (`adv7533.c:98-103`).
   The HDMI sink is then driven with correct timing generator values only if `adv7511_mode_set`
   (`:759-760`) reprograms them. Whether the order leaves the sink without a valid signal is
   `inferred`; there is no direct sign in the source.
3. **The HDMI sink (KVM capture or panel) does not lock on the new timing.** The 800x800 mode is
   a custom mode (not CEA/DMT), so the sink's EDID presumably names it as preferred; the camera
   saw the panel dark and the KVM saw nothing. Both are consistent with an unlocked signal. If the
   DSI link or the ADV7535 timing generator was not valid for the new mode, a sink would show
   nothing either. This cannot be told apart from (2) and (1) by source. inferred.
4. **The HDMI hotplug/EDID state.** `adv7511_power_off` marks the regmap cache dirty
   (`adv7511_drv.c:372-380`) and `power_on` re-syncs it (`:347-358`); HPD override is set on ADV7535
   power on (`:306-345`). A hotplug event during the modeset could make the connector re-probe and
   rerun `sec_mipi_dsim_bridge_mode_valid`, which **overwrites `dsim->pms`, `bit_clk`, `hpar`
   with the last-validated mode** (`sec-dsim.c:1280-1306`, state written by every `mode_valid`
   call, not only the committed mode); the encoder `atomic_check` rewrites them for the committed
   mode, so this only bites if a probe runs between check and enable. inferred, low likelihood.
5. **Not supported by the source:** a lane-count change (fixed), a refusal by `adv7533_mode_valid`
   (no mode rejected), burst/sync mismatch (rejected at attach, not per mode), a fixed list of
   supported pixel clocks (not found in the ADV7535 driver; the only clock filter is the
   DSIM PLL-exact check above).

## What a board session should check

All of these are reads; none changes the display state. Run them with weston stopped the way
`display-guard.sh` does, once at 800x800 and once after A5's modeset to 1280x720 (hold the mode).

1. `modetest -c` (or the harness connector dump): does the connector still list `640x480` and
   both `720x480` entries, with clocks? Compare with the filter prediction in (3)/(4.1). (inferred
   prediction vs `not measured`)
2. Clock summary (`/sys/kernel/debug/clk/clk_summary`): rates of `video_pll_out`, `disp_pixel`,
   `disp_pixel_clk`, `dsi_phy_ref`, `dsi_core`, before and after the modeset. Expect 594 MHz /
   74.25 MHz at 1280x720 (inferred from (3)); a wrong `disp_pixel` rate points at the LCDIF side.
3. DSIM registers: `DSIM_PLLCTRL` and `DSIM_CLKCTRL` via `devmem` or the vendor debugfs if present
   (lane stop state is checked by the driver at `sec-dsim.c:855-870`; the kernel log shows
   "one or more data lanes is not in stop state" if it failed).
4. Kernel log around the commit (`dmesg`): `dsim pll config failed`, the `WARN_ON` of a missing
   D-PHY timing match (`sec-dsim.c:1038`), `adv7511` I2C errors, and the `sec_mipi_dsim` `dev_err`
   at `:1275` ("bit clk exceeds"). Absence of messages would favour (4.2)/(4.3).
5. ADV7535 state after the modeset: HPD (`/sys/class/drm/card*-HDMI-A-1/status`), the EDID hash
   unchanged, and the bridge's I2C registers if `i2cdump` is available on the board: main map `0x3d`
   (power, HPD, AVI), CEC map (`0x3b`, regs `0x16`, `0x1c`, `0x27`, `0x03`; timing-generator
   registers `0x28-0x37` are written by `adv7533_dsi_config_timing_gen`). (inferred; `i2cdump` on
   a live bridge can disturb it, so read only)
6. Repeat A5 once with `--a5-mode 1280x720` after a full 800x800 enable/disable cycle (to see
   whether a later enable at the new mode works, which would point at (4.2) stale-state ordering),
   and once at 800x800 -> 800x800 (a modeset that changes nothing) to see whether the cycle itself
   loses the HDMI signal. (inferred; this is a harness question, not a source fact)
7. Read the board's compiled DTB (`/proc/device-tree`) for `adi,disable-timing-generator`, `pref-rate`
   and the DSIM `port@1` attach; compare with `dts/imx8mn-evk.dtsi:281-293` and `:421-431`.
