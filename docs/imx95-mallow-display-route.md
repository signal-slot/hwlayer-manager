# Mallow carrier display route: the Toradex 10.1" LVDS panel on a Verdin iMX95 (source study)

Desk research, 2026-11-29. No board was accessed. Item `mallow-display` of the i.MX95 M2 plan. This note is **not** a hardware result and claims nothing for M1 or M3.

Tags: **read from source** = read in the named page or file at the pin given in section 1; **inferred** = concluded here, not stated by a source; **observed** = read on the board, always given with its date (only quoted from another note, e.g. 2026-11-27; nothing was observed for this one); **secondhand** = taken from another note of this repository, not re-read; **NOT READ** = not obtained. No fact of another SoC or carrier is used to fill a gap: where a Mallow fact is missing it says so.

## 1. Sources and pins

Public pages were read on 2026-11-29 through an HTTP fetch helper; the date is the read date. "Last updated" is the date the page prints.

| Id | Source | Pin | Read |
|---|---|---|---|
| M1 | Toradex, Mallow Carrier Board page, `https://developer.toradex.com/hardware/verdin-som-family/carrier-boards/mallow-carrier-board/` | page "last updated" 2026-11-26; board revisions V1.0A, V1.1A (Q3 2023), V1.1B (Q3 2024), V1.1C (Q4 2024) | read from source, 2026-11-29 |
| M2 | Toradex, Capacitive Touch Display 10.1" LVDS, `https://developer.toradex.com/hardware/accessories/displays/capacitive-touch-display-101inch-lvds/` | page "last updated" 2026-11-26; display revisions V1.0 (PID8 12121000, Q3 2018, Logic Technologies) and V2.0A (PID8 12122000, Q3 2026, Opto Logic) | read from source, 2026-11-29 |
| M3 | Toradex, First Steps with Capacitive Touch Display 10.1" LVDS, `https://developer.toradex.com/hardware/hardware-resources/peripherals/displays/first-steps-with-capacitive-touch-display-101-inch-lvds/` | page "last updated" 2026-11-10 | read from source, 2026-11-29 |
| M4 | Toradex, Verdin DSI to LVDS Adapter stub, `https://developer.toradex.com/hardware/verdin-som-family/add-ons/verdin-dsi-to-lvds-adapter/` | page "last updated" 2024-12-12 (a stub that points to a renamed page, which was not fetched) | read from source, 2026-11-29 |
| L1 | Mainline Linux `arch/arm64/boot/dts/freescale/imx95-verdin-mallow.dtsi`, `https://github.com/torvalds/linux/blob/822ba3a89c7896b26e4beb70e2ebffb881924dfe/arch/arm64/boot/dts/freescale/imx95-verdin-mallow.dtsi` | commit `822ba3a89c7896b26e4beb70e2ebffb881924dfe`, 223 lines | read from source, 2026-11-29 (line numbers not recorded: the fetch helper dropped blank lines) |
| T1 | Toradex device-tree-overlays, `https://git.toradex.com/device-tree-overlays.git` | branch `toradex_6.6-2.2.x-imx`, commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69` | **NOT READ** here: the host answered the fetch helper with an anti-bot page on 2026-11-29. File names and contents below are **secondhand** from [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md), which read this commit on 2026-11-28 |
| T2 | Toradex kernel, `https://git.toradex.com/linux-toradex.git` | branch `toradex_6.6-2.2.x-imx`, commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` (BSP 7.8.0, 6.6.157) | **NOT READ** here (same refusal). Facts about the Toradex Mallow and Verdin DT files are **secondhand** from [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) and [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) |
| D1 | Mallow V1.1 datasheet `https://docs.toradex.com/116791-mallow_carrier_board_datasheet.pdf`, block diagram `https://docs.toradex.com/113769-mallow-v1.1-block-diagram.pdf`, schematics `https://docs.toradex.com/113762-mallow-v1.1-pdf-schematics.zip`, errata `https://docs.toradex.com/115277-mallow_carrier_board_errata.pdf` | named by M1; revisions not recorded | **NOT READ** |

The Mallow product page `https://www.toradex.com/products/carrier-board/mallow-carrier-board` answered HTTP 403 (2026-11-29); not read.

Mainline L1 is a different tree from the Toradex BSP kernel T2. That L1 and the Toradex Mallow dtsi agree is **inferred** only; [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) (**secondhand**) records that the Toradex Mallow files enable no display node, which matches L1's lack of one.

## 2. Which carrier the board is

