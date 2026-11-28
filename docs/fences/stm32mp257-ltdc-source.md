# STM32 LTDC fence path (STM32MP257), read from source

Scope: how the upstream STM32 LTDC DRM driver treats `IN_FENCE_FD`,
`OUT_FENCE_PTR` and implicit dma-buf sync, for the design in
`docs/sync-fences.md`. Host reading only. Nothing here was run on a board, so
it makes no M1 to M3 claim, and it says nothing about the vendor (ST) kernel
that a board may run.

## Pinned ref and what was fetched

Read from source (mainline v6.12, `drivers/gpu/drm/stm/`), tag
`https://github.com/torvalds/linux/tree/v6.12`. Files were fetched one at a
time by raw per-file URL of the form
`https://raw.githubusercontent.com/torvalds/linux/v6.12/<path>`. No tree was
cloned and no other file was fetched.

| File | Result |
| --- | --- |
| `drivers/gpu/drm/stm/ltdc.c` | fetched; the first ~39.9k of ~63k characters were returned verbatim by the fetch tool, the rest only as a tool-written summary |
| `drivers/gpu/drm/stm/ltdc.h` | fetched, whole |
| `drivers/gpu/drm/stm/drv.c` | fetched, whole |
| `drivers/gpu/drm/drm_atomic_uapi.c` | not fetched: HTTP 429 from raw.githubusercontent.com |
| `drivers/gpu/drm/drm_gem_atomic_helper.c` | not fetched: not attempted after the 429, then HTTP 403 from the git.kernel.org mirror |

Statements about the DRM core below are therefore not read from the core
files. Where one is needed it is marked inferred.

Whether a recorded probe of the property list exists for the STM32MP257 is
stated in `docs/fences/property-presence.md`; it is not restated here.

## Answers

### 1. Commit path: does the core wait on plane in-fences?

Read from source (mainline v6.12, `drivers/gpu/drm/stm/drv.c`):
`drv_mode_config_funcs` sets `.atomic_check = drm_atomic_helper_check` and
`.atomic_commit = drm_atomic_helper_commit`. There is no
`.atomic_commit_tail` and no `mode_config.helper_private`, so the driver uses
the stock helper commit and the default commit tail.

Read from source (mainline v6.12, `drivers/gpu/drm/stm/ltdc.c`): the word
"fence" and `drm_atomic_helper_wait_for_fences` do not occur in the driver
files read (summary part of `ltdc.c` only; `drv.c` and `ltdc.h` read whole).

Inferred: the stock `drm_atomic_helper_commit` waits on `plane_state->fence`
before programming hardware, so an in-fence given to this driver is waited on
by the core. The fetch of `drm_atomic_helper.c` was not in the file list, so
this is not read from source here. Whether a non-blocking commit waits in the
caller or in a worker is not determined from the fetched files.

### 2. prepare_fb hook or the default GEM helper?

Read from source (mainline v6.12, `drivers/gpu/drm/stm/ltdc.c`): the plane
helper struct `ltdc_plane_helper_funcs` has `.atomic_check`, `.atomic_update`
and `.atomic_disable`. It has no `.prepare_fb` and no `.cleanup_fb`. The
call `drm_gem_plane_helper_prepare_fb` does not appear (tool summary of the
unfetched-verbatim part of the file; the verbatim part has no such entry
either).

Inferred: with no `.prepare_fb` the driver adds no implicit dma-buf fence
itself. Whether the core or the plane init path installs
`drm_gem_plane_helper_prepare_fb` by default is not determined from the
fetched files, because `drm_gem_atomic_helper.c` was not fetched. Read from
source (mainline v6.12, `drivers/gpu/drm/stm/drv.c`): the driver uses
`drm_gem_fb_create` and `DRM_GEM_DMA_DRIVER_OPS_WITH_DUMB_CREATE`, so
framebuffers are GEM DMA objects; that is what the GEM helper acts on.

