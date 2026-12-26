# STM32MP25 RM0457: LTDC per-layer scaling (SCA), not-read record, 2026-11-29

Date: 2026-11-29 (host UTC date when written). **Portability evidence only**; it
counts toward neither M1, M2 nor M3.

## Verdict

**RM0457 was not read.** No page of the reference manual was opened, so this file
holds no section numbers. Two attempts on 2026-11-29:

1. First attempt: the sandbox needed approval for the scratch directory and the
   `curl`, and nobody could answer in an unattended run.
2. Second attempt, after approval of one exact `curl`: the guessed URL
   `.../reference_manual/rm0457-stm32mp25x-advanced-armbased-3264bit-mpus-stmicroelectronics.pdf`
   on st.com returned HTTP 404 (an HTML error page, about 180 kB, no PDF). It was
   deleted. A search found no direct PDF link. A second guessed URL,
   `.../rm0457-stm32mp23xx-and-stm32mp25xx-advanced-armbased-3264bit-mpus-stmicroelectronics.pdf`,
   also returned HTTP 404 (HTML, about 170 kB) and was deleted. Further guesses
   were not approved.

Only search-result text was seen: ST's STM32MP257F product page lists RM0457 at
version 5.0 (updated 19 Sep 2024), and errata ES0598 notes that RM0457 up to
revision 5 describes the HSERDY flag wrongly (inferred as the newest revision, not
checked against a PDF). Nothing was committed besides this note.

## What stays open

Both questions from [`stm32mp257-ltdc-q4-manual-short.md`](stm32mp257-ltdc-q4-manual-short.md)
are unchanged:

| Question | State | Tag |
|---|---|---|
| Meaning of the per-layer `SCA` bit in RM0457 (LTDC layer capability register) | not read | inferred: per-layer only if the driver's per-layer read at probe is not needless (see the q4 note) |
| Scale-factor limits: wiki "up to 8x8" against the 32x upscale TEST_ONLY accepted | not read | inferred: the driver has no numeric cap (see the q4 note) |
| Per-layer YUV and scaling restrictions | not read | inferred |

## To redo

1. In a new empty directory, download the RM0457 PDF from ST's public document
   page. Take the exact link from the STM32MP2 series documentation page on
   st.com (the `rm0457-stm32mp25x-...` name guessed on 2026-11-29 gave 404).
2. `pdftotext -layout` it (it is installed on the host), outside the repository.
3. Read the LTDC chapter: layer identification and capability registers, the
   `SCA` field, the scaler factor registers and their limits, and the YUV
   restrictions per layer. Record the document revision, section numbers and a
   `read from source` tag per row.
4. Commit only the note, never the PDF or the text.

---

# RM0457 read, 2026-12-26

Date: 2026-12-26 (host UTC date when written). **Portability evidence only**; it
counts toward neither M1, M2 nor M3. This section supersedes the "not read"
verdict above for the points below. The 2026-11-29 text is kept as history.

## How it was read

The PDF came from
`https://www.st.com/resource/en/reference_manual/rm0457-stm32mp23xx25xx-advanced-armbased-3264bit-mpus-stmicroelectronics.pdf`
(HTTP 200, `application/pdf`, about 128 MB, 5881 pages). The 2026-11-29 guesses
used other file names. It was downloaded into an empty directory under `$TMPDIR`,
treated as untrusted, and text-extracted with `pypdf` (no `pdftotext` on this
machine). Only the pages named below were read. The PDF and the text are not in
the repository. Page numbers are printed page = PDF page.

Tag for every row below: **read from manual RM0457 rev 5** (page footer
"RM0457 Rev 5", 5881 pages). The product page revision noted on 2026-11-29 (5.0)
matches.

## What the manual says

