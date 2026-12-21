# am62p-dss-regs

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Host parser for a read-only snapshot of the AM62P display subsystem (DSS) state.
The board session saves the text next to each photograph; this script turns it
into a table per video port (VP) and per plane. It parses saved text only. It
never reads `/dev/mem` or any device and writes nothing.

```
python3 -I scripts/am62p-dss-regs.py [--json] [--irq] [FILE]   # FILE or stdin
sh scripts/am62p-dss-regs.test.sh                        # self-test
```

Output is a Markdown table (default) or JSON (`--json`). `--irq` adds the
`VP IRQSTATUS` value and its decoded bit names to the Markdown video-port
table; JSON always has `irqstatus_raw` and `irqstatus` (bit names, from
`dispc_vp_irq_from_raw`; sources in `am62p-dss-regdump-README.md`, "VP
IRQSTATUS bits"). Exit status: 0 parsed,
2 unknown format or usage error (nothing on stdout).

## Input formats

Detected from the content.

### `drm-state`: `/sys/kernel/debug/dri/N/state`

The DRM atomic state print of the DRM core (`drm_atomic_helper_plane_print_state`
and `drm_atomic_helper_crtc_print_state`, `drivers/gpu/drm/drm_atomic.c` and
`drm_atomic_helper.c`). Per plane: CRTC, framebuffer id, fourcc, `crtc-pos`
(size and position), `normalized-zpos` (hex), an `alpha=` line if the kernel
prints one (the core print does not, so the column is usually `n/a`). Per CRTC:
`enable`, `active`, mode name, `plane_mask`. A plane is *enabled* when it has a
CRTC and a framebuffer. The GO bit is not part of this file (`n/a`).

### `regdump`: register values by name

Line format, one register per line, `#` starts a comment:

```
VP<n> <REG> = 0x<value>            e.g. VP0 CONTROL = 0x00000021
VID<n> <REG> = 0x<value>           e.g. VID1 POSITION = 0x00320064
OVR<n>.L<k> ATTRIBUTES = 0x<value> overlay layer k (= zorder k) of overlay n
```

Registers read: `VP CONTROL`, `VP SIZE_SCREEN`, `VP IRQSTATUS`; `VID ATTRIBUTES`, `POSITION`,
`SIZE`, `GLOBAL_ALPHA`; `OVR ATTRIBUTES`. The output has the VP enable, GO bit
and size, and per plane the enable, format code, size, position, zorder
(layer index in the overlay), VP, layer enable and global alpha. The format
code is shown raw (`0x27`) in the plane table.

**Plane-to-layer lookup (fixed 2026-12-17).** Several `OVRn.Lk ATTRIBUTES`
lines can name the same pipe (a disabled layer keeps its old CHANNELIN, and
the unused overlay manager reads all zeros, whose CHANNELIN 0 names `VID1`).
The lookup takes the layer whose ENABLE bit is set; among those, a layer of
the overlay manager of the enabled VP (overlay n belongs to VP n); then the
lowest (n, k). The 2026-12-16 board dumps showed the earlier first-match
lookup reporting the all-zero disabled `OVR0.L0` instead of the enabled
`OVR1` layer (page `am62p-dss-regdump-2026-12-16.md` §13). When no ENABLE bit
decides (no layer set, or no VP CONTROL line), the (n, k) order is the old
behavior.

**Lite pipe size (fixed 2026-12-17).** `VID0` (`vidl1`) has no scaler and
tidss never writes its `SIZE` register (it stays 0, which decodes to 1x1);
its output equals its input, so the plane size comes from `PICTURE_SIZE`
when that line is there. For the scaling pipe `VID1` the size stays from
`SIZE`, falling back to `PICTURE_SIZE` when no `SIZE` line is present.

Added 2026-12-16 (lines printed by `am62p-dss-regdump.sh`; any other label
is tolerated and ignored):

```
# route: <devmem|devmem2|python3-mmap>   header comment: how the dump was read
VPn IRQSTATUS_RAW = 0x...                optional
VIDn PICTURE_SIZE | FIRH | FIRV | FIRH2 | FIRV2 | PIXEL_INC | ROW_INC = 0x...
VIDn ACCU<anything> = 0x...              e.g. VID1 ACCUH_0, shown raw
OVRn DEFAULT_COLOR | DEFAULT_COLOR2 = 0x...
```

With n = 0 or 1: `VID0` = `vidl1` (lite, no scaler), `VID1` = `vid`,
`VP0` = `vp1`, `OVR0` = `ovr1`. Output additions:

- `route` (JSON) and a `Read route:` line (Markdown) when the header is there.
- Per VP (JSON): `sync_lost` (IRQSTATUS bit 4), and for an `IRQSTATUS_RAW`
  line `irqstatus_raw_reg`, `irqstatus_raw_reg_bits`, `sync_lost_raw_reg`.
  With `--irq` the Markdown VP table gets `IRQSTATUS_RAW` columns, only when
  such a line is present (the bit names of that register are inferred, see
  the field table).
- Per plane, JSON `scaler`: `lite`, `fourcc` and `cpp` (from the format
  code), `picture_size` (input after decimation), `hresize`, `vresize`,
  `five_taps_bit`, `vtaps` (5 or 3; `null` when neither resize bit is set),
  `firh/firv/firh2/firv2_raw` and `_ratio` (input/output, 0x200000 = 1.0),
  `pixel_inc`, `row_inc` (signed), `xinc`, `row_stride_px` (= yinc x
  fb_width), `yinc` with `yinc_basis`, `accu` (raw), and
  `not_written_by_tidss` (registers present for the lite plane that tidss
  does not write). Markdown: a "Plane scaler and increments" table, printed
  only when a plane has one of these lines.
- JSON `overlays`: per overlay `vp`, `default_color_raw`,
  `default_color2_raw`, `default_color` (`a12`, `r12`, `g12`, `b12`, `rgb`
  `#rrggbb`, `alpha8`, `tidss_replicated`) and `layers` (`layer`, `enabled`,
  `channelin`, `plane`). Markdown: an "Overlays (default colour)" table,
  printed only when a `DEFAULT_COLOR` line is present.

**yinc is inferred, xinc is not.** `PIXEL_INC` = `pixinc(xinc, cpp)` gives
xinc exactly. `ROW_INC` = `pixinc(1 + yinc * fb_width - xinc * in_w, cpp)`
gives only `yinc * fb_width`; no register holds `fb_width` (pitch / cpp).
The script reports `yinc = row_stride_px / (xinc * in_w)` when that divides,
which assumes the framebuffer is exactly as wide as the source rectangle
(source x 0, no pitch padding). With a wider framebuffer that value is wrong
or missing; then `row_stride_px` is the exact figure.

**Status of this format, read before relying on it.** This is the capture
format *this script defines*. I found no tidss debugfs register dump that I
could confirm: the sources could not be read in the session that wrote the
script (see below), so which kernel offers a register dump, under which file
name and in which layout, is open. Until it is confirmed, the register
dump is whatever the session converts into the lines above; `drm-state` needs
no conversion and is the format to capture first.

## Register fields

Bit positions used by the `regdump` parser (all in `scripts/am62p-dss-regs.py`,
constants at the top):

| register | field | bits | source |
|---|---|---|---|
| `VP CONTROL` | ENABLE | 0 | read from source: `tidss_dispc.c` `dispc_vp_enable`, `dispc_vp_disable` (matched) |
| `VP CONTROL` | GOBIT | 5 | read from source: `tidss_dispc.c` `dispc_vp_go_busy`, `dispc_vp_go` (matched) |
| `VP SIZE_SCREEN` | width-1 | 11:0 | read from source: `tidss_dispc.c` `dispc_vp_enable`, `FLD_VAL(hdisplay - 1, 11, 0)` (matched) |
| `VP SIZE_SCREEN` | height-1 | 27:16 | read from source: `tidss_dispc.c` `dispc_vp_enable`, `FLD_VAL(vdisplay - 1, 27, 16)` (matched) |
| `VID ATTRIBUTES` | ENABLE | 0 | read from source: `tidss_dispc.c` `dispc_plane_enable` (matched) |
| `VID ATTRIBUTES` | FORMAT | 6:1 | read from source: `tidss_dispc.c` `dispc_plane_set_pixel_format` (matched) |
| `VID GLOBAL_ALPHA` | alpha | 7:0 | read from source: `tidss_dispc.c` `dispc_plane_setup`, `0xFF & (state->alpha >> 8)` (matched) |
| `VID POSITION` | x, y | 13:0, 29:16 | **not found in source for AM62P**: `tidss_dispc_regs.h` has no `DISPC_VID_POSITION`, only `DISPC_VID_K2G_POSITION`, written `x \| (y << 16)` with no masks (shift 16 agrees; widths are the script's own). Used only when the line is non-zero; **fixed** 2026-12-17: a zero or absent line defers to the `OVR ATTRIBUTES` position, because `am62p-dss-regdump.sh` prints the read of the missing register's offset as `0x00000000` and a zero line carries no information (a non-zero line keeps priority for older files) |
| `VID SIZE` (or `VID PICTURE_SIZE`) | width-1, height-1 | 11:0, 27:16 | read from source: `tidss_dispc_regs.h` @ v7.3 `DISPC_VID_SIZE_SIZEX_MASK`/`SIZEY_MASK` (and `PICTURE_SIZE_MEMSIZEX/Y`); **fixed** 2026-12-09 from the script's own 13:0, 29:16. Linux writes `VID SIZE` only for non-lite planes, so not for VID0 (vidl1); **fixed** 2026-12-17: the lite plane's size is taken from `PICTURE_SIZE` (its `SIZE` register keeps the reset value 0 = 1x1), the scaling plane's from `SIZE` |
| `OVR ATTRIBUTES(layer)` | ENABLE | 0 | read from source: `tidss_dispc.c` `dispc_ovr_enable_layer` (matched) |
| `OVR ATTRIBUTES(layer)` | plane id (CHANNELIN) | 4:1 | read from source: `tidss_dispc.c` `dispc_am65x_ovr_set_plane` (matched). **Fixed** 2026-12-09: the value is the tidss plane id, 0 = `vid` = regdump `VID1`, 1 = `vidl1` = regdump `VID0` (`CHANNELIN_TO_VID`); the parser used to compare it with the VID number |
| `OVR ATTRIBUTES(layer)` | position x | 17:6 | read from source: `tidss_dispc.c` `dispc_am65x_ovr_set_plane` (the `DISPC_AM625` case of `dispc_ovr_set_plane`). The position of record on AM62P; used when the `VID POSITION` line is zero or absent (fixed 2026-12-17) |
| `OVR ATTRIBUTES(layer)` | position y | 30:19 | read from source: `tidss_dispc.c` `dispc_am65x_ovr_set_plane` (the `DISPC_AM625` case of `dispc_ovr_set_plane`) |
| `VP IRQSTATUS` | FRAMEDONE, VSYNC_EVEN, VSYNC_ODD, SYNC_LOST | 0, 1, 2, 4 | read from source: `tidss_dispc.c` `dispc_vp_irq_from_raw`; other bits are shown as `bit<N>` (not named by the sources) |
| `VP IRQSTATUS_RAW` | as `VP IRQSTATUS` | 0, 1, 2, 4 | **not found in source**: `tidss_dispc_regs.h` (v6.12, TDX-6.6, v7.3) has no per-VP raw status register, only the global `DISPC_IRQSTATUS_RAW` (v6.12 line 61). The bit names are those of `VP IRQSTATUS`, **inferred** |
| `VID ATTRIBUTES` | HRESIZEENABLE, VRESIZEENABLE (RESIZEENABLE pair) | 7, 8 | read from source: `dispc_vid_set_scaling`, `(.., sp->scale_x, 7, 7)` and `(.., sp->scale_y, 8, 8)`, v6.12 `tidss_dispc.c:1890-1896` / TDX-6.6 `:2035-2041`; v7.3 `tidss_dispc_regs.h:123-124` masks (matched). Not written for the lite plane (`VID0`) |
| `VID ATTRIBUTES` | VERTICALTAPS (1 = 5 taps, 0 = 3 taps) | 21 | read from source: `dispc_vid_set_scaling` "VERTICAL 5-TAPS", `(.., sp->five_taps, 21, 21)`, v6.12 `:1902-1904` / TDX-6.6 `:2047-2049`; v7.3 `regs.h:120` (matched). Written only when the plane scales, so the script shows the tap choice only when a resize bit is set. tidss picks 5 taps when `in_w <= 1280` (AM62P `in_width_max_5tap_rgb`, TDX-6.6 `:398`; v6.12 `:1761-1769` / TDX-6.6 `:1906-1914`). Horizontal: tidss always loads 5-tap coefficients (`tidss_get_scale_coefs(.., true)`, v6.12 `:1875` / TDX-6.6 `:2020`); no horizontal tap field is written |
| `VID PICTURE_SIZE` | MEMSIZEX-1, MEMSIZEY-1 (input after decimation) | 11:0, 27:16 | read from source: `dispc_plane_setup` writes `(in_w - 1) \| ((in_h - 1) << 16)`, v6.12 `:2115-2116` / TDX-6.6 `:2260-2261`; v7.3 `regs.h:177-178` (matched). Written for both planes |
| `VID FIRH`, `FIRV`, `FIRH2`, `FIRV2` | FIR increment = input/output x 0x200000 (0x200000 = 1.0; integer part from bit 21, 21 fraction bits) | whole register | read from source: `dispc_calc_fir_inc` = `0x200000 * in / out`, v6.12 `:1640-1643` / TDX-6.6 `:1785-1788`; the driver's `dev_dbg` prints `fir / 0x200000` and `fir & 0x1FFFFF` (v6.12 `:1848-1851`); writes v6.12 `:1908, 1915, 1924, 1931` / TDX-6.6 `:2053, 2060, 2069, 2076` (matched). Register width **not found in source** (no mask in v7.3), the full 32 bits are used. `FIRH2`/`FIRV2` are written only for YUV formats. Not written for the lite plane |
| `VID PIXEL_INC` | signed pixel increment; gives xinc | whole register (s32) | read from source: `pixinc(xinc, cpp)` (`2 * cpp` for YUYV/UYVY), v6.12 `:2118-2124` / TDX-6.6 `:2263-2269`; `pixinc` v6.12 `:2011-2021` / TDX-6.6 `:2156-2166` (matched). Width **not found in source**; the feats comment gives 255 as the maximum (`dispc_am625_feats`, v6.12 `:291-297`; TDX-6.6 `dispc_am62p51_feats` `:405-412`). xinc = `(PIXEL_INC - 1) / ps + 1` |
| `VID ROW_INC` | signed row increment; gives `yinc * fb_width` | whole register (s32) | read from source: `pixinc(1 + yinc * fb_width - xinc * in_w, cpp)`, v6.12 `:2126-2129` / TDX-6.6 `:2271-2274` (matched). yinc itself is **inferred** (see above) |
| `VID ATTRIBUTES` FORMAT -> cpp | bytes per pixel of plane 0 | 6:1 | read from source: `dispc_color_formats` (v6.12 `:1942-1985` / TDX-6.6 `:2087-2130`) and the DRM core table `drm_fourcc.c` @ v6.12 `:175-250` (matched) |
| `VID ACCU*` | none | - | **not found in source**: `tidss_dispc_regs.h` defines `ACCUH_0/1`, `ACCUH2_0/1`, `ACCUV_0/1`, `ACCUV2_0/1` (v6.12 `:96-103`); `tidss_dispc.c` never writes them. Shown raw |
| `OVR DEFAULT_COLOR` | B[11:0], G[11:0], R[7:0] of a 12-bit-per-channel ARGB | 11:0, 23:12, 31:24 | read from source: `dispc_vp_set_default_color` writes the low 32 bits of `argb8888_to_argb12121212(color, C8_TO_C12_REPLICATE)` (A 47:36, R 35:24, G 23:12, B 11:0), v6.12 `:1190-1217` / TDX-6.6 `:1314-1341` (matched) |
| `OVR DEFAULT_COLOR2` | R[11:8], A[11:0] | 3:0, 15:4 | read from source: same function, `(v >> 32) & 0xffff` (matched). tidss calls it with colour 0 only (v6.12 `:2661` / TDX-6.6 `:2951`). 8-bit value = 12-bit >> 4; `tidss_replicated` says whether the low nibble equals the high nibble (`c8_to_c12`, v6.12 `:1168`) |

The script no longer decodes a video-port field in `OVR ATTRIBUTES`. The
earlier decode of bits 13:10 was wrong: no such field is in the driver, and
those bits lie inside the x position (17:6). The driver passes `hw_videoport`
as the overlay index in every `OVR_REG_FLD_MOD`, so the overlay number is the
video port number; the script reports `vp` as the overlay index `n` of
`OVRn` and `zorder` as the layer number.

The rows added on 2026-12-16 were read from Linux tag v6.12
(`adc218676eef25575469234709c2d87185ca223a`) and the Toradex
`toradex_ti-linux-6.6.y` tree (`6518833b0f3c3f00392fba77bfc63ca1688dd5e4`,
"TDX-6.6"), with the masks of Linux tag v7.3
(`c03c1a14507dfaf8b856c2608f9ac216021fc222`). Every `tidss_dispc.c` function
cited there is textually identical in v6.12 and TDX-6.6; line numbers are
given as v6.12 / TDX-6.6. The test fixtures for them are synthetic, computed
by hand with the tidss formulas; no value comes from a board.

Sources, public: Linux `drivers/gpu/drm/tidss/tidss_dispc.c` (the functions
named above) and `tidss_dispc_regs.h` (register offsets only, no field masks), and the AM62Px TRM DSS
chapter (TI document SPRUJ83). The script uses field positions only; it
contains no register address offsets, because the text format names the
registers and a dump taken through the kernel does not need them.

Latest commits touching the two files on 2026-11-28 (from the GitHub API;
the fields were checked at tag v6.12, not at these commits):

- `tidss_dispc_regs.h`: `7287177e5abe2472c03f1c78099352c64d1b86fc`
- `tidss_dispc.c`: `4dd10fbbeb9c33709edc89916e19c03c780a0751`

The field positions were compared with `tidss_dispc.c` at Linux tag v6.12
(the tag cited by `docs/am62p-dss-gobit-source.md`) by item
dss-regs-fields-verify. `tidss_dispc_regs.h` holds register offsets only, so
each bit range is the literal (start, end) argument of a `*_REG_FLD_MOD`,
`*_REG_GET` or `FLD_VAL` in `tidss_dispc.c`. The rows marked not found are
the script's own widths. The fields were not re-checked against the TRM, and
the self-test checks the parser against the fixtures, not the fields against
the hardware.

## Fixtures

`scripts/testdata/am62p-dss-regs/` holds inputs written by hand from the
formats above (synthetic; not from a board), except the one fixture named
"derived from a board dump" below. They contain no addresses, host names or
serial numbers.

- `regdump.txt`: VP0 enabled with GO set, VP1 disabled, three planes (the third
  disabled, with no layer: AM62P has two planes), one overlay whose layer 0
  holds CHANNELIN 1 (vidl1 = VID0) and layer 1 CHANNELIN 0 (vid = VID1).
- 2026-12-17, derived from a board dump: `regdump-two-plane-caseA.txt` is the
  two-plane case A of the 2026-12-16 Verdin AM62P session (register values
  from the committed raw dump `docs/am62p-dss-regdump-2026-12-16`, file
  `regdump-A-two-plane-1.txt`, board page §13). Its all-zero disabled `OVR0`
  layers naming VID1 and its `VID0 SIZE = 0x00000000` reproduce both faults
  the board session found: the layer lookup now picks the enabled `OVR1`
  layers, and VID0's size comes from `PICTURE_SIZE` (1024x600).
- `drm-state.txt`: three planes (the third without CRTC and framebuffer) and one CRTC.
- `unknown.txt`: not a DSS dump; the script must exit 2.
- 2026-12-16, values computed with the tidss formulas:
  `regdump-upscale16.txt`, a `# route: python3-mmap` dump of an
  overlay-only state (VID0 off, one OVR layer on) with VID1 scaled 50x30 ->
  800x480 (16x up, 5 taps), SYNC_LOST in VP0 `IRQSTATUS` and
  `IRQSTATUS_RAW`, `ACCU` lines and unknown labels; `regdump-downscale64.txt`, two planes
  with VID1 1280x768 -> 20x12 (64x down: xinc = yinc = 16, FIR 4.0) and a
  non-zero default colour; inline in `am62p-dss-regs.test.sh`, `partial.txt`, 3 taps and `DEFAULT_COLOR` without
  `DEFAULT_COLOR2`.
