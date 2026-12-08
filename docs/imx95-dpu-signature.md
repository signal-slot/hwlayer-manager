# i.MX95 DPU signature (CRC) unit and safety-stream features for an M7 overlay

Source reading, 2026-11-29. **Nothing here was observed on hardware and no
board was touched.** Every finding is tagged *read from source* (with the
source short name below and a file:line) or *inferred* (reasoned, not stated
by the source). No timing is claimed; where an order of events is given it is
the order the register descriptions or driver code imply, not a measurement.

Nothing is taken from another SoC. The NXP kernel tree also has an older
`drivers/gpu/drm/imx/dpu` driver with a DRM CRC implementation
(`dpu-crc.c`), but it binds only to `fsl,imx8qxp-dpu` and `fsl,imx8qm-dpu`
(`drivers/gpu/imx/dpu/dpu-common.c:314-317` at the `NXP` pin) and is **not**
used as evidence below.

Why this matters for M2: SoW §5.1 puts the overlay after scanout. Once an M7
overlay exists, the next question is whether the M7 can check that what the
display shows is what it drew. This note says what the DPU offers for that.
Related notes, not repeated here: the blit unit is in
[imx95-dpu-blit.md](imx95-dpu-blit.md); the overlay plan is in
[imx95-m7-overlay-design.md](imx95-m7-overlay-design.md); interrupt routing
to the M7 is in [imx95-m7-dpu-irq.md](imx95-m7-dpu-irq.md); splitting the two
display streams between Linux and the M7 is the subject of the separate
`docs/imx95-dpu-stream-split.md` item (in review, not on this tip, so not
linked).

## 1. Short answer

