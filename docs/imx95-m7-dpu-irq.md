# i.MX95 DPU interrupts and the Cortex-M7 NVIC (source study)

Scope: how the i.MX95 display controller (DPU) interrupts reach a core, and
what a Zephyr driver on the Cortex-M7 needs for a vblank callback and a latch
(shadow-load) event. This is milestone M2 groundwork (SoW §5.1, WP3).

No timing or behaviour of the DPU interrupts is measured on the M7. Findings
are tagged **read from source**, **inferred**, or (a few, from the repository's
read-only Linux snapshot, run 2026-11-27, file
`docs/imx95-zephyr/observed-2026-11-28.txt`) **observed 2026-11-27**; those
only show what Linux's tree and counters contained, not M7 behaviour. Study
date: 2026-11-28; cross-checked and corrected 2026-11-28 (see "Changes
2026-11-28" at the end). No board addresses or credentials appear here.

## Sources

| Short name | Source | Pin |
|---|---|---|
| Zephyr | https://github.com/zephyrproject-rtos/zephyr | commit `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7` (VERSION 4.5.99, main) |
| hal_nxp | https://github.com/zephyrproject-rtos/hal_nxp | commit `1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650` (the revision `west.yml` of the Zephyr pin names) |
| linux-imx | https://github.com/nxp-imx/linux-imx, branch `lf-6.6.y` | commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (tip when read; no `lf-6.6.y_*` tag was found) |
| imx-sm | https://github.com/nxp-imx/imx-sm, branch `master` | commit `eec232878ab7dd460f5a8f3767d39dc7e9412efa` (tags `lf-6.18.37-2.1.0`, `rel_imx_sm_2026q3`) |

Files read:

- Zephyr: `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`,
  `boards/nxp/imx95_evk/imx95_evk_mimx9596_m7.dts`,
  `drivers/display/display_socionext_dpu.c`,
  `drivers/interrupt_controller/intc_nxp_irqsteer.c`,
  `dts/bindings/interrupt-controller/nxp,irqsteer-{intc,master}.yaml`.
- hal_nxp (under `mcux/mcux-sdk-ng/`):
  `devices/i.MX/i.MX95/MIMX9596/MIMX9596_cm7_COMMON.h`,
  `.../MIMX9596_cm7_features.h`, `drivers/dpu_1/fsl_dpu.{h,c}`.
- linux-imx: `arch/arm64/boot/dts/freescale/imx95.dtsi`,
  `imx95-19x19-evk.dts`, `drivers/irqchip/irq-imx-irqsteer.c`,
  `drivers/gpu/drm/imx/dpu95/` (`dpu95.h`, `dpu95-core.c`, `dpu95-crtc.c`).
- imx-sm: `configs/mx95evk.cfg`,
  `devices/MIMX95/configtool/{device,displaymix,m7mix,wakeupmix}.cfg`.

Limits of this study:

- **Toradex BSP kernel: only partly read.** This file's own Linux reads are of
  NXP `lf-6.6.y`. `docs/imx95-dpu-source-6.6.md` later read the Toradex tree
  at commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` (6.6.157; the match to
  BSP 7.8.0 is inferred there from the version string): the `dpu95` driver
  files and the display chain of `imx95.dtsi`. That read agrees with §2.2 on
  the vblank and page-flip path (*read from source*, Toradex 6.6.157 at that
  commit). The display IRQSTEER node and its interrupt list were not re-read
  in the Toradex tree by that doc. The Verdin/Mallow DTS files contain no
  display node and the panel overlay was not read (same doc). The board's own
  device tree, read 2026-11-27, is the check for the DPU interrupt cells (see
  §2.1).
- **Not read: the imx-sm C sources** (TRDC programming, LMM start path,
  `IRQSTEER_M7` definition). Only the config files were read.
- **Not read: Toradex's imx-sm configuration** for the Verdin iMX95
  (`docs/imx95-verdin-sm-config.md` §2 also did not obtain it). The only SM
  config read is NXP's `mx95evk.cfg`; Toradex's may differ. The imx-sm pin
  above is master at the commit named; `docs/imx95-verdin-sm-config.md` read
  the same file at tag `lf-6.6.52-2.2.2` (commit
  `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec`, the release matching the 6.6
  BSP) and reached the same display and M7 assignments (*read from source*
  in both). Statements about the Verdin are *inferred for Verdin*.
- The Linux source was read through a delegated page fetch without line
  numbers, so entries cite node and function names. Bit and index numbers
  marked "derived" were computed from the quoted lists.
- Detail on the DPU driver itself belongs to `docs/imx95-m7-dpu-driver.md`
  and is not repeated here.

## 1. The two-stage interrupt path

Findings:

1. The DPU does not drive core interrupt lines directly. DPU event outputs go
   to the display mix's own IRQSTEER block, which groups its 512 inputs by 64
   and drives one output line per group. — *read from source* (linux-imx
   `imx95.dtsi` `displaymix_irqsteer`: `fsl,num-irqs = <512>`, eight
   `interrupts` entries; `irq-imx-irqsteer.c`: "one output irq for each group
   of 64 inputs").
2. The display-mix IRQSTEER sits at bus address `0x4b0b0000` (64 KiB window in
   Zephyr, 4 KiB in Linux) on both the Linux and the Zephyr/NXP-header view.
   — *read from source* (`imx95.dtsi`; `nxp_imx95_m7.dtsi` `disp_irqsteer`;
   `MIMX9596_cm7_COMMON.h` `DPU_IRQSTEER_BASE`).
3. It is a separate block from the general IRQSTEER (`0x44680000`, NVIC
   224–233, `nxp,irq-offset = <234>`, 640 inputs) that the M7 DT lists for
   other peripherals. — *read from source* (`nxp_imx95_m7.dtsi`;
   `MIMX9596_cm7_features.h` `FSL_FEATURE_IRQSTEER_*`).
4. Register layout (shared IP, from the Linux driver with
   `reg_num = num_irqs/32`): `CHANCTRL` at 0, then `CHnMASK`, `CHnSET`,
   `CHnSTATUS` arrays, then `CHnMINTDIS` and `CHnMASTRSTAT`. Register index is
   reversed (`reg_num - irq/32 - 1`). For the display mix (16 registers)
   that puts MASK at `0x04+4n`, SET at `0x44`, STATUS at `0x84`, MINTDIS at
   `0xC4` and MASTRSTAT at `0xC8` (derived). — *read from source* for the
   macros, *inferred* for the display-mix offsets.
5. `CHANCTRL` must have the channel bit set before an input reaches an output
   ("steer all IRQs into configured channel"). Linux uses `fsl,channel = <0>`
   for the display mix. The Zephyr driver (`intc_nxp_irqsteer.c`) does not
   program `CHANCTRL`; it only writes `MINTDIS` and the masks (and generic
   code at init). Whether the reset value of `CHANCTRL` already selects the
   channel the M7 sees is **not answered** by the sources read. The MCUX SDK
   example `BOARD_InitDpuInterrupt()` writes `DPU_IRQSTEER->CHN_MASK[...]`
   and calls `EnableIRQ` (`B/display_support.c:140-153` in
   `docs/imx95-mcux-display.md`, `mcuxsdk-examples` at
   `cc8974f843f496ac0ec959c55164766fd0d489bd`); that doc records no
   `CHANCTRL` write, and `fsl_dpu_irqsteer.h` was not read there. Its code
   comment says the display-0 output is "a duplicate to be sent to Cortex-M
   core", which suggests an output channel dedicated to the M7 but does not
   say how it is selected. — *read from source* (drivers, MCUX example); the
   channel selection is *inferred* and open.

## 2. DPU interrupt sources

### 2.1 Linux view (linux-imx `dpu95`)

- The DPU node lists 86 interrupts in `enum dpu95_irq` order, with
  `interrupt-parent = <&displaymix_irqsteer>`; each entry is an IRQSTEER input
  number. — *read from source* (`imx95.dtsi` `dpu`, `dpu95.h`
  `DPU95_IRQ_COUNT = 86`).
- Input ranges (hwirq = IRQSTEER input, parent = output line group):
  store9 and the command-sequencer error at 448–451 (group 7); ExtDst0 /
  DomainBlend0 / DisEngCFG0 / FrameGen0 at 64–92 (group 1, "stream 0");
  the stream-1 equivalents at 192–212 (group 3) and 213–226 (also group 3,
  FrameGen1 primsync/overflow/underrun/threshold). — *read from source*
  (`imx95.dtsi`) plus the group arithmetic *inferred* (input / 64).
- DSI is input 48 and the pixel interleaver is 62, both group 0. — *read from
  source* (`imx95.dtsi`).
- Linux gives the DPU three register banks for these events:
  `comctrl_irq_reg` at DPU base `+0x1000`, `disp_irq0_reg` at `+0x381000`
  (stream 0) and `disp_irq2_reg` at `+0x3a1000` (stream 1), each with
  `INTERRUPTENABLE(n)` at `0x8+4n`, `INTERRUPTPRESET` at `0x14+4n`,
  `INTERRUPTCLEAR` at `0x20+4n`, `INTERRUPTSTATUS` at `0x2c+4n`. — *read from
  source* (`dpu95.h`, `dpu95-core.c`).
- Linux keeps three Linux IRQ domains, one per bank, and chains the
  IRQSTEER inputs into them. — *read from source* (`dpu95_irq_init`).
- The running board's device tree agrees with those input numbers. Its
  `display-controller` node has `interrupt-names` starting `store9_*`,
  `extdst0_*`, `extdst4_*`, `extdst1_*`, `extdst5_*`, `domainblend0_*` (the
  file's value is cut off after `domainblend0_`) and `interrupts` cells
  `0x1c0..0x1c2` (448-450), `0x40..0x45` (64-69), `0xc0..0xc5` (192-197), then
  `0x46`, `0x47`, `0x48` (70-72) and `0x49..0x56` (73-86). So `extdst0_shdload`
  = 64, `extdst1_shdload` = 192 and the DomainBlend0 events start at 70 —
  *observed 2026-11-27* (device-tree property bytes, one read). That
  73 = DisEngCFG shadow load, 74 = frame complete and 75 = sequence complete
  follows from the Linux enum order, not from names seen on the board:
  *inferred*.

### 2.2 What Linux uses for vblank and latch

All *read from source* (`dpu95-crtc.c`):

| Role in Linux | DPU event | Stream 0 input (derived) | Stream 1 input (derived) |
|---|---|---|---|
| Vblank (`drm_crtc_handle_vblank`, page-flip event) | DisEngCFG frame complete (`disengcfg_framecomplete`) | 74 | 202 |
| Latch of the plane/ExtDst state (waited in atomic flush) | ExtDst shadow load (`extdst_shdload`) | 64 | 192 |
| Latch of blending | DomainBlend shadow load | 70 | 198 |
| Latch of display-engine config | DisEngCFG shadow load | 73 | 201 |
| Modeset-off sequencing | DisEngCFG sequence complete | 75 | — |

- The vblank IRQ is enabled/disabled per CRTC (`enable_irq` /
  `disable_irq_nosync`). The handler calls `drm_crtc_handle_vblank` and sends
  the pending page-flip event.
- Shadow-load IRQs are enabled only around a commit: atomic flush enables the
  ExtDst shadow-load IRQ, writes `SYNC_TRIGGER` to the ExtDst
  `PIXENGCFG_TRIGGER`, waits on a completion (1 s timeout), then disables
  the IRQ.
- Linux does **not** use the FrameGen `INT0..3` interrupts for vblank, nor
  ExtDst frame complete; the FrameGen interrupt registers exist but are
  unused for vblank. A code comment says the DisEngCFG frame-complete event
  comes "after ExtDst SHDLD IRQ … about a time duration of an entire vblank".
- The table's input numbers are derived from the `enum dpu95_irq` order. The
  board's DT cells (§2.1) confirm 64, 70, 192 (*observed 2026-11-27*); 73, 74,
  75 and the stream-1 numbers 198, 201, 202 stay derived (*inferred*).
- Two independent checks agree with the derived inputs. (a) The MCUX example
  writes `CHN_MASK[13] = 0x10249` for display 0, `[9]` for display 1 and
  `[1] = 0x7` for the blit stream (`docs/imx95-mcux-display.md`, *read from
  source*, `mcuxsdk-examples` at the pin above). If the register index is
  reversed as in the Linux driver (16 registers, index = 15 - input/32; the
  SDK's own index convention was not read, so this is *inferred*), `[13]`
  covers inputs 64-95 and bits 0, 3, 6, 9, 16 of `0x10249` are inputs 64, 67,
  70, 73, 80: the ExtDst0 shadow load (64), DomainBlend shadow load (70) and
  DisEngCFG shadow load (73) of the table, and not DisEngCFG frame complete
  (74). `[9]` gives 192-223 (stream 1), `[1]` gives 448-479 (Store9). The
  example's handlers `DISP_IRQSTEER1/3/7` match groups 1, 3 and 7. (b) The
  page-flip and vblank path (first row of the table) is the same in the
  Toradex 6.6.157 tree: flip event queued in `atomic_flush` and sent from the
  DisEngCFG frame-complete handler together with `drm_crtc_handle_vblank()`,
  with a 1 s wait for the ExtDst shadow load (`dpu95-crtc.c:78-96, 119-130,
  324-408, 473-511` of `64f85d65c112`, per `docs/imx95-dpu-source-6.6.md`;
  *read from source*).
- Linux counters on the board show which events the kernel actually takes.
  One `/proc/interrupts` read, *observed 2026-11-27* (a single read, not a
  rate): bank `DPU DISP IRQ0`, bit 19: 13824; bit 3: 13538; bits 18 and 15: 1
  each; bit 20: 0; bank `DISP IRQ2` (stream 1): all 0. By the numbering of
  §2.3 (MDR5), bit 19 is DisEngCFG frame complete (vblank), bit 3 is ExtDst0
  shadow load (latch), 18 and 15 are the DisEngCFG and DomainBlend0 shadow
  loads. The frame-complete and shadow-load counts being within about 2 % of
  each other is *observed*; reading it as one latch per frame is *inferred*.
  No rate, latency or phase between the two is measured (**not measured**).

### 2.3 What the NXP SDK / Zephyr driver uses

All *read from source* (`fsl_dpu.h`, `fsl_dpu.c`, `display_socionext_dpu.c`):

- The SDK enum `_dpu_interrupt` is three groups of 32 bits read from
  `IRQ_INTERRUPTENABLE[group]` / `IRQ_INTERRUPTSTATUS[group]`
  (`DPU_INT_GROUP_NUM = 3`); the interrupt registers sit at `base + 0x1000`
  (`IRQ_LOCKUNLOCK` there, `DPU_COMCTRL_OFFSET` = 0 in the layout used;
  `docs/imx95-m7-dpu-driver.md` §5). The enum has two variants of group 0,
  selected by `FSL_FEATURE_DISPLAY_SEERIS_MDR7`. The MIMX9596 M7 uses the
  MDR5 variant (`docs/imx95-m7-dpu-driver.md` §5, hal_nxp at the pin above).
  MDR5 group 0: Store9 shadow/frame/seq (bits 0-2), ExtDst0 shadow load
  (bit 3), ExtDst0 frame complete (4), ExtDst0 seq complete (5), ExtDst4,
  ExtDst1, ExtDst5 (6-14), DomainBlend0 shadow load / frame complete / seq
  complete (15 / 16 / 17), DisEngCFG shadow load / frame complete / seq
  complete (18 / 19 / 20), FrameGen0 INT0-INT3 (21-24), signature units.
  (An earlier version of this file gave DisEngCFG as 17-19 and FrameGen0 as
  20-23; those are the MDR7 numbers and do not apply here.) Group 1 has
  FrameGen0 primary-sync on/off and the overflow/under-run flags; no
  enumerator is named VSYNC or Display0FrameComplete.
- The Zephyr driver (`display_socionext_dpu.c`) enables only
  `kDPU_Group0ExtDst0ShadowLoadInterrupt`. Its ISR reads group-0 status,
  clears what it saw, and gives a semaphore if the ExtDst0 shadow-load bit is
  set; `dpu_display_write` triggers a shadow load and waits on that semaphore.
  That is the only DPU event consumed. There is **no vblank handling and no
  FrameGen/DisEngCFG frame-complete handling** in the driver. Zephyr's display
  API does define `DISPLAY_EVENT_VSYNC`, `DISPLAY_EVENT_FRAME_DONE`,
  `display_register_event_cb()` and a `timestamp` in `display_event_data`, but
  the DPU driver sets no `supported_events` and implements no callback
  registration, so `display_register_event_cb()` returns `-ENOSYS`
  (`docs/imx95-m7-dpu-driver.md` §5, `DISP.H:394-469, 1023-1071`,
  `DRV:139-150, 332-337`; *read from source*). The HAL never programs the
  FrameGen `INTCONFIG` registers (`HAL.c:276`, struct member only), so
  enabling FrameGen INT0-3 would need a direct write; what value selects
  "per frame" is not examined (*inferred* from absence of use).

**Register-layout question (narrowed, not closed).** Linux addresses the
DPU events through banks at `+0x1000` (command control), `+0x381000` (stream
0) and `+0x3a1000` (stream 1). The Zephyr driver's ISR and its enable call use
a hard-coded `APP_DPU_DC = 0x4B780000` while every other call uses the DT base
`0x4b400000` (`docs/imx95-m7-dpu-driver.md` §5, `DRV:17, 202-203, 302, 360`;
*read from source*). Findings:

- `0x4B780000 + 0x1000` = `0x4B781000` = `0x4b400000 + 0x381000`, Linux's
  stream-0 bank (arithmetic on two *read from source* values). The MCUX example
  also uses `0x4B780000` for stream 0 and `0x4B7A0000` for stream 1
  (`docs/imx95-mcux-display.md`, `B/display_support.h`; *read from source*),
  and `0x4B7A0000 + 0x1000` is Linux's stream-1 bank. So the hard-coded base
  is most likely the stream-0 event bank, not a leftover. This replaces the
  "latent bug" reading in `docs/imx95-m7-dpu-driver.md` §5. — *inferred*; no
  reference manual was read.
- The bit numbers inside a bank also agree: the Linux domain numbers the
  board's kernel counts on (bits 3, 15, 18, 19, 20 of `DPU DISP IRQ0`, §2.2)
  are the MDR5 enum positions above (*observed 2026-11-27* for the numbers,
  *inferred* for the identification).
- If the DT base were used instead (`0x4b401000`), the ISR would read the
  command-control bank, which on Linux carries the Store9 and blit events
  (inputs 448-451 and the `DPU COMCTRL IRQ` lines). — *inferred*.
- Not settled: that the M7 sees the same bank contents at those addresses as
  Linux does, and the Zephyr driver's behaviour on hardware (**not
  measured**). A bring-up must confirm the base on the i.MX95 reference
  manual or by a read-only register probe once the M7 can reach the block.

## 3. Linux wiring in DT and driver

All *read from source* (linux-imx `lf-6.6.y`; the Toradex tree was not re-read for
these nodes, see Limits; the board's DT cells were checked in §2.1):

- `displaymix_irqsteer` (`fsl,imx-irqsteer`) has eight GIC SPI parents:
  214, 215, 216, 217, 218, 303 (reserved), 303 (reserved), 219.
  `power-domains = <&scmi_devpd IMX95_PD_DISPLAY>`,
  `clocks = <&scmi_clk IMX95_CLK_DISPAPB>` ("ipg"), `fsl,channel = <0>`,
  `#interrupt-cells = <1>`, disabled by default; the EVK DT enables
  `displaymix_irqsteer` and `dpu` and nothing else of the display chain.
- Parent *i* carries inputs `64*i … 64*i+63`; the chained handler reads two
  32-bit status registers and dispatches each set bit.
- The pixel-link / LDB / DSI nodes sit in the same display mix (`dispmix_csr`,
  `lvds_csr`, `mipi_dsi`) and are disabled in the EVK DT. The Toradex Mallow
  LVDS enablement was not read (see limits); the Toradex tree's Verdin/Mallow
  DTS files have no display node (`docs/imx95-dpu-source-6.6.md`, *read from
  source*).

## 4. Do the lines reach the M7 NVIC?

Findings:

1. The M7 NVIC exposes six display-mix IRQSTEER output lines:
   `DISP_IRQSTEER0..4` and `DISP_IRQSTEER7` = NVIC 214, 215, 216, 217, 218,
   219. The numbering skips 5 and 6, matching the two reserved SPI 303
   entries of the Linux node. — *read from source* (`MIMX9596_cm7_COMMON.h`
   `DISP_IRQSTEER0_IRQn`…; Linux `imx95.dtsi`).
2. The M7 and A55 numbers are identical (NVIC 214 ↔ GIC SPI 214, …), so the
   same output group feeds the same index on either core. — *inferred* from
   matching numbers; the numbering rule for the M7 NVIC versus GIC SPI
   (SPI n ↔ NVIC n) is not stated in the sources read.
3. Zephyr's M7 DT defines the display IRQSTEER (`disp_irqsteer`,
   `nxp,irq-offset = <874>`, `nxp,num-irqs = <512>`, `disp_mix` power
   domain) with masters 0,1,2,3,4,7 on NVIC 214,215,216,217,218,219. Both
   the IRQSTEER and its masters are `status = "disabled"`. — *read from
   source* (`nxp_imx95_m7.dtsi`).
