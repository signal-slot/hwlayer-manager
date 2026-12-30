# SL1680: a YUV layer on overlay plane 32, read from source

Written 2026-12-30. Source reading only: **no board was touched**, and anything
about board behaviour that is not tagged as an observation is
**not measured**. SL1680 is not listed in SoW §5.4. Non-milestone: this page
says nothing about M1, M2 or M3.

The plane alpha statements were corrected on 2026-12-30, after the sessions, from
the observed [plane alpha page](observed/sl1680-luna-plane-alpha-2026-12-30.md)
and [plane alpha bits page](observed/sl1680-luna-plane-alpha-bits-2026-12-30.md).

It prepares a session that puts a 640x360 NV12 or YUYV layer, unscaled, plane
alpha `0x8000`, on plane 32 over an RGB buffer on plane 40. Background is not
repeated: [display source](sl1680-display-source.md),
[plane and scaler limits](sl1680-display-source-limits.md),
[the refused RGB scene](observed/sl1680-luna-metrics-2026-12-29.md).

## Read this first

1. **`0x8000` does not blend.** The backend turns it into property value 4095,
   and the NV12 layer was opaque at that value (observed 2026-12-30,
   [plane alpha page](observed/sl1680-luna-plane-alpha-2026-12-30.md)). Its
   opacity follows the low 12 bits of the property: 4096 is invisible, and 1023
   looks the same as 5119 (observed 2026-12-30,
   [bits page](observed/sl1680-luna-plane-alpha-bits-2026-12-30.md)); that it is
   close to `low / 4095` is inferred from those colours. The flag bit `0x1000`
   did not change the shown layer, only what stayed on screen after the program
   exited (observed 2026-12-30, §5).
2. **A commit that succeeds proves little.** The driver drops the results of
   the calls into the display firmware, and `alpha` and `zpos` are written to
   the hardware path even by `TEST_ONLY` commits (§5, §6).
3. **`zpos` stays changed after the run** (§6).

## Sources and how far they match the board

| Tag | Tree | Commit |
|---|---|---|
| `D:` | https://github.com/synaptics-astra/linux_6_12-drivers-synaptics branch `scarthgap_6.12_v2.1.0`, paths under `soc/berlin/modules/` | `a7bbf8dfa787cffb797bdeddf90307433a0a57b5` |
| `K:` | https://github.com/synaptics-astra/linux_6_12-main same branch name | `66c9adc59f3018aade396ee1e56f53270ae545fd` |

`D:path:N` means
`https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/a7bbf8dfa787cffb797bdeddf90307433a0a57b5/soc/berlin/modules/path#LN`;
`K:path:N` is the same pattern in the kernel tree, without the
`soc/berlin/modules/` prefix. Line numbers are from clones. Everything with a
`D:` or `K:` location is read from source; other statements are marked.

The existing pages pin drivers `09447a3` (branch `v2.7.0`). That kernel branch
is **6.12.113**; the board runs **6.12.11** (observed 2026-12-29). This page
uses `v2.1.0` instead:

- its kernel is 6.12.11 (`K:Makefile:2`);
- its plane format lists equal the board's (observed 2026-12-29): plane 40 has
  XR24 AR24 XB24 AB24 only, plane 37 those plus NV12 NV21, plane 32 six YUV
  formats (`D:drm/vsxxx/syna_drm_plane_priv.h:23`, `:32`, `:41`). `v2.7.0`
  adds RGB565 and RGB888 variants that the board does not list.

**Confidence (inferred): a close relative, not proven to be the running code.**
Branches `v2.0.0` to `v2.1.0` are all 6.12.11. The board runs Common Torizon,
and the sources and configuration of its build were not identified. Checked in
`v2.0.0` too: the alpha range, bottom zorder of GFX1, initial global-alpha
flags, ISR task, frame-size and reference-window handling, immediate alpha
apply, and the null frame on buffer release. Line numbers hold for `v2.1.0`
only.

