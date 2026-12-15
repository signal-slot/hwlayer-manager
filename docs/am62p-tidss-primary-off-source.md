# AM62P tidss: can a CRTC run with its primary plane disabled (source study)

Source study, 2026-12-15. **Nothing here is observed on a board.** Every claim is tagged `read from source` (with file:line at the commit below) or **inferred**. This sharpens the "Primary plane required" row of `docs/platform-capabilities.md` (which says: tidss has no rule, DRM core not read). It feeds the board item "overlay 41 alone with primary 31 disabled". No M3 claim is made.

## Which tree was read

| Item | Value |
| --- | --- |
| Tree | Toradex `linux-toradex`, `https://git.toradex.com/linux-toradex.git` |
| Branch | `toradex_ti-linux-6.6.y` (the Verdin AM62P BSP kernel line, a TI 6.6 fork) |
| Commit read | **`81fb03d3794671a801d80fa78adfe4fb108af5a8`** ("Merge tag 'v6.6.138'"; `Makefile` VERSION 6, PATCHLEVEL 6, SUBLEVEL 138) |
| Why this commit | The board runs kernel 6.6.138-7.6.1 (Torizon 7.6.1). The branch tip today is `6518833b0f3c` (v6.6.164), so the history was fetched back (`--shallow-since`, treeless) to the merge of upstream v6.6.138. That the board's 7.6.1 build is exactly this commit is **inferred** (the matching `SRCREV` of the 7.6.1 recipe was not read; the branch merge of the same stable version is the closest point) |
| Drift check | `git diff --stat 9764efd3fe8e 81fb03d37` over `drivers/gpu/drm/tidss`, `drm_atomic.c`, `drm_atomic_helper.c`, `drm_blend.c` (9764efd = v6.6.163, used by `am62p-dss-source.md`): only `tidss_kms.c`, 2 lines added. None of the cited code differs (read from source) |

Paths: `DRM` = `drivers/gpu/drm/`, `T` = `drivers/gpu/drm/tidss/`. Line numbers are those at `81fb03d37`.

## Answers

1. **Is an atomic commit with an active CRTC, primary FB_ID=0/CRTC_ID=0 and only an overlay enabled refused anywhere?** By the code read: **no**. Neither the DRM core nor tidss has a check that fails it (details in sections 1 and 2). The expected `TEST_ONLY` result is therefore success. The verdict from the code is **inferred** (it is the absence of a refusing path in the files read; a board `TEST_ONLY` is the confirmation).
2. **Background colour tidss programs:** `0x00000000` (ARGB8888, all channels 0, black), written to `DISPC_OVR_DEFAULT_COLOR` (0x8) and `DISPC_OVR_DEFAULT_COLOR2` (0xc) of the video port's overlay manager (**read from source**, `T`tidss_dispc.c:2948-2952, :1330-1341). Section 3.
3. **Legacy and fbdev paths:** they do assume a primary (`crtc->primary`), but only on the legacy/fbdev routes; the atomic uAPI path does not. Section 4.

## 1. DRM core (read from source)

