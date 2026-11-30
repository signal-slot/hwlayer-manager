# i.MX95 M7 DPU backend: design note

Written 2026-11-28 (design only). **No measurement is claimed and no code
changed.** This note collects what the repository already records about a
Zephyr-side engine backend on the i.MX95 Cortex-M7 and arranges it around the
backend contract, the DPU units, the latch path, memory and the open
questions. It reads no new source and touches no board. The structure follows
[rk3588-backend.md](rk3588-backend.md); the AM62P twoplane backend is a model
for structure only, and no fact about the AM62P or any other SoC is used here.

Tags, as in [../platform-capabilities.md](../platform-capabilities.md):

- **observed 2026-11-27**: seen on the Verdin iMX95 over ssh, read-only, and
  recorded in [../imx95-zephyr-feasibility.md](../imx95-zephyr-feasibility.md)
  and [../imx95-m7-fb-memory.md](../imx95-m7-fb-memory.md). Nothing was
  observed on the DPU itself, and no M7 image has run.
- **read from source (doc + pin)**: stated by the repository doc named, which
  in turn read the source at its pin. Pins used in this note: Zephyr `main`
  commit `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7` (the driver
  `drivers/display/display_socionext_dpu.c`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`);
  `hal_nxp` commit `1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650` (`dpu_1/fsl_dpu.{h,c}`);
  NXP `linux-imx` tag `lf-6.6.52-2.2.2` (commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`,
  `drivers/gpu/drm/imx/dpu95/`); NXP `imx-sm` tag `rel_imx_sm_2025q3` (commit
  `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec`, `configs/mx95evk.cfg`); Toradex `imx-sm-toradex`
  (<https://git.toradex.com/imx-sm-toradex.git>, recipe `SRCREV` commit
  `9e5555333eb27c75dc670945443a13dfc2760f16`, `configs/verdin-imx95.cfg`;
  pin per [../imx95-source-pins.md](../imx95-source-pins.md)). Row text quotes the repository doc,
  not the upstream file; I did not reread upstream.
  "Repository" means this repository's files as written (the engine header,
  `backends/twoplane/src/imx95.rs`).
- **inferred**: a conclusion from the above, neither seen nor stated.

Everything under "Proposal" and "Open questions" is inferred. Where two docs
disagree, the row says so and does not pick a side. Several of the cited docs
are being corrected by other items of plan #455 at the time of writing
(see section 6); a row that depends on one names it.

## 1. Hardware model

### 1.1 Ownership (the gate)

| Fact | Tag |
|---|---|
| The Verdin's own System Manager file was read (2026-11-29): Toradex `imx-sm-toradex` commit `9e5555333eb27c75dc670945443a13dfc2760f16`, `configs/verdin-imx95.cfg`. Its diff against `mx95evk.cfg` in the same tree touches no `DC*`, `LVDS`, `MIPI_*`, `BLK_CTRL_DISPLAYMIX`, display clock, PLL, `CPU_M7P`, `M7P` or `LMM_*` line, so the Verdin's display and M7 rights are those of `mx95evk` | read from source ([../imx95-verdin-sm-config.md](../imx95-verdin-sm-config.md) §9.2) |
| In NXP's `mx95evk.cfg` every display resource (`DC`, `DC0`, `DC1`, `DC_*`, `LVDS`, `MIPI_DSI`, `BLK_CTRL_DISPLAYMIX`, video PLL, pixel and LDB clocks) belongs to the AP-NS agent (Linux); the M7 logical machine owns none | read from source ([../imx95-zephyr-feasibility.md](../imx95-zephyr-feasibility.md) §1, imx-sm `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec`); applies to the NXP EVK file only |
| Verdict on Q1, shipped SM: AP-NS (Linux) owns the DPU and its sub-blocks, DISPLAYMIX block control, LVDS, DSI and PHY and VIDEO_PLL1; the M7's logical machine (LM1) has no display line. The M7 cannot own the display with this SM image | read from source ([../imx95-verdin-sm-config.md](../imx95-verdin-sm-config.md) §9.5 item 2, Toradex `imx-sm-toradex` commit `9e5555333eb27c75dc670945443a13dfc2760f16`, `configs/verdin-imx95.cfg`); that the board runs this SM build is inferred ([../imx95-verdin-sm-config.md](../imx95-verdin-sm-config.md) §9.1). No board observation confirms the verdict |
| Verdict on starting the M7 from Linux: neither AP-S nor AP-NS has a `CPU_M7P` line and AP-NS holds only `LMM_1 NOTIFY`, so a CPU-protocol or LMM-protocol start of the M7 would be denied; Linux `remoteproc` cannot start it on the shipped SM. The denial itself was not run | read from source ([../imx95-verdin-sm-config.md](../imx95-verdin-sm-config.md) §9.5 item 1); the generated `cpuPerms` being `NONE` is inferred |
| `remoteproc1` is `imx-rproc`, state `offline`, firmware name `rproc-imx-rproc-fw`; no M7 image was loaded by that observation | observed 2026-11-27 (state and name); the start is denied by the shipped SM per the row above (read from source) |
| The Linux side holds the display today and Weston uses it | observed 2026-11-27 ([../imx95-zephyr-feasibility.md](../imx95-zephyr-feasibility.md) §3); not an ownership proof |