4. In the same DT, `mipi_dsi` uses the display IRQSTEER (master 0, input 48)
   but `dpu` declares `interrupts = <215 0>` with no `interrupt-parent`, so it
   is a direct NVIC line. That is output group 1 (inputs 64–127, "stream 0"
   of Linux), not a level-1 line of its own. — *read from source*; the
   implication that the DPU's event inputs must be unmasked in the display
   IRQSTEER (and that the IRQSTEER must be enabled) for NVIC 215 to ever fire
   is *inferred*: nothing in the DT or the driver enables
   `disp_irqsteer` today, and the DPU driver never touches it.
5. Neither EVK board for the M7 enables `disp_irqsteer`; the 9596 board file
   only enables `zephyr_dpu` and `zephyr_mipi_dsi`. — *read from source*
   (`imx95_evk_mimx9596_m7.dts`).
6. With only groups 1 (215) bound, the M7 sees stream-0 events (ExtDst0 /
   DomainBlend0 / DisEngCFG0 / FrameGen0, inputs 64–92 on the Linux numbering)
   and nothing else. The stream-0 vblank (DisEngCFG0 frame complete, input 74)
   and ExtDst0 shadow load (input 64) are both in group 1. — *inferred*
   (Linux input numbers + 64-per-group).
7. A single NVIC line per group means level-2 demultiplexing: the ISR (or
   Zephyr's multi-level IRQ layer through `intc_nxp_irqsteer.c`) reads the
   IRQSTEER status to find the input. Zephyr's multi-level scheme uses
   `nxp,irq-offset` as the second-level base and ties each master to its
   parent line. — *read from source* (`intc_nxp_irqsteer.c`).

## 5. Does the System Manager route or grant them?

- **No per-LM interrupt routing was found** in the SM config files: no `irq`,
  `NVIC` or `GIC` assignment keyword; the only related resources are `GIC`
  (SM `ACCESS`, `AP-NS` `OWNER`), `GPC` (SM owner) and `IRQSTEER_M7` and
  `MSGINTR1/2` (M7 `OWNER`). `IRQSTEER_M7`'s defining file was not found.
  — *read from source* (`mx95evk.cfg`).
- **Access to the blocks is what the SM controls.** Each display resource in
  `displaymix.cfg` (`DC`, `DC0`, `DC1`, `LVDS`, `BLK_CTRL_DISPLAYMIX`,
  `TRDC_D`, `GPV_DISPLAY`, …) is tied to `PD_DISPLAY` and to TRDC MBC slots;
  each logical machine has a TRDC domain id (SM 2, AP 3, M7 4) and
  `OWNER`/`ACCESS` permissions decide who may touch the resource.
  — *read from source*.
- **In NXP's EVK config the M7 LM owns none of these.** LM1 (`M7`) lists
  `M7P`, `CAN_FD1`, `FSB`, `IRQSTEER_M7`, `LPIT1`, `LPTMR1/2`, `LPTPM1`,
  `LPUART3`, `MSGINTR1/2`, `MU5_A`, `MU7_B`, `MU8_B`, `MU_ELE5`, `PD_M7`,
  `SYSCTR_RD`, `TSTMR2`, `V2X_SHE1`, `WDOG5`; none of `DC*`, `LVDS`,
  `MIPI_DSI`, `BLK_CTRL_DISPLAYMIX` or a display clock. The non-secure A55
  LM (`AP-NS`) owns the whole DC/LVDS/MIPI set and `CLOCK_DISP1PIX`,
  `LDB_PLL`; LM0 (SM) owns `GPV_DISPLAY`, `TRDC_D` and the DISPAPB / DISPAXI /
  DISPOCRAM clocks. — *read from source* (`mx95evk.cfg`).
- **No `DISP_IRQSTEER*` resource appeared** in `mx95evk.cfg`; the only
  `IRQSTEER` entry is `IRQSTEER_M7` (M7 `OWNER`). The whole file was read by
  `docs/imx95-verdin-sm-config.md` §4 (tag `lf-6.6.52-2.2.2`, *read from
  source*), which also settles the power domain: `mx95evk.cfg` has no
  `PD_DISPLAY` line; `displaymix.cfg` attaches `PD_DISPLAY` to every display
  resource, so it follows the owner of those resources (AP-NS), a reading
  that doc marks *inferred*. (An earlier version of this file said the tail
  of `mx95evk.cfg` was truncated; that gap is closed by the other doc.)
  Which resource gates the display IRQSTEER registers (`0x4b0b0000`) is still
  not shown; `docs/imx95-verdin-sm-config.md` §4 *infers* that the DC /
  DISPLAYMIX TRDC regions cover it.
- **Which core can own the DPU, under this config.** One logical machine per
  resource: all display resources are AP-NS's, none are LM1's, so the M7
  cannot own the DPU alongside Linux, and could own it instead of Linux only
  with a different SM image (`docs/imx95-verdin-sm-config.md` §5 points 1-3,
  *inferred for Verdin*, from `mx95evk.cfg`). Toradex's `verdin-imx95.cfg`
  is unread, so this stays *inferred*. Observed 2026-11-27 on the board:
  Linux takes the DPU interrupts (the counters in §2.2), which fits Linux
  holding the DPU; it does not show who the SM would allow (*inferred*).
- Consequences (*inferred*):
  1. Under an EVK-like SM config the M7 could not read the DPU event
     registers, program the display IRQSTEER, or enable the display clocks
     and power domain, so the NVIC lines would never be usable even though
     the NVIC inputs physically exist on the M7.
  2. Giving the M7 the display would be an SM configuration change (an
     imx-sm config rebuilt into the boot container), not a Zephyr change.
     Whether Toradex's SM config for the Verdin iMX95 differs from the EVK
     one is **not known**; no board was observed for this study.
  3. The Zephyr M7 DT's `disp_mix` power domain (`scmi-power-domain`, id
     `0xd`) means the M7 would request the display power domain over SCMI
     itself; the SM must permit that for LM1.

