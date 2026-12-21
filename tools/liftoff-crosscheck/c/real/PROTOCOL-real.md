# Real-device driver protocol (xcheck v1 cross-check, C side)

This describes `liftoff-real-driver`, built from `driver_real.c` by
`../../build-liftoff-aarch64.sh`. It runs libliftoff (pin
`c4226a79b7a52f59bb51789b1eda112658609125`, `docs/libliftoff-tests-source.md`)
against a **real** DRM device through real libdrm. The fake path
(`../driver.c`, `../fake_drm.c`, `../PROTOCOL.md`) is separate and unchanged:
the two drivers share no code.

The driver only makes `TEST_ONLY` atomic commits. It never makes a commit
without `DRM_MODE_ATOMIC_TEST_ONLY`, so the display does not change; this holds
with the modeset opt-in too (below), which only adds
`DRM_MODE_ATOMIC_ALLOW_MODESET` to `TEST_ONLY` commits. It does
need DRM master, so the compositor that drives the card must be stopped (or
switched away) first. Stopping and restoring it is the job of the session
script, not of the driver.

## Invocation

```
liftoff-real-driver (--device /dev/dri/cardN | --dry-run) [--register crtc|all]
                    [--timeout-ns N] [--verbose] FILE.xcheck
liftoff-real-driver --composition-layout WxH MODIFIER
liftoff-real-driver --apply-stats NS...
```

- `FILE.xcheck`: one xcheck v1 file. Only `buffer`, `frame`, `layer`, `end`,
  `liftoff-composition-layer`, `liftoff-composition-modifier`,
  `liftoff-modeset`, `liftoff-apply-repeat` and `liftoff-afbc-layers` records
  are used. `output`, `plane`, `format`, `profile` and `group`
  records are parsed and ignored, because the CRTCs and planes come from the
  device.
- `--device PATH`: the DRM card to open (`O_RDWR`).
- `--dry-run`: open no device. Parse the file and print every frame as
  `skipped` (below). Used by the self-test on hosts with no DRM device.
- Exactly one of `--device` and `--dry-run` must be given.
- `--register crtc` (default): for each frame, register with libliftoff only
  the planes whose `possible_crtcs` include the frame's CRTC
  (`liftoff_plane_create`). libliftoff disables every registered plane it does
  not use in its requests, so registering all planes would also disable planes
  that another CRTC is showing. `--register all` calls
  `liftoff_device_register_all_planes`, as the fake driver does.
- `--timeout-ns N`: `liftoff_output_apply_options.timeout_ns`. The default is
  60 s, as in the fake driver, so the search runs to its end.
- `--verbose`: libliftoff debug log on stderr. Without it, only libliftoff
  errors are printed.
- `--composition-layout WxH MODIFIER` (alone, no file, no device): print the
  AFBC layout of a composition buffer of `W` x `H` with `MODIFIER` (spelled
  as in the directive below) as one line
  `aligned=<w>x<h> n=<superblocks> afbc_size=<bytes> pitch=<bytes> dumb=<w>x<h>`
  and exit 0. A modifier without an AFBC layout (linear included) or a size
  of 0 exits 1; a malformed argument exits 2. Used by the self-test. The
  AFBC frame-layer buffers (below) use the same arithmetic, so it gives
  their layout too.
- `--apply-stats NS...` (alone): print the apply-repeat statistics of the
  given times ("Apply-repeat opt-in" below). Used by the self-test.

Exit status: 0 after the `done` line, also when frames were skipped or
rejected. 1 for a fatal error: an unreadable or malformed file, a node that
cannot be opened, a node that is not a DRM device, no DRM master, the
universal-planes or atomic client cap refused, or no dumb buffer support. A
fatal error prints one line on stderr and no `done` line, so a missing `done`
means the run failed. 2 for a usage error.

Diagnostics go to stderr. These are the driver name and version of the device
and the `pixel blend mode` values in use. stdout carries only the lines below.

## Frame mapping

- `frame <name> output=<id>`: `<id>` is the **CRTC object id** on the device,
  for example 39 or 50 in the i.MX95 probe topology. If the device has no such
  CRTC, the frame is `skipped:unknown-output`. If the CRTC has no mode set
  (`mode_valid` 0), it is `skipped:crtc-inactive`, because libliftoff only
  changes plane properties and leaves the CRTC's mode alone. With the modeset
  opt-in (below), such a frame is tested with a `TEST_ONLY` modeset instead.
- Each `buffer` that a frame's layers use becomes one dumb buffer
  (`DRM_IOCTL_MODE_CREATE_DUMB`) plus one framebuffer (`drmModeAddFB2`, no
  modifier flag) for that frame. Buffers are made per frame and freed at its
  end. The contents are left as the kernel zeroes them.
  - Formats: XR24 AR24 XB24 AB24 RX24 RA24 BX24 BA24 XR30 AR30 XB30 AB30
    (32 bpp), RG24 BG24 (24 bpp), RG16 BG16 XR15 AR15 XR12 AR12 YUYV YVYU UYVY
    VYUY (16 bpp), C8 R8 (8 bpp), and NV12 NV21 (4:2:0) and NV16 NV61 (4:2:2).
    A two-plane format is one dumb buffer of 8 bpp, height × 1.5 (4:2:0) or
    height × 2 (4:2:2). The Y plane is at offset 0 and the CbCr plane at
    `pitch × height`, with the same pitch. Any other fourcc is
    `skipped:unsupported-format`.
  - Modifier: only 0 (linear) and `DRM_FORMAT_MOD_INVALID` (implicit) can be
    dumb. Any other modifier is `skipped:unsupported-modifier`, unless the
    AFBC frame-layer opt-in (below) is on and the modifier is Arm AFBC.
