# afbc_probe

`afbc_probe` is an example of `crates/composition-drm`
(`../afbc_probe.rs`, encoder in `afbc.rs` next to this file). It commits real
Arm AFBC frame buffers to Rockchip VOP2 Cluster planes and reads the kernel log
before and after, so that the AFBC cases `plane_commit` cannot reach (real AFBC
scanout, two Clusters with AFBC in one request, a 5-plane request, the Cluster
AFBC quirk warning) can be tried on a board.

**Everything it prints and every picture taken from it is portability
evidence only.** It is not an M1, M2 or M3 result. An `ok` from the kernel is
not a picture; see "Pairing a still with a log" below.

## What it builds

- AFBC buffers are encoded on the CPU into dumb buffers (no GPU, no vendor
  library). The layout (header, payload, superblock order) is read from source
  in [`docs/afbc-layout-source-2026-12-14.md`](../../../../docs/afbc-layout-source-2026-12-14.md)
  (read from source: Linux `drm_fourcc.h`, `rockchip_drm_vop2.c`, Mesa
  `pan_afbc`). The 32x8 subblock order is inferred; the picture does not depend
  on it, because every superblock is written with uncompressed subblocks and
  the quadrant pattern splits on superblock boundaries.
- Only modifiers the plane lists in its `IN_FORMATS` are used. A pair the plane
  does not list, or an AFBC modifier the encoder cannot build, is a usage error
  before anything is sent. The encoder builds Arm AFBC 16x16 and 32x8 with any
  of YTR, SPARSE, CBR. It refuses SPLIT, TILED, SC, DB, BCH and USM. A plane
  that lists only SPLIT 32x8 pairs therefore stops the presets with a usage
  error naming the plane.
- Formats: `XR24`, `AR24`, `XB24`, `AB24` (long names `XRGB8888`, `ARGB8888`,
  `XBGR8888`, `ABGR8888` also work).
- Patterns: `quadrants` (top left red, top right green, bottom left blue,
  bottom right white) or `solid` (magenta).
- ADDFB2 for an AFBC layer is given `DRM_MODE_FB_MODIFIERS`, the modifier and
  the encoder's pitch and offset (not the dumb buffer's pitch). A linear layer
  gets a plain dumb buffer and a plain ADDFB2, as `plane_commit` does.
- Cursor planes are refused. Use `plane_commit` for those.

## Run

```text
cargo run -p composition-drm --example afbc_probe -- [options] (--preset NAME | --layer SPEC...)
cargo run -p composition-drm --example afbc_probe -- layout WIDTH HEIGHT MODIFIER
```

Run it as root, or with `CAP_SYSLOG`, on a board: otherwise the kernel log
cannot be read (see "Kernel log"). It needs DRM master; if another process holds
it, the program exits 2 saying so and never stops that process. Stopping or
restarting a display server is the session's job, not this tool's.

### Flags

| Flag | Meaning |
|---|---|
| `--device PATH` | DRM device; default `/dev/dri/card0`. A bare argument that is not an option is taken as the device too. |
| `--connector ID` | Connector to use; default the first connected one. |
| `--layer SPEC` | One plane of the request; repeatable. A plane may be named once. |
| `--preset NAME` | `one-cluster`, `two-clusters` or `five-planes`; given once. Ignored (`PRESET ignored`) when any `--layer` is given. |
| `--hold-ms N` | How long the commit stays on screen; default 3000. Make it long enough for a KVM or camera still. |
| `--test-only-only` | Stop after the TEST_ONLY check; nothing is committed. |
| `-h`, `--help` | Print the usage text. |
| `layout WIDTH HEIGHT MODIFIER` | Subcommand, not a flag: prints the encoder's `LAYOUT` line and touches no device. Exit 0, 1 for a refused modifier or size, 2 for a usage error. |

A preset or at least one `--layer` is required.

### `--layer` SPEC

