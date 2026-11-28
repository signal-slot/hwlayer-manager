# STM32MP257 DSI host: modeset path, read from one pinned source (partial)

Date of reading: 2026-11-29. **Nothing here is a board measurement and no board was touched.** Every row is tagged **read from source** or **inferred**. This note is **partial**: the source could only be read through a web page that stops before the modeset functions (see "Reading limits"). The rows not reached are listed at the end.

## Pinned source

One tree only: ST's public `STMicroelectronics/linux`, tag `v6.6-stm32mp-r3.1`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (kernel 6.6.129), file `drivers/gpu/drm/stm/dw_mipi_dsi-stm.c`, read at
<https://github.com/STMicroelectronics/linux/blob/548f960c059bc4b9165cb69895fd67551f6061ca/drivers/gpu/drm/stm/dw_mipi_dsi-stm.c>.

Why this tag: `docs/observed/stm32mp257.md` names the board image as OpenSTLinux `5.0.17-openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10` with kernel 6.6.129, and `docs/stm32mp257-ltdc-source-diff-6.6.md` found `548f960c` to be the only ST 6.6 ref with sublevel 129. That the board kernel was built from that commit is **inferred**, as stated there. `drivers/gpu/drm/bridge/synopsys/dw-mipi-dsi.c` was not read at all.

## Reading limits

- The file was read through a fetched HTML page, not a checkout (raw and `gh`/`git` fetches were refused or rate-limited, HTTP 429). The page header says the file has 1521 lines; the page was cut at the end of `hstt_phy_141_table[]`, about line 740.
- The page dropped blank lines and they were restored by inference. **Every line number below is therefore approximate (a few lines either way)**; the identifier named in each row is exact and can be found with `grep -n`.

## Rows reached

| # | Fact | Where (approx.) | Tag |
| --- | --- | --- | --- |
| 1 | Three DSI host IP versions are known: 1.30, 1.31, 1.41 (`HWVER_130/131/141`). | `dw_mipi_dsi-stm.c:27-29` | read from source |
| 2 | Wrapper registers used for DSI on/off: `DSI_WCR` bit `WCR_DSIEN` (DSI enable); `DSI_WCFGR` has `WCFGR_DSIM` (mode) and `WCFGR_COLMUX` (colour multiplexing); `DSI_WISR` has `WISR_PLLLS` (PLL lock) and `WISR_RRS` (regulator ready). | `:39-48` | read from source |
| 3 | Pre-1.41 PLL registers (`DSI_WRPCR`): `PLLEN`, `NDIV` (7 bit), `IDF`, `ODF`, `REGEN`, `BGREN`. Limits: IDF 1..7, NDIV 10..125, ODF 1..8. | `:54-67` | read from source |
| 4 | Version 1.41 PHY has a different register set: `DSI_WPCR1` (`CCF`, `HSFR`, `DLD`), `DSI_WRPCR0` (`IDF`, `NDIV`, `PSC` shadow control), `DSI_WRPCR1` (`PROP`, `GMP`, `INT`, `BIAS`, `VCO`, `ODF`), `DSI_WRPCR2` (`SEL`, `PLLEN`, `UPD` copies the shadow registers, `CLR`, `FPLL`). The PLL is shadowed and takes effect on `WRPCR2_UPD`. | `:69-94` | read from source |
| 5 | Limits for 1.41: IDF 1..16, NDIV 64..625; lane rate 80000..2500000 kbps; Fvco 320000..1250000 kbps. Pre-1.41: lane rate 31250..500000 kbps. | `:113-134` | read from source |
| 6 | Poll constants for regulator, PLL lock and FIFO empty: sleep 1000 us, timeout 200000 us. | `:136-138` | read from source |
| 7 | Per-instance state holds `lane_mbps`, `format`, `hw_version`, `lane_min_kbps` / `lane_max_kbps`, the clocks `pllref_clk`, `pclk`, `px_clk`, a `txbyte_clk` clock hardware, the two regulators and a `probe_done` flag. | `:140-157` | read from source |
| 8 | Colour mapping `dsi_color_from_mipi`: RGB888 to `DSI_RGB888`, RGB666 to `CONF2`, RGB666 packed to `CONF1`, RGB565 to `CONF1`; any other format logs a debug line and uses RGB888. | `:185-201` | read from source |
| 9 | Pre-1.41 lane-rate PLL search `dsi_pll_get_params`: output = `clkin * ndiv / (idf * odf)` (`dsi_pll_get_clkout_khz`, rounded to closest). It restricts Fvco to `lane_min*2*ODF_MAX .. lane_max*2*ODF_MIN`, loops IDF 1..7 and ODF 1,2,4,8, picks `ndiv = round(idf*odf*clkout/clkin)` inside the allowed range, keeps the smallest absolute error and returns at once on an exact hit. It returns 0 even if nothing matched (the outputs are then not written). | `:203-272` | read from source |
| 10 | The caller's `clkout_khz` is a half-rate clock: the 1.41 variant computes `lane_mbps = 2 * clkout_khz / 1000`, so lane rate is twice the PLL output (double data rate). | `:354` | read from source |
| 11 | 1.41 PLL search `dsi_phy_141_pll_get_params`: finds the first entry of the table `dppa_map[]` (upper bound of a data-rate range in Mbps; columns `hs_freq`, `odf`, `vco`, `prop`) whose bound exceeds `lane_mbps`, warns if it fell off the end, maps the table `odf` code 0..3 to ODF 1/2/4/8, then brute-forces IDF 1..16 and NDIV 64..625 for the smallest error against `clkout_khz`. The table covers 80 to 2500 Mbps. | `:274-400` | read from source |
| 12 | Which of the two PLL paths runs on STM32MP257 (the 1.41 one) was not read from the probe code. The MP25 DSI being IP 1.41 is **inferred** from the presence of the 1.41 path and from `lane_max` 2.5 Gbps, which the 500 Mbps pre-1.41 limit could not serve. | `:131-134` | inferred |
| 13 | A pixel clock above what one lane rate allows would have to fail in `mode_valid` or PLL setup; the lane count and the lane-rate check were not read. | not reached | inferred |

