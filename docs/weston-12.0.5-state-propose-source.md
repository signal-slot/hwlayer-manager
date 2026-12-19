# Weston 12.0.5 `state-propose.c`, read line by line

Companion to [weston-plane-debug-source.md](weston-plane-debug-source.md) (what the
drm-backend scope logs) and [wp5-trial-scenes-source.md](wp5-trial-scenes-source.md)
(what the trial clients allocate). This note is the *planning* half: how the DRM
backend of Weston 12.0.5 decides which view goes on which plane, which buffers a
plane will accept, how zpos is assigned, and what Weston logs while deciding — so
the WP5 compositor trial can predict the RK3588 placement of every scene before the
board run.

Serves step 1 of docs/wp5-compositor-trial-plan.md §5.A.3 and §5.D. Host-only read;
no board access, no scene files, no binaries executed.

## 0. Provenance: which version, and where it was read

- **Version selected: upstream Weston 12.0.5.** The NanoPC-T6 look note
  ([wp5-trial-nanopc-t6-look-2026-12-19.md](wp5-trial-nanopc-t6-look-2026-12-19.md))
  records that no Weston is installed on the T6 (`weston --version` → command not
  found, observed 2026-12-19; units not-found). Per the planner decision recorded
  there, the i.MX95 Weston (12.0.4.imx, built from the 12.0.5 source, see
  [weston-imx-lease.md](weston-imx-lease.md)) is the only candidate for this read,
  and its source is upstream tag 12.0.5 plus NXP patches. This note reads **upstream
  12.0.5**; §0.1 records where the NXP fork diverges.
- **Source read:** `https://gitlab.freedesktop.org/wayland/weston.git`, tag `12.0.5`
  (annotated tag), commit `3d2cd9978c68c6338e902e9369266dbe8c4766c3`;
  `meson.build:3` reads `version: '12.0.5'` (read from source 2026-12-19). Fetched
  2026-12-19 into `$CONNECTED_DEPS_DIR/weston` (shallow clone at that tag). Nothing
  is vendored into this repository.
- **Same pin as the two existing 12.0.5 notes:**
  [weston-plane-debug-source.md](weston-plane-debug-source.md) and
  [wp5-trial-scenes-source.md](wp5-trial-scenes-source.md) both pin commit
  `3d2cd9978c68c6338e902e9369266dbe8c4766c3`; every line cited in this note was
  re-read and re-verified at that commit on 2026-12-19.
- **Board-version match:** none — there is no Weston on the board to match
  (observed 2026-12-19). The version matches the *source* the NXP board package
  builds (12.0.5.imx = upstream 12.0.5, NXP recipe SRCREV
  `a29bbd0f65e68b9beda47a94144bd9b2801c42cb`, read from
  [weston-imx-lease.md](weston-imx-lease.md)).

### 0.1 Distribution revision: is there a patch list to read?

- **On the trial board: no weston package, so no distribution revision and no patch
  list exists** (look note, observed 2026-12-19). The task's "if the board's package
  carries a distro revision" clause is therefore answered: nothing to read on the T6.
- **Debian trixie (the T6's distro) ships weston 14.0.2-1** (version read from
  sources.debian.org 2026-12-19). Its `debian/` has **no patches directory** and
  `.pc/applied-patches` is empty (read 2026-12-19), so a Debian-installed Weston
  would be unpatched **14.0.2** — a *different version* than this read. This note
  does not apply to it verbatim; a 14.0.2 read would be a separate item.
- **NXP weston-imx fork:** upstream 12.0.5 + 79 commits; `libweston/backend-drm/`
  differs (37 files changed, +3857/−216). The state-propose-relevant divergences are
  catalogued as rows P1–P9 of
  [weston-imx-nxp-read.md](weston-imx-nxp-read.md): underlay plane support and
  through-hole handling in mixed mode (P1–P3, P5), a second zpos-cursor path (P4),
  a bottom_region (P6 context), a cross-output plane-busy check (P7), an opaque-region
  change and scaling-coordinate changes (P8, P9). P6 of that note records the mode
  order, the view walk and the TEST_ONLY use as **unchanged** in the fork. If the
  trial board ends up running the NXP build or a distro build, re-read at that
  version before trusting §11's predictions.
- **mesa-demos (the clients that *are* installed on the T6):** Debian source package
  mesa-demos 9.0.0-2; `debian/patches/series` contains only `#placeholder` — zero
  patches (read 2026-12-19, package fetched from deb.debian.org into
  `$CONNECTED_DEPS_DIR/mesa-demos`). The board binaries are vanilla mesa-demos 9.0.0.

### 0.2 Tag convention used below

- `read from source` — quoted or paraphrased from files at commit
  `3d2cd99` (upstream 12.0.5), with `file:line`. Paths are relative to the Weston
  repository root.
- `inferred` — a prediction or derivation, not a source fact; reasoned from cited
  source lines plus board facts already recorded in this repository.
- `not measured` — would need a board run or a client run to settle.

## 1. Entry point and the three modes, and when each is tried

`drm_assign_planes()` — `libweston/backend-drm/state-propose.c:962-1105` (read from
source). It is the output's `assign_planes` hook
(`libweston/backend-drm/drm.c:2165`:
`output->base.assign_planes = drm_assign_planes;`) and libweston calls it on every
repaint after the GL renderer pass.

