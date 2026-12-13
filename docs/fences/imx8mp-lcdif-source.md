# i.MX8MP LCDIF fence path, read from source

Date: 2026-11-29. Companion to `docs/imx8mp-lcdif-source.md` (SoW §5.3), which
holds the instances, planes, formats and vblank rows and its own kernel
version; those rows are not repeated here. Input to `docs/sync-fences.md`
§3.2 and §7. **No claim here comes from a board run, a host run or a vkms
run.** No device was used. Rows say what the code does, not what a running
i.MX8M Plus does.

**Scope.** This page reads mainline `lcdif_kms.c` and `lcdif_drv.c` at
`v7.0`. The Armadillo X2's own kernel (Atmark 6.12) uses NXP's downstream
`imx-lcdifv3-crtc` driver (imx-drm) instead, so the rows below describe
mainline only and are not a description of the X2 board (`read from source`;
see the section "i.MX8MP LCDIFv3, Atmark tree (Armadillo X2)" in
[`release-fence-pending-window-drivers.md`](release-fence-pending-window-drivers.md)).

Tags: `read from source` (the cited file and function say it) or `inferred`
(a conclusion drawn from what was read).

## Tree read

| Tree | Ref | Commit | Read |
|---|---|---|---|
| mainline Linux (`torvalds/linux`) | tag `v7.0` | `3131ff5a117498bb4b9db3a238bb311cbf8383ce` (from `git ls-remote`, `refs/tags/v7.0`) | `drivers/gpu/drm/mxsfb/lcdif_kms.c`, `lcdif_drv.c`; `drivers/gpu/drm/drm_atomic_helper.c`, `drm_gem_atomic_helper.c`, `drm_atomic_uapi.c`, `drm_mode_config.c`, `drm_plane.c`, `drm_crtc.c`, `drm_vblank.c`, `drm_file.c` |

Limits of this read:

- The files were fetched raw at the tag through a text fetch tool that gives
  no line numbers. Citations are therefore `file:function`, not line numbers.
- `lcdif_kms.c` at `v7.0` was afterwards re-read verbatim (full file, raw
  fetch) and agrees with every `lcdif_kms.c` row below. `lcdif_drv.c` and
  the DRM core files were read through a fetch agent's excerpts, not
  verbatim by the author of this note.
- The older doc read a later mainline commit (its own "Trees" table). Here
  the tag is `v7.0`. The LCDIF files were not compared between the two, so
  that they agree is `inferred`, not read.
- The vendor tree (`linux-imx`) was not read for this note. Nothing here
  applies to a vendor BSP kernel; its LCDIF driver may differ (open).
- `drm_atomic_helper_commit_planes` internals, `drm_gem_framebuffer_helper.c`
  (`drm_gem_fb_create`) and `drm_atomic_state_helper.c` were not read. The
  tails of `drm_atomic_uapi.c` (`prepare_signaling`, `complete_signaling`)
  and `drm_vblank.c` were seen only in summary and are marked below.

## 1. Does the driver use `drm_atomic_helper_commit` and the fence wait?

| Fact | Where (tag `v7.0`) | Tag |
|---|---|---|
| The mode-config funcs set `.fb_create = drm_gem_fb_create`, `.atomic_check = drm_atomic_helper_check`, `.atomic_commit = drm_atomic_helper_commit` | `lcdif_drv.c:lcdif_mode_config_funcs` | read from source |
| The mode-config helper funcs set `.atomic_commit_tail = drm_atomic_helper_commit_tail_rpm` (no driver-specific tail) | `lcdif_drv.c:lcdif_mode_config_helpers` | read from source |
| `lcdif_load` assigns both structs to `drm->mode_config.funcs` and `.helper_private` | `lcdif_drv.c:lcdif_load` | read from source |
| The driver features are `DRIVER_GEM`, `DRIVER_MODESET` and `DRIVER_ATOMIC`; no `DRIVER_SYNCOBJ` | `lcdif_drv.c:lcdif_driver` | read from source |
| `drm_atomic_helper_commit` calls `drm_atomic_helper_prepare_planes` and, in a blocking commit, `drm_atomic_helper_wait_for_fences(dev, state, true)` before `drm_atomic_helper_swap_state` | `drm_atomic_helper.c:drm_atomic_helper_commit` | read from source |
| In a nonblocking commit that wait is skipped there; the state is swapped and the work is queued, and the worker's `commit_tail` calls `drm_atomic_helper_wait_for_fences(dev, state, false)` before `atomic_commit_tail` | `drm_atomic_helper.c:drm_atomic_helper_commit`, `commit_tail`, `commit_work` | read from source |
| `drm_atomic_helper_wait_for_fences` does `dma_fence_wait(new_plane_state->fence, ...)` for each plane state that has a fence, then drops the fence; a non-zero wait result is returned | `drm_atomic_helper.c:drm_atomic_helper_wait_for_fences` | read from source |
| The plane's `fence` is filled from `IN_FENCE_FD`: `drm_atomic_plane_set_property` stores `sync_file_get_fence(val)` in `state->fence`, returns `-EINVAL` if a fence is already set or the fd is not a sync file, and ignores `-1` | `drm_atomic_uapi.c:drm_atomic_plane_set_property` | read from source |
| The driver has no `atomic_async_update` in its plane helper funcs (they hold only `.atomic_check` and `.atomic_update`), so the `state->async_update` branch of `drm_atomic_helper_commit`, which skips the fence wait, is not offered by this driver | `lcdif_kms.c:lcdif_plane_primary_helper_funcs` | read from source |
| So an `IN_FENCE_FD` set on the LCDIF primary plane is waited for by the DRM core in the commit path, before `atomic_flush` and `atomic_update` touch the hardware. The wait is the core's, not the driver's | the rows above | inferred |
| For a fence that signals with an error: `drm_atomic_helper_wait_for_fences` checks only the return of `dma_fence_wait` (the wait result), not the fence's own error status. Whether an errored fence is shown is not decided in this function | `drm_atomic_helper.c:drm_atomic_helper_wait_for_fences` | read from source (the code path); the consequence for scanout is inferred |