## Comparison with the A5 row

`docs/stm32mp257-board-scenarios-2026-11-28-trace.md` records A5 modeset as a PASS from 1920x1080@60 to 1920x1080@50 and back on the HDMI connector. That run says nothing about the DSI host's enable order, PLL values or lane rate, so rows 1 to 13 are **not explained by** it and it is **not explained by** them either; no row here is compared further. The result is not re-tagged here.

## Rows not reached

- Bridge `attach` and `host_attach`, and the order of `bridge->enable`, `pre_enable`, `disable`, `post_disable` between the DSI host and the next bridge.
- `dw_mipi_dsi_stm_mode_valid` and its `lane_mbps` checks; `dw_mipi_dsi_stm_get_lane_mbps` (where the PLL search above is called, including the bits-per-pixel and lane arithmetic and the `px_clk` rounding).
- `dw_mipi_dsi_phy_init`, `phy_power_on`, `phy_power_off`, and the regulator, `DSI_WCR` and PLL lock sequences they run.
- `dw_mipi_dsi_stm_probe`, `hw_version` detection, `txbyte_clk` registration, the `dw_mipi_dsi_plat_data` and `phy_ops` tables.
- Runtime PM, suspend and resume of the DSI host.
- What happens to the DSI link when the CRTC goes off and on (whether the PLL and PHY are powered down per modeset, and whether the link is brought back with a full `phy_init`).
- `drivers/gpu/drm/bridge/synopsys/dw-mipi-dsi.c` entirely (`mode_set`, `bridge_atomic_enable` / `disable`, `dw_mipi_dsi_mode_set`, video and command mode switch).

To finish: clone `STMicroelectronics/linux` at the commit above and read these with `git show 548f960c059bc4b9165cb69895fd67551f6061ca:PATH | cat -n`; that also gives exact line numbers for rows 1 to 11.
