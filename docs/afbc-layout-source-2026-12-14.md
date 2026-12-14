# Arm AFBC buffer layout for a CPU encoder, read from source (2026-12-14)

What a CPU encoder has to write so that a Rockchip VOP2 Cluster plane can scan out a real
AFBC picture, and what the kernel checks at ADDFB2. This page is the basis of
`crates/composition-drm/examples/afbc_probe/afbc.rs`. It is a source reading only: no board
was used and nothing on it is **observed**. Each statement is tagged **read from source**
(file, version, lines) or **inferred**. The RK sessions that found the gap are
[`rk3572-vop2-session-2026-12-14.md`](rk3572-vop2-session-2026-12-14.md) §2 and §8 ("A
zero-filled buffer is not AFBC content").

Arm's AFBC specification itself is not public. The kernel documents the modifiers and the
sizes, and Mesa's Panfrost documents the header block. No source read here documents the
compressed subblock coding, the order of the subblocks inside a superblock, or the pixel order
inside an uncompressed subblock. The encoder therefore writes only uncompressed subblocks, and
its first picture is chosen so that it does not depend on the two unknown orders (see
"Consequences for the encoder").

## Sources

All fetched on 2026-12-14 into `$CONNECTED_DEPS_DIR` (single raw files, plus a sparse Mesa
checkout). Line numbers below are of these exact files.

| Key | File | Version | sha256 of the file read |
|---|---|---|---|
| FOURCC | `include/uapi/drm/drm_fourcc.h` | Linux stable tag `v6.18.55` (tag object `5c70e682`, commit `725bd2f3c81d54edccb66fead01d4c0c222e2231`) | `d521522e…` |
| AFBCDOC | `Documentation/gpu/afbc.rst` | same tag | `29bc81dd…` |
| GEMFB | `drivers/gpu/drm/drm_gem_framebuffer_helper.c` | same tag | `8c5fc433…` |
| FB | `drivers/gpu/drm/drm_framebuffer.c` | same tag | `b9eb2a85…` |
| RKFB | `drivers/gpu/drm/rockchip/rockchip_drm_fb.c` | same tag | `3e56fe86…` |
| VOP2 | `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` | same tag | `75ad7a38…` |
| VOP2REG | `drivers/gpu/drm/rockchip/rockchip_vop2_reg.c` | same tag | `31fcc3a4…` |
| PANH | `src/panfrost/lib/pan_afbc.h` | Mesa tag `mesa-26.3.2`, commit `959338a325b2ef29977b68cd67fd34df39a97093` | `0d776aad…` |
| PANC | `src/panfrost/lib/pan_afbc.c` | same tag | (in the sparse checkout) |

`v6.18.55` is the kernel of the NanoPC-T6 (`6.18.55-current-rockchip64`, observed 2026-12-13
and 2026-12-14 in the liftoff and RK3588 sessions); the board's build is a distribution build
of that tag, whose patches were not read (inferred: same VOP2 AFBC code). The OK3572-C runs a
vendor `6.12.58` kernel (observed 2026-12-14, `rk3572-vop2-session-2026-12-14.md` §1) whose
VOP2 source was **not read**; what this page says about the VOP2 is for the RK3588.

## Modifier bits

| Statement | Tag |
|---|---|
| An Arm modifier is `fourcc_mod_code(ARM, …)`: vendor `0x08` in bits 63..56; bits 55..52 are the Arm type, 0 = AFBC, 1 = MISC; the AFBC mode is in bits 51..0 | read from source (FOURCC 475, 491, 1194-1206) |
| Block size in bits 3..0: 1 = 16x16, 2 = 32x8, 3 = 64x4, 4 = 32x8 luma with 64x4 chroma (multi-plane YCbCr only). "The buffer size (in pixels) must be aligned to a multiple of the superblock size" | read from source (FOURCC 1208-1225) |
| `YTR` bit 4: the buffer uses the AFBC lossless colourspace transform | read from source (FOURCC 1227-1233) |
| `SPLIT` bit 5: the payload of each superblock is split, the second half at a predefined offset from the start of the payload | read from source (FOURCC 1235-1242) |
| `SPARSE` bit 6: each superblock payload is at a predefined position, in header order, each given the space of an uncompressed superblock rounded up to a multiple of 128 bytes | read from source (FOURCC 1244-1254) |
| `CBR` bit 7: no copy blocks across the border of 8x8 blocks | read from source (FOURCC 1256-1263) |
| `TILED` bit 8: superblocks grouped in 8x8 tiles (up to 32 bpp), tiles in scan-line order, buffer size aligned to the tile | read from source (FOURCC 1265-1275) |
| `SC` bit 9: the buffer uses solid-colour blocks; `DB` bit 10: front-buffer-safe layout; `BCH` bit 11: per-superblock content hints; `USM` bit 12: every superblock payload in uncompressed storage mode, layout unchanged | read from source (FOURCC 1277-1310) |
| `0x0800000000000001` is AFBC 16x16 with no flags (the value the RK3572 refused at ADDFB2); `0x08000000000000X2` is 32x8 with the flags X << 4 of YTR, SPLIT, SPARSE, CBR (the RK3572 Cluster list) | inferred from the bit positions above |

## Components and byte order

| Statement | Tag |
|---|---|
| Component 0 lives in the least significant bits of the corresponding linear format; with YTR, components 0, 1, 2 must be R, G, B, so ABGR8888 (`AB24`) is the canonical 8-bit RGBA format; X is encoded like any other component | read from source (AFBCDOC 19-77, 128-140) |
| The VOP2 accepts AFBC for `XRGB8888`/`ARGB8888`/`XBGR8888`/`ABGR8888` as `VOP2_AFBC_FMT_ARGB8888` (and 24/16-bit RGB, 10-bit RGB, YUV) | read from source (VOP2 220-254) |
| An uncompressed 4x4 subblock of a 32 bpp format holds the 16 pixels as the linear format's 32-bit little-endian values, in raster order inside the subblock | **inferred** (size 64 bytes is read from source, PANH 356-368; the byte and pixel order is not in any source read). A picture whose every superblock is one colour does not depend on it |

## Header block (16 bytes per superblock)

| Statement | Tag |
|---|---|
| The buffer is one contiguous allocation: header, then body. The header holds 16 bytes per superblock (`AFBC_HEADER_BYTES_PER_TILE`) | read from source (PANH 22-61) |
| Without `TILED`, header blocks are in raster order of superblocks, one header row = superblocks per row x 16 bytes (`pan_afbc_header_row_stride_align` returns 16 for untiled) | read from source (PANH 383-394, 440-455) |
| Header block bytes 0..3: `offset`, "Offset in bytes from the start of the AFBC buffer (1st header block) to the start of the superblock payload data", a little-endian `u32` | read from source (PANH 105-120) |
| Bytes 4..15: "Sizes in bytes of the 4x4 6-bit subblocks": 16 fields of 6 bits. Size i is bits `32 + 6 i .. 37 + 6 i` of the block read as two little-endian `u64` (field 5 straddles the halves: `(u64[0] >> 62) | (u64[1] << 2)`) | read from source (PANH 117-118, 301-329) |
| A subblock size of **1** means an uncompressed subblock, whose size is `bytes per pixel x 4 x 4` (64 for 32 bpp); other sizes are byte counts; the payload size is the sum, aligned to 16 | read from source (PANH 333-353, 356-368; PANC 24-95, the AArch64 path of `pan_afbc_payload_layout_packed`) |
| Subblock 0 of size **0** means a solid-colour header block on Mali arch >= 7: no payload, the colour in bytes 8..11 as R, G, B, A (`rgba8888`, "XXX: Add other formats") | read from source (PANH 122-131, 341-342; PANC 53-54) |
| Solid-colour blocks go with the `SC` modifier flag; Mesa ties them to the generations that support tiled headers (arch >= 7) | read from source (FOURCC 1277-1283; PANH 793-801) |
| The RK3588 Cluster list has no `SC` modifier (and the RK3572's observed 32x8 list has only YTR, SPLIT, SPARSE, CBR combinations), so a solid-colour header block is not something the boards announce; the encoder does not write it | read from source (VOP2REG 203-239) / inferred for the RK3572 |
| A whole uncompressed superblock with all 16 sizes 1 has bytes 4..15 = `41 10 04` repeated four times (bits 32, 38, 44, …, 122 set) | inferred (worked out from the row above; checked in the host test `header_bytes_of_an_uncompressed_superblock`) |

## Subblock order inside a superblock

| Statement | Tag |
|---|---|
| A superblock is 16 subblocks of 4x4 pixels (Mesa: "always 4x4 for now") | read from source (PANH 289-299) |
| The order of the 16 subblocks in the payload is **not stated in any source read** (kernel, kernel documentation, Mesa Panfrost). The encoder uses, for 16x16, the table recalled from Arm's description of AFBC: rows `2 1 14 13 / 3 0 15 12 / 4 7 8 11 / 5 6 9 10` (payload index at each subblock position); for 32x8 a guess, column pairs left to right, top then bottom | **inferred** (not read from source; to be observed on a board) |
| The encoder can fill payload subblock i with colour i in every superblock (`Content::SubblockIndex`); a still of that buffer shows where the decoder puts each payload index, i.e. the real order | inferred (design of the diagnostic) |

## Body base, payload placement, alignment

| Statement | Tag |
|---|---|
| The body follows the header and is cache-line aligned; Mesa aligns header and body to 128 bytes on arch >= 6 (64 before, 4096 with `TILED`), `body_offset = ALIGN(header_size, body_align)` | read from source (PANH 41-44, 396-424) |
| With `SPARSE`, superblock n's payload sits at `body + n x ALIGN(uncompressed superblock size, 128)` = `body + n x 1024` for 32 bpp | read from source (FOURCC 1244-1254) for the rule; the formula is inferred from it |
| Without `SPARSE` (packed), the header offsets place the payloads; an encoder that writes only uncompressed superblocks may use the sparse positions for the packed layout too, because every payload has the same size | inferred |
| The encoder puts the body at `ALIGN(header bytes, 128)`, meeting Mesa's 128 and the kernel's 64 (below) | inferred (choice) |

## What YTR and SPLIT change

| Statement | Tag |
|---|---|
| The VOP2 sets bit 4 of the AFBC format register for `YTR`, and `AFBC_BLOCK_SPLIT_EN` for `SPLIT`; the encoder-side transform and split rules are not in any source read | read from source (VOP2 1286-1288, 1334-1337) |
| The RK3588 list carries YTR and non-YTR variants and one SPLIT variant (16x16, YTR, SPARSE, SPLIT); the list's comment reads "SPLIT mandates SPARSE, RGB modes mandates YTR" | read from source (VOP2REG 203-239) |
| Uncompressed subblocks hold the components untransformed whether or not YTR is set: the reversible colour transform yields chroma differences of 9 bits from 8-bit RGB, which do not fit an uncompressed 8-bit-per-component subblock | **inferred** (reasoning, not a source). A board run with and without YTR on the same picture settles it |
| `SPLIT` moves the second half of each payload to a predefined offset that no source read gives; the encoder refuses SPLIT | read from source (FOURCC 1235-1242) / encoder choice |
| The encoder also refuses `TILED`, `SC`, `DB`, `BCH`, `USM`, block sizes 64x4 and 32x8_64x4, unknown bits, and every non-AFBC modifier (linear, Rockchip RFBC/tiled `0x0b…`, Arm MISC). `CBR` is accepted: it only restricts copy blocks, which the encoder never writes | inferred from the rows above (encoder choice) |

## What the VOP2 (RK3588, v6.18.55) programs

| Statement | Tag |
|---|---|
| `rockchip_afbc()` treats a modifier as AFBC when it is in the plane's list and not linear | read from source (VOP2 372-384) |
| "AFBC HDR_PTR must set to the zero offset of the framebuffer": for AFBC the crop offset is not added; `AFBC_HDR_PTR = dma_addr + offsets[0]`, so the header must start at `offsets[0]` and the header offsets count from there | read from source (VOP2 1182-1191, 1345) |
| The header row stride comes from the pitch: `stride = pitches[0] x 8 / bpp` pixels, then `ALIGN(stride, block_w) / block_w x 16` bytes; so `pitches[0]` must be `superblocks per row x block width x 4` for raster header rows | read from source (VOP2 1293-1302) / inferred (the consequence) |
| `block_w = modifier & AFBC_FORMAT_MOD_BLOCK_SIZE_32x8 ? 32 : 16` | read from source (VOP2 1281-1282) |
| `AFBC_TILE_NUM = ALIGN(actual_w, block_w) / block_w`; an AFBC source width is rounded down to a multiple of 4 | read from source (VOP2 1248-1252, 1290) |
| `TRANSFORM_OFFSET` holds the source x/y (and the bottom crop for mirrors and rotations; `ty &= 0x7f` in half-block mode); `AFBC_PIC_OFFSET` and `AFBC_DSP_OFFSET` the source and destination origin; rotation 90/270 is only offered with AFBC and switches half-block mode off | read from source (VOP2 427-512, 1344-1354) |
| On VOP versions >= RK3576 `AFBC_PLD_OFFSET` is also written with the buffer address (not on the RK3588) | read from source (VOP2 1339-1342) |

## What ADDFB2 checks

| Statement | Tag |
|---|---|
| Rockchip's `fb_create` runs `drm_gem_fb_init_with_funcs` and, for an AFBC modifier, `drm_gem_fb_afbc_init`; frame buffers are limited to 4096x4096 | read from source (RKFB 31-60, 73-79) |
| `drm_gem_fb_init_with_funcs` refuses a format/modifier pair no plane lists, and a GEM object smaller than `(height - 1) x pitch + width x cpp + offset` | read from source (GEMFB 165-196) |
| `framebuffer_check` refuses a pitch smaller than the format's minimum pitch | read from source (FB 155-197) |
| `drm_gem_afbc_min_size`: block 16x16 or 32x8 only (64x4 and 32x8_64x4 return `-EINVAL`); width and height aligned to the block (x8 each with `TILED`); `n = aligned_w x aligned_h / 256`; minimum size `ALIGN(n x 16, 64) + n x ALIGN(bpp x 256 / 8, 128)` (header alignment 4096 with `TILED`); `offsets[0]` is not part of this sum | read from source (GEMFB 24-29, 522-576) |
| `drm_gem_fb_afbc_init` refuses a GEM object smaller than that minimum | read from source (GEMFB 599-621) |
| For 32 bpp the minimum is `ALIGN(n x 16, 64) + n x 1024`; the encoder's size `ALIGN(n x 16, 128) + n x 1024` is equal or 64 bytes larger, and `(height - 1) x pitch + width x 4` never exceeds it | inferred (arithmetic; host test `sizes_for_odd_frames`) |
| Example: 1920x1080 32x8: 60x135 superblocks, header 129600, body at 129664, size 8424064, kernel minimum 8424000, pitch 7680; 1920x1080 16x16: 120x68 superblocks, header 130560 = body, size 8486400 | inferred (arithmetic; printed by `afbc_probe layout`) |

## Consequences for the encoder

- Writes only uncompressed subblocks (size code 1), 64 bytes each, pixels as linear 32-bit
  little-endian values (inferred), superblocks in header order, the body 128-aligned, every
  payload at `body + n x 1024`; valid for packed and `SPARSE` (inferred from the rows above).
- ADDFB2 parameters: `width`, `height` of the picture; `pitches[0] = aligned width x 4`;
  `offsets[0] = 0`; a dumb buffer of `pitch / 4` x `ceil(size / pitch)` 32 bpp pixels.
- The default picture (four quadrants) splits on superblock boundaries, so each superblock is
  one colour: its decoded picture does not depend on the two inferred orders. A wrong header,
  offset, size code or body placement still shows. The `SubblockIndex` content and a gradient
  then measure the orders on a board.
- YTR is written as the same bytes as non-YTR (inferred); the board session compares the two.

## Not covered

- Compressed subblock coding, copy blocks, solid-colour blocks (need `SC`), `SPLIT`, `TILED`,
  `USM`, `DB`, `BCH`, 64x4 blocks, YUV and 10-bit formats: no source read describes the coding,
  or the boards do not list the flag.
- Rockchip RFBC/tiled modifiers (`0x0b…`, listed by the RK3572): not encoded.
- The RK3572 vendor kernel's VOP2 AFBC path: not read.
