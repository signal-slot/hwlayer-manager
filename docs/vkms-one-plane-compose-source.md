# vkms: a one-plane CRTC and its CRC for the pre-composition test (source read)

Date: 2026-12-24. Item `src-vkms-one-plane` of plan #487. **Nothing was run**:
no vkms module was loaded and no DRM device was touched; this page is a
source read. vkms is a virtual device, so nothing here is a hardware result.

Tags: **read from source** (file:function, kernel tag) means the text of the
upstream file at that tag was read for this page. **read from repository**
means a file of this repository. **inferred** means reasoning from those, not
checked by a run. The sources were fetched from `torvalds/linux` at v6.8,
v6.12 and v6.17 (`drivers/gpu/drm/vkms/`). The CI VM boots the pinned Ubuntu
`6.8.0-149-generic` kernel (read from `docs/ci-vkms.md`); that is Ubuntu's
6.8 tree, so v6.8 is the reference here and any Ubuntu backport to vkms is
**inferred** absent. A developer running the script locally boots whatever
`VKMS_KERNEL` points at (default `/usr/src/linux`), so v6.12 and v6.17 are
listed where they differ.

## Summary

| # | Answer |
| --- | --- |
| 1 | Cheapest: **lease** only the CRTC, connector and primary plane to the engine, inside the existing boot. A second boot with `enable_overlay=0 enable_cursor=0` also works but needs script and vm-init changes. |
| 2 | The CRC depends only on the composed 16-bit-per-channel pixels of the visible mode area, not on the framebuffer format, its alpha byte, its pitch or the plane order (with one plane). |
| 3 | The integer 8-bit blend and vkms agree exactly only where `d*(255-A)` is a multiple of 255 (opaque or fully transparent source, or black/white destination). Elsewhere vkms keeps 16 bits and differs by up to 128/65535; the flat reference must then be rendered with the same 8-bit blend code. |

## 1. Ways to get a one-plane CRTC

**What vkms builds.**

- Module parameters, v6.8 `vkms_drv.c`: `enable_cursor` (default true),
  `enable_writeback` (default true), `enable_overlay` (default false), all
  `bool`, mode 0444, so settable at load time only (read from source, v6.8,
  v6.12, v6.17).
- `vkms_output.c:vkms_output_init` (v6.8) always creates the primary plane;
  creates `NUM_OVERLAY_PLANES` overlays only if `config->overlay`; creates a
  cursor plane only if `config->cursor` (read from source, v6.8). In v6.12
  the parameters feed the same config; in v6.17
  `vkms_config.c:vkms_config_default_create(enable_cursor, enable_writeback,
  enable_overlay)` builds primary, optional overlays (`NUM_OVERLAY_PLANES` of
  them) and optional cursor (read from source, v6.17).
- So `enable_overlay=0 enable_cursor=0` gives exactly one plane, the primary
  (read from source, v6.8 and v6.17). With `enable_overlay=0` alone, the
  device still has a cursor plane (read from source). Each plane reports the
  one CRTC through `possible_crtcs` (`vkms_plane_init`, v6.8).
- **configfs**: `vkms_configfs.c` is absent at v6.8, v6.12, v6.17 and v6.18
  (HTTP 404 on the tag) and present at v6.19 (read from source). A VM kernel
  older than v6.19 has no configfs route, and the pinned CI kernel (6.8) does
  not. Whether a kernel newer than that would also allow a plane to be
  removed through configfs was not read (not measured; not needed here).
- Planes cannot be added or removed at runtime in v6.8 (the configuration is
  fixed in `vkms_init`, which reads the three parameters, `vkms_drv.c`
  lines ~248-250; read from source).

**How the VM loads vkms.**

- `scripts/vkms-vm-test.sh` writes one `modules.list` for one boot, with
  `params=" enable_overlay=1 enable_cursor=1"` on the vkms line, and boots
  QEMU once; `tools/vm-init` reads `/modules.list`, calls `finit_module`
  with the parameter string, and has no `delete_module` call (read from
  repository: `grep` finds none). The ten commands of `commands.list` all run
  in that boot against the overlay-enabled device.