The board's `/proc/device-tree/model` reads `Toradex Verdin iMX95 WB on Verdin Development Board` (**observed** 2026-11-27, via [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) section 2, **secondhand**). The Toradex Mallow DTS names "... on Mallow Board" (**secondhand**, T2). So the running DT is a Development Board DT, not a Mallow one, and the plan's "Mallow" is not confirmed by the board. Everything below about Mallow hardware is therefore a statement about the Mallow carrier, not about what this board runs. Whether the overlay-applied panel node is the Mallow route or the Development Board route is **not settled** by any source read.

## 3. How the panel connects

| Question | Finding | Tag |
|---|---|---|
| Is a bridge or adapter between a Verdin iMX95 and the 10.1" LVDS display on Mallow? | The display page lists "Verdin iMX95" and "Mallow Carrier Board" both as compatible with V2.0A. The footnote "Toradex DSI to LVDS is required" is attached to the Aquila Development Board, the Verdin Development Board and Dahlia, and not to Mallow. The first-steps page gives the adapter requirement for the same three boards and none for Mallow; it describes cabling "from the display's touch interface to the touch connector on the Mallow carrier board" and the 30-pin LVDS and 10-pin FFC cables. The display page also carries a generic sentence that an adapter "is required to work with all the boards targeting Verdin", which contradicts the footnotes and is written for the i.MX8M Mini/Plus family | read from source (M2, M3) |
| So no bridge on the Mallow path | Mallow has its own LVDS connector and touch connector, so the panel is on native LDB LVDS with no DSI bridge. The sources do not say this in one sentence | inferred (M2, M3) |
| Which Verdin edge signals carry the LVDS pairs | Not stated on any page read. The module's LVDS pairs come from the SoC LDB (single channel, see section 4); the SODIMM pin numbers were not found. Datasheet D1 and the schematic were not read | NOT READ |
| Mallow LVDS and touch connector designators (X-numbers) | Not named in text on M1-M3. The first-steps page shows the connectors only in two images (`https://docs.toradex.com/115055-mallowup.png`, `https://docs.toradex.com/115056-mallowdown.png`), which were not read | NOT READ |
| Backlight power | Close jumper JP1 "to power the LVDS display backlight through the LVDS connector (from Mallow's power supply)" | read from source (M3) |
| Is the carrier's DSI connector involved | No. Mallow has separate DSI accessories (10.1" DSI, 7" DSI); the LVDS display does not use them. The overlay set also has DSI-to-LVDS variants, which use a SN65DSI84 adapter and are not the Mallow LVDS path | read from source (M1 accessories list; overlay names secondhand from T1) and inferred |

DSI as an alternative M7 route is out of scope here.

## 4. The overlay

