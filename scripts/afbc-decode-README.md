# afbc-decode

Independent reference decoder for Arm AFBC buffers, for cross-checking a CPU
AFBC encoder (for example the `afbc_probe` example of
`crates/composition-drm`) on the host. Python 3, standard library only. It
does not read or share code with any encoder in this repository: it is a second
implementation from the public sources below.

It decodes 32 bpp buffers whose superblocks are **solid-colour** or
**uncompressed**. It **refuses** everything else (exit 2). It never touches a
board, DRM or any device.

## Usage

```
python3 -I scripts/afbc-decode.py FILE --width W --height H \
        --format FMT --modifier MOD \
        [-o OUT.ppm] [--sample X,Y]... [--dump-headers] \
        [--subblock-order afbc|raster]
sh scripts/afbc-decode.test.sh
```

- `FILE`: the raw buffer (headers first, then body), as one file.
- `--format`: DRM fourcc (`XR24`, `AR24`, `XB24`, `AB24`, `BX24`, `RX24`,
  `BA24`, `RA24`) or name (`XRGB8888` ...). Other formats are refused.
- `--modifier`: hex (`0x0800000000000041`) or a name: `afbc-` + `16x16` or
  `32x8`, then flags joined by `-`: `sparse ytr split cbr tiled sc db bch usm`
  (e.g. `afbc-16x16-sparse`, `afbc-32x8-ytr`, `afbc-32x8-sparse-sc-usm`).
- `-o`: binary PPM (P6) of the RGB pixels, `--sample X,Y` (repeatable) prints
  `X,Y: R G B`, `--dump-headers` prints one line per superblock:
  `sb=<index> x=<px> y=<px> body_offset=<bytes|-> kind=<solid|uncompressed|compressed> sizes=<16 values> [color=rrggbbaa(rgba)]`.
  At least one of the three is required. `--dump-headers` also works on
  buffers with compressed superblocks (it only reads headers).
- Exit status: 0 decoded, 1 file or I/O error, 2 refusal or usage error
  (message on stderr, prefixed `afbc-decode: refused:` for refusals).

## Refused (exit 2)

- A superblock with any compressed subblock (size field other than 1, with
  subblock 0 not 0): bit-packed decoding is out of scope.
- Modifier flags `SPLIT`, `TILED`, `DB`, `BCH`; superblock sizes 64x4 and
  32x8_64x4; non-Arm or non-AFBC modifiers; unknown modifier bits.
- SPARSE placement violated, a body offset inside the header area, a payload
  past the end of the file, a buffer smaller than its header area.
- Formats other than the 32 bpp ones above.

## Layout as implemented, and where each claim comes from

Sources, fetched on 2026-12-14:

- Linux `include/uapi/drm/drm_fourcc.h` at tag **v6.12** (AFBC section).
- Mesa `src/panfrost/lib/pan_afbc.h` and `pan_afbc.c` at tag **mesa-25.3.0**
  (commit `f7aeb0d677e71b68bf2ea04b07c0b7274451deab`). The older tag
  mesa-25.0.0 only has `pan_afbc.c` and `pan_texture.h` with the sizes
  (`AFBC_HEADER_BYTES_PER_TILE 16`), not the header bit layout.

Tags: **read from source** = stated in those files; **inferred** = not in them.

| Claim | Tag |
|---|---|
| Modifier: vendor Arm, type AFBC = 0 in bits 55:52; bits 3:0 superblock size 16x16=1, 32x8=2, 64x4=3, 32x8_64x4=4; flags YTR bit 4, SPLIT 5, SPARSE 6, CBR 7, TILED 8, SC 9, DB 10, BCH 11, USM 12 (drm_fourcc.h v6.12) | read from source |
| Buffer size in pixels must be aligned to the superblock size (drm_fourcc.h) | read from source |
| SPARSE: each superblock payload sits at a predefined position in header order, each given the space of an uncompressed superblock rounded up to 128 bytes (drm_fourcc.h) | read from source |
| USM: all payloads use uncompressed storage; layout otherwise unchanged (drm_fourcc.h) | read from source |
| Header block: 16 bytes per superblock, headers in row-major superblock order from buffer offset 0 (pan_afbc.h `AFBC_HEADER_BYTES_PER_TILE`, `pan_afbc_row_stride` with no TILED) | read from source |
| Header: bytes 0..3 little-endian offset in bytes **from the start of the buffer** to the superblock payload; then sixteen 6-bit subblock sizes starting at bit 32 (`pan_afbc_headerblock`, `pan_afbc_header_subblock_size`) | read from source |
| Subblocks are 4x4 pixels, 16 per superblock for 16x16, 32x8 and 64x4 (`pan_afbc_subblock_size`) | read from source |
| Solid colour: subblock 0 size == 0; r, g, b, a bytes at header bytes 8..11 (`pan_afbc_headerblock.color.rgba8888`) | read from source |
| A size field of 1 is an uncompressed subblock of 4x4 x bytes-per-pixel = 64 bytes at 32 bpp; payload size is the sum of the subblock sizes with 1 replaced by 64, rounded up to 16 (`pan_afbc_payload_size`, `pan_afbc_payload_uncompressed_size`) | read from source |
| Packed (non-SPARSE) bodies: payload offsets follow the payload sizes in header order (`pan_afbc_payload_layout_packed`); this decoder instead trusts each header's offset field, which is what the hardware reads | read from source (packing), inferred (trusting the field) |
| SPARSE check: offset(i) = offset(first non-solid block) + (i - its index) x 1024; solid blocks keep a slot but their offset field is unused | read from source (1024 = 16 x 64 B, already a multiple of 128), inferred (solid slot) |
| Solid colour r,g,b are logical channels, independent of the fourcc byte order; for uncompressed pixels the fourcc names are little-endian words (`XRGB8888` = memory B,G,R,X) | inferred (Mesa says "RGBA 8-8-8-8", format-specific forms are an XXX there) |
| Order of the 16 subblocks inside a superblock: 16x16 grid rows `0 1 4 5 / 3 2 7 6 / 12 13 8 9 / 15 14 11 10`; 32x8 rows `0 1 6 7 8 9 14 15 / 3 2 5 4 11 10 13 12`; pixels inside a subblock row-major | **inferred** (from the Arm AFBC specification as recalled; not in either source file). `--subblock-order raster` decodes with plain raster subblock order instead, to show whether an encoder uses this table |
| YTR does not change solid or uncompressed data (the transform applies to compressed pixels) | inferred |
| Solid block without the SC modifier flag is accepted (no warning) | inferred |
| Non-aligned width/height: decodes the padded area and crops | inferred (drm_fourcc.h requires alignment) |

## Caveats

- The subblock scan order is the one uncertain claim; the tests build their
  buffers with the same table, so they cannot catch an error in it. A
  cross-check against a buffer from real hardware or an independent tool is
  still needed before it counts as verified.
- Nothing here is measured on a board.
- The Mesa header comments mention arch >= 7 for the size-0 solid-colour
  test; this decoder applies it on every GPU generation.