### 1.2 DPU units available to a scanout

All rows are what the repository docs state. No unit was read back from the
board. The HAL build that applies to the MIMX9596 is stated differently in two
docs (row marked); both are source readings, neither is observed.

| Fact | Tag |
|---|---|
| FetchLayer0 and FetchLayer1: RGB only, no FetchECO or scaler; eight sublayers exist in hardware, Linux uses sublayer 0 only; the HAL accepts sublayer 0..7 | read from source ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §2.1, linux-imx `lf-6.6.52-2.2.2`, hal_nxp `1a8937f3f8dfe`) |
| FetchYUV0..3: YUV and packed 4:2:2, paired with FetchECO for the chroma plane, scalers reachable. HAL has FetchYuv0/1/3 in both builds and FetchYuv2 only in the non-MDR7 build | read from source (same, §2.1) |
| FetchECO0/1/2/9; FetchWarp does not exist in either source | read from source (same, §2.1) |
| LayerBlend1..6 (no LB0) in Linux; HAL has LB1..5 and LB6 only in the non-MDR7 build | read from source (same, §2.1) |
| ConstFrame0/1 (content) and 4/5 (safety); ExtDst0/1 (content) and 4/5 (safety); FrameGen0/1 and DomainBlend0/1 | read from source (same, §2.1) |
| Scalers: one HScaler4 and one VScaler4 for the display side (VS4 not used on SoC rev 1.0/1.1 by Linux), one pair (9) for the blit side; they are one pool shared by both streams | read from source (same, §2.1; [../imx95-zephyr-feasibility.md](../imx95-zephyr-feasibility.md) §4) |
| Which HAL variant the MIMX9596 M7 builds: `FSL_FEATURE_DISPLAY_SEERIS_MDR5`, the non-MDR7 branch, with `dpu_1` selected by `CONFIG_DISPLAY_SOCIONEXT_DPU` | read from source ([../imx95-m7-dpu-driver.md](../imx95-m7-dpu-driver.md) intro, pin above) |
| The overlay note calls the same choice "inferred" from Linux programming LB6 and FY2; it does not cite the feature switch. The two notes agree on the outcome (non-MDR7 numbering) | inferred ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §2.1); superseded by the row above if that reading holds |
| Whether the Verdin's SoC is the `MIMX9596` variant the Zephyr DT and HAL describe | not examined ([../imx95-m7-dpu-driver.md](../imx95-m7-dpu-driver.md)) |
| Linux and the HAL do not agree on how an overlay is positioned: Linux writes the LayerBlend `POSITION` and leaves `LAYEROFFSET` 0; the HAL writes `POSITION` 0 and places layers with `LAYEROFFSET0` | read from source ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §2.2) |

### 1.3 What the stock Zephyr driver builds

| Fact | Tag |
|---|---|
| One fixed pipeline: ConstFrame0 (primary) and FetchYUV0 (secondary) into LayerBlend1, then ExtDst0, DomainBlend0, display stream 0. No FetchLayer, no second LayerBlend, no scaler | read from source ([../imx95-m7-dpu-driver.md](../imx95-m7-dpu-driver.md) §2 and [../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §1) |
| Formats RGB565, RGB888, ARGB8888; pitch aligned to 32 bytes; source base 32-byte aligned for the zero-copy path | read from source ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §2) |
| The driver sets one fixed blend (secondary One, primary Zero: replace) and exposes no plane, position, alpha or scaling to the display API | read from source ([../imx95-twoplane-port.md](../imx95-twoplane-port.md), safety_premultiplied row; [../imx95-m7-dpu-driver.md](../imx95-m7-dpu-driver.md) §8b) |
| `dpu`, `mipi_dsi` and the display IRQSTEER are `status = "disabled"` in the SoC dtsi; no LVDS/LDB node exists; the driver calls no clock, reset, power-domain or SCMI function | read from source ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §2, [../imx95-m7-dpu-irq.md](../imx95-m7-dpu-irq.md) §4) |

### 1.4 Output route

| Fact | Tag |
|---|---|
| The board's panel is the Toradex 10.1" LVDS panel; the route is DPU, pixel link, LDB. The stock Zephyr tree has a `mipi_dsi` pairing and no LDB driver | read from source ([../imx95-m7-dpu-driver.md](../imx95-m7-dpu-driver.md) §7, [../imx95-m7-ldb-driver.md](../imx95-m7-ldb-driver.md)); the route's own facts are in [../imx95-m7-lvds-route.md](../imx95-m7-lvds-route.md), not reread here |
| NXP's bare-metal M7 examples drive the DPU to LVDS (LDB) or MIPI-DSI from the M7, with clocks, power and pins requested from the System Manager through a HAL (`SM_CLOCK`, `SM_POWER`, `SM_PINCTRL` = 1) | read from source ([../imx95-mcux-display.md](../imx95-mcux-display.md), Drivers and Clocks rows); the SM configuration they assume was not found |
| Refresh rate is not in the stock driver's capabilities; the engine's `refresh_mhz = 0` means unknown | read from source ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §3.1; `composition_engine.h`, `ce_output_caps`) |

