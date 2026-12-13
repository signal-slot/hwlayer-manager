# i.MX95 M7 scanout: DPU fetch bandwidth per framebuffer placement (not measured)

Written 2026-11-29, host only. **No bandwidth was measured. No board was accessed.** Every MB/s figure below is arithmetic from the panel timing and the pixel size. None of it is a hardware result, and no figure says what the DDR or bus can sustain.

Tags: **read from source** = read at the pin in section 1, or carried from a repository doc that read it at that pin (named as "via"). **inferred** = my arithmetic or deduction. **not found** = no source read states it.

## 1. Sources and pins

| Id | Source | Pin |
|---|---|---|
| P | Panel timing, [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) sections 3 and 3b | Toradex overlays repo `https://git.toradex.com/device-tree-overlays.git`, commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69`; the live panel node matches the original set (observed 2026-11-27, via that doc) |
| Z | Zephyr DPU driver `drivers/display/display_socionext_dpu.c`, via [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md) | `https://github.com/zephyrproject-rtos/zephyr/tree/e53873cbd0ef45d63ef9ded1a45d10717e7c71d7`, with `hal_nxp` at `1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650` |
| Z45 | Zephyr tag `v4.5.0`, via [imx95-m7-memory-map.md](imx95-m7-memory-map.md) | commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` |
| L | NXP Linux DPU driver and `imx95.dtsi`, via [imx95-m7-memory-map.md](imx95-m7-memory-map.md) | `https://github.com/nxp-imx/linux-imx`, tag `lf-6.6.52-2.2.2`, commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` |
| S | NXP imx-sm | `https://github.com/nxp-imx/imx-sm`, tag `rel_imx_sm_2026q3`, commit `eec232878ab7dd460f5a8f3767d39dc7e9412efa` |
| M | MCUXpresso SDK DPU example | `https://github.com/nxp-mcuxpresso/mcuxsdk-examples`, commit `cc8974f843f496ac0ec959c55164766fd0d489bd`, via [imx95-mcux-display.md](imx95-mcux-display.md) |

The formats and bytes per pixel were re-checked on 2026-11-29 against [imx95-m7-dpu-formats.md](imx95-m7-dpu-formats.md) (F), which read the driver at Zephyr `v4.5.0` (Z45). Bytes per pixel (RGB565 2, RGB888 3, ARGB8888 4: F lines 49-51) and the 32 B pitch rule (F line 59) agree with the figures below; no bandwidth number changed. The citations are to F's line numbers at that check. F's other formats (XRGB8888 and the rest, F lines 52-56) are not offered by the stock driver and are not tabulated here. The stock-driver buffer sizing of 4 B per pixel is not stated in F (F line 40 gives `CONFIG_DPU_FB_NUM` and the zero-copy rule only), so it still rests on Z.

The memory docs ([imx95-m7-fb-memory.md](imx95-m7-fb-memory.md), [imx95-m7-memory-map.md](imx95-m7-memory-map.md)) are used as they stand and are not edited. Other items are changing both, so cross-check the placement rows against their merged versions.

## 2. Inputs

| Input | Value | Tag |
|---|---|---|
| Panel active size | 1280 x 800 = 1,024,000 pixels | read from source (P) |
| Timing, original set (the set the board shows) | pixel clock 71.1 MHz typ; totals 1440 x 823 | read from source (P: clock, porches, sync lengths; the totals are the sum, inferred) |
| Timing, V2 set (not on this board) | 64.5 MHz; totals 1322 x 813 | same (inferred) |
| Formats the Zephyr driver offers | RGB565 (2 B), RGB888 (3 B), ARGB8888 (4 B); pitch = `ROUND_UP(width x B, 32)` | read from source ([imx95-m7-dpu-formats.md](imx95-m7-dpu-formats.md) lines 37, 49-51, 59, Z45 `display_socionext_dpu.c:171-182`, `:21`) |
| Engine reach of those formats | RGB565 and ARGB8888 are plannable; RGB888 has no engine constant and is not in Linux's format list, so a Linux-vs-Zephyr scene cannot use it; the RGB888 rows below are driver-only arithmetic | read from source ([imx95-m7-dpu-formats.md](imx95-m7-dpu-formats.md) lines 49-51, 88) |
| Stock driver buffer sizing | `CONFIG_DPU_FB_NUM` copies (default 2) at 4 B per pixel whatever the format | read from source (Z `:339-345`, via that doc) |
| Fetch address | 64-bit register pair in the hardware; the Zephyr driver passes a 32-bit address | read from source (L, Z, via the memory map) |

