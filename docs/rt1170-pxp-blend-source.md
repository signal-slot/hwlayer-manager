# RT1170: could the PXP do the pre-composition blend? (read from source)

Date: 2026-12-30. Plan #490. The question: [precomposition-design.md](precomposition-design.md)
blends an overlay in place into the buffer beneath it with the CPU
(`crates/composition-blend`). If that does not fit a frame on the i.MX RT1170,
could the 2D engine PXP do the same operation? This is a study, not a proposal
to build it.

**State.** No device was used and nothing was run: **not measured**. Source
reading in support of portability and timing evidence only. A PXP blend would
not be a display-plane result, this page never counts toward M1 to M3, and the M3-06 third target is the owner's decision.

Tags: **read from source** (the cited lines say it), **inferred** (a conclusion
from what was read), **not determined** (with what was searched).

## Sources

| Short | Tree | Commit |
|---|---|---|
| `H:` | `hal_nxp` as pinned by Zephyr v4.5.0 (`west.yml:215-217`), `mcux/mcux-sdk-ng/drivers/pxp/` | `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` |
| `R:` | same tree, `mcux/mcux-sdk-ng/devices/RT/RT1170/` | same |
| `Z:` | Zephyr v4.5.0 | `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` |
| `L:` | [`zephyrproject-rtos/lvgl`](https://github.com/zephyrproject-rtos/lvgl) as pinned by Zephyr (`west.yml:324-326`), `src/draw/nxp/pxp/` (NXP-written renderer) | `c9ffd4692de246eb911c7ba49b78a331b2c63c74` |
| `E:` | [`nxp-mcuxpresso/mcux-sdk-examples`](https://github.com/nxp-mcuxpresso/mcux-sdk-examples), `evkbmimxrt1170/driver_examples/pxp/` | `52b428258efda7d5bd8a2ace2195ca828356743a` |
| `B:` | this repository, `crates/composition-blend/src/lib.rs` | branch base `82646a38` |

The PXP chapter of the i.MX RT1170 Reference Manual was **not read**: no copy
was found that is public without a login (web searches on 2026-12-30 returned
none). So no statement here rests on it, and it is the first place to look for
everything marked not determined. An NXP Community thread about an in-place PXP
blend on the RT1176 came up in search; the page answered HTTP 403, and nothing
is taken from it.

The RT1176 has one PXP (`R:MIMXRT1176/MIMXRT1176_cm7_features.h:117-118`), with
a Porter-Duff engine and without LUT, second CSC or the V3/V4 blocks (`:970-987`).
`V3`/`V4` code in the HAL does not apply to it.

## Answer in short

| Question | Answer | Tag |
|---|---|---|
| Formats | XRGB8888 and ARGB8888 exist on both inputs and the output | read from source |
| In place (output = background input) | NXP's LVGL renderer does it; no hardware statement found | read from source; guarantee not determined |
| Premultiplied source-over | expressible (Porter-Duff engine) | inferred |
| Straight alpha, with or without plane alpha | expressible | inferred |
| Premultiplied **and** plane alpha | one pass only over an XRGB8888 destination, by an indirect setting; not found for ARGB8888 | inferred, needs a board |
| Bit-exact with `composition-blend` | not to be expected without proof | inferred |
| Sub-rectangle | yes, by pointing the output at it | read from source |
| Completion | status flag, or IRQ 57 | read from source |
| Used by Zephyr's display drivers | eLCDIF only, optionally, for rotate/flip; LCDIFv2 not | read from source |

## 1. Formats

PXP has two inputs: PS (processed surface, the background) and AS (alpha
surface, the overlay). For this blend the destination buffer is PS and OUT, the
overlay is AS (**inferred**; `L:lv_draw_pxp_img.c:297-324` assigns them so).

| Surface | ARGB8888 | XRGB8888 | Where |
|---|---|---|---|
| AS (overlay) | `kPXP_AsPixelFormatARGB8888` = 0x0 | `kPXP_AsPixelFormatRGB888` = 0x4, "unpacked 24-bit" in 32 bits | `H:fsl_pxp.h:398-415` |
| PS (background) | `kPXP_PsPixelFormatARGB8888` = 0x4; one code, with or without alpha | the same code | `H:fsl_pxp.h:343-358`, `R:periph/PERI_PXP.h:1116` |
| OUT | `kPXP_OutputPixelFormatARGB8888` = 0x0 | `kPXP_OutputPixelFormatRGB888` = 0x4 | `H:fsl_pxp.h:308-312` |

- NXP's renderer maps LVGL's XRGB8888 and ARGB8888 to these codes
  (`L:lv_pxp_utils.c:40-117`), and Zephyr's eLCDIF path hands
  `PIXEL_FORMAT_XRGB_8888` to the PXP's ARGB8888 codes
  (`Z:drivers/display/display_mcux_elcdif.c:174-175`,
  `Z:drivers/dma/dma_mcux_pxp.c:103-106`). That the word layout equals
  `composition-blend`'s `A<<24|R<<16|G<<8|B` (`B:12-13`) is **inferred** from
  this.
- There is **no premultiplied pixel format**. Premultiplied or straight is a
  choice of the Porter-Duff "color mode" (section 3): **read from source**.
- The output alpha byte can be overwritten with a constant
  (`OUT_CTRL[ALPHA_OUTPUT]` and `[ALPHA]`, `H:fsl_pxp.h:1686-1713`,
  `R:periph/PERI_PXP.h:866-874`), which gives the `0xFF` that
  `composition-blend` writes to an XRGB8888 destination (`B:37-38`). What the
  RGB888 output writes in the top byte without it: **not determined** (searched
  `H:`, `R:periph/PERI_PXP.h`, `E:`).

## 2. In place

- **NXP's LVGL renderer blends in place.** Comment and code: "PS and OUT buffers
  are the same, blend will be done in-place" (`L:lv_draw_pxp_img.c:297-306` and
  `:328-337`): same address and same pitch for PS and OUT. It uses the AS alpha
  modes, not Porter-Duff. The fill with opacity uses the output buffer as AS
  input too and does use Porter-Duff (`L:lv_draw_pxp_fill.c:101-145`). **read
  from source.**
- NXP's bare-metal blend and Porter-Duff examples use separate input and output
  buffers (`E:porter_duff/cm7/pxp_porter_duff.c:54-56,168,195`,
  `E:blend/cm7/pxp_blend.c:78-80`): **read from source**.
- The HAL header, its driver source, its ChangeLog and the device header say
  nothing on whether OUT may alias PS or AS: **not determined** (searched
  `H:fsl_pxp.h`, `H:fsl_pxp.c`, `H:doxygen/ChangeLog_pxp.md`,
  `R:periph/PERI_PXP.h`; "overlap", "in place", "same").
- **inferred:** with identical address, pitch and size, and no rotation, flip or
  scaling, each block is read before the same block is written, so it works; the
  LVGL code relies on this. A shifted or otherwise overlapping output is not
  covered by any source. In place with the Porter-Duff engine **and PS = OUT**
  is the combination this blend would need, and no source shows exactly that.

## 3. Alpha modes

There are two mechanisms.

**AS alpha modes** (`AS_CTRL[ALPHA_CTRL]`, `R:periph/PERI_PXP.h:1419-1425`,
`H:fsl_pxp.h:428-437`): embedded (pixel alpha), override (one 8-bit value),
multiply (pixel alpha times the 8-bit value), ROP; plus alpha inversion and a
colour key. The sources give no blend equation and no premultiplied option:
**read from source**. That they blend as straight alpha is **inferred**.

**Porter-Duff engine** (`PORTER_DUFF_CTRL`, `R:periph/PERI_PXP.h:1593-1682`,
`H:fsl_pxp.h:658-721`). Per layer: global alpha (8 bits); global-alpha mode
(global, pixel, or "scaled" = global times pixel); alpha as is or inverted;
colour mode (colour as is, or multiplied by the layer's alpha); and a factor
(1, 0, alpha, 1 − alpha). `kPXP_PorterDuffOver` is factor 1 for one side and
inversed alpha for the other (`H:fsl_pxp.c:1151-1153`). **read from source.**

Which field acts on which layer is easy to get wrong. NXP's renderer notes that
`srcFactorMode` is applied using the PS alpha and `dstFactorMode` using the AS
alpha (`L:lv_draw_pxp_fill.c:125-129`), and `fsl_pxp.h` calls AS "source" and
PS "destination" (`:707-717`). So `srcFactorMode` (PS alpha) scales the AS
colour and `dstFactorMode` (AS alpha) scales the PS colour: **inferred** from
those two and the Over table entry. The equations themselves are in no source
read; the table below assumes
`out = AS' * Fas + PS' * Fps`, where `'` means after the colour mode.

`a` = pixel alpha, `p` = plane alpha (8 bits), `s` = overlay colour, `d` =
destination colour. All rows **inferred** from the field definitions.

| Operation in `composition-blend` (`B:27-28`) | AS alpha mode, AS colour mode, factor on AS | PS setting, factor on PS | Result |
|---|---|---|---|
| Premultiplied source-over: `s + d(1−a)` | pixel, as is, 1 | as is, 1 − AS alpha | expressible |
| Straight alpha: `s·a + d(1−a)` | pixel, multiplied, 1 | as is, 1 − AS alpha | expressible |
| Plane alpha alone (opaque source): `s·p + d(1−p)` | global `p`, multiplied, 1 | as is, 1 − AS alpha | expressible |
| Straight **with** plane: `s·a·p + d(1−a·p)` | scaled, multiplied, 1 | as is, 1 − AS alpha | expressible |
| Premultiplied **with** plane: `s·p + d(1−a·p)` | scaled, **as is**, PS alpha | PS alpha global `p`, colour as is, 1 − AS alpha | XRGB8888 destination only, see below |

- In the last row the AS colour must be scaled by `p` alone, but the colour mode
  multiplies by the layer's whole effective alpha (`a·p` when scaled). The
  setting above takes `p` from the PS side instead: PS global alpha = `p` and
  the AS factor = PS alpha. It assumes the factor uses the alpha **after** the
  global-alpha mode, which NXP's fill relies on
  (`L:lv_draw_pxp_fill.c:130-142`). It overwrites the PS pixel alpha, so the
  output alpha is wrong for an ARGB8888 destination, and for XRGB8888 it must be
  forced to `0xFF` (section 1). No source shows this use: **inferred, to be
  proven on a board**. A single-pass setting for ARGB8888 was not found.
- With an ARGB8888 destination and no plane alpha, `composition-blend` wants
  `out_a = a + da(1−a)` (`B:35-36`), which is Over on alpha with PS pixel alpha:
  **inferred** that the engine computes output alpha this way; no source gives
  the output alpha equation.
- A pixel with `a = 0`: `composition-blend` leaves the destination untouched,
  whatever its colour bits (`B:40-42`). Premultiplied Over with factor 1 adds
  those colour bits, so the two differ unless such pixels are all zero:
  **inferred**.
- The AS modes and the Porter-Duff register are separate controls; how they
  combine when both are set is **not determined** (searched `H:`,
  `R:periph/PERI_PXP.h`).

## 4. Arithmetic width and bit-exactness

- Pixel alpha, `AS_CTRL[ALPHA]` and both Porter-Duff global alphas are 8 bits
  (`R:periph/PERI_PXP.h:1452-1454,1676-1682`): **read from source**.
- The one arithmetic hint is the HAL's example for multiply mode,
  "200 * 100 / 255" (`H:fsl_pxp.h:432-435`). Internal product width, divisor
  (255 or 256) and rounding: **not determined** (searched `H:`, `R:periph/`,
  `E:`, `L:`, and the web).
- `composition-blend` uses a 16-bit effective alpha and a 16-bit plane alpha,
  rounds half up once, and clamps to 255 (`B:21-33,345-381`). At full plane
  alpha its premultiplied result is `min(255, s + round(d(255−a)/255))`
  (**inferred** by reducing `B:`'s formula).
- **inferred:** do not expect bit-exactness. An 8-bit global alpha can only
  stand for plane values `k·257`; other 16-bit plane alphas are already
  different. At full plane alpha the two could agree if the PXP rounds `/255`
  exactly, which nothing read says. Only a comparison of output bytes can settle
  it.

## 5. Alignment, block size, size and pitch

| Item | Fact | Tag |
|---|---|---|
| Block size | 8x8 or 16x16 pixels (`H:fsl_pxp.h:488-493`, `R:periph/PERI_PXP.h` `CTRL[BLOCK_SIZE]`); NXP's renderer uses 16x16 for speed (`L:lv_pxp_cfg.c:73`) | read from source |
| Size not a multiple of the block | "The output engine essentially truncates any output pixels after the desired number of pixels has been written"; the harm it describes is with rotation (`L:lv_draw_pxp.c:230-241`, also `H:fsl_pxp.h:1221-1226`). The unrotated in-place blit takes any area (`L:lv_draw_pxp_img.c:270-341`) | read from source |
| Maximum size | output and surface coordinates are 14 bits, so 16384 x 16384 (`R:periph/PERI_PXP.h:1053-1059`; `H:fsl_pxp.c:38`) | read from source |
| Maximum pitch | 16 bits in bytes (`R:periph/PERI_PXP.h:1045,1361,1494`; `H:fsl_pxp.h:338,395,422`), so 16383 pixels of 4 bytes | read from source (the product inferred) |
| Minimum size | none stated; the HAL's memory copy pads to a height of 8 (`H:fsl_pxp.c:1340-1346`) without saying that smaller fails | not determined |
| Buffer address and pitch alignment | none stated for PS, AS or OUT. NXP's renderer requires 64-byte-aligned **image sources** (`L:lv_pxp_utils.c:128-140`) but passes destination sub-rectangle addresses as they are (`L:lv_draw_pxp_img.c:302,332`) | hardware rule not determined (searched `H:`, `R:periph/PERI_PXP.h`, `E:`) |
| Memory reachable | on the cm7 the HAL passes buffer addresses through unchanged (`H:fsl_pxp.c:45-49`; `R:MIMXRT1176/MIMXRT1176_cm7_features.h` does not define `FSL_FEATURE_MEMORY_HAS_ADDRESS_OFFSET`), and ITCM/DTCM are "available only to the M7 core" (`Z:dts/arm/nxp/imxrt/imxrt11xx/nxp_rt11xx_cm7.dtsi:32-34`). So buffers belong in OCRAM or SDRAM | inferred |

## 6. A sub-rectangle only

- **Yes.** Set the output address to the rectangle's first pixel, keep the full
  surface pitch, and give the output the rectangle's width and height
  (`L:lv_draw_pxp_img.c:328-338`; the HAL's picture copy does the same,
  `H:fsl_pxp.c:1289-1316`). PS gets the same address, AS the matching source
  address. **read from source.** That no byte outside is written rests on the
  truncation comment (section 5): **inferred**.
- The alternative, a full-size output with `OUT_AS_ULC/LRC` placing the overlay
  (`H:fsl_pxp.c:443-448`), rewrites every output pixel; outside the PS position
  the PS background colour is used (`H:fsl_pxp.c:683-690` uses this for fills).
  Not what this blend wants: **inferred**.
- One job is one rectangle. `composition-blend` skips runs of 16 pixels with no
  coverage (`B:53-55`); PXP would blend rectangles, so sparse overlays become
  several jobs or one larger one: **inferred**. The HAL can chain register sets
  through `NEXT` (`H:fsl_pxp.h:1800-1842`): **read from source**.

## 7. D-cache work the CPU owes

SDRAM and OCRAM1/2 are cached write-back by default on this cm7
([rt1170-cm7-memory-source.md](rt1170-cm7-memory-source.md), section 3). For an
in-place blend into a sub-rectangle (**inferred** unless marked):

1. Before the job, **clean** the overlay's rows if the CPU wrote them.
2. Before the job, **clean and invalidate** the destination rows of the
   rectangle: PXP reads them from memory, and a dirty line evicted during the
   job would overwrite its output. NXP's renderer does this before each task
   (`L:lv_draw_pxp.c:389-390`, `L:lv_draw_buf_pxp.c:66-114`: **read from
   source**).
3. During the job, do not write to any 32-byte line those rows touch, including
   the neighbouring pixels on the edge lines
   (`R:MIMXRT1176/MIMXRT1176_cm7_features.h:309-310`).
4. After completion, **invalidate** the destination rows before the CPU reads
   them (the M7 may have fetched lines speculatively).
5. Nothing more for the display: PXP writes memory, so the clean after a CPU
   blend ([rt1170-blend-cache-clean-source.md](rt1170-blend-cache-clean-source.md))
   has no counterpart after the PXP's writes.

Buffers in a non-cacheable section owe none of this; NXP's examples place theirs
there (`E:porter_duff/cm7/pxp_porter_duff.c:54-56`: **read from source**).

Zephyr's PXP driver is not a model for this: it cleans the source and
invalidates the output after completion, and never cleans or invalidates the
output **before** the job (`Z:drivers/dma/dma_mcux_pxp.c:36-47,130-131,177-179`):
**read from source**.

## 8. Completion

- `PXP_Start` sets `CTRL[ENABLE]` (`H:fsl_pxp.h:1158-1161`). Completion is
  `STAT[IRQ]` (`kPXP_CompleteFlag`, `H:fsl_pxp.h:130`), polled as in
  `E:porter_duff/cm7/pxp_porter_duff.c:248-256`, or an interrupt enabled by
  `CTRL[IRQ_ENABLE]` (`H:fsl_pxp.h:1369-1376`), IRQ 57
  (`Z:dts/arm/nxp/imxrt/imxrt11xx/nxp_rt11xx.dtsi:1117-1122`). **read from
  source.**
- AXI read and write errors have their own flags and "processing has been
  terminated" (`H:fsl_pxp.h:131-134`). Zephyr's driver clears and reports only
  completion (`Z:drivers/dma/dma_mcux_pxp.c:36-47,200`) and the eLCDIF driver
  waits `K_FOREVER` (`Z:drivers/display/display_mcux_elcdif.c:219`), so an
  error would probably hang it: **inferred**.

## 9. Do Zephyr's display drivers use the PXP on this chip?

- The SoC tree has the PXP node, `status = "disabled"`, and links it from the
  eLCDIF node (`Z:dts/arm/nxp/imxrt/imxrt11xx/nxp_rt11xx.dtsi:399-405,1117-1123`);
  the EVK enables it (`Z:boards/nxp/mimxrt1170_evk/mimxrt1170_evk.dtsi:341-343`).
  **read from source.**
- **eLCDIF:** only with `CONFIG_MCUX_ELCDIF_PXP`, which has no default, and only
  to rotate or flip a full-screen frame
  (`Z:drivers/display/Kconfig.mcux_elcdif:46-55`,
  `Z:drivers/display/display_mcux_elcdif.c:154-224`). The LVGL sample turns it
  on for the EVK with rotation 0
  (`Z:samples/subsys/display/lvgl/boards/mimxrt1170_evk_mimxrt1176_cm7_A.conf:4-8`).
  **read from source.**
- **LCDIFv2:** `Z:drivers/display/display_mcux_lcdifv2.c` contains no "pxp"
  (searched). **read from source.**
- Zephyr's PXP DMA driver can copy, rotate and flip one PS. It disables AS at
  init (`Z:drivers/dma/dma_mcux_pxp.c:197-199`) and offers no blend, so it could
  not express this operation; it is also not built when LVGL's PXP renderer is
  (`Z:drivers/dma/Kconfig.mcux_pxp:4-11`). **read from source.**
- The same chip also has a GPU2D (VGLite), which this page does not study.

## What a board measurement would have to time

For the same destination, overlay and covered sizes and the same memories as the
CPU blend bench, one in-place job from the first CPU instruction of its setup to
the CPU seeing completion **and** finishing the invalidate: register programming,
the cache work of section 7, the engine run and the completion wait, reported
both whole and split, with polling and interrupt completion kept apart. It needs
sparse overlays both as several rectangle jobs and as one bounding rectangle,
8x8 and 16x16 blocks, and the run with the display scanning out of the same
memory, since both use the same bus. Before any time counts, the output bytes
must be compared with `composition-blend`'s for the premultiplied, straight and
plane-alpha cases, including the bytes just outside the rectangle; that also
answers whether the settings of section 3 and the in-place aliasing of section 2
work. No timing figure for the PXP was looked for or is stated here.

## Not determined

- Whether the hardware guarantees OUT = PS (section 2).
- The blend equations, internal width and rounding (sections 3 and 4).
- Behaviour with AS alpha mode and Porter-Duff both set (section 3).
- Alignment and minimum size rules (section 5).
- Errata: none searched beyond the trees above; NXP's RT1170 errata document was
  not read.