### 1.5 Shadow registers and the latch

| Fact | Tag |
|---|---|
| Every pixel-engine unit has its shadow enable set at init; atomicity of a flip comes from one write of `SYNC_TRIGGER` on the ExtDst0 pipeline after all planes' shadow registers are written | read from source ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §3, linux-imx `lf-6.6.52-2.2.2`, hal_nxp `1a8937f3f8dfe`) |
| ExtDst PixEngCfg sync mode is SINGLE, kick mode EXTERNAL; FrameGen's kick point is the end of the active area (Linux). The HAL never writes the sync-mode bit and relies on the reset value, which no source states | read from source ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §3) |
| The stock driver's flip: set the fetch unit address, `DPU_TriggerPipelineShadowLoad(ExtDst0)`, then block on a semaphore with `K_FOREVER` that the ISR gives on `kDPU_Group0ExtDst0ShadowLoadInterrupt` (group 0, bit 3) | read from source ([../imx95-m7-dpu-driver.md](../imx95-m7-dpu-driver.md) §4; [../imx95-twoplane-port.md](../imx95-twoplane-port.md), Latch source) |
| Linux does not use the ExtDst shadow-load event as its vblank: it waits for it in atomic flush (1 s timeout) and sends the page-flip event from the DisEngCfg frame-complete handler, which a driver comment places about one vblank later | read from source ([../imx95-m7-dpu-irq.md](../imx95-m7-dpu-irq.md) §2.2, [../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §3) |
| `PIXENGCFG_STATUS.SYNC_BUSY` (EXTDST0 STATUS bit 8) exists in the register header; neither the HAL nor NXP 6.6 reads it; its meaning (set from trigger until the load) is from the name only | read from source for the bit ([../imx95-twoplane-port.md](../imx95-twoplane-port.md)); meaning inferred |
| `FGTIMESTAMP` (FrameGen + `0x98`) holds a frame index and a line index; Linux uses it for the vblank counter; the HAL has no API for it | read from source ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §3) |
| Whether the ExtDst0 shadow load happens at a frame boundary or on the trigger, and what the interrupt marks relative to the panel's VSYNC | not established; **not measured** ([../imx95-m7-latch-measure.md](../imx95-m7-latch-measure.md) §2, §7; [../imx95-twoplane-port.md](../imx95-twoplane-port.md)) |
| The SDK's single group-0 interrupt bank (offset 0, Store9 first) and Linux's banks at `+0x1000`, `+0x381000`, `+0x3a1000` are two views of the register file; which the silicon exposes at the SDK's offsets is unsettled | read from source for each view; reconciliation open ([../imx95-m7-dpu-irq.md](../imx95-m7-dpu-irq.md) §2.3) |

### 1.6 Interrupt path

| Fact | Tag |
|---|---|
| DPU events go to the display-mix IRQSTEER (512 inputs, groups of 64, one output line per group); the M7 NVIC has display IRQSTEER outputs 214..219 (no 5, 6); `dpu` declares a direct `interrupts = <215 0>`, which is the output group of Linux's stream 0 | read from source ([../imx95-m7-dpu-irq.md](../imx95-m7-dpu-irq.md) §1, §4) |
| Nothing in the DT or the driver enables the display IRQSTEER or unmasks the DPU inputs; the Zephyr IRQSTEER driver does not program `CHANCTRL` | read from source ([../imx95-m7-dpu-irq.md](../imx95-m7-dpu-irq.md) §1, §4) |
| NXP's SDK example does set the IRQSTEER mask words for the DPU and enables the NVIC lines | read from source ([../imx95-mcux-display.md](../imx95-mcux-display.md), Interrupts row) |
| The ISR and `DPU_EnableInterrupts` use a hard-coded base `0x4B780000` while the DT `reg` is `0x4b400000`; the SDK example also uses `0x4B780000` for stream 0. Docs read this as DPU base + `0x380000`; that it is the same block is inferred | read from source for each number; agreement inferred ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §1, [../imx95-mcux-display.md](../imx95-mcux-display.md)) |
| Whether the System Manager gates the display IRQSTEER registers per logical machine, and by which resource | not answered by the sources read ([../imx95-m7-dpu-irq.md](../imx95-m7-dpu-irq.md) §5) |

### 1.7 Framebuffer memory

