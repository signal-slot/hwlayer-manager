# i.MX 8M Nano MIPI-DSI host (samsung-dsim) and ADV7535 HDMI bridge, read from source

Date: 2026-12-24. **No claim here comes from a board run.** No device was used.
Everything is read in a mainline checkout and says what the code does, not what
a running i.MX 8M Nano EVK does. The kernel on the board is not known to this
page; `docs/observed/imx8mn-board-facts-2026-12-24.md` (another item) holds it.
If the board runs a vendor or older kernel, every line number here may differ.

## Tree

| Item | Value |
|---|---|
| Repository | `torvalds/linux`, shallow clone of tag `v6.18` (sparse use) |
| Tag object | `f7b88edb52c8dd01b7e576390d658ae6eef0e134` |
| Peeled commit (the "linux@v6.18 `7d0a66e`" tag below) | `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` (committer date 2025-11-30) |
| Files read | `drivers/gpu/drm/bridge/samsung-dsim.c`, `include/drm/bridge/samsung-dsim.h`, `drivers/gpu/drm/bridge/adv7511/{adv7511_drv.c,adv7533.c,adv7511.h}`, `drivers/gpu/drm/bridge/display-connector.c`, `drivers/gpu/drm/display/drm_bridge_connector.c`, `drivers/gpu/drm/mxsfb/mxsfb_drv.c` (attach path only), `arch/arm64/boot/dts/freescale/imx8mn.dtsi`, `imx8mn-evk.dtsi` |
| Not read | DRM core (`drm_connector.c`, `drm_bridge.c`, `drm_hdmi_state_helper.c`), the mxsfb CRTC/plane code, the downstream NXP tree |

Tag used in every row: `read from source (linux@v6.18 7d0a66e)`. Paths are
relative to the kernel root. "inferred" rows are conclusions drawn from the
cited lines. "not measured" rows are things only a board can show.

## 1. Chain wired in the EVK device tree

| Fact | Where | Tag |
|---|---|---|
| `lcdif` (`fsl,imx8mn-lcdif`, `fsl,imx6sx-lcdif`) has one port, whose only endpoint goes to the DSIM input | `imx8mn.dtsi:1066-1082` | read from source (linux@v6.18 7d0a66e) |
| `mipi_dsi` is `fsl,imx8mn-mipi-dsim` with fallback `fsl,imx8mm-mipi-dsim`; port 0 is from LCDIF, port 1 is the output | `imx8mn.dtsi:1084-1113` | read from source (linux@v6.18 7d0a66e) |
| `lcdif` and `mipi_dsi` are `disabled` in the SoC file and set `okay` in the EVK file | `imx8mn.dtsi:1075`, `:1092`; `imx8mn-evk.dtsi:353-355`, `:357-359` | read from source (linux@v6.18 7d0a66e) |
| DSIM output has `data-lanes = <1 2 3 4>` and `samsung,esc-clock-frequency = <10000000>` | `imx8mn-evk.dtsi:358`, `:367` | read from source (linux@v6.18 7d0a66e) |
| The ADV7535 is a child of `&i2c2`, address `0x3d`, `compatible = "adi,adv7535"`, `adi,dsi-lanes = <4>`, interrupt on a GPIO1 pin (edge falling) | `imx8mn-evk.dtsi:215-232` | read from source (linux@v6.18 7d0a66e) |
| ADV7535 port 0 comes from the DSIM, port 1 goes to a `hdmi-connector` node with `type = "a"` | `imx8mn-evk.dtsi:26-35`, `:234-251` | read from source (linux@v6.18 7d0a66e) |
| So the chain is LCDIF -> DSIM -> ADV7535 -> hdmi-connector, in the main EVK device tree itself, not in an overlay | `imx8mn-evk.dtsi` as above; no `adv7535` in any other `imx8mn*` file or `.dtso` of the tree (grep over `arch/arm64/boot/dts/freescale`, one hit) | read from source (linux@v6.18 7d0a66e) |
| Whether the board's own `.dtb` is this one (board file, bootloader overlay, vendor tree) | - | not measured |