Plane names: 32 is `PLANE_MAIN`, 37 `PLANE_PIP`, 40 `PLANE_GFX1`.

### The boot mode decides which path runs

`dolphin.dtsi` sets `enable_ampless_boot = <1>`
(`K:arch/arm64/boot/dts/synaptics/dolphin.dtsi:1254`), which forces the
driver's "recovery" mode (`D:vpp/source/vpp.c:138-144`). In that mode frames
are queued and applied from an interrupt task (`D:vpp/source/vpp_api.c:435`,
`:506`). This page assumes it (inferred: the board's own device tree was not
read). The kernel log says which: `vpp : probe successful, mode: RECOVERY` or
`NORMAL` (`D:vpp/source/vpp.c:172`). In `NORMAL` mode the kernel creates no
interrupt task, so the window updates of §8 are never applied by the kernel,
and latching (§7) is not known from source.

## 1. Framebuffer creation (NV12, YUYV)

| Check | Result | Location |
|---|---|---|
| Format on the driver's list; not interlaced; modifier linear | refused otherwise, with a rate-limited `DRM_ERROR` | `D:drm/drm_syna_modeset.c:56-95` |
| Format on some plane | required | `K:drivers/gpu/drm/drm_gem_framebuffer_helper.c:169` |
| Size | 50x50 to 3840x2160 | `D:drm/syna_vpp.h:30-34`, `D:drm/drm_syna_modeset.c:142`, `K:drivers/gpu/drm/drm_framebuffer.c:282-287` |
| Pitch | at least width x bytes per sample of each plane; **no alignment** | `K:drivers/gpu/drm/drm_framebuffer.c:203` |
| Offsets and object size | each plane needs `offset + (h-1) * pitch + min_pitch` inside its object | `K:drivers/gpu/drm/drm_gem_framebuffer_helper.c:188-192` |
| NV12 planes in one GEM object | **not required**; one or two both pass | same; `D:drm/syna_vpp.c:638` |
| Even width or height | no check found | `K:drivers/gpu/drm/drm_framebuffer.c:154-203` |

For 640x360 in one dumb buffer both pass (inferred arithmetic): NV12 needs
345600 of 348160 bytes (UV offset 230400), YUYV 460800 of 462848.

**The pitch is not passed to the hardware description.** The driver sets the
stride from the width: `width` for both NV12 planes, `width * 2` for 4:2:2
(`D:drm/syna_vpp.c:187-196`). A padded pitch passes every check above and
would be scanned out sheared (inferred). `offsets[]` are added to the plane
addresses (`D:drm/syna_vpp.c:782-798`), with no alignment check.

`src_x` and `src_y` enter the address calculation still in 16.16 form
(`D:drm/syna_vpp.c:782`, `:797`), so a non-zero source crop would give a wrong
address (inferred). Keep them 0.

## 2. Atomic check

| Check | Location |
|---|---|
| Plane reaches the CRTC, plane lists the format and modifier, source rectangle inside the framebuffer | `K:drivers/gpu/drm/drm_atomic.c:599-690` |
| Scale 0 to `INT_MAX`, positioning allowed | `D:drm/drm_syna_plane.c:60-75`, `K:drivers/gpu/drm/drm_atomic_helper.c:860` |
| `alpha` 0..8191, `zpos` 0..2 (property ranges) | `D:drm/vsxxx/syna_drm_priv.c:184`, `:201` |

The driver adds **no** YUV, even-position, even-size, pitch, alignment, alpha
or zpos check. `TEST_ONLY` never asks the firmware whether it can show the
state, so a refusal in the session comes from the core, the property ranges or
our planner (inferred).

## 3. Dumb buffers