- Layers: the properties are those of `../driver.c`. `FB_ID` is the real
  framebuffer. `SRC_*` is the source rectangle `<< 16`, `CRTC_*` is `dst`,
  `zpos` is the rank of a stable sort by `z` (equal `z`: later layer on top),
  and `alpha` and `rotation` are as in the file.
- `pixel blend mode`: the value comes from the device's enum names (`None`
  for opaque, `Pre-multiplied`, `Coverage`), read from the first plane that
  has the property. When no plane has it, the kernel values are used
  (`include/drm/drm_blend.h`: pre-multiplied 0, coverage 1, none 2). These are
  the values libliftoff assumes too: it lets a layer with value 0 onto a plane
  that has no blend property (`plane.c` at the pin). The fake topology numbers
  the same enum differently (`../xcheck_fake.h`: opaque 0, premul 1,
  coverage 2). The fake path is self-consistent, but on a plane without the
  property it lets an **opaque** layer through, where the real kernel and
  libliftoff let a **pre-multiplied** layer through.
- No composition layer is set (`liftoff_output_set_composition_layer` is not
  called), as in the fake driver, unless the file opts in (below). Layers that
  libliftoff cannot place are reported as composed and are not in the
  request.

## Composition-layer opt-in

```
liftoff-composition-layer <on|off>
```

A header directive, shared with the fake driver (`../PROTOCOL.md`): at most
once, after `origin` and before the first `frame` (else exit 1, no stdout).
`off` is the default; with `off` or without the line every line is unchanged.
It is the only way to switch the opt-in on, so that
`scripts/liftoff-board-run.sh`, which passes the driver only the frame file,
runs it unchanged. With `on`, per frame:

- After the layers' framebuffers, one more dumb buffer and framebuffer:
  XR24, linear (no modifier flag), the size of the CRTC's mode
  (`hdisplay` × `vdisplay`). It is made and freed with the others, and a
  failure is `skipped:dumb-<ERRNO>` or `skipped:addfb-<ERRNO>` as for them.
- After the frame's layers, one more libliftoff layer, set with
  `liftoff_output_set_composition_layer`: `FB_ID` that framebuffer,
  `SRC_*` = `0,0,hdisplay,vdisplay` << 16, `CRTC_*` = `0,0,hdisplay,vdisplay`,
  `zpos` 0. `alpha`, `pixel blend mode` and `rotation` stay unset, so a plane
  without those properties can take it; XR24 has no alpha channel, so the
  layer is opaque. The frame's layers take `zpos` rank + 1: the composition
  layer is at the bottom, as in libliftoff's `example/compositor.c` at the pin
  (`libliftoff.h` documents no position).
- Every frame line, `skipped` ones included, ends with ` comp=<plane-id>` (the
  plane libliftoff gave the composition layer) or ` comp=-` (none: not needed,
  not placeable, or not run). `placed`, `planes` and `composed` still count the
  frame's layers only.

`liftoff-crosscheck real --liftoff` accepts the trailing `comp=` and does not
carry it into its result file.

### Composition modifier

```
liftoff-composition-modifier <hex>
```

Lead L-d (`docs/liftoff-afbc-composition-buffer-design.md` §6): a header
directive shared with the fake driver (`../PROTOCOL.md`), for a plane that
lists XR24 with AFBC modifiers only (the RK3588 Cluster primary). At most once,
after `origin` and before the first `frame`; else exit 1, no stdout
(`second liftoff-composition-modifier line`, `liftoff-composition-modifier
after a frame`). The checks:

- `<hex>` is `0x` and 1-16 hex digits. Any other spelling exits 1
  (`liftoff-composition-modifier needs 0x and 1-16 hex digits`).
- Allowed values (else exit 1, `unsupported composition modifier 0x…`):
  - `0x0`: linear. Every stdout line and every ioctl is the same as without
    the directive.
  - Arm AFBC (`modifier >> 52 == 0x080`) with block size code 1 (16x16) or 2
    (32x8) and no `TILED` bit (bit 8). Other flag bits (YTR, SPLIT, SPARSE,
    CBR, SC, DB, BCH, USM) pass through untouched; the kernel decides whether
    a plane lists them.
  - TILED, 64x4, 32x8_64x4, `DRM_FORMAT_MOD_INVALID` and non-Arm modifiers are
    refused: the driver could not compute a size the kernel accepts.
- It needs `liftoff-composition-layer on` in the same header. With the layer
  `off` or absent, the driver exits 1 at the end of the parse
  (`liftoff-composition-modifier without liftoff-composition-layer on`), so a
  frame file cannot carry a silent no-op.
- It is independent of `liftoff-modeset`: any combination may be on.

The composition format stays XR24 and the composition size stays the mode's
(`hdisplay` x `vdisplay`, or with the modeset opt-in the connector's preferred
mode). With an AFBC modifier `m`, block `bw` x `bh` (16x16 or 32x8) and a mode
of `W` x `H`, the composition buffer of each frame is:

```
aligned_w = ALIGN(W, bw); aligned_h = ALIGN(H, bh)
n         = aligned_w * aligned_h / 256
afbc_size = ALIGN(n * 16, 64) + n * 1024
pitch     = aligned_w * 4
dumb      = CREATE_DUMB { width = aligned_w, height = DIV_ROUND_UP(afbc_size, pitch), bpp = 32 }
check     : dumb.pitch == pitch and dumb.size >= afbc_size, else skipped:comp-layout
fb        = drmModeAddFB2WithModifiers(fd, W, H, XR24, { handle }, { dumb.pitch }, { 0 },
                                       { m }, &fb_id, DRM_MODE_FB_MODIFIERS)
```

