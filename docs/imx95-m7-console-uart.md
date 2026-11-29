# Which LPUART the M7 console can own on the Verdin iMX95 (Mallow)

Date: 2026-11-29. Method: source reading only. No board was accessed and
nothing here was run or seen on a board.

Tags: **read from source** (a pinned source below says so) and **inferred**
(my deduction; no source says it). Where nothing was found the cell says
"not read". Register and memory addresses are left out on purpose; look them
up in the pinned files.

Builds on [imx95-m7-console.md](imx95-m7-console.md),
[imx95-m7-verdin-bsp.md](imx95-m7-verdin-bsp.md) section 1,
[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) section 9 and
[imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) section 3. Where those
notes only said "SM config not read", this note adds the per-LPUART lines of
the Toradex file.

## 1. Answer

| Question | Answer | Tag |
|---|---|---|
| Which LPUART does Zephyr v4.5.0 give the mimx95 M7 as console? | `lpuart3` (`zephyr,console` and `zephyr,shell-uart`), 115200 baud, pads GPIO_IO14 (TX) and GPIO_IO15 (RX) | read from source (S1, S2) |
| Which LPUART can the M7 LM own under the Toradex SM config? | Only LPUART3. It is the one LPUART in LM1 (M7); every other LPUART is owned by LM0 (SM) or by the AP-NS agent | read from source (S4) |
| Does Linux claim LPUART3 on Verdin/Mallow? | No node for it in the Verdin or Mallow DT | read from source (S5) |
| So can the M7 console use LPUART3 without taking a UART Linux uses? | The instance, yes. Its pads GPIO_IO14/15 are muxed by Linux for LPUART8 RTS/CTS on Mallow, and the SM gives them to LM1 and AP-NS as shared `ACCESS`, not exclusive. Whether Mallow routes them to a header is not read | inferred; Mallow routing not read |
| Does any other LPUART avoid Linux? | LPUART4 and LPUART5 have no Linux DT node, but the SM gives both to AP-NS and none to the M7. LPUART3 is the only one with an M7 grant | read from source (S4, S5) |

## 2. Table: LPUART instances

"Linux claim" is the Toradex kernel DT for Verdin on Mallow (S5, S6). "SM
owner" is `configs/verdin-imx95.cfg` (S4); the AP-NS agent is Linux. "M7
usable" means: the M7 LM can clock and mux it through the SM without taking
it from Linux.

| LPUART | Linux claim | SM owner (Toradex cfg) | Pads | M7 usable | Source pin |
|---|---|---|---|---|---|
| LPUART1 | `lpuart1` enabled on Mallow; `serial2`; Linux console (Verdin UART_3) | AP-NS `OWNER` (line 783); AP-S has `PERLPI_LPUART1` | UART1_RXD / UART1_TXD, AP-NS `OWNER` (lines 1000, 1001) | no: no M7 line | S4, S5, S6 |
| LPUART2 | `lpuart2` enabled on Mallow; `serial3` (Verdin UART_4) | LM0 (SM) `OWNER` (line 240); AP-NS `ACCESS` (784). No LM1 line | UART2_RXD / UART2_TXD, LM0 and AP-NS `ACCESS` (lines 313, 314, 1002, 1003) | no: Linux holds it and the M7 LM has no grant. Toradex marks UART_4 as the real-time-OS debug UART, so a changed SM config would be needed (inferred) | S4, S5, S6, S7 |
| LPUART3 | none (absent from `imx95-verdin.dtsi` and `imx95-verdin-mallow.dtsi`) | LM1 (M7) `OWNER, test` (line 396); AP-NS `ACCESS` (785); AP-S `PERLPI_LPUART3` | GPIO_IO14 (TX) / GPIO_IO15 (RX) with the EVK pinmux; LM1 and AP-NS `ACCESS` (lines 411, 412, 941, 942). On Verdin these are UART_2 CTS/RTS (SODIMM 143 / 141), and Linux muxes them for `lpuart8` | unknown: instance free of Linux and granted to the M7; the pad conflict and the Mallow routing decide | S1, S2, S4, S5, S6 |
| LPUART4 | none | AP-NS `OWNER` (line 786) | not read | no: no M7 line | S4, S5 |
| LPUART5 | none (the Zephyr EVK board enables its own `lpuart5`, a different matter) | AP-NS `OWNER` (line 787) | not read | no: no M7 line | S1, S4, S5 |
| LPUART6 | `lpuart6` on the Wi-Fi SKUs, `serial4`, Bluetooth; none on non-Wi-Fi SKUs | AP-NS `OWNER` (line 788) | not read | no: no M7 line | S4, S5 |
| LPUART7 | `lpuart7` enabled on Mallow; `serial0` (Verdin UART_1) | AP-NS `OWNER` (line 789) | GPIO_IO08..11, AP-NS `OWNER` (lines 935-938) | no: no M7 line | S4, S5, S6 |
| LPUART8 | `lpuart8` enabled on Mallow; `serial1` (Verdin UART_2) | AP-NS `OWNER, test` (line 790) | GPIO_IO12 / GPIO_IO13 `OWNER` (lines 939, 940); GPIO_IO14 / IO15 as RTS/CTS `ACCESS` | no: no M7 line | S4, S5, S6 |

Tags for the whole table: SM owners, pads and line numbers: read from source
(S4, blob verified against the pin, see section 5). Linux claims: read from source (S5, S6,
branch head; the match with the running kernel is inferred, as in
[imx95-m7-console.md](imx95-m7-console.md) section 2.1). The "M7 usable"
column: inferred from those reads. "not read" in the pads column means the
pad names were not looked up for that instance.

