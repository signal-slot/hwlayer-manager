# Next MCU candidate for SoW WP4 / §5.4 (M3-06): input for the owner

Date: 2026-11-29. **Status: this is input for the owner's decision, not a decision.** It is a desk synthesis. Nothing here was tried on hardware: no board for any of the three targets exists on the farm, and no device was used. It reads only documents already in this repository and fetched no upstream source. It counts toward none of M1, M2 or M3.

## Tags and sources

- **read from source** = the cited repository document states it. That document in turn cites the upstream repository, commit and line (see the "Trees" or "Pinned" sections of each).
- **inferred** = a conclusion drawn here from those rows, or a fact that needs a manual that no source doc had.

Short names (all in `docs/`, except SoW and the test file):

| Short | File |
|---|---|
| SoW | `SoW.md` |
| RT | `rt1170-lcdifv2-source.md` |
| RA | `ra8p1-glcdc-source.md` |
| H7 | `stm32h7-ltdc-source.md` |
| CM | `mcu-candidates-contract-map.md` |
| T | `crates/composition-core/tests/mcu_candidates.rs` |

"§n" is a section number of that document. The board facts in section 3 that no repo doc cites come from an earlier read of upstream Zephyr board support and are tagged inferred. Every limit the source docs state carries over: none of them read a Reference Manual (RT, RA, H7 each say so).

## 1. Criteria and their SoW lines

SoW §5.4 (`SoW.md:194-204`) lists five candidates (`SoW.md:196-202`; the heading line says they depend on board availability and hardware verification, `SoW.md:196`) and says a backend is implemented only after documenting five things (read from source, `SoW.md:204`). The WP4 bullet that names the next MCU candidate (`SoW.md:276`) names only RT1170 and RA8P1 and repeats "subject to board availability"; STM32H7 is in §5.4 only (read from source):

1. the SoC's actual display topology;
2. plane, format, scaling and alpha restrictions;
3. framebuffer memory accessibility;
4. synchronization semantics;
5. a testable board configuration.

Board availability is not a sixth item of `SoW.md:204`; it is the condition on the whole list (`SoW.md:196`, `:276`) and is scored separately here. Items 1 to 4 are covered, at desk level, by RT, RA and H7 and joined to the model by CM. Item 5 and board availability are scored below. The table in section 2 uses five axes that group these: board availability (5 and the condition), Zephyr driver maturity (5, and what a backend can build on), plane count (1, 2), latch/VSYNC semantics (4) and fit to the contract (2, 3, 4 against the code). Memory (3) is the same task on all three (alignment, D-cache clean before scan-out, external RAM) and does not separate them; see section 2, note on memory.

## 2. Score table

Each cell: a short reason, section pointer, tag. "R" = read from source, "I" = inferred. No target scores on the farm axis: none has a board here today.

