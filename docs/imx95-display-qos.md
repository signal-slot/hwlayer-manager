# i.MX95 display path: QoS controls, who programs them, and what that means for an M7 scanout

Written 2026-11-29, host only. **No board was accessed. Nothing here was run or measured.** No bandwidth, latency or underrun figure appears in this note. The only numbers are register values and field widths quoted from source.

Tags: **read from source** = read in a file at the pin in section 1. **inferred** = my deduction. **observed** = taken from an earlier repository document that recorded it on the board; the date is given. **not found** = the search terms listed were applied and no match was seen.

Related notes (linked, not repeated): [imx95-m7-fb-bandwidth.md](imx95-m7-fb-bandwidth.md) (arithmetic bandwidth per framebuffer placement; it records that the AXI width and any QoS setting were "not found", line 100), [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) (ownership model), [imx95-m7-lvds-route.md](imx95-m7-lvds-route.md) (display CSR registers), [imx95-source-pins.md](imx95-source-pins.md).

## 0. How the sources were read, and a warning about line numbers

No git checkout was available on this node and network clones were not permitted. Each file was fetched as a raw file at its pinned commit through a web-fetch helper and read as text. The helper gives no line numbers and cannot grep a tree. So:

- **Line numbers are hand-counted by a model and can be off by a few lines.** They are marked `~`. Lines 28-33 and 902-915 of `dpu95-core.c` and the `dpu95-drv.c` lines were counted from line 1 of the raw file and are the most reliable. All others are approximate. Re-check with `grep -n` on a checkout before quoting them.
- "Not found" means "not seen in the files named", not "absent from the tree". Section 6 lists what was and was not read.

## 1. Sources and pins

| Id | Source | Pin |
|---|---|---|
| S | NXP imx-sm, `https://github.com/nxp-imx/imx-sm` | tag `rel_imx_sm_2025q3` = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` (the pin of [imx95-source-pins.md](imx95-source-pins.md) section 1.1) |
| L | NXP linux-imx, `https://github.com/nxp-imx/linux-imx` | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (same index) |
| Z | Zephyr, `https://github.com/zephyrproject-rtos/zephyr` | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` |
| H | hal_nxp, `https://github.com/zephyrproject-rtos/hal_nxp` | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` (the revision `west.yml` of `v4.5.0` names; [imx95-source-pins.md](imx95-source-pins.md) section 1.1) |
| U | Toradex U-Boot / NXP uboot-imx | **no pinned display file in the index; not read** (section 3) |

File URLs are the raw form `https://raw.githubusercontent.com/<org>/<repo>/<commit>/<path>` with the commit above (Z: `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`, H: `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`).

## 2. Q1: which QoS controls exist for the display path