- `afbc_size` is the kernel's minimum size of an AFBC framebuffer of that size
  (`drm_gem_framebuffer_helper.c`, header 16 bytes per superblock 64-aligned,
  body 1024 bytes per superblock at 32 bpp), which the design page reads from
  source. A driver whose dumb pitch is padded is refused
  (`skipped:comp-layout`), not guessed.
- The buffer is never mapped or written: a dumb buffer is zero-filled and a
  `TEST_ONLY` commit reads no pixel. It is made and freed per frame with the
  others (`drmModeRmFB` + `DRM_IOCTL_MODE_DESTROY_DUMB`). Nothing is
  committed.
- Failures keep the existing reasons, `skipped:dumb-<ERRNO>` and
  `skipped:addfb-<ERRNO>`, plus `skipped:comp-layout`. Each also writes one
  stderr line: `composition-fb: modifier=0x<16 hex> fb=<W>x<H> dumb=<w>x<h>
  pitch=<P> size=<S> afbc_size=<A>: <reason>`. This tells a composition failure
  apart from a layer-buffer failure without changing stdout.
- With the directive, stderr gets one header line at start:
  `composition-modifier: 0x<16 hex>`, or `composition-modifier: linear` for
  `0x0`. Without the directive there is no such line.
- Frame layers stay linear-only (`unsupported-modifier` is unchanged) unless
  the separate AFBC frame-layer opt-in (below) is on; the two directives are
  independent and share the layout code (`create_afbc_fb`).

The frame line has no new field. `liftoff-crosscheck` (`src/xcheck.rs`) reads
the line, checks its spelling and drops it; the allowed values and the
`liftoff-composition-layer on` rule are checked by the C drivers only. The
worked values for 1920 x 1080 (16x16: dumb 1920 x 1105, `afbc_size` 8486400;
32x8: dumb 1920 x 1097, `afbc_size` 8424000) are in the design page §6.2 and
in `selftest.sh`. Not measured on a board.

## Modeset opt-in

```
liftoff-modeset <on|off>
```

A header directive of this driver only (lead L-e of
`3ec4792b:docs/liftoff-board-ok3572-c-2026-12-14.md`): at most once, after `origin` and
before the first `frame` (else exit 1, no stdout: `liftoff-modeset needs on
or off`, `second liftoff-modeset line`, `liftoff-modeset after a frame`).
`off` is the default. It is independent of `liftoff-composition-layer`; both
may be on. As with that directive, the frame file is the only switch, so
`scripts/liftoff-board-run.sh` runs a copy of a frame file with the line added
unchanged. `liftoff-crosscheck` (`src/xcheck.rs`) reads the line and drops it.
The fake driver (`../driver.c`) does not take it: `../fake_drm.c` has no CRTC
mode state, connectors or encoders, so the path cannot be modelled there.

With `off`, without the line, or for a frame whose CRTC already has a mode,
nothing changes: same commits, same flags, same lines. With `on`, a frame
whose CRTC has no mode (`mode_valid` 0), which would be
`skipped:crtc-inactive`, is tested with a modeset instead:

- Connector: the first connector in `drmModeGetResources` order that is
  `DRM_MODE_CONNECTED`, has at least one mode, has an encoder whose
  `possible_crtcs` include the CRTC (`drmModeGetConnector`, which may probe the
  connector, as a compositor does at start), and is not bound to another
  active CRTC (its current encoder's `crtc_id` is 0, the target, or a CRTC
  with no mode). None that could drive the CRTC at all: `skipped:no-mode`.
  Some could, but each drives a different active CRTC:
  `skipped:modeset-no-free-connector`; nothing is sent, so a `reject` of a
  modeset frame is not a take-over of another CRTC's output.
- Mode: the connector's first mode with `DRM_MODE_TYPE_PREFERRED`, else its
  first mode. A `MODE_ID` property blob is made of it
  (`drmModeCreatePropertyBlob`) and destroyed at the end of the frame.
- Before `liftoff_output_apply`, the request gets the connector's `CRTC_ID` =
  the CRTC, the CRTC's `MODE_ID` = the blob and `ACTIVE` = 1. libliftoff keeps
  what the request holds and adds its plane properties after it (its trial
  commits roll back to its own cursor only).
- `liftoff_output_apply(output, req, DRM_MODE_ATOMIC_ALLOW_MODESET, &opts)`:
  libliftoff's trial commits are `DRM_MODE_ATOMIC_TEST_ONLY | flags`
  (`device_test_commit` in `device.c` at the pin), so every trial carries the
  modeset. The final commit is
  `DRM_MODE_ATOMIC_TEST_ONLY | DRM_MODE_ATOMIC_ALLOW_MODESET`. Nothing is
  committed: the CRTC stays off.
- The composition layer (when also on) has the size of that mode.
- stderr gets one line per such frame: `frame <index>: TEST_ONLY modeset of
  CRTC <id> to connector <id> mode <name> (<w>x<h>)`.
- A missing `CRTC_ID`, `MODE_ID` or `ACTIVE` property, or a failed
  `drmModeAtomicAddProperty`, is `skipped:modeset-property`; a failed blob is
  `skipped:modeset-blob-<ERRNO>`.

The frame line has no new field: a modeset frame prints `accept`, `reject:…`
or `skipped:…` like any other. Which frames were tested with a modeset is on
stderr, and follows from the CRTC state: every frame of a CRTC that was off.

## Apply-repeat opt-in