Overlay repository T1, branch `toradex_6.6-2.2.x-imx`, commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69` (**secondhand**, read 2026-11-28 by [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md)):

| Overlay file | Route | Applies to Mallow? |
|---|---|---|
| `verdin-imx95_panel-cap-touch-10inch-lvds_overlay.dts` | native LDB, standard LVDS connector, original display (V1.0 labelled) | probably (inferred): the only native, non-mezzanine overlay for the original display |
| `verdin-imx95_panel-cap-touch-10inch-lvds-v2_overlay.dts` | native LDB, standard LVDS connector, V2 display | probably for a V2.0A display (inferred). M2 says V2.0A "Requires V2.0A overlay" and "starts on BSP release 7.8.0" (read from source) |
| `verdin-imx95_mezzanine_panel-cap-touch-10inch-lvds[-v2]_overlay.dts` | native LDB, mezzanine connector, other GPIOs | not tied to Mallow by any source read |
| `verdin-imx95_dsi-to-lvds[-v2]_panel-cap-touch-10inch-lvds_overlay.dts` | DSI plus SN65DSI84 adapter | no: the adapter is for Development Board and Dahlia per M2 and M3 |

No overlay file mentions Mallow (secondhand). Which of "standard" or "mezzanine" is Mallow's connector is not stated anywhere read; the assignment of the standard overlay to Mallow is **inferred** from the adapter footnotes and from Mallow having its own LVDS connector. The name of the overlay to put in `overlays.txt` was not found on M3, which only links to Toradex's overlay article. Which revision the board's panel is: the board's live panel node matches the original overlay, not V2 (**observed** 2026-11-27, via [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) section 3b, **secondhand**).

What the standard overlays enable (**secondhand**, T1): `&dpu`, `&display_pixel_link`, `&displaymix_irqsteer`, `&pixel_interleaver` channel 0, `&ldb` channel 0 and `&ldb0_phy`; LDBPLL_VCO and LDBPLL rates 2 986 200 000 and 497 700 000 Hz (original) or 2 709 000 000 and 451 500 000 Hz (V2); `data-mapping = "vesa-24"`. Timings are in [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) section 3 and are not repeated. (read from source)

## 5. Backlight and enable signals

From the overlays (**secondhand**, T1; Verdin signal names, not board addresses):

| Item | Standard overlays |
|---|---|
| Backlight driver | `pwm-backlight` on `&tpm5` channel 0, period 6 666 667 ns; inverted in the original, normal in V2 (read from source) |
| PWM name | Verdin PWM_2 (SODIMM 16) |
| Enable | `&gpio5` pin 4, active high, named I2S_2_D_OUT in the overlay |

On Mallow, mainline L1 enables `&tpm4` (Verdin PWM_1), `&tpm5` (Verdin PWM_2) and `&tpm6` (Verdin PWM_3_DSI) with `status = "okay"` and no backlight node (**read from source**, L1). So Mallow's own dtsi already enables the PWM the overlay uses (PWM_2 = `tpm5`) and defines no panel, backlight or panel-regulator node (**read from source**, L1; the file has no `panel`, `backlight`, LVDS, DSI or bridge text). That the Toradex Mallow dtsi equals L1 on these points is **inferred**. Backlight power through JP1 (section 3) is a carrier jumper, not an SoC signal; no M7 driver would drive it.

Panel power: no panel supply signal appears in the overlays or in L1. Whether Mallow switches panel power from a SoM GPIO was **NOT READ** (schematic D1). See [imx95-m7-panel-control.md](imx95-m7-panel-control.md) for pad and SM ownership, which this note does not change.

## 6. What an M7 driver would have to drive on the carrier

| Device | Finding | Tag |
|---|---|---|
| LVDS panel and PHY | on the SoC (LDB, `ldb0_phy`), no carrier part | inferred (section 3) |
| Backlight | PWM_2 (`tpm5`) plus a GPIO enable on `gpio5` pin 4; both are SoC pads. In upstream Zephyr TPM PWM exists for the M7 (see [imx95-m7-lvds-route.md](imx95-m7-lvds-route.md), **secondhand**) | read from source (T1, secondhand) and inferred |
| Touch | Atmel maXTouch at 0x4a (original) or Ilitek ILI251x at 0x41 (V2) on `&lpi2c3` (**secondhand**, T1). L1 labels `&lpi2c3` as "Verdin I2C_2_DSI" and enables it (**read from source**). Touch is not needed for scanout or latch; display M7 work would not drive it. M3 says touch "works out-of-the-box in our BSP", no bus named for Mallow | read from source and inferred |
| I2C bridge | none: there is no DSI bridge on this path | inferred |
| GPIO expander | L1 names `som_gpio_expander` once (a chip-select entry of `&lpspi6`, expander pin 13) and defines no expander on Mallow; the expander belongs to the SoM dtsi, which was not read here. Not a panel signal in anything read | read from source (L1); SoM dtsi **NOT READ** |
| I2C level shifter | M1: Mallow V1.1C changed IC15 from NXP PCA9617ADPJ to TI TCA9509DGKR (errata HAR-11226). The page does not say which bus IC15 serves, so whether it sits on the touch bus is unknown | read from source (M1); bus NOT READ |
| Carrier EEPROM and temperature sensor | on `&lpi2c4` (Verdin I2C_1): TMP1075 at 0x4f, 24c02 EEPROM at 0x57 | read from source (L1); unrelated to display |

Nothing in the sources puts a bridge, a display-specific expander or an I2C-controlled panel part on the Mallow LVDS path. That is a statement about what was read, not proof that none exists; the datasheet and schematic were not read.

## 7. Not done and what remains

- The Mallow datasheet, schematic, errata and the two connector images (D1, M3 images) were not read. They would give the LVDS and touch connector designators, the SODIMM pins of the LVDS pairs, the touch interrupt and reset signals, panel power switching and the bus of IC15.
- The Toradex overlay repository and kernel (T1, T2) were not readable on 2026-11-29; section 4 and 5 rows from T1 are secondhand. A re-read at the pinned commits, with file and line numbers, would turn them into **read from source**.
- The Toradex Mallow DT files and the SoM `imx95-verdin.dtsi` were not read, so the mainline-versus-Toradex equality is inferred.
- Whether this board's physical carrier is a Mallow is open (section 2).
- Nothing here is parity from another SoC: the Verdin i.MX8M and Dahlia/Development Board statements on the Toradex pages are cited only as the boards for which an adapter is required.
