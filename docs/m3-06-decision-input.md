# M3-06: what the M1 result says for the third-target decision

Written 2026-11-29. **This document does not decide M3-06.** It collects what the repository states, so the owner can decide. No device was used and no hardware fact is new: each claim carries the source it was copied from, in square brackets. Tags inside the sources keep their meaning: **S** = read from source, **I** = inferred, **obs** = observed on a board. "Not recorded" does not mean "does not exist".

Sources, short names (all in `docs/` unless noted):

| Short | Document |
| --- | --- |
| M1 | [`m1-imx95-report.md`](m1-imx95-report.md) (read at the integration tip, 2026-11-28 verdict; plan 453 owns it, so re-read it before deciding) |
| OI | [`open-issues.md`](open-issues.md) |
| RM | `3ec4792b:docs/m3-roadmap.md` |
| OPT | [`m3-06-third-target-options.md`](m3-06-third-target-options.md) |
| RT | [`rt1170-lcdifv2-source.md`](rt1170-lcdifv2-source.md) |
| RA | [`ra8p1-glcdc-source.md`](ra8p1-glcdc-source.md) |
| MAP | [`mcu-candidates-contract-map.md`](mcu-candidates-contract-map.md) |
| SoW | [`../SoW.md`](../SoW.md) |

## 1. The rule the decision is made under

- M3-06 is the optional third target (i.MX RT1170 or RA8P1). Its closing condition is "Decision recorded after M1; not required for M3" [OI M3-06; RM M3-06].
- Implementation is optional until i.MX95 is demonstrated, and M1 and the M2 feasibility decision are to be complete [OPT §1, quoting SoW §8 WP4 and §13].
- A backend is implemented only after documenting display topology, plane/format/scaling/alpha limits, framebuffer memory accessibility, synchronisation semantics and a testable board configuration [OPT §1, quoting SoW §5.4; RM M3-06].

## 2. What M1 says: done and not done

### Done (all on one board, hardware evidence dated 2026-11-27 and 2026-11-28)

- Overall verdict: M1 passed; the exit rule (real multi-plane composition on i.MX95 verified on the board, condition 3) is met. Conditions 4 and 7 are passed with stated gaps [M1 "Overall verdict"].
- Condition 1 (host and cross builds), 2 (topology observed), 3 (two planes with camera pictures, z-order, alpha, not a flattened buffer), 5 (ordering and release after latch, 3000 frames, 0 dropped), 6 (kernel lease and drm-lease-manager) are passed [M1 "Verdicts"].
- The camera judge `scripts/camera-check.py` was used for M1, with rectification [M1 condition 3].

### Not done or limited

