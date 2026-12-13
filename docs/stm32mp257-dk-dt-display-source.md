# STM32MP257F-DK device tree: LTDC, DSI, ADV7535 and LVDS, read from source

Portability evidence for plan #471 (item `dk-dt-display-source`). It does not count toward M1, M2 or M3. No board was
accessed for this file. Every claim tagged "read from source" was read on 2026-11-30 with `git show <commit>:<path>` or
`git grep -n` against a blobless fetch of the commit. The fetched objects live outside the repository.

## Trees read

| Tree | Ref | Commit | Fetch command |
|---|---|---|---|
| ST `v6.18-stm32mp` | pinned by [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md) | `3056405e0479330b0889c2a971452bfd10014b70` | `git fetch --depth 1 --filter=blob:none https://github.com/STMicroelectronics/linux 3056405e0479330b0889c2a971452bfd10014b70` |
| ST `v6.6-stm32mp` | same document | `548f960c059bc4b9165cb69895fd67551f6061ca` | same command with that SHA |
| mainline `torvalds/linux` tag `v6.18` | tag | `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` (`git rev-parse v6.18^{commit}`) | `git fetch --depth 1 --filter=blob:none https://github.com/torvalds/linux tag v6.18` |

Files read at each ST commit: `stm32mp257f-dk.dts`, `stm32mp251.dtsi`, `stm32mp255.dtsi`, `stm32mp257f-dk-resmem.dtsi`
(all under `arch/arm64/boot/dts/st/`). `stm32mp257.dtsi` was searched for display nodes and has none. Paths below are
relative to `arch/arm64/boot/dts/st/`. "ST 6.18" is commit `3056405e`, "ST 6.6" is `548f960c`, "mainline" is `v6.18`
(`7d0a66e4`).

## Mainline v6.18 has the DK file, but without the display graph

`stm32mp257f-dk.dts` exists at mainline `v6.18` (`arch/arm64/boot/dts/st/Makefile:5` lists `stm32mp257f-dk.dtb`) and is
136 lines long. A case-insensitive search of it for `ltdc`, `dsi`, `lvds`, `adv75`, `hdmi`, `panel` and `display` finds
nothing. It includes only `stm32mp257.dtsi`, `stm32mp25xf.dtsi`, `stm32mp25-pinctrl.dtsi` and
`stm32mp25xxak-pinctrl.dtsi` (`stm32mp257f-dk.dts:12-15`); there is no `stm32mp257f-dk-resmem.dtsi` in the mainline
directory listing (`git ls-tree --name-only v6.18 arch/arm64/boot/dts/st/` lists no `*-resmem.dtsi`). So on mainline the
DK has no LTDC endpoint, no DSI host, no ADV7535, no LVDS and no panel. Read from source.

Mainline does carry the SoC-level nodes (read from source):

- `stm32mp251.dtsi:1571-1581`: `ltdc: display-controller@48010000`, compatible `st,stm32mp251-ltdc`, clocks
  `CK_KER_LTDC` ("lcd") and `CK_BUS_LTDC` ("bus"), `access-controllers = <&rifsc 80>`, `status = "disabled"`. There are
  no `l1l2`, `l3` or `rot` children and no `st,syscon`.
- `stm32mp255.dtsi:8-12`: `&ltdc` becomes `st,stm32mp255-ltdc` with clocks `<&clk_flexgen_27_fixed>`, `CK_BUS_LTDC`,
  `<&syscfg>`, `<&lvds>` (names `lcd`, `bus`, `ref`, `lvds`). `clk_flexgen_27_fixed` is a 54000000 Hz `fixed-clock` (read from source)
  (`stm32mp251.dtsi:56-60`).
- `stm32mp255.dtsi:15-25`: `lvds@48060000`, `st,stm32mp255-lvds`, `access-controllers = <&rifsc 84>`,
  `status = "disabled"`.