## 2. Implicit dma-buf fences: `drm_gem_plane_helper_prepare_fb`

| Fact | Where (tag `v7.0`) | Tag |
|---|---|---|
| The LCDIF plane helper funcs set no `.prepare_fb` and no `.cleanup_fb` | `lcdif_kms.c:lcdif_plane_primary_helper_funcs` | read from source |
| `lcdif_kms.c` includes `<drm/drm_gem_atomic_helper.h>`, but no function in the two LCDIF files named `prepare_fb`, `fence` or `drm_gem_plane_helper_prepare_fb` | `lcdif_kms.c`, `lcdif_drv.c` (whole-file search of the text fetched) | read from source |
| The DRM core supplies the default: when a plane has no `funcs->prepare_fb`, `drm_atomic_helper_prepare_planes` calls `drm_gem_plane_helper_prepare_fb` for a `DRIVER_GEM` device | `drm_atomic_helper.c:drm_atomic_helper_prepare_planes` | read from source |
| `drm_gem_plane_helper_prepare_fb` collects fences from the framebuffer's GEM `resv` (`dma_resv_get_singleton`) and stores the result in `state->fence`. If `state->fence` is already set (from `IN_FENCE_FD`), only `DMA_RESV_USAGE_KERNEL` fences are chained in; otherwise `DMA_RESV_USAGE_WRITE` fences are used. Its comment says explicit fencing overrules implicit fencing | `drm_gem_atomic_helper.c:drm_gem_plane_helper_prepare_fb` | read from source |
| LCDIF is a `DRIVER_GEM` device, so it gets implicit dma-buf fences through the core default, with no LCDIF code involved | the rows above | inferred |
| Whether a buffer imported through `fb_create = drm_gem_fb_create` carries a `resv` with real producer fences depends on the exporter, not on this driver | n/a | inferred (open; `drm_gem_framebuffer_helper.c` not read) |

## 3. Who creates `IN_FENCE_FD` and `OUT_FENCE_PTR`

| Fact | Where (tag `v7.0`) | Tag |
|---|---|---|
| The DRM core creates both properties once per device: `IN_FENCE_FD` (signed range -1 to `INT_MAX`, atomic) and `OUT_FENCE_PTR` (range 0 to `U64_MAX`, atomic) | `drm_mode_config.c:drm_mode_create_standard_properties` | read from source |
| Every plane initialised through `__drm_universal_plane_init` on a `DRIVER_ATOMIC` device gets `IN_FENCE_FD` (default -1) attached, next to `FB_ID` and `CRTC_ID` | `drm_plane.c:__drm_universal_plane_init` | read from source |
| Every CRTC initialised through `__drm_crtc_init_with_planes` on a `DRIVER_ATOMIC` device gets `OUT_FENCE_PTR` (default 0) attached, next to `ACTIVE` and `MODE_ID`; the CRTC also gets a fence context and timeline name there | `drm_crtc.c:__drm_crtc_init_with_planes` | read from source |
| LCDIF calls `drm_universal_plane_init` for its one primary plane and `drm_crtc_init_with_planes` for its CRTC, and has `DRIVER_ATOMIC`. It adds no fence property itself; its only `drm_plane_create_*` call is `drm_plane_create_color_properties` | `lcdif_kms.c:lcdif_kms_init`; `lcdif_drv.c:lcdif_driver` | read from source |
| So the LCDIF primary plane lists `IN_FENCE_FD` and the LCDIF CRTC lists `OUT_FENCE_PTR` by construction, as for every atomic driver, not by a driver choice | the rows above | inferred |
| Setting `OUT_FENCE_PTR` writes `-1` to the user pointer with `put_user` and records the pointer for the CRTC; a null pointer is ignored | `drm_atomic_uapi.c:drm_atomic_crtc_set_property` | read from source |
| Allocating the out-fence fd and the `sync_file` (`prepare_signaling`, `setup_out_fence`) and installing the fd on success (`complete_signaling`) | `drm_atomic_uapi.c` | read from source, but from a summary of the file tail, not verbatim; re-read before relying on it |
| Whether a given board's running kernel lists these two properties is a probe question (WP0), not answered by source | n/a | inferred (open) |

