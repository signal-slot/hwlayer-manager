# STM32MP25 public errata: entries touching LTDC, DSI, LVDS or the display path (read from source)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Date of writing: 2026-11-29. **Nothing here is a board result and no board was touched.** Every claim is tagged **read from source** (stated by the ST errata sheet named below, or by a repository document cited) or **inferred** (a conclusion drawn here). No row is a measurement.

## Source

| Item | Value |
| --- | --- |
| Title | "STM32MP23xx/25xx device errata", errata sheet for STM32MP23xx STM32MP25xx (read from source: page 1) |
| Document number and revision | **ES0598 - Rev 6 - May 2026**, 50 pages (read from source: page footer) |
| URL | <https://www.st.com/resource/en/errata_sheet/es0598-stm32mp23xx25xx-device-errata-stmicroelectronics.pdf> (downloaded 2026-11-29 without login: HTTP 200, a 2.1 MB PDF; no download gate) |
| Scope | Applies to STM32MP231x to STM32MP257x (A, C, D, F variants) with respect to the datasheet and reference manual RM0457. Silicon revisions: STM32MP25xx marking B (`REV_ID` 0b000000), Y (0b010001), X (0b010010). The STM32MP257 is a covered part (read from source: page 1, tables 1 and 2) |
| Pages read | Pages 1-6 and 28-31 by eye (first pass). Second pass, 2026-11-29: the whole PDF as text (`pdftotext -layout`, 2917 lines, same Rev 6 - May 2026 file, fetched again without login), searched for the terms in "Full-text search" below; the bodies of 2.3.9, 2.3.18, 2.3.19, 2.3.21, 2.3.24, 2.3.28 and 2.3.33 were read. Other bodies were read only where a search term hit |
| Status letters | A = applicable, workaround available; N = applicable, no workaround; P = partial workaround; `-` = not applicable (read from source: page 2) |

Which silicon revision the board carries is not recorded in the repository, so the status columns below cannot be tied to the board (inferred: no repository note of `REV_ID` was searched for beyond the STM32MP257 notes listed in "Repository records").

## Entry table: entries that touch LTDC, DSI, LVDS, the display clocks or the AXI path to LTDC

The summary table (page 4) has a function group "LTDC" with four entries. The same table has **no function group for DSI or LVDS** and no entry in any group whose title names DSI, LVDS, a display PLL or a pixel clock (read from source: the titles of tables 3 and 4, pages 2-6). The full-text search below found no further display-path entry in the detailed text either (read from source).

| Entry | Summary (title) | Status B / Y / X | Workaround (as written) | Could it explain a repository record? | Tag |
| --- | --- | --- | --- | --- | --- |
| 2.10.1 | Ongoing AXI write never completes if disabling LTDC. If LTDC is disabled during an AXI write transaction, the transaction never completes, which violates the AXI rules | A / A / A | Disable LTDC in this order: 1. disable the display, to avoid visual artefacts; 2. disable the rotation by clearing `ROTEN` in `LTDC_GCR`; 3. wait until the end of the next frame so no write traffic is ongoing; 4. disable LTDC by clearing `LTDCEN` in `LTDC_GCR` | See the paragraph "2.10.1 against the A6 FAIL" below: it concerns the AXI write path of the rotation feature and the disable sequence, not the engine's buffer state, and does not explain the A6 FAIL (inferred) | read from source (entry, page 28); inferred (relevance) |
| 2.10.2 | Layers cannot read YUV420 multibuffer data. The YUV semi-planar and full-planar modes of the layers are not functional; the YUV co-planar and RGB modes can be used | N / `-` / `-` | None | Relevant to NV12 on plane 42 (session C, "NV12 colours" still "not run"): NV12 is a semi-planar format. Status `-` for Rev Y and X means "not applicable", so only a Rev B part is affected. Which revision the board is, is unknown (inferred) | read from source (entry, page 29); inferred (relevance) |
| 2.10.3 | Rotation for wide landscape display can cause artefacts. Rotation is limited by display width, pixel clock and AXI clock. Functional cases given: 1920x1080 frame buffer to a 1080x1920 display at 150 MHz pixel clock and 400 MHz AXI clock; 720x1280 to 1280x720 at 75 MHz and 400 MHz; 768x1366 to 1366x768 at 85 MHz and 400 MHz. A display wider than 1366 pixels: "the rotation can cause artifacts" | N / N / N | None | Relevant only to the LTDC's own CRTC rotation path (`GCR_ROTEN`), which the repository's notes mention for the `IER_FURIE` rotation underrun. The recorded board output is 1920x1080 on `HDMI-A-1` and the repository records no use of CRTC rotation (inferred). It does not apply to the plane transforms of session C unless the driver implements a plane `rotation` property through that path, which is not established here (inferred) | read from source (entry, page 29); inferred (relevance) |
| 2.10.4 | Layer 1 cannot read YUV420 multibuffer data. The YUV semi-planar and full-planar modes of layer 1 are not functional; co-planar or RGB can be used | `-` / N / N | None | Layer 1 (the first LTDC layer) may be the plane that the repository calls plane 34 (primary plane; mapping of layer number to plane id not read in this note). For Rev Y and X, NV12 on layer 1 is not functional, so an NV12 scan-out on plane 34 would be expected to fail on such a part, and plane 42 would then be the NV12-capable one (inferred). Consistent with the repository's decision to test NV12 on plane 42, but the repository does not record that it was chosen for this reason | read from source (entry, page 29); inferred (relevance) |