| Axis | i.MX RT1170 (LCDIFv2) | Renesas RA8P1 (GLCDC; RA8D1 where RA8P1 has no source) | STM32H7 (LTDC + DMA2D) |
|---|---|---|---|
| Board availability | None on the farm (RT §7) **R**. Needed: MIMXRT1170-EVK (or EVKB) with the RK055HDMIPI4MA0 MIPI panel shield, cm7 target (RT §7 names it) **R**; that it is the strongest-supported pairing upstream (a shield, a CI fixture name, an LVGL sample) is **inferred** | None on the farm (RA §8) **R**. Needed: EK-RA8P1 (cm85 or cm33 variant) plus a panel; the board files read have no panel node, no `zephyr,display` and no enabled `&lcdif`, but two in-tree shields for the cm85 variant do enable `&lcdif`, name a panel and choose `zephyr,display`: `rtkmipilcdb00000be` (MIPI DSI, 480x854) and `rtklcdpar1s00001be` (parallel RGB, 1024x600) (RA §8) **R**; that the board files alone are not enough is **inferred**, and which display kit Renesas ships with the EK is not in the files read (RA §8) **I** | None on the farm (H7 §10 question 12) **R**. Needed: a discovery board with a parallel RGB LTDC panel, `stm32h7b3i_dk` or `stm32h750b_dk`: both have a DT-enabled panel and SDRAM in Zephyr (H7 §7 table) **R**; that they are the right boards for a first step is H7 §7's own **inferred** pick |
| Zephyr driver maturity | eLCDIF driver has events and PXP rotate; LCDIFv2 driver drives layer 0 only, calls no blend function, registers no event callback (RT §6) **R**; that the LCDIFv2 driver is new (a 2026 copyright is the only hint) and the eLCDIF one mature are **I** (RT §6, topology summary). A two-layer backend needs HAL calls beside it or a new driver **I** | `display_renesas_ra` uses layer 1 only, one framebuffer, no layer API; layer 2 and fade reachable only through FSP calls the driver does not make (RA §7) **R**. Board support: no display config in the EK-RA8P1 or EK-RA8D1 board files themselves, but in-tree shields with panels and test configs exist for EK-RA8P1 (RA §8) **R**; the Zephyr framebuffer is `__aligned(8)` where FSP wants 64 bytes, and how the build satisfies it is open (RA §6, open question 7) **R**. The driver is single-layer, like the other two **R** | `display_stm32_ltdc` uses layer 1 only, `LayerCfg[0]` hard-wired, reload immediate (H7 §6) **R**; DMA2D node present, no Zephyr driver: the `drivers/display/` and `drivers/dma/` listings were read at the pin, and "no use anywhere in the tree" is **I** because the tree was not grepped (H7 §4) **R**. Best board coverage of the three: two boards with enabled panels (H7 §7) **R** |
| Plane count | 8 layers; Zephyr uses 1 (RT §2.2, §6) **R**. No scaling call in the HAL; packed YUV 4:2:2 only, no NV12 (RT §2.2) **R**; that the hardware has no scaler is **I**, RM unread (RT §2.2, open question 3) | 2 layers over a background; Zephyr uses 1 (RA §2, §7) **R**. No YUV (RA §3), no scaling (RA §2: a layer rectangle is a window of its own buffer) **R** | 2 layers; Zephyr uses 1 (H7 §2, §6) **R**; part-dependent, not checked per part (H7, open question 4) **R**. No scaler register (H7 §2) **R**, so no scaling is **I**; no YUV: the macro absence (`YCEN`, `YHQEN`, `LTDC_LxPCR`) is **R** in all 21 LTDC-bearing CMSIS headers at cmsis@693f8f0a, that the silicon has no YCbCr path is **I** (H7 §2) |
| Latch / VSYNC | The HAL comment says shadowed layer registers update "on VSYNC of next frame", the trigger takes a layer index, and Zephyr treats the vertical-blanking interrupt as its completion signal (RT §4) **R**; that the latch is per layer, and that the header's "VSYNC of next frame" and the LUT's "next vertical blanking period" are one instant, are **I** (RT §4, open). What happens when the trigger is missed or late is not stated by the HAL (RT §4) **I**. That a second write overwrites the pending one is not in RT; CM §2.1 reports it **I**. Atomic across layers: open (RT §4, open question 2) **I** | Per-layer valid bit (`PVEN`); a change while it is set is refused with `FSP_ERR_INVALID_UPDATE_TIMING` (RA §5) **R**. That the hardware applies the values at the next frame and clears `PVEN`, that the line-detect event sits near the end of the active area, and that there is no atomic multi-plane commit are **I** in RA §5 | One `SRCR` reload register for the whole block; Zephyr uses immediate reload from the line interrupt at line 0, not vertical-blanking reload (H7 §3, §6) **R**. That one reload covers both layers atomically, and that a write overwrites until the reload (CM §2.3), are **I** (H7 §3) |
| Fit to `Capabilities` and the twoplane hooks | Fits two layers; per-layer latch is the risk; `scaling = None`, plane alpha yes, z direction open (CM §2.1, §3.3, §4) **I**. Video + UI works only with packed YUV, no NV12 (CM §4) **I** | Fits two layers only with work: the twoplane backend hard-codes `replace_pending = 1` and a premultiplied safety plane, neither true on GLCDC (CM §3.3 points 1, 2) **R** for the hard-coding, **I** for the consequence. Overlay must be straight alpha (CM §4) **I** | Simplest latch fit of the three: constant alpha, straight-alpha overlay, one reload for both layers (CM §2.3, §3.3 point 6) **I**. The premultiplied overlay is open: the equation needs RM0433, unread (H7 §2), Zephyr sets both factors to `PAxCA` (H7 §6), and T leaves `Premultiplied` out of every plane (T finding 13) **I** |
| Overall reading of the axes | Most layers and richest blend, weakest Zephyr stack for more than one layer, best-supported board pairing **I** | Weakest on fit; board support only through shields; its driver is single-layer like the others **I** | Simplest model, two boards ready in Zephyr, fewest layers and no YUV **I** |