```
liftoff-apply-repeat <N>
```

A header directive of this driver only, for the per-frame apply timing of
WP5-06 (`docs/open-issues.md`): one `apply_ns` per frame is a single sample,
while the Rust `advise` and `Engine::plan+validate` times are medians over
iterations. At most once, after `origin` and before the first `frame`; else
exit 1, no stdout, one stderr line:

- `liftoff-apply-repeat needs a count from 1 to 1000`: `<N>` missing, more
  than one value, or not a decimal count from 1 to 1000 written with digits
  only and no leading zero (`0`, `1001`, `01`, `+3`, `0x10`, `1e3` are
  refused).
- `second liftoff-apply-repeat line`.
- `liftoff-apply-repeat after a frame` (also inside a frame or between
  frames).

Without the line nothing changes, byte for byte: the same ioctls, the same
stdout and stderr (`selftest.sh` checks the `--dry-run` lines; the dry-run
output of every `.xcheck` file in the repository was compared with the
driver before the opt-in when it was added, 2026-12-18). As with the other
directives, the frame file is the only switch. It is independent of the
other opt-ins; any combination may be on. `liftoff-crosscheck`
(`src/xcheck.rs`) checks the line with the same rules and drops it. The fake
driver (`../driver.c`) does not take it: it refuses it as an unknown record
(exit 1), as it does `liftoff-modeset` (`../PROTOCOL.md`).

With the line, for each frame whose first `liftoff_output_apply` returned 0
(an `accept` or `reject:` line):

1. Steps 1-5 below run as without the opt-in. The verdict, `placed`,
   `planes`, `composed`, `apply_ns`, `test_ns` and `comp` come from that first
   apply and its final `TEST_ONLY` commit only, exactly as without the opt-in.
2. Then `liftoff_output_apply` runs `N` more times (the repeats). Each repeat:
   - makes a **new** liftoff device on the same card, registers the planes
     (`--register`), and makes a new output and new layers (and the
     composition layer, when on) with the same properties as the first apply,
     on the same framebuffers;
   - makes a new request (`drmModeAtomicAlloc`); for a modeset frame it adds
     the same connector `CRTC_ID`, `MODE_ID` (the same blob as the first
     apply) and `ACTIVE` = 1 first, and uses the same flags
     (`DRM_MODE_ATOMIC_ALLOW_MODESET`);
   - times `liftoff_output_apply(output, req, flags, &opts)` alone, as
     `apply_ns` is timed (same `--timeout-ns`); making and freeing the objects
     is outside the timed span;
   - makes no final `TEST_ONLY` commit of its own, and frees the request and
     every libliftoff object it made.
   libliftoff's trial commits stay `DRM_MODE_ATOMIC_TEST_ONLY | flags`, as in
   the first apply: no repeat ever makes a commit without `TEST_ONLY`.
3. A repeat whose `liftoff_output_apply` returns an error (or whose objects
   or request cannot be made) ends the repeats of that frame: the statistics
   are over the repeats before it, `apply_n` says how many, and stderr gets
   one line `frame <index>: apply repeat <k> of <N>: <reason>; <m> timed`
   (`<reason>` as the skip reasons, for example `apply-EINVAL`). The frame
   line keeps the first apply's verdict.

Why a new device per repeat. libliftoff reuses the previous allocation of an
output when nothing changed since its last apply, and then runs no search.
`liftoff_output_apply` in `alloc.c` at the pin:

```
	update_layers_priority(device);
	update_layers_fb_info(output);

	ret = reuse_previous_alloc(output, req, flags);
	if (ret == 0) {
		log_reuse(output);
		mark_layers_clean(output);
		return 0;
	}
	log_no_reuse(output);
```

`reuse_previous_alloc` fails, and so lets the search run, only if
`output->layers_changed` is set (`"a layer has been added or removed"`), a
layer needs a new allocation (`layer_needs_realloc`: `layer->changed`, set
when a property is added or unset, or a changed property value), or the layer
priority order changed. Both apply paths end with `mark_layers_clean(output)`,
which clears `layers_changed` and each `layer->changed` and copies every
property value to `prev_value`. A second apply of the same output with the
same properties would therefore time the reuse shortcut (one `TEST_ONLY` of
the previous allocation), not the search. A new output and new layers do not
have that state: `liftoff_layer_create` (`layer.c`) ends with
`output->layers_changed = true;`, as for the first apply. The device is made
new too, for two reasons: `update_layers_priority` counts applies per device
(`device->page_flip_counter++; period_elapsed = device->page_flip_counter >=
LIFTOFF_PRIORITY_PERIOD;`, 60 at the pin) and changes layer priorities, and so
the search order, when the period elapses, which would happen within a
1000-repeat run on one device; and a new device starts from the same state as
the first apply's (no plane bound to a layer). Marking the layers changed by
hand instead is not possible through the public API (`layer->changed` is
private; `liftoff_layer_unset_property` sets it but reorders the layer's
property array). With `--verbose`, libliftoff logs `Computing plane
allocation on output <id>` once per apply, first and repeats, and never
`Reusing previous plane allocation`.

The frame line gets new trailing fields after all the existing ones (after
` comp=…` when the composition layer is on):

```
 apply_n=<m> apply_med_ns=<ns> apply_min_ns=<ns> apply_max_ns=<ns> apply_p10_ns=<ns> apply_p90_ns=<ns>
```

- `apply_n`: the number of timed repeats, `N` unless a repeat failed (3.
  above). The first apply is not among them: its time stays `apply_ns`, as
  without the opt-in, so that a cost of the frame's first call, if there is
  one, stays out of the statistics and `apply_ns` keeps its meaning.