```text
plane=ID,format=F,modifier=M,src=WxH,dst=X,Y,WxH[,zpos=N][,pattern=quadrants|solid]
```

- `plane`: plane id, as `props` or `kms_sweep` print it.
- `modifier`: `linear`, a number (`0x0800000000000041` or decimal), or
  `afbc-16x16` / `afbc-32x8` followed by any of `-sparse`, `-ytr`, `-cbr`
  (for example `afbc-16x16-sparse`, `afbc-32x8-sparse-ytr`).
- `src`: buffer size; the whole buffer is the source rectangle.
- `dst`: position and size on the CRTC (X and Y may be negative).
- `zpos`: value for the plane's `zpos` property (the plane must have one).

## What it does

1. Opens the device, becomes DRM master, takes the connector's preferred mode
   (or the running CRTC's mode: no modeset then) and a CRTC, as `plane_commit`.
2. Reads every plane's `IN_FORMATS`; gates each layer against it.
3. Opens the kernel log, builds the buffers (ADDFB2).
4. **TEST_ONLY**: an atomic `TEST_ONLY` commit of all layers.
5. **Commit** (unless `--test-only-only`): the real commit of the same request,
   even after a failed TEST_ONLY. TEST_ONLY cannot show the Cluster AFBC quirk,
   which is a commit-time `DRM_WARN`; this is why the commit mode exists.
6. Holds for `--hold-ms`, then reads the CRTC `ACTIVE` and each layer plane's
   `FB_ID`, `zpos` and, by GETFB2, the modifier of the frame buffer it shows.
7. Recovery check: a plain commit of the primary plane alone at 1:1 with a
   linear XR24 buffer.
8. Restores the properties it touched to the values read at start.

## Presets

A Cluster plane is one whose `IN_FORMATS` lists an Arm AFBC modifier (vendor
byte 0x08). Each layer takes the plane's best listed pair the encoder can build:
fewest of YTR and CBR, SPARSE before none, then format order XR24, AB24, XB24,
AR24. Sizes are multiples of 32x16, scaling is 1:1, every layer is
`quadrants`, and zpos ascends in layer order where the plane's property is
mutable.

- `one-cluster`: the first Cluster plane that is not the primary (the primary
  if it is the only one), half the output, centred, over the primary, which is
  left as it is.
- `two-clusters`: the first two Cluster planes by id, side by side, each 3/8 of
  the output wide and half as high, both with AFBC in one request. This is the
  request that can trigger the RK3572 quirk.
- `five-planes`: the primary at full output plus the next four non-cursor
  planes by id, as tiles of 1/6 of the output centred on the borders between
  the primary's quadrants; AFBC on every plane that lists a buildable pair,
  linear otherwise. On the RK3588 expect the observed `nplanes > nlayers`
  refusal at TEST_ONLY; the request is still committed, as in `plane_commit`.

A preset that cannot be built (no Cluster plane, fewer than two Clusters, fewer
than five planes) is a usage error naming the count.

## Kernel log

Before the first ADDFB2 the program opens `/dev/kmsg` (non-blocking, at its
end; needs `CAP_SYSLOG` or `dmesg_restrict` 0), or else runs `dmesg`. At each
read point it takes the lines new since the previous read and prints those that
contain (case-insensitive) `drm`, `vop2`, `rockchip` or `afbc`, at most 200
(quirk lines are printed past the cap). Read points: `phase=hold` (after the
hold), `phase=restore` (after the restore), `phase=test-only` (with
`--test-only-only`), `phase=addfb2` (after a refused ADDFB2).

The line it looks for is the RK3572 Cluster AFBC quirk warning:

```text
Cluster1 should not be enabled before Cluster0
```

(see [`docs/rk3572-vop2-session-2026-12-14.md`](../../../../docs/rk3572-vop2-session-2026-12-14.md) §2).
`QUIRK-WARN yes|no|unknown phase=P` reports it: `yes` when a new line contains
the text, `no` when the log was read and it did not, `unknown` when the log
could not be read (`DMESG unavailable <reason>`; run as root).

## Expected output

```text
DATE / KERNEL / DEVICE / DRIVER / MODE lines, as plane_commit prints them
PLANE id 33 Primary possible_on_crtc true zpos 0 cluster yes in_formats 126 formats XR24,...
PRESET two-clusters planes=33,45
START crtc_active=1 primary=33 primary_fb=90
DMESG source=kmsg
LAYER plane=33 format=XR24 modifier=0x0800000000000041 name=afbc-16x16-sparse src=704x528 dst=120,276,704x528 zpos=0 pattern=quadrants
LAYOUT plane=33 width=704 height=528 modifier=0x0800000000000041 ...
ADDFB2 plane=33 ok fb=95
TEST_ONLY ok
COMMIT ok
EXPECT phase=commit "33-tl" x=296 y=408 fx=0.1542 fy=0.3778 rgb=#ff0000
HOLD ms=3000
STATE plane=33 fb=95 zpos=0 fb_modifier=0x0800000000000041
CRTC active=1
DMESG-NEW phase=hold count=2 matched=1
DMESG-LINE [  123.456789] ... Cluster1 should not be enabled before Cluster0
QUIRK-WARN yes phase=hold
RECOVER ok
RESTORE ok
DMESG-NEW phase=restore count=0 matched=0
QUIRK-WARN no phase=restore
VERDICT afbc_probe: DONE
```

(The example values are illustrative.)

- `ADDFB2`, `TEST_ONLY`, `COMMIT`, `RECOVER`, `RESTORE`: `ok` or the errno name
  (`EINVAL`, `ERANGE`, `ENOSPC`, ... or `errno<N>`). `LAYOUT` is printed for AFBC
  layers only.
- `STATE ... fb_modifier=0x...` confirms that the frame buffer shown is the
  AFBC one.
- `DMESG-CUT shown=200 matched=N` follows when more than 200 lines matched.
- Exit status: 0 after `VERDICT afbc_probe: DONE` (whatever TEST_ONLY and the
  commit answered); 1 after `VERDICT afbc_probe: FAIL ADDFB2 plane=ID ERRNO`
  (nothing committed); 2 for a usage error, an unusable device or no DRM
  master (`VERDICT afbc_probe: FAIL usage: ...`).

## Pairing a still with a log

A board session keeps a picture plus a log, never a picture alone. Per run:

1. Save the full stdout of `afbc_probe` (with `--hold-ms` long enough) into the
   session's raw directory.
2. While the hold runs, take a still: `sh scripts/kvm-snapshot.sh OUT.jpg`
   (KVM) or a camera still.
3. `python3 -I scripts/twoplane-expect.py LOG --out DIR` turns the `EXPECT`
   lines into EXPECT JSON, and `python3 -I scripts/camera-check.py` judges the
   still against them.
4. While the hold runs, save the DRM atomic state text and the VOP2 window
   summary from the board's debugfs (the caller captures them; neither parser
   touches a device), then:
   - `python3 -I scripts/drm-state-parse.py [--expect PLANE=AFBC] STATE.txt`
     prints one line per plane with its `fb`, `format`, `modifier` and rects.
   - `python3 -I scripts/vop2-summary-parse.py SUMMARY.txt [--expect WIN=afbc]`
     prints one line per window with `afbc=on(...)`, `src`, `dst` and `zpos`.
5. Save the kernel log of the run and scan it:
   `scripts/drm-dmesg-scan.py DMESG --soc rk3588|rk3572`.

The session page tags each figure observed (board, date), read from source,
inferred or not measured. Results are portability evidence only.

## Tests

```sh
cargo test -p composition-drm --example afbc_probe
```

The host tests check the encoder against a known header and payload layout,
the flag and SPEC parsing, the gating, the presets and the log handling. They
need no device.