## 3. Arithmetic (all inferred)

Refresh rate = pixel clock / (htotal x vtotal).

- Original: 71 100 000 / (1440 x 823) = 59.994 Hz. (inferred)
- V2: 64 500 000 / (1322 x 813) = 60.012 Hz. (inferred)

Two bandwidth figures per format. **Average** = 1280 x 800 x B x refresh, the data the layer needs per second over a whole frame. **Peak in active lines** = pixel clock x B. This is the rate while a line is being scanned; blanking carries no pixels. It assumes the DPU fetches at the pixel rate, with no fetch-ahead or burst smoothing. How the fetch unit really paces its reads was not found.

Original timing (71.1 MHz, 59.994 Hz), one full-screen layer: (inferred)

| Format | B | Pitch | One frame | Average | Peak in active lines |
|---|---|---|---|---|---|
| RGB565 | 2 | 2560 B | 2,048,000 B (1.953 MiB) | 122.9 MB/s | 142.2 MB/s |
| RGB888 | 3 | 3840 B | 3,072,000 B (2.930 MiB) | 184.3 MB/s | 213.3 MB/s |
| ARGB8888 | 4 | 5120 B | 4,096,000 B (3.906 MiB) | 245.7 MB/s | 284.4 MB/s |

(MB = 10^6 bytes. 1280 x 800 x 4 x 59.994 = 245.74 x 10^6.)

V2 timing (64.5 MHz, 60.012 Hz): the average is 122.9 / 184.4 / 245.8 MB/s for 2 / 3 / 4 B. The peaks are 129.0 / 193.5 / 258.0 MB/s. The V2 set is not what this board shows. (inferred)

Pitches are all multiples of 32, so no padding is added (rule: [imx95-m7-dpu-formats.md](imx95-m7-dpu-formats.md) line 59).

### One layer and two layers

The two-layer case is an upper bound: **two full-screen layers fetched in full**. The stock Zephyr driver drives one fetch unit only (FetchYUV0, via [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md)). A second layer needs a second fetch unit (see [imx95-m7-overlay-design.md](imx95-m7-overlay-design.md)); this note does not assume a driver for it. A smaller overlay costs in proportion to its area. Scaling, blending and blit traffic are not counted, and neither are the CPU's own writes to the buffers or Linux's DDR use.

Original timing, average, ARGB8888 on both layers = 2 x 245.7 = **491.5 MB/s**. Mixed and smaller cases:

| Layers | Formats | Average | Peak in active lines (both fetching together) |
|---|---|---|---|
| 1 | RGB565 | 122.9 MB/s | 142.2 MB/s |
| 1 | ARGB8888 | 245.7 MB/s | 284.4 MB/s |
| 2 full-screen | RGB565 + RGB565 | 245.7 MB/s | 284.4 MB/s |
| 2 full-screen | ARGB8888 + ARGB8888 | 491.5 MB/s | 568.8 MB/s |
| 2 full-screen | RGB888 + RGB888 (driver-only; no engine format, formats doc line 50) | 368.6 MB/s | 426.6 MB/s |

For comparison only: the MCUXpresso example sets the display AXI root to 800 MHz, `dispapb` to 133 MHz (div 3) and `dispocram` to 333 MHz (read from source, M, via [imx95-mcux-display.md](imx95-mcux-display.md)). These are clock rates. The AXI data width, the DPU's burst behaviour and the DDR controller's share to the display were **not found** in any source read. They cannot be turned into a bytes-per-second limit here. Whether 492 MB/s is small against the bus is unknown; the figure stands alone.

## 4. Placements: size, fit, bus path

Sizes are for one and two copies (double-buffered scanout), at the frame sizes above. Capacities and bus facts come from the memory docs, so they carry their tags.

