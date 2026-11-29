# Verdin iMX95 LVDS panel control signals: backlight PWM, enables and pads, who owns them (source study)

Desk research, 2026-11-29 (SoW §5.1 / §9 M2, WP3). Scope: the signals besides the DPU/LDB route that an M7-driven Toradex 10.1" LVDS panel needs: the backlight PWM, the backlight-enable GPIO, panel power, and their pads. No board or device was accessed; nothing here is an observation or a hardware result. Every timing statement is **not measured**.

Tags: **read from source** = read in the file named, at the pin given, by this note or (where stated) by the earlier note it cites; **inferred** = concluded, not stated by a source. **NOT READ** marks what was not obtained. No finding here is tagged any other way.

Companion notes: [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) (overlays, timings), [imx95-m7-lvds-route.md](imx95-m7-lvds-route.md) (DPU to LDB route), [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) (SM config), [imx95-m7-scmi.md](imx95-m7-scmi.md) (Zephyr SCMI), [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) (ownership model).

## 1. Result in one paragraph

All three panel-control signals sit on peripherals and pads that NXP's reference System Manager configuration gives to the Linux application LM, not to the M7 LM (read from source, §4). The Verdin's own configuration, `configs/verdin-imx95.cfg` (Toradex fork at `9e5555333eb27c75dc670945443a13dfc2760f16`), gives `LPTPM5`, `GPIO5`, `PIN_GPIO_IO06`, `PIN_GPIO_IO32` and `PIN_XSPI1_DATA4` to the AP LM and none of them to the M7 LM (read from source, §4.1, updated 2026-11-29). The Toradex overlays and kernel DT were read at the pinned commits on 2026-11-29 (§2, §3). Upstream Zephyr v4.5.0 has the drivers the M7 would need (SCMI pinctrl, `nxp,imx-rgpio`, `nxp,kinetis-tpm`) and the `gpio2`, `gpio5` and `tpm5` nodes, all disabled by default (read from source, §5). The 10.1" overlays name no panel supply, regulator or panel enable; only the backlight has an enable GPIO (read from source, §3). The pads are confirmed by the Verdin pinctrl groups (read from source, §3). An M2 bring-up that drives the backlight from the M7 would need an SM configuration change that this repository's board rules do not allow on the shared board.

## 2. Sources and pins