Modes enum and strings (`state-propose.c:46-56`, read from source):
`DRM_OUTPUT_PROPOSE_STATE_MIXED` = "mixed state", `…_RENDERER_ONLY` = "render-only
state", `…_PLANES_ONLY` = "plane-only state" (`:52-56`); the `to_string` helper is at
`:58-65`.

The fallback chain inside `drm_assign_planes` (all read from source):

1. `mode = DRM_OUTPUT_PROPOSE_STATE_PLANES_ONLY` (`:974`), then
   `drm_output_propose_state(…, mode)` (`:975`).
2. Planes-only is attempted only when
   `!device->sprites_are_broken && !output->virtual && b->gbm` (`:981`, read from
   source — the gate sits inside the `drm_debug` call sequence at `:978-991`). When
   the gate fails, the log says "no overlay plane support" (`:993`) and the mode
   stays PLANES_ONLY while the *precondition* for planes is simply absent; when the
   gate passes, "trying planes-only build state" (`:982`) is logged.
3. Planes-only failure ("could not build planes-only state, trying mixed",
   `:985-986`) sets `mode = …MIXED` and retries (`:987-991`).
4. Mixed failure ("could not build state with planes, trying renderer-only",
   `:1000-1004`) sets `mode = …RENDERER_ONLY` and retries.
5. If a writeback screenshot was in flight and the renderer-only attempt failed, the
   screenshot state is cleared and the attempt is repeated once without it
   (`:1008-1014`, "could not build renderer-only …" at `:1009-1010`).
6. `assert(state)` (`:1017`); then the winning mode is logged as
   "Using %s composition" (`:1018-1019`).

Per-mode behaviour inside `drm_output_propose_state()`
(`state-propose.c:666-960`, read from source):

- `renderer_ok = (mode != DRM_OUTPUT_PROPOSE_STATE_PLANES_ONLY)` (`:681`) — in
  planes-only mode a view that cannot be placed fails the *whole* attempt (`:891-896`
  logs "placing view %p to renderer not allowed" and jumps to `err_region`).
- The proposed state starts as a duplicate of `output->state_cur` with planes
  cleared: `DRM_OUTPUT_STATE_CLEAR_PLANES` (`:686-688`).