Sparse checkout note: `imx8mn-evk.dts` only adds regulator supplies for
`hdmi@3d` (`imx8mn-evk.dts:129-136`); the `-ddr3l`/`-ddr4` variants were not opened.

## 2. DSIM driver data for i.MX 8M Nano

| Fact | Where | Tag |
|---|---|---|
| The match table has only `fsl,imx8mm-mipi-dsim` and `fsl,imx8mp-mipi-dsim`; there is no `fsl,imx8mn-mipi-dsim` entry, so the Nano binds through its fallback compatible and gets `DSIM_TYPE_IMX8MM` | `samsung-dsim.c:2294-2305`, `:2284-2287` | read from source (linux@v6.18 7d0a66e) |
| `DSIM_TYPE_IMX8MM` and `DSIM_TYPE_IMX8MP` share one driver-data struct `imx8mm_dsi_driver_data` | `samsung-dsim.c:689-690` | read from source (linux@v6.18 7d0a66e) |
| HS PLL (VCO) window: `min_freq = 1050`, `max_freq = 2100` (MHz) | `samsung-dsim.c:654`, `:678` | read from source (linux@v6.18 7d0a66e) |
| PLL reference after the P divider must be 2..30 MHz (`pll_fin_min = 2`, `pll_fin_max = 30`); M is 64..1023; S is searched 0..5 | `samsung-dsim.c:674-677`; search loops `:746-770` | read from source (linux@v6.18 7d0a66e) |
| HS clock = VCO >> S, so the reachable HS clock is about 32.8 MHz (1050/32) to 2100 MHz, in steps the P/M/S search allows | `samsung-dsim.c:748-771` (`fout = m*fin/(p<<s)`) | inferred |
| HS clock requested is `burst_clk_rate` if the DT gives `samsung,burst-clock-frequency`, otherwise `pixel clock * bpp / lanes`; the EVK DT sets no burst clock, so the second form applies | `samsung-dsim.c:884-888`, `:2062-2066`; `imx8mn-evk.dtsi:357-370` | read from source (linux@v6.18 7d0a66e) |
| With 24 bpp (RGB888) and 4 lanes the HS clock is 6 x pixel clock: 148.5 MHz pixel clock asks for 891 MHz, inside the PLL window (VCO 1782 MHz, S=1) | `adv7533.c:151` (format), `samsung-dsim.c:887`; arithmetic is ours | inferred |
| If the PMS search finds nothing, the PLL setup logs "failed to find PLL PMS" and returns 0, and `enable_clock` returns `-EFAULT`; nothing in the DSIM bridge rejects a mode earlier | `samsung-dsim.c:813-819`, `:889-893` | read from source (linux@v6.18 7d0a66e) |
| Lane count is whatever the peripheral requests (`dsi->lanes = device->lanes`); the SoC lane maximum is 4 (`data-lanes` accepted for 1..4) | `samsung-dsim.c:1967`, `:2076` | read from source (linux@v6.18 7d0a66e) |
| Escape clock is held at or below 20 MHz | `samsung-dsim.c:896-902` | read from source (linux@v6.18 7d0a66e) |
| Bridge type of the DSIM is `DRM_MODE_CONNECTOR_DSI` | `samsung-dsim.c:2183` | read from source (linux@v6.18 7d0a66e) |

## 3. Mode limits: what the chain offers

The DSIM bridge has no `mode_valid` and no `mode_fixup`; its bridge ops are
listed at `samsung-dsim.c:1835-1846` and contain `atomic_check`, `mode_set`,
`attach` and the enable/disable hooks only (read from source (linux@v6.18
7d0a66e)). All filtering comes from the ADV7535 and the connector helpers.