| Question | Answer | Tag |
| --- | --- | --- |
| Does the i.MX95 DPU have a signature (CRC) unit? | **Yes, three:** Sig0 and Sig2 on display stream 0, Sig1 on display stream 1, each in the display engine after the FrameGen. There is also an IdHash0 unit on stream 0. | read from source (`DEV` register map, `NXP` interrupt list; rows 3.1-3.3) |
| How many CRC windows? | **8 evaluation windows per Sig unit**, each with an enable, a CRC enable, a rectangle, 3 reference CRCs (R, G, B) and 3 measured CRCs. Windows 0-3 also have two statistics blocks (pixel count, min/max, colour sums with min/max thresholds); windows 4-7 do not. Each Sig unit also has 4 "clusters" of 4 pixel coordinates with reference vectors. | read from source (`DEV`, row 3.2) |
| What does it look at? | A per-unit tap select: FrameGen output, Matrix output, LuT3D output or Dither output of its stream. | read from source (`DEV`, row 3.3) |
| Which interrupt reports a mismatch? | Per Sig unit: `ShadowLoad`, `Valid` (measurement valid), `Error` (window error), `ClusterError`, `ClusterMatch`. A window mismatch shows as a bit in the `Window_Error` field of the unit's `STATUS` register and as the `Error` interrupt, gated by an error threshold. | read from source (`NXP`, `MCUX`, `DEV`; rows 3.4-3.5) |
| When is it evaluated relative to the frame and latch? | The source gives two shadow-load modes (per-window at start of frame, or with the display stream's shadow token), a continuous mode and a one-shot software kick. That a CRC refers to the frame just scanned out and becomes valid after that frame's last window line is **inferred**; the exact point is not in the source. | read from source for the controls; inferred for the timing (row 3.6) |
| Does the Linux driver use it? | **No.** The `dpu95` driver requests the Sig interrupt lines (they are in its IRQ tables and the DT), but maps no handler to them, never touches a Sig register and has no DRM CRC (`set_crc_source`) hook. | read from source (`NXP`, section 4) |
| Does the MCUX `dpu_1` driver use it? | **No API.** It has the Sig unit offsets, the interrupt bit names and a private `DPU_SIG_Type` struct, but no function that programs or reads a Sig unit. | read from source (`MCUX`, section 5) |
| Does the Zephyr DPU driver expose it? | **No.** It builds one ExtDst0 path, enables only the ExtDst0 shadow-load interrupt and never touches Sig, IdHash, the safety ConstFrame/ExtDst or the FrameGen panic mode on purpose. Zephyr's display API has no CRC concept. | read from source (`ZEPH`, section 6) |
| Safety stream? | The DPU has a second ("safety") ConstFrame/ExtDst pair per stream (ConstFrame4/ExtDst4 on stream 0, ConstFrame5/ExtDst5 on stream 1), a DomainBlend per stream, and a FrameGen "panic" display mode. Linux defines getters for the safety units but never calls them. | read from source (`NXP`, section 7) |

## 2. Sources and pins

| Short name | Source | Pin |
| --- | --- | --- |
| `NXP` | NXP linux-imx, `drivers/gpu/drm/imx/dpu95/`, `arch/arm64/boot/dts/freescale/imx95.dtsi` | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`, the same pin [imx95-dpu-blit.md](imx95-dpu-blit.md) uses. https://github.com/nxp-imx/linux-imx/tree/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/drivers/gpu/drm/imx/dpu95 |
| `MCUX` | `hal_nxp` module, `mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.h` and `fsl_dpu.c` (driver version 2.5.1, `fsl_dpu.h:24`) | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`, the revision Zephyr v4.5.0's `west.yml` pins. https://github.com/zephyrproject-rtos/hal_nxp/tree/a8b437ef366ff9a6f9bee3377dc189c4d2623f5b/mcux/mcux-sdk-ng/drivers/dpu_1 |
| `DEV` | same `hal_nxp` commit, `mcux/mcux-sdk-ng/devices/i.MX/i.MX95/periph/PERI_DISPLAY_SEERIS.h` (generated i.MX95 register map with field descriptions) and `devices/i.MX/i.MX95/MIMX9596/MIMX9596_cm7_features.h` | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`. https://github.com/zephyrproject-rtos/hal_nxp/tree/a8b437ef366ff9a6f9bee3377dc189c4d2623f5b/mcux/mcux-sdk-ng/devices/i.MX/i.MX95 |
| `ZEPH` | Zephyr `drivers/display/display_socionext_dpu.c`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`, `include/zephyr/drivers/display.h` | tag `v4.5.0`, the tag `scripts/prepare-zephyr.sh` fetches (`ZEPHYR_TAG=v4.5.0`, line 17); workspace checkout commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`. https://github.com/zephyrproject-rtos/zephyr/tree/v4.5.0 |

All four were read from local checkouts at those commits in this machine's
dependency cache, with real line numbers. Paths below: `P` =
`drivers/gpu/drm/imx/dpu95/` (`NXP`); `H` = `mcux/mcux-sdk-ng/drivers/dpu_1/`
(`MCUX`); `R` = `PERI_DISPLAY_SEERIS.h` (`DEV`).

About the MCUX pin: [imx95-mcux-display.md](imx95-mcux-display.md) pins
`nxp-mcuxpresso/mcuxsdk-core` at `19b4cd9c4151edd6165306c82e750b06a9a4c54b`.
`hal_nxp` at the commit above is what a Zephyr build at our pin compiles, so it
is the one that matters for M2. Checked 2026-12-08 (*read from source*): both
files were fetched over HTTPS from raw.githubusercontent.com,
`zephyrproject-rtos/hal_nxp` at `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`
(`mcux/mcux-sdk-ng/drivers/dpu_1/`) and `nxp-mcuxpresso/mcuxsdk-core` at
`19b4cd9c4151edd6165306c82e750b06a9a4c54b` (`drivers/dpu_1/`, the pin in
[imx95-source-pins.md](imx95-source-pins.md)). `fsl_dpu.h` (1715 lines) and
`fsl_dpu.c` (4918 lines) are **identical** in the two copies (`diff` reports no
difference), so the Sig, IdHash0 and Sig1 enumerators, registers and functions
do not differ between them.

Which `fsl_dpu.h` variant applies: the header has two offset/interrupt
layouts selected by `FSL_FEATURE_DISPLAY_SEERIS_MDR7`. The i.MX95 M7 device
(`MIMX9596`, the part Zephyr's `SOC_MIMX9596_M7` selects) defines
`FSL_FEATURE_DISPLAY_SEERIS_MDR5 (1)` and not MDR7
(`MIMX9596_cm7_features.h:259-264`), so the **non-MDR7** branches apply
(`H`fsl_dpu.h:186-207 offsets, :411-474 interrupt bits). Those offsets agree
with the Linux unit table (for example FetchLayer0 `0x1d0000`, DomainBlend1
`0x320000`, FrameGen1 `0x330000`, Dither aux `0x311000`/`0x371020`:
`P`dpu95-core.c:101, 116-117, 169, 184). *read from source*

Re-checked 2026-12-03 against `hal_nxp` `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`
(`mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.h`, fetched over HTTPS from
raw.githubusercontent.com; also compared with `mcuxsdk-core`
`19b4cd9c4151edd6165306c82e750b06a9a4c54b`, where the file is 1715 lines in
both and the lines below read identically). The Sig, IdHash0 and Sig1
enumerators cited as `fsl_dpu.h:420-447` are in the **non-MDR7** branch
(`#if MDR7` at 342, `#else` at 411, `#endif` at 481); the MDR7 branch holds
different Sig numbering at 350-377. Lines found: Sig0 ShadowLoad/Valid/Error/
ClusterError/ClusterMatch 420-424 (group 0 bits 25-29); Sig2 ShadowLoad 425,
Valid 426 (group 0 bits 30-31), Error 427, ClusterError 428, ClusterMatch 429
(group 1 bits 0-2); IdHash0 ShadowLoad 430, Valid 431, WindowsError 432
(group 1 bits 3-5); Sig1 ShadowLoad 443, Valid 444, Error 445, ClusterError
446, ClusterMatch 447 (group 1 bits 16-20). The citations (420-424, 425-429,
430-432, 443-447, and 421-422 for Sig0 Valid/Error) are correct; no number
changed. *read from source*

## 3. The Signature unit

### 3.1 Units, register windows, streams

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Sig units and offsets (from the DPU base) | Sig0 `0x2D0000`, Sig2 `0x2E0000`, Sig1 `0x340000`; IdHash0 `0x2C0000`. Each Sig unit has a separate config block holding `SRCSELECT`: Sig0CFG at `0x2D1008`, Sig2CFG at `0x2E1008`, Sig1CFG at `0x341028` | `R`:1760, 1832, 2063, 2065, 2296, 2404, 2635; `H`fsl_dpu.h:201-204 | read from source (`DEV`, `MCUX`) |
| Neighbours in the display engine | Stream 0: DomainBlend0 `0x2A0000`, FrameGen0 `0x2B0000`, IdHash0, Sig0, Sig2, Matrix0 `0x2F0000`, Dither0 `0x310000`. Stream 1: DomainBlend1 `0x320000`, FrameGen1 `0x330000`, Sig1, Matrix1 `0x360000`, Dither1 `0x370000` | `R`:1686, 1705, 2298, 2320, 2330, 2349, 2644, 2659 | read from source (`DEV`) |
| Which stream each unit belongs to | Sig0, Sig2 and IdHash0 interrupts are in the stream-0 display interrupt block (`disp_irq0`); Sig1 is in the stream-1 block (`disp_irq2`). Sig0/Sig2 can only tap stream-0 units, Sig1 only stream-1 units (row 3.3) | `P`dpu95.h:327-371 (Sig0 :344-348, Sig2 :349-353, IdHash0 :354-356), :374-410 (Sig1 :391-395) | read from source (`NXP`, `DEV`) |
| Protection | Every block starts with `LOCKUNLOCK`/`LOCKSTATUS` (unlock counter, privilege protection, freeze keys) | `R`:1832-1833; key values `R`:28522-28529 (Sig2) | read from source (`DEV`) |

So stream 0 has **two** independent signature units and stream 1 has one.
Which one a given product should use for which purpose is not stated in the
source. *inferred*

### 3.2 Registers of one Sig unit (Sig0 shown; Sig1 and Sig2 have the same layout)

| Register (offset in block) | Meaning per the register map | Where | Tag |
| --- | --- | --- | --- |
| `STATICCONTROL` (0x08) | `ShdEn` bit 0; `ShdLdSel` bit 4: 0 = shadows loaded at start of frame for each window whose `ShdLdReq` is set, 1 = all windows loaded synchronous to the display stream (shadow-load token on the frame input port) | `R`:1834, 24945-24955 | read from source (`DEV`) |
| `ERRORTHRESHOLD` (0x0C) | `ErrThres` [7:0] and `ErrThresReset` [23:16]: set and reset thresholds for the `Window_Error` and `Cluster_Error` interrupts and status bits | `R`:1835, 24958-24967 | read from source (`DEV`) |
| `MATCHTHRESHOLD` (0x10) | `MatchThres` [7:0], `MatchThresReset` [23:16] for the match interrupt and status | `R`:1836, 24970-24979 | read from source (`DEV`) |
| `PANICCOLOR` (0x14) | RGBA8888 "overlay color for evaluation windows in panic mode" | `R`:1837, 24982-24999 | read from source (`DEV`) |
| `SHADOWLOAD` (0x18) | `ShdLdReq` [7:0], one bit per window | `R`:1838, 25005 | read from source (`DEV`) |
| `CONTINUOUSMODE` (0x1C) | `EnCont` bit 0, "signature operation mode control" | `R`:1839, 25013 | read from source (`DEV`) |
| `SOFTWAREKICK` (0x20, write-only) | `Kick` bit 0, "signature measurement trigger" | `R`:1840, 25021 | read from source (`DEV`) |
| `SKIPWINDOW` (0x24) | `SkipWinEn` bit 0 | `R`:1841, 25029 | read from source (`DEV`) |
| `STATUS` (0x28, read-only) | `SigState` bit 0 (idle/run), `SigValid` bit 1 (results valid), `Window_Error` [15:8] (one bit per window), `Cluster_Error` [19:16], `Cluster_Match` [23:20] | `R`:1842, 25037-25063 | read from source (`DEV`) |
| `CONTROL_WINDOWn` | `En` bit 0, `CRC` bit 1, `AlphaMask` bit 8, `AlphaInv` bit 9, `AlphaSel` bit 10, `LocalPanic` bit 16, `GlobalPanic` bit 17; windows 0-3 also `Sum` bit 24 | `R`:1843 (window 0) … 1925 (window 7); fields :25069-25099; window 4 has no `Sum` field :25789-25815 | read from source (`DEV`) |
| `UPPERLEFT_WINDOWn`, `LOWERRIGHT_WINDOWn` | X [13:0], Y [29:16] of the window corners | `R`:1844-1845, 25105-25119 | read from source (`DEV`) |
| `REF_R/G/B_WINDOWn` | "Reference CRC value" per colour channel | `R`:1846-1848 | read from source (`DEV`) |
| `CRC_R/G/B_WINDOWn` (from 0x400, read-only) | "Measured CRC value" per colour channel | `R`:1960-1962 (window 0) … 1981 (window 7) | read from source (`DEV`) |
| Statistics (windows 0-3 only) | `STATS0/1_WINDOWn` controls, `MIN_/MAX_{RED,GREEN,BLUE,LUM}SUM_WINDOWn` thresholds; read-only `PIXCNT`, `PIXMAX`, `PIXMIN`, `{RED,GREEN,BLUE,LUM}SUM` per statistics block | `R`:1849-1858, 2008-2045 | read from source (`DEV`) |
| Clusters 0-3 | `CONTROL_CLUSTERn`, `PIX0..3_CLUSTERn` (four pixel coordinates), `REF0/1_CLUSTERn`; read-only `STATUS_CLUSTERn`, `COUNTER_CLUSTERn` ("match and error counters"), `VECTOR0..3_CLUSTERn` (RGB bit slices) | `R`:1931-1958, 1984-2007 | read from source (`DEV`) |

Field-level meanings beyond these one-line descriptions (CRC polynomial, bit
order, what `AlphaMask`/`AlphaSel` select, what `LocalPanic`/`GlobalPanic` do
exactly, what a cluster checks) are **not** in the source. *read from source
(absence)*

The MCUX driver's private `DPU_SIG_Type` gives all 8 windows the same 16
registers (`H`fsl_dpu.c:428-460), which disagrees with the i.MX95 register map
(windows 4-7 have 6 registers, `R`:1907-1930). The struct is unused (section
5), so this has no effect today, but a driver must not copy it. *read from
source; consequence inferred*

### 3.3 What it measures: the tap

`SRCSELECT` [1:0] of Sig0CFG and Sig2CFG: 0 = FrameGen#0 output, 1 =
Matrix#0 output, 2 = LuT3D#0 output, 3 = Dither#0 output (`R`:28505-28516,
32113-32124). Sig1CFG selects the same four points of stream 1
(`R`:37300-37311). *read from source (`DEV`)*

