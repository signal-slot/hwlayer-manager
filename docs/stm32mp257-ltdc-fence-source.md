# STM32MP257 LTDC: explicit sync, implicit fences and the nonblocking commit path, read from source

Date: 2026-11-29. Nothing here is a board measurement; no board was accessed.

This note adds to [`docs/stm32mp257-ltdc-sync-source.md`](stm32mp257-ltdc-sync-source.md) (called "the sync note" below). That note read the LTDC driver and tagged the DRM-core side of fences as `inferred`. The trees are those pinned in [`docs/stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md). I do not repeat the driver rows of the sync note; I cite them.

## What is new

- The DRM-core half is now read from source, in `drm_atomic_helper.c`, `drm_atomic_uapi.c` and `drm_atomic.c`. This settles the sync note's open row 3 ("whether `drm_atomic_helper_prepare_planes` falls back to `drm_gem_plane_helper_prepare_fb`"): it does (`drm_atomic_helper.c:2759-2771`).
- The path of a `DRM_MODE_ATOMIC_NONBLOCK` commit through the helpers that `drv.c` selects, with the ordering against the LTDC `atomic_flush`.
- Where the out-fence is created and what it is tied to.
- Still not read: the LTDC and `drm_vblank.c`/`drm_gem_atomic_helper.c` parts listed under "Not read".

## Trees and provenance

| Item | Detail |
|---|---|
| Driver rows | Taken from the sync note: ST `v6.18-stm32mp` at `3056405e0479330b0889c2a971452bfd10014b70`, mainline `v6.18` at `7d0a66e4bb9081d75c82ec4957c50034cb0ea449`. I did **not** re-read `ltdc.c` or `drv.c` for this note; no clone could be made here (the clone and a `curl` of the raw files were both refused for lack of approval). Driver line numbers below are the sync note's. |
| DRM core | Read in this session from the dependency-cache directory `linux-v6.18` (`drivers/gpu/drm/drm_atomic_helper.c`, `drm_atomic_uapi.c`, `drm_atomic.c`). That directory holds only these files plus `include/drm/drm_atomic.h`, in a git repository with no commit and no refs. **The commit is not recorded**; the directory name says v6.18 and I take it as mainline v6.18 (`7d0a66e4`), but that is unverified. The core API cited here is stable across 6.6 to 6.18 in outline, but line numbers are for this copy and the ST 6.6 tree the board runs (6.6.129) was not read. |

Tags: **read from source** = read in a file in this session or in the sync note's checkouts; **inferred** = concluded from those; **not read** = needs a file I did not get.

## 1. Implicit fences: is the GEM fence waited on?

| Finding | Tag | Where |
|---|---|---|
| `drm_atomic_helper_prepare_planes` calls `funcs->prepare_fb` if the plane helper has one. Otherwise it warns if `cleanup_fb` is set, skips planes when the device lacks `DRIVER_GEM`, and calls `drm_gem_plane_helper_prepare_fb` for every plane in the state. | read from source | `drm_atomic_helper.c:2759-2771` (function at 2736) |
| The LTDC plane helper funcs have no `prepare_fb` and `cleanup_fb`. | read from source (sync note) | `ltdc.c:2144-2149` |
| `ltdc.c` includes `drm_gem_atomic_helper.h`; the driver sets `.fb_create = drm_gem_fb_create` and `drm_atomic_helper_commit`. `DRIVER_GEM` for this driver: `drv.c` was read for those hooks, the `driver_features` line was not quoted in the sync note. | read from source (hooks); `DRIVER_GEM` not read | `drv.c:38-46`; `ltdc.c:35-36` |
| So the default path is taken: each LTDC plane runs `drm_gem_plane_helper_prepare_fb` at commit time. This answers the question: **yes**, LTDC uses `drm_atomic_helper_commit` with the default plane prepare, provided `DRIVER_GEM` is set (it must be, since the driver uses GEM DMA helpers and `drm_gem_fb_create`). | read from source (core fallback) + inferred (`DRIVER_GEM` set) | as above |
| The sync note said "the implicit fence ... is not waited on by this file" and left the core fallback unverified. Its first half stands (the driver adds nothing); its conclusion that nothing waits is **superseded**: the core waits through the default `prepare_fb`. | read from source | `drm_atomic_helper.c:2759-2771` |
| What `drm_gem_plane_helper_prepare_fb` does with the fb's `dma_resv` (picks implicit fence into `plane_state->fence` unless an explicit fence is already set) is documented in `drm_atomic_uapi.c` as the intended behaviour. The function body is in `drm_gem_atomic_helper.c`, which I did not get. | documented in core comment (read); body not read | `drm_atomic_uapi.c:1149-1152` |

## 2. IN_FENCE_FD

| Finding | Tag | Where |
|---|---|---|
| Setting the property takes the fence from a sync file: `-1` means none, a second set on the same state is `-EINVAL`, a bad fd is `-EINVAL`. The result is `plane_state->fence`. This is core code; the driver has none. | read from source | `drm_atomic_uapi.c:488-497` |
| The core documents that drivers also supporting implicit fencing should call `drm_gem_plane_helper_prepare_fb` so that explicit and implicit fences follow one precedence. LTDC gets that through the default (section 1). | read from source | `drm_atomic_uapi.c:1149-1152` |
| The wait happens in `drm_atomic_helper_wait_for_fences`, which walks all new plane states, calls `dma_fence_wait` on each `fence`, then puts it. It is called in two places: before swap for a blocking commit (`pre_swap = true`, interruptible), and at the start of `commit_tail` (`false`). For a nonblocking commit only the second one runs, inside the worker. | read from source | `drm_atomic_helper.c:1757-1788`; call sites `2193-2194` and `1979` |
| Consequence for LTDC: the in-fence wait happens **before** the driver's `atomic_update`/`atomic_flush` and before `wait_for_dependencies`, so no register is written, and no shadow reload requested, until the fence has signalled. The driver is not involved. | read from source (order); inferred (no driver involvement, from the sync note's "no fence code in `ltdc.c`") | `drm_atomic_helper.c:1979-1981` |
| That IN_FENCE_FD exists as a property on LTDC planes: the property is created by the DRM core when a plane is initialised for an atomic driver (`drm_plane.c`). I did not read it. The driver has no atomic-property code for fences. | inferred; `drm_plane.c` not read | n/a |

## 3. OUT_FENCE_PTR

| Finding | Tag | Where |
|---|---|---|
| Setting the property on a CRTC validates the pointer (`put_user(-1, ...)`, so a bad pointer fails the commit) and stores it per CRTC. | read from source | `drm_atomic_uapi.c:410-419`, helpers `321-335` |
| In `prepare_signaling`, for each CRTC in the state, an event is created if `DRM_MODE_PAGE_FLIP_EVENT` is set **or** an out-fence pointer exists, and stored in `crtc_state->event`. With a pointer, a fence is made by `drm_crtc_create_fence(crtc)`, a sync file is created, and the fd number is written to user memory. The fd is installed only on success (`complete_signaling`); on failure the fd slot is -1 and the event is freed. `TEST_ONLY` returns early, so no out-fence is made. | read from source | `drm_atomic_uapi.c:1201-1263`, `1322-1345` |
| The core's own description: out-fences have no driver interface and are "represented by a `struct drm_pending_vblank_event` in `drm_crtc_state`, which is also used by the nonblocking atomic commit helpers and for the DRM event handling". | read from source (comment) | `drm_atomic_uapi.c:1168-1171` |
| So the out-fence rides on the same `crtc_state->event` that LTDC `atomic_flush` arms (`drm_crtc_arm_vblank_event` at `ltdc.c:1364`, or `drm_crtc_send_vblank_event` at `1366` when vblank is off). LTDC therefore supports OUT_FENCE_PTR with no driver code, **provided** the event carries the fence. | read from source (both halves); coupling inferred | `ltdc.c:1346-1369` (sync note) |
| Where the fence is signalled: the event send path (`drm_crtc_send_vblank_event` / `drm_send_event_helper` in `drm_vblank.c`/`drm_file.c`) signals `e->fence`. This is the assumption behind "signalled when the event is sent". I did not read those files. | **not read** (inferred from the core comment above) | n/a |

## 4. DRM_MODE_ATOMIC_NONBLOCK

| Finding | Tag | Where |
|---|---|---|
| The ioctl chooses `drm_atomic_check_only` (TEST_ONLY), `drm_atomic_nonblocking_commit` (NONBLOCK) or `drm_atomic_commit`. `PAGE_FLIP_ASYNC` is refused with `-EINVAL` when `mode_config.async_page_flip` is false. LTDC does not set it (sync note section 4), so async flips are refused. | read from source | `drm_atomic_uapi.c:1424-1431`, `1534-1544` |
| `drm_atomic_nonblocking_commit` runs a check, then calls `config->funcs->atomic_commit(dev, state, true)`. For LTDC that is `drm_atomic_helper_commit` (`drv.c:38-46`, sync note). | read from source | `drm_atomic.c:1595-1607` |
| In `drm_atomic_helper_commit`: `setup_commit(state, nonblock)`, then `prepare_planes` (the default GEM prepare of section 1), then, for blocking commits only, `wait_for_fences`. Then `swap_state`. The commit tail is queued on `system_unbound_wq` when `nonblock`, or run inline otherwise. `state->async_update` is the `PAGE_FLIP_ASYNC` path and is not reached on LTDC. | read from source | `drm_atomic_helper.c:2166-2234` |
| Back-pressure: a nonblocking commit returns `-EBUSY` if the CRTC's previous commit has not yet completed its `flip_done` ("Userspace is not allowed to get ahead of the previous commit with nonblocking ones"). So with one commit in flight per CRTC, a second `NONBLOCK` commit before the previous flip event fails with `-EBUSY`. | read from source | `drm_atomic_helper.c:2296-2318` (`stall_checks`), called from `setup_commit` at `2456` |
| The tail LTDC uses is `drm_atomic_helper_commit_tail_rpm` (ST only; mainline uses the default tail, sync note section 6). Order: modeset disables, modeset enables, `commit_planes(..., ACTIVE_ONLY)` (driver `atomic_update` for planes and `atomic_flush` for the CRTC), `fake_vblank`, `commit_hw_done`, `wait_for_vblanks`, `cleanup_planes`. | read from source | `drm_atomic_helper.c:1934-1951`; default tail `1904-1921` |
| `fake_vblank` only sends an event for CRTCs with `no_vblank` set. Whether LTDC CRTC states ever set `no_vblank` was not checked in `ltdc.c`; the sync note found `drm_vblank_init` at `ltdc.c:2785`, so this is expected to be unused. | read from source (core); LTDC `no_vblank` use not checked | `drm_atomic_helper.c:2613-2634` |
| Because the tail is the helper tail, each commit waits for `wait_for_vblanks` before `cleanup_planes`; the next commit's `stall_checks` also gates on `flip_done`. A nonblocking submitter therefore sees at most one outstanding flip per LTDC CRTC. | read from source (order); inferred (consequence) | as above |

## 5. Out-fence against the shadow reload

Combining this core order with the sync note's driver rows (all driver numbers from the sync note):

| Step | Who | Tag |
|---|---|---|
| 1. Wait for IN_FENCE_FD and implicit fences. | core, `commit_tail` (`drm_atomic_helper.c:1979`) | read from source |
| 2. Plane `atomic_update` writes layer registers and, on the per-layer-reload IP the MP25 is inferred to use, `LXRCR_VBR` into `LTDC_L1RCR` ("update plane at next vblank"). | driver, `ltdc.c:2018-2021` | read from source |
| 3. CRTC `atomic_flush` takes `drm_crtc_vblank_get` and arms the event (`drm_crtc_arm_vblank_event`). On the older IP it sets `SRCR_VBR` here. | driver, `ltdc.c:1346-1369` | read from source |
| 4. The event, and with it the out-fence, completes when `drm_crtc_handle_vblank` runs from the threaded IRQ on the line interrupt `ISR_LIF`. The register-reload interrupt `ISR_RRIF` is not tested. | driver `ltdc.c:1004-1024`; fence signalling site not read | read from source (IRQ); fence part inferred |

So the out-fence is **armed after** the reload has been requested (steps 2 and 3) and **signalled by the line interrupt, not by the reload-done interrupt**. Whether the line interrupt falls before or after the actual reload latch depends on `LTDC_LIPCR` (not seen in anything read, sync note row 26). Two consequences, both **inferred**:

- The out-fence says "the vblank event for this commit fired", which the core defines as scanout of the new buffers. For LTDC it is not tied to the reload being visible in the hardware. If the line interrupt sits before the latch, the fence can signal while the old frame is still being scanned, one frame early. This would not change the order of fence signals relative to each other.
- A buffer-release scheme that treats the out-fence as "the previous buffer is free" is only as exact as that line position. The backend should not treat it as a hardware reload-done signal.

Edge cases from the sync note, which change when the out-fence signals: with the CRTC off, `drm_crtc_vblank_get` fails and the event (and out-fence) is sent at once (`ltdc.c:1363-1366`); on disable, a pending event is sent immediately (`1337-1343`).

## 6. What it means for the backend (SoW §5.4)

| Question | Answer | Tag |
|---|---|---|
| Implicit dma-buf fences waited on? | Yes, through the core's default `drm_gem_plane_helper_prepare_fb`. | read from source (core) |
| IN_FENCE_FD supported? | Yes in the core; the wait is the core's, before any register write. | read from source (set and wait); property creation not read |
| OUT_FENCE_PTR supported? | Yes in the core, riding on the flip event. | read from source; fence signalling site not read |
| NONBLOCK? | Supported through `drm_atomic_helper_commit`; one commit in flight per CRTC, `-EBUSY` otherwise. | read from source |
| Async page flip? | Refused. | read from source |
| Exactness of out-fence timing | Line-interrupt based; position unknown. | inferred |

None of this is measured. A board check would be: a nonblocking commit with `OUT_FENCE_PTR` and a second nonblocking commit before the first event (expect `-EBUSY`), and the time of fence signal against `LTDC_LIPCR`. Neither was run.

## Not read

- `drm_vblank.c`, `drm_file.c`, `drm_gem_atomic_helper.c`, `drm_plane.c`, `drm_crtc.c`, `drm_fence`-related code: the event/fence signal site, the body of `drm_gem_plane_helper_prepare_fb`, and the creation of the IN_FENCE_FD and OUT_FENCE_PTR properties. They are not in the local copy and no clone was possible.
- `ltdc.c` and `drv.c` were not re-read; driver numbers rely on the sync note. `DRIVER_GEM` in `drv.c` was not quoted.
- ST `v6.6-stm32mp` (the board's kernel family) core and driver code.