- No `dsi` node exists in `stm32mp251.dtsi`, `stm32mp255.dtsi`, `stm32mp257.dtsi` or the DK file at mainline
  (`git grep -n -i "dsi\|adv75"` over `stm32mp251.dtsi` finds only `clk_dsi_txbyte` at `:44` and its use at `:1843`, a
  clock input, not a DSI host node).
- The only mainline board that wires `&ltdc` is `stm32mp257f-ev1.dts:302-309` (one endpoint, to `lvds_in`) with `&lvds`
  at `:311-330`. Not the DK.

## Display graph on the ST DK

### LTDC node (SoC level)

| Item | ST 6.18 (`3056405e`) | ST 6.6 (`548f960c`) |
|---|---|---|
| Node | `stm32mp251.dtsi:2148` `ltdc: display-controller@48010000` | `stm32mp251.dtsi:2150` same name |
| `compatible` | `st,stm32mp251-ltdc` (`:2149`); overridden to `st,stm32mp255-ltdc` by `stm32mp255.dtsi:31` | `st,stm32mp25-ltdc` (`:2152`); no override |
| `clocks` | `stm32mp255.dtsi:32-33`: `CK_KER_LTDC` "lcd", `CK_BUS_LTDC` "bus", `<&syscfg>` "ref", `<&lvds>` "lvds" | `stm32mp255.dtsi:31-32`: `CK_BUS_LTDC` "bus", `CK_KER_LTDC` "lcd", `<&syscfg 0>` "ref", `<&lvds 0>` "lvds" |
| `st,syscon` | none on the LTDC node (`stm32mp251.dtsi:2148-2173`) | `<&syscfg>` (`stm32mp251.dtsi:2154`) |
| Default status | `disabled` (`:2157`) | `disabled` (`:2161`) |

Read from source. Both ST trees put the `bootph`/`status` change in the DK file: `stm32mp257f-dk.dts:645-647` (ST 6.18,
`bootph-some-ram`, `status = "okay"`) and `stm32mp257f-dk.dts:536-537` (ST 6.6, `status = "okay"`).

### LTDC ports and endpoints (DK file)

| Item | ST 6.18 | ST 6.6 |
|---|---|---|
| `&ltdc` | `stm32mp257f-dk.dts:645` | `stm32mp257f-dk.dts:536` |
| `ltdc_ep0_out` (`endpoint@0`, `reg = <0>`) to `dsi_in` | `:653-656` | `:543-546` |
| `ltdc_ep1_out` (`endpoint@1`, `reg = <1>`) to `lvds_in` | `:658-661` | `:548-551` |

Read from source. One `port` with two endpoints. The mainline and ST binding both say "These 2 endpoints cannot be
activated simultaneously" (`Documentation/devicetree/bindings/display/st,stm32-ltdc.yaml:54` at mainline `v6.18`, `:109`
at ST 6.18). The binding text names the DPI/DSI pair; the DK file wires the second endpoint to LVDS instead.

### DSI host

| Item | ST 6.18 | ST 6.6 |
|---|---|---|
| SoC node | `stm32mp255.dtsi:124-136`: `dsi@48000000`, `st,stm32mp255-dsi`, clocks `CK_BUS_DSI` "pclk", `CK_KER_DSIPHY` "ref", `CK_KER_LTDC` "px_clk", `access-controllers = <&rifsc 81>`, `disabled` | `stm32mp255.dtsi:123-135`: same, `st,stm32mp25-dsi` |
| DK enable | `stm32mp257f-dk.dts:364-367`: supplies `scmi_vddcore`, `scmi_v1v8`, `status = "okay"` | `stm32mp257f-dk.dts:328-331`: same |
| Input `dsi_in` from LTDC | `:375-377` | `:339-341` |
| Output `dsi_out1` to `adv7535_in` | `:380-385` `:346-347` |

Read from source.

### ADV7535 bridge and HDMI connector