## 6. What a Zephyr driver would need

*inferred* from the sources above unless marked.

For a **latch event** (shadow load done):

1. Ownership: SM config grants the M7 the display set (§5), and the
   Linux side leaves the DPU unclaimed (the two cannot share a stream).
2. Power and clocks over SCMI (`disp_mix` power domain, `DISPAPB`/`DISPAXI`/
   `DISPOCRAM`/pixel clocks) before any register access.
3. Enable `disp_irqsteer` and the master(s) in the M7 DT, with the DPU
   `interrupt-parent` set so the DPU's inputs go through the level-2 layer
   instead of the bare `interrupts = <215 0>`. Unmask the needed inputs in
   IRQSTEER (and make sure `CHANCTRL` selects the channel the M7 is wired to;
   see §1 finding 5).
4. Unmask the ExtDst0 shadow-load event in the DPU enable register and clear
   it in the ISR. The existing driver already does this with the SDK
   interface (MDR5 group 0 bit 3), subject to the base-address check in §2.3
   (the driver uses `0x4B780000` for this, §2.3).
5. Deliver the event to the application: the display API already has
   `display_register_event_cb()` / `DISPLAY_EVENT_FRAME_DONE` (§2.3), which
   the DPU driver does not implement; replace the existing semaphore
   with a callback (or keep the semaphore and add a callback hook) that
   records a timestamp from a free-running M7 timer.