## 3. Zephyr defaults and the out-of-tree board

| Finding | Tag |
|---|---|
| `imx95_evk_mimx9596_m7.dts` at v4.5.0 sets `zephyr,console` and `zephyr,shell-uart` to `&lpuart3`, enables `&lpuart3` at 115200 with `lpuart3_default`, and also enables `&lpuart5` | read from source (S1) |
| `lpuart3_default` is GPIO_IO15 as LPUART3 RX and GPIO_IO14 as LPUART3 TX, pull-up | read from source (S2) |
| The SoC dtsi defines `lpuart1` to `lpuart8` for the M7, all `disabled` by default; the clock is an SCMI clock | read from source (S3) |
| `tests/board/boards/toradex/verdin_imx95/verdin_imx95_mimx9596_m7.dts` keeps `lpuart3` as console and shell UART, `pinctrl-0 = <&lpuart3_default>`, and drops `lpuart5`. Its pinctrl file copies only `lpuart3_default` from the EVK | read from source (this repository at the commit of this note) |
| So the board definition already chooses the only instance the Toradex cfg gives to LM1. Nothing in this note requires a change to it | inferred |

## 4. Where the pads appear on Mallow

| Finding | Tag |
|---|---|
| Verdin UART_3 (LPUART1) and UART_4 (LPUART2) are the module's debug UARTs; Toradex's page for Mallow says Mallow has two debug UARTs (UART3, UART4) on a debug header (X11) that is not fitted by default, with 1.8 V levels | read from source (S7, S8, S9) |
| Verdin UART_1 (LPUART7) and UART_2 (LPUART8, whose CTS/RTS pads are LPUART3's EVK pads) are described by the datasheet as module pins. Where Mallow routes them was not found | read from source (S18 of [imx95-m7-console.md](imx95-m7-console.md)); Mallow routing not read |
| The EVK console pads (GPIO_IO14/15) therefore reach a Mallow header only if Mallow routes UART_2 flow control. No source read says it does | inferred |
| The only M7-capable UART whose carrier header is known is none: LPUART2 reaches X11 but the M7 LM has no grant for it; LPUART3's pads have no known header | inferred |

The Mallow datasheet and schematic were not read; this column of the picture
stays open.

## 5. Sources and pins

| ID | Source | Pin |
|---|---|---|
| S1 | Zephyr, `boards/nxp/imx95_evk/imx95_evk_mimx9596_m7.dts`, https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/boards/nxp/imx95_evk/imx95_evk_mimx9596_m7.dts | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` |
| S2 | Zephyr, `boards/nxp/imx95_evk/imx95_evk-pinctrl.dtsi`, https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/boards/nxp/imx95_evk/imx95_evk-pinctrl.dtsi | same |
| S3 | Zephyr, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`, https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/dts/arm/nxp/imx/nxp_imx95_m7.dtsi | same |
| S4 | Toradex SM fork, `configs/verdin-imx95.cfg`, https://git.toradex.com/imx-sm-toradex.git | commit `9e5555333eb27c75dc670945443a13dfc2760f16` (`SRCREV` of the Toradex recipe, per [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) section 9.1). The lines here were taken from a working copy of the file (git blob `0f8e61776432a599e77f2dd3f51683fc405a90e9`); `git rev-parse <commit>:configs/verdin-imx95.cfg` in the `imx-sm-toradex` clone gives the same blob hash, so the working copy is the file at the pinned commit (read from source, 2026-11-29) |
| S5 | Toradex kernel DT, `imx95-verdin.dtsi` and `imx95-verdin-mallow.dtsi`, https://git.toradex.com/linux-toradex.git, branch `toradex_6.6-2.2.x-imx` | commit `8ad2b7ff6b5666b25b1b43819c83b9ae3930b8df` (read 2026-11-28, [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) section 3). The BSP 7.8.0 `SRCREV_machine` is `64f85d65c112c45ceb6c7e0566885afc62b1a551`; [imx95-source-pins.md](imx95-source-pins.md) records that these DT files do not differ between the two |
| S6 | Same files, the Mallow include that sets `status = "okay"` on lpuart1, lpuart2, lpuart7, lpuart8 | same as S5 |
| S7 | Toradex, Verdin UART table and the alternative-core page, as quoted in [imx95-m7-console.md](imx95-m7-console.md) (its S7, S10) | pins as given there |
| S8 | Toradex, serial-console page, Mallow tab (X11 not fitted by default), as quoted in [imx95-m7-console.md](imx95-m7-console.md) (its S8) | pins as given there |
| S9 | Toradex, Mallow product page (1.8 V debug UART levels), as quoted in [imx95-m7-console.md](imx95-m7-console.md) (its S9) | pins as given there |

## 6. Caveats

- One observed fact bears on the carrier: the board's own model string names
  the Verdin Development Board, not Mallow
  ([imx95-m7-lvds-route.md](imx95-m7-lvds-route.md), observed 2026-11-27). The
  Mallow pad routing above is therefore about the plan's target carrier, not
  the board seen.
- The SM image on the board reported firmware version 0x23e (observed
  2026-11-27, per [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md)). That it
  matches the pinned cfg is inferred.
- `ACCESS` on the pads is shared access, not ownership. Whether the SM lets
  both LM1 and AP-NS mux the same pad at once, and who wins, was not read.
  Treat LPUART3's pads as contested until that is read.
