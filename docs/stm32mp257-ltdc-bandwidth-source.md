# STM32MP257 LTDC: pixel clock, memory bandwidth and layer-count limits, read from source

Date of reading: 2026-11-29. **Nothing here is a board measurement, nothing is observed, and no timing is claimed as measured.** Every number about throughput, bandwidth or headroom is written **not measured**. Each row is tagged **read from source** (stated by the code or DT text) or **inferred** (a conclusion drawn from it).

## How this was read, and what it rests on

| Item | Value | Tag |
| --- | --- | --- |
| Primary pin | `STMicroelectronics/linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (the commit the other STM32MP257 baselines pin, and the kernel family the board runs). `ltdc.c:N` below means `drivers/gpu/drm/stm/ltdc.c` at that commit | read from source |
| Second pin | `STMicroelectronics/linux`, branch `v6.18-stm32mp`, commit `3056405e0479330b0889c2a971452bfd10014b70`. Used for the DT lines (`stm32mp251.dtsi`, `stm32mp255.dtsi`, `stm32mp257f-dk.dts`, binding `st,stm32-ltdc.yaml`) and for `drv.c`/`ltdc.h` lines | read from source |
| Mainline | `torvalds/linux` tag `v6.18` (tag object `f7b88edb52c8dd01b7e576390d658ae6eef0e134`, commit `7d0a66e4bb9081d75c82ec4957c50034cb0ea449`): compared only through the earlier notes | read from source (via the earlier notes) |
| **Limit of this item** | The worker that wrote this note was refused every `curl` and `git clone` it tried (the permission layer answered "requires approval"), and the dependency cache holds no ST tree. **The files were therefore not re-read in this item.** Every file:line below is copied from the earlier notes that read the pinned commits with exact line numbers: [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md), [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md), [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md), [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md). Rows say "recorded pin" or "via the earlier notes" where that is the case. A re-read of the lines marked below is the first thing to do when a checkout is allowed | inferred (that the copied lines are right) |
| Not read anywhere | The STM32MP257 reference manual, the RCC/clock-tree and interconnect (RISAF, NoC, DDR controller) descriptions, and any `stm32mp253.dtsi`. No hardware limit that lives only in silicon or the manual is claimed | read from source (absence) |

## 1. Pixel clock limits

| Fact | Where | Tag |
| --- | --- | --- |
| The only numeric display limit in the driver is `pad_max_freq_hz`, a field of `struct ltdc_plat_data` (its only field). The MP25 instance is 150000000 Hz, used for both `st,stm32mp251-ltdc` and `st,stm32mp255-ltdc`; the non-MP25 instance is 90000000 Hz. In 6.6 the two MP25 variants share the one compatible `st,stm32mp25-ltdc` | `ltdc.h:49-51`, `drv.c:269-280` (v6.18 pin, recorded pin); 6.6 compatible: `ltdc.c:2653-2654` (via the earlier notes) | read from source |
| The 4.x hardware-version case (the MP25 block, `LTDC_IDR` 0x040100 / 0x040101) assigns `caps.pad_max_freq_hz = pdata->pad_max_freq_hz` and does not override it; the 65 MHz and 150 MHz overrides belong to the 1.2.0 and 2.1.1 cases | `ltdc.c:2495`, `2541` (6.6 recorded pin); `2485`, `2504`, `2550` (v6.18) | read from source |
| `ltdc_encoder_mode_valid` returns `MODE_CLOCK_HIGH` when the rounded pixel clock exceeds `pad_max_freq_hz`; below that it accepts the preferred mode unconditionally and any other mode only if the rate the clock tree rounds to is within `clock_tolerance` (default 5 per mille) of the requested rate (`MODE_CLOCK_LOW` / `MODE_CLOCK_HIGH` otherwise) | `ltdc.c:2320-2368`, limit at `2343-2344` (6.6 recorded pin); `2328-2373`, limit `2351-2352` (v6.18) | read from source |
| The rounding is done on `lvds_clk` when the encoder is `DRM_MODE_ENCODER_LVDS` and on `ltdc_clk` (`CK_KER_LTDC`) otherwise | `ltdc_encoder_mode_valid()` (recorded in the two-output note, claim 12) | read from source |
| `ltdc_crtc_atomic_enable` selects the parent of `pixel_clk` (LVDS clock or `ltdc_clk`) and then calls `clk_set_rate(pixel_clk, mode->clock * 1000)`. On failure it prints `Cannot set rate (%dHz) for pixel clk` and returns without enabling the controller, while the commit still returns 0. The driver never sets a rate on `ltdc_clk` or `lvds_clk` itself | `ltdc.c:1118-1134`, `1166-1169` (v6.18 numbering, recorded pin; the 6.6 numbering was not recorded) | read from source |
| There is one `pixel_clk` with one parent at a time, so one pixel rate serves the one CRTC | two-output note, claims 10 and 17 | read from source |
| The DSI node takes `px_clk` = `CK_KER_LTDC`, the same clock the LTDC calls `lcd`. The LVDS driver registers `clk_pix_lvds`, whose PHY PLL runs at 7 times the pixel clock (half per link in dual link). No numeric PLL limit was read | `stm32mp255.dtsi` `dsi` node; `lvds.c` (recorded in the two-output note, claims 13 and 14) | read from source |
| The 150 MHz pad limit is a ceiling on the pixel clock of the mode, not a function of the number of layers: no code ties the allowed pixel clock to the layer count, layer formats or sizes | `ltdc.c:2320-2368` (6.6) has no layer input | inferred (from the absence in the function read) |
| What pixel rate a 1920x1080 mode needs (about 148.5 MHz at 60 Hz for the CEA timing) sits just inside 150 MHz; this is arithmetic on a standard timing, not a statement of the source. Whether the clock tree can actually round to 148.5 MHz and hold it is **not measured** | `ltdc.c:2343-2344` (6.6) for the limit | inferred |

## 2. Per-layer FIFO, burst and threshold settings

| Fact | Where | Tag |
| --- | --- | --- |
| `st,burstlen` is read for the MP25 compatibles as `max_burst_length = mbl / 8` (0 if the property is absent) and written to `LTDC_L1BLCR` for every layer at plane update | `ltdc.c:2653-2662`, `1964-1966` (6.6 recorded pin); `2656-2664`, `1970-1972` (v6.18) | read from source |
| `st,burstlen` is not in the binding (`additionalProperties: false`) and is not set in `stm32mp251.dtsi`, `stm32mp255.dtsi`, `stm32mp257.dtsi`, `stm32mp25xf.dtsi` or `stm32mp257f-dk.dts`. So with these files the burst length written is 0. What register value 0 means (hardware default burst, or a minimum) is the reference manual's, which was not read | binding `st,stm32-ltdc.yaml:14-18`, `163`; DT files searched (via the earlier notes) | read from source (absence); inferred (that the written value is 0) |
| Mainline v6.18 has no `st,burstlen` code and never writes the burst register | `ltdc.c` v6.18 (recorded in the full-source note) | read from source |
| The FIFO underrun threshold `LTDC_FUT` is a single controller-wide register, not per layer. `fifo_threshold` starts at `FUT_DFT` (128) at probe, is written on every CRTC enable, and only when `caps.fifo_threshold` is set (true for the 4.x block). Nothing in the DT or the driver changes it | `ltdc.c:264`, `1331-1334`, `2745-2750` (v6.18); `267`, `1332-1335`, `2740-2745` (6.6); enable write `1274-1276` (tree not recorded) | read from source |
| The code does not state what 128 means in bytes or words; the unit and the effect on tolerance to memory latency are the manual's | `ltdc.c:267` (6.6) | inferred |
| Per-layer FIFO depth is not in the driver or the DT. `struct ltdc_caps` has fields for layer count, register offsets, bus width, formats, `pad_max_freq_hz`, IRQ count and feature flags, but no FIFO size or bandwidth field | `ltdc.h` `struct ltdc_caps` (full-source note) | read from source |
| The line-buffer and FIFO sizes of the hardware are therefore **not measured** and not known from source | | inferred |
| Underrun, transfer error and rotation underrun are only counted by the IRQ thread (`transfer_err`, `fifo_err`, `fifo_warn`, `fifo_rot`) and warned at the next plane update; the driver does not stop, reset or reconfigure anything on them (details in [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md)) | `ltdc.c:1029-1035`, `2020-2038` (6.6; v6.18 is `1028-1034`) | read from source |
| On the MP25 (threshold hardware) the warning counter is never turned into a message; only a real underrun error prints `ltdc fifo underrun: please verify display mode`. An approaching limit is therefore silent | `ltdc.c:2026-2044` (v6.18); `ltdc.c:2020-2038` (6.6) | read from source |

## 3. Bandwidth and layer-count checks in atomic_check

| Fact | Where | Tag |
| --- | --- | --- |
| There is **no bandwidth check** in `ltdc_crtc_atomic_check` or the plane `atomic_check`. 6.6 and v6.18 agree | `ltdc.c:1372` (6.6) and `ltdc.c:1371` (v6.18); diff note row 52 | read from source |
| The CRTC check only rejects an unsupported CRTC rotation setting and similar state, not a sum of layer bytes per frame; the plane check validates format, size equality or upscaling, and position (scaling checks: the source must not be larger than the destination; YUV cannot be scaled; layers without the scaler need equal sizes) | `ltdc.c:1585-1602` (v6.18 recorded pin) | read from source |
| The scaling factor `((in-1) << 12) / (out-1)` is masked to 16 bits; there is no code cap on the upscale factor, and no cap tied to the number of enabled layers | `ltdc.c:1609-1616` (6.6); `1611-1618` (v6.18) | read from source |
| The plane check does not sum bytes read per second across layers. So the number of layers that can scan out without underrun is **not decided by the driver**: any combination the format and scaling checks accept is committed | `ltdc.c:1585-1602` (same lines in 6.6 and v6.18) and the absence of any sum | inferred |
| Layer count is `LTDC_LCR` read at probe and clamped to `LTDC_MAX_LAYER` (4). The DT has firewall children `l1l2` (RIFSC 119), `l3` (120) and `rot` (121) and no `l4`. If the `l3` firewall is denied, `nb_layers` is decremented and the layer is not exposed | `ltdc.h:14-15`, `ltdc.c:2415`, `2417-2468` (decrement `2459`) (6.6); DT `stm32mp251.dtsi:2148-2170` (v6.18) | read from source |
| That the board's `LTDC_LCR` gives three layers is not in the source; it follows from the DT children (layer count is a register value). The board topology note records the layers the board exposes | | inferred |
| Maximum framebuffer size: `STM_MAX_FB_WIDTH` and `STM_MAX_FB_HEIGHT` are 2048, used as the DRM `mode_config.max_width` / `max_height`. This bounds a framebuffer, not the scaled destination and not the number or total area of layers | `drv.c:35-36`, `94-98` (v6.18; same definitions in 6.6 per the full-source note) | read from source |
| Layers scan out concurrently by hardware design (each enabled layer has its own layer enable, and `LTDC_L1BFCR` blends them in `normalized_zpos` order); no code serialises layers or limits how many are enabled at once. Memory traffic therefore scales with every enabled layer, which is a design consequence, not a source statement | `ltdc.c:1836-1837` (6.6; v6.18 `1842`; zpos into `LTDC_L1BFCR`); blend note [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md) | inferred |
| The plane check does not clip a plane to the CRTC, so a layer wider or taller than the mode is not reduced to the visible area by this check (plane geometry limits are the subject of another note) | not read here | inferred (not read; only that no bandwidth term appears in the code read) |
| Rotation uses a rotator and, for 90/270 degrees, a reserved `rotation-memory`. `rotation-memory` is set in none of the DT files read, so `crtc_rotation` is cleared and no extra rotator traffic exists on that tree | `ltdc.c:2820-2826` (6.6); `2825-2831` (v6.18); `stm32mp257f-dk-resmem.dtsi:174-182` (reserved regions not referenced) | read from source |

## 4. Bus clock, interconnect and DT settings

| Fact | Where | Tag |
| --- | --- | --- |
| The LTDC node (`display-controller@48010000`) has two clocks: `lcd` = `CK_KER_LTDC` and `bus` = `CK_BUS_LTDC`, reset `LTDC_R`, power domain `d1_pd`, and two GIC SPI interrupts (158, 159). `status = "disabled"` in the SoC file, `okay` in the board dts | `stm32mp251.dtsi:2148-2170` (v6.18); `stm32mp251.dtsi:2150-2176` (6.6); board `stm32mp257f-dk.dts:645-663` | read from source |
| The MP255 file adds the clocks `ref` (`<&syscfg>`) and `lvds` (`<&lvds>`). No `assigned-clocks`, `assigned-clock-rates` or `assigned-clock-parents` appear in `stm32mp255.dtsi`, so the DT sets no kernel-clock rate | `stm32mp255.dtsi:30-33`, `124`, `138` | read from source |
| The driver only enables the `bus` clock (and `lcd` / `ref` / `lvds`) and does not set a rate on `bus`: `CK_BUS_LTDC` is the AXI/APB-side gate for register and master access. Its frequency is not chosen by the LTDC driver. What fixes that frequency (the RCC parents and dividers) was not read | `ltdc.c` `ltdc_load` clock handling (v6.18 note: only the `bus` clock for MP251/MP255); `ltdc.c:1954-1955` is mainline v6.18 (`7d0a66e4`), not ST's driver; the ST line numbers for the clock handling were not recorded | read from source (that the driver sets no bus rate); not read (the RCC) |
| There is no `interconnects`, `dma-ranges`, `iommus`, QoS, `st,axi-*`, `max-bandwidth` or `memory-region` property on the LTDC node in the three DT files read. The binding has no such property either. So the DT gives no AXI port selection, priority or bandwidth cap for the LTDC master | binding `additionalProperties: false`; DT searched (full-source note) | read from source (absence in files read) |
| The only memory the LTDC node is associated with is the firewall state: `ltdc-sec-layer` (8 MiB) and `ltdc-sec-rotation` (16 MiB) are `no-map` reservations in the resmem file, referenced by nothing | `stm32mp257f-dk-resmem.dtsi:174-182` | read from source |
| RIFSC access controllers (`&rifsc 80` common, `119` for `l1l2`, `120` for `l3`, `121` for `rot`) decide which layers the Linux side may use; they are an ownership mechanism, not a bandwidth one. A layer denied by RIF never reaches the plane count | `stm32mp251.dtsi:2148-2170`; `ltdc.c:2459` (6.6) | read from source |
| The DDR controller and the interconnect between the LTDC master and DDR (arbitration, port width, QoS registers) are not described in any file read. Whether other masters (GPU, ISP, video codec) compete for the same DDR bandwidth is hardware knowledge outside these sources | | inferred (not read) |
| `bus_width` in `struct ltdc_caps` is a field of the output pad width (bits per pixel clock on the pins), not the memory bus width | `ltdc.h` `struct ltdc_caps` | inferred |

## 5. What bounds simultaneous scan-out, from source

| Limit | From source | Tag |
| --- | --- | --- |
| Number of layers | At most `LTDC_MAX_LAYER` = 4, in practice `LTDC_LCR` less any RIF-denied layer; the DT shows no `l4` | read from source |
| Pixel clock of the mode | At most 150 MHz at the pad, one clock, one parent, one CRTC | read from source |
| Framebuffer size | At most 2048x2048 per framebuffer | read from source |
| Scaling | Upscale only, only on layers whose scaler bit is set, never for YUV; no numeric upper bound in code | read from source |
| Memory bandwidth, line buffering, DDR share | No limit, check or tunable in the driver or DT except `st,burstlen` (absent, so 0) and the single `LTDC_FUT` threshold (128). The real limit is the controller's FIFO against DDR latency and bandwidth. Its value is **not measured** | read from source (what is absent); inferred (that the limit then lies in hardware) |
| Failure when the limit is exceeded | A running layer set that the memory path cannot feed gives FIFO underrun interrupts. They are counted and warned only; no KMS error is returned and no commit is refused | read from source |

## Implications for the engine's plane budget (composition-drm Stm32Ltdc profile)

This section says only what follows from the rows above. It does not edit `crates/composition-drm`.

1. **The kernel will not refuse a combination for bandwidth.** The driver has no bandwidth or total-area check (section 3). A budget in the engine therefore cannot rely on `DRM_MODE_ATOMIC_TEST_ONLY` to find the bandwidth ceiling: a test commit that passes does not show that the scan-out can be fed. This follows from the absent check; it is read from source for the driver and inferred for the engine's test-only probing.
2. **A violation is silent to KMS.** Underruns are counted and warned in `dmesg` only (section 2); the page-flip event still arrives. Any engine rule that wants to detect an overloaded layer set needs an out-of-band signal (kernel log, the `state` debugfs counters, or a picture/CRC check), not a commit error. Read from source.
3. **Hard numeric bounds the profile can state from source:** at most 4 layers by the driver constant, with 3 expected on this SoC from the DT (inferred, the register decides); a pixel clock of at most 150 MHz at the pad; framebuffers of at most 2048x2048; upscale only. The profile's existing plane count and size claims are consistent with these as far as the rows go; whether the profile states the 150 MHz and 2048 limits was not checked in this item.
4. **No source figure for a per-layer or total bandwidth budget exists.** An engine budget in bytes per second, or a rule such as "at most N full-screen XRGB layers at 1080p60", has no source behind it. Any such number must be marked not measured until a board session measures it (underrun counters with all layers enabled at the largest mode). Until then a conservative budget is a policy choice, not a fact.
5. **Format and size drive the load, by construction.** Per-layer reads scale with bytes per pixel times the area read per frame, so 32-bit RGB layers cost more than 16-bit or YUV layers of the same size, and a layer scaled up reads only its (smaller) source. This is arithmetic on the pixel formats and the scaling rule, not a measured result; it is inferred. The resulting ranking can be used to prefer fewer or smaller layers when the engine has a choice, with no figure attached.
6. **The two output routes do not add bandwidth rows.** The one CRTC and one `pixel_clk` mean the budget is per CRTC at one mode, whichever of DSI or LVDS is selected; the LVDS route rounds on the LVDS PHY clock and DSI on `CK_KER_LTDC` (section 1). Read from source; whether the achievable rate differs between the routes is not measured.
7. **`st,burstlen` and the underrun threshold are the only tunables**, and both are outside the engine's reach (DT and driver). The profile should not offer a knob for them. Inferred from the sections above.
8. **Not decided here:** whether the DDR share left by the GPU and other masters reduces the usable layer count at 1080p. The sources read do not describe it (section 4).

## Open items for a later read or a board session

- Re-read every line marked "recorded pin" against a checkout of the two pinned commits (this item could not fetch them).
- Read the STM32MP257 reference manual for the LTDC FIFO size per layer, the unit of `LTDC_FUT`, the meaning of `LTDC_L1BLCR` = 0, and the AXI master and DDR QoS description.
- Read the RCC clock-tree description for the rate of `CK_BUS_LTDC` and the parent and range of `CK_KER_LTDC`.
- A board session that raises the number of layers and the mode size while reading the `state` debugfs counters and `dmesg` would give the first measured bandwidth figure: **not measured** today.