| Item | ST 6.18 | ST 6.6 |
|---|---|---|
| `adv7535: hdmi@3d` | `stm32mp257f-dk.dts:537`, `compatible = "adi,adv7535"` (`:538`), `reg` 0x3d/0x3f/0x3c/0x38 (`:539`), `status = "okay"` (`:541`), `adi,dsi-lanes = <4>` (`:542`) | `:428-432` same node, `status` at `:432` |
| Supplies | `:548-553` (`scmi_v1v8`, `scmi_v3v3`) | `:439-444` |
| `port@0` `adv7535_in` from `dsi_out1` | `:559-564` | `:452-453` |
| `port@1` `adv7535_out` to `hdmi_connector_in` | `:566-571` | `:459-460` |
| `port@2` `adv7535_tx_endpoint` to `i2s2_endpoint` (audio) | `:466` (endpoint), remote `i2s2` at `:504` |
| HDMI connector `hdmi: connector`, `hdmi-connector`, type `a`, `hdmi-pwr-supply = <&scmi_v5v_hdmi>` | `:140-151` | `compatible` `:130`, `label` `:131`, `hdmi-pwr-supply` `:133`, endpoint `:136-137` |

Read from source. DSI route: LTDC `endpoint@0`, DSI host, ADV7535, HDMI connector.

### LVDS and panel nodes, with status

| Node | ST 6.18 | ST 6.6 |
|---|---|---|
| `lvds@48060000` SoC node | `stm32mp255.dtsi:138-148`, `st,stm32mp255-lvds`/`st,stm32mp25-lvds`, `disabled` | `stm32mp255.dtsi:137-147`, `st,stm32mp25-lvds`, `#clock-cells = <1>`, extra clock `<&syscfg 0>` "pixclk", `disabled` |
| `&lvds` in DK | `:665-668`, `status = "okay"` | `:555-558`, `status = "okay"` |
| `lvds_in` from `ltdc_ep1_out` | `:674-678` | `:566-567` |
| `lvds_out0` to `lvds_panel_in` | `:681-685` | `:573-574` |
| `panel_lvds` (`edt,etml0700z9ndha`, `panel-lvds`) | `:172-200`, `status = "okay"` (`:177`), 1024x600, 54 MHz (`:183-193`), `enable-gpios` gpioi 4 | `:147-152`, `status = "okay"` (`:152`) (read from source) |
| `panel_lvds_backlight` (`pwm-backlight`, `pwm3` ch 1) | `:202-209`, `status = "okay"` (`:208`) | `:177-183`, `status = "okay"` (`:183`) |

Read from source. **Both ST DK trees set `&lvds`, `panel_lvds` and `panel_lvds_backlight` to `okay`.** Line numbers
confirmed first-hand in this read.

### Clocks and pixel-clock parents

Read from source:

- DT-level `assigned-clocks` / `assigned-clock-parents`: none in `stm32mp251.dtsi`, `stm32mp255.dtsi`, `stm32mp257.dtsi`,
  `stm32mp257f-dk.dts` or `stm32mp257f-dk-resmem.dtsi` at either ST commit (`git grep -n assigned-clock` returned no
  line for those files). The pixel-clock parent is therefore not chosen in the DT; the display-clock source documents
  attribute the choice to the driver (see `stm32mp257-two-output-source.md` claims 10-11).
- LTDC "lcd" is `CK_KER_LTDC` at both ST commits. On the MP255/MP257 variant "ref" is `<&syscfg>` and "lvds" is
  `<&lvds>` (table above), which are the two candidate parents (`syscfg`-side pixel clock and the LVDS PHY clock), plus
  "lcd" itself.
- The DSI `px_clk` is the same `CK_KER_LTDC` clock (`stm32mp255.dtsi:128-130` ST 6.18; `:127-129` ST 6.6).
- The RCC input list in ST 6.18 `stm32mp255.dtsi:117` adds `<&dsi>` as an RCC clock input (the DSI PHY clock); the
  RCC list is at `stm32mp255.dtsi:36-121`.