| Fact | Tag |
|---|---|
| M7 TCM is 256 KiB ITCM plus 256 KiB DTCM in the Zephyr board; a panel-sized 32-bit buffer does not fit; no source says the DPU can fetch from TCM | read from source ([../imx95-m7-fb-memory.md](../imx95-m7-fb-memory.md) §3); fit is arithmetic, inferred |
| The Zephyr `.../m7/ddr` board links a 42 MiB window at `0x80000000` | read from source ([../imx95-m7-fb-memory.md](../imx95-m7-fb-memory.md) §3) |
| Linux reserves a `no-map` region of 16 MiB at `0x80000000`, the vdev vring and buffer regions near `0x88000000`, an `rsc-table` region, and a 960 MiB reusable CMA pool whose `alloc-ranges` start at `0x80000000`; the `remoteproc-cm7` node lists seven `memory-region` phandles that were not resolved | observed 2026-11-27 ([../imx95-m7-fb-memory.md](../imx95-m7-fb-memory.md) §7); the size of the `rsc-table` region is being corrected by another item, so it is not repeated here |
| The stock driver does no cache maintenance; the M7's D-cache and MPU attributes for scanout memory decide whether the DPU sees written pixels | read from source ([../imx95-m7-fb-memory.md](../imx95-m7-fb-memory.md) §4–§6) |
| NXP's bare-metal examples place framebuffers in a non-cacheable DDR section (linker `NonCacheable`, region at `0x80000000`) or at fixed DDR addresses | read from source ([../imx95-mcux-display.md](../imx95-mcux-display.md), Framebuffer memory rows) |
| Whether the address the DPU sees for a buffer equals the address the M7 uses | inferred from the driver's `(uint32_t)(uintptr_t)` cast; open ([../imx95-twoplane-port.md](../imx95-twoplane-port.md)) |

### 1.8 What the engine and its FFI require of a backend

