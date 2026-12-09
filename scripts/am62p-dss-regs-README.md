# am62p-dss-regs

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
code is shown raw (`0x27`); no fourcc names are guessed.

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
| `VID POSITION` | x, y | 13:0, 29:16 | **not found in source for AM62P**: `tidss_dispc_regs.h` has no `DISPC_VID_POSITION`, only `DISPC_VID_K2G_POSITION`, written `x \| (y << 16)` with no masks (shift 16 agrees; widths are the script's own). Kept for regdump files that carry a `VID POSITION` line; on AM62P use the `OVR ATTRIBUTES` position |
| `VID SIZE` (or `VID PICTURE_SIZE`) | width-1, height-1 | 11:0, 27:16 | read from source: `tidss_dispc_regs.h` @ v7.3 `DISPC_VID_SIZE_SIZEX_MASK`/`SIZEY_MASK` (and `PICTURE_SIZE_MEMSIZEX/Y`); **fixed** 2026-12-09 from the script's own 13:0, 29:16. Linux writes `VID SIZE` only for non-lite planes, so not for VID0 (vidl1) |
| `OVR ATTRIBUTES(layer)` | ENABLE | 0 | read from source: `tidss_dispc.c` `dispc_ovr_enable_layer` (matched) |
| `OVR ATTRIBUTES(layer)` | plane id (CHANNELIN) | 4:1 | read from source: `tidss_dispc.c` `dispc_am65x_ovr_set_plane` (matched). **Fixed** 2026-12-09: the value is the tidss plane id, 0 = `vid` = regdump `VID1`, 1 = `vidl1` = regdump `VID0` (`CHANNELIN_TO_VID`); the parser used to compare it with the VID number |
| `OVR ATTRIBUTES(layer)` | position x | 17:6 | read from source: `tidss_dispc.c` `dispc_am65x_ovr_set_plane` (the `DISPC_AM625` case of `dispc_ovr_set_plane`) |
| `OVR ATTRIBUTES(layer)` | position y | 30:19 | read from source: `tidss_dispc.c` `dispc_am65x_ovr_set_plane` (the `DISPC_AM625` case of `dispc_ovr_set_plane`) |
| `VP IRQSTATUS` | FRAMEDONE, VSYNC_EVEN, VSYNC_ODD, SYNC_LOST | 0, 1, 2, 4 | read from source: `tidss_dispc.c` `dispc_vp_irq_from_raw`; other bits are shown as `bit<N>` (not named by the sources) |

The script no longer decodes a video-port field in `OVR ATTRIBUTES`. The
earlier decode of bits 13:10 was wrong: no such field is in the driver, and
those bits lie inside the x position (17:6). The driver passes `hw_videoport`
as the overlay index in every `OVR_REG_FLD_MOD`, so the overlay number is the
video port number; the script reports `vp` as the overlay index `n` of
`OVRn` and `zorder` as the layer number.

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

`scripts/testdata/am62p-dss-regs/` holds **synthetic** inputs, written by hand
from the formats above. None comes from a board. They contain no addresses,
host names or serial numbers.

- `regdump.txt`: VP0 enabled with GO set, VP1 disabled, three planes (the third
  disabled, with no layer: AM62P has two planes), one overlay whose layer 0
  holds CHANNELIN 1 (vidl1 = VID0) and layer 1 CHANNELIN 0 (vid = VID1).
- `drm-state.txt`: three planes (the third without CRTC and framebuffer) and one CRTC.
- `unknown.txt`: not a DSS dump; the script must exit 2.