| Rule | Where | Tag |
|---|---|---|
| ADV7535 chip info: `max_mode_clock_khz = 148500`, `max_lane_freq_khz = 891000`, `has_dsi`, `hpd_override_enable` | `adv7511_drv.c:1430-1441` | read from source (linux@v6.18 7d0a66e) |
| (For comparison) ADV7533 is 80000 and 800000; ADV7511 is 165000 | `adv7511_drv.c:1410-1428` | read from source (linux@v6.18 7d0a66e) |
| Bridge `mode_valid`: for chips with DSI it calls `adv7533_mode_valid` | `adv7511_drv.c:835-845` | read from source (linux@v6.18 7d0a66e) |
| `adv7533_mode_valid`: rejects `MODE_CLOCK_HIGH` if `mode->clock * bpp > max_lane_freq_khz * num_dsi_lanes`; bpp comes from the DSI device format, which is RGB888 (24) | `adv7533.c:100-111`, `:151` | read from source (linux@v6.18 7d0a66e) |
| With 4 lanes the limit is `clock * 24 > 891000 * 4`, i.e. pixel clock above 148500 kHz is rejected; 148500 kHz itself passes | arithmetic from the two rows above | inferred |
| With `adi,dsi-lanes` outside 2..4 the ADV7533 DT parse fails; the EVK sets 4 | `adv7533.c:162-172`; `imx8mn-evk.dtsi:229` | read from source (linux@v6.18 7d0a66e) |
| HDMI-side TMDS limit: `hdmi_tmds_char_rate_valid` rejects `tmds_rate > 1000 * max_mode_clock_khz`, i.e. above 148.5 MHz TMDS character rate | `adv7511_drv.c:822-833` | read from source (linux@v6.18 7d0a66e) |
| That TMDS hook is reached through the connector helper: `drm_bridge_connector_mode_valid` calls `drm_hdmi_connector_mode_valid` when a bridge has `DRM_BRIDGE_OP_HDMI`, and the connector's `tmds_char_rate_valid` forwards to the bridge hook; the ADV7511 driver sets `DRM_BRIDGE_OP_HDMI` | `drm_bridge_connector.c:354-364`, `:387-401`, `:449`; `adv7511_drv.c:1323-1325` | read from source (linux@v6.18 7d0a66e) |
| What `drm_hdmi_connector_mode_valid` computes (TMDS rate for 8 bpc RGB is assumed to equal the pixel clock) is in DRM core, not read | - | inferred |
| Effect: 1920x1080@60 (148.5 MHz) fits both limits and is the largest standard CEA mode; 1080p at 50/30/25/24 Hz, 720p, 576p/480p and 1024x768@60 (65 MHz) are below them. 3840x2160 (297/594 MHz at 30/60 Hz) and 1920x1200@60 reduced blanking (154 MHz) are rejected | arithmetic from the rules above | inferred |
| Which of those modes the NanoKVM sink actually lists is decided by its EDID | - | not measured |
| `samsung_dsim_atomic_check` edits the adjusted mode: on `DSIM_TYPE_IMX8MM` it sets NHSYNC/NVSYNC and clears the positive-sync flags (glue logic inverts sync) | `samsung-dsim.c:1762-1792` | read from source (linux@v6.18 7d0a66e) |
| With more than one lane, if the horizontal front porch is not a multiple of the lane count, `hsync_start`, `hsync_end` and `htotal` are all increased by the remainder (HFP rounded up to a multiple of 4 on the EVK). The mode the LCDIF actually scans out can therefore have a slightly longer line than the mode userspace listed | `samsung-dsim.c:1794-1823` | read from source (linux@v6.18 7d0a66e) |
| Consequence of the row above: the refresh rate of the scanned-out mode can be slightly below the listed rate for modes whose HFP is not a multiple of 4 | arithmetic: `htotal` grows by up to 3 pixels | inferred |
| Whether an unusual mode makes the DSIM PLL, the ADV7535 or the sink fail after the atomic commit (mode listed but black screen) | - | not measured |

## 4. Hot-plug detect and EDID (what a KVM sink sees)

