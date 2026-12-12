# tidss fence path on the AM62P, read from source

Scope: how the TI `tidss` DRM driver (the AM62P display controller) treats
`IN_FENCE_FD`, implicit dma-buf fences, the flip event and `OUT_FENCE_PTR`, for
the design in `docs/sync-fences.md`. Host reading only. **Nothing was measured <!-- claims-ok -->
and nothing was run on a board**, so this note makes no hardware, timing or M3
claim. It does not touch the AM62P board work.

## Pinned ref and how it was read

Mainline Linux tag `v6.12`, five whole files, one raw download each (no clone,
no repository search):

- `https://raw.githubusercontent.com/torvalds/linux/v6.12/drivers/gpu/drm/tidss/tidss_kms.c`
- `https://raw.githubusercontent.com/torvalds/linux/v6.12/drivers/gpu/drm/tidss/tidss_plane.c`
- `https://raw.githubusercontent.com/torvalds/linux/v6.12/drivers/gpu/drm/tidss/tidss_crtc.c`
- `https://raw.githubusercontent.com/torvalds/linux/v6.12/drivers/gpu/drm/tidss/tidss_drv.c`
- `https://raw.githubusercontent.com/torvalds/linux/v6.12/drivers/gpu/drm/drm_gem_atomic_helper.c`

Read 2026-11-29. Caveat on the method: the worker could not run `curl` itself,
so the files were read through a fetch agent that returned the function bodies
quoted from the tag. Line numbers are therefore not cited; functions are.
Afterwards `tidss_kms.c` alone was downloaded directly (sha256
`e32a6b7a91eb26d4736f65811be68f8268ed060a9c7d2b4888d9a3444c139c50`) and
searched: it contains no `fence`, `prepare` or `async_page_flip` and sets
`.atomic_commit = drm_atomic_helper_commit` and the custom commit tail, which
confirms the agent's report for that file. The other four files were not
re-downloaded, so re-open their URLs before relying on a detail.

Caveat on the kernel: the tag is not the kernel of any AM62P image of this
repository. A vendor (TI or Toradex) kernel may differ. Statements hold for
mainline v6.12 only; anything about another kernel is inferred.

Not fetched: `drm_atomic_helper.c`, `drm_atomic_uapi.c`, `drm_vblank.c`,
`dispc.c` (the register code). What this note says about the DRM core is
inferred and tagged so. `docs/fences/drm-core-source.md` is the place that
should settle those points from the core source.

## Recorded properties

No recorded probe exists. `docs/fences/property-presence.md` states: "AM62P
(tidss): no recorded file in `crates/composition-drm/tests/data/**`,
`docs/platform-capabilities.md` or `docs/*probe*` lists plane or CRTC properties of its DRM
device. No claim." So whether the property table of an AM62P lists
`IN_FENCE_FD` and `OUT_FENCE_PTR` was not observed.

Read from source (v6.12, tidss_drv.c:tidss_driver): `driver_features` is
`DRIVER_GEM | DRIVER_MODESET | DRIVER_ATOMIC`. Inferred: the core creates
`IN_FENCE_FD` on every plane and `OUT_FENCE_PTR` on every CRTC of an atomic
driver (same inference as `docs/fences/vc4-source.md`), so the properties
should be listed. Not observed.

## 1. Atomic helper commit, and does the core wait on in-fences?

Read from source (v6.12, tidss_kms.c:mode_config_funcs): `.atomic_commit` is
plain `drm_atomic_helper_commit`, `.fb_create` is `drm_gem_fb_create`, and
`.atomic_check` is `tidss_atomic_check`, which calls
`drm_atomic_helper_check` first.

Read from source (v6.12, tidss_kms.c:mode_config_helper_funcs): the driver
installs its own `.atomic_commit_tail = tidss_atomic_commit_tail`.

Read from source (v6.12, tidss_kms.c:tidss_atomic_commit_tail): the tail calls,
in order, `drm_atomic_helper_commit_modeset_disables`,
`drm_atomic_helper_commit_planes(..., DRM_PLANE_COMMIT_ACTIVE_ONLY)`,
`drm_atomic_helper_commit_modeset_enables`,
`drm_atomic_helper_commit_hw_done`, `drm_atomic_helper_wait_for_flip_done` and
`drm_atomic_helper_cleanup_planes`, wrapped in `tidss_runtime_get/put`. The
text `fence`, `wait_for_fences` and `prepare_planes` does not occur in
`tidss_kms.c`.

