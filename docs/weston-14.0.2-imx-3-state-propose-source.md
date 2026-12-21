# Weston 14.0.2+imx-3 `state-propose.c`, read line by line

> Note, 2026-12-21: the raw logs, captures and pictures, and the superseded or internal pages, that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Companion to [weston-12.0.5-state-propose-source.md](weston-12.0.5-state-propose-source.md)
(the same read at the version the NanoPC-T6 item used) and to
[weston-plane-debug-source.md](weston-plane-debug-source.md) (what the drm-backend
scope logs). This note is the *planning* half for the **Armadillo-X2**: how the DRM
backend of the Weston the X2 container image ships decides which view goes on which
plane, which buffers a plane will accept, how zpos is assigned, and what it logs
while deciding — so the WP5 trial can predict the X2 placement of every scene before
the board run.

Serves step 1 of [wp5-compositor-trial-plan.md](wp5-compositor-trial-plan.md) §5.A.3
and §5.D. Host-only read; **no board access, no scene files, no binaries executed.**

The short version, before the evidence: **on the X2's display controller this Weston
has almost nothing to place anything on.** The board's `imx-drm` card exposes two
primary planes and no overlay and no cursor plane, both with an immutable
`zpos 0..=0` and no `IN_FORMATS` blob, and the driver reports
`DRM_CAP_ADDFB2_MODIFIERS = 0` (observed 2026-11-28). Because the backend admits a
primary plane as a candidate only in planes-only mode, that makes **every MIXED run
on this board a fully renderer-composited run** — no client buffer reaches a plane
in MIXED at all, whatever its format or modifier. Planes-only can carry exactly one
fullscreen opaque client, and whether even that works depends on one line the NXP
fork changes in `kms.c` (§7.6, §9).

## 0. Provenance: which version, and where it was read

- **Version selected: Weston `14.0.2+imx-3`.** The Armadillo-X2 scout record
  (`wp5-compositor-scout-x2-2026-12-19.md`,
  with its raw capture
  `look.txt`) records that the container
  image `localhost/at-debian-image:latest` (`:v2.1.0`) installs `weston` and
  `libweston-14-0` at version `14.0.2+imx-3`, and `seatd` at `0.9.1-1`; the older
  image `:v1.1.0` ships Weston `9.0.0-5` (observed 2026-12-19). The image ships
  `libweston-14/{drm-backend,gl-renderer,g2d-renderer,pipewire-backend,rdp-backend,
  xwayland}.so` (observed 2026-12-19) — the presence of `g2d-renderer.so` is the
  first hint that this is the NXP fork, confirmed in §0.1.
- **`weston --version` was not run**, and no Weston was started. The value above is
  the **dpkg package version read out of the image archive**, not a version reported
  by a running compositor (scout, observed 2026-12-19). The match between the
  archive `/var/app/volumes/at-debian-image-v2.1.0.tar` and the loaded image
  `b6c91d5f5e6d` is **inferred** from the shared tag/ID (scout, inferred).
- **This is a full note, not the 12.0.5 addendum.** The task's "if the version were
  12.0.5, add a short note and leave the existing one alone" branch does not apply:
  the version is 14.0.2. [weston-12.0.5-state-propose-source.md](weston-12.0.5-state-propose-source.md)
  is untouched by this item.
- **Upstream source read:** `https://gitlab.freedesktop.org/wayland/weston.git`,
  tag `14.0.2`, commit
  `015b3b4d4c05da44a22349ea6e651d1a8f678c59`. Fetched 2026-12-20 into
  `$CONNECTED_DEPS_DIR/weston` (blobless clone, tag checked out). Files read at that
  commit: `libweston/backend-drm/{state-propose,fb,drm,kms,state-helpers,modes}.c`,
  `libweston/backend-drm/drm-internal.h`, `drm-kms-enums.h`, `drm-formats.c`, and
  `compositor/compositor.c`. Nothing is vendored into this repository.
- **Vendor source read:** NXP `weston-imx`, branch `weston-imx-14.0.2`, commit
  `be99fd1adad7e77c8c31926b09520ade5cdaca35` — the pin already recorded as row S4 of
  [weston-imx-lease.md](weston-imx-lease.md). Repo:
  <https://github.com/nxp-imx/weston-imx/tree/be99fd1adad7e77c8c31926b09520ade5cdaca35>.
  Fetched 2026-12-20 into `$CONNECTED_DEPS_DIR/weston-imx`.
- **The two pins are related, verified rather than assumed** (read from source
  2026-12-20): `git merge-base` of `weston-imx-14.0.2` and upstream tag `14.0.2` is
  exactly `015b3b4d4c05da44a22349ea6e651d1a8f678c59`, and the NXP branch is 76
  commits ahead of it. So the fork *is* upstream 14.0.2 plus patches — the same
  shape as the 12.0.5 fork row S3 of that lease note.
- **Package revision `-3` → commit is `inferred`.** The fork has no `debian/`
  directory on that branch and no tag matching `+imx-3`, so nothing ties the Debian
  revision to `be99fd1a…` other than "it is the `weston-imx-14.0.2` branch". Every
  §7 divergence claim is therefore stated against that branch tip and is **not**
  verified to be what the package binary contains.
- **Board-version match: none.** No Weston ran on the X2 during the scout
  (observed 2026-12-19: no weston or seatd unit, no container running). The
  hardware facts §9 reasons over come from a *previous* board run's probe, not from
  a Weston run.

### 0.1 The vendor patch list