- Tear assumption requires planes-only and `tearing_supported` (`:695-696`).
- **MIXED prelude** (`:706-743`): the renderer framebuffer of the *previous*
  repaint must already sit on the scanout plane and be of type
  `BUFFER_GBM_SURFACE` or `BUFFER_PIXMAN_DUMB` (`:710-720`, else "no previous
  renderer fb"); its size must equal the mode size (`:722-731`); it is duplicated
  into `scanout_state` with `zpos = scanout_plane->zpos_min` (`:733-736`) and logged
  (`:737-742`). Consequence inferred from these lines: **the very first repaint after
  start-up can never succeed in MIXED** — no previous renderer fb exists yet — so a
  first frame that needs planes falls straight through to RENDERER_ONLY.
- **RENDERER_ONLY returns the state without any atomic test** (`:927-930`, read from
  source: the function returns `state` directly, "no need to test").
- zpos duplicates in the proposed state are asserted against
  (`:933` → `drm_output_check_zpos_plane_states`, `:299-336`).
- PLANES_ONLY and MIXED then run one whole-state
  `drm_pending_state_test()` (`:936-941`; failure logs "atomic test not OK" and
  returns NULL, so the caller falls to the next mode, `:957-959`).
- MIXED puts the renderer `scanout_state` back into the state at the end
  (`:943-951`).

## 2. How views are walked: order and occlusion

- The walk is
  `wl_list_for_each(pnode, &output->base.paint_node_z_order_list, z_order_link)`
  (`state-propose.c:757`, read from source), logging "[view] evaluating view %p for
  output %s" per view (`:766`).
- **Order is top-to-bottom.** The z-order list is built by
  `weston_compositor_build_view_list()` (`libweston/compositor.c:2984-3011`) iterating
  `compositor->layer_list` and then `compositor->view_list`; the comment at
  `compositor.c:3509` states "layer_list is ordered from top to bottom". Views are
  appended at the list tail (`add_to_z_order_list`, `compositor.c:2860-2875`), and the
  DRM backend's own comment says "process views from top to bottom"
  (`state-propose.c:846` context). Inferred consequence: **the topmost view is placed
  first and picks the highest zpos** (see §4.3).
- Per-view skips and forced-renderer conditions, all read from source:
  - view not on this output: skipped (`:774-778`);
  - surface colour transform failed: skipped (`:781-785`);
  - **totally occluded**: `clipped_view` minus `occluded_region` is empty → skipped
    (`:788-806`, logs "[view] view %p is completely occluded");
  - forced to renderer when: more than one output in the scene (`:810-814`), no GBM
    (`:816-820`), no valid buffer (`:822-826`), solid-colour buffer — the CRTC
    background colour is used instead (`:828-837`), the surface's colour-transform
    pipeline is active (`:839-844`), **the view intersects `renderer_region`** —
    "occluded by renderer views" (`:846-855`), or enforced content protection on an
    unsecured output (`:858-866`);
  - tear control (`:868-871`).
- **Occlusion bookkeeping:** `renderer_region` accumulates the areas of views sent to
  the renderer (`:897-906`, logs "[view] view %p will be placed on the renderer");
  `occluded_region` accumulates the opaque part of every placed-or-rendered view
  (`:908-919`). The opaque part of a view is
  `clipped_view ∩ view->transform.opaque` unless the whole view is opaque
  (`weston_view_is_opaque`, `compositor.c:1762-1784`: alpha < 1.0 → never opaque;
  `surface->is_opaque` → opaque; otherwise the opaque region must cover the
  boundingbox).
- No backtracking: once a view is committed to renderer or to a plane, later (lower)
  views only see its accumulated region. A view that could have been occluded by a
  *later-decided* renderer view is still committed to its plane.

## 3. Which buffers a plane may carry

All of this is in `drm_output_find_plane_for_view()`
(`state-propose.c:435-664`), `drm_fb_get_from_paint_node()`
(`libweston/backend-drm/fb.c:683-789`) and its helpers. All read from source.

### 3.1 Buffer-type gates (`state-propose.c:459-518`)

- Invalid/absent buffer → `FB_FORMAT_INCOMPATIBLE` (`:459-463`).
- `WESTON_BUFFER_SOLID` → rejected outright (`:466-469`); solid surfaces go through
  the CRTC background colour instead (see §2).
- **`WESTON_BUFFER_SHM` → cursor plane only** (`:470-498`): requires a cursor plane
  and `!cursors_are_broken` (`:471-475`); the pixel format must be
  `DRM_FORMAT_ARGB8888` exactly — `XRGB8888` is rejected, logged "SHM buffers must be
  ARGB8888 for cursor view" (`:479-486`); size must fit `cursor_width`/`cursor_height`
  (`:488-496`); the candidate mask is then the cursor plane alone (`:498`).
  **Inferred consequence for the trial: with no cursor plane (RK3588 has none, §4.2),
  every `wl_shm` surface can never reach a plane and is always composited.** Weston
  12.0.5 has no dumb-buffer promotion path for SHM onto primary/overlay planes.
- `WESTON_BUFFER_RENDERER_OPAQUE` (the legacy `wl_drm` GBM import type) is rejected in
  RENDERER_ONLY mode (`:500-504`) but otherwise treated like a plane-capable buffer
  (§3.2).
- Everything else: candidate planes are first masked by transform support —
  `drm_paint_node_transform_supported` (`drm-internal.h:779-790`) requires a valid
  transform *and* `rotation != 0`, so identity is not a plane-supported transform —
  over all non-cursor planes (`:506-518`); an empty mask yields
  `INCOMPATIBLE_TRANSFORM`.

### 3.2 Format/modifier matching (`fb.c`)

- `drm_fb_get_from_paint_node()` (`fb.c:683-789`): content protection check
  (`:698-703`); per-buffer framebuffer cache with cached failure reasons
  (`:710-725`); GBM required (`:732-735`); `WESTON_BUFFER_DMABUF` →
  `drm_fb_get_from_dmabuf()` (`:737-741`); `WESTON_BUFFER_RENDERER_OPAQUE` →
  `gbm_bo_import(GBM_BO_IMPORT_WL_BUFFER)` (`:742-756`); **any other buffer type →
  `FAILURE_REASONS_BUFFER_TYPE`** (`:757-759`). The framebuffer's `plane_mask` is
  built over all non-cursor planes by `drm_fb_compatible_with_plane()` (`:762-776`);
  an empty mask yields `FB_FORMAT_INCOMPATIBLE`.
- `drm_fb_get_from_dmabuf()` (`fb.c:367-488`): **an explicit modifier is required** —
  `DRM_FORMAT_MOD_INVALID` is rejected (`:396-401`; the comment at `:389-395` says
  "importing a buffer to KMS requires explicit modifiers"); nonzero dmabuf attribute
  flags are rejected (`:412-413`); the import is
  `gbm_bo_import(GBM_BO_IMPORT_FD_MODIFIER, GBM_BO_USE_SCANOUT)` (`:426-427`); when
  the view is opaque the format may be substituted for its opaque variant
  (`:451-452`, opaque test computed at `:694` via `weston_view_is_opaque`); device
  min/max plane geometry bounds are applied (`:454-460`); finally
  `drmModeAddFB2WithModifiers` (`:475-480`).
- `drm_fb_compatible_with_plane()` (`fb.c:622-658`): the plane's `IN_FORMATS` blob must
  list the buffer's format **and** the buffer's modifier must be among that format's
  listed modifiers (`weston_drm_format_has_modifier`); exception — a
  `DRM_FORMAT_MOD_INVALID` buffer is accepted for every plane on the legacy wl_drm /
  Mesa path (`:633-641`). Failure is logged "no free %s planes matching format %s
  (0x%lx) modifier 0x%llx" (`:647-655`).
- **Trial consequence (inferred from these lines):** on the RK3588 the Cluster
  planes' `IN_FORMATS` lists only AFBC modifiers (no linear pair listed, see
  [rk3588-nanopc-t6.xcheck](../crates/composition-fake/tests/data/trial-scenes/rk3588-nanopc-t6.xcheck)),
  while the Esmart planes list 21 linear-only formats with modifier `0x0`. A linear
  buffer is therefore plane-eligible **only on Esmart planes** in Weston's own check —
  even though the kernel accepted linear on a Cluster plane on 2026-11-28 and fbcon
  currently scans out XR24 linear on plane 33 (both recorded in the xcheck header and
  the look note, observed 2026-12-19). `inferred`, `not measured`.

