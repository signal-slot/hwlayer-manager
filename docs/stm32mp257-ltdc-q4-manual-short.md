# STM32MP257 LTDC Q4: scaler layers, cross-check against ST's public wiki, 2026-11-29

Date: 2026-11-29 (host UTC date when written). Time-boxed cross-check of Q4
("which LTDC layers have a scaler") from
[`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md).
**Portability evidence only**; it counts toward neither M1, M2 nor M3.

## Sources

Only one document was read. The ST wiki page stands in for the reference manual.

1. ST wiki, "LTDC internal peripheral" (STM32MPU wiki),
   <https://wiki.st.com/stm32mpu/wiki/LTDC_internal_peripheral>. Revision: "Approved
   version", approved 10 June 2025 (page diff oldid=117846). Sections 2.1 to 2.4 were
   read verbatim; the tables from section 3.1.1 onward were seen only as a model-made
   summary, so nothing below depends on them.
2. STM32MP25 reference manual RM0457 and the STM32MP25 datasheet: **not read** (time
   box and the two-document limit; see "Not reached").

## Session C observation (quoted, not redone)

From [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md),
Q4: "plane 42 (layer 2) scales, plane 49 (layer 3) does not; plane 34 (layer 1) not
yet probed", and "Which layers have the scaler: not stated by any source file: it is
a hardware register value" (tag there: observed 2026-11-27 for planes 42 and 49,
read from source for the register `LXCR_C1R_SCA`). Layer 1, 2, 3 map to planes 34,
42, 49 in that file.

## Per-layer scaler table

| Layer (plane) | Scaler per document | Section cited | Agrees with session C observation |
|---|---|---|---|
| Layer 1 (plane 34) | not stated (the wiki gives the scaler for the LTDC as a whole, no layer) | wiki 2.3 and 2.4 | n.a. |
| Layer 2 (plane 42) | not stated | wiki 2.3 and 2.4 | n.a. |
| Layer 3 (plane 49) | not stated | wiki 2.3 and 2.4 | n.a. |
| LTDC as a whole (MP21x, MP23x/MP25x) | yes: "Upscaler (horizontal and vertical) with bilinear filtering, up to 8x8 with decimal ratios" | wiki 2.3, inherited by 2.4 | yes: an upscaler exists, upscale only (read from source) |

Every cell above is **read from source** (the wiki text as read on 2026-11-29).
Reading: the wiki confirms that an upscaler exists on the MP25 LTDC, but it does not
say which layers have it. So the per-layer answer (42 yes, 49 no) stays supported only
by the board and by the driver's per-layer `SCA` bit read; the cross-check can
neither confirm nor contradict it. **inferred**: "not stated" is consistent with the
driver design, where `LXCR_C1R_SCA` is read per layer at probe, which would be
needless if all layers had one.

One tension to keep open: the wiki says "up to 8x8", while the earlier board run
accepted 32x upscale in TEST_ONLY on planes 34 and 42 (as quoted in
[`stm32-ltdc-h7-mp257-compare.md`](stm32-ltdc-h7-mp257-compare.md): observed
2026-11-27). **inferred**: the driver has no numeric cap, so TEST_ONLY acceptance does
not show that the hardware scales cleanly beyond 8x. The same quote lists plane 34
as accepting upscale, whereas the Q4 file says plane 34 was not yet probed; the
documents disagree there and this file does not settle it.

## Variants

All statements are **read from source** (wiki 2.1 to 2.4) unless marked.
STM32MP15x has 2 layers, no YUV, no scaler, no rotation (2.1). STM32MP13x adds
predefined and flexible ARGB formats, three YUV input formats (YUV422 interleaved,
NV12 semi-planar, planar), gamma, YUV422 output and per-layer horizontal and vertical
mirrors (180 degrees), but no scaler, with layer 2 securable through ETZPC (2.2).
STM32MP21x adds a third layer, the upscaler above, and layer 3 securable through
RIFSC with layers 1 and 2 always non-secure (2.3). STM32MP23x and MP25x add rotation
of the composed output by 90, 180 or 270 degrees (2.4); the wiki also names the
`LTDC_ROT` RISUP and `RIMU_ROT` entries there. The wiki lists the same features for
MP23x and MP25x and does not separate MP251/MP253 from MP255/MP257 for the scaler,
which matches the source finding of no per-variant scaler difference (session C
file). STM32H7 has no scaler; its side is in
[`stm32-ltdc-h7-mp257-compare.md`](stm32-ltdc-h7-mp257-compare.md). **inferred**: the
MP13 to MP25 step matters for portability: the scaler and the third layer first appear
on the MP21/MP25 family, so an MP13 profile must not claim scaling.

## Not reached

- RM0457 (STM32MP25 reference manual), LTDC chapter: not opened. It is where a
  per-layer scaler statement (layer 1, 2, 3 register fields, `SCA` bit meaning) would
  be; this is the question that matters most and stays open.
- STM32MP25 datasheet: not opened.
- Wiki tables from section 3.1.1 onward (resource assignment tables) were not read
  verbatim; the linked article on using LTDC layers from the Cortex-M33 and Cortex-A35
  together was not fetched.
- Whether the 8x limit in the wiki is per axis or a hardware limit that the driver
  does not enforce.
- The wiki text read does not state the MP13 layer count.
- Which of planes 34, 42, 49 can scale on the board: needs the session C pictures or
  a register read, not a document.