| Statement (paraphrase) | Section, page | Tag |
|---|---|---|
| The LTDC has 3 input layers. The feature list names an upscaler (horizontal and vertical, bilinear) "up to 8 x 8 with decimal ratios" | 53.2, p. 2851 | read from manual RM0457 rev 5 |
| The block diagram labels each of the two pixel pipes with a scaler stage; the block list says "Upscaler ... with decimal ratios". The diagram box text is extracted as "Down scaler", which contradicts the list; read as a figure label, not as a statement (figure image not viewed) | 53.4.1, pp. 2852, 2860 | read from manual RM0457 rev 5; label inconsistency noted |
| **Which layers scale:** "Layer 1 and layer 2 can be upscaled" with a bilinear filter. Layer 3 is not named | 53.5.10, p. 2864 | read from manual RM0457 rev 5 |
| The scaler registers exist only for x = 1 to 2 (`LTDC_LxSISR`, `SOSR`, `SVSFR`, `SVSPR`, `SHSFR`, `SHSPR`, offsets `0x154`..`0x168` + `0x100*(x-1)`) | 53.8.52 to 53.8.57, pp. 2912-2914 | read from manual RM0457 rev 5 |
| **`SCA`** is bit 31 of `LTDC_LxC1R` (section 53.8.32, offset `0x104 + 0x100*(x-1)`, x = 1 to 3): read-only "Scaling ability for this layer", 0 = not available, 1 = available. Reset values listed are `0x80000007`, `0x80000007`, `0x00000000` for layers 1, 2, 3, so `SCA` is 1 on layers 1 and 2 and 0 on layer 3. Bits 2:0 (`YFPA`, `YSPA`, `YIA`) are the YCbCr full-planar, semi-planar and interleaved abilities, all 1 on layers 1 and 2 | 53.8.32, pp. 2900-2901 | read from manual RM0457 rev 5 |
| `SCEN` (bit 10 of `LTDC_LxCR`) enables the scaler | `LTDC_LxCR` (section number not captured), p. 2901 | read from manual RM0457 rev 5 |
| Parameters: input size `SIH`/`SIV` (12 bits each, 0..4095 by field width) in `SISR`, output size `SOH`/`SOV` (12 bits) in `SOSR`. Ratio = input size / output size as a 16-bit fixed-point fraction (`SHF`/`SVF`, 16 bits); phase is a 12-bit fixed-point fraction (`SHP`/`SVP`). Horizontal and vertical ratios may differ | 53.5.10, p. 2864; 53.8.52-57, pp. 2912-2914 | read from manual RM0457 rev 5 |
| Worked example: 1280x720 to 1920x1080 uses factor `65536 * in / out` = 43691 on both axes; phase 0 starts on a native pixel | 53.5.10, p. 2865 | read from manual RM0457 rev 5 |
| The filter gives "very good results" for ratios 1x to 2x and may alias at higher ratios | 53.5.10, p. 2864 | read from manual RM0457 rev 5 |
| The scaler registers are not shadowed ("assumed static"), unlike most layer registers | layer register overview (section number not captured), p. 2875 | read from manual RM0457 rev 5 |
| YUV420 semi-planar (NV12), full-planar and YUV422 are supported by the pixel pipe; chroma is upsampled to 4:4:4 before the YUV-to-RGB step, and BT.601 and BT.709 with full or reduced range are configurable | 53.5.4, 53.5.5, pp. 2860-2861 | read from manual RM0457 rev 5 |

## What the manual does not say (in the pages read)

- No down-scale statement and no minimum ratio: only upscaling is described.
- No numeric maximum beyond the feature-list "up to 8 x 8". The 16-bit factor
  field alone would allow far more, so the 8x figure is a quality or design
  statement, not a register limit (inferred).
- No restriction on YUV together with scaling, and no restriction on source
  size beyond the 12-bit `SIH`/`SIV` fields. Not stated is not the same as allowed.
- No statement about reflection or rotation with the scaler. Rotation is a
  whole-composition stage after blending (53.2, 53.4.1).
- Pages not read: the rest of the 5881 pages; only a text search for "LTDC" with
  "scal" was used, so a restriction on a page without both words could be missed.

## Compared with `stm32mp257-ltdc-scale-check-source.md`

| Point | Source note | Manual rev 5 | Result |
|---|---|---|---|
| `SCA` is bit 31 of `LTDC_LxC1R`, per layer | read per layer at probe | bit 31 of `LTDC_LxC1R`, per layer, read-only | agrees |
| Which layers have it | "not stated by any source"; plane 34 open; observed: plane 42 yes, 49 no | layers 1 and 2 yes, layer 3 no (reset values). Layer 3 is the one with no scaler, which fits the observed plane 49 without scaling and plane 42 with it, if the plane-to-layer mapping is 34 = layer 1, 42 = layer 2, 49 = layer 3 (the mapping is **inferred** here, not read from this manual) | fills the gap: on that mapping plane 34 has a scaler |
| Upscale only, no downscale | driver rejects `src > crtc` | manual describes upscaling only; no downscale text | consistent |
| Limit | kernel has no numeric cap; wiki "up to 8x8" | same "up to 8 x 8" in the manual's feature list; no register-level cap | agrees; 32x TEST_ONLY acceptance stays a kernel-check fact, hardware behaviour above 8x remains unverified |
| Scale factor arithmetic `((in-1) << 12) / (out-1)` masked `0xFFFF` | driver code | manual example uses `65536 * in / out` with a 16-bit field | **differs in form**: the manual's formula is not the driver's. Neither was run on hardware here; do not treat either as verified |
| YUV with scaling rejected | driver rejects any YUV size difference | manual states no such restriction | driver is stricter than the manual text read |
| Chroma phase and bilinear quality above 2x | not covered | aliasing above 2x | new fact |

## Consequence for Q-05

A read of the manual supports "layer 1 has a scaler" (`SCA` reset 1) and an
upscaler stated up to 8x. It does **not** by itself prove that plane 34 is layer 1
on this board's device tree, and it does not observe a picture. Q-05 stays a
roll-up decision: the manual read can be cited as the "per-layer SCA statement and
scaler limits" with the plane-to-layer mapping as the remaining inference. No
open-questions row was changed by this item.