Notes.

- **Memory** (criterion 3). All three need aligned layer addresses (64 byte on RT and RA, 32 byte on H7), a D-cache clean before scan-out and, usually, external RAM (RT §5, RA §6, H7 §5) **R**, except that RA's D-cache clean is **inferred** (the M85 cache is not from a read file; Zephyr's RA driver has no cache call, RA §6). RT and RA's MPU attributes and bus bandwidth are open questions (RT open question 4, RA open questions 4 and 10) **R**. H7 additionally has an FMC speculative-read workaround (CM §5 item 12) **R**. It does not rank the three.
- **2D helpers** (PXP, DRW, DMA2D) are not scan-out planes, and the model has no place for them (CM §5 items 10, 11) **R**; that DMA2D writes to memory only is **I** (H7 §4, from its mode list). PXP can scale and rotate (RT §3) **R**; that DMA2D neither scales nor rotates is **I** (H7 §4, no such mode, RM0433 unread); Zephyr uses DRW in no display path (RA §4) **R**. A "compose into one buffer" fallback is a separate design on every target **I**.
- **Host test values** in T model the same topologies as `Capabilities` and are tagged inferred from the source docs there **I**; this file read T's header and scene tests but did not run them. CM §7 point 7 has settled the two disagreements this note used to leave open **R**:
  - `replace_pending`: T still sets it `false` for all four candidates and calls that the safe reading, not a doc statement (T header, finding 1) **R**. CM keeps `true` for eLCDIF, LCDIFv2 and the LTDC (CM §2.1, §2.3) and records a `Finding:` that the tests disagree **R**; it keeps `false` for the GLCDC, where T and CM agree (CM §2.2) **R**. So the disagreement stands for three of the four, and CM names the tests as the side to change (a later item) **R**. The `true` is CM's reading of RT §4 and H7 §3, which show shadowed registers and no refusal **I**.
  - UI + priority layer on RA8P1: no disagreement is left. CM §4 and §7 point 7 split the scene: a per-pixel-alpha overlay fits (straight alpha); a constant-alpha overlay does not map to a plane and is composed **R**. T's `scene3_priority_layer_glcdc_has_no_constant_alpha` (`plane_alpha = false`) pins the second case and matches CM **R**. No test change is needed for this scene **I**.
- **Model gaps shared by all three** (CM §5, §7): no reload-mode or latch-group field, no CLUT or palette, no background-colour plane, no 2D-engine path, no alignment or memory region field **R**.

## 3. Recommended order, and what would change it

This is a recommendation for the owner to take or reject, not a decision.