| Fact | Tag |
|---|---|
| Four operations: `capabilities` (fill a zeroed `ce_capabilities`), `check` (no display change; `CE_ERR_BACKEND_REJECTED` means try another assignment), `commit` (success means accepted, not shown), `poll_event` (non-blocking) | read from source (`crates/composition-ffi/include/composition_engine.h`, `ce_backend_ops`) |
| A replaced, unlatched commit is never reported latched, except a latch that really happened before the takeover; that latch must be ready for `poll_event` before `commit` returns | read from source (`composition_engine.h`, comment on `commit`) |
| Capabilities include per plane: formats with modifier, kind (`CE_PLANE_PRIMARY`/`OVERLAY`/`CURSOR`), `zpos_min/max/zpos_mutable`, `can_scale`, `plane_alpha`, `blend_modes` (Opaque, Premultiplied, Coverage), `transforms`, `full_output_only`, `max_source_*`; per output size and `refresh_mhz`; resource groups; `replace_pending` | read from source (`composition_engine.h`, `ce_plane_caps`, `ce_capabilities`) |
| Events are `CE_BACKEND_LATCHED{output, submission}`, `DEVICE_LOST`, `CAPABILITIES_CHANGED`; the engine learns about latches only through `poll_event`, and has no clock (`ce_set_latch_timeout`, `ce_advance_time`) | read from source (`composition_engine.h`) |
| The i.MX95 tables of `backends/twoplane/src/imx95.rs` exist as host-tested data: unit assignment, formats, alignments, latch and busy bits, blend factors, with each value tagged; five values are placeholders (`OPEN`): XRGB8888 pixel format, safety-plane fetch unit and the LayerBlend1→2 route, address space of `pa`, shadow-load timing, per-frame interrupt source | read from source (repository, `backends/twoplane/src/imx95.rs`, `PIPELINE`, `OPEN`) |
| The twoplane port's `PIPELINE` names FetchYUV0 as the application plane's fetch unit and leaves the second fetch unit open; the overlay note proposes FetchLayer0 as primary and FetchYUV0 as overlay. The two designs differ and neither is checked | read from source (repository, `imx95.rs`; [../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §2.2) |

## 2. How the engine maps onto the DPU

### 2.1 Planes

Candidate mapping, both from repository docs. The table gives the two
documented designs side by side; this note does not choose between them
(section 3).

| Engine plane | Overlay note | Twoplane port note | Tag |
|---|---|---|---|
| Plane 0, `CE_PLANE_PRIMARY`, `zpos` fixed 0, opaque only | FetchLayer0 sublayer 0 on LayerBlend1 over ConstFrame0 | FetchYUV0 on LayerBlend1 over ConstFrame0 (stock driver's pipeline) | read from source ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §2.2, §5; [../imx95-twoplane-port.md](../imx95-twoplane-port.md); `imx95.rs`) for what each doc says; the choice of unit is inferred in both |
| Plane 1, `CE_PLANE_OVERLAY`, `zpos` fixed 1 | FetchYUV0 on LayerBlend2 (primary input LayerBlend1), plane alpha, Opaque/Premultiplied/Coverage | a second fetch unit (FetchYUV1 or FetchLayer0) on LayerBlend2 | inferred in both; the LayerBlend1→LayerBlend2 route and the second unit's ability to read ARGB8888 are unverified |
| Output | one output, panel size from the board's DT timings; `refresh_mhz` from timings or 0 | same | inferred |
| Resource groups | none: units are fixed per plane in model A | none stated | inferred |
| `replace_pending` | false | the twoplane contract assumes a pending commit can be replaced; for the DPU this is unknown | inferred; the single-trigger SINGLE sync mode argues for false (overlay note §3) |

### 2.2 Per-layer properties

| Engine property | DPU realisation | Tag |
|---|---|---|
| Source crop | folded into the fetch base address (`addr + pitch*y + cpp*x`); fetch `SOURCEBUFFERDIMENSION` and `FRAMEDIMENSIONS` set to the crop size | read from source (Linux, [../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §2.2) |
| Destination rectangle | LayerBlend `POSITION` (Linux) or fetch `LAYEROFFSET0` (HAL); the two sources disagree | read from source; choice open (§1.2) |
| `Opaque` on plane 0 | LB1 `BLENDCONTROL` forced opaque | read from source (Linux `dpu95_lb_blendcontrol`, [../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §2.2) |
| `Opaque`, `Premultiplied`, `Coverage` on plane 1 | `BLENDCONTROL` factor pairs and the fetch unit's `LAYERPROPERTY` alpha bits | read from source (same row); applying them under Zephyr is inferred |
| Plane alpha | `BLENDCONTROL` bits 23:16 and the fetch unit's `CONSTANTALPHA` | read from source (same) |
| Formats | stock driver: RGB565, RGB888, ARGB8888; engine formats mapped are `CE_FORMAT_RGB565` and `CE_FORMAT_ARGB8888`; `CE_FORMAT_XRGB8888` has no pixel-format mapping in the HAL read (`XRGB8888_DPU_FORMAT_OPEN`); NV12 needs FetchYUV with FetchECO | read from source ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §3.1; `imx95.rs`); NV12 route inferred |
| Modifier | linear only | read from source ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §3.1) |
| Scaling | none in step one; HS4/VS4 are one shared pair, so at most one scaled layer (a capacity-1 group) | read from source for the pair; the group mapping is inferred ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §4) |
| Transforms | `Normal` only | inferred ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §3.1) |
| `check` limits | 32 bpp base aligned to 4, 16 bpp to 8, pitch at most `0x10000` and a multiple of the pixel size, destination fully on screen, even coordinates for subsampled formats, source at most 8192 (2048 when scaled), linear only; zero-copy needs stride and 32-byte alignment of the stock path | read from source (Linux `dpu95_plane_atomic_check`, [../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §2.2; [../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §3.2); that they are hardware limits is inferred |

`check` has no hardware test-only path on this stack: it is a software
function, so a clean `check` does not guarantee `commit` succeeds, and
`commit` repeats it (inferred, [../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §3.2).

## 3. Commit, latch and where the engine's callback fires

### 3.1 Commit

| Step | Content | Tag |
|---|---|---|
| 1. Refuse | return `CE_ERR_BACKEND_BUSY` if a submission has no latch yet; do not write shadow registers between a trigger and its load | inferred ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §3, point 2) |
| 2. Validate | repeat `check`; `CE_ERR_BACKEND_REJECTED` before writing anything; `CE_ERR_BACKEND_UNKNOWN_BUFFER` if the buffer id is unknown; the stock driver asserts on buffer size, so the backend must check it | inferred ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §4) |
| 3. Cache | clean the buffer's lines, then a barrier, before the address write (or use a non-cacheable region) | inferred ([../imx95-m7-fb-memory.md](../imx95-m7-fb-memory.md) §5, §6) |
| 4. Program | write each assignment's fetch base, stride, dimensions, format, alpha, LayerBlend select, blend and position into shadow registers; disable the unused plane; set the ExtDst0 source to the top LayerBlend | inferred; the individual register steps are read from source for Linux ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §2.2) |
| 5. Trigger | one `DPU_TriggerPipelineShadowLoad(kDPU_PipelineExtDst0)`, then record the submission as pending and return without blocking | inferred; the call is read from source (HAL) |
| First enable | the FrameGen and DomainBlend tokens and `DPU_StartDisplay` are needed once; later flips need only the ExtDst trigger | read from source for the tokens (Linux, stock driver); the split is inferred ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §3, point 6) |
| Blocking | the stock `display_write` blocks with `K_FOREVER` and cannot be the commit primitive; a missing interrupt hangs it | read from source ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §3.3) |

### 3.2 Latch and the callback

The engine's `poll_event` must not block, and the engine learns about a latch
only there. The `Latched` event is therefore produced as follows (inferred
design, using only events the docs record):