`syna_gem_dumb_create`: `pitch = width * (ALIGN(bpp, 8) >> 3)`,
`size = PAGE_ALIGN(pitch * height)` (`D:drm/drm_syna_gem.c:307-318`).
No pitch alignment: at 8, 16 and 32 bpp the pitch is `width`, `2 * width` and
`4 * width`. So 640 wide NV12 (8 bpp, height 540) gets pitch 640 and YUYV
(16 bpp) 1280, which is what the hardware description assumes (§1).

## 4. YUV to RGB conversion

- No `COLOR_ENCODING` or `COLOR_RANGE` property:
  `drm_plane_create_color_properties` occurs nowhere in `D:drm/`.
- The frame descriptor gets `m_colorprimaries = 0` and the driver sets no
  matrix or range field (`D:drm/syna_vpp.c:178-252`).
- **Matrix and range: not known from source.** The conversion is done behind
  the VPP trusted application (§9).
- Weak hint only (inferred): window background black is given as `0x801080`
  (`D:vpp/source/vsxxx/vpp_api_priv.c:408`), which reads as limited-range
  YCbCr black.
- Chroma order passed down: NV12 `ORDER_UYVY`, YUYV `ORDER_YUYV`
  (`D:drm/syna_vpp.c:701`, `:728`).
- The HDMI output colour format comes from `disp1-colorformat`, default RGB888
  (`D:drm/syna_vpp_config.c:200-201`).

`m2scene` fills the top layer with limited-range BT.601 (138, 184, 39), meant
as RGB (0, 192, 255). What a capture should show, opaque, before capture
error (inferred, computed):

| Conversion in the hardware | RGB |
|---|---|
| BT.601 limited | (0, 192, 255) |
| BT.709 limited | (0, 178, 255) |
| BT.601 full | (13, 182, 237) |
| BT.601 limited, Cb and Cr swapped | (231, 131, 0) |

A true half blend of BT.601 limited over the (32, 32, 32) base is near
(16, 112, 144).

## 5. Plane alpha and blending

- The property handler makes no format distinction: it sends
  `globalAlphaFlag = value & 0xF000 ? 1 : 0` and `alpha = value & 0xFFF` for
  every plane (`D:drm/drm_syna_plane.c:173-186`). Whether the firmware applies
  plane alpha to YUV content on `PLANE_MAIN`, and what it does with the flag,
  is **not known from source** (§9). An NV12 layer did blend on the board
  (observed 2026-12-30, table below). YUYV was not run (not measured).
  NV12 and YUYV carry no per-pixel alpha.
- Plane 32 starts with flag 0 and alpha `0xFFF`, so reads 4095; GFX1 starts
  with flag 1, so reads 8191 (`D:vpp/source/vsxxx/vpp_api_priv.c:409-410`;
  both observed 2026-12-29).
- The backend scales `alpha * 8191 / 0xFFFF`
  ([`lib.rs`](../crates/composition-drm/src/lib.rs), the `props.alpha` branch of
  `request`). `0x8000` gives **4095 = `0x0FFF`: flag 0, alpha `0xFFF`**. That
  is plane 32's initial value, and the handler ignores an unchanged value
  (`D:drm/drm_syna_plane.c:173`). The layer was opaque at this value (observed
  2026-12-30, table below).
- `--plane-alpha 0xC000` gives 6143 = `0x17FF`: flag 1, alpha `0x7FF`.
  `--plane-alpha 0x4000` gives 2047 = `0x07FF`: flag 0, alpha `0x7FF`. Both are
  diagnostic variants, not the scene. `0xffff` gives 8191: flag 1, alpha
  `0xFFF`; the NV12 layer was opaque there (observed 2026-12-30, table below).
- `alpha` is applied at once, when the ioctl parses the property, not at
  vsync, and only if the stored display window is larger than 24x24
  (`D:vpp/source/vpp_api.c:264`, `:92`). Otherwise it is stored for the next
  window update.