| Claim | Where | Tag |
| --- | --- | --- |
| `drm_atomic_helper_check_crtc_primary_plane()` **exists in this 6.6 tree**. It walks `crtc_state->plane_mask` and returns `-EINVAL` ("primary plane missing") if no plane of type `DRM_PLANE_TYPE_PRIMARY` is in the mask. Its kernel-doc calls it "a requirement on some hardware" and says it is opt-in | `DRM`drm_atomic_helper.c:964-992 (loop :983-986, message :988) | read from source |
| It is **not called by the core's atomic check path**. Its in-tree callers (`git grep`) are `drm_simple_kms_helper.c:108`, `drm_crtc_helper.c:458`, `mgag200/mgag200_mode.c:612`, `tiny/ofdrm.c:896`, `tiny/cirrus.c:491`, `ast/ast_mode.c:1149`. **No tidss file calls it** (`git grep` over `T` finds nothing) | `DRM` files as listed | read from source (absence by `git grep`) |
| `drm_atomic_crtc_check()` states in a comment that the core "explicitly" does not enforce constraints such as the primary layer covering the whole screen; "for hw that does not [support it], it should be checked in driver's crtc->atomic_check()". Its refusals are only: `active && !enable` (:392-397), `enable` without mode blob (:402-408), mode blob without `enable` (:410-416), an event on a CRTC that is off and stays off (:418 onward) | `DRM`drm_atomic.c:379-430 (comment :384-390) | read from source |
| Per-plane core check (`drm_atomic_plane_check`): "either *both* CRTC and FB must be set, or neither"; `CRTC set but no FB` and `FB set but no CRTC` are `-EINVAL`; with both 0 it returns 0 ("if disabled, we don't care about the rest of the state"). So primary `FB_ID=0` and `CRTC_ID=0` together is a valid disable. `FB_ID=0` with `CRTC_ID` still set would be refused | `DRM`drm_atomic.c:613-627 | read from source |
| Order of `drm_atomic_helper_check()`: `check_modeset`, then `drm_atomic_normalize_zpos` (only if `mode_config.normalize_zpos`, which tidss sets), then `drm_atomic_helper_check_planes`, then the driver's own hook. `check_planes` runs each plane's `atomic_check`, then each CRTC's `atomic_check`. Neither consults whether a primary is present | `DRM`drm_atomic_helper.c:1090-1112 (check), :1011-1062 (`check_planes`) | read from source |
| `drm_atomic_helper_check_plane_state()` is the helper a driver's plane check calls. Its "plane must cover entire CRTC" refusal (`-EINVAL`, "Plane must cover entire CRTC") applies only when the driver passes `can_position=false`; it also refuses an update of a plane of a **disabled** CRTC unless `can_update_disabled` | `DRM`drm_atomic_helper.c:885-960 (cover check :953-958; disabled-CRTC check :915-920) | read from source |
| `plane_mask` is maintained by `drm_atomic_set_crtc_for_plane()`: the plane's old CRTC loses the bit (:201), the new CRTC gains it (:211). Disabling the primary (CRTC_ID=0) therefore clears its bit and `plane_mask` holds only the overlay | `DRM`drm_atomic_uapi.c:195-212 | read from source |
| `drm_atomic_normalize_zpos` renumbers only the planes in `crtc_state->plane_mask`, sorted by zpos then plane id, to 0..n-1. With the primary off, plane 41 alone gets `normalized_zpos` 0 whatever its `zpos` property says | `DRM`drm_blend.c:442-497 (loop :463, assignment :478-481), :510-536 | read from source; the 41-gets-0 outcome is **inferred** (applying the rule to a one-plane mask) |
| Doc text for the plane `type` property: "To light up a CRTC, attaching a primary plane is the most likely to work if it covers the whole CRTC"; "Drivers may support more features ... user-space can find out with test-only atomic commits". A convention, not a check | `DRM`drm_plane.c:86-95 | read from source |

## 2. tidss (read from source)

| Claim | Where | Tag |
| --- | --- | --- |
| `tidss_crtc_atomic_check()` does: return 0 if `!crtc_state->enable`; `dispc_vp_mode_valid()` on the adjusted mode; `drm_mode_set_crtcinfo` on a modeset; `dispc_vp_bus_check()`. It never reads `plane_mask` or any plane state | `T`tidss_crtc.c:90-122 | read from source |
| `tidss_plane_atomic_check()`: if `!new_plane_state->crtc` it sets `visible = false` and returns 0, so the disabled primary passes. For an enabled plane it calls `drm_atomic_helper_check_plane_state(..., 0, INT_MAX, can_position=true, can_update_disabled=true)`, so the cover-the-CRTC rule does not apply to any tidss plane, then the chroma-subsampling checks and `dispc_plane_check` for visible planes | `T`tidss_plane.c:30-114 (disabled path :46-54; helper call :61-63) | read from source |
| `tidss_atomic_check()` (the mode_config hook) calls `drm_atomic_helper_check()`, then only tracks plane position/zpos changes to pull active planes of the CRTC into the state. No primary rule | `T`tidss_kms.c:47-95 | read from source |
| No tidss file calls `drm_atomic_helper_check_crtc_primary_plane` (see section 1) | `T` (whole directory) | read from source (absence by `git grep`) |
| Plane 31 is created `DRM_PLANE_TYPE_PRIMARY` and handed to the CRTC; this is the legacy-uAPI binding only. `tidss_kms.c` has the creation loop; overlay planes are created separately with type overlay | `T`tidss_kms.c:189-210 (creation :195-197, CRTC :205-206); `T`tidss_crtc.c:507, :528 | read from source |
| Disabling a plane in hardware: `tidss_plane_atomic_update()` calls `dispc_plane_enable(.., false)` when the new state is not `visible`; `tidss_plane_atomic_disable()` does the same (`DISPC_VID_ATTRIBUTES` bit 0 cleared) | `T`tidss_plane.c:128-131, :150-159; `T`tidss_dispc.c:2323-2326 | read from source |
| The core runs the `atomic_disable` of the plane when a plane in the CRTC's mask goes from enabled to disabled | `DRM`drm_atomic_helper.c:2955-2985 (call :2982-2983) | read from source |
| Overlay manager layers are set from the visible planes' `normalized_zpos`: `tidss_crtc_position_planes()` loops over hardware layers, and for each layer with a visible plane of that `normalized_zpos` writes the plane id and x/y (`dispc_ovr_set_plane`), then enables or disables the layer (`dispc_ovr_enable_layer`, `DISPC_OVR_ATTRIBUTES(layer)` bit 0). A layer with no plane is disabled. With only plane 41 visible: layer 0 = plane 41, layer 1 disabled | `T`tidss_crtc.c:128-169; `T`tidss_dispc.c:1495-1558 (AM62P uses `dispc_am65x_ovr_set_plane`, :1501-1510, selected :1524-1548) | read from source; the layer-0 outcome is **inferred** from the normalize rule |
| `tidss_crtc_atomic_enable` calls `dispc_vp_setup(.., newmodeset=true)` and `tidss_crtc_position_planes(.., true)` before enabling the VP; `tidss_crtc_atomic_flush` repeats both on a non-modeset commit | `T`tidss_crtc.c:258-295 (:280-281), :171-205 | read from source |