Reading 2.10.2 and 2.10.4 together: on Rev Y and Rev X (entry status `-` in 2.10.2 and N in 2.10.4) only layer 1 loses semi-planar and full-planar YUV, and on Rev B all layers do (read from source: the status columns on page 4).

### 2.10.1 against the A6 FAIL

The A6 recovery FAIL in `stm32mp257-board-scenarios-2026-11-28-trace.md` is that buffers 5 and 6 stayed in state `Scanning` in the engine after the loss was reported, in both `--loss master` and `--loss disable`; the loss was reported, the next run relatched 177 of 177 commits and the CRTC was active at the end (read from source: that file). That is a record of engine bookkeeping. Nothing in it shows an AXI hang, a frozen LTDC or a failed disable, so erratum 2.10.1 is **not an explanation** (inferred).

Update 2026-12-08: the rerun in [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md) (main `eee299cb`, after the `still_busy` change of `52dbfb7`) printed `A6 display-recovery PASS` (read from source: that file). Whether the engine leaves `Scanning` buffers after a refused commit stays as that file and [`a6-recovery-compare.md`](a6-recovery-compare.md) say (buffers 7 and 8 stay `Scanning`; contract or defect is open). The 2.10.1 analysis above is unchanged: no hardware stall is recorded (inferred).

What can be said about the disable path (inferred, combining two documents):

- The kernel's CRTC disable, as read in [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md) (section on modeset), disables every layer, forces an immediate reload and then clears `GCR_LTDCEN` and `GCR_ROTEN` (read from source: `ltdc.c:1282-1336` as cited there). That note lists no wait of one frame between those steps, and the erratum's workaround asks for one. Whether the driver at that commit has such a wait was not re-read for this file; it would need `ltdc.c` re-read against step 3 of the workaround (not reached).
- A CRTC disable happens in A5 (mode switch) and in A6 (`--loss disable`). If the erratum bites, the hardware effect would be an AXI write that never completes, which could stall the memory master or the next enable. The repository records neither a stall nor a timeout, and A6 `--loss disable` recovered (read from source: the trace file). So there is no record the erratum explains (inferred).
- The erratum's trigger is an AXI **write**. The LTDC's normal scan-out only reads the framebuffer. The write traffic the erratum has in mind is the rotation path (step 2 of the workaround clears `ROTEN` first), which the recorded runs do not use (inferred; the sheet does not say where the write traffic comes from).

## Full-text search (2026-11-29, ES0598 Rev 6 - May 2026)

Method: the PDF was fetched into a scratch directory outside the repository, converted with `pdftotext -layout` and searched case-insensitively for `LTDC`, `DSI`, `LVDS`, `display`, `pixel clock` and `PLL` (read from source: the whole document, 50 pages). Nothing downloaded is committed.