- Over the `m` repeat times sorted ascending, `v[1] <= … <= v[m]`:
  - `apply_min_ns` = `v[1]`, `apply_max_ns` = `v[m]`;
  - `apply_med_ns`: the median. Odd `m`: `v[(m+1)/2]`. Even `m`: the mean of
    the two middle values rounded down, `floor((v[m/2] + v[m/2+1]) / 2)`.
  - `apply_p10_ns`, `apply_p90_ns`: nearest-rank percentiles,
    `v[ceil(p * m / 100)]` with `p` 10 and 90 (rank at least 1). For `m` = 1
    every field is the one time.
  - So `min <= p10 <= med <= p90 <= max` always holds.
- A `skipped` line (any reason, `dry-run` included: no apply ran, or the first
  apply failed with `apply-<ERRNO>`) and a tested frame whose first repeat
  already failed print ` apply_n=0` and no other new field.

The times are `CLOCK_MONOTONIC` wall times on the device, like `apply_ns`. A
figure taken from such a line is a dated measurement of that board, under its
own CPU frequency setting; this protocol makes no claim about any device.

`--apply-stats NS...` (alone, no file, no device; 1 to 1000 values, each a
decimal count of nanoseconds written with digits only, at most 2^63-1) prints
the fields above for those values as one line without the leading space and
exits 0; any other argument list exits 2. The frame lines use the same
function, so `selftest.sh` checks the median, the percentiles and the input
order through it, without a device.

`liftoff-crosscheck real --liftoff` (`src/real.rs`) accepts the trailing
fields, checks their order, spelling and `min <= p10 <= med <= p90 <= max`,
and does not carry them into its result file: a tool that needs them reads
`liftoff.out`.

## AFBC frame-layer opt-in

```
liftoff-afbc-layers <on|off>
```

A header directive of this driver only, for leads L-c and L-d
(`docs/liftoff-board-nanopc-t6-2026-12-15-leads.md`): the RK3588 Cluster planes (the 4x
scaling class) list ARGB/XRGB only with Arm AFBC modifiers, and libliftoff
offers a plane only the layers whose (format, modifier) pair is in its
`IN_FORMATS` (`3ec4792b:docs/liftoff-board-nanopc-t6-2026-12-14.md` §3.3,
`docs/liftoff-board-nanopc-t6-2026-12-15-leads.md` §4). So with linear
frame-layer buffers no layer can reach a Cluster plane. At most once, after
`origin` and before the first `frame`; else exit 1, no stdout, one stderr
line: `liftoff-afbc-layers needs on or off` (missing, other or more than one
value), `second liftoff-afbc-layers line`, `liftoff-afbc-layers after a
frame` (also inside a frame or between frames). It is independent of the
other directives: any combination may be on, and it changes neither the
composition buffer (`liftoff-composition-modifier`) nor the apply repeats.
As with the others, the frame file is the only switch. The fake driver
(`../driver.c`) does not take it: it refuses it as an unknown record (exit 1).

With `off` or without the line nothing changes, byte for byte: the same
ioctls and the same stdout and stderr (`selftest.sh` checks the `--dry-run`
lines with `on`, `off` and without the line; the `--dry-run` stdout and
stderr of all 123 tracked `.xcheck` files of the repository were the same as
the driver before the opt-in when it was added, 2026-12-18). A frame-layer
buffer with a non-linear modifier stays `skipped:unsupported-modifier`.

With `on`, a frame-layer buffer whose `buffer` record has an Arm AFBC
modifier is made in place of being skipped. Which modifiers count is the
composition modifier's rule (`afbc_block`, "Composition modifier" above):
Arm AFBC (`modifier >> 52 == 0x080`), block size code 1 (16x16) or 2 (32x8),
no `TILED` bit; other flag bits pass through and the kernel decides. Any
other non-linear modifier (TILED, 64x4, 32x8_64x4, non-Arm, non-AFBC Arm
types) stays `skipped:unsupported-modifier`, as without the opt-in. For an
AFBC buffer the device-free checks are, in this order:

- fourcc not in the format list: `skipped:unsupported-format` (as before);
- width or height 0: `skipped:empty-buffer` (as before);
- not a 32 bpp single-plane format of the list (XR24 AR24 XB24 AB24 RX24
  RA24 BX24 BA24 XR30 AR30 XB30 AB30), or a size without an AFBC layout
  (width or height above 65536): `skipped:afbc-layer-layout`.

So `--dry-run` shows these as for any buffer. On a device, the buffer is one
dumb buffer and one framebuffer per frame, made by the same helper as the
AFBC composition buffer (`create_afbc_fb`) with the same layout arithmetic
("Composition modifier" above, with the buffer's `W` x `H` and fourcc in
place of the mode and XR24):

```
dumb = CREATE_DUMB { width = aligned_w, height = DIV_ROUND_UP(afbc_size, pitch), bpp = 32 }
check: dumb.pitch == pitch and dumb.size >= afbc_size, else skipped:afbc-layer-layout
fb   = drmModeAddFB2WithModifiers(fd, W, H, fourcc, { handle }, { dumb.pitch }, { 0 },
                                  { modifier }, &fb_id, DRM_MODE_FB_MODIFIERS)
```

- `afbc_size` uses 4 bytes per pixel, which is why only 32 bpp formats are
  taken. `--composition-layout WxH MODIFIER` prints the same numbers for a
  layer buffer of that size (`selftest.sh` checks 128x128, 1024x1024 and
  1280x1280 with `0x0800000000000041`, and 256x64 with `0x0800000000000002`,
  and compares the 16x16 ones with `afbc_probe layout` when cargo is found).