- Every existing test needs the overlay (`vkms.rs` two-plane tests,
  `twoplane`, the fence tests), so a boot without overlays cannot replace it.

**Option A, module parameter in a second boot (more expensive).**
It needs a second initramfs with its own `modules.list`
(`enable_overlay=0 enable_cursor=0`) and its own `commands.list`
(only the compose test), a second QEMU run with its own `console.log`, and
a result check for each boot; or a reload in vm-init. All of this is script
or tool code, not just a test. The run time doubles for the boot part; the
default timeout is 900 s and the CI notes TCG runs (read from
`docs/ci-vkms.md`). The flat reference is then drawn on the same one plane,
so no overlay is needed in that boot at all. Advantage: the device is
exactly what the test says, with nothing hidden by a lease. (All inferred
from the script text; none of it measured.)

**Option B, restrict the planes the engine is given, keep the overlay
(cheaper, recommended).** A DRM lease of the connector, the CRTC and only
the primary plane gives the engine a backend with one plane.
`tests/vkms.rs:leased_output_exposes_only_leased_planes_and_reports_revocation`
already does this with `Card::create_lease` and
`DrmBackend::from_fd(lease_fd, ..)`, and asserts that
`caps.planes` equals the leased planes (read from repository; it is in the
list the CI VM runs, but this page did not run it). The same test already
checks that a lease with a missing overlay refuses a third layer with
`NoPlane`. For the new test the lease objects would be
`[connector, crtc, primary]` and `caps.planes.len() == 1` can be asserted
first. It needs no change to `vkms-vm-test.sh` beyond adding the new test
binary to the build and to `commands.list`, as the other tests are.

Two limits of option B (inferred):

- The device still has overlay and cursor planes. They are not leased, and
  the lessor does not commit to them; a plane without a framebuffer is not
  `visible`, so it is not in `active_planes` and does not enter the CRC (see
  question 2). The lessor must therefore not set a framebuffer on them.
- The planner must see one plane. Without the lease it would put the frame
  on planes (§4.3 step 1, `docs/precomposition-design.md`) and make no
  composition; the cursor plane would also be offered unless the planner
  skips it (`composition-drm` reports `PlaneKind::Cursor`,
  `src/lib.rs` ~515, read from repository; the lease removes the question).

Which is cheaper: option B. It is a test-only change in the same boot, it is
already exercised by an existing test, and it keeps the overlay available for
the multi-plane reference in the same run (which option A does not).

## 2. What the vkms CRC depends on

**Where it is computed** (v6.8 `vkms_composer.c`):

- `vkms_composer_worker` computes `crc32` over the output of
  `compose_active_planes` and then calls `drm_crtc_add_crc_entry` once per
  frame number from `frame_start` to `frame_end`, with the same value (read
  from source). The CRC source is `"auto"` only (`pipe_crc_sources`).
- `blend()` runs for each row `y < mode.vdisplay`: fills the row with
  `{.a = 0xffff, r = g = b = 0}`, composes each active plane over it
  (`vkms_compose_row` then `pre_mul_alpha_blend`), applies the gamma LUT if
  one is set, and chains `crc32_le(*crc32, output_buffer->pixels, row_size)`
  with `row_size = hdisplay * sizeof(struct pixel_argb_u16)` (read from
  source). `struct pixel_argb_u16` is four `u16`, `a, r, g, b` (`vkms_drv.h`),
  8 bytes per pixel, so alpha is hashed but is always `0xffff` (see below).
- The crc is seeded with 0 and has no frame or timing input (read from
  source). `crc32_le` runs over host-endian `u16` values (inferred; the same
  host byte order applies to both frames, so equality is unaffected).

**What it therefore depends on** (read from source unless marked):

