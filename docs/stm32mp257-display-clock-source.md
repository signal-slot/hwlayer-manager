# STM32MP257 display clock tree: LTDC pixel clock, DSI and LVDS PHY clocks, read from source

Date of reading: 2026-11-29. This is **portability evidence only**. It counts toward neither M1, M2 nor M3.
**Nothing here is a board measurement.** No board was used.

## Verdict

- The LTDC kernel clock `ck_ker_ltdc` is a gate whose only parent is RCC **flexgen channel 27**. The gate is bit 1 of
  `RCC_LTDCCFGR`. (read from source, `clk-stm32mp25.c:577-581`, `:404`)
- Caveat: in mainline `v6.18` `stm32mp255.dtsi` the LTDC `lcd` clock is `clk_flexgen_27_fixed`, not `CK_KER_LTDC`
  (read from source, `stm32mp255.dtsi:10`), which differs from ST's tree as recorded in the other document. See the
  dtsi section; the definition of that node was not read.
- The DSI PHY clock `clk_phy_dsi` is a mux of flexgen 28 and HSE. The LVDS PHY clock `ck_ker_lvdsphy` is a mux of
  flexgen 32 and HSE. Each has its own flexgen channel, so the PHY clocks are **independent of the LTDC flexgen 27**.
  (read from source, `:160-167`, `:604-619`)
- The DSI lane-byte clock `clk_lanebyte` is a mux of an external `DSI_TXBYTE` input (supplied by the DSI PHY) and
  `ck_ker_ltdc`. So the DSI side can **take** the LTDC clock as its lane-byte clock. (read from source, `:155-158`,
  `:589-595`)
- The RCC driver has **no LVDS pixel clock of its own**. The LVDS pixel clock `clk_pix_lvds` is registered by the LVDS
  driver (see the other documents); it does not appear in `clk-stm32mp25.c`. (read from source: no match for it in the
  file, checked with `grep -n`)
- **Two outputs with independent pixel clocks: not supported by this clock tree as wired for LTDC.** There is one LTDC
  kernel clock (flexgen 27), one LTDC. The two PHYs have separate flexgen channels, but both PHY-side rates are derived
  per output, while the LTDC has a single pixel clock. This is **inferred**, see "WP5-07".

What was **not** read: the flexgen divider/mux driver itself (`clk-flexgen`-style code that sits behind the
`FLEXGEN_xx` indices), the PLL4..PLL8 definitions (they are not in this file: the flexgen inputs come from the DT
`clocks` list), and the three dtsi files for this tag. See "Not read".

## Tags and pins