So a Sig unit checks the **composed display stream** at or after the
FrameGen, not a single layer or a framebuffer in memory. Its windows are
rectangles in display coordinates; a window placed exactly over one layer's
destination rectangle checks the pixels as blended there. *inferred from the
tap description and the window coordinates*

### 3.4 Interrupts

| Interrupt | Linux enum / DT name | MCUX bit (non-MDR7) | Tag |
| --- | --- | --- | --- |
| Sig0 shadow load, valid, error, cluster error, cluster match | `DPU95_IRQ_SIG0_*` 25-29; `sig0_shdload` … `sig0_cluster_match` | group 0 bits 25-29 | read from source (`P`dpu95.h:106-110; `NXP` imx95.dtsi:2655-2659; `H`fsl_dpu.h:420-424) |
| Sig2 the same five | 30-34; `sig2_*` | group 0 bits 30-31, group 1 bits 0-2 | read from source (`P`dpu95.h:111-115; imx95.dtsi:2660-2664; `H`fsl_dpu.h:425-429) |
| IdHash0 shadow load, valid, window error | 35-37; `idhash0_*` | group 1 bits 3-5 | read from source (`P`dpu95.h:116-118; imx95.dtsi:2665-2667; `H`fsl_dpu.h:430-432) |
| Sig1 the same five | 48-52; `sig1_*` | group 1 bits 16-20 | read from source (`P`dpu95.h:129-133; imx95.dtsi:2678-2682; `H`fsl_dpu.h:443-447) |

