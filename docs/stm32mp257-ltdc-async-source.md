# STM32MP257 LTDC: async plane updates, page flip and nonblocking commit, read from source

Status: **read from source, 2026-11-29.** No board was accessed. Nothing here is measured.

## Source

Mainline `torvalds/linux`, tag `v6.18`, commit `7d0a66e4bb9081d75c82ec4957c50034cb0ea449`. Files fetched with curl from `raw.githubusercontent.com` at that commit: `drivers/gpu/drm/stm/ltdc.c` (2113 lines) and `drivers/gpu/drm/stm/drv.c`. Line numbers below are for those files. The ST tree and the DRM core were not read in this note. The DRM core side (event arming, `flip_done`) is in [stm32mp257-ltdc-vblank-source.md](stm32mp257-ltdc-vblank-source.md) and the fence side in [stm32mp257-ltdc-fence-source.md](stm32mp257-ltdc-fence-source.md).

Tags: `read from source` = in the code at the commit above. `inferred` = reasoned from that code plus knowledge of the DRM core, which was not read here.

## 1. Async plane updates

| Question | Answer | Tag |
|---|---|---|
| Do the planes implement `atomic_async_check` / `atomic_async_update`? | No. `ltdc_plane_helper_funcs` sets only `.atomic_check`, `.atomic_update` and `.atomic_disable` (`ltdc.c:1561-1565`). A grep for `async` over `ltdc.c` and `drv.c` finds no hit. | read from source |
| Does the CRTC implement async hooks? | No. `ltdc_crtc_helper_funcs` (`ltdc.c:1118`) has `atomic_flush` (`:1122`) and `atomic_disable` (`:1124`), no async hook. | read from source |
| Which plane entry points do legacy calls use? | `.update_plane = drm_atomic_helper_update_plane`, `.disable_plane = drm_atomic_helper_disable_plane` (`ltdc.c:1553-1554`). | read from source |
| Consequence | An async page flip (`DRM_MODE_PAGE_FLIP_ASYNC`) cannot take the fast async path for these planes. The core would reject it or fall back to a normal commit; which one is core behaviour not read here. The engine must not depend on async (tearing) updates. | inferred |
| Is there a driver `atomic_commit_tail`? | No. `drv_mode_config_funcs` sets `.atomic_check = drm_atomic_helper_check` and `.atomic_commit = drm_atomic_helper_commit` (`drv.c:39-40`). `drv.c` has no `commit_tail` hook, so the core's default tail runs. | read from source |

## 2. Page flip and event delivery

| Step | Where | Tag |
|---|---|---|
| Plane registers are written in `ltdc_plane_atomic_update` (`ltdc.c:1264`) and `ltdc_plane_atomic_disable` (`:1510`), before the CRTC flush. | `ltdc.c` | register writes: read from source. Call order: inferred from the core's commit_planes |
| `ltdc_crtc_atomic_flush` (`ltdc.c:1038`) takes `crtc->state->event` (`:1043`). If set, it clears it (`:1054`) and under `event_lock` calls `drm_crtc_vblank_get`. On success it arms the event with `drm_crtc_arm_vblank_event`, otherwise it sends it at once with `drm_crtc_send_vblank_event` (`:1056-1061`). | `ltdc.c` | read from source |
| Vblank enable sets only `IER_LIE` (line interrupt) and returns `-EPERM` if the CRTC is not enabled (`ltdc.c:1128-1141`). | `ltdc.c` | read from source |
| `ltdc_irq_thread` (`ltdc.c:708`) calls `drm_crtc_handle_vblank` when `ISR_LIF` is set (`:713-716`). The armed event is sent from there. Error flags only increment counters (`:724-730`). | `ltdc.c` | read from source (event send inside the core: inferred, see the vblank note) |
| The line interrupt position is `LTDC_LIPCR = accum_act_h + 1` (`ltdc.c:1005`). | `ltdc.c` | read from source |
| `IER_RRIE` / `ISR_RRIF` (register reload interrupt) are defined (`ltdc.c:172`, `:182`) and appear otherwise only in `IER_MASK` (`:175`). The driver never waits for a reload-done signal. | `ltdc.c` | read from source |

## 3. Shadow-register reload

The path depends on `caps.plane_reg_shadow`, set by hardware version: `false` for the older versions (`ltdc.c:1831`, `:1849`), `true` for `HWVER_40100` and `HWVER_40101` (`:1855-1867`). Which version the STM32MP257 reports was not read here. The vblank note records MP25 as the shadow class, so the MP257 mapping is `inferred` from that note.

| Class | Reload write | Timing | Tag |
|---|---|---|---|
| `plane_reg_shadow == false` | `ltdc_crtc_atomic_flush` sets `SRCR_VBR` (`ltdc.c:1050-1051`). `SRCR_VBR` is also set after enable (`:791-792`). `SRCR_IMR` only in `ltdc_crtc_atomic_disable` (`:816-817`). | VBR at vblank, IMR immediate | read from source |
| `plane_reg_shadow == true` | Each plane writes `LTDC_L1RCR + lofs` with mask `LXRCR_IMR \| LXRCR_VBR \| LXRCR_GRMSK` and value `LXRCR_VBR` (`ltdc.c:1484-1486` in update, `:1525-1527` in disable). `atomic_flush` writes no reload bit. | at vblank | read from source |
| Bit definitions | `SRCR_IMR` `:160`, `SRCR_VBR` `:161`, `LXRCR_IMR` `:231`, `LXRCR_VBR` `:232`, `LXRCR_GRMSK` `:233`. | | read from source |

Not stated in the driver: at which line the VBR reload latches relative to the line interrupt at `LIPCR`, and what `GRMSK` does. Both are hardware facts for the reference manual, which was not read.

## 4. What this means for commit pacing

1. Every commit is an ordinary atomic commit. No async fast path exists, so pacing is one commit per completed flip event. Tag: read from source (no async hooks, event armed in `atomic_flush`).
2. On the shadow class each plane arms its own reload and the event is armed at flush. An event therefore reports "a line interrupt occurred after arming", not "the reload happened". An engine that releases the previous buffer on the event could, in the worst case, release one that is still scanned out for one more frame if the latch follows the line interrupt. This is the open point of the vblank note. Tag: inferred, not measured.
3. If vblank enable fails (`-EPERM`, CRTC off), `atomic_flush` sends the event at once (`ltdc.c:1056-1060`). A commit on a disabled CRTC completes without waiting a frame. Tag: read from source.
4. A second commit submitted while one is pending is serialised by the core (it waits for the previous `hw_done`). The driver adds nothing. Tag: inferred (core not read here).
5. OUT_FENCE signalling is not covered here; see the fence note linked above.

## 5. Not covered

DRM core behaviour for async flags, ST-tree differences, RM0457 latch timing, any measurement on the board.