| # | Control | Where | Evidence | Tag |
|---|---|---|---|---|
| 2.1 | **`QOS_SETTING`** register at offset `0x1c` of the display block-control (`dispmix_csr`, base `0x4b010000`). Field `DISPLAY_PANIC_QOS` = bits [6:4] (mask `0x70`), field `DISPLAY_ARQOS` = bits [2:0] (mask `0x7`). No AWQOS field is defined. | L `drivers/gpu/drm/imx/dpu95/dpu95-core.c:28-33` | `#define QOS_SETTING 0x1c`, `DISPLAY_PANIC_QOS_MASK 0x70`, `DISPLAY_ARQOS_MASK 0x7` | read from source |
| 2.2 | **GPV_DISPLAY**, a display-mix register block whose name suggests the NoC interconnect. The SM names it as a resource in `PD_DISPLAY` with two MBC slots. No file read gives its register map. | S `devices/MIMX95/configtool/displaymix.cfg:~66`: `GPV_DISPLAY: PD_DISPLAY, MBC_D0=0.63, MBC_D0=1.63` | the resource exists; whether it holds QoS registers is **not stated** in any file read | read from source (existence); **inferred** (that "GPV" is an interconnect block, from the name and the neighbours `GPV_MAIN`, `GPV_CAMERA`, `GPV_HSIO`) |
| 2.3 | **Fetch-unit AXI burst settings** inside the DPU: `BURSTBUFFERMANAGEMENT` fields `SETNUMBUFFERS`, `SETBURSTLENGTH`, `SETMAXBURSTLENGTH`, plus `COMBINERTIMEOUT` and `COMBINERLINEFLUSH` enables. Linux programs 16 buffers, burst length 16, max burst length 64 and disables the combiner timeout and line flush. | L `dpu95-fetchunit.c:~137-179` and `dpu95_fu_common_hw_init` (last function of that file); field macros `dpu95-fetchunit.h:~20-32` | these shape the AXI read bursts. They are not a priority or QoS field | read from source |
| 2.4 | **Panic or urgent signal from the fetch units** to the NoC | no source read | the only "panic" in the DPU code is the **FrameGen panic mode** (`FGINCTRLPANIC`, `enablePrimAlphaInPanic`, `displayModeInPanic`) in H `mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.{c,h}`. That is a display-content fallback (what the frame generator shows), not a bus signal | read from source (the FrameGen meaning); the bus-signal question is **not found** |
| 2.5 | **Outstanding-transaction limit** on the DPU AXI master | no source read | search terms `outstanding` found nothing | not found |
| 2.6 | NoC/NIC QoS registers in a separate block (`BLK_CTRL_NOCMIX`) | S `configs/mx95evk.cfg` lists `BLK_CTRL_NOCMIX OWNER` in the SM's own environment; a header `devices/MIMX95/MIMX95_BLK_CTRL_NOCMIX.h` exists (**not opened**) | the block exists. Whether it has display QoS is **unknown** | read from source (existence only) |

What 2.1 means (**inferred**): the field names ("ARQOS" is the AXI read QoS signal, plus a "panic" QoS) are those of AXI QoS values the display block drives onto its bus master. `QOS_SETTING` is the only display QoS knob with a register definition in any source read. Linux writes **3 for both fields** (section 3). I read no reference-manual page, so what 3 means in NoC arbitration against other masters is **not known**.

## 3. Q2: who programs them

| Control | Programmed by | Evidence | Tag |
|---|---|---|---|
| `QOS_SETTING` (2.1) | **The Linux DPU driver**, `dpu95_set_qos()`: `regmap_update_bits(dpu->regmap, QOS_SETTING, DISPLAY_PANIC_QOS_MASK \| DISPLAY_ARQOS_MASK, DISPLAY_PANIC_QOS(0x3) \| DISPLAY_ARQOS(0x3))`. The regmap is the `dispmix_csr` syscon, taken through the DT property `nxp,blk-ctrl`. | L `dpu95-core.c:902-915` (function), `:~1047` (`syscon_regmap_lookup_by_phandle(np, "nxp,blk-ctrl")`) | read from source |
| | The **only call** is in `dpu95_runtime_resume()`, after the axi, apb and ocram clocks are enabled and before the interrupt and submodule hardware init. So it runs on every runtime resume and system resume, not in probe. | L `dpu95-drv.c:141` (function), `:169` (call); `dpu95_probe` (`:68`) does not call it | read from source |
| | **Not** the display block-control clock driver `imx95-dispmix-blk-ctrl` (`drivers/clk/imx/imx95-blk-ctrl.c`). It matches `fsl,imx95-dispmix-csr` and touches only the clock muxes `disp_engine0_sel` and `disp_engine1_sel` (register 0) and saves and restores register 0 across suspend. | L `drivers/clk/imx/imx95-blk-ctrl.c`, whole file read; no QoS term in it | read from source |
| | **Not** the imx-sm System Manager: no QoS, NIC, NoC, ARQOS, AWQOS, panic or urgent term in `displaymix.cfg` or `mx95evk.cfg`, and no QoS, NoC, NIC or GPV driver in the SM directory listings (section 6). The SM config lists `BLK_CTRL_DISPLAYMIX` as a resource the **A55 non-secure environment owns**. | S `devices/MIMX95/configtool/displaymix.cfg:~60`; `configs/mx95evk.cfg` (resource lists, lines not counted) | read from source (absence by file); ownership read from source |
| Fetch-unit burst settings (2.3) | The **Linux DPU driver**, from `dpu95_fu_common_hw_init`, at DPU hardware init. | L `dpu95-fetchunit.c` | read from source |
| `GPV_DISPLAY` (2.2) | **The SM M33 holds it**: in `mx95evk.cfg`, `GPV_DISPLAY OWNER` sits in the SM's own environment (`LM0`, `name="SM"`, `perm=sec_rw`). The A55 non-secure, M7 and A55 secure environments do not list it. No SM code that writes it was found. | S `configs/mx95evk.cfg` (SM M33 section, lines not counted); section 6 | read from source (ownership); not found (any writer) |
| `BLK_CTRL_NOCMIX` (2.6) | The SM environment lists it as `OWNER`. No SM code that writes it was found in the files read. | S `configs/mx95evk.cfg` | read from source |
| Any control, by **U-Boot** or TF-A | **Not read.** The pin index has no display file for NXP or Toradex U-Boot, so no claim is made. A separate note on U-Boot and the display (`imx95-uboot-display.md`) is planned and not merged at the time of writing. | | not read |
| Reset defaults | If nothing writes `QOS_SETTING` before Linux does, the register holds its reset value. That value is **not stated** in any source read. | | not found |