Nothing in the tidss check or commit code needs the primary to be among the planes of an active CRTC.

## 3. What DSS shows outside the overlay (background colour)

| Claim | Where | Tag |
| --- | --- | --- |
| `dispc_vp_setup()` calls `dispc_vp_set_default_color(dispc, hw_videoport, 0)`: the default colour is the constant **0** | `T`tidss_dispc.c:2948-2952 (call :2951) | **read from source** |
| `dispc_vp_set_default_color()` converts the ARGB8888 value with `argb8888_to_argb12121212(.., C8_TO_C12_REPLICATE)` and writes the low 32 bits to `DISPC_OVR_DEFAULT_COLOR` and bits 32..47 to `DISPC_OVR_DEFAULT_COLOR2` of that video port's overlay manager (`dispc_ovr_write`). With input 0, each 12-bit channel (c8 << 4, plus the replicated 4 MSBs) is 0, so both registers get **0** | `T`tidss_dispc.c:1292-1312 (`c8_to_c12`), :1314-1328 (`argb8888_to_argb12121212`), :1330-1341; register offsets `T`tidss_dispc_regs.h:169-170 | **read from source** |
| `dispc_vp_setup()` is the only caller of `dispc_vp_set_default_color` and nothing else in `tidss_dispc.c` writes `DISPC_OVR_DEFAULT_COLOR*` (`git grep`). It runs on every modeset and every flush that does not need a modeset, so the value is re-written 0 on each commit | `T`tidss_dispc.c:1337-1340, :2951; `T`tidss_crtc.c:197, :280 | read from source |
| The background shown outside the overlay's rectangle (and everywhere not covered, when no layer covers it) is the overlay manager's default colour, so **black, RGB 0,0,0**. That "default colour is what the overlay manager shows where no layer paints" is the DSS register's documented role, not stated in these files | register names `T`tidss_dispc_regs.h:169-170 | **inferred** (hardware meaning of the register; a source reading cannot show it) |
| Alpha 0 in the programmed ARGB value: whether the VP output treats the default colour's alpha, or applies the VP gamma/CTM to it. Gamma/CTM are programmed by `dispc_vp_set_color_mgmt` right after (:2952), so an all-zero input stays 0 only if the gamma table maps 0 to 0, which is the usual identity ramp | `T`tidss_dispc.c:2952 | **inferred**; the gamma content was not read here |
| An overlay with an alpha format (AR24) or `alpha` below 0xffff blends against the layers below it, here nothing, so against the default colour. Pre-multiplied blend of a pixel over black gives pixel*alpha | blend setup `T`tidss_dispc.c (blend/alpha code, not re-read in this item; see `am62p-dss-source.md`) | **inferred** |

So a board picture of "overlay 41 alone" should show the overlay's rectangle and **black** everywhere else on the panel.

## 4. Legacy and fbdev paths (read from source)

