# STM32MP25 RM0457: LTDC per-layer scaling (SCA), not-read record, 2026-11-29

Date: 2026-11-29 (host UTC date when written). **Portability evidence only**; it
counts toward neither M1, M2 nor M3.

## Verdict

**RM0457 was not read.** No page of the reference manual was opened, so this file
holds no document revision and no section numbers. The cause was not a refusal by
ST's server: this session could not start the download. The sandbox required
approval for creating the scratch directory under `$TMPDIR` and for the `curl`
fetch of the ST PDF, and nobody could answer in an unattended run. Nothing was
downloaded, extracted or committed.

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
   page (the `rm0457` file under `st.com/resource/en/reference_manual/`; the exact
   file name has to be taken from the product page, since the one tried was not
   confirmed).
2. `pdftotext -layout` it (it is installed on the host), outside the repository.
3. Read the LTDC chapter: layer identification and capability registers, the
   `SCA` field, the scaler factor registers and their limits, and the YUV
   restrictions per layer. Record the document revision, section numbers and a
   `read from source` tag per row.
4. Commit only the note, never the PDF or the text.