The Linux enum value is the bit index across the 32-bit interrupt words
(`INTERRUPTSTATUS(irq / 32)`, `P`dpu95-core.c:374-375), and it matches the
MCUX group/bit numbering. In the Linux DT the DPU's interrupts go through
`displaymix_irqsteer`; the Sig0 lines are irqsteer inputs 80-84, Sig2 85-89,
Sig1 208-212 (index into `interrupts` = enum value, `NXP`
imx95.dtsi:2607-2629, 2630-2682). *read from source; the index-to-input
pairing is counted from the two lists*

The MCUX header comments name the `Valid` interrupt "measurement valid" and
`Error` "error interrupt" (`H`fsl_dpu.h:421-422). The register map ties
`ERRORTHRESHOLD` to "Window_Error and Cluster_Error interrupts"
(`R`:1835). So a reference mismatch in a window with `CRC` enabled is reported
by **SigN `Error`**, with the failing windows in `STATUS.Window_Error`, after
the error threshold is reached. *read from source for the names; inferred
that "window error" means "measured CRC differs from reference"*

How the M7 would receive these lines (irqsteer channel, NVIC number) is
covered in [imx95-m7-dpu-irq.md](imx95-m7-dpu-irq.md). Zephyr's DT gives the
DPU node a single interrupt (`ZEPH` nxp_imx95_m7.dtsi:1054-1059) and the
driver reads only group 0 (section 6).