The scout record names **no patch files** and states only that the fork's
`state-propose.c` "may differ from upstream 14.0.2 (not read)" (observed 2026-12-19,
the scout's own open item). This note closes that item by diffing the two trees
directly (read from source 2026-12-20):

| Area | Files changed | Lines |
|---|---|---|
| `libweston/backend-drm/` | 9 | +759 / −55 |
| `compositor/compositor.c` | 1 | +57 |
| everything else (clients, libweston core, …) | — | not counted |

The state-propose-relevant commits, by what they change:

| What | File | Effect |
|---|---|---|
| Cross-output plane-busy check | `state-propose.c` | `drm_output_check_plane_has_view_assigned()` walks **every** output's plane list, not just the one being proposed (§7.1) |
| GBM-aligned MIXED size check | `state-propose.c` | the scanout-fb-vs-mode size comparison uses `ALIGNTO(mode, gbm_alignment)` under `BUILD_DRM_GBM` (§7.2) |
| Buffer-scale second pass | `state-helpers.c` | a second coordinate pass for buffer-scale factors (§7.3) |
| GEM-handle-from-dmabuf import | `fb.c` | `drm_import_dmabuf()`; Vivante/Amphion tiling alignment in `drm_fb_addfb()` (§7.4) |
| DTRC / HDR10 metadata | `fb.c`, `kms.c` | metadata plumbed into the fb and the atomic state (§7.5) |
| `DRM_FORMAT_MOD_LINEAR` in the format fallback | `kms.c` | **the one change that decides plane acceptance on the X2** (§7.6) |
| In-fence via `surface_get_in_fence_fd()` | `kms.c` | in-fence fd source changed (§7.7) |
| Overlay cap | `drm.c` | `MAX_OVERLAY_NUM 2`; `shell_width`/`shell_height` crop; `ALIGNTO` helper (§7.8) |
| g2d renderer | `drm.c` | `ENABLE_IMXG2D` render path; this is what `g2d-renderer.so` is (§7.8) |
| Backend `import_dmabuf` preference | `compositor.c` | the backend may be preferred for dmabuf import (§7.9) |

`modes.c` is **identical** to upstream at these two commits (read from source
2026-12-20), so the mode-setting half of the backend needs no fork caveat.

### 0.2 Tag convention used below

As in the 12.0.5 note, with one addition:

- `observed 2026-12-19` (the X2 scout) and `observed 2026-11-28` (a probe from an
  earlier item) — measured on hardware; every occurrence in this note carries its
  capture date on the same line.
- `read from source` — quoted or paraphrased from a file at the commit named in §0,
  with `file:line`. Paths are relative to the Weston repository root; `nxp1402/`
  marks the NXP tree.
- `inferred` — a prediction or derivation, not a source fact; reasoned from cited
  source lines plus board facts already recorded in this repository.
- `not read` / `not measured` — what this item did not reach (§10).

## 1. Entry point and the three propose modes

`drm_assign_planes()` (`state-propose.c:965-1104`, read from source) is the
compositor's repaint callback for the DRM backend. It tries three modes in order,
each a full call to `drm_output_propose_state()`:

```
DRM_OUTPUT_PROPOSE_STATE_PLANES_ONLY      ->  everything must land on a plane
DRM_OUTPUT_PROPOSE_STATE_MIXED            ->  scanout fb + planes + renderer
DRM_OUTPUT_PROPOSE_STATE_RENDERER_ONLY    ->  everything through the renderer
```

The enum and its `to_string()` are at `state-propose.c:46-65`.

The planes-only attempt is gated on exactly three conditions
(`state-propose.c:983`, read from source):

```c
if (!device->sprites_are_broken && !output->is_virtual && b->gbm) {
```

`sprites_are_broken` is set only when the device has no atomic modesetting or when
`WESTON_FORCE_RENDERER` is in the environment (`kms.c:1912-1913`, read from source;
byte-identical in the NXP fork at `kms.c:1989-1990`). The X2's card1 reports
`atomic true` (observed 2026-11-28), so **planes-only is attempted** on that board
as long as GBM comes up.

`drm_output_propose_state()` ends with a single whole-state
`drm_pending_state_test()` (`state-propose.c:938-943`), skipped only in
RENDERER_ONLY because there is no renderer buffer to test against yet (`:930-933`).
That one verdict decides everything: a state that fails it is dropped, and
`drm_assign_planes()` falls through to MIXED (`:986-993`), then to RENDERER_ONLY
(`:1001-1006`). There is no per-view fallback inside a mode.

`drm_assign_planes()` also picks the primary plane it will hand renderer-composited
views to, and in 14.0.2 that is now **per-output**: `output_base->primary_plane`
(`state-propose.c:975`), where 12.0.5 used the compositor-global
`compositor->primary_plane` (`up1205/state-propose.c:973`). Read from source.

## 2. The view walk, occlusion and the z-order list

Inside `drm_output_propose_state()` (`state-propose.c:657-962`) views are walked
**top to bottom** over `output->base.paint_node_z_order_list` (`:756-757`). For each
paint node the code:

1. asserts the view belongs to this output (`state-propose.c:771`),
2. rejects it if the surface transform is invalid (`:773-778`),
3. computes `clipped_view` = the view's bbox intersected with the output,
4. intersects it with `renderer_region` — the area already committed to the
   renderer **and to underlays** (comment updated in 14.0.2, `:743-744`) — and if
   that intersection is non-empty the view cannot go on an overlay: with
   `b->has_underlay` it is flagged `need_underlay`, otherwise `force_renderer`
   (`:831-847`),
5. else calls `drm_output_find_plane_for_view()`.

Because views are walked top-down, a view that touches the renderer region is by
construction occluded by something already handled, which is why the whole test is
one region intersection rather than a stacking search.

Two 12.0.5 filters are **gone** in 14.0.2, and both matter for planning:

- *"this view is not on our output"* became `assert(ev->output_mask & (1u <<
  output->base.id))` (`:771`; was a `continue` in `up1205/state-propose.c:774`).
  The pruning moved into the core: `weston_output_build_z_order_list()` skips views
  whose `output_mask` lacks this output (`compositor.c:3609-3610`, read from source).
- *"this view is on multiple outputs, force the renderer"* (`up1205/state-propose.c:810`)
  is **removed with no replacement in the backend**: the only `output_mask`
  references left in `libweston/backend-drm/` at 14.0.2 are those two asserts (read
  from source, whole-directory search 2026-12-20). A view cloned to two outputs is
  therefore a plane candidate in 14.0.2 where 12.0.5 always renderer-composited it.
  Whether an equivalent restriction lives in the core is `not read`.

The z-order list itself is per-output and per-paint-node in 14.0.2
(`pnode->psf_flags`, `pnode->need_hole` replace the 12.0.5 `ev->psf_flags`;
`weston_paint_node_move_to_plane()` replaces `weston_view_move_to_plane()`,
`state-propose.c:1064-1085`, read from source).

## 3. Buffer gates: what a plane will accept

### 3.1 Which buffer types may go on a plane

In `drm_output_find_plane_for_view()` (`state-propose.c:392-654`), in order
(read from source):

| Gate | Line | Verdict |
|---|---|---|
| no valid buffer (`weston_view_has_valid_buffer()`) | `:419-424` | no plane, `FAILURE_REASONS_FB_FORMAT_INCOMPATIBLE` |
| mode is RENDERER_ONLY and the view is not the cursor | `:426-429` | **new in 14.0.2** — non-cursor views are not even considered |
| `buffer->type == WESTON_BUFFER_SOLID` | `:432-435` | no plane (a solid colour has no buffer to scan out) |
| `WESTON_BUFFER_SHM` and no usable cursor plane | `:436-441` | no plane: shm is only ever a cursor |
| `WESTON_BUFFER_SHM` cursor, format != ARGB8888 | `:445-451` | no plane: the cursor path is ARGB8888-exact |
| cursor larger than `device->cursor_width/height` | `:454-462` | no plane |

So a `wl_shm` surface is **renderer-bound on any board**, and only as a cursor may
it ever reach a plane. The X2's `DRM_CAP_CURSOR_WIDTH/HEIGHT` are 64×64
(observed 2026-11-28), but there is no cursor plane at all (§4.2), so this is moot
there.

### 3.2 Format and modifier: the path a dmabuf takes

This is the part that decides placement on the X2, so it is worth stating in full.
All read from source at upstream 14.0.2 unless marked.

1. **Getting a `drm_fb` at all.** `drm_fb_get_from_paint_node()`
   (`fb.c:675-781`) first checks content protection (`:690-695`) and that the buffer
   exists (`:697-700`), then reuses a cached fb for this device if one exists
   (`:712-717`) — so a buffer that failed once keeps failing without re-importing.
   GBM must be up (`:723-727`), and only two buffer types are accepted:
   `WESTON_BUFFER_DMABUF` via `drm_fb_get_from_dmabuf()` (`:729-733`) and
   `WESTON_BUFFER_RENDERER_OPAQUE` via `gbm_bo_import(GBM_BO_IMPORT_WL_BUFFER)`
   (`:734-748`); anything else is `FAILURE_REASONS_BUFFER_TYPE` (`:749-752`). On
   success it logs `[view] view %p format: …` (`:774-775`).

   The transform-derived `plane_mask` is built earlier, in the caller
   (`state-propose.c:472-484`), not here.

2. **`drm_fb_addfb()` and the modifier cap.** `fb.c:209-260`. The whole
   `drmModeAddFB2WithModifiers()` call sits behind
   `if (device->fb_modifiers && fb->modifier != DRM_FORMAT_MOD_INVALID)`
   (`fb.c:222`). `device->fb_modifiers` is `DRM_CAP_ADDFB2_MODIFIERS`
   (`kms.c:1888-1892`), suppressible with `WESTON_DISABLE_GBM_MODIFIERS`. When the
   cap is 0, **Weston never tells the kernel about modifiers at all** and falls back
   to plain `drmModeAddFB2`/`AddFB`.

3. **What the plane's format table then contains.** `drm_plane_populate_formats()`
   (`kms.c:568-627`) is called with `use_modifiers = device->fb_modifiers`
   (`drm.c:1200-1201`). Its first act is `if (!use_modifiers) goto fallback;`
   (`kms.c:580-581`), and its `fallback:` label (`kms.c:615-626`) registers every
   fourcc of the legacy plane format list **with one modifier only**:
   `DRM_FORMAT_MOD_INVALID` upstream, `DRM_FORMAT_MOD_LINEAR` in the NXP fork
   (§7.6). The same fallback is reached when `IN_FORMATS` is absent or its blob is
   unreadable (`kms.c:583-591`), so on the X2 the fallback applies for two
   independent reasons.

4. **The dmabuf itself must carry an explicit modifier.**
   `drm_fb_get_from_dmabuf()` (`fb.c:374-489`) rejects
   `dmabuf->attributes.modifier == DRM_FORMAT_MOD_INVALID` outright with
   `FAILURE_REASONS_DMABUF_MODIFIER_INVALID` (`fb.c:390-402`), rejects any non-zero
   `attributes.flags` (`fb.c:413-414`), and otherwise imports with
   `gbm_bo_import(..., GBM_BO_IMPORT_FD_MODIFIER, GBM_BO_USE_SCANOUT)`
   (`fb.c:428-429`). The fb keeps the client's modifier verbatim (`fb.c:439`).

5. **The compatibility test — and where it actually runs.**
   `drm_fb_compatible_with_plane()` (`fb.c:615-650`) finds the fb's fourcc in
   `plane->formats`; if `fb->modifier` is `DRM_FORMAT_MOD_INVALID` it returns true
   unconditionally (the legacy `wl_drm` path — comment at `fb.c:627-633`); otherwise
   it requires `weston_drm_format_has_modifier(fmt, fb->modifier)` (`fb.c:637-638`),
   and on failure logs `not assigning view … with modifier 0x… not supported`
   (`fb.c:641-647`).

   It is **not** called per candidate plane inside the walk. It is called from
   `drm_fb_get_from_paint_node()` in a loop over every non-cursor plane, to build
   `fb->plane_mask` (`fb.c:756-763`); if the mask ends up 0 the fb is dropped with
   `FAILURE_REASONS_FB_FORMAT_INCOMPATIBLE` before the walk starts
   (`fb.c:764-768`). So a format mismatch rejects the *buffer*, not the plane.

   **This function is byte-identical in the NXP fork** (`nxp1402/fb.c:689+`, read
   from source 2026-12-20) — the fork changes what gets *registered*, not the test.

Putting 2–5 together for a board with `fb_modifiers == 0` and no `IN_FORMATS`:

- the plane's table holds exactly one modifier per fourcc, and it is not the
  modifier a real client dmabuf carries;
- a dmabuf whose modifier is `LINEAR` is accepted by the **fork** and rejected by
  **upstream**; a dmabuf with any tiling modifier is rejected by both;
- a dmabuf with no modifier never gets this far (gate 4);
- and even when Weston does accept one, the modifier is never sent to the kernel
  (gate 2), so the kernel is being asked to scan out a buffer whose layout it is not
  told about.

### 3.3 Transform, scaling, crop and alpha

- **Transform.** The candidate walk keeps only planes whose `possible_plane_mask`
  survives `drm_paint_node_transform_supported()` (`drm-internal.h:679-691`, used at
  `state-propose.c:472-484`). Rotation itself is
  `drm_rotation_from_output_transform()` (`kms.c:335-349`), which — worth being
  precise about, because it is easy to get wrong — returns **1 for NORMAL when the
  plane has no `ROTATION` property at all** (`kms.c:344-349`); only a plane that
  *does* expose the property can refuse an identity transform.
- **Scaling and crop.** `drm_plane_state_coords_for_paint_node()`
  (`state-helpers.c:216-219`, called at `state-propose.c:119`) writes `CRTC_W/H` and
  `SRC_W/H` independently and returns false for a transform it cannot map, which
  makes `drm_output_try_paint_node_on_plane()` log `unsuitable transform` and give
  up (`:119-123`). Whether the kernel accepts a *scaled* state is not decided in
  Weston at all: it surfaces as a TEST_ONLY failure (§5). The X2's planes report
  `scaling not claimed` in this repository's probe (observed 2026-11-28). The NXP
  fork adds a second coordinate pass for buffer-scale factors (§7.3).
- **Alpha.** Two separate tests. In the candidate walk, a view whose alpha is not
  1.0 is refused on a plane whose alpha range is a single value
  (`state-propose.c:561-566`); `alpha_min == alpha_max` is also what a plane with no
  `ALPHA` property gets (`drm.c:1188-1198`). Separately, `weston_view_is_opaque()`
  (`compositor.c:2308-2332`) drives the overlay/underlay skips at `:537-544`. The
  X2's planes have no `alpha` property (observed 2026-11-28), so **every
  non-opaque surface is renderer-bound there**.

## 4. Primary, overlay and cursor planes, and zpos

### 4.1 Plane inventory order

`device->plane_list` is built in `drm_plane_create()` (`drm.c:1136-1231`). Each
plane's `zpos_min`/`zpos_max` come from its `ZPOS` property range
(`drm.c:1176-1186`); when the property is absent both bounds are
`DRM_PLANE_ZPOS_INVALID_PLANE`, and a plane whose range is a single value gets that
value for both. The new plane is **inserted into the list sorted by
`zpos_max` descending** (`drm.c:1213-1220`), so the candidate walk sees the
highest-zpos plane first and each accepted view takes a strictly lower zpos than the
last. `DRM_PLANE_ZPOS_INVALID_PLANE` is `0xffffffffffffffff`
(`drm-internal.h:73-75`).

`drm_backend_create_faked_zpos()` (`drm.c:75`) supplies zpos values for backends
with no real zpos support; it is not used when the kernel exposes `ZPOS`.

### 4.2 Special planes

`drm_output_find_special_plane()` (`drm.c:1240-1288`) picks the scanout (primary)
plane and the cursor plane for an output. `drm_output_init_planes()`
(`drm.c:2089-2122`) then sets `device->cursors_are_broken = true` when no cursor
plane was found (`drm.c:2114-2119`) — which is what makes
`drm_output_prepare_cursor_paint_node()` assert-fail rather than mis-place a cursor
(`state-propose.c:180`).

14.0.2 adds **underlay** detection after the plane list is built
(`drm.c:1360-1369`): a plane whose `zpos_max` is below the primary plane's
`zpos_min` is marked `plane->is_underlay` (`drm-internal.h:420-421`) and
`b->has_underlay` is set. But `drm.c:1371-1377` then **clears `b->has_underlay`
again** if the backend's output format has no `opaque_substitute`, with a
`weston_log` warning — so an opaque backend format disables the whole feature even
when underlay planes exist. `b->has_underlay` starts false at `drm.c:3999`. The
plane-type name used in logs is `"underlay"` or `"overlay"` per that flag
(`drm-internal.h:659`).

### 4.3 The candidate walk

`drm_output_find_plane_for_view()` iterates `device->plane_list`
(`state-propose.c:503-642`, read from source). Per plane, in order:

| Test | Line | Note |
|---|---|---|
| `possible_plane_mask == 0` → break | `:508-509` | every type exhausted |
| plane type not in the mask | `:511-512` | |
| plane type switch | `:518-548` | see below — this is where a primary plane is admitted or not |
| whole-output overlay skip | `:537-540` | a view that matches the output entirely and is opaque cannot be *under* the scanout |
| alpha view on an underlay | `:543-544` | **new in 14.0.2**: `mm_has_underlay && !opaque` → skip |
| `drm_plane_is_available()` | `:550-551` | `drm.c:196-215`: right CRTC mask, not busy, not on another output |
| already has a view assigned | `:553-558` | one view per plane |
| plane alpha vs view alpha | `:561-566` | a plane with `alpha_max == alpha_min` refuses a view whose alpha != 1.0 |
| underlay pre-judgement | `:568-581` | **new**: if no overlay can take it, restart the search against `current_lowest_zpos_underlay` |
| `plane->zpos_min >= current_lowest_zpos` | `:583-590` | the zpos watermark; this is what forces strictly decreasing zpos down the list |
| in-fence availability | `:594-599` | |
| `!b->has_underlay && mm_has_underlay` | `:601-609` | **replaces** the 12.0.5 "primary zpos above plane zpos_max" test; a plane below the primary needs a through-hole in it, and an opaque backend format cannot have one |
| compute zpos, try the plane | `:611-642` | `drm_output_try_paint_node_on_plane()` |

The type switch (`:518-548`) is the rule that decides most placements, and it is
easy to miss:

- **CURSOR** (`:519-522`): only the output's cursor plane, with an shm buffer.
- **PRIMARY** (`:523-531`): admitted only if the plane *is* `output->scanout_plane`,
  the mode **is** PLANES_ONLY, and the view matches the output entirely. In MIXED or
  RENDERER_ONLY a primary plane is never a candidate. `drm_output_try_paint_node_on_plane()`
  asserts the same thing (`:110-112`: in MIXED the plane must be an OVERLAY).
- **OVERLAY** (`:532-545`): the normal direct-scanout case.

`drm_output_try_paint_node_on_plane()` (`state-propose.c:93-169`) asserts the device
supports sprites and atomic modesetting and that the mode/plane-type combination is
legal (`:107-112`), that the plane has no pending fb yet (`:116`), computes the
coordinates (`:119`), asserts the primary-plane geometry when the plane is a primary
(`:126-130`), runs a per-view `TEST_ONLY` only when the mode is not PLANES_ONLY
(`:142-148`), and on success the caller marks `pnode->need_hole = true` if the plane
landed below the primary in MIXED (`:628-632`).

Failure returns `NULL` with `FAILURE_REASONS_PLANES_REJECTED` (`:640-641`) or
`FAILURE_REASONS_NO_PLANES_AVAILABLE` (`:644-648`) — the bit definitions are at
`drm-internal.h:155-171`.

### 4.4 The cursor

The cursor is **not** an ordinary candidate. Its buffer gates sit in
`drm_output_find_plane_for_view()` (SHM-only, ARGB8888-exact, size-checked against
the device cursor caps, `state-propose.c:436-462`), and when the walk reaches the
output's cursor plane it diverts to
`drm_output_prepare_cursor_paint_node()` (`state-propose.c:172-244`, called at
`:620-621`) instead of `drm_output_try_paint_node_on_plane()`.

14.0.2 simplifies it substantially (read from source, diff of
`up1205/state-propose.c` vs `weston/up1402/state-propose.c`, 27 hunks, +113/−111):

- `cursor_bo_update()` is **deleted from `state-propose.c`** and now lives in
  `drm.c:646` (GBM) / `drm.c:680` (stub).
- The propose-time code no longer rotates `output->current_cursor` and no longer
  uploads; it always tests with `output->gbm_cursor_fb[0]`
  (`state-propose.c:225`, with the reasoning in the comment at `:218-224`).
- The upload and the fb swap happen later, in `drm_output_render()`
  (`drm.c:725-750`), which asserts `cursor_state->fb == gbm_cursor_fb[0]`, rotates
  `current_cursor` when the cursor plane has damage, uploads, and re-points the
  plane state at the chosen fb.

The practical consequence for a scope log: the "copying new content to cursor BO"
debug line no longer appears during state proposal in 14.0.2.

### 4.5 Underlay and through-holes — new in 14.0.2

This is the largest functional addition between the two versions and it is worth
naming precisely, because it changes what a "plane below the primary" means.

- `drm_mixed_mode_check_underlay(mode, scanout_state, zpos)`
  (`state-propose.c:67-79`) is true only in MIXED mode when the plane's zpos is at
  or below the scanout state's zpos.
- `drm_output_propose_state()` now tracks **two** watermarks instead of one:
  `current_lowest_zpos_overlay` and `current_lowest_zpos_underlay`
  (`state-propose.c:672-675`), the latter seeded from the primary's `zpos_min`
  (`:729-734`).
- A view occluded by the renderer region sets `need_underlay` when
  `b->has_underlay` instead of `force_renderer` (`:831-847`).
- Placing such a view below the primary sets `pnode->need_hole = true`
  (`:628-632`), which the renderer turns into a through-hole in the scanout fb;
  `drm_assign_planes()` clears it again for renderer-composited views (`:1073`).
- The renderer region absorbs underlay area too (`:902-907`).

**All of this is inert unless `b->has_underlay`**, which requires a plane whose
`zpos_max` is strictly below the primary's `zpos_min` *and* a backend output format
with an `opaque_substitute` (§4.2). §9 shows the X2 fails the first test.

The 12.0.5 NXP fork had a related but different set of patches, catalogued as rows
P1–P9 of [weston-imx-nxp-read.md](weston-imx-nxp-read.md); the 14.0.2 fork's
underlay story is upstream's, not NXP's — no underlay code appears in the NXP
14.0.2 diff (§7).

### 4.6 The final loop

After the state is accepted, `drm_assign_planes()` walks the z-order list again
(`state-propose.c:1023-1086`) and, for each paint node, either moves it to its
assigned plane or to the output's primary plane, sets `psf_flags` to
`WP_PRESENTATION_FEEDBACK_KIND_ZERO_COPY` for a direct scanout and 0 for the cursor
and the renderer, and clears `need_hole` for renderer views.

`drm_output_check_zpos_plane_states()` (`state-propose.c:256-292`) runs before that
and rejects a state with two plane states claiming the same zpos.

## 5. TEST_ONLY

Two levels, and the distinction matters when reading a scope log:

- **Per-view**, inside `drm_output_try_paint_node_on_plane()`
  (`state-propose.c:142-148`), and only when the mode is *not* PLANES_ONLY. It
  answers "could this one view go on this plane" without committing.
- **Whole-state**, once per proposed state
  (`drm_output_propose_state()`, `state-propose.c:938-943`), via
  `drm_pending_state_test()` (`kms.c:1595-1606`). This is the verdict that selects
  the mode.

The kernel's rejection code is logged by `drm_pending_state_test()`; Weston does not
interpret it beyond pass/fail.

## 6. dmabuf feedback

`dmabuf_feedback_maybe_update()` (`state-propose.c:295-389`) re-sends the feedback
when a view that was scanned out gets a new buffer, using
`weston_dmabuf_feedback_send_all()` — which gained a `compositor` argument between
12.0.5 and 14.0.2 (`state-propose.c:384`). `get_scanout_formats()`
(`drm.c:2161+`) builds the format list from the planes, and
`b->base.can_scanout_dmabuf = drm_can_scanout_dmabuf` (`drm.c:4080`) is the probe
clients use; `drm_can_scanout_dmabuf()` (`fb.c:594-613`) simply tries
`drm_fb_get_from_dmabuf()` and reports the failure-reason bits.

On the X2 this is where a client can learn, without a board run, that its dmabuf
will not be accepted — see §9.

## 7. Where the NXP fork diverges

Diffed at `015b3b4d…` vs `be99fd1a…`, 2026-12-20 (read from source). `libweston/
backend-drm/` is 9 files, +759/−55; `state-propose.c` itself contributes 27 changed
lines, split between §7.1 and §7.2 below.

### 7.1 Cross-output plane-busy check (`state-propose.c`)

`drm_output_check_plane_has_view_assigned()` takes the whole
`drm_pending_state` and walks **every output's** `plane_list`
(`nxp1402/state-propose.c:82-95`), where upstream checks only the one output's
state (`weston/up1402/state-propose.c:81-91`). Both call sites follow
(`nxp1402/state-propose.c:408, 506, 559`). Rationale: on a multi-output i.MX the
same physical plane can be claimed by another output's state that the current one
does not see. On the X2 only one connector is live (observed 2026-12-19), so this
is latent.

### 7.2 GBM-aligned MIXED size check (`state-propose.c`)

The "previous fb has a different size" test in the MIXED prelude becomes
`scanout_fb->width != ALIGNTO(mode->width, gbm_alignment)` under `BUILD_DRM_GBM`
(`nxp1402/state-propose.c:720-727`), via a new `drm_fb_get_gbm_alignment()`. It
exists because the g2d/Vivante path allocates padded scanout fbs.

### 7.3 Buffer-scale second pass (`state-helpers.c`, 30 lines)

A second coordinate pass so a buffer-scale factor is applied twice rather than once
in the SRC/CRTC computation. No effect on a board whose planes claim no scaling.

### 7.4 GEM-handle import and tiling alignment (`fb.c`, 101 lines)

`drm_import_dmabuf()` (`nxp1402/drm.c:4074`) lets the backend hand out GEM handles
instead of GBM booms. `drm_fb_addfb()` (`nxp1402/fb.c:209-260`) aligns width/height
for `DRM_FORMAT_MOD_AMPHION_TILED` (8 × 256) and
`DRM_FORMAT_MOD_VIVANTE_SUPER_TILED` (64 × 64) at `nxp1402/fb.c:228-233` — **but the
whole block sits inside `if (device->fb_modifiers && fb->modifier !=
DRM_FORMAT_MOD_INVALID)`**, the same gate as upstream §3.2(2). On the X2, where
`fb_modifiers == 0` (observed 2026-11-28), the alignment never runs and no modifier
is ever passed to the kernel; the patch is inert on that board.

### 7.5 DTRC and HDR10 metadata (`fb.c`, `kms.c`)

`dtrc_table_ofs` and hdr10 static metadata plumbed from the dmabuf into the fb and
the atomic state. Irrelevant to plane *choice*; relevant to what a scanned-out
buffer looks like.

### 7.6 `DRM_FORMAT_MOD_LINEAR` in the format fallback (`kms.c`) — the decisive one

`drm_plane_populate_formats()`'s `fallback:` label registers each legacy fourcc
with `DRM_FORMAT_MOD_LINEAR` (`nxp1402/kms.c:623`) where upstream registers
`DRM_FORMAT_MOD_INVALID` (`weston/up1402/kms.c:622`). Everything else in that
function, and the whole of `drm_fb_compatible_with_plane()`, is identical.

Consequence, read from source and then applied in §9: on a device with no
`IN_FORMATS` and no addfb2-modifier cap, the fork's planes advertise *linear* and
will accept a linear-modifier dmabuf; upstream's planes advertise *invalid*, which
no real dmabuf can present (that value is rejected earlier, `fb.c:397`), so upstream
would accept **no client dmabuf on any plane**.

### 7.7 In-fence source (`kms.c`)

The in-fence fd now comes from `surface_get_in_fence_fd()` rather than the previous
helper (`nxp1402/kms.c`). Changes which fence is waited on, not whether a plane is
chosen.

### 7.8 Overlay cap and the g2d renderer (`drm.c`, 285 lines)

`#define MAX_OVERLAY_NUM 2` (`nxp1402/drm.c:76`, enforced at `:1224`) bounds the
overlay count; `shell_width`/`shell_height` crop the renderer output; an `ALIGNTO`
helper is added; and `ENABLE_IMXG2D` adds a g2d render path. This is the code behind
the image's `g2d-renderer.so` (observed 2026-12-19). Note that the X2 has **no
overlay plane** to cap (observed 2026-11-28), so `MAX_OVERLAY_NUM` cannot bind there.

### 7.9 Backend dmabuf-import preference (`compositor.c`, 57 lines)

Adds a `weston_backend::import_dmabuf` hook the backend may implement, so the
backend gets first refusal on dmabuf import. Interacts with §7.4.

## 8. Differences from 12.0.5

`state-propose.c` between upstream 12.0.5 (`3d2cd9978c…`) and upstream 14.0.2
(`015b3b4d…`): 27 hunks, +113/−111 (read from source 2026-12-20). Grouped:

| Change | 12.0.5 | 14.0.2 |
|---|---|---|
| Underlay planes | not present | `drm_mixed_mode_check_underlay()`, `is_underlay`, `has_underlay`, `need_underlay`, `need_hole` (§4.5) |
| zpos watermarks | one `current_lowest_zpos` | split into `_overlay` and `_underlay` (`:672-675`) |
| MIXED "primary above plane" test | `scanout_state->zpos >= plane->zpos_max` → skip | `!b->has_underlay && mm_has_underlay` → skip (`:601-609`) |
| Occluded-by-renderer view | always `force_renderer` | `need_underlay` when `b->has_underlay` (`:831-847`) |
| Renderer region | renderer only | renderer **and underlay** area (`:743-744`, `:902-907`) |
| Cursor upload | `cursor_bo_update()` in this file, fb chosen at propose time | moved to `drm.c`; always tests `gbm_cursor_fb[0]`, swaps in `drm_output_render()` (§4.4) |
| Multi-output view | `output_mask != (1<<id)` → force renderer | check **removed**; only two `assert()`s remain (§2) |
| Not-on-output view | `continue` with a debug line | `assert()`, pruning moved to `compositor.c:3609` |
| Renderer-only mode | non-cursor views still considered | filtered out at `:426-429` |
| Primary plane | `compositor->primary_plane` | `output_base->primary_plane` (`:975`) |
| Virtual output | `output->virtual` | `output->is_virtual` (`:983`) |
| Paint-node state | `ev->psf_flags`, `weston_view_move_to_plane()` | `pnode->psf_flags`, `pnode->need_hole`, `weston_paint_node_move_to_plane()` (`:1064-1085`) |
| dmabuf feedback API | `send_all(feedback, table)` | `send_all(compositor, feedback, table)` (`:384`) |
| Log line for plane type | `plane_type_enums[...].name` | `drm_output_get_plane_type_name()` (prints "underlay"/"overlay") |

Everything else — the mode order, the top-down walk, the candidate-walk skeleton,
the TEST_ONLY usage, the format/modifier chain — is **structurally unchanged**.
[weston-12.0.5-state-propose-source.md](weston-12.0.5-state-propose-source.md) §1–§6
still describes the same code; only its line numbers move, and not uniformly
(read from source): `drm_output_find_plane_for_view()` 436 → 392,
`drm_output_propose_state()` 667 → 657, `drm_assign_planes()` 963 → 965.

Two caveats on reusing that note:

- Its §3.1 says an identity transform is plane-supported only where the plane
  exposes `ROTATION`. That is right for planes that have the property, but
  `drm_rotation_from_output_transform()` returns 1 for NORMAL when there is **no**
  such property (`kms.c:344-349`, read from source), so a plane without `ROTATION` —
  like both X2 planes (observed 2026-11-28) — does accept an identity transform.
- Its predictions were made for a board with overlay and cursor planes. The X2 has
  neither (§9), which changes the answer completely.

## 9. What this predicts for the Armadillo-X2

Hardware facts below are **observed 2026-11-28** from this repository's own probe of
the X2 (`crates/composition-drm/tests/data/imx8mp-x2/probe-raw-2026-11-28.txt`);
the repo probe reads the same `DRM_CAP_ADDFB2_MODIFIERS` cap Weston reads
(`kms.c:1889`, `crates/composition-drm/examples/probe.rs:274`), so the two are
directly comparable. Everything labelled `inferred` is the source of §1–§7 applied
to those facts; nothing here was measured with Weston running.

| Fact | Value | Consequence |
|---|---|---|
| device | `/dev/dri/card1`, driver `imx-drm` | the display controller; card0 is the GPU |
| planes | **2, both `primary`** (ids 32 and 35) | no overlay, no cursor |
| zpos | `immutable range 0..=0 value 0` on both | no zpos freedom at all |
| `IN_FORMATS` | absent (the probe took its no-blob branch) | format fallback path (§3.2 step 3) |
| formats | 7 fourccs: XR24 AR24 RG16 XB24 AB24 AR15 XR15 | the accepted set if a modifier ever matches |
| `DRM_CAP_ADDFB2_MODIFIERS` | **0** | `fb_modifiers == 0`; no modifier reaches the kernel |
| atomic | true | `sprites_are_broken` stays false; planes-only is attempted |
| plane alpha | no `alpha` property | every translucent view is renderer-bound (§3.3) |
| scaling | not claimed | a scaled state would still have to survive TEST_ONLY (§3.3) |
| rotation | no `rotation` property | identity transform still accepted (§3.3) |
| connectors | `card1-HDMI-A-1` connected, `card1-LVDS-1` disconnected | one live output |
| cursor caps | 64×64 | moot: there is no cursor plane |

The chain of conclusions:

1. **`b->has_underlay` is false** (`inferred`). Both planes are primary with
   `zpos 0..=0`, so no plane's `zpos_max` is below the primary's `zpos_min` and
   `drm.c:1360-1369` marks none as underlay. **All of §4.5 is inert on this board**
   — the 14.0.2 underlay feature, the headline change over 12.0.5, buys nothing
   here. (The second condition at `drm.c:1371-1377` is not even reached.)

2. **In MIXED, no client view can ever reach a plane** (`inferred`). The type switch
   admits a PRIMARY plane only when the mode *is* PLANES_ONLY
   (`state-propose.c:523-531`), and `drm_output_try_paint_node_on_plane()` asserts
   that a MIXED placement must be an OVERLAY (`:110-112`). Card1 has no overlay
   plane (observed 2026-11-28), so `ps` is NULL for every view and every view is
   renderer-composited; the only plane in use is scanout plane 35. This holds
   **regardless of format, modifier, zpos and alpha** — those gates are never
   reached.

3. **Planes-only can carry exactly one fullscreen opaque client, and nothing else**
   (`inferred`). A PRIMARY plane is admitted only as `output->scanout_plane`, only
   in PLANES_ONLY, and only for a view matching the output entirely
   (`state-propose.c:523-531`); one view per plane (`:553-558`) means the second
   view then collects `FAILURE_REASONS_NO_PLANES_AVAILABLE` (`:644-648`),
   `renderer_ok` is false (`:670`), so `drm_output_propose_state()` returns NULL and
   `drm_assign_planes()` falls through to MIXED (`:983-996`). A desktop with a
   shell, a panel and one app is therefore always a MIXED run, i.e. case 2.

4. **`cursors_are_broken` is true** (`inferred`): no cursor plane exists, so
   `drm.c:2114-2119` sets it. Cursor views are renderer-composited and §4.4 is moot.

5. **The fork's `DRM_FORMAT_MOD_LINEAR` fallback decides whether even that one
   client is scanned out** (`inferred`; this is the item's main finding). In
   PLANES_ONLY the client's dmabuf goes through `drm_fb_get_from_paint_node()`,
   which builds `fb->plane_mask` by testing the buffer against every plane
   (`fb.c:756-768`). With `fb_modifiers == 0` and no `IN_FORMATS`, the plane's
   format table holds exactly one modifier per fourcc:
   - **upstream 14.0.2**: `DRM_FORMAT_MOD_INVALID` (`kms.c:622`). No real dmabuf can
     present that value — it is rejected earlier at `fb.c:397` — and the
     `fb.c:634` short-circuit is for the legacy `wl_drm` path only. So
     `plane_mask == 0`, the fb is dropped with
     `FAILURE_REASONS_FB_FORMAT_INCOMPATIBLE` (`fb.c:764-768`), and **no client
     buffer is ever placeable on a plane**: planes-only fails, MIXED runs, and
     everything is renderer-composited.
   - **NXP 14.0.2, the fork the image ships**: `DRM_FORMAT_MOD_LINEAR`
     (`nxp1402/kms.c:623`). A client whose dmabuf reports `LINEAR` and one of the 7
     listed fourccs gets a non-zero `plane_mask` and is scanned out on plane 35; a
     Vivante or Amphion tiled modifier is still rejected.

   The same board gives a completely different plane-placement answer depending on
   which Weston runs, and the difference is one token in `kms.c`.

6. **Even an accepted buffer is scanned out without telling the kernel its
   modifier** (`inferred`): `drm_fb_addfb()` takes the plain `drmModeAddFB2` path
   (`fb.c:222`), and the fork's Vivante/Amphion alignment never runs (§7.4). For a
   LINEAR buffer that is correct; for a tiled one it would be wrong — but a tiled
   one is rejected at step 5 anyway, so the two effects cancel.

7. **Scaling, rotation and alpha give no extra placement** (`inferred`): no plane
   claims scaling, both are opaque-only, and there is no `ROTATION` property (though
   identity is still accepted, §3.3).

**What would settle this on the board** — a board-run item, not this read: one frame
of `weston-debug drm-backend=1` shows the `[view] view %p format: …` line
(`fb.c:774-775`), the `not assigning view … modifier 0x…` line
(`fb.c:641-647`) with the modifier value that actually failed, and whether the run
reaches MIXED at all. A `weston --version` inside the container would also confirm
or correct §0's `inferred` package-to-binary mapping.

## What the X2 trial should expect

Written for the six scenes of
[wp5-trial-scenes-imx8mp-x2.md](wp5-trial-scenes-imx8mp-x2.md) §3, with the advice
of its §4. Every line below is `inferred`: §9 applied to those scenes and to the
recorded plane facts; nothing was measured with Weston running.

Two results of §9 cover most rows. **In MIXED no client view reaches a plane at
all** (§9 item 2), and **planes-only admits exactly one fullscreen opaque view**
(§9 item 3) — and since the scenes' client lists omit the shell's own surfaces
(background, panel, cursor), a normal desktop run is always MIXED.

| Scene | advise (scenes §4) | Expected from this Weston |
|---|---|---|
| A `imx8mp-x2-a-shm` (one 250x250 shm client) | compose | Agreement: the view gets no plane. A `wl_shm` surface is renderer-bound on any board and only as a cursor could ever reach a plane (§3.1); the run is MIXED anyway (§9 items 2, 3). |
| B `imx8mp-x2-b-egl-fullscreen` (`weston-simple-egl -f -o`, 1920x1080) | plane 35 | The only scene where a placement is possible, and expect it to end in MIXED: planes-only needs the shell to contribute no other view (§9 item 3), so a panel or background surface sends the whole run to the renderer. Only if planes-only is reached does §9 item 5 decide it — the dmabuf must report `LINEAR` and one of the 7 fourccs, and a Vivante or Amphion tiled modifier is refused, dropping the run to MIXED. |
| C `imx8mp-x2-c-dmabuf` (`weston-simple-dmabuf-egl -s 256`) | compose | No plane: a 256x256 window is not full-output, and no plane here takes anything else (§9 items 1, 2, 7). |
| D `imx8mp-x2-d-shm-terminal` (shm + terminal) | compose both | No plane for either view; one renderer-composited frame on plane 35. |
| E `imx8mp-x2-e-two-windows` (shm + egl window) | compose both | As D. |
| F `imx8mp-x2-f-fullscreen-window` (fullscreen egl + 250x250 shm) | compose both, combination blocker | MIXED, both composited: the same answer as advise by a different route — advise's blocker is that the composition target needs the only plane, Weston's is that in MIXED a view may not take a PRIMARY plane (§9 item 2). |

Also true of every scene: the cursor is renderer-composited (§9 item 4, no cursor
plane) and no underlay through-hole appears (§9 item 1, no underlay plane).

**Reading the dump.** The view count on the compositor is what decides scene B, and
it is higher than the scene's client list; the shell surfaces are added from the
state dump. One frame of `weston-debug drm-backend=1` (§9, last paragraph) settles
both the MIXED question and the modifier value §9 item 5 turns on.

**Reporting.** A difference from advise is a finding to report, not a failure; a
plane that advise assigns and the kernel refuses is a finding for the capability
data, not for this note.

## 10. Not read / not measured

- **No board access.** This item ran no board, started no container and executed no
  Weston binary. All hardware facts are re-read from a probe captured 2026-11-28 by
  an earlier item.
- **The package binary.** Nothing ties `14.0.2+imx-3` (dpkg) to
  `be99fd1adad7e77c8c31926b09520ade5cdaca35` beyond the branch name (`inferred`,
  §0). The fork's build options — `ENABLE_IMXG2D`, `BUILD_DRM_GBM`, the
  `weston.ini` the image uses — are `not read`.
- **Mesa/Vivante buffer allocation** (fourcc, modifier, dmabuf vs shm) for any
  client: `not measured`. It decides step 5 of §9 per scene.
- **Kernel acceptance** of whatever Weston proposes: `not measured`. Weston only
  sees the TEST_ONLY verdict (§5).
- **The 76 NXP commits outside `libweston/backend-drm/` and `compositor.c`**: not
  counted, not read.
- **Whether the multi-output restriction removed in §2 reappears in the Weston
  core** at 14.0.2: `not read`.
- **The g2d render path**: named, not read.
- Files owned by other running items were not touched: the X-02, X-10 and WP5-06
  rows of `docs/open-issues.md`, `tools/drm-harness/`, `scripts/board-scenarios*.sh`,
  `docs/fences/`, the redact-user-2 scripts and the X2 scenes note. The Verdin AM62P
  (plan 471) and STM32MP257F-DK (plan 470) boards were not used, and no board was
  booted into any boot chain, so the Torizon restore rule was not engaged.