So the driver tail does not call `drm_atomic_helper_wait_for_fences` itself
(read from source). Whether the core waits before the tail is not in the
fetched files:

Inferred, from memory of the core and not from a fetched file: in
`drm_atomic_helper.c` the static `commit_tail()` wrapper calls
`drm_atomic_helper_wait_for_fences(dev, state, false)` before it dispatches to
`funcs->atomic_commit_tail`, so a driver-provided tail is still preceded by
the fence wait, and the wait covers `plane_state->fence` for every plane in
the commit. If that holds, tidss gets the in-fence wait from the core for
free. **This disagrees with the inference in `docs/fences/vc4-source.md`
question 1**, which says a replaced tail never waits. One of the two is wrong
and neither read the core. Marked not read; `docs/fences/drm-core-source.md`
or a vkms run should settle it before the engine relies on either.

Inferred: `drm_atomic_helper_commit` also runs `drm_atomic_helper_prepare_planes`
before the swap, which is what calls the plane `prepare_fb` (question 2).

## 2. prepare_fb and implicit fences

Read from source (v6.12, tidss_plane.c:tidss_plane_helper_funcs and
tidss_primary_plane_helper_funcs): neither struct sets `.prepare_fb` or
`.cleanup_fb`. They set `.atomic_check`, `.atomic_update`, `.atomic_enable`,
`.atomic_disable`, and for the primary plane also `.get_scanout_buffer`. The
file does not mention `fence` or `dma_resv`. It includes
`drm_gem_atomic_helper.h` but uses nothing from it.

Read from source (v6.12, drm_gem_atomic_helper.c:drm_gem_plane_helper_prepare_fb):
the function takes `state->fence`, and when it is already set (an explicit
fence) it collects only `DMA_RESV_USAGE_KERNEL` fences of the framebuffer's GEM
objects and chains them behind the explicit fence; when it is not set it
collects `DMA_RESV_USAGE_WRITE` fences (implicit sync) and stores the singleton
in `state->fence`. Its kernel-doc says it "is the default implementation for
GEM drivers of `drm_plane_helper_funcs.prepare_fb` if no callback is provided".

Read from source (v6.12, tidss_drv.c:tidss_driver): `DRIVER_GEM` is set, and
`DRM_GEM_DMA_DRIVER_OPS_VMAP` is used.

Inferred: because tidss sets no `prepare_fb` and has `DRIVER_GEM`, the core
falls back to `drm_gem_plane_helper_prepare_fb` in
`drm_atomic_helper_prepare_planes` (the fallback body is in
`drm_atomic_helper.c`, not fetched). Then implicit write fences of a shared
dma-buf become `plane_state->fence`, and an explicit `IN_FENCE_FD` overrides
them as the quoted function describes. For a dumb or CMA buffer with no dma-buf export the
`dma_resv` is empty and the wait is a no-op (inferred).

## 3. Flip event and OUT_FENCE_PTR

Read from source (v6.12, tidss_crtc.c:tidss_crtc_atomic_flush): when the commit
needs no modeset it writes the video port setup and plane positions, takes
`drm_crtc_vblank_get`, then under `event_lock` calls `dispc_vp_go` (sets the GO
bit) and moves `crtc->state->event` into `tcrtc->event`. It does not call
`drm_crtc_arm_vblank_event`; `arm_vblank_event` does not occur in
`tidss_crtc.c`. It warns and returns if the GO bit is still busy or if there is
no event. It reads no fence.

Read from source (v6.12, tidss_crtc.c:tidss_crtc_finish_page_flip): called from
`tidss_crtc_vblank_irq` after `drm_crtc_handle_vblank`. It first checks
`dispc_vp_go_busy`; if the GO bit is still set it returns and leaves the event
for a later interrupt. Otherwise it takes `tcrtc->event` and calls
`drm_crtc_send_vblank_event` under `event_lock`, then `drm_crtc_vblank_put`.
So the event is sent from the vblank interrupt, only after the hardware has
cleared the GO bit, meaning it has taken the new settings. The source comment
says new settings are taken at the vertical front porch and GO is cleared then,
before the vblank interrupt.

