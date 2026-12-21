# Weston 14.0.2 `state-propose.c`: delta from 12.0.5

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Delta to [weston-12.0.5-state-propose-source.md](weston-12.0.5-state-propose-source.md).
It covers only what changed in plane assignment between upstream **12.0.5**
(commit `3d2cd9978c68`) and upstream **14.0.2** (commit `015b3b4d4c05`), read on
2026-12-20 from a shallow fetch of both tags of
`https://gitlab.freedesktop.org/wayland/weston` (tags `12.0.5` and `14.0.2`).
Host-only; no board access. The NXP `+imx` patches are out of scope (see
[weston-imx-nxp-read.md](weston-imx-nxp-read.md)).

Why it matters: the OK3572-C runs upstream 14.0.2
(`wp5-compositor-scout-ok3572-2026-12-19.md`,
observed 2026-12-19), and the Armadillo-X2 runs the NXP fork 14.0.2+imx-3
(`wp5-compositor-scout-x2-2026-12-19.md`).

## 0. Method and tags

Command: `git diff 12.0.5 14.0.2 -- libweston/backend-drm/state-propose.c`
(read from source, 2026-12-20). Of the helpers it calls, only those named below
were diffed (`drm.c`, `kms.c`, `fb.c`); nothing else in Weston was read.
All paths are relative to the Weston root and all line numbers are 14.0.2.

- `read from source`: quoted or paraphrased from the 14.0.2 files.
- `inferred`: a prediction built on source facts plus recorded board facts.

## 1. Changes in `state-propose.c`, one by one

| # | Function (14.0.2 line) | What changes | Area | Tag |
|---|---|---|---|---|
| 1 | new `drm_mixed_mode_check_underlay` (`state-propose.c:67`) | Returns true only in MIXED mode when the primary's zpos is `>=` the given zpos; i.e. "this zpos is below the primary". It replaces the inline check in 12.0.5. | zpos | read from source |
| 2 | `drm_output_find_plane_for_view` (`:392-398`, `:410`) | Takes `current_lowest_zpos_overlay`, `current_lowest_zpos_underlay` and `need_underlay` instead of one `current_lowest_zpos`; the working value is the underlay one when `need_underlay`. | zpos | read from source |
| 3 | same (`:426-429`) | New early filter: in RENDERER_ONLY mode every view not on the compositor cursor layer returns NULL without a failure reason. | renderer fallback, cursor | read from source |
| 4 | same, candidate loop (`:506`, `:515-516`) | Per plane, `mm_has_underlay` is computed from `plane->zpos_max` against the primary's zpos. | zpos | read from source |
| 5 | same, overlay case (`:541-544`) | A plane that lies below the primary (`mm_has_underlay`) is skipped for any view that is not opaque (alpha views never go on an underlay). | plane rejection | read from source |
| 6 | same (`:569-581`) | "Pre-judge": if the next zpos would be below the primary, the search switches to `current_lowest_zpos_underlay`. | zpos | read from source |
| 7 | same (`:601-611`) | Replaces 12.0.5's reject "primary's zpos higher than plane's maximum" (a `continue` that dropped every plane at or below the primary in MIXED mode). Now such a plane is rejected only when `!b->has_underlay`; otherwise it stays a candidate. | plane rejection, zpos | read from source |
| 8 | same (`:629-633`) | If the chosen plane's zpos is below the primary, `pnode->need_hole = true` (a hole is needed in the primary for that view). | zpos | read from source |
| 9 | `drm_output_propose_state` (`:676`, `:735`) | Two cursors of lowest zpos. Underlay starts at the primary's zpos (`zpos_min`) in MIXED mode. | zpos | read from source |
| 10 | same (`:764`, `:771`) | The "view not on our output" skip becomes `assert(ev->output_mask & ...)`. The "only views exclusively on our output may get a plane" rule (`force_renderer` for multi-output views) is removed. | plane rejection | read from source |
| 11 | same (`:837-847`) | A view that overlaps the renderer region is no longer always forced to the renderer. With `b->has_underlay` it gets `need_underlay = true` and is searched below the primary. Without it, `force_renderer` as in 12.0.5. | renderer fallback | read from source |
| 12 | same (`:882-906`) | After a plane is chosen, an underlay choice updates the underlay zpos, otherwise the overlay zpos. A view placed on an underlay plane is also added to `renderer_region`, as if it were composited. | zpos, renderer fallback | read from source |
| 13 | `drm_assign_planes` (`:1065-1085`) | Per-paint-node: `weston_paint_node_move_to_plane`, `pnode->psf_flags`, and `need_hole = false` for renderer views. Plane type names now come from `drm_output_get_plane_type_name`. Zero-copy feedback kinds are the same as 12.0.5. | bookkeeping | read from source |
| 14 | same (`:1028`) | `assert(ev->output_mask ...)` replaces the skip. | bookkeeping | read from source |
| 15 | cursor: `drm_output_prepare_cursor_paint_node` (`:173-225`) | The cursor upload (`cursor_bo_update`, `needs_update`, the `current_cursor` rotation) is removed from the propose step. The tested fb is always `gbm_cursor_fb[0]`. The `src`/`dest` mangling to cursor size and the cropping/scaling reject are unchanged. | cursor | read from source |
| 16 | `dmabuf_feedback_maybe_update` (`:384`) | `weston_dmabuf_feedback_send_all` gets the compositor as first argument. No change in which tranche is sent. | format/modifier (none) | read from source |