| Part | Design | Tag |
|---|---|---|
| Source | the ExtDst0 shadow-load interrupt (group 0, bit 3) | read from source for the bit; its choice as "latched" is inferred ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §3, point 3) |
| ISR | clears its own bit only (the stock ISR clears all pending bits and would hide other events), stamps the latch from a free-running counter, optionally reads `FGTIMESTAMP`, and pushes `CE_BACKEND_LATCHED{output, submission}` into an ISR-safe single-slot queue; a counter pair (triggers taken, shadow loads seen) ties each latch to a commit | inferred ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §3.4, [../imx95-twoplane-port.md](../imx95-twoplane-port.md), Latch source) |
| Where the callback fires | `ce_backend_ops.poll_event`, called from engine calls on the application thread, drains the queue; the ISR never calls into the engine. Zephyr's display event API (`DISPLAY_EVENT_VSYNC`, `DISPLAY_EVENT_FRAME_DONE`, with a timestamp) is the upstreamable route to a driver callback; the stock DPU driver does not implement it (`supported_events` stays 0) | read from source for the API and the driver gap ([../imx95-m7-latch-measure.md](../imx95-m7-latch-measure.md) §2); the arrangement is inferred |
| "Latch before takeover" ordering | cannot arise if `replace_pending` is false; with a non-blocking trigger the backend must still queue a latch that happened before `commit` returns (`note_latch` under the interrupt lock is the AM62P model for structure) | read from source for the contract (`composition_engine.h`); applicability inferred |
| Missed latch | the engine's latch timeout (`ce_set_latch_timeout`, `ce_advance_time`) reports `LatchTimeout` once; recovery is the caller's | read from source (`composition_engine.h`); fit inferred |
| Vblank | the DisEngCfg frame-complete event (Linux's vblank) would be a second, later event; it is not needed for `Latched`, and enabling it needs the interrupt-bit layout settled | read from source for Linux's use ([../imx95-m7-dpu-irq.md](../imx95-m7-dpu-irq.md) §2.2); inferred for the backend |
| Level 2 | one NVIC line (215 for stream 0) serves several inputs, so the ISR demultiplexes by the DPU status after the IRQSTEER is enabled and unmasked | inferred ([../imx95-m7-dpu-irq.md](../imx95-m7-dpu-irq.md) §4, §6) |
| `DeviceLost` | no detection source is recorded; an underflow event or a power-domain check are candidates | inferred ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §4) |

What `Latched` means in display terms is open (§1.5): the backend must name
the event it uses in its log and make no timing claim until measured. The
measurement design is in [../imx95-m7-latch-measure.md](../imx95-m7-latch-measure.md).

## 4. Memory for scanout

| Fact | Tag |
|---|---|
| Buffers live in DDR, never in TCM, until the DPU's reach of TCM is proven | read from source for the capacity and the absence of a reach statement; the rule is inferred ([../imx95-m7-fb-memory.md](../imx95-m7-fb-memory.md) §3, §8) |
| Buffers must sit in a carve-out Linux neither maps nor allocates, at an address both the M7 and the DPU reach; the Zephyr DDR board's 42 MiB window overlaps Linux's CMA range | inferred ([../imx95-m7-fb-memory.md](../imx95-m7-fb-memory.md) §7) |
| First bring-up: a non-cacheable buffer region; later cacheable buffers with a range clean before every commit, as a build option, both recorded per measurement | inferred ([../imx95-m7-fb-memory.md](../imx95-m7-fb-memory.md) §8) |
| Release only after the latch that takes the buffer off screen; no invalidate is needed for buffers only the CPU writes and the DPU reads | inferred ([../imx95-m7-fb-memory.md](../imx95-m7-fb-memory.md) §6) |
| The buffer table (`lookup`) holds M7-visible addresses; the engine's buffer states already guard reuse, so the backend does not track the last-used buffer | inferred ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §3.5) |
| Zephyr's DPU driver framebuffer array (`CONFIG_DPU_FB_NUM`, default 2) is set to 0 when the caller's buffers are scanned directly | read from source ([../imx95-m7-fb-memory.md](../imx95-m7-fb-memory.md) §8, point 7) |

## 5. What the ownership verdict changes

The verdict is no longer open (§1.1): on the shipped Verdin SM the M7 cannot
own the display and Linux cannot start the M7 (read from source,
[../imx95-verdin-sm-config.md](../imx95-verdin-sm-config.md) §9.5; Toradex `imx-sm-toradex` commit `9e5555333eb27c75dc670945443a13dfc2760f16`, `configs/verdin-imx95.cfg`; no board observation). The model A and B/C columns below
are what the design would look like only on a different, rebuilt SM
configuration (inferred); the third column is the one that applies to the
shipped board. None of this is a prediction.