### 3.5 Error and match thresholds

Two threshold registers with set and reset values (`R`:1835-1836) mean the
unit counts consecutive bad (or good) evaluations before it raises or clears
the error/match status, rather than reporting every single frame. *read from
source for the registers; the counting behaviour is inferred from "set and
reset thresholds"*

### 3.6 When the CRC is evaluated, relative to the frame and the latch

Read from source:

- Sig window settings are shadowed. With `ShdLdSel` = 0 a window's new
  settings load "at start of frame" for windows whose `ShdLdReq` bit is set;
  with `ShdLdSel` = 1 all windows load with the display stream's shadow-load
  token (`R`:24951-24954, 25005). *read from source (`DEV`)*
- The display stream's shadow token is the same mechanism the drivers use to
  latch a new frame: Linux and MCUX trigger it with FrameGen `FGSLR.ShdTokGen`
  and DomainBlend `CONTROLTRIGGER.ShdTokGen` (`P`dpu95-domainblend.c:106-109;
  `H`fsl_dpu.c:2501-2508, 2555-2564). *read from source*
- `CONTINUOUSMODE.EnCont` and `SOFTWAREKICK.Kick` exist (`R`:1839-1840).
  *read from source*

Inferred, not in the source: with `ShdLdSel` = 1, reference values written
together with a frame commit take effect on the same frame as the new layer
contents, so the comparison would apply to the first frame scanned out after
the latch. In continuous mode the unit evaluates every frame; with a software
kick it evaluates one frame. The `Valid` interrupt would fire once the last
line of the lowest enabled window has passed, which is before the frame's end
if the windows do not reach the bottom. None of this timing is stated in the
source and nothing was measured.

## 4. Linux (`NXP`): does the driver use the Signature unit?

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Interrupt lines requested | `dpu95_irq_init` calls `platform_get_irq` for every entry of `dpu_display_irq0[]` and `dpu_display_irq2[]`, which include the Sig and IdHash interrupts, so the DT must provide them | `P`dpu95-core.c:609-623; lists `P`dpu95.h:327-411; DT `NXP` imx95.dtsi:2655-2682 | read from source |
| Handlers | Chained handlers are installed only where `dpu95_display_irq0_handler[]` / `_irq2_handler[]` has an entry: DomainBlend shadow load, ExtDst0/1 shadow load, DISENGCFG shadow load / frame complete / seq complete. **No Sig or IdHash entry** | `P`dpu95-core.c:505-519, 738-766 | read from source |
| CRTC interrupts | Each CRTC requests DEC frame complete, DEC seq complete, DEC shadow load, DomainBlend shadow load, ExtDst content shadow load; nothing from Sig | `P`dpu95-crtc.c:579-619, 650-662 | read from source |
| Sig registers | No Sig unit in the unit tables (`dpu_all_units[]`: ConstFrame, DomainBlend, Dither, ExtDst, FetchEco, FrameGen, FetchLayer, FetchYUV, HScaler, LayerBlend, VScaler); no file in `P` contains "sig" register code or "crc" | `P`dpu95-core.c:287-313; search of `P` for `SIG`/`crc`/`signature` returns only the IRQ enum and lists | read from source (absence) |
| DRM CRC (debugfs `crtc-N/crc`) | No `set_crc_source` / `verify_crc_source` in `drivers/gpu/drm/imx/dpu95/`; the only CRC implementation under `drivers/gpu/drm/imx/` is the i.MX8 `dpu/dpu-crc.c` | search of `drivers/gpu/drm/imx/` | read from source (absence) |
| Mask at init | `dpu95_irq_hw_init` disables and clears all display interrupts, Sig included (except the `unused_irq` bits) | `P`dpu95-core.c:551-566 | read from source |