| Input | Effect on the CRC |
| --- | --- |
| Final pixels of the `hdisplay x vdisplay` area | Yes, 16 bits per channel after the vkms blend |
| Framebuffer format (XRGB8888 vs ARGB8888) | Only through the values read. `XRGB8888_to_argb_u16` sets `a = 0xffff` and ignores the X byte; `ARGB8888_to_argb_u16` reads `a = byte*257` (`vkms_formats.c`, v6.8, v6.12, v6.17) |
| Alpha byte of a destination ARGB8888 plane | **No, on the lowest plane.** The row starts as black with `a = 0xffff`, and `pre_mul_blend_channel(src, 0, alpha)` is `round(src*0xffff/0xffff) = src` for any `alpha`. So an ARGB8888 destination buffer and an XRGB8888 one with the same RGB bytes give the same CRC. The output alpha is forced to `0xffff` after each plane (`out[x].a = 0xffff`) |
| RGB values under alpha 0 in the destination | They show. The colour is `src` as stored, not `src` scaled by alpha, so a destination whose RGB is non-zero where its alpha is 0 is displayed with that colour; a blender must write real colour into destination pixels, not rely on alpha |
| Plane order | Only with two or more planes. `vkms_crtc.c:vkms_crtc_atomic_check` fills `active_planes` with `drm_for_each_plane_mask`, i.e. in plane creation order (primary, overlays, cursor), with no zpos property in vkms at v6.8 or v6.17 (`grep` of `vkms_plane.c` finds no `zpos`, `alpha` or `pixel blend mode`). With one plane, order is irrelevant |
| Buffer pitch, offsets, size larger than the mode | No: rows are read from `src` into a stage row of `hdisplay` pixels. The visible area only counts. A framebuffer smaller or offset from the mode changes the pixels shown, hence the CRC |
| Plane `alpha` or blend-mode properties | Not present in vkms at v6.8 or v6.17 (read from source), so the pre-composition test cannot ask vkms for plane alpha; plane alpha of a composed layer exists only in the CPU blend |
| Rotation | The primary and overlay planes expose rotation (`vkms_plane_init`); `blend()` applies it. A composition needs untransformed layers (`precomposition-design.md` §4.2), so the test leaves it at 0 |
| Gamma LUT | Applied before the CRC when a LUT is set on the CRTC (`apply_lut`). The tests set none (inferred from the existing test code); both frames must have it unset |
| Timing | The CRC of a frame is that of the buffer shown at the vblank the worker composed; the worker can lag (v6.8 `vkms_composer_worker` comment), so `Vkms::crc()` in `vkms.rs` skips three entries and waits for four equal ones (read from repository) |

So for a one-plane CRTC: composed and flat frames compare equal exactly
when the visible RGB bytes of the buffer shown are equal (inferred from the
table). The alpha byte or X byte of a destination XRGB/ARGB buffer cannot make
two otherwise equal frames differ, and cannot make two different ones equal.

**Differences in newer kernels** (read from source). v6.12 keeps the same
blend and formats. v6.17 restructures `blend_line` (clamps the destination
to the CRTC and reads a clipped line via `pixel_read_line`) but keeps
`pre_mul_blend_channel`, the `a = 0xffff` background and the CRC per row of
`struct pixel_argb_u16`; `vkms_plane.c` at v6.17 still has no alpha, zpos or
blend-mode property. The conclusions of this section hold for v6.8, v6.12
and v6.17. Behaviour at v6.19 and later (configfs, which may add plane
properties) was not read.

## 3. Which pixel values make the integer blend and the vkms composer agree

**The vkms blend** (v6.8 `pre_mul_alpha_blend`, `pre_mul_blend_channel`):
all in 16 bits, premultiplied only:

    out = DIV_ROUND_CLOSEST(src16 * 0xffff + dst16 * (0xffff - a16), 0xffff)

with `x16 = x8 * 257` for every channel, alpha included (`vkms_formats.c`).
Because `0xffff = 255 * 257`, the 257 factors cancel (algebra, inferred but
exact): with `X = 255*s + d*(255 - A)` for 8-bit `s`, `d`, `A`,

    out16 = round(257 * X / 255)         (round half up)

`DRM` ARGB sources are taken as already premultiplied (`pre_mul_alpha_blend`
doc comment; the vkms blend has no `Coverage` (straight-alpha) path).

**What a CPU blend into an 8-bit XRGB8888 buffer can reproduce.** The
buffer holds `k = round(X/255)` at best, which vkms later reads as `257*k`.