- The board is a Toradex Verdin iMX95 on a Mallow carrier, not an NXP EVK; whether it counts as "equivalent" is the project owner's decision [M1 intro].
- Condition 4: no kernel `TEST_ONLY` refusal was obtained, so planner and kernel were never seen to disagree [M1 condition 4, "Open items"].
- Condition 5: 2-buffer case, content read-back and kernel vblank timestamp not done [M1 "Open items"].
- Condition 3: no `--flatten` control run [M1 "Open items"]. Condition 6: Weston coexistence and daemon-side revocation not covered [M1 condition 6].
- Condition 7: module and carrier revisions, CPU and memory of drm-lease-manager, CMA during a run, input-to-photon latency not measured [M1 condition 7].
- M2 (i.MX95 Zephyr) is not started [M1 "M2"]. Open rows M2-01 to M2-12 remain: display ownership between A55 and M7 is open, the stock Zephyr `socionext,dpu` driver is single-framebuffer, no latch signal under Zephyr is verified, and no firmware fills the twoplane hooks for the DPU on a board [OI M2-01, M2-03, M2-04, M2-05]. The M7 run was skipped, not failed, at the remoteproc gate [OI M2-08].
- The AM62P board run (M3, issue #12) is "queued, not done" in M1; M3-01 to M3-05 are all "not verified on hardware" [M1 "M3"; OI M3 state]. Later plan items may change this; check `3ec4792b:docs/m3-roadmap.md`.
- `open-issues.md` has no M1 rows: it states M1 itself is not covered and points to the M1 report [OI intro]. The M1 open items are therefore only in the M1 report.

### What this means for the SoW condition (stated by the sources, not concluded here)

- The Linux half of the SoW condition is met (M1 exit rule). The MCU half (M2) is not started [M1; OI M2 rows]. SoW §13 ties optional targets to M1 *and* the M2 feasibility decision being complete [OPT §1]. Whether "after M1" in `open-issues.md` M3-06 means M1 only or also M2 is not stated; see question Q1.

## 3. What SoW §5.4 asks for first, and what the repository has per candidate

Five items from §5.4, plus the board. Source docs on both candidates are desk studies of Zephyr and HAL source; neither read a reference manual, and neither used a device [RT header and Open question 7; RA "Trees" and Open question 3; MAP intro]. This supersedes the "name only" statement in OPT §3.1: the two source studies now exist and OPT was written before them [OPT §3.1; RT; RA].

### 3.1 i.MX RT1170 (eLCDIF and LCDIFv2, PXP)

| §5.4 item | Repository has | Gap |
| --- | --- | --- |
| Display topology | Two controllers on one DSI route, eLCDIF and LCDIFv2; the RT1175 has no display block; the default board controller is eLCDIF [RT §1, §7, topology summary; all S/I as tagged there] | Whether both controllers can drive different outputs at once is open [RT Q5] |
| Plane limits (formats, scaling, alpha, order) | LCDIFv2: 8 layers, RGB565/ARGB8888/ABGR8888/RGB888/packed YUV 4:2:2/CLUT, no NV12, 8-bit global alpha, Porter-Duff operators, no scaling in the HAL [RT §2.2 (S); MAP §2.1]. eLCDIF: one layer, no alpha [RT §2.1; MAP §2.1] | Stacking direction open; scaler absence unconfirmed; the premultiplied mapping unworked [RT Q1, Q3; MAP §2.1 (I)] |
| Memory access | 64-byte aligned buffers, D-cache clean before scan-out, default RAM on the EVK is external SDRAM [RT §5, §7; MAP §3.1] | MPU attributes and SEMC bandwidth unread [RT Q4] |
| Synchronisation | LCDIFv2 per-layer shadow load applied at the next frame start; blanking interrupt as completion signal; the stock Zephyr LCDIFv2 driver drives layer 0 only, no blend, no event callback [RT §4, §6 (S, topology summary I)] | Whether per-layer loads apply together at one VSYNC is open: a two-layer commit may split over two frames [RT Q2; MAP §3.2, §3.3 point 6 (I)] |
| Testable board set-up | Zephyr has `mimxrt1170_evk` cm7 and cm4 targets and the RK055 MIPI panel shield with cm7 files; the board to evaluate would be the MIMXRT1170-EVK (or EVKB) with an RK055 panel [RT §7 (S; board choice I)] | No such board is on the farm [RT §7; MAP §6 "Board on the farm"] |
| Fit to the twoplane contract | Fits two layers; per-layer latch is the risk; the Zephyr display driver does not give the hooks, so HAL calls or a new driver are needed [MAP §3.3, §6 (I); RT §6] | Reference Manual unread [RT Q7; MAP §7 item 5] |
| Other | A 2D helper, PXP, rotates, flips, scales and blends in memory only; the model has no place for it [RT §3 (S); MAP §5 item 10 (S for the model)] | |

### 3.2 Renesas RA8P1 (GLCDC, DRW; RA8D1 shares the code)

| §5.4 item | Repository has | Gap |
| --- | --- | --- |
| Display topology | One GLCDC node in both SoC trees; DSI host is a separate driver; one `r_glcdc.c` serves both SoCs [RA §1; MAP §2.2 (I for "one output")] | Per-SoC silicon limits unconfirmed; layer count per SoC needs the manual [RA §9, Q3] |
| Plane limits | Two layers over a background; ARGB8888, RGB888 in 32 bits, RGB565, ARGB1555/4444, CLUT; no YUV; no scaling; fixed order, layer 2 over 1; per-pixel alpha and fade ramp; no constant alpha; no premultiplied mode in the API [RA §2, §3 (S, order I); MAP §2.2] | Premultiplied is missing, so a premultiplied overlay would be blended wrongly without an error [MAP §3.3 point 2 (I)] |
| Memory access | Layer addresses a multiple of 64; Zephyr does no cache clean; Zephyr's framebuffer array is aligned to 8, not 64 [RA §6; MAP §3.1] | Cortex-M85 cache and placement unknown; how the build meets 64 is open [RA Q4, Q7] |
| Synchronisation | Per-layer valid bit; a second change is refused with `FSP_ERR_INVALID_UPDATE_TIMING` while pending; the event is a line detect near the end of the active area, not a VSYNC pulse [RA §5 (S); MAP §3.2 (I)] | Whether the bit clears at VSYNC or at line detect is open [RA Q3] |
| Testable board set-up | Zephyr has `ek_ra8p1` with cm33 and cm85 variants; no `zephyr,display`, no panel node and no enabled `&lcdif`; the pinctrl file and defconfigs were not read; no in-tree display sample was found; the matching board would be the EK-RA8P1 with a MIPI display kit and debug probe [RA §8 (S; board choice I)] | No such board is on the farm [RA §8; MAP §6]. The display kit and its pinctrl are unread [RA Q8, Q9] |
| Fit to the twoplane contract | **Does not fit as it is:** `backends/twoplane` hard-codes `replace_pending = 1` and a premultiplied safety plane, and GLCDC has `replace_pending = false` and no premultiplied mode. A port needs a software shadow in the adapter or a change to the backend so these two values come from `hw` [MAP §3.3 points 1-2, §7 item 2 (I)] | `backends/twoplane` would have to change |
| Other | DRW/D2 2D engine, no Zephyr consumer [RA §4 (S)] | |

### 3.3 Side by side, only what the sources state

- Both are desk-only; both lack a reference manual read and a farm board [MAP §6 last two rows; RT Q7; RA Q3].
- RT1170 has more layers and a YUV 4:2:2 path; the sources list a per-layer latch risk. RA8P1 has two layers, no YUV, a refused-while-pending latch and no premultiplied mode, which the twoplane contract cannot describe today [MAP §4, §7 items 1-2 (I)].
- Premultiplied blend is named the discriminator for the second plane [MAP §7 item 1 (I)].
- STM32H7 is in §5.4 but is not an M3-06 candidate; MAP maps it as a comparison and finds it the best fit to the contract (one global reload) [MAP §2.3, §3.3 point 6, §7 (I)]. Its source study [`stm32h7-ltdc-source.md`](stm32h7-ltdc-source.md) is the third of the MAP set. Whether it may be offered as a candidate is question Q2.

## 4. What the repository has that any MCU target would reuse

- The no-allocation core and the C API, and the twoplane C backend with its hook contract [MAP §1; OPT §3.1].
- The pattern of an MCU board test: `tests/board/am62p_r5f` and the i.MX95 M7 documents. None of it is material about these SoCs [OPT §3.1].
- The camera judge and its cross-board notes (X-05) [OI X-05].
- Not reusable as is: the Zephyr display drivers for both candidates (layer 0 or 1 only) [MAP §6 "Zephyr display driver"].
- The model gaps both candidates share: no CLUT/palette, background colour, chroma key, fade, reload mode, latch group or 2D-engine pass in `Capabilities` [MAP §5 (S for the model)]. MAP §7 item 3-4 says these should be recorded as findings, not modelled.

## 5. Questions the owner must answer

Each question says what the sources leave open. None is answered here.

- **Q1. Order.** Is the decision due after M1 alone (M1 is passed [M1]) or only after M2 as well? SoW §13 names both [OPT §1]; M2 is not started [M1; OI M2 rows]. If M2 is required, the decision waits on M2-01/M2-02 (display ownership and a board path for the M7), which are open [OI].
- **Q2. Scope (OPT C1).** Must the third target be an MCU, RT1170 or RA8P1, or may another target count (STM32H7 from §5.4, or a Linux DRM SoC with board records)? [OPT §2, §4 C1; SoW §5.4]
- **Q3. Board availability (OPT C2).** Will an MIMXRT1170-EVK (or EVKB) with an RK055 panel, or an EK-RA8P1 with a MIPI display kit, be provided, and how would the panel be seen (camera or other)? No such board is on the farm [RT §7; RA §8; MAP §6].
- **Q4. Manuals.** May the work include fetching the RT1170 Reference Manual and the RA8P1 user's manual? Both source studies stop at the HAL because the manuals were not reachable [RT Q7; RA Q3; MAP §7 item 5]. The §5.4 items that depend on them: RT stacking order, shadow-load atomicity, scaler absence, memory attributes; RA layer count, `PVEN` timing, M85 cache [MAP §7 item 5].
- **Q5. Contract change.** If RA8P1 is chosen, may `backends/twoplane` change so that `replace_pending` and the premultiplied claim come from the hardware hooks? Without it the backend cannot describe a GLCDC [MAP §3.3, §7 item 2]. If RT1170 is chosen, is a per-layer latch that can split a two-layer commit acceptable, or must the adapter hold it back? [MAP §3.3 point 6]
- **Q6. Display driver route.** Is a new C layer calling the vendor HAL (`LCDIFV2_*`, `R_GLCDC_*`) beside or instead of Zephyr's display driver acceptable? Zephyr's drivers use one layer, and RT Q6 asks whether upstream would extend the LCDIFv2 driver [MAP §6; RT Q6; RA §9].
- **Q7. Effort against open M1/M2/M3 work (OPT C6).** M1 lists open items [M1 "Open items"]; M2 and M3 are open [OI]. Is third-target work to start before the AM62P board run (M3-01) and the link in a real firmware build (M3-05) are done, or after? [RM]
- **Q8. What counts as the deliverable.** SoW WP4 says "optional third-target prototype" [OPT §1]. Is a host-checked desk result (a source study plus a mapped backend skeleton) enough, or must it run on a board? This matters because both candidates are desk-only today [MAP §6].
- **Q9. Which of the two, if any.** Not asked as a preference: the owner may record "none" in M3-06, as that row allows [OPT §4].

## 6. What this note does not do

- It does not choose RT1170, RA8P1 or "none".
- It does not edit `open-issues.md`, the roadmap, the M1 report or the option and source documents. The M3-06 row change belongs to the item that owns `open-issues.md` [MAP §7 item 6].
- It adds no measurement. Everything about the two candidates is read from source or inferred by the cited documents.