- Failures: `skipped:dumb-<ERRNO>`, `skipped:addfb-<ERRNO>`
  (`drmModeAddFB2WithModifiers` failed) and `skipped:afbc-layer-layout`. Each
  also writes one stderr line `afbc-layer-fb: buffer=<id>
  modifier=0x<16 hex> fb=<W>x<H> dumb=<w>x<h> pitch=<P> size=<S>
  afbc_size=<A>: <reason>`, like the `composition-fb:` line.
- The framebuffer is the layer's `FB_ID`; nothing else of the layer changes.
  The buffer is made once per frame, so the first apply and every
  apply-repeat use the same framebuffer.
- Whether a plane can take the layer is libliftoff's decision, not the
  driver's: libliftoff reads the framebuffer back (`drmModeGetFB2`, with
  `DRM_MODE_FB_MODIFIERS` and the modifier) and offers the layer only to
  planes whose `IN_FORMATS` lists that (format, modifier) pair
  (`plane_check_layer_fb`, read from source at the pin). On a plane that
  lists the pair the kernel answers each `TEST_ONLY` trial; elsewhere the
  layer is not placeable and is reported as composed.
- Contents: the dumb buffer is zero-filled and never mapped or written. A
  `TEST_ONLY` commit reads no pixel, so zeroed AFBC headers are not looked
  at. A kernel may refuse such headers at a real commit, which this driver
  never makes; that a dumb-backed, zeroed AFBC framebuffer passes ADDFB2 and
  `TEST_ONLY` is what was observed for the composition buffer on the
  NanoPC-T6 (observed (nanopc-t6, 2026-12-15),
  `docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md`); for frame-layer
  buffers, a zeroed, dumb-backed AFBC frame-layer buffer passed ADDFB2 and
  `TEST_ONLY` on Cluster0 (observed (nanopc-t6, 2026-12-18),
  `../../../../docs/liftoff-board-nanopc-t6-cluster-afbc-2026-12-18.md`).
- With the line, stderr gets one header line at start: `afbc-layers: on`
  (after the `composition-modifier:` line when both are present). With
  `off` or without the line there is no such line.

The frame line has no new field. `liftoff-crosscheck` (`src/xcheck.rs`)
reads the line, checks it with the same rules and drops it; the buffers'
modifiers are read as always. **The Rust leg of `liftoff-crosscheck real`
does not make AFBC buffers**: `src/real.rs` makes linear dumb buffers only
and refuses any other modifier, so such a buffer is noted `buffer <id> not
made` and every frame that uses it is skipped on the Rust side
(`buffer-<id>-not-made`). That is intended: the check this opt-in serves is
about libliftoff and the kernel (which plane libliftoff offers an AFBC layer,
and what the kernel answers), not about the Rust planners. Frame file:
`frames/board/nanopc-t6-rk3588-cluster-scaling.xcheck` (observed (nanopc-t6, 2026-12-18),
`../../../../docs/liftoff-board-nanopc-t6-cluster-afbc-2026-12-18.md`: the
kernel accepted up to 8x up and down scaling on Cluster0 at `TEST_ONLY`, so
it does not enforce the Cluster 4x figure there; only Cluster0 was tried and
a `TEST_ONLY` accept is not a picture).

## Per frame

Per frame, the driver does the following:

1. Create the dumb buffers and framebuffers (with the AFBC frame-layer
   opt-in, AFBC ones for AFBC buffers).
2. Create a liftoff device on the card, register the planes, and create the
   output and the layers.
3. `liftoff_output_apply(output, req, 0, &opts)`; for a modeset frame the
   modeset properties are in `req` first and the flags are
   `DRM_MODE_ATOMIC_ALLOW_MODESET`. libliftoff's own trial
   commits go to the kernel as `DRM_MODE_ATOMIC_TEST_ONLY` through real libdrm.
   The time this takes is `apply_ns`.
4. `drmModeAtomicCommit(fd, req, DRM_MODE_ATOMIC_TEST_ONLY, NULL)` on
   libliftoff's final request (`| DRM_MODE_ATOMIC_ALLOW_MODESET` for a
   modeset frame). Its result is the verdict, and its time is `test_ns`.
5. Read `liftoff_layer_get_plane` and `liftoff_layer_needs_composition` for
   each layer.
6. With the apply-repeat opt-in, the `N` repeats ("Apply-repeat opt-in"
   above), then the frame line.
7. Free the request, the mode blob, the layers, the output, the liftoff
   device, the framebuffers and the dumb buffers.

Times are `CLOCK_MONOTONIC` wall times on the device, in nanoseconds. A time
in a report is a dated measurement from such a run.

## Lines on stdout

One line per frame, in file order, then one final line. The grammar is exact.
Fields are separated by one space.

```
frame <index> <name> liftoff verdict=<verdict> placed=<m>/<n> planes=<planes> composed=<composed> apply_ns=<ns> test_ns=<ns>
done frames=<count>
```

With `liftoff-composition-layer on` (above), each frame line ends with
` comp=<plane-id|->`. With `liftoff-apply-repeat <N>` (above), the
apply-repeat fields follow, after `comp=` when both are on.

- `<index>`: the 0-based position of the frame in the file.
- `<name>`: the frame name from the file.
- `liftoff`: the planner that made the line. It is a literal word, so that
  lines from other planners (`advise`, `engine`) can be joined to these by
  `<index>` and `<name>`.