- `out16` is exactly a multiple of 257, and equal to `257*k`, when `X` is a
  multiple of 255, i.e. when `d*(255-A) % 255 == 0`. This always holds for:
  - `A = 255` (opaque source): result `s` exactly;
  - `A = 0` with `s = 0` (fully transparent, premultiplied): result `d`
    exactly (`A = 0` with `s != 0` is not a valid premultiplied pixel, and the
    16-bit sum can leave 16 bits: `src*0xffff + dst*(0xffff-alpha)` is
    stored in a `u16` at the end, so `s > A` can wrap; the test must not use
    it);
  - `d = 0` (black destination), where the result is `s`;
  - `d = 255` (white destination): `X = 255*(s + 255 - A)`, a multiple of
    255, so exact too.
- Elsewhere vkms keeps the fraction. A numeric check of all premultiplied
  triples (`s <= A`, 8.4 million; run as a plain host Python loop of the
  formulas above, no DRM involved) found:
  - `out16` equals `257*round(X/255)` for 256,486 of them (about 3 %);
  - the largest `|out16 - 257*round(X/255)|` is 128 of 65535, half an 8-bit
    step;
  - `round(out16 / 257)` equals `round(X/255)` for every triple, so a CPU
    blend that rounds to nearest (`(255*s + d*(255-A) + 127) / 255`) gives
    the same 8-bit value vkms would give when it converts back to 8 bits.
  No `A = 0` or `A = 255` triple differs (those two sets are all exact, as
  above).
- Because the CPU blend stores 8 bits and vkms reads them back as `257*k`,
  a composed frame differs from vkms's own 16-bit blend of the same layers
  on partial-alpha pixels, by up to 128 in the CRC input. The CRCs would
  differ (a CRC has no tolerance).

**Consequences for the test (inferred):**

1. Pixel values that make a composed frame equal a flat frame **and** equal
   what vkms itself would blend with the overlay (a two-plane comparison in
   the same boot): opaque source pixels (`A = 255`, any colour) or fully
   transparent ones (`A = 0`, colour 0) over any destination. This is what
   the existing `two_planes_compose_like_the_flattened_reference` already
   uses (alpha 0xFF solid squares). With these, the flat reference can be a
   plain fill of the expected colours, as in `vkms.rs`, and also equals the
   vkms two-plane CRC, so the test can state "composed on one plane = flat =
   two planes in hardware".
2. Partial alpha (`0 < A < 255`) with non-black, non-opaque-matching
   destinations: the **flat reference must be rendered with the same blend
   code** (the `composition-blend` function applied to host memory, or the
   Blender called on a second copy), then shown on the one plane. This
   proves the display path (mapping, cache maintenance, the commit, the
   plane scanning the blended buffer), not that the integer rounding equals
   vkms's 16-bit rounding. It must not be described as agreement with vkms.
   A second assert can be a bounded comparison in the test's own memory
   (8-bit result within 1 of `round(out16/257)`), which holds exactly as
   measured above, but that is a host check of the arithmetic, not a vkms
   result.
3. A flat reference built from the float formula, not the integer code,
   would differ from the composed frame by one on some pixels, and the CRC
   would differ. The plan's reference over random pixels belongs to
   `composition-blend`'s unit tests, not to the CRC test.
4. The blend mode: `Premultiplied` matches vkms's formula. `Coverage`
   (straight alpha, `c*A/255` first) has no vkms counterpart; its test
   pixels must be premultiplied by the same code before the flat frame is
   drawn, or must be opaque.
5. Plane alpha of a layer (`Layer.alpha`) has no vkms counterpart (no
   property, see section 2). Use opaque plane alpha in the CRC test; plane
   alpha belongs to the host tests.
6. Destination alpha: use XRGB8888 for the destination, or ARGB8888 with any
   alpha: the CRC ignores it (section 2). The blender's ARGB8888 destination
   alpha result is a unit-test matter, not a CRC one.

## What this page does not settle

- Whether option B's lease can be created while the other
  tests hold the device: the tests already share a `DEVICE` mutex and
  create leases, so it should (inferred, not run).
- Whether the CI kernel carries Ubuntu patches to vkms; the page reads
  upstream v6.8.
- Any timing or hardware claim.
