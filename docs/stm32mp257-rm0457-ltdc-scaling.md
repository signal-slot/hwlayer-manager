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