For a **vblank callback**:

6. Also unmask the frame-complete event Linux uses for vblank (DisEngCFG
   frame complete: MDR5 group-0 bit 19 in the DPU, IRQSTEER input 74 for
   stream 0; the MCUX example's display-0 mask does not include input 74, §2.2,
   so that is a second enable, not a copy of the example). The alternative,
   FrameGen INT0..3, has no documented meaning in the sources read and needs
   a direct `INTCONFIG` write (§2.3); Linux deliberately uses DisEngCFG frame
   complete (§2.2).
7. In its ISR, read the status for that bit, clear it, count the frame, and
   call the application callback. Order from Linux's code comment: the
   DisEngCFG frame-complete event comes after the ExtDst shadow-load IRQ by
   "about a time duration of an entire vblank" (*read from source*,
   `dpu95-crtc.c`; the comment is not a measurement and the interval is
   **not measured**). The SDK driver study *infers* that the shadow load
   itself takes effect at the end of the frame's last blanking line, so a
   trigger-to-latch delay of up to one frame is expected
   (`docs/imx95-m7-dpu-driver.md` §4, *inferred*). A driver can therefore use
   shadow load as "latch" and frame complete as "vblank", with the hardware
   meaning of each event still unconfirmed on i.MX95 (*inferred*;
   `docs/imx95-m7-latch-measure.md` §2 point 3 and §7 say the same).
