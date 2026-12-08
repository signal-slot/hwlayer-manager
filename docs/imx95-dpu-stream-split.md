# i.MX95: can the DPU's two display streams be split between Linux (A55) and Zephyr (M7)?

Date of this note: 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3), the "alongside Linux or instead of it" question of [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §4. This is a source reading. **No board was accessed for it, nothing was built or run, and no timing or hardware behaviour was measured.** Every hardware statement below is *not measured* unless it quotes a dated observation already recorded in this repository (the 2026-11-27 and 2026-11-28 snapshots under [imx95-zephyr/](imx95-zephyr/)).

The question: Linux on the A55 keeps one display output while Zephyr on the M7 drives the Verdin's LVDS panel on the other. Can the i.MX95 display controller (DPU, two display streams), the LDB/LVDS channels and the display pixel-link/CSR blocks be divided that way, or must one side own the DPU whole?

Tags:

- **read from source (S*n*)**: stated by the file named, at the pin in the source table, with line numbers as in that revision.
- **inferred**: concluded from what was read. No source says it.
- **observed (date)**: only where a dated observation already in the repository is quoted. This note adds none.

Earlier findings are cited, not repeated. The main ones are [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §1 and §4 (ownership), [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) (the shared plane pool and scalers), [imx95-m7-dpu-irq.md](imx95-m7-dpu-irq.md) (interrupt path), [imx95-display-power.md](imx95-display-power.md) and [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) (power and clocks under SCMI), [imx95-sm-display-lm.md](imx95-sm-display-lm.md) (the whole-display move to the M7) and [imx95-display-handover.md](imx95-display-handover.md) (hand-over routes).

## 1. Sources

| # | Repository | Pin | Files read for this note |
|---|---|---|---|
| S1 | NXP imx-sm, https://github.com/nxp-imx/imx-sm/tree/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec | commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec`. This is the `SRCREV` of NXP's 6.6.52-2.2.2 recipe, which [imx95-sm-display-lm.md](imx95-sm-display-lm.md) §1 pins; [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) S1 records tag `rel_imx_sm_2025q3` at the same commit | `devices/MIMX95/configtool/displaymix.cfg` (whole file, 73 lines); `sm/doc/config.md`, sections "Configtool Resources", RDC and SCMI; `configs/configtool.pl`, subroutine `get_trdc` (MBC block conversion). All fetched over HTTPS from `raw.githubusercontent.com/nxp-imx/imx-sm/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/...` on 2026-11-29. The `displaymix.cfg` line numbers were counted from the fetched text; `config.md` and `configtool.pl` are cited by section or subroutine name, because the fetch gave no line numbers |
| S2 | NXP linux-imx, https://github.com/nxp-imx/linux-imx/tree/lf-6.6.52-2.2.2 | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (peel recorded in [imx95-m7-memory-map.md](imx95-m7-memory-map.md) source L) | `drivers/gpu/drm/imx/dpu95/` (`dpu95-core.c`, `dpu95-drv.c`, `dpu95-crtc.c`, `dpu95-framegen.c`, `dpu95-blit.c`, `dpu95-kms.c`, `dpu95.h`, `dpu95-drv.h`); `drivers/gpu/drm/bridge/imx/imx95-ldb.c`, `imx95-pixel-link.c`, `imx95-pixel-interleaver.c`; `drivers/irqchip/irq-imx-irqsteer.c`; `arch/arm64/boot/dts/freescale/imx95.dtsi` |
| S3 | Zephyr, https://github.com/zephyrproject-rtos/zephyr/tree/v4.5.0 | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`, the tag `scripts/prepare-zephyr.sh` fetches (`ZEPHYR_TAG=v4.5.0`) | `drivers/display/display_socionext_dpu.c`; `soc/nxp/imx/imx9/imx95/m7/soc.c`; `dts/arm/nxp/imx/nxp_imx95_m7.dtsi` |
| S4 | Zephyr hal_nxp, https://github.com/zephyrproject-rtos/hal_nxp/tree/a8b437ef366ff9a6f9bee3377dc189c4d2623f5b | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`, the revision S3's `west.yml` names | `mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.c` |

The kernel version and why S2 is used:

- The board runs Toradex's 6.6.157-7.8.0 kernel. NXP publishes no `lf-6.6.157-*` tag, and the newest NXP `lf-6.6` tag is `lf-6.6.52-2.2.2` (recorded in [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md) from `git ls-remote`). Per the brief, S2 is that **nearest tag, not a match** for 6.6.157.
- **Compared with the board's kernel (2026-11-29).** The Toradex kernel commit the board's recipe names is `64f85d65c112c45ceb6c7e0566885afc62b1a551` (`git://git.toradex.com/linux-toradex.git`, per [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md)). It was fetched shallowly (`git fetch --depth 1 --filter=blob:none`), and each file S2 is cited for was compared with S2 byte for byte (read from source, both trees):
  - **Identical:** `dpu95-core.c`, `dpu95-drv.c`, `dpu95-crtc.c`, `dpu95-framegen.c`, `dpu95-blit.c`, `dpu95-extdst.c`, `dpu95.h`, `dpu95-drv.h`, `imx95-ldb.c`, `imx95-pixel-interleaver.c` and `irq-imx-irqsteer.c`. Their line numbers below hold for the board's kernel too.
  - **`dpu95-kms.c`:** one hunk (lines 556-563 at `64f85d65`). A bridge-attach failure with `-EPROBE_DEFER` is logged at debug level instead of as an error. No line cited below is affected.
  - **`imx95-pixel-link.c`:** `64f85d65` adds 31 lines to the probe-time port parsing (lines 125-175 there). They skip the port-3 LDB channel-1 endpoint when the panel on it is dual-link. The `CTRL` register macros and the `PL_ENABLE`/`PL_VALID` writes are unchanged. Cited lines after 124 sit 31 lines later at `64f85d65` (197 → 228).
  - **`imx95.dtsi`:** the hunks are outside the display mix (thermal zone names, two I3C nodes, `#address-cells` lines, an ADC). The display nodes cited are identical in content, but sit 43 lines later at `64f85d65` (for example `dpu` at 2647 instead of 2604, as [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) records).

  For this note, S2 therefore stands for the board's kernel (read from source). The DPU files' line numbers also agree with those [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) recorded.

How S2-S4 were read: from source trees already in this machine's dependency cache. S3 and S4 are git checkouts whose `HEAD` is the pinned commit. S2 is an extracted source tree of the tag, with no `.git`; its identity rests on two things. Its directory label and `Makefile` (`SUBLEVEL = 52`) say `lf-6.6.52-2.2.2`. And `dpu95-drv.c` (241 lines) and `imx95-ldb.c` (541 lines) have the line counts that [imx95-display-handover.md](imx95-display-handover.md) recorded for raw files fetched at that tag (inferred: the same tree).

Not read: Toradex's `verdin-imx95.cfg` of the `imx-sm-toradex` fork ([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) records it as unread), the i.MX95 reference manual, and the imx-sm C sources for TRDC programming.

Paths below: `P` = `drivers/gpu/drm/imx/dpu95/`, `B` = `drivers/gpu/drm/bridge/imx/`, `DTS` = `arch/arm64/boot/dts/freescale/imx95.dtsi` (all S2).

## 2. The display hardware, laid out by stream

### 2.1 Register map of the DPU

S2 puts every DPU unit in one 4 MiB window (`dpu: display-controller@4b400000`, `reg = <... 0x400000>`, `DTS`:2604-2606). The unit offsets inside it are in `P`dpu95-core.c:80-285 (read from source, S2). Grouped by stream:

| Region (offset from DPU base) | Units | Which stream | Basis |
|---|---|---|---|
| `+0x1000` (comctrl IRQ bank), `+0x2000` (domain-mask / static registers: `EXTDST0_DM` 0xc, `DISPLAY_STATIC` 0x1c with `PIPELINE_SYNC`, `EXTDST0_STATIC` 0x20, ...) | Common control | **Shared** | read from source (S2, `P`dpu95-core.c:1031-1037; `P`dpu95.h:31-40) |
| `+0xa0000`-`+0xc0000` | Blit units FetchEco9, HScaler9, VScaler9 | **Shared** (blit engine) | read from source (S2, `P`dpu95-core.c:149-153, 217-220, 255-258) |
| `+0xf0000`-`+0x160000` | ConstFrame 0/1/4/5, ExtDst 0/1/4/5 (and their `+0x1000` PixEngCfg) | Per stream: CF0/ED0 serve stream 0, CF1/ED1 serve stream 1 | read from source (S2, `P`dpu95-core.c:81-85, 131-135); stream assignment from `P`dpu95-kms.c per [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) row "Stage and blend assignment" |
| `+0x170000`-`+0x1c0000` | LayerBlend 1-6 | **Shared pool**: stream 0 takes them from the bottom, stream 1 from the top | read from source (S2, `P`dpu95-core.c:234-241); pool use from [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) |
| `+0x1d0000`-`+0x250000` | FetchLayer 0/1, FetchYUV 0-3, FetchEco 0-2 | **Shared pool** (`fu_list`) | read from source (S2, `P`dpu95-core.c:182-203, 1001-1007) |
| `+0x270000`, `+0x280000` | HScaler4, VScaler4 (the only display scalers) | **Shared**, one user at a time | read from source (S2, `P`dpu95-core.c:217-258); sharing rule from [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) row "Scalers: sharing" |
| `+0x2a0000`-`+0x310000` | DomainBlend0, FrameGen0, Dither0 | Stream 0 | read from source (S2, `P`dpu95-core.c:99-116, 167-169) |
| `+0x320000`-`+0x370000` | DomainBlend1, FrameGen1, Dither1 | Stream 1 | same lines |
| `+0x381000` / `+0x3a1000` | Display IRQ bank 0 / bank 2 | Stream 0 / stream 1 | read from source (S2, `P`dpu95-core.c:1039-1045) |

Outside the DPU window, the display mix holds these (read from source, S2):

| Block | Contents | Shared? | Basis |
|---|---|---|---|
| `dispmix_csr` (`syscon@4b010000`, 64 KiB) | Pixel link `CTRL` (offset 8, `PL_ENABLE(n)`/`PL_VALID(n)` for both streams in one word); `CLOCK_CTRL` (`DSIP_CLK_SEL(fg)` per FrameGen in one register); `QOS_SETTING`; the pixel interleaver's global `PIXEL_INTERLEAVER_CTRL` (offset 4, `MODE`, `DISP_IN_SEL`) | **Shared** registers | `DTS`:2350-2369; `B`imx95-pixel-link.c:19-21, 68-79, 197; `P`dpu95-framegen.c:224-225; `P`dpu95-core.c:906-908; `B`imx95-pixel-interleaver.c:23-25, 138-149, 240 |
| `pixel_interleaver` (`bridge@4b0d0000`, 128 KiB) | Per-channel registers `CTRL(n)`, `SWRST(n)`, `IE(n)`, `IS(n)`, `ICTRL(n)` at `0x10000 * n` | Per channel | `DTS`:2546-2554; `B`imx95-pixel-interleaver.c:27-43 |
| `lvds_csr` (`syscon@4b0c0000`, 64 KiB) | The LDB (`ldb@4`, one control word for both channels: `LDB_CH0/CH1_MODE_EN`, `LDB_DI0/DI1_*_POL`, `LDB_VSYNC_ADJ_EN`), `LVDS_PHY_CLK_CTRL` at 0, both LVDS PHYs (`phy@8`, `phy@c`), and the DI0/DI1/CH0/CH1 clock gates | **Shared** block, shared control word | `DTS`:2447-2475, 2511-2539; `B`imx95-ldb.c:27-32, 104-127, 152-160 |
| `displaymix_irqsteer` (`interrupt-controller@4b0b0000`) | 512 inputs, eight output lines (GIC SPI 214-219 and two reserved), one `CHANCTRL` channel bit (`fsl,channel = <0>`) | **Shared** block | `DTS`:2426-2440 |
| Routing | Stream *n* → pixel interleaver channel *n* → pixel link *n* → MIPI DSI **or** LDB channel *n* | per stream | `DTS`, `dispmix_csr` ports (2366-2425 region) and [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) row "CRTC to LDB channel" |

So the Verdin's LVDS panel on LDB channel 0 (observed 2026-11-27, [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §3) can only be fed by **stream 0**. In a split, the M7 would take stream 0 and Linux stream 1, and Linux's output would be either LDB channel 1 or MIPI DSI. That much is read from source (S2, routing). Whether the Mallow carrier wires either of them to a connector is not established by the sources of this note.

### 2.2 (a) What the two streams share

| Shared unit | Why it cannot simply be divided | Tag |
|---|---|---|
| **DPU register window** | One 4 MiB window. Per-stream units (FrameGen, DomainBlend, Dither, ExtDst, ConstFrame, IRQ banks) sit at separate offsets. The common control block (`+0x1000`/`+0x2000`), the LayerBlend chain, the fetch-unit pool and the display scalers are used by both streams | read from source (S2, §2.1) |
| **Interrupts, DPU side** | One comctrl bank for the blit engine and the command sequencer. Stream 0 and stream 1 each have their own display bank (`+0x381000`, `+0x3a1000`) | read from source (S2, `P`dpu95-core.c:1031-1045) |
| **Interrupts, IRQSTEER side** | One display IRQSTEER block with one channel bit. Its stream-0 inputs (64-106) and stream-1 inputs (192-226) fall in different mask registers and different output groups (group 1 → SPI 215, group 3 → SPI 217). `CHANCTRL`, the eight output lines and the register block are common | read from source (S2, `DTS`:2426-2440, 2607-2629; input groups as derived in [imx95-m7-dpu-irq.md](imx95-m7-dpu-irq.md) §2.1); that each output line reaches both the GIC and the M7 NVIC is inferred there (§4 finding 2) and not settled here |
| **Clocks** | `DISPAXI`, `DISPAPB`, `DISPOCRAM` feed the whole DPU (one set in the DT node). The LVDS pixel clock is one `ldb_pll_pixel` (÷7 of `LDBPLL`) for both LDB channels, so both LVDS streams run off one PLL rate. Each FrameGen picks its source with its own bit of the shared `CLOCK_CTRL` register: CCM (`DISP1PIX`, the DSI path) or `LVDS_PLL_7(fg)` | read from source (S2, `DTS`:2716-2722; `P`dpu95-framegen.c:221-228, 339-352). Who may set those clocks under SCMI is in [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) and [imx95-display-clocks.md](imx95-display-clocks.md) |
| **Power domain** | One `IMX95_PD_DISPLAY` for the DPU, `dispmix_csr`, `lvds_csr` and the IRQSTEER. Every DISPLAYMIX resource in S1 names `PD_DISPLAY` | read from source (S2, `DTS`:2357, 2437, 2454, 2723; S1 `displaymix.cfg`:39-66). Vote aggregation across LMs is in [imx95-display-power.md](imx95-display-power.md) §4 |
| **Blit engine** | Its units (FetchEco9, HScaler9, VScaler9) sit in the pixel-engine range, its interrupts are the comctrl SW0-3 lines, and Linux maps the **whole** 4 MiB window for it (`devm_ioremap(dpu->dev, dpu_base, 4096*SZ_1K)`) | read from source (S2, `P`dpu95-blit.c:385, 403-409, 423-436). On 2026-11-28 the four `blit_ctrl` comctrl IRQs had counts of 14-15 under Linux, so Linux used the blit engine in that boot (observed 2026-11-28, [observed-2026-11-28.txt](imx95-zephyr/observed-2026-11-28.txt) lines 90-93) |
| **Fetch units, LayerBlends, scalers** | One pool for both CRTCs: 6 hardware planes, 4 FetchYUV, 2 FetchLayer, 6 LayerBlends, one HScaler4 and one VScaler4. A unit bound to the other stream is not migrated | read from source; recorded at `64f85d65` in [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) (rows "Hardware behind planes", "Scalers: sharing", "Modeset-dependent behaviour"), and the same unit tables are at S2 `P`dpu95-core.c:182-258 |
| **Fetch-unit bus masters** | Each fetch unit and the blit engine is its own TRDC bus-master entry (`MDAC_D0`..`D6`), with `MDAC_D7` for `DC`. Memory **reads** could therefore be assigned per fetch unit | read from source (S1, `displaymix.cfg`:40, 52-58); per-unit DID use is inferred |
| **LDB / LVDS** | One control word (`ldb_ctrl`) holds both channels' mode and polarity bits. `LVDS_PHY_CLK_CTRL` and both PHYs sit in the same 64 KiB `lvds_csr`. Linux's runtime resume writes 0 to the whole control word | read from source (S2, `B`imx95-ldb.c:104-127, 152-160, 505-512) |

## 3. (b) Can the System Manager assign the DPU at finer than whole-block granularity?

### 3.1 How SM resources map onto TRDC blocks

| Finding | Tag |
|---|---|
| An LM cfg gives resources by **name**. The names and their TRDC slots are defined per mix in `devices/MIMX95/configtool/*.cfg`. There is no separate TRDC file for the display; `TRDC_CONFIG_D ndid=16, nmstr=8, nmrc=0, nmbc=1` sets up the display TRDC with one MBC and no MRC | read from source (S1, `displaymix.cfg`:72-73; directory listing at the pin) |
| `MBC_am=s.b`: TRDC *a*, MBC instance *m*, memory *s*, block *b* (a range b1-b2 is allowed). In `get_trdc`, a byte range becomes blocks: `first = (begin - base) / blksize` | read from source (S1, `config.md` "Configtool Resources"; `configtool.pl` `get_trdc`) |
| None of the display entries gives `blksize`, so the files read state no block size | read from source (S1, `displaymix.cfg`) |
| The block size is **64 KiB**, and memories 2/3 cover the DPU window from `0x4b400000` while memories 0/1 cover the display-mix CSRs from `0x4b000000`. This fits every offset in §2.1: block 42 × 64 KiB = `+0x2a0000` = DomainBlend0, block 56 = `+0x380000` = the Zephyr ISR base, MEM0 block 1 = `dispmix_csr`, block 11 = IRQSTEER, block 12 = `lvds_csr`, blocks 13/14 = the two pixel-interleaver channels | **inferred** (fits all addresses checked; not stated in S1) |
| Each resource lists the same block in two memories (0 and 1, or 2 and 3). Why is not stated in the files read | read from source (S1) for the listing; the meaning is unknown |

### 3.2 The display resources as defined, `displaymix.cfg` at S1

| Resource | MBC blocks (S1 line) | What it covers (from §2.1, inferred mapping) | Per stream? |
|---|---|---|---|
| `DC_INT_CTL` | 2.0 / 3.0 (:42) | DPU `+0x0`-`+0xffff`: comctrl IRQ bank, domain-mask / static registers | No |
| `DC_CMDSEQ` | 2.1 / 3.1 (:43) | command sequencer | No (blit) |
| `DC_XPC` | 2.2 / 3.2 (:44) | not identified | — |
| `DC_BLITINT` | 2.3 / 3.3 (:45) | blit interrupt block | No (blit) |
| `DC_PIXENGINE` | 2.4-41 / 3.4-41 (:46) | `+0x40000`-`+0x29ffff`: **all** fetch units, LayerBlends, ExtDst/ConstFrame of both streams, the display and blit scalers | **No: one resource for both streams** |
| `DC_DISPENG` | 2.42-55 / 3.42-55 (:47) | `+0x2a0000`-`+0x37ffff`: DomainBlend/FrameGen/Dither of **both** streams | **No** |
| `DC_DISPENG_INT` | 2.56-63 / 3.56-63 (:48) | `+0x380000`-`+0x3fffff`: **both** display IRQ banks | **No** |
| `DC0` | 0.13 / 1.13 (:49) | pixel interleaver channel 0 | Yes (stream 0) |
| `DC1` | 0.14 / 1.14, 0.48 / 1.48 (:50-51) | pixel interleaver channel 1, plus one block not identified | Yes (stream 1) |
| `DC` | 0.7-11 / 1.7-11, 0.15 / 1.15, `MDAC_D7`, `PD_CAMERA` (:39-41) | includes the display IRQSTEER (block 11); the other blocks are not identified | No |
| `DC_FL0/1`, `DC_YUV0-3`, `DC_2DBLIT` | `MDAC_D0`-`D6` only (:52-58) | the fetch units' and the blit engine's **bus-master** settings; their registers are inside `DC_PIXENGINE` | per unit (memory reads only) |
| `BLK_CTRL_DISPLAYMIX` | 0.1 / 1.1 (:60) | `dispmix_csr`: pixel link, `CLOCK_CTRL`, QoS, interleaver mode | No |
| `LVDS` | 0.12 / 1.12, 0.16 / 1.16 (:64-65) | `lvds_csr` (LDB control, both PHYs) plus one block not identified | No |

(The MBC numbers are read from source, S1. The "covers" column is **inferred** from §3.1.)

### 3.3 Answer to (b)

- **At the level of SM resources, no.** The stock definitions put both streams' display engines in `DC_DISPENG`, both IRQ banks in `DC_DISPENG_INT` and the whole pixel engine in `DC_PIXENGINE`. The only per-stream resources are `DC0`/`DC1` (the interleaver channels) and the per-fetch-unit bus-master entries. In NXP's `mx95evk` all of them go to AP-NS together ([imx95-sm-display-lm.md](imx95-sm-display-lm.md) §2, line 52). (Read from source, S1.)
- **At the level of the MBC hardware, the block grid is probably fine enough** (inferred, from the 64 KiB inference of §3.1):
  - FrameGen0/DomainBlend0/Dither0 sit in blocks 42-49 and their stream-1 twins in blocks 50-55. IRQ bank 0 is in block 56 and bank 2 in block 58. Each fetch unit, LayerBlend, ExtDst and ConstFrame has a block of its own.
  - A new definition such as `DC_DISPENG0: MBC_D0=2.42-49 ...` and `DC_DISPENG1: MBC_D0=2.50-55 ...` could therefore be written, along with per-unit pixel-engine resources.
  - That is a change to `devices/MIMX95/configtool/displaymix.cfg` in the SM **source**, not to a board cfg. Whether an LM section may name raw `MBC_` entries without a resource definition is not established by the parts of `config.md` read.
- **Some blocks stay shared whatever the definitions say:** `DC_INT_CTL` (block 0 of the DPU window), `BLK_CTRL_DISPLAYMIX`, `LVDS` (one control word for both channels), the IRQSTEER inside `DC`, `PD_DISPLAY`, the LDB PLL and the DISP AXI/APB/OCRAM clocks. Per `config.md`, RDC permissions are kept per DID ("each LM must list what that DID should be able to access"), and the text read does not forbid two LMs listing the same block. Two LMs could therefore both be given access to these blocks (inferred). But `config.md` also says the configtool and the SM "do not prevent violating the isolation" (quoted in [imx95-display-power.md](imx95-display-power.md) §4). Nothing in the SM arbitrates concurrent read-modify-write cycles from two cores on one register (inferred).
- **For the SCMI side**, [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) already records that `LDB_PLL` is held `EXCLUSIVE` by a single agent and that two writers on one PLL are not arbitrated. [imx95-display-power.md](imx95-display-power.md) records that power votes aggregate. So a split could keep `PD_DISPLAY` on from both sides, but only one LM may set the LDB PLL rate. Both LVDS channels run from that one rate (§2.2).

## 4. (c) What the Linux 6.6 dpu95 driver assumes

All read from source (S2) unless tagged otherwise. [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) already covers the plane pool at `64f85d65`.

| Assumption | Where | Effect on a split |
|---|---|---|
| Two CRTCs are always created, and `drm_vblank_init(drm, DPU95_CRTCS)` covers both. A CRTC with no bridge node gets no encoder or connector, but its CRTC object, primary plane and units still exist | `P`dpu95-drv.h:17-19; `P`dpu95-kms.c:599, 624 | No DT switch or module option hands one stream to another core (inferred from the absence of any) |
| Probe maps the common control (`+0x1000`, `+0x2000`) and **both** display IRQ banks (`+0x381000`, `+0x3a1000`), and requests every DT interrupt of both streams, each with a chained handler | `P`dpu95-core.c:1031-1045, 589-765 | Linux claims stream 0's IRQSTEER inputs even when stream 0 has no encoder. On 2026-11-28 the `DPU DISP IRQ2` (stream 1) handlers were registered with zero counts while `DPU DISP IRQ0` counted (observed 2026-11-28, [observed-2026-11-28.txt](imx95-zephyr/observed-2026-11-28.txt) lines 80-89). Setting a chained handler also unmasks that IRQSTEER input (inferred from the generic IRQ core, which was not read) |
| Runtime resume clears all interrupt enables and pending bits in the comctrl bank **and both display banks** (`dpu95_irq_hw_init`). It then runs `dpu95_submodules_hw_init`, which sets `ALLOW_ALL` and `MASTER` for ExtDst 0, 1, 4 and 5 and re-initialises **every** unit of both streams (FrameGen sync off, ExtDst source none, ...). Runtime suspend gates the shared AXI/APB/OCRAM clocks | `P`dpu95-drv.c:121-139, 141-188 (177, 179); `P`dpu95-core.c:553-566, 869-900; `P`dpu95-framegen.c:373-379; `P`dpu95-extdst.c:210-222 | Each Linux power cycle of the DPU would reset the M7's stream and remove the clocks under it. [imx95-display-power.md](imx95-display-power.md) §7 reaches the same conclusion for a vote-based hand-over |
| A modeset on **either** CRTC clears the shared `DISPLAY_STATIC` `PIPELINE_SYNC` bit and writes that FrameGen's bit of the shared `CLOCK_CTRL` | `P`dpu95-crtc.c:193; `P`dpu95-core.c:340-343; `P`dpu95-framegen.c:224-225 | Shared registers written with no cross-core lock (inferred) |
| The atomic check pulls CRTCs that are not in the state into the plane allocation ("prone to put"). Fetch units, LayerBlends and scalers are allocated first-fit from the shared pool, with stream 1 taking LayerBlends from the top | `P`dpu95-kms.c:281-299, 404-444; pool rules in [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) | Linux would allocate units the M7 is using. No reserved-unit mask exists (inferred from the absence of one) |
| The blit engine maps the whole 4 MiB window and uses the comctrl SW interrupts | `P`dpu95-blit.c:403-409, 423-436 | Any per-block split must leave the blit blocks and `DC_INT_CTL` with Linux, or remove the blit engine |
| LDB: one cached `ldb_ctrl` for both channels; enable/disable of one channel rewrites the shared word; runtime resume writes `0` to it | `B`imx95-ldb.c:104-127, 152-160, 505-512 | Linux disables the M7's LDB channel whenever its LDB device resumes |
| Pixel link and interleaver: per-stream bits, but in shared registers of `dispmix_csr` (read-modify-write through `regmap`). The interleaver mode write is global (`PIXEL_INTERLEAVER_CTRL` = 0 for bypass) | `B`imx95-pixel-link.c:68-79; `B`imx95-pixel-interleaver.c:138-149 | The read-modify-write is safe only against other Linux writers, which `regmap` serialises (inferred) |
| IRQSTEER: mask updates are read-modify-write under a Linux spinlock. Runtime suspend saves all 16 mask registers, and resume writes `CHANCTRL` = `BIT(channel)` and restores **all** of them. The chained handler on each output line dispatches every set status bit | `drivers/irqchip/irq-imx-irqsteer.c`:86-112, 163-195, 318-335 | A Linux resume rewrites the M7's mask bits with Linux's snapshot. If the output lines reach both cores, M7-enabled stream-0 events also enter Linux's handler (inferred) |

Conclusion for (c): the 6.6 driver stack assumes it owns the whole DPU, both IRQ banks, the IRQSTEER, the LDB control word and the shared CSRs. The DT can leave a stream without an output, but cannot stop the driver from touching that stream's units (read from source for the code paths; inferred for "no option exists").

## 5. (d) What Zephyr's `display_socionext_dpu.c` at v4.5.0 assumes

All read from source (S3, S4).

| Assumption | Where | Effect on a split |
|---|---|---|
| The DT node gives `reg = <0x4b400000 0x1000>`, but the ISR reads status through a hard-coded `APP_DPU_DC` = `0x4B780000`, which is `+0x380000` in the DPU window (`DC_DISPENG_INT`). Only `kDPU_Group0ExtDst0ShadowLoadInterrupt` is enabled | `drivers/display/display_socionext_dpu.c`:17, 202-204, 302; `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`:1054-1060 | Stream-0 events only. The register-layout question is open in [imx95-m7-dpu-irq.md](imx95-m7-dpu-irq.md) §2.3 |
| Init calls `DPU_Init` (sets the domain-mask enable for Store9 and ExtDst 0, 4, 1, 5) and then `DPU_PreparePathConfig`. That function **turns off shadow load for the Store9, ExtDst0, ExtDst1, ExtDst4 and ExtDst5 pipelines and sets the source of every pixel-engine unit to none**, including ExtDst1, all LayerBlends, every FetchYUV, the blit units and HScaler4/VScaler4 | `display_socionext_dpu.c`:256-257; `fsl_dpu.c`:1074-1095, 1139-1175 (S4) | Starting this driver tears down whatever Linux runs on stream 1. It is written for a DPU it owns whole |
| It then builds ConstFrame0 + FetchYUV0 → LayerBlend1 → ExtDst0, DomainBlend0, FrameGen/display 0, and starts display 0 | `display_socionext_dpu.c`:260-327, 120 | Uses only stream-0 units, but picks LayerBlend1 and FetchYUV0, which Linux's pool also hands out (S2 pool order, [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) row "Fetch unit order") |
| The SoC init (only with `CONFIG_MIPI_DSI_NXP_DWC`) powers `PD_DISPLAY` and `PD_CAMERA` over SCMI, writes `DPU_IRQSTEER->CHN_MASK[13] = 0x10249U` as a **plain store**, and writes `PIXEL_LINK_CTRL` = PL0 enable and valid as a **plain store**, which clears the PL1 bits. It then sets VIDEO PLL1 and `DISP1PIX` | `soc/nxp/imx/imx9/imx95/m7/soc.c`:223-274 and following | The pixel-link store disables stream 1's pixel link (inferred from the register layout in `B`imx95-pixel-link.c:19-21). By the reversed index of [imx95-m7-dpu-irq.md](imx95-m7-dpu-irq.md) §1, finding 4, mask register 13 covers inputs 64-95, so the mask store is stream-0 only (inferred) |
| No stop, no PM, no locking against another master | whole driver, per [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §5 | — |

Conclusion for (d): the pinned Zephyr driver and HAL assume they own the whole DPU and its CSRs (read from source). The stream-0 pipeline it builds would fit a split, but its init path does not (inferred).

## 6. (e) Verdict

**Split possible only with the changes listed below. Not possible with the software at the pins read, and not a route M2 can take on the shared board.** (Inferred from §2-§5.)

Evidence, in short:

1. Several DPU units are separate per stream and have their own 64 KiB register blocks: FrameGen, DomainBlend, Dither, ExtDst/ConstFrame, the display IRQ banks, the interleaver channels and the LDB channel PHYs. The fetch units also have separate bus-master entries. (Read from source, S1 and S2; the block mapping is inferred, §3.1.)
2. Stock SM resource definitions do not split them. `DC_PIXENGINE`, `DC_DISPENG` and `DC_DISPENG_INT` each span both streams. (Read from source, S1, §3.2.)
3. Some state is shared by design:
   - the common control block, the LayerBlend chain, the fetch-unit pool and the only display scalers;
   - the blit engine;
   - the `dispmix_csr` registers (pixel link, `CLOCK_CTRL`, QoS, interleaver mode);
   - the LDB control word and `lvds_csr`;
   - the display IRQSTEER;
   - `PD_DISPLAY`, the LDB PLL and the DISP AXI/APB/OCRAM clocks.

   Neither the TRDC nor the SM arbitrates two cores writing these. (Read from source for the layout; inferred for the arbitration.)
4. The Linux dpu95, LDB and IRQSTEER drivers re-initialise or rewrite all of that state on probe, on runtime resume and on modesets, for both streams. (Read from source, S2, §4.)
5. The Zephyr driver's init clears the pixel-engine paths of both streams, and its SoC init overwrites the pixel-link register. (Read from source, S3 and S4, §5.)

What a split would need, all of it (inferred):

| # | Change | Where | Allowed on the shared board? |
|---|---|---|---|
| X1 | New SM resource definitions per stream (`DC_DISPENG0/1`, `DC_DISPENG_INT0/1`, per-unit pixel-engine resources), a Verdin cfg that gives stream 0's set, `DC0` and LDB channel 0 to LM1 and stream 1's set, `DC1` and DSI or LDB channel 1 to LM2, and grants both LMs the shared blocks (`DC_INT_CTL`, `BLK_CTRL_DISPLAYMIX`, `LVDS`, the IRQSTEER blocks of `DC`) | imx-sm source, rebuilt SM, new boot container | **No**: boot-container write ([imx95-sm-display-lm.md](imx95-sm-display-lm.md) §6; `docs/imx95-board.md`) |
| X2 | Linux dpu95: a stream mask from DT so that probe, `dpu95_irq_hw_init`, `dpu95_submodules_hw_init`, the plane pool, `PIPELINE_SYNC` and `CLOCK_CTRL` writes touch only Linux's stream and a fixed subset of fetch units and LayerBlends; no use of HScaler4/VScaler4 unless granted; the blit engine either kept by Linux with the comctrl block or disabled | kernel patch, new kernel | **No**: kernel/rootfs change |
| X3 | Linux LDB: per-channel read-modify-write of `ldb_ctrl` and no reset to 0 on resume. Linux IRQSTEER: do not restore other masters' mask bits, and do not take the output line(s) the M7 uses | kernel patch | **No** |
| X4 | Zephyr: a DPU driver that skips `DPU_PreparePathConfig` over all units and initialises only stream 0's units; read-modify-write of `PIXEL_LINK_CTRL`; IRQSTEER handling that leaves the other stream's masks and `CHANCTRL` alone; SCMI power vote rather than ownership | out-of-tree Zephyr driver | Yes (host build); running it needs X1-X3 |
| X5 | A cross-core protocol for every shared register written by both sides (`dispmix_csr`, `lvds_csr`, the IRQSTEER, the `DC_INT_CTL` statics), for example Linux doing those writes on the M7's behalf over rpmsg, and an agreed LDB PLL rate set by one LM for both LVDS channels | design + both sides | design only |
| X6 | Memory: the M7's fetch unit(s) given the M7's DID through their `MDAC` entries, and a scanout carve-out outside Linux's CMA | SM cfg + Linux DT | **No** (as X1); see [imx95-m7-fb-memory.md](imx95-m7-fb-memory.md) |

Because X1-X3 and X6 each need a boot-container, kernel or rootfs change, they meet the same board-rule blocker as the whole-display move in [imx95-sm-display-lm.md](imx95-sm-display-lm.md) §6 and [imx95-m2-blocker-report.md](imx95-m2-blocker-report.md). The split is a larger change than handing the DPU over whole: whole hand-over needs no Linux driver patch (only disabled DT nodes), the split does (inferred). So the split brings no M2 gain on this farm's board.

### 6.1 M2 items this implies

Proposals for the planner. None was started by this item.

1. **Record the verdict in the blocker report.** Add a row "stream split between A55 and M7" to [imx95-m2-blocker-report.md](imx95-m2-blocker-report.md) citing this note: not possible with the shipped software; possible only with X1-X6; blocked by the same board rules.
2. **MBC block size: unresolved from source (checked 2026-12-01).** The imx-sm tree at S1 (commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec`, fetched as `https://codeload.github.com/nxp-imx/imx-sm/tar.gz/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec`) does **not** state 64 KiB for the display TRDC. **Read from source:** `configs/configtool.pl` (`get_trdc`) computes `first = (begin - base) / blksize` only for MBC entries written with explicit `origin`, `nblks` and `blksize`; pre-resolved entries with a `.` index never reach that conversion. The `blksize=` values in the whole tree are 4K, 8K and 16K, all in other mixes (`devices/MIMX95/configtool/aonmix.cfg`, `nocmix.cfg`; `devices/simu/configtool/device.cfg`; MIMX94 files). `devices/MIMX95/configtool/displaymix.cfg` gives the display MBC only as pre-resolved indices (`MBC_D0=2.42-55`, ...), with no `blksize`, and `TRDC_CONFIG_D ndid=16, nmstr=8, nmrc=0, nmbc=1` (line 72) gives no block size either. On the C side the display TRDC is only the instance index `DEV_SM_TRDC_D 6U` (`devices/MIMX95/sm/dev_sm_rdc.h:69`), loaded by `DEV_SM_RdcLoad` from the generated config (`devices/MIMX95/sm/dev_sm_config.c:218`); no block size. A search of the tree for the display TRDC base found nothing. So the 64 KiB figure of §3.1 stays **inferred** (it fits every offset in §2.1) and now also has no contradicting source. It can be settled only from the i.MX95 reference manual (TRDC chapter), which is not in the repository or fetched here. Consequence for X1 unchanged: expressibility rests on that inference.
3. **Toradex `verdin-imx95.cfg`: read and recorded; narrowed (2026-12-08).** [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9 and [imx95-verdin-sm-owners.md](imx95-verdin-sm-owners.md) record a read of `configs/verdin-imx95.cfg` (1025 lines) at Toradex `imx-sm-toradex` commit `9e5555333eb27c75dc670945443a13dfc2760f16` (`https://git.toradex.com/imx-sm-toradex.git`; the `SRCREV` of the recipe, an ancestor of `main` `3aa8a77a15d66701df5962e883b77ddd1db8c215`). **Read from source (as recorded there, not re-read here):** the file gives the whole display pipeline to one logical machine, LM2 "AP", agent AP-NS (Linux): `DC`, `DC0`, `DC1` and the 14 `DC_*` sub-blocks all `OWNER` (lines 614-630), `BLK_CTRL_DISPLAYMIX OWNER` (596), `LVDS OWNER` (791), `MIPI_DSI`/`MIPI_PHY OWNER` (794, 795), the pixel clocks `CLOCK_DISP1PIX`-`DISP3PIX` and `LDB_PLL` at `ALL` (570-572, 584) and `VIDEO_PLL1 OWNER` (879). `PD_DISPLAY` and `PERF_DISP` have no line; they are bundled into those resources by `displaymix.cfg`. The display bus clocks stay with LM0 (SM). LM1 "M7" has no display, pixel, LDB, DSI, DISPLAYMIX or display power-domain entry (none in lines 334-428). Toradex's changes against its own `mx95evk.cfg` touch no `DC*`, `LVDS`, `MIPI_*`, `BLK_CTRL_DISPLAYMIX`, clock or PLL line, and the script output for the two files is identical, as is NXP's `mx95evk.cfg` at S1 for the watched rows (sm-owners §4). **What this settles:** no `DC*`, `LVDS` or `BLK_CTRL_DISPLAYMIX` line differs from NXP's, so the SM configuration gives the M7 no stream-0 or stream-1 resource. The cfg has no per-stream entry, since the DPU is assigned as `DC`, `DC0`, `DC1` and sub-blocks to one LM. A stream split therefore cannot be expressed by moving cfg lines for stream 0 alone without the changes X1-X6 describe, and the shipped SM gives the M7 nothing to split. **Diffed (read from source, 2026-12-08):** `devices/MIMX95/configtool/displaymix.cfg` fetched from NXP `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` (`https://raw.githubusercontent.com/nxp-imx/imx-sm/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/devices/MIMX95/configtool/displaymix.cfg`) and from Toradex `imx-sm-toradex` `9e5555333eb27c75dc670945443a13dfc2760f16` (`git fetch --depth 1 https://git.toradex.com/imx-sm-toradex.git 9e5555333eb27c75dc670945443a13dfc2760f16` over HTTPS; the cgit `plain` URL answered with an Anubis bot-check page, not the file; `FETCH_HEAD` confirmed equal to the full SHA), both into a scratch directory outside the repository. **The two files are byte-identical** (`diff` empty, same SHA-256; 74 newline-terminated lines each), so the Toradex fork changes no `DC*`, `LVDS`, `BLK_CTRL_DISPLAYMIX`, `TCU_D`, `GPV_DISPLAY` or TRDC-D line, and the DC/LVDS MBC block indices and `TRDC_CONFIG_D ndid=16, nmstr=8, nmrc=0, nmbc=1` (line 72) are NXP's. The only difference found in the neighbouring files is in `devices/MIMX95/configtool/device.cfg`, which the fork also includes in the same order (`include cameramix.cfg` line 37, `include displaymix.cfg` line 41): four lines (68, 98, 128, 155) add a `name="ELE"`, `"MTR"`, `"Test"` or `"Debug"` to the `DOM0`, `DOM1`, `DOM8` and `DOM9` TRDC domain declarations. These are naming only and touch no display, DSI or LVDS resource. **Where `MIPI_DSI` and `MIPI_PHY` are defined:** in `devices/MIMX95/configtool/cameramix.cfg`, not in `displaymix.cfg`: `MIPI_DSI: PD_CAMERA, MBC_C0=0.15-16` at line 56 and `MIPI_PHY: PD_CAMERA, CLK_MIPIPHYCFG, CLK_MIPIPHYPLLBYPASS CLK_MIPIPHYPLLREF, CLK_MIPITESTBYTE, MBC_C0=0.18` at lines 57-58, identical in NXP `af1e3702` and Toradex `9e555533` (`diff` empty; 83 lines each). So DSI sits behind the **camera** power domain `PD_CAMERA` and the camera TRDC (`MBC_C0`, not the display TRDC `MBC_D0`), which is a different block from the DPU. (The `DC` entry at `displaymix.cfg` lines 39-41 also lists `PD_CAMERA`.) **What this settles:** parts (a) and (b) of the former open list are closed. **What stays open:** (c) whether the SM inside the board's 7.8.0 image is built from `9e555333` is **inferred**, not shown (sm-config §9.1); and the Toradex `verdin-imx95.cfg` lines above were recorded by the earlier read, not re-read here.
4. **Toradex display overlay: read, confirms the note (2026-12-01).** The driver files were compared with the Toradex kernel `64f85d65` in §1 and agree. **Read from source:** `https://git.toradex.com/device-tree-overlays.git`, branch `toradex_6.6-2.2.x-imx` (at the read, 2026-12-01, the branch head was this commit), commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69` (fetched with a shallow `git fetch` of that commit over HTTPS). Files `overlays/verdin-imx95_panel-cap-touch-10inch-lvds_overlay.dts` and `..._lvds-v2_overlay.dts`: both enable `&display_pixel_link`, `&displaymix_irqsteer`, `&dpu`, `&ldb` (with `channel@0` only), `&ldb0_phy` and `&pixel_interleaver` (with `channel@0` only). Neither enables LDB `channel@1`, `ldb1_phy` or any DSI node. In the first file the panel is `panel-lvds` on `lvds0_out` (node `panel-lvds-native` at line 36, endpoint on `lvds0_out` at line 65, `&ldb` lines 83-110 with `channel@0` at 92 and `lvds0_out` at 101, `&pixel_interleaver` lines 131-140 with `channel@0` at 136). This agrees with the same two files as read in [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §3-§4. So the board's tree uses stream 0 and LDB channel 0 only, as §2.1 and item 5 assume; no outputs would remain for Linux on stream 1 in a split. The shared nodes (`display_pixel_link`, `ldb`, `dpu`) are enabled whole, which matches the shared-register rows of §2.1. The DSI-to-LVDS overlays were not read. Whether the board loads this overlay was not checked here (no board access); the base Verdin DTS was not read (see `docs/imx95-verdin-lvds-panel.md`).
5. **Keep stream 0 for the M7 in any design note.** The Verdin panel is on LDB channel 0, which only stream 0 reaches (§2.1). Any M7 driver work (the out-of-tree LDB driver, M2-10; the DPU driver work in [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md)) should treat `DPU_PreparePathConfig` and the `PIXEL_LINK_CTRL` store as whole-ownership-only code paths.
6. **Do not plan a split run.** A board test of a split needs X1-X3 on a board that may be reflashed. It is not a reduced-scope bring-up candidate; [imx95-m7-reduced-scope.md](imx95-m7-reduced-scope.md) stays the reduced-scope route.

## 7. What this note does not establish

- No board behaviour. Whether an M7 access to a `DC_*` block faults under the board's SM, whether the IRQSTEER outputs reach both cores, and whether `CHANCTRL` selects the M7's view: all *not measured*.
- The 64 KiB block size and the block-to-unit mapping of §3 are inferred; §6.1 item 2 (2026-12-01) found no imx-sm source for the display block size. The meaning of the unidentified blocks (`DC` 7-10 and 15, `DC1` 48, `LVDS` 16, `DC_XPC`) is unknown.
- The Toradex SM cfg was read as recorded in §6.1 item 3 (2026-12-08; `displaymix.cfg` and `cameramix.cfg` identical to NXP `af1e3702`); only whether the board's shipped SM is that build stays inferred. The Toradex LVDS overlay was read at `e9a3ca6f` (§6.1 item 4). The Linux rows cite NXP `lf-6.6.52-2.2.2`, and §1 shows the cited files match the Toradex kernel `64f85d65` apart from the hunks listed there.
- Nothing here compares with another SoC. No parity is claimed.