| Aspect | Verdict: M7 owns the display instead of Linux (model A) | Verdict: split by stream or safety stream (models B, C) | Verdict: M7 cannot own it (applies to the shipped SM) | Tag |
|---|---|---|---|---|
| Boot configuration | an SM configuration moving the display lines to the M7's logical machine and a Linux DT without the display nodes; a rebuilt boot container, which the board rules forbid on the shared board | an SM configuration no NXP release provides, plus Linux `dpu95` changes (reserved-unit list, no resets of the M7's units on resume, a lock for `PLANE_ASSOCIATION`, an interrupt split) | no DPU backend runs on this board with the shipped SM; the M7 can run without the display only if something with the right to boot LM1 (for example a boot container with an M7 image; LM1 is `boot=2, skip=1`) starts it, and the runnable M2 path is the reduced-scope bring-up of [../imx95-m7-reduced-scope.md](../imx95-m7-reduced-scope.md). Models A to C need a rebuilt SM (`m33_image`) and boot container as drafted in [../imx95-sm-display-lm.md](../imx95-sm-display-lm.md), which the board rules forbid on the shared board | read from source ([../imx95-verdin-sm-config.md](../imx95-verdin-sm-config.md) §9.5; [../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §4); the rebuilt-SM and boot-container paths are inferred |
| `capabilities()` | the full unit set of §1.2 | only the M7's units; Linux's `DriverProfile::Imx95Dpu` capacities would shrink (a `composition-drm` change, out of scope here) | none | inferred |
| Contention handled by the backend | none; Linux must not touch the DPU | the backend must not trigger while another core's flip is pending, a rule it cannot see | none | inferred |
| Power and clocks | the M7 requests the display power domain and clocks over SCMI; the Zephyr driver does none of this today | the same, shared with Linux's runtime PM | none | read from source for the driver gap ([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §2); the SM grants the M7 no display clock or power right on the shipped config ([../imx95-verdin-sm-config.md](../imx95-verdin-sm-config.md) §9.5, read from source) |
| `DeviceLost` | rarely needed | possible if Linux powers the domain or resets the DPU; Linux's runtime resume resets every unit and clears every interrupt | n/a | read from source for the resume path ([../imx95-m7-overlay-design.md](../imx95-m7-overlay-design.md) §4); mapping inferred |
| Interrupts | the M7 enables the display IRQSTEER itself | split channels | none | inferred |
| Overlay | FetchLayer/FetchYUV units and LayerBlends of §1.2 | a safety-stream overlay is research only: its existence and semantics are inferred | none | inferred |
| Linux-vs-Zephyr comparison (WP3) | same scene on one board in two boot configurations | not directly comparable | the comparison reduces to the reduced scope | inferred |

With the shipped SM the gate is closed: nothing below it runs on this board
(inferred from the verdict above). Host-only work (section 6.4 steps 2 to 6)
does not depend on it.

## 6. Proposal (inferred)

### 6.1 Single-plane first, then overlay

SoW §5.1 puts scanout before overlay, and the repository records no overlay
proof. The backend is built in two steps, behind one interface:

1. **One-plane backend.** `capabilities` reports one primary plane,
   `full_output_only`, formats from the driver's list (RGB565, ARGB8888),
   linear, `Opaque`, `replace_pending` false, `refresh_mhz` from the board
   timings or 0. `check` is software only; `commit` follows §3.1 steps 1 to 5
   without blocking; `poll_event` drains the ISR's queue.
2. **Two-plane backend.** The second plane, its blend and position, and one
   trigger for both planes, only after step 1 is proven on the board.

### 6.2 Reuse of the twoplane protocol, not its capabilities

The reusable part of `backends/twoplane` is the pending/latched protocol and
the `ce_twoplane_port` members (`irq_lock`, `wake`, `lookup`, `device_ready`),
which the port note maps onto Zephyr calls. The capabilities and
`check`/`commit` are not reusable as they are: two planes, an obligatory safety
layer, and safety-buffer calls with no stock DPU counterpart
([../imx95-m7-backend-contract.md](../imx95-m7-backend-contract.md) §5). The
i.MX95 tables already in `imx95.rs` carry the tags and the five open
placeholders; the backend should reuse them as data and close the placeholders
from board results, not from this note.

### 6.3 Decisions this note proposes

1. Name the latch event used (ExtDst0 shadow load) in every log and keep
   "`Latched`" a harness name until the timing is measured.
2. Use `FGTIMESTAMP` to stamp each latch with a frame index only after a probe
   shows it is readable on the board; until then use a free-running counter.
3. Keep `replace_pending` false and return `CE_ERR_BACKEND_BUSY` rather than
   emulate replacement.
4. Treat the overlay position register (`POSITION` or `LAYEROFFSET`) as an
   open board question; the backend table holds both candidates until closed.
5. Keep driver changes upstreamable (display event API, no engine types in
   the driver); put the backend itself outside the driver, linking the engine
   staticlib already built for `thumbv7em`.

### 6.4 Sequence

1. Ownership: the Q1 answer in §7 (read from source, shipped SM: Linux owns
   the display, the M7 owns none) is the input. Still to confirm on the board
   is that the board runs this SM build (inferred) and the denial itself, per
   §7; nothing after this runs on the board before that.
2. Driver extension: latch events through `register_event_cb`, enabled
   interrupts taken from the DT, interrupt base fixed.
3. Driver extension: a non-blocking, bounded present that takes plane address,
   stride and format from the caller.
4. A single-plane scanout test app with two buffers, latch counting and a
   timeout case, host-built until the gate passes.
5. The one-plane backend with a host test against a fake driver.
6. The engine-linked app.
7. A register probe on the M7 (sync mode, unit presence, interrupt layout).
8. The two-plane backend, an atomic-update test, then the Linux-vs-Zephyr
   comparison.

## 7. Open questions for a board session

Q1 and Q2 are answered below, for the shipped SM and read from source; Q3 to
Q12 stay open, and each needs the board or a source not yet read.

- **Q1.** *(Answered for the shipped SM, read from source.)* Who owns the DPU,
  display power domain, clocks, IRQSTEER and scanout memory under the Toradex
  boot flow? Verdict: AP-NS (Linux) owns the display resources, the M7 owns
  none, and `verdin-imx95.cfg` does not differ from `mx95evk.cfg` for the
  display or `CPU_M7P` ([../imx95-verdin-sm-config.md](../imx95-verdin-sm-config.md) §9.2 and §9.5, Toradex `imx-sm-toradex` commit `9e5555333eb27c75dc670945443a13dfc2760f16`, `configs/verdin-imx95.cfg`).
  What stays open: that the board runs this SM build (inferred) and any board
  observation of the denial. IRQSTEER and scanout-memory ownership are not
  separately stated in the verdict.
- **Q2.** *(Answered for the shipped SM, read from source.)* Can Linux's
  `imx_rproc` start an M7 image at all on this board, with files only under
  `/tmp` and nothing written to the boot partitions? Answer: no, because
  neither AP-S nor AP-NS has a `CPU_M7P` line, so the start would be denied
  ([../imx95-verdin-sm-config.md](../imx95-verdin-sm-config.md) §9.5 item 1,
  read from source; the denial itself was not run, and the generated
  `cpuPerms` being `NONE` is inferred).
- **Q3.** Is the Verdin's SoC the `MIMX9596` variant? Which HAL feature switch
  matches its registers (MDR5 as read, or MDR7)? Do LB6 and FY2 exist?
- **Q4.** Where does the ExtDst0 shadow-load interrupt fall relative to the
  frame boundary and the panel's VSYNC? Is the sync-mode reset value SINGLE?
  What does `SYNC_BUSY` show?
- **Q5.** Does a second trigger before the load overwrite or merge with the
  first? (Decides `replace_pending`.)
- **Q6.** Which interrupt-bank layout does the silicon expose: the SDK's bank
  at offset 0 or Linux's banks? Is `0x4B780000` the same block as the node's
  `reg` plus `0x380000`?
- **Q7.** Does the display IRQSTEER need `CHANCTRL` programmed, and does the
  System Manager gate it per logical machine? Does the NVIC index equal the GIC
  SPI number?
- **Q8.** Which memory can the DPU fetch from for the M7: which carve-out does
  the Toradex BSP give the M7, can the DPU reach TCM, and is the DPU's address
  for a buffer the M7's address?
- **Q9.** What is the cache attribute of scanout memory under Zephyr on this
  board, and what do the cacheable and non-cacheable options cost? (Not
  measured.)
- **Q10.** Is `POSITION` or `LAYEROFFSET` the right overlay placement register?
- **Q11.** Is LayerBlend1 a legal primary of LayerBlend2, which fetch unit can
  take the second plane, and can a FetchYUV or FetchLayer unit read ARGB8888
  and XRGB8888?
- **Q12.** Does the ExtDst pipeline's shadow domain cover every register a
  two-plane flip writes, including the overlay position, so one trigger is
  atomic?
- **Q13.** What does `CE_FORMAT_XRGB8888` do through the DPU's alpha handling
  (the unused byte treated as alpha)?
- **Q14.** How is the LVDS output enabled from the M7: which LDB/pixel-link
  pieces, clocks and rates, and who may set them?
- **Q15.** How does the backend detect `DeviceLost` (underflow, power-domain
  state)?

## 8. Limits of this note

- Everything here comes from repository docs at the integration tip; upstream
  sources were not reread. Where two docs disagree (HAL build tag in §1.2, plane
  1's fetch unit in §1.8, overlay position in §1.2), both are shown.
- Docs this note cites are being corrected by other items of plan #455
  (`imx95-m7-dpu-driver.md`, `imx95-m7-latch-measure.md`, `imx95-m7-dpu-irq.md`,
  `imx95-m7-fb-memory.md`, `imx95-m7-overlay-design.md`, `imx95-mcux-display.md`,
  `imx95-m7-backend-contract.md`, `imx95-twoplane-port.md`). After they merge,
  rows here should be rechecked against them.
- No timing, latency, throughput or size figure is claimed; none was measured.
- No fact from the AM62P or any other SoC is used. The twoplane protocol is a
  structural model only.