- **read from source**: stated by a file of **mainline Linux, tag `v6.18`**,
  file `drivers/clk/stm32/clk-stm32mp25.c` (2001 lines, fetched from
  <https://raw.githubusercontent.com/torvalds/linux/v6.18/drivers/clk/stm32/clk-stm32mp25.c>). Line numbers below are
  for that file and were counted with `grep -n` on the fetched copy. The commit SHA of the tag was not looked up.
- **inferred**: a conclusion drawn from source rows. It is not stated by any file.
- **board facts**: none new. The board runs kernel 6.6.129 (observed 2026-11-28, see
  [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md)). This
  document is for v6.18 mainline; the board's 6.6 clock driver was **not** read, so that it matches is **inferred**
  at most.
- ST's own tree (`v6.18-stm32mp`, commit `3056405e0479330b0889c2a971452bfd10014b70`, used by the other documents) was
  **not** read for the clock driver. The mainline and the ST tree can differ.

## Clocks in `clk-stm32mp25.c`

| # | Claim | Tag | Where (`v6.18`) |
|---|---|---|---|
| 1 | The driver names the flexgen outputs `FLEXGEN_07` .. `FLEXGEN_63` as input indices in one enum, together with `HSE`, `ICN_*` bus clocks, `ICN_APB4`, `PLL3` and `DSI_TXBYTE`. These are parent *indices* into the DT `clocks` list of the RCC node, not clocks defined in this file. | read from source | `clk-stm32mp25.c:44-125` |
| 2 | `ck_ker_ltdc` is `CLK_HW_INIT_INDEX("ck_ker_ltdc", FLEXGEN_27, &clk_stm32_gate_ops, CLK_SET_RATE_PARENT)`: a **gate** with the single parent `FLEXGEN_27`. `CLK_SET_RATE_PARENT` means a rate request on the LTDC clock is passed up to flexgen 27. | read from source | `:577-581` |
| 3 | The gate is `GATE_CFG(GATE_LTDC, RCC_LTDCCFGR, 1, 0)`: bit 1 of `RCC_LTDCCFGR`. It is exported as `CK_KER_LTDC` with `SEC_RIFSC(80)`. | read from source | `:404`, `:1826` |
| 4 | The LTDC bus clock `ck_icn_p_ltdc` uses the same gate bit `GATE_LTDC` with parent `ICN_APB4`, exported as `CK_BUS_LTDC` with `SEC_RIFSC(80)`. The register interface clock and the pixel clock therefore share one enable bit. | read from source | `:571-575`, `:1721` |
| 5 | The LTDC reset is `RESET_MP25(LTDC_R, RCC_LTDCCFGR, 0, 0)`. | read from source | `:1913` |
| 6 | `dsiphy_src` is `{ FLEXGEN_28, HSE }`. `clk_phy_dsi` is a composite with gate `GATE_DSI`, mux `MUX_DSIPHY` and **no divider** (`NO_STM32_DIV`). The mux is bit 15 of `RCC_DSICFGR` (width 1). Exported as `CK_KER_DSIPHY`, `SEC_RIFSC(81)`. | read from source | `:160-163`, `:603-610`, `:210`, `:1823` |
| 7 | `dsiblane_src` is `{ DSI_TXBYTE, &ck_ker_ltdc.hw }`. `clk_lanebyte` is a composite with gate `GATE_DSI`, mux `MUX_DSIBLANE`, no divider. The mux is bit 12 of `RCC_DSICFGR` (width 1). Exported as `CK_KER_DSIBLANE`. The forward declaration `static struct clk_stm32_gate ck_ker_ltdc;` exists only so that this array can point at it. | read from source | `:153-158`, `:589-595`, `:209`, `:1822` |
| 8 | `DSI_TXBYTE` is an **input** parent (enum entry at line 124), not a clock registered here. Its provider is outside this file. That the DSI PHY supplies it is the meaning of the name and the other documents; it is not stated in this file. | read from source (index only); provider **inferred** | `:124` |
| 9 | `lvdsphy_src` is `{ FLEXGEN_32, HSE }`. `ck_ker_lvdsphy` is a composite with gate `GATE_LVDS`, mux `MUX_LVDSPHY`, no divider. The mux is bit 15 of `RCC_LVDSCFGR`. Exported as `CK_KER_LVDSPHY`, `SEC_RIFSC(84)`. The LVDS gate is `GATE_CFG(GATE_LVDS, RCC_LVDSCFGR, 1, 0)`. | read from source | `:165-168`, `:612-619`, `:212`, `:405`, `:1824` |
| 10 | The DSI gate is `GATE_CFG(GATE_DSI, RCC_DSICFGR, 1, 0)`. The DSI and LVDS bus clocks use `ICN_APB4` and `SEC_RIFSC(81)` and `SEC_RIFSC(84)`. Resets: `DSI_R` and `LVDS_R` in their CFGR registers. | read from source | `:359`, `:584-601`, `:1720`, `:1724`, `:1914-1915` |
| 11 | The file has **no** `clk_set_rate` / `determine_rate` code of its own for the display clocks. Rate selection happens in the flexgen code that is not in this file. Pattern checked: `grep -n -E "set_rate\|determine_rate"` gives no match. | read from source (negative grep) | whole file |
| 12 | `CLK_SET_RATE_PARENT` is also set on other kernel clocks (for example lines 1058-1183), so the LTDC is not special in being able to pass a rate up. | read from source | `:580`, `:1058`, `:1064`, `:1070`, `:1076`, `:1171`, `:1177`, `:1183` |
| 13 | The driver is a platform driver for `st,stm32mp25-rcc` and calls `stm32_rcc_init()`. Security checks use `stm32mp25_check_security` and the firewall API (RIFSC ids 80, 81, 84 above): a domain that does not own those RIF ids cannot use the clocks. | read from source | `:1566`, `:1605`, `:1962`, `:1985` |

## `stm32mp255.dtsi` at `v6.18` (the one dtsi that was fetched)

File: <https://raw.githubusercontent.com/torvalds/linux/v6.18/arch/arm64/boot/dts/st/stm32mp255.dtsi> (42 lines).
`stm32mp251.dtsi` and `stm32mp253.dtsi` were **not** fetched.

| # | Claim | Tag | Where (`stm32mp255.dtsi`, `v6.18`) |
|---|---|---|---|
| 14 | `&ltdc` has `compatible = "st,stm32mp255-ltdc"` and `clocks = <&clk_flexgen_27_fixed>, <&rcc CK_BUS_LTDC>, <&syscfg>, <&lvds>` with `clock-names = "lcd", "bus", "ref", "lvds"`. So in **mainline v6.18** the LTDC `lcd` clock is the node `clk_flexgen_27_fixed`, **not** `<&rcc CK_KER_LTDC>`. | read from source | `:8-12` |
| 15 | The `lvds@48060000` node has `#clock-cells = <0>`, `clocks = <&rcc CK_BUS_LVDS>, <&rcc CK_KER_LVDSPHY>`, `clock-names = "pclk", "ref"` and `status = "disabled"`. It is the provider of the `lvds` clock the LTDC lists. The PHY reference is `ck_ker_lvdsphy` (row 9). | read from source | `:15-26` |
| 16 | Where `clk_flexgen_27_fixed` is defined (a fixed-clock node in a file this task did not fetch) and what rate it declares was **not read**. Its name says it stands for flexgen 27 as a fixed clock, which is **inferred**. If it is a fixed clock, the kernel does not set the LTDC rate through the RCC in this DT, and `CK_SET_RATE_PARENT` on `ck_ker_ltdc` (row 2) would not be on the LTDC's path. This is **inferred** and needs the file to settle. | read from source (the name); meaning inferred | `:10` |
| 17 | The `dsi` node is not in `stm32mp255.dtsi` (the file only adds `lvds`, `vdec`, `venc`), so its `px_clk` and `ref` clocks are not visible here. The earlier document's claim that `px_clk` = `CK_KER_LTDC` comes from another tree and is not confirmed for mainline. | read from source (absence in this file) | whole file |

Conflict to note: the other document
([`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md), claim 9) records `lcd` = `CK_KER_LTDC` in
`stm32mp255.dtsi` of ST's tree. Mainline `v6.18` says `clk_flexgen_27_fixed` (row 14). One of the two trees differs.
Which one the board's kernel follows was not checked.

## How the pieces fit (what the rows say together)

- **LTDC pixel clock** (read from source for the gate; the rate source is flexgen 27): `ck_ker_ltdc` = flexgen 27
  behind a gate. The LTDC driver's `lcd` clock is `CK_KER_LTDC`
  ([`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md), claim 9).
- **LVDS**: per the same document (claims 9, 10, 13) the LTDC driver can reparent its `ref` clock to the LVDS driver's
  `clk_pix_lvds`. The parent of that clock is `ck_ker_lvdsphy` (row 9 here, flexgen 32 or HSE). So for LVDS the pixel
  rate is **not** taken from flexgen 27 at all. That chain is read from the two sources named, partly in another
  document.
- **DSI**: the DSI host's `px_clk` is `CK_KER_LTDC` (the same document, claim 14), the PHY reference is `CK_KER_DSIPHY`
  (flexgen 28 or HSE, row 6), and the lane-byte clock can be `ck_ker_ltdc` or `DSI_TXBYTE` (row 7). So for DSI the
  pixel rate comes from flexgen 27 and the PHY clock from flexgen 28.

## WP5-07: could two outputs have independent pixel clocks? (inferred)

1. The clock side alone would allow different rates for the two PHYs (flexgen 28 and 32 are separate channels, rows
   6 and 9). **inferred** from the table.
2. The pixel clock that times the pixels leaving the LTDC is one clock: `pixel_clk` with a single parent at a time
   (the two-output document, claim 10), and the LTDC has one CRTC (claim 1 there). So for the LTDC there is **one**
   pixel clock, and its parent is flexgen 27 (DSI route) or the LVDS pixel clock (LVDS route). **inferred** from the
   rows here plus that document.
3. A second, independent pixel clock would need a second LTDC or a second timing generator. Neither is in the driver.
   **inferred**.
4. Hence the clock tree does not change the verdict of the two-output document: at most one route runs at a time. The
   clocks of the *idle* route can still be configured (own flexgen channels), which does not help the CRTC.
   **inferred**.

## Not read (open points)

| # | Open point | Why it matters |
|---|---|---|
| a | The flexgen mux/divider driver and the PLL4..PLL8 inputs behind `FLEXGEN_27/28/32` | which PLL feeds flexgen 27 and its allowed rate range |
| b | `stm32mp251.dtsi` and `stm32mp253.dtsi` at `v6.18` (`stm32mp255.dtsi` was read, see above): the RCC `clocks` list, the definition of `clk_flexgen_27_fixed`, `assigned-clocks`, `assigned-clock-parents`, and the `dsi` clock properties | the real flexgen-to-PLL wiring and the fixed-clock rate are only there. The permission layer allowed single named downloads only |
| c | `include/dt-bindings/clock/st,stm32mp25-rcc.h` | to tie the `CK_KER_*` ids to the DT names |
| d | The driver in the board's 6.6.129 kernel and ST's tree | the board may differ from mainline `v6.18` |
| e | The reference manual (RCC chapter) | maximum frequencies and flexgen constraints |

Pixel-clock limits, bandwidth and layer-count limits belong to `stm32mp257-ltdc-bandwidth-source.md` (item
`ltdc-bandwidth-source`; it is not on the base commit yet, so it is not linked here). They are not repeated.

## Related

- [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md): one CRTC, `possible_clones = 0`, pixel clock
  parent switching, DT wiring (no line numbers there).
- [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md): the LTDC driver read.