| Fact | Where | Tag |
|---|---|---|
| Bridge ops are `DETECT | EDID | HDMI`, plus `HPD` only if the I2C node has an interrupt; the EVK DT gives one (GPIO1 pin 9, falling edge) | `adv7511_drv.c:1323-1327`; `imx8mn-evk.dtsi:226-228` | read from source (linux@v6.18 7d0a66e) |
| With `HPD` present the connector is `DRM_CONNECTOR_POLL_HPD` (no polling thread); without, it polls for connect and disconnect | `drm_bridge_connector.c:845-849` | read from source (linux@v6.18 7d0a66e) |
| Detect reads the ADV7535 `STATUS` register HPD bit; connected means HPD high | `adv7511_drv.c:613-654` (`adv7511_detect`), `:404-436` (`hpd_work`) | read from source (linux@v6.18 7d0a66e) |
| The ADV7535 sets the HPD override bit at power-up and clears it after detect, because the chip needs it "for proper HPD" | `adv7511_drv.c:326-341`, `:361-363`, `:641-650` | read from source (linux@v6.18 7d0a66e) |
| On a plug event while already powered, the driver marks the register cache dirty and power-cycles the bridge, because the chip resets its registers on unplug | `adv7511_drv.c:419-427` | read from source (linux@v6.18 7d0a66e) |
| A hotplug change is reported through `drm_bridge_hpd_notify` only when the cached status changes | `adv7511_drv.c:429-435` | read from source (linux@v6.18 7d0a66e) |
| EDID is read by the bridge's own `edid_read` hook, in 128-byte blocks over the ADV7535 internal EDID I2C client (segment register set per 2 blocks), with a 200 ms wait for the EDID-ready interrupt | `adv7511_drv.c:493-514`, `:516-585`, `:587-610` | read from source (linux@v6.18 7d0a66e) |
| The connector helper reads EDID only when detect says connected; an invalid EDID falls to the no-EDID path | `drm_bridge_connector.c:287-312` | read from source (linux@v6.18 7d0a66e) |
| Connector `get_modes` uses the EDID of the last `DRM_BRIDGE_OP_EDID` bridge in the chain; the ADV7535 is that bridge (the `hdmi-connector` bridge has no DDC property in the EVK node, so it offers none of its own) | `drm_bridge_connector.c:315-343`, `:670-679`; `imx8mn-evk.dtsi:26-35` | read from source (linux@v6.18 7d0a66e) |
| The `display-connector` bridge, if it were the EDID source, would detect through DDC probe or HPD GPIO; the EVK node sets neither | `display-connector.c:41-75`, `:294-330`; `imx8mn-evk.dtsi:26-35` | read from source (linux@v6.18 7d0a66e) |
| Net: a sink with a valid EDID gives a mode list that is the EDID modes minus those failing section 3; HPD low gives `disconnected` and no modes. A KVM that holds HPD high with an empty or broken EDID would give no EDID modes (fallback modes come from DRM core, not read) | combination of the rows above | inferred |
| What the NanoKVM presents (EDID content, HPD timing) | - | not measured |

## 5. Vblank and flip timing

| Fact | Where | Tag |
|---|---|---|
| The vblank interrupt of the pipeline is the LCDIF `CUR_FRAME_DONE` interrupt handled in mxsfb; neither the DSIM nor the ADV7535 code calls `drm_crtc_handle_vblank` or touches the CRTC | `mxsfb_drv.c:155-170` (handler); `grep -n vblank` over `samsung-dsim.c` and `adv7511/*.c` has no hit | read from source (linux@v6.18 7d0a66e) |
| The DSIM runs in video mode with sync pulses (flags `VIDEO | VIDEO_SYNC_PULSE | NO_EOT_PACKET | VIDEO_HSE`, no burst), so it streams what the LCDIF scans out continuously, no command-mode TE handshake; the TE interrupt registration is skipped for video-mode devices | `adv7533.c:151-153`; `samsung-dsim.c:1956-1959`, `:1071-1085` | read from source (linux@v6.18 7d0a66e) |
| So the bridges add no vblank source or flip fence of their own. They add pipeline latency (DSI link, ADV7535 retiming) that the LCDIF vblank timestamp does not include | derived from the rows above | inferred |
| How many milliseconds the chain adds between flip and picture on the KVM | - | not measured |
| DSIM sets bridge timings `de_low` for `DSIM_TYPE_IMX8MM` (pixel-data/sync polarity hints for the previous bridge) | `samsung-dsim.c:2108-2115`, `:2186-2189` | read from source (linux@v6.18 7d0a66e) |