| Claim | Where | Tag |
| --- | --- | --- |
| Every CRTC is created with its primary plane: `drm_crtc_init_with_planes(.., primary, ..)` records `crtc->primary`; the legacy uAPI uses it | `T`tidss_crtc.c:528; `DRM`drm_crtc.c:299 | read from source |
| Legacy `SETCRTC` builds its atomic state on `crtc->primary` (`drm_atomic_get_plane_state(state, crtc->primary)`, FB and src/dst set on that plane) | `DRM`drm_atomic.c:1643-1702 (`__drm_atomic_helper_set_config`: primary :1652, FB :1690, size :1691-1702) | read from source |
| Legacy page flip (:553) and `SETCRTC` (:737) take `crtc->primary` | `DRM`drm_crtc.c:553, :737 | read from source (lines only; each ioctl body not read in full) |
| `drm_plane.c` docs: legacy `SETCRTC` and `PAGE_FLIP` implicitly use the primary, and "user-space must not mix explicit usage of any primary plane (e.g. through an atomic commit) with these legacy IOCTLs" | `DRM`drm_plane.c:97-101 | read from source |
| fbdev emulation is `drm_fbdev_dma_setup(ddev, 32)` and its client sizes the framebuffer from each CRTC's primary plane (`drm_fb_helper.c`: "test CRTC ... primary plane") and, in its commit, keeps primary planes and **disables non-primary** ones | `T`tidss_drv.c:317; `DRM`drm_fb_helper.c:1538-1540; `DRM`drm_client_modeset.c:1010-1022 ("disable non-primary" :1017), :1027 | read from source |
| What this means for an atomic overlay-only commit: the atomic uAPI path never reads `crtc->primary` for its checks (sections 1, 2). The fbdev client and legacy ioctls are separate commit routes: they would put the primary back (and switch overlays off) if something triggers them, for example an fbdev restore (VT switch, master drop) | the files above | **inferred** (whether a restore fires when the DRM master exits is not read here) |

## What a board session should look for

Assumptions for the session: the CRTC has the mode set by the existing two-plane commits; plane 31 is primary, plane 41 overlay (`am62p-tidss-capabilities-2026-12-14.md`).

1. **Expected `TEST_ONLY` result:** the commit "CRTC active, mode kept, plane 31 `FB_ID=0` and `CRTC_ID=0`, plane 41 `FB_ID=<fb>` `CRTC_ID=<crtc>` with the usual src/dst" is expected to return **success** (inferred from the absence of a refusing path; sections 1, 2). It must set 31's `FB_ID` and `CRTC_ID` **together** to 0; `FB_ID=0` with `CRTC_ID` kept is refused by the core (`CRTC set but no FB`, `drm_atomic.c:614-617`), so a refusal in that form is not evidence about a primary rule. A refusal for the correct form would contradict this page; then enable `drm.debug=0x10` (atomic) or read `dmesg` for "primary plane missing", "CRTC set but no FB", "Plane must cover entire CRTC" and note which one.
2. **Real commit:** expect the commit to succeed and the DSS to program layer 0 = plane 41 (`DISPC_OVR_ATTRIBUTES(0)` bit 0 set, plane id in bits 4:1, x/y per the plane's position), layer 1 disabled, and `DISPC_VID_ATTRIBUTES` bit 0 clear for the primary's video pipe (via `scripts/am62p-dss-regdump.sh`; the register meaning is inferred from `T`tidss_dispc.c:1495-1558, :2323-2326).
3. **Background colour for the camera check:** **black** (default colour 0, read from source). Judge it with the panel background set to black for `scripts/camera-check.py` (the script's "panel background" is black by its own description; tell it the overlay rectangle only). A non-black area outside the overlay would be a surprise against this page: it would point to the primary still being enabled, or an fbdev restore (section 4), not to the default colour.
4. **Order matters:** the real commit should first match the state the earlier sessions left (two planes on), then switch only plane 31. Disabling a layer connected to the overlay can raise a SYNC_LOST (silicon advisory i2097, already in `platform-capabilities.md`), so read `dmesg` and the DSS IRQ status after the commit; one transient frame blank/corrupt is the advisory, not a primary-rule effect.
5. **Do not mix** this explicit atomic usage with legacy ioctls or fbdev restores in the same session (`drm_plane.c:97-101`); close the DRM master cleanly at the end and note whether the console comes back, since the fbdev client may re-light the primary.

## Draft row text (for later folding; the three files are not edited here)

- `docs/platform-capabilities.md`, "Primary plane required": *tidss has no rule. The DRM core has the opt-in helper `drm_atomic_helper_check_crtc_primary_plane()` (drm_atomic_helper.c:976) but tidss does not call it, and the core's own CRTC check says it does not enforce primary constraints (drm_atomic.c:384-390). An atomic commit with the primary's FB_ID and CRTC_ID both 0 and only an overlay enabled is not refused by any code read. With the primary off, plane 41 is normalized to zpos 0 (layer 0). Outside the overlay the DSS shows the VP default colour, which tidss programs as 0 (black). Legacy SETCRTC and fbdev use `crtc->primary` and would restore it.* Tag: read from source (Toradex `toradex_ti-linux-6.6.y`, v6.6.138 merge `81fb03d37`); overlay-only acceptance and picture: inferred, not measured.
- `docs/am62p-imx95-matrix.md` (AM62P column, background colour): *default colour 0 (black), `DISPC_OVR_DEFAULT_COLOR`; tidss_dispc.c:2951.* read from source.
- `docs/open-issues.md`: *Board `TEST_ONLY` and photograph of overlay 41 with primary 31 off (expected: accepted; black outside the overlay) are open until the overlay-only session runs.* not measured.