What `drm_gem_plane_helper_prepare_fb` does with an existing `state->fence`:
not determined from the fetched files.

### 3. Who sends the flip-done event that signals the CRTC out-fence?

Read from source (mainline v6.12, `ltdc.c`, `ltdc_crtc_atomic_flush`): the
function takes `crtc->state->event`, clears it, and under `ddev->event_lock`
calls `drm_crtc_arm_vblank_event(crtc, event)` if `drm_crtc_vblank_get(crtc)`
returns 0, else `drm_crtc_send_vblank_event(crtc, event)`.

Read from source (mainline v6.12, `ltdc.c`, `ltdc_irq` and
`ltdc_irq_thread`): `ltdc_irq` reads `LTDC_ISR`, writes `LTDC_ICR`, stores
`irq_status` and returns `IRQ_WAKE_THREAD`; `ltdc_irq_thread` calls
`drm_crtc_handle_vblank(crtc)` on the line interrupt `ISR_LIF`. That call
completes an armed event, so the event is sent from the threaded IRQ handler
at the line interrupt.

Read from source (mainline v6.12, `ltdc.c`, `ltdc_crtc_atomic_flush`): in
the non-shadow-register case it sets `SRCR_VBR` ("update planes at next
vblank") before arming the event. `ltdc_crtc_enable_vblank` enables `IER_LIE`
only when the CRTC state is enabled and otherwise returns `-EPERM`
(tool summary, not verbatim); if vblank cannot be taken the event goes out
immediately through `drm_crtc_send_vblank_event`.

Inferred: the core ties the `OUT_FENCE_PTR` fence to the CRTC's pending
event, so the out-fence signals when this event is sent. That link lives in
`drm_atomic_uapi.c` / `drm_atomic_helper.c`, which were not fetched.

### 4. Does anything make IN_FENCE_FD or OUT_FENCE_PTR absent?

Read from source (mainline v6.12, `ltdc.c`, `drv.c`): neither file creates,
removes or masks `IN_FENCE_FD` or `OUT_FENCE_PTR`. Among `drm_plane_create_*`
calls the driver makes only color, zpos, immutable zpos, rotation and alpha
(tool summary of `ltdc.c`). `drv.c` sets `DRIVER_ATOMIC` in `driver_features`.

Inferred: both properties are created by the core for atomic drivers, so
nothing in the STM driver files makes them absent. This is not read from
`drm_atomic_uapi.c` or `drm_mode_config.c` here, and the exact rule for
`IN_FENCE_FD` (per plane) and `OUT_FENCE_PTR` (per CRTC) is not determined
from the fetched files. Whether a running STM32MP257 exposes them is a
question for a probe, not this reading; see `docs/fences/property-presence.md`.

### 5. Any LTDC-specific fence or timeout handling?

Read from source (mainline v6.12, `ltdc.h`): no fence or event field; the
related members are `irq_status`, `plane_reg_shadow`, `suspend_state` and
the caps `crc`, `dynamic_zorder`, `plane_rotation`.

Read from source (mainline v6.12, `drv.c`): no fence text at all.

Read from source (mainline v6.12, `ltdc.c`): no `dma_fence` use and no fence
timeout in the verbatim part; the tool summary of the rest reports none
either. Not determined from the fetched files for the unreturned verbatim
part of `ltdc.c`, which a direct read would settle with
`grep -n 'fence\|timeout' ltdc.c`.

## Summary for the design

- Inferred: the driver relies entirely on the DRM core for in-fence waits
  and, if present, implicit sync; it adds nothing of its own.
- Read from source (mainline v6.12, `ltdc.c`): the flip event is armed in
  `ltdc_crtc_atomic_flush` and completed at the line interrupt.
- Not determined from the fetched files: default `prepare_fb`, exact core
  wiring of `IN_FENCE_FD` / `OUT_FENCE_PTR`. Fetching
  `drm_atomic_uapi.c` and `drm_gem_atomic_helper.c` at v6.12 (other items
  already cover the core) would settle them.