1. **First: STM32H7 for the simplest backend work, or RT1170 for the broadest board and layer support.** The two cannot be ranked on the axes alone **I**. They differ in what they risk:
   - **STM32H7 has the lowest latch risk, not a settled contract fit.** Its latch is one global reload, which matches the twoplane "writes reach the panel together" rule; but CM reads the premultiplied overlay as open on H7: Zephyr sets both blend factors to `PAxCA`, which is straight alpha (CM §2.3, §5 item 23, §7 point 1; H7 §2, §6) **R**, and T models `Premultiplied` for no plane (T finding 13) **R**. RT1170 has the same open premultiplied question (CM §5 item 23) **R**, so this does not separate the two. H7 has two discovery boards with enabled panels in Zephyr (H7 §7) **R**. The "writes reach the panel together" match is CM §3.3 point 6 **R** for the contract text, **I** for the H7 side. Its limits: two layers, no YUV, immediate reload in Zephyr, so a tear-free commit means leaving the Zephyr driver's path **I**.
   - **RT1170 has the strongest board pairing and the most layers**, which is what the SoW "video + UI" and "unsupported geometry" scenes need if a PXP pass is accepted; but its stacking direction and cross-layer atomicity are open (RT open questions 1 and 2) **I**, and Zephyr's LCDIFv2 driver is layer 0 only (RT §6) **R**.
   - Recommendation: **RT1170 first if the owner will buy one EVK** because the board pairing is the most testable (a shield with board files, a documented panel, and the PXP enabled in the board DTS, RT §7) **R**, with the strong-support claim itself **inferred**. **STM32H7 first if the aim is to get a second backend into the twoplane contract with the fewest changes** **I**.
2. **Last: RA8P1.** Weakest fit (two twoplane assumptions fail, CM §3.3), thinner Zephyr board support (display only through shields, none in the board files; framebuffer alignment 8 vs FSP 64, RA §6, §8) and unconfirmed RA8P1 silicon limits (RA §1, open question 3) **R**. Treat RA8D1 as the stand-in only for the GLCDC code path, which FSP shares **R** (RA §9, **I** for the conclusion).

What would change this order:

- A board for any one target on the farm: that target moves up, since the "testable board configuration" criterion (`SoW.md:204`) would then be met **I**.
- A Reference Manual read that settles RT1170's stacking direction and shadow-load atomicity (RT open questions 1, 2): RT1170 would then lose its main contract risk **I**.
- Upstream Zephyr extending `display_mcux_lcdifv2.c` beyond layer 0, or a decision to build a new C layer over the HAL on all targets (RT open question 6) **R**: Zephyr maturity would stop being a separator **I**.
- A change to `backends/twoplane` so `replace_pending` and the premultiplied claim come from the hardware description (CM §7 point 2) **R**: RA8P1 would then fit as a two-plane target **I**.
- The owner accepting a PXP, DMA2D or DRW fallback into the model: a model change, not a backend one (CM §5) **I**.
- Confirming which display kit ships with EK-RA8P1 and that it matches an in-tree shield (RA §8): RA board support would rise **I**.

## 4. Open questions for the owner

1. Is a third-target board added to the farm: the MIMXRT1170-EVK with the RK055 MIPI shield, EK-RA8P1, or an STM32H7 discovery board (`stm32h7b3i_dk` or `stm32h750b_dk`)? Without one, the farm cannot meet the "testable board configuration" criterion (`SoW.md:204`) for any of the three **I**.
2. If only one board: which? The table's two lead candidates are RT1170 (board pairing, layers) and STM32H7 (contract fit, simplicity) **I**.
3. Is a Reference Manual desk pass (RT1170 RM, GLCDC user's manual chapter, RM0433 with AN4861) wanted before any backend, as CM §7 point 5 suggests? RT, RA and H7 each say the manual was not reachable **R**.
4. Is the video + UI WP0 scene required on these targets? If yes, RA8P1 and STM32H7 fail it unless the video is RGB, and RT1170 needs packed YUV or a PXP pass (CM §4, itself tagged inferred there) **I**.
5. May `backends/twoplane` change to take `replace_pending` and the premultiplied claim from the hardware? It decides whether GLCDC is a candidate at all (CM §7 point 2) **R**. This file touches no code.
6. Should a 2D-engine (PXP, DMA2D, DRW) path enter the model, or stay backend-internal (CM §5 items 10, 11)? **R**
7. M3-06 in `docs/open-issues.md` is not edited here; the row text change belongs to the item that owns that file **R** (CM §7 point 6).

## 5. Not done

Nothing is marked TODO. Not covered: any manual-level fact, any run on a board, and any re-check of the upstream citations (those belong to the source docs and their citation checks).