- The DK `chosen/framebuffer` node lists `CK_BUS_LTDC`, `CK_KER_LTDC`, `CK_BUS_LVDS`, `CK_KER_LVDSPHY`, `CK_KER_TIM3`
  and is `status = "disabled"` (`stm32mp257f-dk.dts:36-42`, ST 6.18; same `:38` clock line in ST 6.6).
- Mainline differs: the "lcd" clock of `st,stm32mp255-ltdc` is a fixed 54 MHz clock (`stm32mp255.dtsi:10`, (read from source)
  `stm32mp251.dtsi:56-60`).

### RIF and secure properties on the LTDC

Read from source:

- ST 6.18: `access-controllers = <&rifsc 80>` with name `"cmn"` (`stm32mp251.dtsi:2159-2160`); child `l1l2` with
  `<&rifsc 119>` (`:2161-2164`), `l3` with `<&rifsc 120>` (`:2165-2168`), `rot` with `<&rifsc 121>` (`:2169-2172`).
- ST 6.6: same ids at `stm32mp251.dtsi:2162-2176` (`cmn` 80, `l1l2` 119, `l3` 120, `rot` 121).
- DSI is `<&rifsc 81>` and LVDS `<&rifsc 84>` in both (`stm32mp255.dtsi:133,145` ST 6.18; `:132,144` ST 6.6).
- `&rifsc` gets `bootph-all` in the ST 6.18 DK (`stm32mp257f-dk.dts:814-816`); not searched in ST 6.6.
- Reserved memory next to the LTDC: `ltdc_sec_layer` at `0xfe800000` (8 MiB) and `ltdc_sec_rotation` at `0xff000000`
  (16 MiB), both `no-map`, plus `gpu_reserved` at `0xfa800000` (`stm32mp257f-dk-resmem.dtsi:169-182` ST 6.18; `:170-183`
  ST 6.6).
- Mainline has only the `cmn` id (`access-controllers = <&rifsc 80>`, `stm32mp251.dtsi:1579`) and no `l1l2`/`l3`/`rot`
  children and no `ltdc-sec-*` reserved memory.

## What it means for `docs/platform-capabilities.md` (STM32MP257 section)

1. **The board image matches the ST 6.6 tree, not the ST 6.18 tree, on compatibles.** The topology file records
   `st,stm32mp25-ltdc`, `st,stm32mp25-dsi`, `st,stm32mp25-lvds` and an `st,syscon` property on the LTDC node
   (observed 2026-11-28). Those are the ST 6.6 strings and property (`stm32mp251.dtsi:2152,2154`; `stm32mp255.dtsi:124,139`).
   ST 6.18 uses `st,stm32mp255-*` and has no `st,syscon` on the LTDC. This is a comparison of the board's recorded
   values with source. It does not prove the image was built from that exact commit: not observed.
2. **The graph the board shows is the graph in both ST DKs.** Endpoint 0 to DSI to ADV7535 to HDMI, and endpoint 1 to LVDS
   to panel, with the RIF ids 80, 119, 120, 121 and the two `ltdc-sec-*` reserved regions, all appear in the ST source
   above. Read from source.
3. **The disabled LVDS, panel and backlight on the board are not explained by this source.** Both ST trees set them
   `okay`. Open question, below.
4. **For portability:** mainline `v6.18` cannot reproduce this board's display graph. Anything built for the DK from
   mainline has no display nodes at all. The topology file's "DSI route" and "LVDS route" rows are ST-tree facts.

## What it means for WP5-07

