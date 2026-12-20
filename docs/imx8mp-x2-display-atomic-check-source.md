# i.MX8M Plus (Armadillo-X2) imx-lcdifv3: every reason plane or CRTC atomic check refuses (read from source, 2026-12-20)

Read 2026-12-20 on a host. No board was used and no device was touched. This page is a
source-read note for the WP5 compositor trial on the Armadillo-X2
([`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md), [`wp5-trial-advise.md`](wp5-trial-advise.md),
[`wp5-trial-scenes-imx8mp-x2.md`](wp5-trial-scenes-imx8mp-x2.md)). In that trial a plane that
`composition_core::advise` assigns and the kernel refuses with `TEST_ONLY` is a finding for the
engine's capability data. This page lists every path through which the board's display driver
refuses a plane or CRTC in the atomic check, and for each says how it shows up as an errno and
whether the recorded data and the capability file
[`imx8mp-x2.xcheck`](../crates/composition-fake/tests/data/trial-scenes/imx8mp-x2.xcheck)
already express it. It is the X2 counterpart of
[`rk3588-vop2-atomic-check-source.md`](rk3588-vop2-atomic-check-source.md) and the 6.12 chapter of
[`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md) (§10, §12), which it does not replace.
Portability evidence only; no M1, M2 or M3 claim.

Tags: **observed** (a dated board fact quoted from the recorded data in
[`crates/composition-drm/tests/data/imx8mp-x2/`](../crates/composition-drm/tests/data/imx8mp-x2/README.md);
this page adds none), **read from source** (a statement about a file at the pinned tag, lines counted on that copy),
**inferred** (reasoning across more than one row).

## 1. Kernel, source pin and which driver

- Kernel: `6.12.105-0-at`, card driver `imx-drm`, observed 2026-11-28
  (`probe-raw-2026-11-28.txt`, README of the data directory).
- Source: `atmark-techno/linux-6.12-at`, tag `6.12.105-r0`
  (https://github.com/atmark-techno/linux-6.12-at/tree/6.12.105-r0, peeled commit
  `c81457c34d65b452e985ff129784ba7b6ccc7d66`), fetched shallow into the dependency cache on the
  host. Files below are under `drivers/gpu/drm/imx/lcdifv3/` unless a path says otherwise:
  `PL` = `lcdifv3-plane.c`, `CR` = `lcdifv3-crtc.c`, `KM` = `lcdifv3-kms.c`;
  `AH` = `drivers/gpu/drm/drm_atomic_helper.c`, `RC` = `drivers/gpu/drm/drm_rect.c`,
  `PR` = `drivers/gpu/drm/drm_property.c`, `UA` = `drivers/gpu/drm/drm_atomic_uapi.c`.
  The tag name matches the kernel's `-at` suffix and release number; whether the board's build
  carries local patches was not checked (inferred).
- Driver of CRTC 37: `imx-lcdifv3`, module `imx-lcdifv3-crtc` (`CR:371-377`, platform driver name
  `imx-lcdifv3-crtc`), which owns the whole plane and CRTC code; the DRM core `imx-drm` binds it
  (`drivers/gpu/drm/imx/imx-drm-core.c:149`). CRTC 37 is the HDMI LCDIF (`lcdif3`, HDMI block)
  per [`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md) §12 (read from source); the sweep header
  of 2026-11-28 labels it "CRTC 37 = LCDIF3" (observed 2026-11-28). The tag's device tree gives
  `lcdif1` and `lcdif3` the compatible `fsl,imx8mp-lcdif1`, `lcdif2` `fsl,imx8mp-lcdif2`
  (`arch/arm64/boot/dts/freescale/imx8mp.dtsi:1653`, `:1679`, `:1827`, read from source); the vendor
  core driver `drivers/gpu/imx/lcdifv3/lcdifv3-common.c` registers one `imx-lcdifv3-crtc` client per
  LCDIF (`:58-62`, read from source).
- Driver of CRTC 34: the same `imx-lcdifv3-crtc` code, instance `lcdif2` (the LVDS path; the sweep
  header says "CRTC 34 = LCDIF2", observed 2026-11-28; the LVDS connector is disconnected with 0
  modes and the CRTC inactive, observed 2026-11-28). Evidence that it is the same plane code:
  plane 32 lists the same seven formats, zpos fixed 0 and the same properties as plane 35 (observed
  2026-11-28), and `lcdifv3_crtc_init` creates one primary plane per CRTC (`CR:270`, read from
  source). That no other driver serves CRTC 34 is inferred: the board's `.dts` is not in the tag
  (`imx8mp-lcdif-source.md` §12), so which LCDIF nodes are enabled was not read.

## 2. Planes per CRTC, formats, modifiers

| # | Fact | Source / record | Tag | XC |
|---|---|---|---|---|
| P1 | One primary plane per CRTC; the overlay is "TODO" and no cursor plane is created. `drm_crtc_init_with_planes` takes `plane[0]` as primary and `NULL` as cursor | `CR:270-281`, `CR:275`, `PL:99-114` (non-primary returns early) | read from source | yes: plane 35 (CRTC 37) and plane 32 (CRTC 34) only |
| P2 | Board: planes 32 and 35, both Primary, `possible crtcs` 0b1 (CRTC 34) and 0b10 (CRTC 37); driver cap cursor width 64 is only a core default, no cursor plane exists | `probe-raw-2026-11-28.txt` | observed 2026-11-28 | yes |
| P3 | A second plane in a commit on CRTC 37 is not a refusal in the atomic check: plane 32 is not a plane of that CRTC, and the harness stopped before commit (`VERDICT plane_commit: FAIL plane 32 is not a plane of the CRTC`, no kernel call) | `sweep-plane-commit-testonly-crtc37-2026-11-28.txt`, last case | observed 2026-11-28 | n/a. The engine already gives plane 32 `outputs=0x0` |
| F1 | Seven formats: XRGB8888, ARGB8888, RGB565, XBGR8888, ABGR8888, ARGB1555, XRGB1555 | `PL:22-30`, `PL:179-181` | read from source | yes, same seven |
| F2 | Same seven in the KMS plane list; no `IN_FORMATS` property, `DRM_CAP_ADDFB2_MODIFIERS` = 0 | `probe-raw-2026-11-28.txt`, `sweep-crtc37-2026-11-28.txt` (`in_formats none`) | observed 2026-11-28 | yes (modifier 0x0 only) |
| F3 | No modifier is supported at all: `dev->mode_config.fb_modifiers_not_supported = true` in plane init, passed no format-modifier array to `drm_universal_plane_init` | `PL:166-167`, `PL:179-181` | read from source | yes |
| F4 | A framebuffer with a modifier flag is refused at ADDFB2, before any plane check: `addfb=EINVAL test_only=not reached` for every format with the modifier flag and modifier 0 | ``kms_sweep modifiers` block of `sweep-crtc37-2026-11-28.txt` | observed 2026-11-28 | n/a: an ADDFB2 error, not a `TEST_ONLY` refusal. Any non-zero modifier (AFBC, tiled) reaches the same refusal (inferred, F3 plus F4) |
| F5 | The plane check never reads `fb->format`: there is no format test in `lcdifv3_plane_atomic_check`. A format outside the list is refused by the DRM core (`drm_atomic_plane_check`, format must be in the plane's list) before the driver is called | `PL:32-78` (absence); core check not read | read from source (absence); core part inferred | n/a |
| F6 | No YUV: the driver sets only RGB addresses ("TODO: only support RGB") | `PL:104-108` | read from source | yes (no YUV format listed) |

## 3. Position, size, scaling, zpos, pitch

All of these sit in `lcdifv3_plane_atomic_check` (`PL:32-78`) and the core helper it calls. When the
plane has no CRTC the function returns 0 (`PL:46-49`): disabling a plane never fails here.

| # | Rule (errno) | Source | Tag | XC | Recorded result |
|---|---|---|---|---|---|
| S1 | `crtc_x` or `crtc_y` non-zero: `-EINVAL`, tested first and with no message | `PL:51-53` | read from source | **partly**: `full_output=1` implies (0,0) but no separate position rule | `dst=100,100,1920x1080` and `dst=100,100,1820x980`: `TEST_ONLY EINVAL` (observed 2026-11-28) |
| S2 | Scaling: the plane calls `drm_atomic_helper_check_plane_state(..., min=max=DRM_PLANE_NO_SCALING, can_position=false, can_update_disabled=true)`. Any source size different from the destination size (after rotation, clipping to the mode) makes the scale factor differ from 1.0, and the helper returns `-ERANGE` ("Invalid scaling of plane" debug line) | `PL:58-63`; `AH:888-935`; `RC:168-183` | read from source | yes: `scaling` left out (none) | `scale_probe` at `--dst 1920x1080`: factor 1.0 accepted, every other factor tried (1.0039 up to 1.25 and 0.5 down to 0.9) `errno=34` (ERANGE) (observed 2026-11-28) |
| S3 | The check order inside the helper is: no CRTC enabled and update disabled (not applicable, `can_update_disabled` is true); scaling `-ERANGE`; clip; invisible plane returns 0 there; then the "Plane must cover entire CRTC" test with `-EINVAL` | `AH:918-960` | read from source | n/a | explains why the two recorded errnos differ (see S4) |
| S4 | Full-output only: with `can_position=false` the clipped destination must equal the whole mode rectangle (`drm_mode_get_hv_timing`), else `-EINVAL` ("Plane must cover entire CRTC", debug line only). A destination larger than the mode is clipped to it first, so a 1:1 source larger than the mode, placed at (0,0), would pass the test (cropped); not tried on the board | `AH:937-960` | read from source; the larger-source case is inferred | yes: `full_output=1` (the rule is "covers the output exactly after clipping"; the file's wording is full-size at the origin) | `960x540` at (0,0) with scale 1.0: `EINVAL` (errno 22) in the default-dst `scale_probe` block (all three axes) and in `plane_commit` `src=960x540,dst=0,0,960x540`; `src=1820x980 dst=100,100`: `EINVAL` (observed 2026-11-28). The ERANGE vs EINVAL split of the recorded sweeps follows S2 against S4 (inferred: the 960x540 factor-1 case reaches the cover test, the others fail scaling first) |
| S5 | Invisible plane (clipped to nothing, for example fully off-screen or zero-sized after clip): `-EINVAL` in the driver, although the helper returns 0 | `PL:65-66`, `AH:944-952` | read from source | n/a (the planner does not produce off-screen planes) | not tried |
| S6 | No maximum source or destination size in the plane check beyond the mode: the DRM core limits framebuffers by `max_width`/`max_height` 4096 set at CRTC bind. A buffer above 4096 in either direction is refused at ADDFB2, not in the atomic check | `CR:324-326`; core fb limit not read | read from source (the numbers); the ADDFB2 effect is inferred | **no** (`max_source` omitted) | not tried |
| Z1 | zpos is an immutable property, value 0 for every plane (`lcdifv3_plane_init` refuses a non-zero zpos with `-EINVAL` at init, then `drm_plane_create_zpos_immutable_property(..., 0)`). A write of the property in an atomic request, even with value 0, is refused before the driver is called | `PL:169-170`, `PL:188`; `PR:924-938` (`drm_property_change_valid_get` returns false for immutable); `UA:1019` | read from source | yes: `zpos=fixed:0` | `zpos=0` and `zpos=1` on plane 35: `TEST_ONLY EINVAL` (observed 2026-11-28). The commit asks the harness to set the property, which the frame builders of the trial do not do (inferred) |
| M1 | A framebuffer pitch that differs from the old framebuffer's pitch sets `crtc_state->mode_changed`, so the commit needs `ALLOW_MODESET`: without it the core refuses with `-EINVAL`. The register cannot change while LCDIF runs | `PL:68-75` | read from source | **no**: the planner cannot express pitch changes | observed 2026-11-30 in [`imx8mp-x2-board.md`](imx8mp-x2-board.md) (pitch 7680 to 7936 refused without `ALLOW_MODESET`, accepted with it); not re-run here |
| M2 | A trial frame whose first framebuffer has a different pitch than the one on screen is refused even though the plane is acceptable. This is a harness or frame finding, not a capability finding, when it appears in the trial (inferred from M1) | `PL:72-75` | inferred | n/a | n/a |

Pitch note for the trial: the board had framebuffer 44 on plane 35 as the old
framebuffer (`START ... primary_fb=44`, observed 2026-11-28). A trial frame of 1920x1080 XR24 has
pitch 7680, equal to a 32-bit full-screen buffer; an RGB565 frame (3840) or a stride-padded buffer
would change it (inferred).

## 4. CRTC check (`lcdifv3_crtc_atomic_check`, `CR:85-122`)

| # | Rule (errno) | Source | Tag | XC | Recorded result |
|---|---|---|---|---|---|
| C1 | A CRTC that is being disabled returns 0 at once | `CR:96-97` | read from source | n/a | n/a |
| C2 | An enabled and active CRTC with an empty `plane_mask`: `-EINVAL`. A commit that leaves CRTC 37 active but takes plane 35 away (a "no planes" frame) is refused | `CR:103-104` | read from source | **no** (a rule about disabling the last plane; the planner never leaves an active output empty, inferred) | not tried |
| C3 | The requested `bus_format` must be RGB565 1x16, RGB666 1x18 or RGB888 1x24, otherwise `-EINVAL` with `dev_err` "unsupported bus format: %#x". `bus_format` comes from the bridge chain and is not set by userspace | `CR:106-119` | read from source | n/a | the running mode passed `TEST_ONLY` (observed 2026-11-28); a mode change was not swept |
| C4 | Per-CRTC plane budget: one primary, so at most one plane per CRTC; a second plane cannot be placed on CRTC 37 (P3). There is no group budget | `CR:270-281` | read from source | yes (nothing to model) | `kms_sweep combos`: `COMBO_MAX accepted_k=1` (observed 2026-11-28) |
| C5 | Mode limit: `max_width`/`max_height` 4096 for framebuffers (S6). No test of pixel clock or mode in the CRTC check | `CR:324-326`, `CR:85-122` (absence) | read from source | n/a | n/a |
| C6 | CRTC 34: the same check applies; the CRTC is inactive and its LVDS connector disconnected, so a `kms_sweep` on it never reaches a commit (`FAIL no connected connector with modes`) | `sweep-crtc34-2026-11-28.txt` | observed 2026-11-28 | n/a: plane 32 has `outputs=0x0` | no `TEST_ONLY` result exists for CRTC 34 |

## 5. Reading a TEST_ONLY refusal of the advice

Inferred from §2 to §4. For any scene of the X2 trial the advice should be one plane, 35, 1:1 at
(0,0) covering 1920x1080, an XR24/AR24 buffer without modifier. Sort a refusal like this:

1. **`-EINVAL` and the advice has a destination not at (0,0), or smaller than the mode**: S1/S4.
   The xcheck's `full_output=1` should have prevented that, so this is a capability finding for the
   planner's use of `full_output` (a view that is not the full output must stay on the GPU path).
2. **`-ERANGE`**: S2. The advice scaled (source size differs from destination size). `scaling` is
   none for plane 35, so the advice cannot do this; an `-ERANGE` would point to a frame built
   with a different source size than the scene (rounding, a buffer larger than the mode), a
   harness finding.
3. **`-EINVAL` with more than plane 35 in the frame**: P3, not from the kernel; the harness refuses
   it first. Count only the plane 35 case.
4. **`-EINVAL` on adding a `zpos` value**: Z1. A frame builder that sets `zpos` is the cause, not
   the advice.
5. **`-EINVAL` on a buffer with a modifier (AFBC, tiled)**: F3/F4, at ADDFB2. Real EGL clients on
   the Vivante path may allocate with modifiers; see the modifier note for that board, if it
   exists, in [`wp5-trial-scenes-imx8mp-x2.md`](wp5-trial-scenes-imx8mp-x2.md).
6. **`-EINVAL` without `ALLOW_MODESET` after a buffer change**: M1/M2, pitch. Not capability data.
7. **`-EINVAL` on a frame that leaves the output active with no plane**: C2.
8. **Accepted**: S4 holds, the plane covers the output. That is the only 1:1 full-screen case the
   board accepted (`TEST_ONLY ok` for XR24 and AR24 at 1920x1080 (0,0), observed 2026-11-28).

## 6. Comparison with the recorded sweeps and the xcheck

| Recorded case (all observed 2026-11-28) | Source row | Agrees |
|---|---|---|
| plane 35 XR24 and AR24, 1920x1080 at (0,0): ok | S2, S4 pass | yes |
| zpos=0 and zpos=1: EINVAL | Z1 | yes |
| 1820x980 at 100,100 and 1920x1080 at 100,100: EINVAL | S1 | yes |
| 960x540 at (0,0): EINVAL | S4 (S2 passes because factor 1) | yes |
| scale ladder: ERANGE for every non-1.0 factor | S2 | yes |
| two layers 35 and 32: harness refusal, no kernel call | P3 | n/a |
| `kms_sweep combos`: `accepted_k=1` | C4 | yes |
| ADDFB2 with modifier flag: EINVAL, `test_only=not reached` | F3, F4 | yes |

`imx8mp-x2.xcheck` (read from this repository at the tip this page was written on): two primary
planes with seven linear formats, `full_output=1`, no scaling, `zpos=fixed:0`, `outputs=0x1` and
`0x0`. It expresses P1, F1, F3, F6, S2, S4, Z1 and C4. It does not express S1 as a separate rule, S6
(`max_source`), M1 (pitch) or C2 (inferred). No row of §2 to §4 contradicts the file.

## 7. Not covered

- The board's device tree: which LCDIF nodes are enabled was not read (the X2 board file is not in
  the tag, `imx8mp-lcdif-source.md` §12).
- The DRM core format check and the ADDFB2 size limit were named, not read (F5, S6).
- Local Atmark patches to the board's build, and the bridge chain's effect on `bus_format` (C3).
- A frame with a source larger than the mode (S4) and an off-screen plane (S5) were not run on the
  board.
- Whether `-ERANGE` and `-EINVAL` come from the exact check named in a recorded case: no `dmesg`
  with `drm.debug` was recorded, so the split is inferred from the order of the checks.