Two limits. First, `mx95evk.cfg` is NXP's EVK configuration. The Verdin iMX95 uses Toradex's System Manager configuration, see [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md). I did not re-read it for QoS terms, so the EVK result is **not** carried to the Verdin as a fact. Second, the `imx95.dtsi` nodes (`dispmix_csr` with `compatible = "fsl,imx95-dispmix-csr", "syscon"` and `reg` `0x4b010000`; DPU `nxp,blk-ctrl = <&dispmix_csr>`) were read from a partial fetch, so no line numbers are given. [imx95-m7-lvds-route.md](imx95-m7-lvds-route.md) line 63 records the same `QOS_SETTING` row from the same pin.

## 4. Q3: does the Zephyr v4.5.0 i.MX95 M7 DPU driver or SoC init touch any of them

| Item | Result | Evidence | Tag |
|---|---|---|---|
| `QOS_SETTING` (2.1) | **No.** Neither `display_socionext_dpu.c` nor the HAL `fsl_dpu.{c,h}` writes `QOS_SETTING`, ARQOS, panic QoS or the `0x1c` register. Terms: `qos`, `arqos`, `awqos`, `urgent`, `outstanding`, `gpv`, `nic`, `noc`. | Z `drivers/display/display_socionext_dpu.c`; H `fsl_dpu.c`, `fsl_dpu.h` (the middle of both was read through a summary, not verbatim; section 6) | not found (read from source, with that limit) |
| Display CSR writes in SoC init | One: `DISPLAY__BLK_CTRL_DISPLAYMIX->PIXEL_LINK_CTRL` = pixel link 0 enable and valid. Same block, a different register, not QoS. It runs only when `CONFIG_MIPI_DSI_NXP_DWC` is set, i.e. on the DSI route, not the LVDS route. | Z `soc/nxp/imx/imx9/imx95/m7/soc.c:~268-274` | read from source |
| Fetch-unit burst (2.3) | **A burst setting exists, set by the HAL.** `DPU_InitStore` sets `BURSTBUFFERMANAGEMENT` burst length 16, and `DPU_InitFetchUnit` has an "AXI burst management" block. The Linux values (buffers 16, burst 16, max 64) and the HAL values were not compared field by field. | H `fsl_dpu.c` (functions named; lines not counted) | read from source; equality with Linux **not checked** |
| FrameGen panic mode | The HAL defaults `enablePrimAlphaInPanic = false`, `enableSecAlphaInPanic = false`, `displayModeInPanic = kDPU_DisplayTest`, and writes `FGINCTRLPANIC`. Not a bus signal (2.4). | H `fsl_dpu.c` (`DPU_DisplayGetDefaultConfig`, `DPU_SetDisplayConfig`) | read from source |
| Power, clock, reset in the DPU driver | None. The driver has no clock, power, reset, MPU or cache call, and the `socionext,dpu` binding has only `reg` and `interrupts`. `soc.c` powers `IMX95_PD_DISPLAY` over SCMI. | Z `display_socionext_dpu.c`, `dts/bindings/display/socionext,dpu.yaml`, `soc.c:~236-266` | read from source |
| DT nodes | `dpu@4b400000` has no `clocks`, `power-domains` or QoS property. No display CSR node and no `ldb` node exists in `nxp_imx95_m7.dtsi`. | Z `dts/arm/nxp/imx/nxp_imx95_m7.dtsi` | read from source (not found) |