- The core calls the driver's set handler while parsing, before the
  `TEST_ONLY` test (`K:drivers/gpu/drm/drm_atomic_uapi.c:552`, `:1493`,
  `:1514`). The values live in driver globals, not in the atomic state, so a
  test-only or failed commit changes them (inferred from both).

### What the board showed

The NV12 top layer on plane 32. Property values, pictures and what stayed on
screen: observed 2026-12-30,
[plane alpha page](observed/sl1680-luna-plane-alpha-2026-12-30.md#runs) (2047,
4095, 6143) and
[plane alpha bits page](observed/sl1680-luna-plane-alpha-bits-2026-12-30.md#colours)
(1023, 4095, 4096, 5119, 7167, 8191). The flag and low-bit columns are the split
read from source. Colours are inside the layer over the grey base; the opacity in
words is inferred from them. The last column is the colour left at the layer's
place after `m2scene` exited
([bits page](observed/sl1680-luna-plane-alpha-bits-2026-12-30.md#after-the-client-exits)).

| Property value | `--plane-alpha` | Flag | Low 12 bits | Top layer while shown (observed 2026-12-30) | After exit (observed 2026-12-30) |
|---|---|---|---|---|---|
| 1023 | `0x1ff9` | 0 | `0x3FF` | about one quarter, (27, 73, 86) | nothing visible |
| 2047 | `0x4000` | 0 | `0x7FF` | about one half, (22, 121, 140) | nothing visible |
| 4095 | none (`0x8000`) | 0 | `0xFFF` | opaque, (13, 210, 252) and (14, 210, 252) | nothing visible |
| 4096 | `0x8004` | 1 | `0x000` | invisible, (31, 31, 31) as the base | nothing visible |
| 5119 | `0x9ffd` | 1 | `0x3FF` | about one quarter, (27, 73, 86) | (30, 1, 32) |
| 6143 | `0xC000` | 1 | `0x7FF` | about one half, (22, 121, 140) | (60, 2, 63) |
| 7167 | `0xdfff` | 1 | `0xBFF` | about three quarters, (20, 165, 196) | (91, 2, 96) |
| 8191 | `0xffff` | 1 | `0xFFF` | opaque, (14, 210, 252) | (122, 0, 124) |

- **The opacity follows the low 12 bits, close to `low / 4095`** (inferred
  2026-12-30 from the colours). 4096 was invisible on the grey base and on eight
  colour-bar regions, and 1023 and 5119 gave the same colours, as did 4095 and
  8191, to within the capture (observed 2026-12-30). The KVM is no colour
  instrument, and values between those above were not run, so the exact curve and
  the number of bits used are not measured.
- **The flag bit did not change the shown layer** (observed 2026-12-30). The
  reading of flag 0 as "no global alpha, so opaque", inferred here from the
  flag's name before the sessions, is wrong for the shown layer: 1023 and 2047
  have flag 0 and blend.
- **The flag bit changes what stays on screen after the program exits.** With the
  flag set and low bits above 0 a purple rectangle stayed at the layer's place;
  with the flag clear nothing was visible (observed 2026-12-30). Its red grows
  with the low bits (inferred 2026-12-30).
- The kernel code read here only passes the flag and the value on. How the flag
  and the low bits produce these pictures **cannot be settled from what is in the
  repository**: the firmware that receives them is not in these trees (§9), and
  the trees are not proven to be the running code.
- So values just above `0x8000` make the layer invisible: `0x8004` gives
  property 4096 = `0x1000`, low 12 bits 0 (observed 2026-12-30).

### What this means for the DRM backend

[`lib.rs`](../crates/composition-drm/src/lib.rs) (the `props.alpha` branch of
`request`) scales `alpha` linearly over the whole property range, so the default
`0x8000` gives 4095, which this display shows as opaque, `0x8004` gives 4096,
which it shows as invisible, and full opacity gives 8191, which leaves the
brightest mark after exit (inferred 2026-12-30 from the code and the values
above). A later fix would have to map the layer's `alpha` onto the low 12 bits
(0..4095) for this driver only, keeping the linear scaling where it is right;
decide how to recognise the driver, since the property range alone does not say
how it is encoded; choose the flag bit, where leaving it clear avoided the mark
at 1023, 2047 and 4095; and check plane 40 below full alpha and YUYV, both not
measured. **No fix is made here.**

## 6. zpos and layer order

- On a change the driver sends all three values `{main, pip, gfx1}` to the
  firmware (`D:vpp/source/vpp_api.c:243`,
  `D:vpp/source/vsxxx/vpp_api_priv.c:489-496`). The CRTC is not consulted.
- Larger is nearer the viewer. Defaults are MAIN 2, PIP 1, GFX1 0, and the
  alternative `VPP_ENABLE_GFX_ON_TOP` build gives GFX1 the largest
  (`D:vpp/source/vsxxx/vpp_api_priv.c:43-49`; the direction is inferred).
- The core's `normalize_zpos` (`D:drm/drm_syna_modeset.c:169`) does not matter:
  `D:drm/` never reads the normalised value.
- Our planner gives the top layer zpos 1 (NV12 at 1 over 40 at 0, observed
  2026-12-01). That writes plane 32 from 2 to 1, the value idle plane 37 also
  holds. What the firmware does with equal values is not known from source.
- **Nothing restores it.** It stays in the driver global after the client
  exits (inferred; consistent with
  [platform-capabilities](platform-capabilities.md#synaptics-sl1680-luna),
  where planes 32 and 40 stayed changed after a harness run).

## 7. Latching with the primary

- There is no single hardware "go" for the two planes in the kernel. Each
  `atomic_update` queues its own frame (`D:drm/syna_vpp.c:866`,
  `D:vpp/source/vpp_api.c:435`), NV12, YUYV and RGB into the same queue.
- The interrupt task applies pending window changes, then drains the whole
  queue (`D:vpp/source/vpp_isr.c:117-121`, `:146`).
- So both normally appear at the same interrupt. An interrupt between the two
  queue writes would show them one frame apart (inferred). Whether the
  firmware latches the drained frames at one vsync is not known from source.
- The flip event is sent by the vblank thread after the flush
  (`D:drm/drm_syna_crtc.c:236`, `:376-393`); by default the thread waits for
  the VPP vsync (`D:drm/syna_vpp.c:123-135`). The
  [desk page](sl1680-display-source.md) calls it a software thread; it is one,
  paced by that wait. The event does not report that either frame latched.

## 8. Windows, scaling at 1:1, and disable

- The driver sends the source window when `SRC_*` changed and the destination
  window when `CRTC_*` changed (`D:drm/drm_syna_plane.c:96-127`). The "old"
  state it compares with is correct at commit time, because the core swaps the
  state pointer (`K:include/drm/drm_atomic.h:648`,
  `K:drivers/gpu/drm/drm_atomic_helper.c:3109`).
- At 1:1 it passes 640x360 as both. It computes no ratio and has no "bypass".
  **Whether the scaler is in the path is not known from source.**
- The destination at 1920x1080 is (750, 405), with an odd y (inferred from
  [`m2scene.rs`](../crates/composition-drm/examples/m2scene.rs)). Neither the
  core nor the driver rounds it. The firmware's behaviour is not known.
- The MAIN window is opened at init only if the display was not handed over by
  the boot loader (`D:drm/vsxxx/syna_drm_priv.c:104-111`,
  `D:vpp/source/vsxxx/vpp_api_priv.c:414-418`). Before a first window update
  its stored size is the full screen.
- **Disabling the plane does nothing in the kernel**: there is no
  `atomic_disable`, so the core calls `atomic_update`, which returns at once
  with no framebuffer (`K:drivers/gpu/drm/drm_atomic_helper.c:2789-2800`,
  `D:drm/drm_syna_plane.c:89`). When the buffer last pushed to a plane is
  freed, the driver pushes a built-in frame to that plane, unconditionally
  (`D:drm/drm_syna_gem.c:99`, `:120`, `D:drm/syna_vpp.c:527-545`). For plane 32
  it is a null frame (`D:drm/vsxxx/syna_drm_priv.c:318-329`).

## 9. Where the source ends

Frame display, windows, alpha, zorder and mute go through
`wrap_MV_VPPOBJ_*` to a TEE client that invokes commands in the VPP trusted
application (`D:avio/vpp/ca/source/hal_vpp_wrap.c:223`, `:258`, `:279`). Its
code is not in these trees. Conversion matrix, range, blending, position
rounding, scaler use and refusal of a frame are decided there: **not known
from source**.

## Symptom table for the session

"Cause" is inferred from the sections above, not observed, except where a row
says "observed".

| Symptom | Likely cause | What to record |
|---|---|---|
| Top layer opaque although alpha is `0x8000` | Observed 2026-12-30 ([bits page](observed/sl1680-luna-plane-alpha-bits-2026-12-30.md), §5): opaque at property 4095, whose low 12 bits are at their maximum; the opacity follows those bits (inferred) | `props` alpha of planes 32 and 40 before and after; capture pixel values; if wanted, a labelled `0xC000` run |
| Alpha still opaque at `0xC000` (not so on 2026-12-30, §5), or wholly invisible | firmware treatment of alpha on YUV (§9); invisible at `0x8004` (property 4096, observed 2026-12-30, §5): low 12 bits 0 (inferred) | same, plus kernel log |
| Planner refuses (`plan.no_plane`) | our capability model, not the driver | the VERDICT line, `reasons`, `props` |
| Framebuffer creation fails, `format ... not supported` | format or modifier not on the list (§1) | the kernel log line, fourcc, size, pitches, offsets |
| `EINVAL` / `ERANGE` from a commit | core plane check or property range (§2) | errno, rectangles, `drm.debug` output only if already allowed |
| Commit succeeds, no top layer | firmware result is dropped (§9); window not opened after boot-loader handover (§8); wrong zpos | boot mode line, `vpp` / TA messages, zpos of 32, 37, 40, capture |
| Top layer hidden behind the base | zorder not applied, or duplicate zpos with plane 37 (§6) | zpos of all three planes during and after |
| Top layer full screen, or wrong position or size | window update not applied (`NORMAL` mode) or firmware rounding (§8) | boot mode line, the RUN and layer lines, measured rectangle in the capture, above all its y |
| Colour slightly off | matrix or range (§4) | mean RGB inside the layer, against the §4 table; the KVM's own error on the base colour |
| Orange instead of light blue | chroma order (§4) | NV12 or YUYV, mean RGB |
| Sheared or striped | stride taken from width (§1) | width, pitch returned by dumb create |
| One frame with the layers out of step, or a soft edge when scaled unexpectedly | two queue writes (§7); scaler in path (§8) | capture; the fixed picture cannot show a tear |
| Events on time, picture not changing | flip event is not a latch report (§7) | capture alongside timing; late-frame figures are event timing only |
| Layer remains after `m2scene` disables or exits | disable is a no-op; only buffer release clears (§8). A purple mark also stayed after exit with the flag bit set, and none with it clear (observed 2026-12-30, §5); why, though §8 reads a null frame on release, is not known | capture after exit, and the alpha value left on plane 32 |
| Plane 32 `zpos` 1 after the run | driver global, never restored (§6) | `props` before and after; put it back or reboot, and say which |
| Odd colour or alpha that depends on an earlier run | alpha, zpos and reference window are driver globals (§5, §6) | `props` before the first run; whether the board was rebooted |

Also record once: `uname -r`, the `vpp` boot-mode lines, and the driver
modules' file names and `vermagic`, to narrow the source-match question.