Unchanged in `state-propose.c` (read from source, absent from the diff): the
three modes and their order PLANES_ONLY, then MIXED, then RENDERER_ONLY
(`drm_assign_planes`, `:965-1020`); the buffer-type gates (solid, SHM, dmabuf
checks); the view walk from top to bottom with the occlusion regions; the
content-protection force-renderer; the in-fence reject; the primary-plane
rule "view matches the entire output, opaque, no scanout view yet, continue"
(`:537-541`); the use of `plane->zpos_min >= current_lowest_zpos` as a reject.

## 2. Changed helpers that the diff calls

| Helper (14.0.2 line) | Change | Area | Tag |
|---|---|---|---|
| `drm.c:1357-1377` (plane scan in the plane-creation function, run once per device) | A plane gets `is_underlay = true` when its `zpos_max` is lower than the primary's `zpos_min`; the backend then has `has_underlay = true`. Afterwards, if `!b->format->opaque_substitute`, a warning is logged and `has_underlay` is reset to false. `b->has_underlay` starts false (`drm.c:3999`). | zpos, plane rejection | read from source |
| `drm.c:646`, `:722-747` | `cursor_bo_update` now lives here and runs at state-apply time: if the cursor plane has damage, the `current_cursor` index rotates, the BO is rewritten and the state's fb is swapped from fb 0 to the chosen one. | cursor | read from source |
| `fb.c:616`, `:639-646` | `drm_fb_compatible_with_plane` takes the view; its log line reads "not assigning view %p on %s, plane %d (format ... with modifier ...) not supported". The match logic itself is not in the diff. | format/modifier | read from source |
| `fb.c:375-398` (`drm_fb_get_from_dmabuf`) | `dmabuf->attributes.modifier` replaces `modifier[0]` (one modifier per buffer, not per plane). The `HAVE_GBM_FD_IMPORT` guard and the fallback `return NULL` are removed. The rule "`DRM_FORMAT_MOD_INVALID` is refused" (FB_FORMAT_INCOMPATIBLE) is kept. | format/modifier | read from source |
| `fb.c` `drm_fb_get_from_bo` | `HAVE_GBM_MODIFIERS` guard removed: GBM modifiers are always used, no `DRM_FORMAT_MOD_INVALID` fallback. | format/modifier | read from source |
| `kms.c` | Diff of the file filtered for underlay, zpos, cursor, format and modifier terms: no underlay, cursor-fb, zpos or format-check hit. | n/a | read from source (negative grep, 2026-12-20) |
| `modes.c` | Large rewrite, but it concerns output *mode* (resolution/refresh) selection and is not called by `state-propose.c`. It does not alter the propose order. Not read. | mode order (none) | inferred |