| Term | Hits | Where | Tag |
| --- | --- | --- | --- |
| `LTDC` | summary table 3 (group "LTDC", entries 2.10.1 to 2.10.4), section 2.10 body, table of contents | Only section 2.10 (page 28 onwards) | read from source |
| `DSI` | 0 | No line of the document contains it | read from source |
| `LVDS` | 0 | No line of the document contains it | read from source |
| `display` | 2.10.1 (workaround step 1, "Disable the display"), 2.10.3 (title and body: display width) | Only section 2.10 | read from source |
| `pixel clock` | 2.10.3 (the three functional cases) | Only section 2.10 | read from source |
| `PLL` | 2.3.9 body (page 12): `PLL3` reference clock against GPU and RCC clocks | One entry outside the display group; see the next table | read from source |
| `HDMI`, `video`, `frame buffer`, `FLEXGEN` (extra) | 2.10.3 (frame buffer), 2.11.1 and 2.12.1 (video, DCMIPP pixel line count), 2.3.24 (RCC Flexgen 31 (CSI)) | None is a display block | read from source |

Conclusion (inferred from the search above): the statement "no other entry mentions the display path" now holds for the detailed text, with the nearest cases below. DSI and LVDS appear nowhere in ES0598 Rev 6, so the sheet lists no DSI or LVDS erratum (read from source) and says nothing for or against them (inferred).

### Entries read in full because they sit near the display

| Entry | Title | Status B / Y / X | What the body says | Relevance | Tag |
| --- | --- | --- | --- | --- | --- |
| 2.3.9 (page 12) | GPU reset randomly not released | A / A / A | A GPU software reset (`RCC_GPUCFGR.GPURST=1`) while `ck_pll3_ref` is faster than any of `ck_icn_p_gpu`, `ck_icn_m_gpu`, `ck_ker_gpu` or `ck_icn_p_rcc` leaves the GPU in an unpredictable state. Workaround: keep `ck_pll3_ref` below those clocks whenever a reset is issued | GPU only. It names PLL3 as a reference clock, not a pixel clock, and not LTDC. Which PLL feeds the LTDC pixel clock is not stated by the sheet (inferred: no link to LTDC) | read from source (entry); inferred (relevance) |
| 2.3.18 (page 14) | RISAF wrong SIDR value | N / N / N | `RISAF_SIDR` reads 0xA3C5DD01 instead of 0xA3C5DD04; 4 Kbytes are allocated in the memory map. Workaround: none | An identification register value; no effect on traffic. No LTDC link | read from source (entry); inferred (relevance) |
| 2.3.19 (page 14) | STOP and Standby entry failed when DDR is in shared mode | A / A / A | With `RCC_DDRITFCFGR.DDRSHR`=1 the system cannot enter Stop or Standby unless software clears the DDRSS bus clock enables first (`DDRCPEN`, `DDRPHYCAPBEN`, `DDRCFGEN`) | Low-power entry only; not bandwidth, not display | read from source (entry); inferred (relevance) |
| 2.3.21 (page 15) | AHB RISAB3/4/5 illegal access due to ghost CID0 detection | A / A / A | A ghost CID0 on AHB busy is read as a fault by RISAB3/4/5 when compartment filtering is on. Workaround: reserve CID0 | SRAM protection; no LTDC link | read from source (entry); inferred (relevance) |
| 2.3.24 (page 16) | System resources configuration modification by ROM code during D1 DStandby exit | not copied here | Lists RCC Flexgen 31 (CSI) among the resources to give to the Cortex-M33 | Hit of the extra term `FLEXGEN` only; CSI is a camera interface, not display | read from source (entry); inferred (relevance) |
| 2.3.28 (page 17) | I/O compensation could alter duty-cycle of high-frequency output signal | A / A / A | Output signals above 100 MHz with `OSPEEDR`=10 or 11 and the default or automatic I/O compensation can leave the recommended duty cycle (example given: `ETHx_RGMII_GTX_CLK`); jitter can also rise. Workaround: fixed compensation value (`SYSCFG_VDDxCCCR` = 0x00000087) | The body names Ethernet, not display pins; it does not mention LVDS, DSI or the LTDC parallel pins. Whether a display output above 100 MHz would fall under it is not stated (inferred: the sheet is silent) | read from source (entry); inferred (relevance) |
| 2.3.33 (page 18) | RISAF5 limitation for PCIe region protection | P / P / P | The body only refers to security bulletin SB0070 | PCIe; no LTDC link | read from source (entry); inferred (relevance) |