Conclusion: in the NXP 6.6 tree the Signature unit is **present in the DT and
interrupt numbering but unused**; Linux does not configure it and exposes no
CRC to userspace. The board runs the Toradex 6.6.157 tree
([imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md)); that tree's `dpu95`
directory was not re-read for this note, so the same conclusion for the board
kernel is *inferred*.

## 5. MCUX `dpu_1` (`MCUX`): what it offers

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Offsets | `DPU_ID_HASH0_OFFSET`, `DPU_SIG0_OFFSET`, `DPU_SIG1_OFFSET`, `DPU_SIG2_OFFSET` | `H`fsl_dpu.h:201-204 | read from source |
| Field helpers | `DPU_SIG_EVALUPPERLEFT_*`, `DPU_SIG0_EVALLOWERRIGHT_*`, `DPU_SIG_SHADOWLOAD_ShdLdReq_MASK`; in the C file `DPU_SIG_STATICCONTROL_ErrThres_SHIFT`, `_ErrThresReset_SHIFT`, `_ShdEn_MASK`, `DPU_SIG_PANICCOLOR_*`, `DPU_SIG_CONTINUOUSMODE_EnCont_MASK` | `H`fsl_dpu.h:222-227; `H`fsl_dpu.c:617-624 | read from source |
| Interrupt bit names | Sig0/1/2 shadow load, valid, error, cluster error, cluster match; IdHash0 | `H`fsl_dpu.h:420-432, 443-447 | read from source |
| API | **None.** `DPU_SIG_Type` (`H`fsl_dpu.c:428-460) and every `DPU_SIG_*` macro are referenced nowhere else in `fsl_dpu.c` or `fsl_dpu.h`; no `DPU_*Sig*` function is declared | search of `H` | read from source (absence) |
| Field placement mismatch | The C file puts `ErrThres` at bit 16 of `STATICCONTROL` (`H`fsl_dpu.c:617-618); the i.MX95 register map puts the error thresholds in a separate `ERRORTHRESHOLD` register at bits 0 and 16 (`R`:24958-24967). The C file's struct also gives windows 4-7 the full 16-register layout (section 3.2). These macros look written for a different DPU revision | as cited | read from source; "different revision" inferred |

The NXP MCUXpresso display examples for the Verdin iMX95 that
[imx95-mcux-display.md](imx95-mcux-display.md) lists were not re-read for
Sig use here; the `hal_nxp` copy has no example code.

## 6. Zephyr (`ZEPH`): does the driver expose any of this?

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Path built | ConstFrame0 + FetchYUV0 → LayerBlend1 → ExtDst0; DomainBlend0 initialised with `DPU_InitDomainBlend` (SW shadow token, `BLENDCONTROL = 0x10`) | `ZEPH` display_socionext_dpu.c:256-305; `H`fsl_dpu.c:2531-2544 | read from source |
| Interrupts | Enables only `kDPU_Group0ExtDst0ShadowLoadInterrupt`. The ISR reads group 0 pending flags, **clears all of them**, and acts only on ExtDst0 shadow load | display_socionext_dpu.c:197-207, 302 | read from source |
| FrameGen modes | `displayMode = kDPU_DisplayOnlyPrim` ("Only show the content stream in normal mode"); `displayModeInPanic` stays at the MCUX default `kDPU_DisplayTest` (white background with test pattern) | display_socionext_dpu.c:320-325; `H`fsl_dpu.c:2384-2405, 2442-2453; mode meaning `R`:23282-23289, 23307-23315 | read from source |
| Signature, IdHash, safety ConstFrame4 / ExtDst4 | Not referenced | search of display_socionext_dpu.c for `sig`, `crc`, `panic`, `safety`, `ConstFrame4`, `ExtDst4` | read from source (absence) |
| Display API | `include/zephyr/drivers/display.h` has no CRC or signature notion | search of the file for `crc`/`signature` | read from source (absence) |

Two consequences. First, if a Sig interrupt were enabled in group 0 by other
code, this ISR would clear it without acting on it. Second, the panic display
mode is left at "test pattern": if anything puts FrameGen0 into panic mode, the
screen would show the test pattern rather than a safe colour. What triggers
panic mode is not stated in the source (see 7.3). *inferred from the cited
code*

## 7. Safety stream, ConstFrame and the blend units