- `<verdict>` is one of:
  - `accept`: the final `TEST_ONLY` returned 0.
  - `reject:<ERRNO>`: the final `TEST_ONLY` failed. `<ERRNO>` is the symbolic
    name (`EINVAL`, `ERANGE`, `ENOSPC`, `EBUSY`, `EACCES`, ...), or `E<number>`
    for a code without a name in the driver's table.
  - `skipped:<reason>`: the frame was not tested (see the reasons below).
- `placed=<m>/<n>`: `<m>` is the number of layers that libliftoff put on a
  plane, and `<n>` is the number of layers in the frame.
- `<planes>`: for each layer in file order, `<layer>:<plane-id>`, or
  `<layer>:-` when the layer is on no plane. `<layer>` is the 0-based index of
  the layer in the frame. The entries are joined by `,`. A frame with no
  layers prints `-`.
- `<composed>`: the 0-based indices of the layers for which
  `liftoff_layer_needs_composition` is true, joined by `,`, or `-` for none.
  A layer with alpha 0 is on no plane and is not composed.
- `apply_ns`, `test_ns`: as above. Both are 0 in a `skipped` line.
- `done frames=<count>`: the number of frame lines printed. It is always the
  number of frames in the file.

Skip reasons:

| reason | cause |
| --- | --- |
| `dry-run` | `--dry-run`: no device was opened |
| `unknown-buffer` | a layer names a buffer id the file does not define |
| `unsupported-format` | buffer fourcc not in the format list above |
| `unsupported-modifier` | buffer modifier other than 0 or `DRM_FORMAT_MOD_INVALID` (with the AFBC frame-layer opt-in on: and not an Arm AFBC modifier the driver takes) |
| `empty-buffer` | buffer width or height 0 |
| `unknown-output` | no CRTC with the frame's output id on the device |
| `crtc-inactive` | the CRTC has no mode set (and the modeset opt-in is off) |
| `no-mode` | modeset opt-in on, CRTC off, and no connected connector with a mode can drive it |
| `modeset-no-free-connector` | modeset opt-in on, CRTC off: a connected connector with a mode could drive it, but every such connector is bound to a different active CRTC |
| `modeset-property` | modeset opt-in on: a connector `CRTC_ID` or CRTC `MODE_ID` / `ACTIVE` property is missing, or adding it to the request failed |
| `modeset-blob-<ERRNO>` | modeset opt-in on: `drmModeCreatePropertyBlob` of the mode failed |
| `dumb-<ERRNO>` | `DRM_IOCTL_MODE_CREATE_DUMB` failed |
| `addfb-<ERRNO>` | `drmModeAddFB2` failed (for example, a format the driver does not take); for an AFBC composition or frame-layer buffer, `drmModeAddFB2WithModifiers` failed |
| `comp-layout` | composition modifier AFBC: no layout for the mode, or the dumb buffer's pitch or size does not match the layout |
| `afbc-layer-layout` | AFBC frame-layer opt-in on, AFBC buffer: not a 32 bpp single-plane format, no AFBC layout for its size, or the dumb buffer's pitch or size does not match the layout |
| `liftoff-device`, `liftoff-planes`, `liftoff-output`, `liftoff-layer`, `liftoff-property` | the libliftoff object or property call failed |
| `atomic-alloc` | `drmModeAtomicAlloc` failed |
| `apply-<ERRNO>` | `liftoff_output_apply` returned an error, so there is no request to test |

The checks without a device come first, in this order: `unknown-buffer`,
`unsupported-format` / `unsupported-modifier` / `empty-buffer` /
`afbc-layer-layout` (AFBC frame-layer opt-in on only), then `dry-run`. So `--dry-run` already shows which frames cannot run on any
device.

In a `skipped` line, `<planes>` lists every layer as `-` and `<composed>` is
`-`.

Example (the format only, not a measurement):

```
frame 0 two-layer liftoff verdict=accept placed=2/2 planes=0:31,1:42 composed=- apply_ns=812345 test_ns=60321
frame 1 video liftoff verdict=reject:EINVAL placed=1/2 planes=0:31,1:- composed=1 apply_ns=1523001 test_ns=70112
frame 2 tiled liftoff verdict=skipped:unsupported-modifier placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0
done frames=3
```

Regular expression for a frame line (used by `selftest.sh`):

```
^frame [0-9]+ [^ ]+ liftoff verdict=(accept|reject:E[A-Z0-9]+|skipped:[a-z0-9-]+(-E[A-Z0-9]+)?) placed=[0-9]+/[0-9]+ planes=(-|[0-9]+:([0-9]+|-)(,[0-9]+:([0-9]+|-))*) composed=(-|[0-9]+(,[0-9]+)*) apply_ns=[0-9]+ test_ns=[0-9]+$
```

With the composition-layer opt-in on, `$` is preceded by ` comp=([0-9]+|-)`.
The modeset opt-in, the composition modifier and the AFBC frame-layer opt-in
do not change the grammar.
With the apply-repeat opt-in on, `$` is preceded by
`( apply_n=0| apply_n=[1-9][0-9]* apply_med_ns=[0-9]+ apply_min_ns=[0-9]+ apply_max_ns=[0-9]+ apply_p10_ns=[0-9]+ apply_p90_ns=[0-9]+)`
(after `comp=` when that is on too). One expression for every line, with and
without both opt-ins (`re_rep` in `selftest.sh`):