## Entries not touching the display, listed because they sit near it

Titles and status are from the summary table. Bodies of the 2.3.x rows were read in the second pass (see above). They are **not** claimed to touch the display path.

| Entry | Title | Status B / Y / X | Why listed | Tag |
| --- | --- | --- | --- | --- |
| 2.3.19 | STOP and Standby entry failed when DDR is in shared mode | A / A / A | DDR is the memory the LTDC reads. The title is about low-power entry, not bandwidth | read from source (title only, page 3) |
| 2.3.9 | GPU reset randomly not released | A / A / A | The GPU may produce the buffers the LTDC shows ([`stm32mp257-ltdc-board.md`](stm32mp257-ltdc-board.md) notes the GCNano GPU). Title only | read from source (title only, page 2) |
| 2.3.18, 2.3.33 | RISAF wrong SIDR value (N / N / N); RISAF5 limitation for PCIe region protection (P / P / P) | as given | RISAF is the memory protection unit in front of DDR. Whether any RISAF region sits on the LTDC's path is not read here | read from source (title only, page 3) |
| 2.3.21 | AHB RISAB3/4/5 illegal access due to ghost CID0 detection | A / A / A | RISAB protects SRAM; no link to LTDC found in the title | read from source (title only, page 3) |
| 2.3.28 | I/O compensation could alter duty-cycle of high-frequency output signal | A / A / A | A high-frequency output could include the LVDS or parallel display pins; the title does not say so | read from source (title only, page 3) |
| 2.11.1 | Spurious VENC interrupts caused by DCMIPP internal hardware triggers | P / P / P | VENC/DCMIPP are the video capture and encode blocks, not display | read from source (page 29) |
| 2.12.1 | VDEC hardware self-reset after internal timeout is unstable | A / A / A | VDEC is a video decoder (a possible NV12 producer), not a display block | read from source (page 30) |

## Repository records and whether any entry explains them

| Record | Source | Explained by an entry? | Tag |
| --- | --- | --- | --- |
| A6 recovery FAIL (buffers 5 and 6 left `Scanning`) | `stm32mp257-board-scenarios-2026-11-28-trace.md` | No. Engine bookkeeping, no hardware stall recorded; see the 2.10.1 paragraph | inferred (2026-12-08 rerun: [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md) PASSed A6; `Scanning` buffers as that file says; read from source) |
| FIFO underrun, transfer error and rotation underrun paths (the driver counts and warns, nothing reaches KMS) | [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md) | No entry in the LTDC group is an underrun erratum. 2.10.3 is the only one that names bandwidth (AXI 400 MHz and pixel clock) and it is limited to rotation. The repository records no underrun on the board (those notes are source reads with open questions 1 and 2) | read from source (the entry titles); inferred (conclusion) |
| NV12 on plane 42 and layer scaling still "not run" | [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md) | 2.10.2 and 2.10.4 predict which revisions can scan out semi-planar YUV on which layers. When the NV12 run happens, the board's `REV_ID` should be recorded, or a failure on plane 34 and success on plane 42 would be ambiguous between this erratum and a driver limit | inferred |

## Not reached

- **Bodies not read.** Only the entries named above and the entries behind a search hit were read in full. For the other bodies (sections 2.1 to 2.8 and 2.13 to 2.23) only the term search applies: none contains `DSI`, `LVDS`, `LTDC` or `pixel clock`.
- **Documentation errata** (table 4, page 5): none names a display block in its title; no search term hit them. Bodies not read.
- **Text extraction caveat**: the search ran on `pdftotext -layout` output. Text inside images or figures would not be found; the figures were not inspected.
- **The board's silicon revision** (`REV_ID`): not in the repository records consulted; it decides which Rev column applies.
- **Driver versus workaround**: whether the ST kernel's LTDC driver applies the 2.10.1 sequence (a frame wait before clearing `LTDCEN`) was not re-read from `ltdc.c`. The ST wiki article on ecosystem errata workarounds was found by search but not opened.
- **Older revisions** of ES0598 (Rev 3 to Rev 5 appear in search results) were not compared; entries may have been added or reworded since.
- **RM0457** (the reference manual) and the datasheet were not read.