## 3. Which claims of the 12.0.5 note still hold

Sections refer to [weston-12.0.5-state-propose-source.md](weston-12.0.5-state-propose-source.md).

- **§1 modes and order**: holds (PLANES_ONLY, MIXED, RENDERER_ONLY), plus one
  new effect: RENDERER_ONLY now refuses every non-cursor view up front
  (row 3). Read from source.
- **§2 view walk and occlusion**: holds, except an overlap with the renderer
  region now sends the view to an underlay when one exists (row 11), and the
  multi-output exclusion is gone (row 10). Read from source.
- **§3.1 buffer-type gates, §3.3 transforms/scale/alpha** (`state-helpers.c`,
  only 9 lines changed in the whole file): hold. `state-helpers.c` itself was
  not read. Inferred.
- **§3.2 format and modifier matching**: holds in logic; only the log text and
  the single-modifier field differ (§2). Read from source.
- **§4.3 candidate walk**: holds with rows 5-8 added. The 12.0.5 line
  numbers (`:537-652`) no longer apply.
- **§4.4 cursor**: the hardware-cursor path still needs an SHM buffer, a cursor
  size no larger than the device cursor, no scaling or crop; the plane test uses
  `gbm_cursor_fb[0]` (row 15). Read from source.
- **§4.5 "Underlay: not in upstream 12.0.5"**: true for 12.0.5, **no longer
  true for 14.0.2**. Upstream 14.0.2 has underlay planes (rows 1, 5-9, 11-12).
  Read from source.
- **§5 TEST_ONLY use, §6 dmabuf feedback tranche**: not touched by the diff
  other than row 16. Read from source.
- **§4.6 final loop** line numbers (`:1021-1087`) move to `:1021-1087` (same span, renamed fields)
  with the pnode renames (row 13); behaviour holds.
- **§7 logs**: the debug strings changed in rows 6, 7, 11, 12 (new
  `[plane] could not use overlay planes, attempting to find underlay plane`,
  `... hole on primary plane will not work`, `next overlay zpos to use ..., next
  underlay zpos to use ...`, `view %p will be placed on the renderer`). A
  parser keyed to the 12.0.5 text for "occluded by renderer views" and "next zpos
  to use" will miss those lines. Read from source.

## 4. What the OK3572-C trial should expect

Board facts from the scout (observed 2026-12-19): upstream Weston 14.0.2,
RK3572 with VOP2, only the shell desktop shown.

1. **Underlay is gated twice.** It needs a plane whose `zpos_max` is below
   the primary's `zpos_min` (`drm.c:1362-1367`) and a backend format with an
   `opaque_substitute` (`drm.c:1371`). On VOP2 the planes' zpos ranges come
   from the board's recorded plane probe; if none lies below the primary's
   minimum, the 14.0.2 behaviour equals 12.0.5's for scenes with a view over a
   renderer view. Inferred; the default output format's `opaque_substitute`
   was not read, so the trial should look for the warning
   "Unable to use hardware underlay planes" in the Weston log.
2. **Mixed-mode scenes with a plane-eligible view under a renderer view**
   (the stacked-scene cases): without underlay, the lower view goes to the
   renderer as before; with it, it may sit on a plane with `need_hole`.
   advise has no hole concept, so a difference here is expected and is
   reported, not graded. Inferred.
3. **A fullscreen opaque client** still takes the primary plane directly in
   PLANES_ONLY (view-matches-output rule unchanged). Read from source.
4. **Alpha views** are never put on a plane below the primary (row 5).
5. **Cursor**: kernel TEST_ONLY of Weston's cursor uses fb 0 at propose time;
   an SHM cursor is promoted as before. Read from source.
6. **Log parsing**: use the 14.0.2 strings (§3 last bullet); Weston prints
   the debug scope only with `--debug` or `WESTON_DEBUG` (not checked on the
   board, see the scout). A multi-output scene no longer gets a forced
   renderer fallback in this function. Inferred.
7. **Unread**: the exact `drm.c` plane zpos setup for the RK3572 and
   the buffers Mesa gives clients are in other notes; this note does not
   predict per-scene placement.