### 3.3 Transforms, scaling, crop, alpha (`state-helpers.c`)

- `drm_plane_state_coords_for_paint_node()`
  (`libweston/backend-drm/state-helpers.c:217-317`, read from source): the paint-node
  transform must map to a standard rotation (`:231` gate, same
  `drm_paint_node_transform_supported` as above; a non-zero rotation otherwise logs
  "unsuitable transform", `state-propose.c:105-109`). `dest` is the clipped bounding
  box in output coordinates; `src` comes from the output-to-buffer matrix clamped to
  the buffer bounds — so **scaling and cropping are expressed as SRC-vs-CRTC rects
  and accepted or rejected by the kernel/driver at atomic-test time, not pre-checked
  by Weston** (`:217-317`; no driver scaling-capability query anywhere in this file).
- Alpha: plane alpha is mapped from the view alpha into the plane's
  `[alpha_min, alpha_max]` range (`state-helpers.c:311-316`); a view with
  `ev->alpha != 1.0f` is skipped on planes whose `alpha_max == alpha_min`
  (`state-propose.c:588-593`). **RK3588 fact (xcheck): every plane has alpha=1
  (min=max), so any view with alpha < 1.0 can never go on a plane.**
- An in-fence buffer (`acquire_fence_fd >= 0`) aborts the whole search unless the
  candidate plane has the `IN_FENCE_FD` property (`state-propose.c:606-611`).
- Primary-plane geometry: a primary candidate additionally asserts the primary
  plane state covers the whole output (`state-propose.c:112-116` in
  `drm_output_try_paint_node_on_plane`).

## 4. Primary / overlay / cursor choice and zpos handling

### 4.1 Plane inventory order (`drm.c`)

- Planes are created in `drmModeGetPlaneResources` order (`drm.c:1215-1220`) and
  inserted into `device->plane_list` **sorted by `zpos_max` descending**, ties keeping
  creation order (`drm.c:1088-1095`, read from source).
- A plane without a `ZPOS` property gets
  `zpos_min = zpos_max = DRM_PLANE_ZPOS_INVALID_PLANE` (`0xffffffffffffffff`,
  `drm.c:1052-1060`, `drm-internal.h:72-73`). Such a plane sorts *first* but can
  never be chosen: the candidate check `plane->zpos_min >= current_lowest_zpos`
  (`state-propose.c:595-602`) skips it. If *no* plane has a ZPOS property at all,
  `drm_backend_create_faked_zpos()` (`drm.c:75-147`) invents immutable zpos values:
  primary 0, overlays 1..n, cursor last (logged at `:91-92`, `:109-112`, `:126-129`,
  `:143-146`).
- **RK3588 walk order (inferred from the sort + xcheck facts):** every plane there
  has `zpos` 0..7 (all `zpos_max = 7`), so the list keeps kernel order = ascending
  plane id: **33, 39, 45, 51, 57, 63, 69, 75**, and the first *available* eligible
  plane wins (see §4.3).

### 4.2 Per-output special planes (`drm.c`)

- `drm_output_init_planes()` (`drm.c:1949-1981`): `scanout_plane` = the first
  available PRIMARY-type plane not claimed by another output
  (`drm_output_find_special_plane`, `drm.c:1116-1161`; fatal if none); `cursor_plane`
  = first available CURSOR-type plane, **else `device->cursors_are_broken = true`**
  (`drm.c:1978`, read from source).
- Availability is `drm_plane_is_available()` (`drm.c:197-215`): not virtual,
  `state_cur->complete`, not on another output, and `possible_crtcs & (1 <<
  crtc->pipe)`. `drm_output_find_special_plane` additionally skips a plane whose
  `crtc_id` is already a *different* CRTC (`drm.c:1152-1156`).
- **RK3588 facts (xcheck + look note, observed 2026-12-19):** there is **no cursor
  plane** (probe line "cursor=-"), so `cursors_are_broken` becomes true and §3.1's
  SHM rule sends every `wl_shm` view to the renderer; plane 39 has `outputs=0x0`, so
  its `possible_crtcs` never matches CRTC 81 and it is unavailable; plane 33 is the
  only PRIMARY with a usable output and becomes `scanout_plane`.

### 4.3 The candidate walk (`state-propose.c:537-652`, read from source)

Per candidate plane in `plane_list` order:

- type rules: a CURSOR candidate requires a SHM buffer and equals
  `output->cursor_plane` (asserts, `:546-553`); a PRIMARY candidate is chosen only
  when `plane == output->scanout_plane` **and** `mode == PLANES_ONLY` **and**
  `weston_view_matches_output_entirely(view, output)` (`:554-562`; the matcher
  requires the view's bounding box to equal the output rectangle exactly,
  `compositor.c:1811-1828`); an OVERLAY candidate is **skipped** when the view matches
  the entire output, is opaque, and no view has been assigned to the scanout plane
  yet (`:563-572` — "if a view covers the entire output, put it on the scanout plane,
  not on an overlay").
- `drm_plane_is_available()` (`:577`) and not already assigned to another view
  (`:580-585`).
- plane alpha vs view alpha (`:588-593`, see §3.3).
- `plane->zpos_min >= current_lowest_zpos` → skip (`:595-602`): a plane can only be
  used below everything already placed.
- in-fence support (`:606-611`).
- MIXED-only: skip when `scanout_state->zpos >= plane->zpos_max` (`:613-624`) — the
  renderer framebuffer occupies the bottom, so overlays must sit above it.
- **zpos assignment** (`:626-629`): first placement takes `plane->zpos_max`; later
  placements take `min(current_lowest_zpos - 1, plane->zpos_max)`. `current_lowest_zpos`
  starts at `DRM_PLANE_ZPOS_INVALID_PLANE` (`:683`) and is updated to each placed
  zpos (`:887-890`). Since the walk is top-to-bottom (§2), **the topmost view gets the
  highest zpos and each lower view steps down one**. On a MIXED frame the scanout
  (renderer) fb is placed at `scanout_plane->zpos_min` (`:733-736`; same rule in
  `drm_output_render`, `drm.c:438`).
- The chosen plane is logged "plane %d picked from candidate list, type: %s"
  (`:631-633`); on success the view is committed and the walk breaks with "view %p
  has been placed to %s plane with computed zpos %u" (`:643-648`); if no plane took
  it, `PLANES_REJECTED` is recorded (`:650-651`); with no plane state at all and no
  recorded reason, `NO_PLANES_AVAILABLE` (`:654-658`).
- zpos duplicates inside the finished state are rejected by
  `drm_output_check_zpos_plane_states` (`:299-336`, called at `:933`).

**Inferred consequences for MIXED on RK3588:** in MIXED the scanout plane is already
holding the renderer fb, and PRIMARY is not a candidate (`:558-559` requires
PLANES_ONLY), so a full-output view cannot use the primary plane in MIXED; the
overlay skip rule (`:563-572`) then sends a full-output *opaque* view to the renderer,
while a full-output *non-opaque* view may still take an overlay above the renderer fb.

### 4.4 Cursor (hardware path)

- `drm_output_prepare_cursor_paint_node()` (`state-propose.c:200-288`, read from
  source): asserts `!cursors_are_broken` (`:214`); rejects cropped/scaled cursors
  (`:234-243`); copies the SHM pixels into a GBM BO or a mapped dumb buffer
  (`cursor_bo_update`, `:164-198`, "copying new content to cursor BO" at `:267`);
  rotates across a small ring of buffers (`:251-258`); forces src/dest to the cursor
  size (`:275-278`); logs "[repaint] provisionally assigned view %p to cursor"
  (`:280-281`). On a non-GBM build the stub returns NULL (`:290-296`).
- **RK3588:** no cursor plane → `cursors_are_broken` → all cursors are composited by
  the renderer (weston's software cursor), never a plane. `inferred`.

### 4.5 Underlay: not in upstream 12.0.5

`grep -r underlay libweston/backend-drm/` at commit `3d2cd99` returns **zero hits**
(grep 2026-12-19, read from source). Upstream has no underlay plane concept, no
through-hole logic, and no `bottom_region` in this area. The NXP fork adds underlay
behaviour in mixed mode (rows P1–P3, P5 of
[weston-imx-nxp-read.md](weston-imx-nxp-read.md)) — a difference to keep in mind if
the trial board runs the NXP build.

### 4.6 Final assignment loop (`state-propose.c:1021-1087`, read from source)

After the winning mode is known, `drm_assign_planes` walks the view list again:
dmabuf-feedback refresh (`:1032-1035`); per view, find the plane state holding it
(`:1058-1064`); planes hit log "[repaint] view %p on <Primary|Overlay|Cursor> plane
%lu" and call `weston_view_move_to_plane()` (`:1066-1070`); renderer-composited views
log "[repaint] view %p using renderer composition" and move to the primary plane
(`:1071-1075`); `psf_flags` get `ZERO_COPY` for plane views, 0 for cursor/renderer
(`:1077-1086`); `keep_buffer` keeps DMABUF/RENDERER_OPAQUE buffers, and SHM only when
it fits the cursor size (`:1038-1051`); the output's `cursor_view` bookkeeping is
cleared at the end (`:1095-1101`).

## 5. TEST_ONLY use

`drm_pending_state_test()` (`libweston/backend-drm/kms.c:1542-1554`, read from
source): on the atomic path it calls `drm_pending_state_apply_atomic()` with
`DRM_MODE_ATOMIC_TEST_ONLY`; on the legacy ioctls path it returns 0 unconditionally
(no test possible). Call sites, all read from source:

- **per-view, MIXED only**: `drm_output_try_paint_node_on_plane()` tests each view as
  it is placed, *unless* the mode is PLANES_ONLY — the comment at
  `state-propose.c:126-128` says "we just hope it'll work" for planes-only (one
  whole-state test covers it, §1); failure logs "atomic test failed" (`:130-132`),
  success logs "provisionally placing view %p on plane %lu" (`:136-137`).
- **whole-state**: `drm_output_propose_state()` tests the complete proposed state in
  PLANES_ONLY and MIXED (`state-propose.c:936-941`); failure ("atomic test not OK")
  discards the state and the caller falls to the next mode (`:957-959`).
- **RENDERER_ONLY**: never tested (`:927-930`).

The atomic path logs "[atomic] testing|applying output %lu (%s) state"
(`kms.c:1168-1169`); the *verdict* of a TEST_ONLY is not logged with errno by
Weston — `drm_pending_state_test` returns the code to the caller (see §4 of
[weston-plane-debug-source.md](weston-plane-debug-source.md), re-verified here).

## 6. dmabuf feedback: the scanout tranche

`dmabuf_feedback_maybe_update()` (`state-propose.c:338-433`, read from source),
called from the final loop (`:1032-1035`):

- Finds or creates a tranche for `device->drm.devnum` with
  `ZWP_LINUX_DMABUF_FEEDBACK_V1_TRANCHE_FLAGS_SCANOUT` and `SCANOUT_PREF`
  (`:354-363`; `SCANOUT_PREF = 1`, `libweston/linux-dmabuf.h:79`).
- The action is driven by the per-output failure reasons recorded during the walk
  (action map `:367-381`): `FORCE_RENDERER` or `NO_PLANES_AVAILABLE` → **remove** the
  scanout tranche; `ADD_FB_FAILED`, `FB_FORMAT_INCOMPATIBLE`, `DMABUF_MODIFIER_INVALID`,
  `GBM_BO_IMPORT_FAILED`, `GBM_BO_GET_HANDLE_FAILED` → **add** it; `NONE` → add.
  The failure-reason bits themselves are `drm-internal.h:275-289`.
- A 2-second debounce (`MAX_TIME_SECONDS = 2`, `:349`, `:404-414`) delays the resend;
  on resend it logs (`:426-427`) and calls `weston_dmabuf_feedback_send_all()`
  (`:428-429`).
- The scanout format table is built once at backend init:
  `get_scanout_formats()` (`drm.c:2020-2078`) = renderer-supported formats ∩ union of
  all non-cursor plane formats (with their modifiers), installed at `drm.c:3904-3908`.
  **Inferred consequence:** the scanout tranche tells clients only (format, modifier)
  pairs that *some plane* accepts *and* the renderer supports — on RK3588 that is
  Esmart's 21 linear formats plus whatever AFBC modifier set the Cluster planes list.
  This is exactly the signal `weston-simple-dmabuf-feedback` samples (scene E of
  [wp5-trial-scenes-source.md](wp5-trial-scenes-source.md); not installed on the T6).

## 7. What the drm-backend scope logs from this file — comparison with the plane-debug note

[weston-plane-debug-source.md](weston-plane-debug-source.md) (same commit pin) is the
log-scope note. Two checks were done here (both 2026-12-19, read from source):

1. **Every line reference of that note was re-verified at commit `3d2cd99` and all
   match** — strategy lines `state-propose.c:978/982/985/993/1000/1018-1019`; per-view
   lines `:766/775/782/801/811/581/589/596/631/644/130/136/737/741/875/889/1067-1069/1072-1073`;
   `drm.c:3741` (scope creation, "drm-backend"), `:91/109/126/143` (faked zpos),
   `:825-830` (scene-graph dump); `drm-internal.h:113-114` (the `drm_debug` macro);
   `kms.c:1004/1169/1297/1311-1317/1482/1488/1505/1543`; `compositor/main.c:76`
   (flight-recorder default scopes "log,drm-backend"), `:708-711`, `:3936-3938`
   (option table), `:3977`. **No corrections needed to that note.**
2. **Additional `drm_debug` lines in `state-propose.c` and `fb.c` that the note does
   not enumerate** (all read from source at `3d2cd99`):
   `state-propose.c:106-107` (unsuitable transform), `:229-230` / `:239-241` (cursor
   crop/scale reject), `:267` (cursor BO copy), `:280-281` (cursor provisionally
   assigned), `:426-427` (dmabuf feedback resend), `:480-482` / `:490-492` (SHM
   cursor format/size rejects), `:501-502` (RENDERER_OPAQUE in renderer-only mode),
   `:522-523` ("couldn't get FB for view: 0x%lx" — prints the recorded failure
   reasons), `:608-609` (in-fence unsupported), `:616-621` (MIXED zpos skip),
   `:713-717` / `:724-728` (MIXED prelude rejects), `:817-818` / `:823-824` /
   `:834-835` / `:841-842` / `:852-853` / `:863-864` (the six force-renderer
   reasons), `:892-894` (renderer not allowed in planes-only), `:904-905` (view to
   renderer), `:938-939` (atomic test not OK), `:1009-1010` (writeback retry);
   `fb.c:647-655` ("no free %s planes matching format … modifier …"), `:782-783`
   ("[view] view %p format: %s"), `:617-618` ([dmabuf] import test).

Enabling the scope is unchanged from §2 of that note (re-verified at `main.c:3936-3938,
3977`, read from source): `weston --debug` protocol + the `weston-debug` client
(`weston-debug drm-backend=1`), or `-l drm-backend` / flight recorder (default
scopes "log,drm-backend", `main.c:76`). Scope object created at `drm.c:3741`.

## 8. What the clients actually installed on the NanoPC-T6 give Weston

The look note's installed list (observed 2026-12-19,
[wp5-trial-nanopc-t6-look-2026-12-19.md](wp5-trial-nanopc-t6-look-2026-12-19.md)):
the only Wayland-capable binaries are **`eglgears_wayland`, `egltri_wayland`,
`es2gears_wayland`** (from mesa-utils-bin 9.0.0-2+b2), plus libwayland 1.23.1-3. No
`weston-*` client is installed. Read below is from mesa-demos 9.0.0 source
(Debian 9.0.0-2, fetched 2026-12-19 into `$CONNECTED_DEPS_DIR/mesa-demos`; all
paths below are inside that tree, read from source 2026-12-19):

- **Origins of the binaries:** `es2gears_wayland` ← `src/egl/opengles2/es2gears.c`
  (`src/egl/opengles2/meson.build:37-41`); `eglgears_wayland` ← `src/egl/opengl/eglgears.c`
  and `egltri_wayland` ← `src/egl/opengl/egltri.c` (`src/egl/opengl/meson.build:45,50`).
- **Surface:** each calls `eglutInitWindowSize(300, 300)` (`es2gears.c:539`,
  `eglgears.c:304`, `egltri.c:126`; eglut's own default is 300×300,
  `src/egl/eglut/eglut.c:39-40`). **Windowed, never fullscreen** — no fullscreen call
  exists in the three demos or in eglut (grep 2026-12-19). The Wayland path creates a
  plain `wl_surface` + `wl_egl_window` (legacy `wl_eglwindow`,
  `src/egl/eglut/eglut_wayland.c:411-437`) and libdecor for xdg shell.
- **API:** `es2gears_wayland` is GLES2 (`EGLUT_OPENGL_ES2_BIT`, `es2gears.c:540`;
  context client version 2 via `eglut.c`); `eglgears_wayland` and `egltri_wayland`
  are desktop GL via EGL.
- **Format/opaque:** the EGLConfig is chosen by `_eglutChooseConfig`
  (`eglut.c:88-125`): RGB≥1, G≥1, B≥1, depth≥1, `EGL_WINDOW_BIT`, renderable by the
  chosen API, first match. `window.opaque = !alpha_size`
  (`eglut_wayland.c:418-422`) and each frame an opaque region over the whole window is
  set when opaque, before `eglSwapBuffers` (`eglut_wayland.c:454-476`). So the
  surfaces are usually fully-opaque 300×300 windows; whether the chosen config has an
  alpha channel depends on Mesa's config list.
- **Buffer type / fourcc / modifier:** decided by Mesa's Wayland EGL platform on the
  Mali GPU (Panthor, card1 per the look note), **not visible in these sources** —
  `not measured`. Given the §3.2 rules, a linear buffer can only land on Esmart
  planes; an AFBC-modifier buffer could reach a Cluster plane.
- **Animation:** continuous redisplay; `es2gears_idle` reposts every idle and prints
  FPS every 5 s (`es2gears.c:410-439, 546`). Relevant to the trial: these demos
  repaint constantly, so every `[repaint]` log line fires per frame.
- **Re-check of the trial clients at this version:** every grep of §6 of
  [wp5-trial-scenes-source.md](wp5-trial-scenes-source.md) was re-run against this
  checkout on 2026-12-19 and **all cited line numbers match** (simple-shm.c:693/426/527;
  simple-dmabuf-egl.c:347/355/368/414-415; simple-dmabuf-feedback.c:64/1002;
  simple-egl.c:98/185/200; window.c:679/699/711/719; terminal.c:53-54). That note
  needs no correction; those clients are simply not installed on the T6.

## 9. Expected Weston placement on the RK3588 planes

Board facts used (all previously recorded, cited): planes 33/39 PRIMARY (Cluster0/1),
45/51 OVERLAY (Cluster2/3), 57/63/69/75 OVERLAY (Esmart0-3); plane 39 unreachable
(`outputs=0x0`); no cursor plane; all planes `zpos` 0..7 and `alpha` min=max=1;
Cluster `IN_FORMATS` = AFBC modifiers only (32 truncated pairs, no linear); Esmart =
21 linear-only formats (XR24, AR24, XB24, AB24, RG24, BG24, RG16, BG16, NV12, NV21,
NV16, NV61, NV20, NV24, NV42, NV30, NV15, YVYU, VYUY, YUYV, UYVY) with modifier 0x0;
output 81 = 1920×1080@60 — all from
[rk3588-nanopc-t6.xcheck](../crates/composition-fake/tests/data/trial-scenes/rk3588-nanopc-t6.xcheck)
and the look note (observed 2026-12-19). Weston's rules from §1-§7 above. **Every row
below is `inferred`; nothing here is measured.**

Assumed shell context for the scenes: desktop-shell's background surface is solid
colour → renderer via the CRTC background (§2), and panels/launchers are small AR24
surfaces (alpha may be < 1).

| Candidate scene (source: [wp5-trial-scenes-source.md](wp5-trial-scenes-source.md), adapted to `output 81`) | Client buffer facts | Expected Weston placement, RK3588 |
|---|---|---|
| Gears trio (the installed clients, §8) | 300×300 windowed EGL surface, opaque region set, fourcc/modifier per Mesa — `not measured` | Walk order 33,45,51,57,63,69,75 (39 unavailable, §4.1-4.2). 33 is PRIMARY and the view does not match the whole output → skipped (`:554-562`). Linear buffer → Cluster planes fail the modifier mask (`fb.c:622-658`) → first Esmart = **plane 57, zpos 7**, planes-only, ZERO_COPY. AFBC-modifier buffer listed on a Cluster plane → **plane 45, zpos 7**. No modifier listed anywhere → PLANES_ONLY fails → MIXED fails on the first frame (§1) → **renderer**. `inferred` |
| A: simple-shm 250×250 (not installed on T6) | `wl_shm` XRGB8888 | **Renderer, always** — SHM is cursor-only (`:470-498`) and there is no cursor plane (`drm.c:1978`); XRGB8888 would fail the ARGB8888 check anyway. `inferred` |
| B: simple-egl `-f -o` fullscreen (not installed) | opaque, output-sized EGL surface; fourcc/modifier `not measured` | If the buffer carries a Cluster-listed AFBC modifier: matches whole output, opaque, no scanout view yet → **primary 33, zpos 7**, planes-only (`:554-562`). If linear (the likely Mesa default): primary 33 fails the modifier mask; the overlay skip rule (`:563-572`) bars overlays for a whole-output opaque view; MIXED also cannot take primary (`:558-559`) → **renderer**. `inferred` |
| C: simple-dmabuf-egl `-s 256` windowed (not installed) | GBM buffer, format per client, `-g` toggles the global-alpha path | Same modifier branches as the gears row: linear → **plane 57 (first Esmart), zpos 7**; AFBC → **plane 45, zpos 7**; nothing → renderer. With `-g` (global alpha < 1) → **renderer**, because every RK3588 plane has alpha min=max (`:588-593` + xcheck). `inferred` |
| D: simple-shm + terminal (not installed) | two `wl_shm` AR24 surfaces | **Both renderer** (SHM rule, §3.1; no cursor plane). `inferred` |
| E: simple-dmabuf-feedback fullscreen, 3 s (not installed) | dmabuf, fullscreen, format chosen from the feedback tranches | Weston's own scanout tranche (§6) advertises exactly the scanout-capable (format, modifier) set, so a well-behaved client picks something placeable: modifier-matching → **primary 33, zpos 7**; linear-only client → **renderer** (B's linear branch). The demo's point is reading the tranches, so this scene also exercises §6's add/remove logs. `inferred` |
| `m1-two-layer.scene` (existing file; `output 39`, compositor= values from the M1 harness, not Weston) | synthetic; two layers, `output 39` is iMX95 numbering | On RK3588 it would need `output 81` and real client buffers; as written it is not a Weston scene. For prediction purposes its layers behave like rows B and C above once re-targeted. `inferred` |
| `ui-video-mix.scene` (synthetic; `output 39`) | fullscreen desktop layer, NV12 video layer, translucent AR24 panel, tiled modifier `0x0100000000000001` layer | Per layer, top-first: NV12 linear video → Esmart accept NV12 → **first Esmart (57), zpos ≤ 7** (below whatever took a higher zpos); translucent AR24 panel → **renderer** (plane alpha min=max, `:588-593`); modifier `0x0100000000000001` is not listed on any plane → **renderer** (`fb.c:622-658`); fullscreen desktop layer → B's branches. If the desktop lands on the renderer, the video layer then intersects `renderer_region` → force-renderer (`:846-855`) unless the video is walked first (it is above the desktop). `inferred`, `not measured` |