### 7.1 Content and safety pipelines

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Units | ConstFrame ids 0, 1, 4, 5 and ExtDst ids 0, 1, 4, 5. The driver calls ids 0/1 the "content stream" and ids 4/5 the "safety stream": `DPU95_SAFETY_STREAM_OFFSET` = 4, so stream *n*'s safety units are ConstFrame/ExtDst *n*+4 | `P`dpu95-core.c:81-85, 131-135; `P`dpu95.h:46; `P`dpu95-constframe.c:89-101; `P`dpu95-extdst.c:196-208 | read from source |
| Linux use | Only the `_cont_get` getters are called (`dpu95_crtc_get_resources`). `dpu95_cf_safe_get` and `dpu95_ed_safe_get` are defined and declared but **never called**. ExtDst4/5 are still given "allow all" domain masks and `MASTER` at init | `P`dpu95-crtc.c:524-536; `P`dpu95.h:489-491, 530; `P`dpu95-core.c:884-892 | read from source |
| LayerBlend inputs | ConstFrame4 and ConstFrame5 are valid LayerBlend primary inputs, so a safety pipeline can be blended the same way as a content pipeline | `P`dpu95-layerblend.c:69-75 | read from source |
| MCUX | `kDPU_ConstFrame4`, `kDPU_ExtDst4`, `kDPU_PipelineExtDst4` (and the stream-1 equivalents) exist as units, with ExtDst4/5 frame-complete and shadow-load interrupts | `H`fsl_dpu.h:286-295, 331-339 | read from source |
| ConstFrame registers | `FRAMEDIMENSIONS`, `CONSTANTCOLOR` (RGBA8888), `CONTROLTRIGGER`, `START`, `STATUS`; Linux only writes dimensions and black | `P`dpu95-constframe.c:14-28, 60-69 | read from source |

### 7.2 DomainBlend: where the two pipelines meet

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Modes | `MODECONTROL`: 0 = output is the primary input, 1 = the secondary input, 2 = blending, 3 = side by side | `R`:22472-22483; enum `P`dpu95.h:210-215 | read from source |
| Alpha mask | `ALPHACONTROL.AlphaMaskEnable` and `AlphaMaskMode` (for example "areas with primary input alpha > 128 will be mapped to 255"), plus `BLENDCONTROL` blend functions and a constant alpha | `R`:22486-22501; `P`dpu95-domainblend.c:27-37, 51-60 | read from source |
| Monitoring registers | `TIMEOUT_FEEDBACK`, `LOCKUP_CLEAR`, `DELAY_COUNTER_*`, `ERROR_COUNTER_PRIM/SEC` ("inactive clock cycles … till the synchronization loss"), `SOURCE_STATUS` ("source protocol error detection") | `P`dpu95-domainblend.c:39-49; `R`:22576, 22620-22652 | read from source |
| Linux use | `hw_init` sets `MODE_PRIMARY`, alpha mask off, `BLENDCONTROL` = secondary colour ONE, everything else ZERO. `dpu95_db_modecontrol` and the alpha-mask setters are exported but not called by any other file | `P`dpu95-domainblend.c:111-134, 154-164; search of `P` | read from source |
| Which input is which | Not stated. That the content ExtDst feeds the DomainBlend **primary** input is *inferred*: Linux shows content with `MODE_PRIMARY` and never routes a safety pipeline. The MCUX header says "safety stream is the primary input, content stream is the secondary input" of the FrameGen display mode (`H`fsl_dpu.h:726), yet both drivers display content with FrameGen mode "primary only" (`P`dpu95-crtc.c:196; `ZEPH` display_socionext_dpu.c:322). The comment and the code cannot both describe the i.MX95 datapath directly | as cited | read from source; resolution inferred / unknown |

### 7.3 FrameGen panic mode

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Registers | `FGINCTRL` (normal display mode) and `FGINCTRLPANIC` (display mode in panic), same seven modes: black, constant colour, primary only, secondary only, primary on top, secondary on top, test pattern; `FGCCR` constant colour (10 bits per channel) | `R`:23277-23325; `P`dpu95-framegen.c:63-73 | read from source |
| Linux | Normal `FG_DM_PRIM`, panic `FG_DM_CONSTCOL`, constant colour green; it also writes `FGPFIFOTRES = 0` with the comment "disable panic mechanism" | `P`dpu95-crtc.c:196-197; `P`dpu95-framegen.c:205-219 | read from source |
| Zephyr | Normal "primary only", panic "test pattern" (section 6) | as cited | read from source |
| Trigger | The only trigger the drivers name is the primary FIFO threshold (`FGPFIFOTRES`, "panic mechanism"). Whether a Sig window with `GlobalPanic` set also forces FrameGen panic mode, and what `LocalPanic` does with `PANICCOLOR`, is not described | `P`dpu95-framegen.c:205-206; `R`:1837, 25089-25095 | read from source; link between Sig and FrameGen panic **unknown** |

## 8. Use in M2

**Could an M7 overlay check its own pixels with the Signature unit?** In the
hardware, yes in principle. *inferred* A Sig unit on the M7's stream can put
up to 8 windows over the overlay's destination rectangles, tap the composed
output after the FrameGen (or after Dither, closest to the LDB), and compare
each window's R/G/B CRCs with reference values. A mismatch then raises SigN
`Error` and sets bits in `STATUS.Window_Error`. This checks the pixels as
**displayed after blending**, which is what an "is my overlay really on
screen" check needs. It does not check the framebuffer in memory. Three
limits follow from the source. *inferred*