```
^frame [0-9]+ [^ ]+ liftoff verdict=(accept|reject:E[A-Z0-9]+|skipped:[a-z0-9-]+(-E[A-Z0-9]+)?) placed=[0-9]+/[0-9]+ planes=(-|[0-9]+:([0-9]+|-)(,[0-9]+:([0-9]+|-))*) composed=(-|[0-9]+(,[0-9]+)*) apply_ns=[0-9]+ test_ns=[0-9]+( comp=([0-9]+|-))?( apply_n=0| apply_n=[1-9][0-9]* apply_med_ns=[0-9]+ apply_min_ns=[0-9]+ apply_max_ns=[0-9]+ apply_p10_ns=[0-9]+ apply_p90_ns=[0-9]+)?$
```

## Build

```
tools/liftoff-crosscheck/build-liftoff-aarch64.sh            # static aarch64, cross (clang)
tools/liftoff-crosscheck/build-liftoff-aarch64.sh --host     # this host, system libdrm
tools/liftoff-crosscheck/build-liftoff-aarch64.sh --native --liftoff-src DIR   # on the board
```

The last line printed is the binary's path. In cross mode, `versions` next to
the binary records the libliftoff and libdrm commits, the compiler, the linker
and the sysroot packages. See the header of the script for the sources, pins
and directories. libdrm is the core of tag `libdrm-2.4.123`, commit
`25dec5b91fe4d2638787d033a0b22b6c1dc145e0` (MIT). Neither libliftoff nor libdrm
is vendored.

`--native`, on an aarch64 board, in `/tmp` there. Copy over
`build-liftoff-aarch64.sh`, `c/real/driver_real.c` (keep the relative layout)
and the libliftoff tree. If the copy has no `.git`, write the pin into
`.liftoff-crosscheck-commit` at its top. libdrm comes from the board
(`pkg-config libdrm`, or `LIBDRM_CFLAGS`/`LIBDRM_LIBS`, for example
`LIBDRM_LIBS=/usr/lib/libdrm.so.2` when there is no `.so` symlink). If the
board has no libdrm headers, copy the libdrm tree too and set `LIBDRM_SRC`
(this needs `python3` on the board). The native build is linked against the
board's libdrm and is not static.

## Self-test

`selftest.sh` builds with `--host` and checks the following: the `--dry-run`
lines word for word (including NV12, an empty frame and the device-free skip
reasons), the line grammar, the composition-layer opt-in on
`../testdata/composition.xcheck` (`comp=-` lines with `on`, unchanged lines
with `off` and without the line, refusal of a bad, repeated or late
directive; where the composition layer goes needs a device and is checked
with the fake driver in `../selftest.sh` only), the modeset opt-in on
`../testdata/modeset.xcheck` (the same lines with `on`, `off` and without the
line, also with both opt-ins on; the new skip reasons (`no-mode`, `modeset-no-free-connector`, ...) fit the grammar; refusal
of a bad, missing, repeated, late or in-frame directive; the modeset itself,
the connector choice, `skipped:no-mode` and `skipped:modeset-no-free-connector` need a device and are checked by no self-test), the
composition modifier (with `0x0` and AFBC the lines of the composition layer
on and the `composition-modifier:` stderr line, none without the directive;
also with `liftoff-modeset` on and off; `comp-layout` fits the grammar;
refusal of TILED, 64x4, `DRM_FORMAT_MOD_INVALID`, a non-Arm modifier, bad
spellings, a repeated, late or in-frame line, and of the line with the
composition layer off or absent; `--composition-layout` against the design
page's rows and an odd size, the kernel's generic ADDFB2 size bound, and,
when cargo is found, the `kernel_min_size` of `afbc_probe layout` in
`crates/composition-drm`; the AFBC buffer itself needs a device), the
apply-repeat opt-in (` apply_n=0` lines with `N` 1, 3 and 1000, also with
the composition layer, the modeset opt-in and every opt-in on; the line
grammar with and without the statistics; refusal of bad values, a missing or
second value, a repeated line and a line after, inside or between frames;
`--apply-stats` for odd and even counts, unsorted input, 1 to 1000 values
and its usage errors; the repeats themselves need a device), the AFBC
frame-layer opt-in (lines with `on`, `off` and without the line, alone and
with every other opt-in; which modifiers, formats and sizes are made or
skipped with `afbc-layer-layout`; the `afbc-layers: on` stderr line;
refusal of bad, missing, repeated, late, in-frame and between-frame lines;
`--composition-layout` for layer sizes; the RK3588 Cluster scaling board
file with and without the line; the AFBC buffer itself and libliftoff's
plane choice need a device), the
usage errors (exit 2),
and the fatal errors (exit 1, no stdout). For the fatal errors it uses a missing file, a missing
node, `/dev/null` as a non-DRM node, and malformed files. It never opens a DRM
device. A build or scratch dir inside the git tree is refused unless
`git check-ignore` says the path is ignored (the repository ignores
`.selftest-tmp/`, so `TMPDIR="$PWD/.selftest-tmp"` works). `selftest.sh` looks
for libdrm >= 2.4.108 in this order: the system pkg-config, `$LIBDRM_PREFIX`,
the `$CONNECTED_DEPS_DIR/libdrm-*` prefixes (`lib/pkgconfig` and
`lib/x86_64-linux-gnu/pkgconfig`; it sets `PKG_CONFIG_PATH` and
`LD_LIBRARY_PATH`), and else runs `build-libdrm.sh`, which builds libdrm
2.4.125 from its upstream tarball (checksum pinned, core library only, meson
and ninja, a meson venv under the deps dir if meson is missing, needs
network) into `${CONNECTED_DEPS_DIR:-$HOME/.cache/hwlayer-deps}/libdrm-2.4.125`
and reuses an existing build.
`../../build-liftoff-aarch64.test.sh` checks the build script's
argument handling. If a cross build exists, it also checks that `file` reports
a static aarch64 ELF.