Read from source (v6.12, tidss_crtc.c:tidss_crtc_atomic_enable and
tidss_crtc_atomic_disable): on a modeset the event is sent at once by
`drm_crtc_send_vblank_event` from the enable and disable paths, not from the
interrupt. `atomic_enable` sends it right after `dispc_vp_enable`, so the first
frame's event does not wait for a vblank.

Inferred, from the core: with `OUT_FENCE_PTR` set the core attaches a fence to
the CRTC's pending event and signals it when `drm_crtc_send_vblank_event`
runs. So the out-fence would signal from `tidss_crtc_finish_page_flip` for an
ordinary flip, and at the end of `atomic_enable` / `atomic_disable` for a
modeset commit. The core code for this was not fetched.

Inferred: that point is the "latched" moment of SoW §7 (the new settings are in
use), not "released" (the previous buffer is free). The driver has no separate
signal for the old buffer.

## 4. Anything driver-specific that stops the properties working?

Read from source, in the five files, there is nothing that rejects or
bypasses either property:

- No `.atomic_check` of tidss (`tidss_atomic_check`, `tidss_plane_atomic_check`,
  `tidss_crtc_atomic_check`) reads `state->fence`, `IN_FENCE_FD` or the event.
- `tidss_kms.c` has no `async_page_flip` anywhere (read from source, v6.12,
  whole-file search), and the CRTC's `.page_flip` is `drm_atomic_helper_page_flip`
  (v6.12, tidss_crtc.c:tidss_crtc_funcs). So no async path with its own fence
  handling exists in these files.
- tidss does not create any fence-related property of its own. The plane
  properties it creates are zpos, color encoding and range, alpha and blend
  mode (v6.12, tidss_plane.c:tidss_plane_create).

Points that bear on the engine, none of them a blocker found in the source:

1. `tidss_crtc_atomic_flush` expects an event: `WARN_ON(!crtc->state->event)`
   and returns without flipping. Inferred: the core allocates an event when
   `OUT_FENCE_PTR` is set, so an out-fence request does not hurt this path;
   a non-event commit with no `OUT_FENCE_PTR` and no `PAGE_FLIP_EVENT` would hit
   the warning, which is a property of the existing design, not of fences.
2. A second commit arriving while the GO bit is still busy makes
   `atomic_flush` warn and return without writing the new state (read from
   source, `tidss_crtc_atomic_flush`). Inferred: the core's per-CRTC commit
   ordering normally prevents it, since a commit waits for the previous one's
   flip-done before its tail, but this was not read in the core.
3. The fetched files give no sign of a CRTC-less fence path. A plane update
   without a CRTC change still goes through `atomic_flush` and its event.

## Questions left not read

- Whether the core's `commit_tail()` waits on `plane_state->fence` before
  calling a driver tail (question 1). Not read; conflicts with the vc4 note.
- That `drm_atomic_helper_prepare_planes` falls back to
  `drm_gem_plane_helper_prepare_fb` for tidss (question 2). Not read; only the
  kernel-doc claim in the GEM helper file was read.
- Where the core creates and signals the out-fence (question 3). Not read
  (`drm_atomic_uapi.c`, `drm_atomic_helper.c`, `drm_vblank.c`).
- `dispc.c`: what `dispc_vp_go` and the GO-bit clearing do in hardware terms.
  Not read.
- Whether the AM62P's property table lists the two properties. No recorded
  probe exists.
- Any vendor kernel (TI, Toradex Torizon) difference from mainline v6.12. Not
  read.

## What this means for the repository

All inferred unless a line above says read from source.

1. tidss uses the standard helper commit and the standard flip event, with no
   fence-specific code, so there is nothing in the five files to make
   `IN_FENCE_FD` or `OUT_FENCE_PTR` unusable. Whether they work is decided by
   the core, which was not read here.
2. If the core wait of question 1 holds, a backend can pass `IN_FENCE_FD` and
   rely on the commit tail running after the fence. If it does not hold, the
   backend must wait in userspace as on vc4. This needs `drm-core-source.md`
   or a vkms check, not a board.
3. An out-fence on tidss would mean "new settings latched at the vblank after
   GO cleared", not "previous buffer released".
4. A check on a board belongs to the M3 plan and is not part of this note.
   Mark any claim made from this file as read from source, never as a hardware
   result.
