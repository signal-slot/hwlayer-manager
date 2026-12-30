# RT1170 EVK RK055 panel: frame period from the Zephyr shield, read from source (2026-12-24)

Host-only source read. Nothing here was run on a board, and **no RT1170 blend
figure exists yet**, so this page makes no statement on whether the blend fits
before the next latch (`precomposition-design.md` §9, third bullet). It only
fixes the number that figure will be compared with.

**Source reading in support of portability and timing evidence only.** It
never counts toward M1 to M3, and the choice of the
M3-06 third target stays with the owner.

Tags: **read from source** (a file and line in the tree named below),
**inferred** (computed or concluded from those rows, not measured).

## 1. What was read

| Item | Value |
|---|---|
| Zephyr tree | `$ZEPHYR_WORKSPACE/zephyr` (`/opt/zephyrproject/zephyr` in the task image), `git describe` = `v4.5.0`, HEAD `41d10b59730` |
| HAL | `modules/hal/nxp/mcux/mcux-sdk-ng/devices/RT/RT1170/MIMXRT1176/drivers/fsl_clock.h` of the same workspace |
| Line numbers | v4.5.0 tree; `rt1170-lcdifv2-source.md` cites a `main` checkout (`bc833f46`), so its line numbers can differ from these |

Paths below are relative to `zephyr/` unless they start with `modules/`.

## 2. RT1170 display shields and which one is the RK055

| Fact | Where | Tag |
|---|---|---|
| Shields with RT1170 files: `rk055hdmipi4ma0` (cm7 `.overlay`, `.conf`, `.defconfig`), `g1120b0mipi` (cm7 `_A`, `_B` overlays) | `boards/shields/rk055hdmipi4ma0/boards/mimxrt1170_evk_mimxrt1176_cm7.*`; `boards/shields/g1120b0mipi/boards/mimxrt1170_evk_mimxrt1176_cm7_{A,B}.overlay` | read from source (file existence) |
| `rk055hdmipi4m` has board files only for `mimxrt595_evk`, yet its doc page lists `mimxrt1170_evk//cm7` as a build target | `boards/shields/rk055hdmipi4m/boards/` (listing); `boards/shields/rk055hdmipi4m/doc/index.rst:61` | read from source |
| `rk055hdmipi4ma0` doc page lists `mimxrt1170_evk//cm7` as a build target | `boards/shields/rk055hdmipi4ma0/doc/index.rst:58` | read from source |
| `rk043fn02h_ct` (parallel RGB 480x272) has no `boards/` directory and no RT1170 file; it is a parallel-LCD shield and was read only for completeness (§7) | `boards/shields/rk043fn02h_ct/` (listing) | read from source |
| `g1120b0mipi` is a 400x392 one-lane MIPI panel, not the RK055; it sets no `display-timings` (command mode, `chosen zephyr,display` is the panel node) | `boards/shields/g1120b0mipi/g1120b0mipi.overlay:9`, `:39-55` | read from source |
| The RK055 panel on the RT1170 EVK is therefore `rk055hdmipi4ma0` (HX8394 controller); `rk055hdmipi4m` (RM68200) is the same panel size with other porches | `rk055hdmipi4ma0.overlay:77-86`; `rk055hdmipi4m.overlay:78-87` | read from source (that the board on the farm carries one or the other is not known: no board fact yet) |

## 3. Panel timings

`rk055hdmipi4ma0` (the RT1170 shield), `boards/shields/rk055hdmipi4ma0/rk055hdmipi4ma0.overlay`:

| Property | Value | Line | Tag |
|---|---|---|---|
| `width` / `height` | 720 / 1280 | `:36-37` | read from source |
| `hsync-len` | 6 | `:41` | read from source |
| `hfront-porch` | 12 | `:42` | read from source |
| `hback-porch` | 24 | `:43` | read from source |
| `vsync-len` | 2 | `:44` | read from source |
| `vfront-porch` | 16 | `:45` | read from source |
| `vback-porch` | 14 | `:46` | read from source |
| `hsync-active`, `vsync-active` | 0, 0 | `:47-48` | read from source |
| `de-active`, `pixelclk-active` | 1, 0 | `:49-50` | read from source |
| `clock-frequency` | 62346240 Hz | `:56` | read from source |
| comment on the clock: "(height + vsync-len + vfront-porch + vback-porch) * (width + hsync-len + hfront-porch + hback-porch) * frame rate" | | `:51-55` | read from source |

The RT1170 cm7 overlay of the shield changes no timing: it sets the DSI
`phy-clock` to 792000000 and the LCDIF `data-bus-width` to "24-bit"
(`boards/shields/rk055hdmipi4ma0/boards/mimxrt1170_evk_mimxrt1176_cm7.overlay:7-14`,
read from source).

For comparison, `rk055hdmipi4m` (`boards/shields/rk055hdmipi4m/rk055hdmipi4m.overlay`) uses
`hsync-len` 8 (`:41`), `hfront-porch` 32 (`:42`), `hback-porch` 32 (`:43`), the same vertical
values (`:44-46`) and the same `clock-frequency` 62346240 (`:56`): read from source.