| Ref | Source | Pin | Files / what was read | Status |
|---|---|---|---|---|
| T1 | Toradex overlays, `https://git.toradex.com/device-tree-overlays.git`, branch `toradex_6.6-2.2.x-imx` | commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69` | `overlays/verdin-imx95_panel-cap-touch-10inch-lvds_overlay.dts` (read whole), `overlays/verdin-imx95_panel-cap-touch-10inch-lvds-v2_overlay.dts` and `overlays/verdin-imx95_mezzanine_panel-cap-touch-10inch-lvds_overlay.dts` (searched for pinctrl, gpio, pwm, supply, regulator and enable properties) | read from source (2026-11-29). Fetched by `git fetch --depth 1` of that commit; the first attempts the same day (object fetch refused by the tool permission layer; cgit and Software Heritage behind an anti-bot page) failed and were retried successfully after permission was granted |
| T2 | Toradex kernel, `https://git.toradex.com/linux-toradex.git`, branch `toradex_6.6-2.2.x-imx` | commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` | `arch/arm64/boot/dts/freescale/imx95-verdin.dtsi`, `imx95-verdin-mallow.dtsi`, `imx95-verdin-dev.dtsi` | read from source (2026-11-29), fetched as for T1 |
| N1 | NXP imx-sm, `https://github.com/nxp-imx/imx-sm` | tag `lf-6.6.52-2.2.2`, commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec`; URLs below use the commit | `https://raw.githubusercontent.com/nxp-imx/imx-sm/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/configs/mx95evk.cfg`; `.../devices/MIMX95/configtool/aonmix.cfg`; `.../devices/MIMX95/configtool/wakeupmix.cfg`; `.../devices/MIMX95/sm/dev_sm_pin.h`; `.../devices/MIMX95/sm/dev_sm_pin.c`; `.../sm/rpc/scmi/rpc_scmi_pinctrl.c`; `.../sm/doc/config.md` | read from source (2026-11-29) |
| N2 | NXP Linux, `https://github.com/nxp-imx/linux-imx` | tag `lf-6.6.52-2.2.2` (commit `5a0a5e71d2bd` as recorded in [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md); full hash not re-resolved here) | `https://raw.githubusercontent.com/nxp-imx/linux-imx/lf-6.6.52-2.2.2/arch/arm64/boot/dts/freescale/imx95-pinfunc.h` | read from source (2026-11-29) |
| Z1 | Upstream Zephyr, `https://github.com/zephyrproject-rtos/zephyr` | tag `v4.5.0` (tag object `d6e5dc6ae358a6bbe05d040e0428e4161f09d006`), commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`, the tag `scripts/prepare-zephyr.sh` fetches (`ZEPHYR_TAG=v4.5.0`) | files under `https://raw.githubusercontent.com/zephyrproject-rtos/zephyr/41d10b59730406bbab4ca9f1fbbe9e96aafb4966/`: `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`, `boards/nxp/imx95_evk/imx95_evk_mimx9596_m7.dts`, `boards/nxp/imx95_evk/imx95_evk-pinctrl.dtsi`, `drivers/pinctrl/pinctrl_imx_scmi.c`, `drivers/pinctrl/Kconfig.imx`, `drivers/gpio/gpio_mcux_rgpio.c`, `drivers/pwm/pwm_mcux_tpm.c` | read from source (2026-11-29) |
| T3 | Toradex SM fork, `https://git.toradex.com/imx-sm-toradex.git` | commit `9e5555333eb27c75dc670945443a13dfc2760f16` (`SRCREV` per [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §2 and §9) | `configs/verdin-imx95.cfg` (1025 lines; header l. 33, `MAKE` l. 35). Fetched by `git fetch --depth 1` of that commit and every line cited in §4.1 re-checked with `git show` on 2026-11-29 (an earlier pass the same day had read a cached copy) | read from source (2026-11-29) |

Not read: the Mallow schematic and datasheet pin tables, and the NXP/Toradex pad-to-SODIMM mapping. The SM ownership rows of §4.1 and §6 are read from T3. The §3 rows are read from T1 and T2. NXP's `mx95evk.cfg` (§4) is a different board's file and is no evidence of parity.

## 3. The signals in the Toradex device tree (read from source, T1 and T2, 2026-11-29)

From the overlays at T1 (file:line within `overlays/`; `native` = `verdin-imx95_panel-cap-touch-10inch-lvds_overlay.dts`, `v2` = the `-lvds-v2` file, `mezz` = the `verdin-imx95_mezzanine_panel-cap-touch-10inch-lvds_overlay.dts`; the earlier tabulation is in [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §5), all read from source:

| Signal | Linux node | Controller | Verdin name | Other facts |
|---|---|---|---|---|
| Backlight PWM | `pwm-backlight` | `&tpm5` channel 0 | PWM_2 (SODIMM 16 in the file comments) | period 6 666 667 ns; inverted in the original overlays (native:33, mezz:31), normal in V2 (v2:29); levels 0 45 63 88 119 158 203 255, default level 4 |
| Backlight enable, native connector | same `pwm-backlight` | `&gpio5` bit 4, active high (native:31, v2:27) | I2S_2_D_OUT | `pinctrl-0 = <&pinctrl_i2s_2_d_out_gpio>` (native:27, v2:23) |
| Backlight enable, mezzanine connector | same | `&gpio5` bit 12, active high (mezz:29) | GPIO_4 | the mezzanine overlay sets no pinctrl; `imx95-verdin-mallow.dtsi` sets `pinctrl_gpio4` on `&gpio5` (`imx95-verdin-mallow.dtsi:104`) |
| Panel power / panel enable | `panel-lvds` node | none: the `panel-lvds` node (native:36-68) has `backlight`, `data-mapping`, size, timing and port properties only; no `power-supply`, `enable-gpios`, `reset-gpios` or regulator in the three overlays read, and `imx95-verdin-mallow.dtsi` and `imx95-verdin-dev.dtsi` contain no panel, backlight or LVDS node (searched, 2026-11-29) | none | read from source: no panel power or enable signal is described in the Toradex DT for this panel. Whether the panel supply is permanently wired on the connector is **inferred** (not in any file read; a schematic was not read) |
| `&tpm5` status | | | | enabled by the native overlay (native:143-145); the base `imx95-verdin.dtsi` only sets its pinctrl group (`imx95-verdin.dtsi:703-707`, `pinctrl_tpm5`); `imx95-verdin-mallow.dtsi:189-192` and `imx95-verdin-dev.dtsi:214-217` set `status = "okay"` (all read from source) |

The Verdin pinctrl groups at T2 (`arch/arm64/boot/dts/freescale/imx95-verdin.dtsi`, read from source): `pinctrl_tpm5` (l. 1041-1042) is `IMX95_PAD_GPIO_IO06__TPM5_CH0 0x11e`; `pinctrl_i2s_2_d_out_gpio` (l. 899-900) is `IMX95_PAD_XSPI1_DATA4__GPIO5_IO_BIT4 0x51e`; `pinctrl_gpio4` (l. 874-875) is `IMX95_PAD_GPIO_IO32__GPIO5_IO_BIT12 0x51e`. The Mallow DTS does not enable a display node and no overlay file mentions Mallow (read from source, earlier note; the Mallow DTS contains no panel, backlight or LVDS string, searched 2026-11-29).

The pad macros are confirmed by the Toradex groups above; the register offsets and the SM pin index come from the NXP header N2 and the pin list N1:

| Signal | SoC pad and function | Pin-list index in SM (`dev_sm_pin.h`) | Tag |
|---|---|---|---|
| PWM_2 / `tpm5` ch 0 | `GPIO_IO06`, ALT1 (`IMX95_PAD_GPIO_IO06__TPM5_CH0 0x0028 0x022C 0x0000 0x01 0x00`); the only pad in the header muxing `TPM5_CH0`; the same pad is `GPIO2_IO_BIT6` at ALT0 | `GPIO_IO06` = 10 (the list gives GPIO_IO00 to IO37 at indexes 4 to 41, so index = number + 4) | pad and function: read from source; Verdin PWM_2 uses this pad: read from source (`imx95-verdin.dtsi:1042`); index arithmetic: **inferred** |
| Backlight enable, native (`gpio5` bit 4) | `XSPI1_DATA4`, ALT5 (`IMX95_PAD_XSPI1_DATA4__GPIO5_IO_BIT4 0x0180 0x0384 0x0000 0x05 0x00`) | `XSPI1_DATA4` = 96 (XSPI1_DATA0 is 92) | read from source; the Verdin routes I2S_2_D_OUT here (`imx95-verdin.dtsi:900`, read from source) |
| Backlight enable, mezzanine (`gpio5` bit 12) | `GPIO_IO32`, ALT0 (`IMX95_PAD_GPIO_IO32__GPIO5_IO_BIT12 0x0090 0x0294 0x0000 0x00 0x00`) | `GPIO_IO32` = 36 | read from source; Verdin GPIO_4 routing (`imx95-verdin.dtsi:875`, read from source) |
| Panel power | no signal identified in the Toradex DT | none | read from source (absence, §3) |

Mux and pad-control register offsets are the first two header values (mux, config) for each pad; the pad settings the Linux groups apply are `0x11e` (PWM) and `0x51e` (both enables) (read from source, T2); what those values mean in the pad register was **NOT READ**.

## 4. Who may drive each signal under the System Manager (read from source, NXP reference config)

NXP's reference config `configs/mx95evk.cfg` at N1 (the Verdin file is in §4.1):

| Resource | Owner in `mx95evk.cfg` | Source detail |
|---|---|---|
| `LPTPM1` | M7 LM (`LM1 name="M7"`) | only TPM the M7 LM lists |
| `LPTPM2` to `LPTPM6` (so `LPTPM5`) | the application LM's non-secure agent (`LM2 "AP"`, agent `AP-NS`) | `OWNER` |
| `GPIO1` | the SM's own LM (`LM0`) | |
| `GPIO2` to `GPIO5` | `AP-NS`; the AP secure agent holds `PERLPI_GPIO2` to `PERLPI_GPIO5` with `ALL` | the M7 LM lists no GPIO and no `PERLPI_*` |
| `PIN_GPIO_IO00` to `IO13`, `IO16` to `IO37` | `AP-NS` | includes `GPIO_IO06` and `GPIO_IO32` |
| `PIN_GPIO_IO14`, `IO15` | M7 LM | the only two pins the M7 LM lists |
| `PIN_XSPI1_*` | `AP-NS` | includes `XSPI1_DATA4` |

How the rights act (read from source):

- Pin mux and pad configuration go through the SCMI pin-control protocol. `PinctrlSettingsConfigure` requires access of at least EXCLUSIVE on the pin (`rpc_scmi_pinctrl.c`, header comment "Requires access greater than or equal to EXCLUSIVE"); `config.md` says `SM_SCMI_PERM_ALL` is currently equivalent to EXCLUSIVE. Reads (`PinctrlSettingsGet`, `PinctrlAttributes`) show no permission check in the lines read. Per-pin permission comes from the agent's `pinPerms[]` array; the check sits in the SCMI layer only, because `dev_sm_pin.c` writes the IOMUXC registers without a per-LM check. The permission checks inside `PinctrlSettingsConfigure`, `PinctrlRequest` and `PinctrlRelease` were seen only in a tool-made summary of the file tail, not in the verbatim text.
- GPIO and TPM register access is TRDC-controlled: the configtool binds each to a TRDC resource (`GPIO5: PD_WAKEUP, MBC_W1=3.1, PERLPI_GPIO5`; `LPTPM5: PD_WAKEUP, CLK_TPM5, MBC_W0=0.80, ...` in `wakeupmix.cfg`; `GPIO2: PD_WAKEUP, MBC_W0=1.0, PERLPI_GPIO2`). The generated TRDC data and the `PERLPI` semantics were **NOT READ**. That an LM without the resource line cannot touch the registers is **inferred** from `config.md`'s statement that peripheral lines become TRDC rights.
- `LPTPM5` carries `CLK_TPM5` and `PD_WAKEUP`, so owning it also gives clock API rights (`config.md` example: a peripheral line applies api rights to its power domain, clock and daisy resources). GPIO has no clock entry; its pins have separate `PIN_*` resources. The doc does not state that GPIO controller ownership is independent of pin ownership; the config files suggest it (**inferred**).
- What the SM does for a pin or resource listed in no LM was not found (`config.md` says an unspecified parameter is 0 and `SM_SCMI_PERM_NONE` is "no access (default)"; whether that applies to unlisted pins is **inferred**).
- An LM assignment is compile-time data of the SM image, not a runtime SCMI call that `imx_rproc` could make (**inferred** from the config file and tool structure). On the Verdin the SM image comes from Toradex's build ([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §2, read from source). Changing it means replacing the boot-container SM image, which writes the module's boot storage; see [imx95-display-handover.md](imx95-display-handover.md) and `docs/imx95-board.md` (rules: no writes to the boot partitions).

### 4.1 The Verdin config (read from source, T3, 2026-11-29)

`verdin-imx95.cfg` at T3, line numbers of that file. The AP LM is `LM2 name="AP"` (l. 432); the resource lines below sit after `SCMI_AGENT2 name="AP-NS"` (l. 556); the M7 LM is `LM1 name="M7"` (l. 334).

| Resource | Verdin owner | Line | Tag |
|---|---|---|---|
| `LPTPM5` | AP-NS, `OWNER` (as `LPTPM3` to `LPTPM6`) | 781 | read from source |
| `LPTPM1` | M7 LM, `OWNER`; the only TPM the M7 LM lists | 395 | read from source |
| `GPIO5`, `GPIO2` | AP-NS, `OWNER` (`GPIO1` is `ACCESS`, shared) | 742, 739 | read from source |
| `PERLPI_GPIO5`, `PERLPI_GPIO2` | AP secure agent, `ALL` | 501, 498 | read from source |
| `PIN_GPIO_IO06` (TPM5 CH0 pad) | AP-NS, `OWNER` | 933 | read from source |
| `PIN_GPIO_IO32` (mezzanine enable pad) | AP-NS, `OWNER` | 959 | read from source |
| `PIN_XSPI1_DATA4` (native enable pad) | AP-NS, `OWNER`; the whole `PIN_XSPI1_*` group is AP-NS | 1008 | read from source |
| M7 LM pins and GPIO | only `PIN_GPIO_IO14` and `PIN_GPIO_IO15`, `ACCESS` (shared); no GPIO, no `PERLPI_*` | 411, 412 | read from source |

So on the Verdin, as on NXP's `mx95evk.cfg`, none of the PWM controller, the GPIO controller or the three pads belongs to the M7 LM. No M7 right exists on them even as shared `ACCESS`. The pad identities are those of the Toradex pinctrl groups in §3 (read from source). That the M7 LM could not touch the registers without a resource line is **inferred** (§4, TRDC data not read).

## 5. Upstream Zephyr v4.5.0 for the i.MX95 M7 (read from source, Z1)

| Function | Support at the pin |
|---|---|
| Pinctrl | `scmi_iomuxc: protocol@19` with `compatible = "arm,scmi-pinctrl"` and child `nxp,imx95-pinctrl`, `nxp,imx93-pinctrl`; the driver `drivers/pinctrl/pinctrl_imx_scmi.c` (`PINCTRL_IMX_SCMI`, default y) sends SCMI settings-configure for mux, daisy and pad config per pin. There is no `nxp,imx-iomuxc` node on this SoC, so direct IOMUXC writes are not what the M7 does |
| GPIO | `gpio1` to `gpio5`, `nxp,imx-rgpio`, all `status = "disabled"` in the SoC dtsi (`gpio2` at `0x43810000`, `gpio5` at `0x43850000`, 18 GPIOs). `gpio_mcux_rgpio.c`, with `PINCTRL_IMX_SCMI`, applies a default pad value `0x0000051e` through `pinctrl_configure_pins`, so even plain GPIO init needs SCMI pin rights |
| PWM | `tpm1` to `tpm6`, `nxp,kinetis-tpm` (`tpm5` at `0x42500000`, clock `<&scmi_clk IMX95_CLK_TPM5>`), disabled by default; `pwm_mcux_tpm.c` applies the default pinctrl state and calls `clock_control_on` except for the always-on `IMX95_CLK_BUSWAKEUP` and `IMX95_CLK_BUSAON` |
| Board use | the EVK M7 board enables `gpio2` to `gpio5` (no properties) and `tpm2` (pins `I2C2_SCL`, `I2C2_SDA`); `tpm5` and `gpio1` are not enabled |
| Pad names | `imx95_evk-pinctrl.dtsi` includes `nxp/imx/pinctrl/mimx9596avzxn-pinctrl.dtsi`; whether that file defines the `GPIO_IO06` TPM5 CH0, `XSPI1_DATA4` and `GPIO_IO32` macros was **NOT READ** |

The SCMI clock driver that binds `arm,scmi-clock` and the binding files for TPM and RGPIO were **NOT READ**; [imx95-m7-scmi.md](imx95-m7-scmi.md) covers the SCMI client.

## 6. Per-signal table

"Linux holds" assumes the Toradex overlay of §3 is applied, which this note cannot show (no device access; which overlay the board uses is not observed here). "SM-assignable to M7" asks whether the SM mechanism allows the M7 LM to own the pad and controller. The "owned today by" statements in it are read from source (§4.1, T3); whether the mechanism could reassign them is **inferred**.

| Signal | Controller and pad | Linux holds | SM-assignable to M7 | Zephyr driver exists | What an M2 bring-up would have to do |
|---|---|---|---|---|---|
| Backlight PWM | `tpm5` ch 0 (`LPTPM5`), pad `GPIO_IO06` ALT1 (`imx95-verdin.dtsi:1042`, read from source) | yes, `pwm-backlight` on `&tpm5` (read from source, §3) | yes in principle (inferred), but `LPTPM5` and `PIN_GPIO_IO06` belong to the AP LM in the Verdin config (read from source, §4.1, l. 781 and 933), the M7 LM has only `LPTPM1` (l. 395) | yes: `nxp,kinetis-tpm` `tpm5` node, disabled by default | give the M7 LM `LPTPM5`, `PIN_GPIO_IO06` and `CLK_TPM5` in the SM config, take them away from Linux (drop the `tpm5` and backlight nodes in the Linux DT), enable `tpm5` with a pinctrl group for `GPIO_IO06` ALT1, set period 6 666 667 ns with the polarity of the display revision, and keep the pad in the same polarity as the overlay (inverted for the original). Period and duty timing: not measured |
| Backlight enable | `gpio5` bit 4, pad `XSPI1_DATA4` ALT5 (native connector); `gpio5` bit 12, pad `GPIO_IO32` ALT0 (mezzanine) | yes, `enable-gpios` of the `pwm-backlight` node (read from source, §3) | yes in principle (inferred), but `GPIO5` and the two pins belong to the AP LM in the Verdin config (read from source, §4.1, l. 742, 959, 1008); the M7 LM has no GPIO (l. 334 to 430) | yes: `nxp,imx-rgpio` `gpio5`, disabled by default | give the M7 LM `GPIO5` (with its `PERLPI_GPIO5` rights) and the one pin, release it from Linux, enable `gpio5` and set the line high only after the DPU and LDB are running. Which connector the board uses is not settled by this note. Order and delay against the panel signals: not measured |
| Panel power | no signal in the Toradex DT (read from source, §3) | nothing to hold: no panel supply or enable property exists in the overlays or the Mallow and dev DTS (read from source, §3) | not applicable: no resource to assign | not applicable | nothing in the DT for the M7 to switch. If the panel supply is wired always-on (**inferred**, schematic not read), the M7 needs nothing; if it is switched by a signal outside the DT, that signal is unknown |

## 7. What this means for M2 (inferred)

- With the Verdin config's ownership (read from source, §4.1), the M7 could drive none of the three signals; it matches NXP's reference ownership for these resources.
- The panel-control side adds to the display-ownership problem, not a separate one: the M7 needs the DPU and LDB (see [imx95-m7-lvds-route.md](imx95-m7-lvds-route.md)) and three more pin/peripheral grants. All of them need an SM image the shared board's rules do not let a task write.
- A reduced path (**inferred**): Linux keeps `tpm5` and the backlight (backlight on, the panel lit by Linux's earlier setup), while the M7 owns only the DPU and LDB. That needs the DPU and LDB to be released from Linux without Linux's panel node tearing down the backlight, which depends on how the Linux backlight and panel drivers react to the display being taken away (not read, not measured).
- An M7 driver should take PWM period, polarity and the enable pin from a devicetree node of its board, not hard-code them, because the original and V2 overlays differ in polarity and the two connectors differ in the enable pin (read from source, §3).

## 8. Not done

- Only the three 10.1" overlays named in §2 were read; the dual-channel 1080p, DSI-to-LVDS and DSI overlays were not.
- 2026-11-29: the first fetch attempts for T1 to T3 failed (object fetch refused by the tool permission layer; cgit `tree/` and `plain/` and the Software Heritage `revision/` API behind an Anubis anti-bot page). After permission was granted, `git fetch --depth 1` of each pinned commit from `git.toradex.com` succeeded and the rows were filled from those objects. No mirror and no Software Heritage read was needed.
- Pad electrical settings, the Mallow schematic pad-to-connector mapping, TRDC data for `GPIO5` and `LPTPM5`, and panel power were not found.
- No timing was measured: PWM start-up, enable-to-light delay and panel power sequencing are all **not measured**.