[`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md) claim 20 says ST's DK file enables both endpoints.
Confirmed here with first-hand lines: `stm32mp257f-dk.dts:645-688` (ST 6.18) and `:536-575` (ST 6.6). Its claims 19 and 22
(the `dsi` and `lvds` nodes are `disabled` in the dtsi, `assigned-clock*` absent) also hold for both ST commits.

- The DT only offers the two routes. It names no pixel-clock parent. Which route is active is the driver's choice, as
  that document already says (one CRTC, `clk_set_parent` on `pixel_clk`). This file adds nothing on the driver.
- For WP5-07 on this DK, the LVDS route exists in the ST DT but, per the board file, is disabled on the image. A
  two-output test needs the LVDS nodes enabled in the image, and mainline cannot supply them.

## Open questions (not observed)

All items below need the board or the image's own device-tree source, and none were checked. Tag: not observed.

1. Why the board shows `lvds@48060000`, `panel-lvds` and `panel-lvds-backlight` as `disabled` when both ST DK trees
   set them `okay`: a device-tree overlay, a different DK file (for example a variant without LVDS), or bootloader
   patching. Not observed.
2. Which ST commit or branch the board's kernel and device tree were built from. Not observed.
3. Whether the image's `stm32mp257f-dk-resmem.dtsi` matches either ST commit, including the `ltdc-sec-*` addresses.
   Not observed.
4. Whether `bootph-some-ram` on `&ltdc` (ST 6.18 only) has any counterpart in the image. Not observed.

## Mainline v6.18 display-node status table (2026-11-30)

Item `dk-dt-mainline-short`, host only, no board access. `arch/arm64/boot/dts/st/stm32mp257f-dk.dts` at mainline tag
`v6.18` was fetched on 2026-11-30 from raw GitHub (`raw.githubusercontent.com/torvalds/linux/v6.18/...`): HTTP 200,
136 lines, outside the working tree, nothing fetched is committed. The DK file lines below were read in that fetch. The
`.dtsi` lines are the ones recorded in the section "Mainline v6.18 has the DK file, but without the display graph" above
(read from a `v6.18` blobless fetch); they were not re-fetched for this table. All rows: read from source, tag `v6.18`.

| Node | In `stm32mp257f-dk.dts` | Where mainline has it | Status at `v6.18` |
|---|---|---|---|
| `ltdc` (`display-controller@48010000`) | no `&ltdc` reference (file is lines 1-136, no `ltdc`) | `stm32mp251.dtsi:1571-1581` | `disabled`, never enabled for the DK |
| `dsi` | none | no DSI host node in any included `.dtsi` | absent |
| `adv7535` (`hdmi@3d`) | none; the file has no I2C bus node and no `hdmi` | none | absent |
| `lvds` (`lvds@48060000`) | none | `stm32mp255.dtsi:15-25` | `disabled`, never enabled for the DK |
| `panel-lvds` | none | none (mainline wires a panel only on `stm32mp257f-ev1.dts:311-330`) | absent |
| backlight (`panel-lvds-backlight`) | none | none | absent |

What the DK file does contain (lines 17-136): root node and `model` (`:17-19`), aliases (`:21-24`), `chosen` (`:26-28`),
`gpio-keys` (`:30-44`), `gpio-leds` (`:46-56`), `memory@80000000` (`:58-61`), `reserved-memory` with only `fw@80000000`
(`:63-73`), and `&arm_wdt`, `&ethernet1`, `&scmi_regu`, `&sdmmc1`, `&usart2` (`:76-136`). The includes are lines 9-15.

Differences from the ST tree, relevant to the open question of why the board shows LVDS, panel and backlight disabled:

1. Mainline's DK file never sets `status = "okay"` on any display node, because it references none. So a mainline-style
   DK device tree leaves `lvds` and `ltdc` `disabled`, which is the state the board file records for LVDS. The two ST
   trees (above) set LVDS, panel and backlight `okay`.
2. This is a consistent-with observation, not an explanation. The board records an LTDC with `st,stm32mp25-ltdc` and
   `st,syscon`, DSI and an ADV7535 path, which mainline does not have at all. A pure mainline DK tree would not show
   them. The board's LVDS-off state therefore is not "the mainline tree"; it is a tree with the ST display graph and
   LVDS, panel and backlight turned off by something else (overlay, variant file, bootloader patching), as open
   question 1 already says. Not observed.
3. Nothing here is a claim about the board's own `.dtb`.
