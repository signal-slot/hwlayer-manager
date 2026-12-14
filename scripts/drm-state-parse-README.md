# drm-state-parse

Parses the text of the DRM debugfs atomic state file (`dri/<N>/state`) into one
line per plane, so a board session can log that a plane really holds an AFBC
framebuffer next to its picture. Python 3 standard library only; run with
`python3 -I`. It reads a file or stdin and never touches a device, a debugfs
mount, DRM, udev or seat configuration: the caller saves the state text
(e.g. `cat` of the debugfs file) and hands it over.

    python3 -I scripts/drm-state-parse.py [--json] [--expect PLANE=MODIFIER]... [FILE|-]

Output, one line per plane:

    plane[31] Cluster0-win0 crtc=video_port0 fb=71 format=XR24 modifier=0x0800000000000052 (AFBC_32x8|YTR|SPARSE) size=1280x720 src=... crtc-pos=... rotation=0x1 (rotate-0)

A plane without a framebuffer prints `fb=0` and `-` for format, modifier and size.
`size` is the framebuffer size, `src` and `crtc-pos` are the strings the kernel
prints (`src-pos` is 16.16 fixed point shown as decimals). With `--json` stdout
is one JSON document (`planes`, `checks`); STATE-CHECK lines then go to stderr.

## --expect

`--expect PLANE=MODIFIER` (repeatable). PLANE is a plane name (`Cluster0-win0`)
or the numeric object id (`31` or `plane[31]`). MODIFIER is a hex/decimal
value, `AFBC` (any Arm AFBC modifier), `LINEAR` (0) or `NONE` (no framebuffer).
Each prints `STATE-CHECK: PASS|FAIL <plane> want=... have=...`. Exit status:
0 all pass, 1 a check failed or no plane found, 2 unreadable input.

## AFBC decoding

Decoded locally from the `drm_fourcc.h` bit layout: vendor Arm = 0x08 in bits
63:56, type AFBC = 0 in bits 55:52, block size in bits 3:0 (1 = 16x16,
2 = 32x8, 3 = 64x4, 4 = 32x8_64x4), flags YTR bit 4, SPLIT 5, SPARSE 6, CBR 7,
TILED 8, SC 9, DB 10, BCH 11, USM 12. Unknown bits are named, not dropped.
Note the kernel prints `modifier=0x%llx` without padding, so the leading zero
of the vendor byte is absent in the dump; the output line pads to 16 digits.

## Kernel source of the format

Tag: Linux v6.18 (the vendor/mainline tree the RK3588 session ran, v6.18.55;
the print functions are unchanged in layout for years):

- `drivers/gpu/drm/drm_atomic.c`: `drm_atomic_plane_print_state` (via
  `drm_atomic_print_new_state` / `plane->funcs->atomic_print_state`) prints
  `plane[%u]: %s`, `crtc=`, `fb=`, `crtc-pos=`, `src-pos=`, `rotation=%x`.
- `drivers/gpu/drm/drm_framebuffer.c`: `drm_framebuffer_print_info` prints
  `format=%p4cc`, `modifier=0x%llx`, `size=%ux%u` and the `layers:` block.
- `drivers/gpu/drm/drm_plane.c`: `drm_atomic_plane_print_state` in some
  trees lives here; the fields are the same.
- `include/uapi/drm/drm_fourcc.h`: `fourcc_mod_code`, `DRM_FORMAT_MOD_ARM_AFBC`.

## Evidence tags

The fixtures in `drm-state-parse-fixtures/` are written from those print
statements: tag **read from source**, not observed on any board. Only a
state file saved on a board in a session is tagged observed (board, date).
The fixture contents (plane names, ids, sizes) are illustrative. This was not
checked against a kernel checkout in this environment; the format strings are
quoted from memory of the source and must be confirmed against the tagged
files on the first observed dump.

## Test

    sh scripts/drm-state-parse.test.sh