## 4. Refresh rate and frame period

Totals (inferred from §3):

```
htotal = width  + hsync-len + hfront-porch + hback-porch
       = 720 + 6 + 12 + 24                 = 762 pixel clocks
vtotal = height + vsync-len + vfront-porch + vback-porch
       = 1280 + 2 + 16 + 14                = 1312 lines
pixels per frame = 762 * 1312              = 999 744
```

**(a) At the devicetree `clock-frequency`** (62 346 240 Hz; this is the figure the shield
author's formula at `:51-55` computes from; inferred):

```
refresh = 62 346 240 / 999 744  = 62.362 Hz
period  = 999 744 / 62 346 240  = 0.016035 s = 16.035 ms
```

**(b) At the clock the SoC code actually programs** (inferred, see the caveat in §5). The
LCDIF root divider is `SYS_PLL2_FREQ / clock-frequency + 1` in integer arithmetic
(`soc/nxp/imxrt/imxrt11xx/soc.c:593-603`, read from source); `SYS_PLL2_FREQ` is
24 MHz * 22 = 528 MHz (`.../MIMXRT1176/drivers/fsl_clock.h:104-105,108`, read from source);
the HAL says `clock_root_config_t.div` "is the actual divider"
(`fsl_clock.h:1897`, read from source). So:

```
div        = 528 000 000 / 62 346 240 + 1 = 8 + 1 = 9      (integer division gives 8)
root clock = 528 000 000 / 9              = 58 666 666.7 Hz
refresh    = 58 666 666.7 / 999 744       = 58.682 Hz
period     = 999 744 / 58 666 666.7       = 0.017041 s = 17.041 ms
```

| Case | Pixel clock | Refresh | Frame period | Tag |
|---|---|---|---|---|
| (a) devicetree value | 62.346 MHz | 62.362 Hz | 16.035 ms | inferred |
| (b) root divider 9 | 58.667 MHz | 58.682 Hz | 17.041 ms | inferred |

`rk055hdmipi4m` for reference (inferred): 792 * 1312 = 1 039 104 pixels; at 62 346 240 Hz
that is exactly 60.000 Hz, 16.667 ms; at 58.667 MHz it is 56.459 Hz, 17.712 ms. The
`rk055hdmipi4m` porches were chosen for 60 Hz and the `ma0` porches give 62.36 Hz with the same
clock, so the `ma0` timings are not a 60 Hz mode at that clock (inferred).

## 5. Caveats on the number

- The page computes the *LCDIF output* frame period. The shield timings drive the LCDIF DPI
  output, which the MIPI DSI driver forwards in video mode with the same porches
  (`drivers/mipi_dsi/dsi_mcux_2l.c:801-826` copies `hfp/hbp/hsw/vfp/vbp` from the LCDIF node;
  read from source). Whether the panel itself refreshes at that rate is the panel's DSI
  receiver; not read here.
- The DSI driver reads the real pixel clock back with `clock_control_get_rate`
  (`dsi_mcux_2l.c:478-481`) and requires `pixel clock * bits / lanes <= D-PHY bit clock`
  (`:506`); the rate comes from `CLOCK_GetRootClockFreq` of the root
  (`drivers/clock_control/clock_control_mcux_ccm_rev3.c:176`) (all read from source). The
  DSI check is `58.67 MHz * 24 / 2 = 704 Mbit/s` (inferred, 24-bit packet from
  `rk055hdmipi4ma0.overlay:66-67`) against the 792 MHz PHY clock of the cm7 overlay
  (`...cm7.overlay:9`) (inferred). Note the default shield value is `phy-clock = 748154880`
  (`rk055hdmipi4ma0.overlay:75`), which is exactly `62346240 * 24 / 2` (inferred).
- Which of (a) and (b) the hardware runs is **not known** from source: it depends on the
  LCDIF root divider semantics in the CCM (`CLOCK_SetRootClock` writes `div`, HAL calls it the
  actual divider) and on the eLCDIF pixel clock equalling the root clock (not read from the RM
  here). Only a board measurement (vsync interval) settles it. Treat 16.0 ms to 17.0 ms as the
  *source-implied range* (inferred), not as a measured period.

## 6. Output size and framebuffer pixel formats

| Fact | Where | Tag |
|---|---|---|
| Output 720 x 1280 (portrait: width 720, height 1280); the DSI side repeats it (`pixelPayloadSize` = LCDIF width, `panelHeight` = LCDIF height) | `rk055hdmipi4ma0.overlay:36-37`, `:83-84`; `dsi_mcux_2l.c:806-807` | read from source |
| LCDIF framebuffer format from the shield: `PANEL_PIXEL_FORMAT_RGB_565` (2 bytes per pixel; 720*1280*2 = 1 843 200 bytes, inferred) | `rk055hdmipi4ma0.overlay:59` | read from source |
| DSI side: panel node `pixel-format = MIPI_DSI_PIXFMT_RGB565`, but `dpi-color-coding` and `dpi-pixel-packet` are "24-bit", LCDIF `data-bus-width` "24-bit" (cm7 overlay) | `rk055hdmipi4ma0.overlay:85, 66-67`; `...cm7.overlay:13` | read from source (how the 16-bit buffer is expanded onto the 24-bit DPI bus is the controller's job; not read) |
| The default display controller on `mimxrt1170_evk` cm7 is **eLCDIF** (`zephyr_lcdif: &lcdif`), not LCDIFv2; the comment says "Change to lcdifv2 to switch controller" | `boards/nxp/mimxrt1170_evk/mimxrt1170_evk_mimxrt1176_cm7.dts:91-92`; `dts/arm/nxp/imxrt/imxrt11xx/nxp_rt11xx.dtsi:399-412` (`lcdif` = `nxp,imx-elcdif`, `lcdifv2` = `nxp,imx-lcdifv2`) | read from source |
| eLCDIF driver formats: RGB565, XRGB8888, RGB888 | `drivers/display/display_mcux_elcdif.c:34-35`; mapping `:313-319` | read from source |
| LCDIFv2 driver formats (if the board is switched to it): RGB565, ARGB8888, RGB888 | `drivers/display/display_mcux_lcdifv2.c:33-34`; mapping `:191-196` | read from source |
| eLCDIF driver default frame-buffer heap: 2 buffers of 3 686 400 bytes (1280x720x4) unless the application passes full-size buffers | `drivers/display/Kconfig.mcux_elcdif:16-37`; `display_mcux_elcdif.c:32` | read from source |
| The shield's cm7 conf/defconfig only tune LVGL (`CONFIG_LV_Z_VDB_SIZE=20`, partial refresh) | `boards/shields/rk055hdmipi4ma0/boards/mimxrt1170_evk_mimxrt1176_cm7.conf:1`, `.defconfig:5-13` | read from source |

Note for the blend comparison (inferred): the shield's display path is RGB565 or, if the app
sets another format, XRGB8888/RGB888 on eLCDIF; the blend crate works on 32-bit pixels, so the
frame that the bench produces is not necessarily in a format the shield scans out. That is a
property of the shield defaults, not a measured limit.

## 7. Other RT1170 display shield: parallel `rk043fn02h_ct` (for completeness)

480 x 272, `hsync-len` 41, `hfront-porch` 4, `hback-porch` 8, `vsync-len` 10, `vfront-porch` 4,
`vback-porch` 2, `clock-frequency` 9210240, RGB565, 16-bit bus
(`boards/shields/rk043fn02h_ct/rk043fn02h_ct.overlay:28-47`, read from source). htotal 533,
vtotal 288, 153 504 pixels, 9 210 240 / 153 504 = 60.000 Hz, 16.667 ms (inferred). The shield
has no RT1170 board file (§2), so this is not the RK055.

## 8. Latch handling

| Fact | Where | Tag |
|---|---|---|
| Default controller is eLCDIF (§6). It has no shadow registers or layer trigger: `display_write` queues the next buffer with `ELCDIF_SetNextBufferAddr`, starts RGB mode on first write, enables the frame-done, vsync-edge and TX-FIFO-underflow interrupts, then blocks on a semaphore | `display_mcux_elcdif.c:226-246` | read from source |
| The ISR gives the semaphore only when `CurFrameDone` is set **and** `CUR_BUF` equals the active buffer; so "latched" means the engine is scanning the queued buffer | `display_mcux_elcdif.c:412-427` | read from source |
| The same conclusion for eLCDIF is already in `rt1170-lcdifv2-source.md` §4 (rows citing `display_mcux_elcdif.c:226-227`, `:412-427`) | `docs/rt1170-lcdifv2-source.md:132-133` | read from source (that page); "latched = scanning" inferred there |
| If the board is switched to LCDIFv2: layer config is shadowed and applied "on VSYNC of next frame" after `LCDIFV2_TriggerLayerShadowLoad` (HAL comment, per layer); Zephyr's `display_write` triggers it and waits for the vertical-blanking interrupt (`display_mcux_lcdifv2.c:116-134`, ISR `:226-243`) | `docs/rt1170-lcdifv2-source.md:120-130` (not re-read here) | read from source (that page's rows; not re-verified against v4.5.0 line numbers) |
| The timing relation between the queued-address write and the frame boundary (does a write late in the frame take effect at the next frame start) is not stated in the driver | `display_mcux_elcdif.c:226-246` (absence) | inferred, open: needs the RM or a board run |

## 9. What this does and does not give the next item

Gives (inferred): a source-implied frame period of 16.035 ms (devicetree clock) or
17.041 ms (clock actually programmed if the divider is 9), for 720x1280, RGB565 on eLCDIF.

Does not give: a blend figure, a fit verdict, a measured vsync period, or the display
revision on the farm's board. The bench-run item has to supply the blend time; a vsync
interval on the board (ELCDIF `VsyncEdge` interrupt or the panel view) would settle (a) vs (b).