1. The reference must be the CRC of the expected **blended** output in that
   window. For an opaque overlay that is a function of the overlay's own
   pixels only. For a translucent overlay it also depends on what lies
   underneath, which the M7 may not control. So use opaque, static regions
   (warning icons, telltales) for the check.
2. The CRC algorithm is not in the source, so the M7 cannot compute a
   reference from the pixel data. It would have to learn the reference: show a
   known-good frame once, read `CRC_R/G/B_WINDOWn`, and store the values.
3. Windows sit in display coordinates on one stream. Under the
   current ownership model Linux owns the whole DPU, and the M7 owns no stream
   ([imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md),
   [imx95-m2-blocker-report.md](imx95-m2-blocker-report.md)). The Sig units sit
   in the same DPU register window and power domain, so nothing here changes
   that blocker. The question of one stream per core belongs to the
   stream-split item.

**What a Zephyr driver would need to add** (*inferred*; none of it exists at
`v4.5.0` or in `hal_nxp` `a8b437ef`):

- A small Sig API in the driver, or a local helper, written against the
  i.MX95 register map (`R`), not against `DPU_SIG_Type` in `fsl_dpu.c`, whose
  window layout and threshold fields disagree with the map (sections 3.2, 5).
  Steps: unlock if locked; set `SRCSELECT`; set `STATICCONTROL.ShdEn` and
  `ShdLdSel = 1`, so windows latch with the frame; for each window write the
  corners, `REF_R/G/B` and `CONTROL` (`En | CRC`); set the error thresholds;
  then either `EnCont = 1` or a `SOFTWAREKICK` per check.
- Interrupt handling. Enable the SigN `Valid` and `Error` bits in the right
  group (Sig0 is group 0 bits 26-27; Sig2 error is group 1 bit 0; Sig1 is
  group 1 bits 17-18). Change the ISR so it no longer clears and drops every
  group-0 flag except ExtDst0 shadow load (`ZEPH`
  display_socionext_dpu.c:202-206). Read group 1 as well. Whether those groups
  reach the M7's single DPU interrupt line depends on the irqsteer routing in
  [imx95-m7-dpu-irq.md](imx95-m7-dpu-irq.md).
- A way to report results. Zephyr's display API has no CRC call, so this
  would be a driver-specific extension or a side API used by the M2 test app.
  The engine's backend contract
  ([imx95-m7-backend-contract.md](imx95-m7-backend-contract.md)) has no hook
  for it today.
- Set the panic display mode on purpose. Today Zephyr leaves it at "test
  pattern" (section 6). Constant colour, as Linux uses, is the safer default.
- Optionally, a safety pipeline: ConstFrame4 → LayerBlend → ExtDst4 into
  DomainBlend0, with `MODECONTROL`/`ALPHACONTROL` set so that the safety
  content wins in its area. Neither driver does this, and which DomainBlend
  input carries which pipeline is unresolved (7.2).

**What stays unknown without the reference manual:**

- The CRC polynomial, initial value, bit and pixel order, and whether the CRC
  covers 8 or 10 bits per channel at each tap. These decide whether a reference
  can be computed off-line or only learned.
- The exact frame position at which a window's CRC is final and `Valid`
  fires, relative to the FrameGen shadow load and the ExtDst shadow load
  (the "latch" this repository measures elsewhere). Nothing was measured.
- What `LocalPanic`, `GlobalPanic`, `PANICCOLOR`, `SkipWinEn`, `AlphaMask`,
  `AlphaInv` and `AlphaSel` do, and whether a Sig error can switch FrameGen
  into panic mode on its own, without software.
- What the clusters and IdHash0 check (IdHash0 has "Telltale mode" and "Icon
  Mode" in its register comments, `R`:1776-1778, which suggests an icon-hash
  check, *inferred*), and whether Sig0 and Sig2 differ in function.
- Which DomainBlend input is the safety pipeline and which the content
  pipeline, and how the FrameGen "secondary" input on the i.MX95 is fed.
- Whether the System Manager or the TRDC can give the Sig blocks to a
  different domain than the rest of the DPU. Every Sig block has its own
  `LOCKUNLOCK` privilege protection (3.1), but nothing in these sources says
  whether the SM can assign them separately.

A proposed M2 follow-up, for the planner and not part of this note: once an
M7 scanout exists, a host-built test app that sets one Sig0 window over a
static opaque rectangle, learns its CRC, and then reports `Valid`/`Error`
counts while the rectangle is unchanged and after one pixel is changed. That
would answer the timing and polynomial questions above on the board, with
dated board results.