Side finding, not followed up: `display_socionext_dpu.c:~17` defines `APP_DPU_DC` as `0x4B780000`, while the DT node base is `0x4b400000`. Which one the ISR path uses was not checked. See [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md), which pins its own commit for that driver.

## 5. Q4: what this means for an M7-owned scanout under A55 memory load (all inferred)

Nothing below was measured. Each point is a deduction from sections 2 to 4.

1. **Zephyr programs no display QoS.** If the M7 starts the DPU while Linux has never initialised it, `QOS_SETTING` holds whatever an earlier boot stage left, probably the reset value. Linux's `3 / 3` is never written. The reset value is not known (section 3), so I cannot say whether it is better or worse than 3. **inferred**
2. **Linux writes its value at runtime resume.** If the M7 scans out while Linux's DPU driver is still bound, and Linux then suspends and resumes the DPU, `dpu95_set_qos()` writes `3 / 3` again and the rest of the DPU init runs again (see [imx95-display-handover.md](imx95-display-handover.md) and [imx95-m7-recovery.md](imx95-m7-recovery.md)). That is a Linux-side change under the M7's feet, not a QoS setting the M7 chose. **inferred**
3. **The QoS value is one per display block, not per layer.** `QOS_SETTING` is one register with one field pair. The M7 cannot give its scanout a different priority from other display-mix traffic through a per-layer field. **inferred** from the register layout.
4. **The ranking against the A55 and the DDR controller is outside the DPU.** Whether a display `ARQOS` of 3 wins against A55 traffic depends on the NoC setup (`GPV_DISPLAY`, `BLK_CTRL_NOCMIX`). Both belong to the SM's environment in the EVK config, and no source read programs them. So the arbitration is either the hardware reset state or set by firmware not read here. **inferred.** The consequence is that no source shows anyone has set a QoS margin for an M7 scanout under heavy A55 DDR load.
5. **The M7 would also need permission to write `QOS_SETTING`.** The display CSR is owned by the A55 non-secure environment in the EVK config (`BLK_CTRL_DISPLAYMIX OWNER`). Whether an M7 write is allowed depends on the Toradex SM and TRDC configuration, see [imx95-m7-scmi.md](imx95-m7-scmi.md) and [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md). **inferred**
6. **A test that would show the risk** (a design, not a result): run the M7 scanout while the A55 runs a DDR-heavy load, and count FrameGen underruns or the latch outliers described in [imx95-m7-latch-measure.md](imx95-m7-latch-measure.md), with and without `QOS_SETTING` written as `3 / 3` from the M7. The bandwidth need is an arithmetic bound in [imx95-m7-fb-bandwidth.md](imx95-m7-fb-bandwidth.md). **not measured**
7. **A recorded observation that bears on it:** [imx95-m7-lvds-route.md](imx95-m7-lvds-route.md) line 70 records that `dispaxi` ran at 800 MHz on the board, not the 400 MHz the DT assigns (**observed** 2026-11-27, `clk_summary` in [imx95-zephyr/observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt)). It is a clock fact, not a QoS fact. It means a bandwidth margin derived from the DT clock may be wrong. The consequence is inferred.

## 6. Search record