## 6. Connector type and name userspace sees

| Fact | Where | Tag |
|---|---|---|
| mxsfb attaches the first bridge with flags 0, not `DRM_BRIDGE_ATTACH_NO_CONNECTOR`, so the bridges create the connector | `mxsfb_drv.c:138` | read from source (linux@v6.18 7d0a66e) |
| DSIM `attach` forwards the same flags to the next bridge (the ADV7535) | `samsung-dsim.c:1825-1833` | read from source (linux@v6.18 7d0a66e) |
| ADV7535 `attach` attaches the `hdmi-connector` bridge with `NO_CONNECTOR`, then, because its own flags do not have it, calls `drm_bridge_connector_init` | `adv7511_drv.c:847-872`, `:760-772`, `:1226` | read from source (linux@v6.18 7d0a66e) |
| `drm_bridge_connector_init` takes the connector type from the last bridge in the chain: that is the `hdmi-connector` bridge. `type = "a"` in DT makes it `DRM_MODE_CONNECTOR_HDMIA`; the ADV7535 bridge itself also declares `HDMIA`. The DSIM's `DSI` type is not used | `drm_bridge_connector.c:669-679`, `:755-756`, `:772-773`; `display-connector.c:247-262`; `adv7511_drv.c:1353`; `imx8mn-evk.dtsi:28-30` | read from source (linux@v6.18 7d0a66e) |
| Only one connector is created on this card: the LCDIF has one port and one chain | `imx8mn.dtsi:1074-1082`; `mxsfb_drv.c:115-148` | read from source (linux@v6.18 7d0a66e) |
| Therefore userspace should see one connector of type HDMI-A, named `HDMI-A-1` (DRM names it `<type name>-<index per type>`; that naming code is in DRM core, not read), and no `DSI-1` | combination of the rows above | inferred |
| Connector name, id and whether a second card or `DSI` connector exists | - | not measured |

## 7. What the board probe and KVM capture should confirm

1. **Connector:** one connector, type HDMI-A, name `HDMI-A-1`, no `DSI-*`. If a `DSI-1` appears the kernel is not this code path (vendor tree with a different bridge model).
2. **Driver binding:** `fsl,imx8mm-mipi-dsim` (not an `imx8mn` entry) bound for the DSIM, `adv7535` on I2C bus 2 address `0x3d`; the DT lists `adi,dsi-lanes = <4>`.
3. **Modes with a sink attached** (the NanoKVM): the connector's mode list should contain no mode with pixel clock above 148.5 MHz, whatever the sink's EDID advertises; 1920x1080@60 (148.5 MHz) is the expected maximum. Record the full list and mark each mode as inside or outside the 148.5 MHz limit.
4. **HPD:** with the KVM cable plugged, status `connected`; unplugged, `disconnected`. Note whether the connector stays `connected` after a KVM-side change (EDID swap), since the driver power-cycles the bridge on a plug event.
5. **Timing of the scanned-out mode:** compare the listed mode's `htotal` with the mode the LCDIF actually runs (for example from a modetest/`drm-harness` commit readback), for a mode whose HFP is not a multiple of 4. Expected `htotal` grows by up to 3 (section 3).
6. **KVM picture:** the NanoKVM capture of 1920x1080@60 should be stable; a black or flickering picture at a listed mode below 148.5 MHz would be a finding that this page does not explain (not measured here).
7. **Vblank:** the vblank counter rate must match the scanned-out mode's refresh rate; the bridges add no vblank source (section 5).

## Open points not covered (not read)

- DRM core naming and the TMDS-rate computation (`drm_connector.c`, `drm_hdmi_state_helper.c`).
- The LCDIF pixel-clock rate limits (`imx8mn.dtsi` clocks, clock tree), which could cut the usable pixel clocks below what is listed here. This belongs to the mxsfb/driver pages.
- The vendor (NXP/Toradex) tree, if the board runs one.