| Placement | Capacity | RGB565 x1 / x2 | RGB888 x1 / x2 | ARGB8888 x1 / x2 | Tag |
|---|---|---|---|---|---|
| DDR, `m7_reserved` at `0x80000000` | 16 MiB (via [imx95-m7-memory-map.md](imx95-m7-memory-map.md), K) | fits / fits (3.906 MiB) | fits / fits (5.859 MiB) | fits / fits (7.813 MiB; 8.187 MiB left for code, data, stack) | capacity read from source; fit is inferred |
| DDR, Zephyr `m7/ddr` window | 42 MiB (Z45) | fits / fits | fits / fits | fits / fits, but 26 MiB of the window is outside `m7_reserved` | read from source; fit inferred |
| OCRAM `0x204C0000` | 96 KiB | no (20.8x too small) | no | no | capacity from source via the memory map; ratio inferred |
| OCRAM_C `0x4AF80000` | 96 KiB | no | no | no | via the memory map (L `imx95.dtsi:2124-2133`, a camera ISP carveout); inferred |
| M7 DTCM / ITCM | 256 KiB each | no (7.8x) | no | no (15.6x) | via the memory map and [imx95-m7-fb-memory.md](imx95-m7-fb-memory.md); ratio inferred |

The smallest frame in the table is 2,048,000 B. Every on-chip memory above is 256 KiB or less, so none holds a frame in any format.

**Bus path per placement.**

| Placement | What the sources say about the DPU fetch path | Tag |
|---|---|---|
| DDR | The DPU node in the Linux DTS has no `iommus`, `memory-region` or `dma-ranges`, and the Linux driver sets a 40-bit DMA mask and takes fetch addresses from DMA GEM objects. So the DPU is given system addresses directly, with no translation (the reading is inferred). The SDK examples scan out of DDR from `0x80000000` or a non-cacheable DDR section. The DPU's AXI clock is the `axi` clock of the Linux DPU driver (`clock-names` include `axi`, `apb`, `pix`, `ocram`, `ldb`, `ldb_vco`). Which NoC and memory-controller ports sit between the DISPLAYMIX master and DDR **was not found**. | L `dpu95-core.c`, `imx95.dtsi:2607-2750` and M, both via [imx95-m7-memory-map.md](imx95-m7-memory-map.md) and [imx95-mcux-display.md](imx95-mcux-display.md): read from source; path conclusion inferred |
| DDR, domain permission | The imx-sm config has `DFMT1` and `MDAC_*` entries for the display blocks and `GPV_DISPLAY` owned by LM0. The M7's DDR grant in the EVK config is `0x080000000-0x089FFFFFF`, the A55's is not `0x80000000-0x87FFFFFF`. Whose domain the DPU's reads carry is **not stated by any source read**; the Verdin config is the open check (item sm-config-read3). | S `configs/mx95evk.cfg`, `devices/MIMX95/configtool/displaymix.cfg` via the memory map: read from source; effect inferred |
| OCRAM | The DPU has its own memory clock, `DISPOCRAM` (`clock-names = "ocram"`), and the blit sequencer uses an OCRAM_D address register. That this is not general frame memory is inferred. `0x204C0000` is granted to the A55 in the EVK config, not to the M7. DPU reach **not found**. | L `imx95.dtsi:2719-2725`, `dpu95-blit.c`, S `mx95evk.cfg`, via the memory map: read from source; consequence inferred |
| TCM | No source states a DISPLAYMIX-to-M7MIX path. The A55 grants have no M7MIX window and `m7mix.cfg` has `M7MIX did=2-12, perm=none` by default. The Zephyr driver never uses a TCM address for the fetch unit. The M7-local TCM address `0x20000000` is not a system address the DPU could use; the system alias is `0x20400000`. DPU reach **not found**. | via the memory map: read from source; consequence inferred |

Because no on-chip memory can hold a frame, the TCM and OCRAM reach questions do not change the choice. DDR is the only placement, and its bandwidth in section 3 is demand on the DDR path. If the M7's CPU access to that DDR also goes through a shared port, the demand adds to the CPU's traffic. That is a question for a measurement, not answered here.

## 5. What is not known

- **No bandwidth was measured.** There is no DDR, NoC or fetch-unit throughput figure in this note.
- The DPU AXI data width, burst length, fetch-ahead behaviour and any QoS setting: not found in any source read.
- Whether the display master's read path to DDR is shared with the A55, and at what priority: not found.
- Whether another source (the NXP reference manual) states a limit: not read. The manual is not publicly fetchable (via [imx95-m7-memory-map.md](imx95-m7-memory-map.md)).
- The overlay's real size is a scene choice; section 3 used the full-screen worst case.
- Cache effects for a cacheable DDR buffer (flush traffic) are in [imx95-m7-fb-memory.md](imx95-m7-fb-memory.md) and are not counted.

A later measurement would give the delivered fetch rate and any underrun count at the same formats and layer counts. It would be a new dated observation, run under the plan in `docs/m2-comparison-plan.md`.