No code search was available, so terms were applied by reading each file.

| Source | Read | Terms | Not read |
|---|---|---|---|
| S | `devices/MIMX95/configtool/displaymix.cfg`; `configs/mx95evk.cfg`; directory listings of `devices/MIMX95`, `devices/MIMX95/sm`, `sm`, `drivers` | `qos`, `nic`, `noc`, `gpv`, `priority`, `panic`, `urgent`, `arqos`, `awqos`, display, DC | `devices/MIMX95/MIMX95_cm33.h`, `MIMX95_BLK_CTRL_NOCMIX.h`, `dev_sm_rdc.c`, `sm/{boot,brd,dev,lmm,rpc,test}`, `devices/MIMX95/drivers`, other `configs/`. There is no top-level `lib/` at this commit (HTTP 404). **Absence of QoS code in the SM is by file names and by those two cfg files, not by a tree search.** `priority` appears only as SCMI mailbox priority in `mx95evk.cfg`. |
| L | `dpu95-core.c` (whole), `dpu95-drv.c`, `dpu95-fetchunit.{c,h}`, `dpu95-fetchlayer.c`, `dpu95-layerblend.c`, `drivers/clk/imx/imx95-blk-ctrl.c` (whole), the first ~40k characters of `imx95.dtsi` | `qos`, `set_qos`, `burst`, `outstanding`, `priority`, `urgent`, `panic`, `arqos`, `awqos`, `watermark`, `burstlength` | `dpu95-fetchyuv.c`, `dpu95-fetcheco.c`, `dpu95.h`, `dpu95-kms.c`, `dpu95-plane.c`, `dpu95-blit*`, DPU register headers, the rest of `imx95.dtsi`, every other driver in the tree (a tree-wide `grep qos` was not possible) |
| Z | `drivers/display/display_socionext_dpu.c`, `Kconfig.socionext_dpu`, `soc/nxp/imx/imx9/imx95/m7/{soc.c,soc.h}`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`, `dts/bindings/display/socionext,dpu.yaml` | `qos`, `arqos`, `awqos`, `urgent`, `priority`, `outstanding`, `gpv`, `nic`, `noc`, `blk`, `csr`, `dispmix` | MIPI-DSI driver, board files, `scmi_cpu_soc.h` |
| H | `fsl_dpu.c` and `fsl_dpu.h` (first ~40k and last ~47k characters of `fsl_dpu.c` verbatim; first ~40k of `fsl_dpu.h` verbatim) | as for Z, plus `panic`, `burst` | the middle of both files (seen only as a summary); the SoC register header that defines `DISPLAY__BLK_CTRL_DISPLAYMIX`; `dpu_board.c` |
| U | none | | all |

## 7. Open questions

1. What is the reset value of `QOS_SETTING`, and what does an `ARQOS` and panic value of 3 rank against the A55 and DDR-controller masters? This needs the i.MX95 reference manual (not read) or a register read on a board before Linux's DPU driver runs.
2. Does `GPV_DISPLAY` or `BLK_CTRL_NOCMIX` hold NoC QoS registers, and does any boot stage (ROM, SPL, TF-A, U-Boot, SM) write them? Not found in the SM files read; TF-A and U-Boot were not read.
3. What does the Toradex Verdin SM configuration give the M7 for `BLK_CTRL_DISPLAYMIX`, and can the M7 write offset `0x1c`? The EVK result of section 3 is not carried over.
4. Does the DPU AXI master have a panic or urgent output beyond the FrameGen panic mode, and where is it wired? No source read says.
5. Are the HAL's fetch-unit burst values equal to Linux's (buffers 16, burst 16, max 64)? Read both functions in full and compare.
6. Which of the `~` line numbers hold once checked with `grep -n` on a real checkout? All of them need that check.
7. Does the Linux DPU driver stay bound during an M7-owned scanout, so that `dpu95_runtime_resume()` re-writes `QOS_SETTING` and the other DPU registers? See [imx95-display-handover.md](imx95-display-handover.md).