## 4. Event and out-fence timing relative to the fence wait

Order inside one commit, from the core and the driver:

| Step | Where (tag `v7.0`) | Tag |
|---|---|---|
| 1. `prepare_planes` (implicit fences added to `state->fence`) | `drm_atomic_helper.c:drm_atomic_helper_commit` | read from source |
| 2. Blocking: `wait_for_fences(pre_swap = true)`, then `swap_state`, then `commit_tail` inline. Nonblocking: `swap_state`, `queue_work`; the worker runs `wait_for_fences(false)` first | `drm_atomic_helper.c:drm_atomic_helper_commit`, `commit_tail` | read from source |
| 3. `drm_atomic_helper_commit_tail_rpm`: `commit_modeset_disables`, `commit_modeset_enables`, `commit_planes` with `DRM_PLANE_COMMIT_ACTIVE_ONLY`, `fake_vblank`, `commit_hw_done`, `wait_for_vblanks`, `cleanup_planes` | `drm_atomic_helper.c:drm_atomic_helper_commit_tail_rpm` | read from source |
| 4. `lcdif_crtc_atomic_flush` sets `CTRLDESCL0_5_SHADOW_LOAD_EN`, takes `crtc->state->event`, then under `event_lock` arms it with `drm_crtc_arm_vblank_event` if `drm_crtc_vblank_get` returns 0, else sends it at once with `drm_crtc_send_vblank_event` | `lcdif_kms.c:lcdif_crtc_atomic_flush` | read from source |
| 5. The IRQ handler calls `drm_crtc_handle_vblank` on `VS_BLANK` only when `SHADOW_LOAD_EN` has been cleared by the hardware; that delivers the armed event | `lcdif_drv.c:lcdif_irq_handler` | read from source |
| `drm_atomic_helper_fake_vblank` sends the event only for CRTCs with `no_vblank` set; the flush hook above consumes the event itself | `drm_atomic_helper.c:drm_atomic_helper_fake_vblank`; `lcdif_kms.c:lcdif_crtc_atomic_flush` | read from source (helper and flush); that LCDIF leaves `no_vblank` unset is inferred (the field was not searched for) |
| On CRTC disable, `lcdif_crtc_atomic_disable` sends any pending event at once with `drm_crtc_send_vblank_event` | `lcdif_kms.c:lcdif_crtc_atomic_disable` | read from source |
| The out-fence is signalled in the same locked call that queues the flip event: `drm_send_event_helper` completes `e->completion`, signals `e->fence` (with the vblank timestamp on the vblank path), then queues the event and wakes pollers | `drm_file.c:drm_send_event_helper`; `drm_vblank.c:send_vblank_event` | read from source (`drm_vblank.c` part from a partly summarised file) |

Conclusions:

- The fence wait is before the hardware write, and the event is after it:
  the wait is in `commit_tail` (or the blocking path), and the event is armed
  in `atomic_flush`, which runs inside `atomic_commit_tail`. An unsignalled
  `IN_FENCE_FD` therefore delays both the register write and the event.
  `inferred` from the rows above.
- With `NONBLOCK`, the ioctl returns at once and the event comes only after
  the fence signals, the flush runs, and the next `VS_BLANK` is seen with the
  shadow bit cleared. This matches the `latch_timeout` caveat of
  `docs/sync-fences.md` §3.2. `inferred`.
- The `OUT_FENCE_PTR` fence signals together with the flip event, at the
  vblank that follows the flush, so it is a per-commit completion and not an
  earlier "scanout started" signal. `inferred` from the rows above.
- A CRTC that is off (so `drm_crtc_vblank_get` fails) gets its event at once
  in the flush, and, by the same call, its out-fence at once. `inferred`.

## Answers, in one line each

1. `drm_atomic_helper_commit`, hence `drm_atomic_helper_wait_for_fences`: yes
   (`lcdif_drv.c:lcdif_mode_config_funcs`). `IN_FENCE_FD` is honoured by the
   core's wait. read from source (wiring), inferred (consequence).
2. `drm_gem_plane_helper_prepare_fb`: not called by the driver; the core
   calls it as the default `prepare_fb` of a GEM driver. read from source.
3. Properties: created and attached by the DRM core for every atomic plane
   and CRTC; LCDIF adds none. read from source.
4. Event versus wait: wait first (in the commit path), then `atomic_flush`
   arms the event, which is delivered at the next vblank after the shadow
   load. read from source (order), inferred (delay consequences).

## Open questions

- Do the LCDIF files at the commit the older doc read differ from `v7.0` in
  the fence-relevant parts? (Expected not; not compared.)
- Does the vendor BSP LCDIF driver behave the same? Not read.
- What does `drm_atomic_helper_commit_planes` do with a plane whose update
  is skipped (`ACTIVE_ONLY`)? Not read; matters only if a fenced plane sits
  on an inactive CRTC.
- Errored fences: where does the kernel decide not to show the frame, if
  anywhere? Not found in the files read.