8. Keep ISRs short; both bits live in the same level-2 group, so one NVIC
   entry (215 for stream 0) serves both and the ISR must dispatch on status.

For reporting honestly, any measurement taken this way must record which of
the two events was timestamped; no hardware result is claimed by this file.

## 7. Open items for the M2 list

1. Obtain Toradex's imx-sm config (`verdin-imx95.cfg`) and re-check §5 against
   it; re-read the display IRQSTEER node and interrupt list in the Toradex
   6.6.157 tree (§3 and §2.1 rest on NXP `lf-6.6.y` plus the board's DT cells).
2. Confirm the DPU interrupt register base the Zephyr driver uses
   (`0x4B780000` against the DT base, §2.3) on the i.MX95 reference manual or
   with a read-only register probe.
3. Find which SM resource (if any) gates the display IRQSTEER registers; read
   the `sm/` C sources for TRDC set-up. (The `PD_DISPLAY` part is answered in
   §5.)
4. Check `CHANCTRL` reset value and which channel the M7 is wired to.
5. Check whether the M7 NVIC index for display IRQSTEER outputs equals the GIC
   SPI number from the reference manual, rather than from naming alone.
6. Measure, on the M7, the order and spacing of the ExtDst0 shadow-load and
   DisEngCFG frame-complete events (**not measured**).

## Changes 2026-11-28

Corrections made in the 2026-11-28 cross-check, each with what settled it.
All sources are the pinned ones named above or the repository docs cited.

1. **DisEngCFG bits and FrameGen0 INT0-3 bits (§2.3): 17-19 / 20-23 became
   18-20 / 21-24, DomainBlend0 given as 15-17.** The first numbers were the
   MDR7 variant of the SDK enum; the MIMX9596 M7 uses MDR5. Settled by
   `docs/imx95-m7-dpu-driver.md` §5 (hal_nxp `1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650`, *read from
   source*) and by the board's Linux counters on bits 3, 15, 18, 19, 20
   (*observed 2026-11-27*).
2. **"Layout discrepancy (open)" (§2.3) narrowed.** The SDK interrupt
   registers are at `base + 0x1000`, not "a single bank at offset 0", and the
   driver's hard-coded `0x4B780000` plus `0x1000` equals Linux's stream-0
   bank. Settled by `docs/imx95-m7-dpu-driver.md` §5 and
   `docs/imx95-mcux-display.md` (both *read from source*); the conclusion that
   it is the stream-0 bank is *inferred*, and the base-address use was missing
   from this file before.
3. **"No vblank callback" (§2.3).** Zephyr's display API has VSYNC and
   FRAME_DONE events and a registration call; the DPU driver implements none.
   Settled by `docs/imx95-m7-dpu-driver.md` §5 (*read from source*).
4. **Input numbers (§2.1, §2.2).** 64, 70 and 192 now confirmed by the
   board's DT cells (*observed 2026-11-27*), and all of 64, 70, 73, 192, 198,
   201 plus groups 1, 3, 7 by the MCUX example's `CHN_MASK` writes and
   handlers (*read from source*, index convention *inferred*). 73-75, 198,
   201, 202 stay *inferred*.
5. **Linux uses ExtDst0 shadow load and DisEngCFG frame complete (§2.2).**
   Added the board's counters (*observed 2026-11-27*, one read, no rate) and
   the Toradex 6.6.157 read of the same path
   (`docs/imx95-dpu-source-6.6.md`, *read from source*).
6. **Toradex kernel "not read" (Limits, §3).** Partly read since: the dpu95
   driver and the `imx95.dtsi` display chain at `64f85d65c112`; the display
   IRQSTEER node and the Mallow panel overlay still are not (*read from
   source* / not read).
7. **`PD_DISPLAY` per LM "not visible" (§5).** Whole `mx95evk.cfg` read by
   `docs/imx95-verdin-sm-config.md`: no `PD_DISPLAY` line, it follows the
   display resources (AP-NS). Added the SM verdict on which core can own the
   DPU (one LM; M7 not alongside Linux; instead only with a new SM image),
   all *inferred for Verdin* because Toradex's SM config is unread. Added the
   second imx-sm pin (`lf-6.6.52-2.2.2`) that doc used.
8. **CHANCTRL (§1.5).** Added what the MCUX example does (writes `CHN_MASK`,
   no `CHANCTRL` write recorded); channel selection stays *inferred*/open.
9. **Latch and vblank order (§6).** The "one vblank later" statement is now
   attributed to a Linux code comment; the latch point and up-to-one-frame
   delay are *inferred* (`docs/imx95-m7-dpu-driver.md` §4); the interval is
   **not measured**. Step 6 notes that input 74 is not in the MCUX display-0
   mask.
10. **Open items (§7)** updated to match the above.

Not changed because nothing settled it: the §1 IRQSTEER register offsets
(derived), the `nxp,irq-offset = <874>` and NVIC 214-219 numbers (they agree
with `docs/imx95-verdin-zephyr-board.md` and `docs/imx95-m7-lvds-route.md`,
which cite the same Zephyr pin), and whether the M7 NVIC number equals the GIC
SPI number (*inferred*).