Two cross-cutting predictions worth carrying to the board run (`inferred`):

- The **decisive unknown for nearly every scene is the buffer modifier Mesa
  produces**. One `weston-debug drm-backend=1` frame on the board (with the
  `[view] view %p format: …` line at `fb.c:782-783` and the "no free … planes" line
  at `fb.c:647-655`) settles it per scene; that is a board-run item, not this read.
- **Any translucent surface is renderer-bound on this board** (plane alpha min=max),
  and **any `wl_shm` surface is renderer-bound** (no cursor plane). Scenes whose
  value depends on plane placement must use opaque dmabuf content with a modifier the
  Cluster/Esmart lists actually contain.

## 10. Not read / not measured

- No board access was used (host-only item); no Weston was executed; no scene file
  was created or run.
- Mesa's buffer allocation (fourcc, modifier, dmabuf vs shm) for the gears demos:
  `not measured` — decided inside Mesa/Mali at runtime.
- Kernel acceptance of the proposed atomic states (scaling factors, AFBC support on
  Esmart, plane-39 behaviour): `not measured`; Weston only sees the TEST_ONLY verdict
  code (§5).
- Weston 14.0.2 (Debian trixie) and the NXP fork's post-12.0.5 changes: not read
  here; see §0.1 and the re-read caveat there.
- The X-02/X-10/WP5-06 rows of docs/open-issues.md, tools/drm-harness, board-scenario
  scripts and fences were not touched (owned by other plans).