# vc4 fence path on BCM2711 and BCM2712, read from source

Scope: how the vc4 DRM driver treats `IN_FENCE_FD`, implicit sync, the flip
event and `OUT_FENCE_PTR`, for the design in `docs/sync-fences.md`. Host
reading only. Nothing here was run on a board, so it makes no M1 to M3 claim.

## Pinned refs

Read from source (2026-11-28), whole files `vc4_kms.c`, `vc4_plane.c`,
`vc4_crtc.c` under `drivers/gpu/drm/vc4/`. These are the two refs already used
by `docs/vc4-mainline-source.md`.

| Tree | Commit |
| --- | --- |
| raspberrypi/linux rpi-6.18.y | 16ae2649dcfadf9d81445b1177a3191efa3cb82e |
| mainline Linux v6.18 | 7d0a66e4bb9081d75c82ec4957c50034cb0ea449 |

URL form: `https://raw.githubusercontent.com/raspberrypi/linux/16ae2649dcfadf9d81445b1177a3191efa3cb82e/drivers/gpu/drm/vc4/<file>`
and `https://raw.githubusercontent.com/torvalds/linux/7d0a66e4bb9081d75c82ec4957c50034cb0ea449/drivers/gpu/drm/vc4/<file>`.

Line numbers below are rpi-6.18.y 16ae2649dcfa. Mainline v6.18 has the same
functions at other lines and the same behaviour in every point below.

Caveat on the kernel: the recorded kernels are not the pinned tree. The
BCM2711 topology was recorded on `6.12.47+rpt-rpi-v8` and the BCM2712 one on
`6.18.50+rpt-rpi-2712`. The pin is 6.18, so statements about BCM2711 hold for
the running 6.12 kernel only as inferred.

Not fetched in 2026-11-28: the DRM core (`drm_atomic_helper.c`,
`drm_gem_atomic_helper.c`, `drm_atomic_uapi.c`). It was read on 2026-12-19 in
[`vc4-infence-board-kernels.md`](vc4-infence-board-kernels.md) (trees
`rpi-6.12.y`, `rpi-6.18.y`, mainline `v6.18`); questions 1 and 2 below are
corrected from that re-read.

## Recorded properties

Observed 2026-11-27 (recorded topology) in
`crates/composition-drm/tests/data/bcm2711/props-2026-11-27.txt`: kernel line
`# kernel: 6.12.47+rpt-rpi-v8`, board line `BCM2711, vc4 driver, HVS5`. Six
CRTCs each list `OUT_FENCE_PTR (id 19): range 0..=18446744073709551615 [atomic] = 0`,
and every plane lists
`IN_FENCE_FD (id 18): signed range -1..=2147483647 [atomic] = 18446744073709551615`.

Observed 2026-11-27 (recorded topology) in
`crates/composition-drm/tests/data/bcm2712/props-2026-11-27.txt`: kernel line
`# kernel: 6.18.50+rpt-rpi-2712`, `Raspberry Pi 5 Model B Rev 1.1 (BCM2712, vc4 driver, HVS6)`.
It carries the same `OUT_FENCE_PTR (id 19)` on its CRTCs and the same
`IN_FENCE_FD (id 18)` on its planes.

These properties are created by the DRM core for any atomic driver. Their
presence says nothing about whether vc4 honours them (inferred).

## Generation mapping

Read from source (2026-11-28): `docs/vc4-mainline-source.md` line 47 maps
BCM2711 to `VC4_GEN_5` and BCM2712 to `VC4_GEN_6_C` / `VC4_GEN_6_D`. The
driver selects plane helpers on that value, see question 2.

## 1. Atomic helper fence wait or its own?

Read from source (2026-11-28): neither `drm_atomic_helper_wait_for_fences` nor
a seqno wait appears in the atomic path. `vc4_kms.c:vc4_atomic_commit_tail`
(rpi 16ae2649dcfa, line 422) is a custom commit tail. Its body calls, in order,
`drm_atomic_helper_commit_modeset_disables`,
`drm_atomic_helper_commit_planes(..., DRM_PLANE_COMMIT_ACTIVE_ONLY)`,
`drm_atomic_helper_commit_modeset_enables`, `drm_atomic_helper_fake_vblank`,
`drm_atomic_helper_commit_hw_done`, `drm_atomic_helper_wait_for_flip_done`
and `drm_atomic_helper_cleanup_planes` (lines 493 to 530). The string
`wait_for_fences` occurs zero times in `vc4_kms.c` in both pinned trees.
`vc4_mode_config_helpers` (line 1158) installs this function as
`.atomic_commit_tail`, and `vc4_mode_funcs` / `vc5_mode_funcs` use plain
`drm_atomic_helper_commit` (lines 1165, 1171).

The only wait on earlier work in the tail is
`vc4_atomic_commit_tail` waiting on `drm_crtc_commit_wait(pending_commit)` per
HVS FIFO (line 467): it orders commits on the same channel and is not a
dma-fence wait.

Correction, 2026-12-19: the earlier reading of this question inferred that a
driver-owned tail never waits for `plane_state->fence`. That inference was
wrong. Read from source (re-read page
[`vc4-infence-board-kernels.md`](vc4-infence-board-kernels.md), trees
`raspberrypi/linux` `rpi-6.12.y` and `rpi-6.18.y` and mainline `v6.18`, see its
pin table): the core's `commit_tail()` calls
`drm_atomic_helper_wait_for_fences(dev, state, false)` before it chooses the
driver's `atomic_commit_tail` (`drm_atomic_helper.c` 1845 / 2053 / 1979 for
6.12 / 6.18 / mainline), and a blocking `drm_atomic_helper_commit` calls it
earlier with `true` (2060 / 2268 / 2194). The helper does
`dma_fence_wait(new_plane_state->fence, ...)` per plane. So on vc4 the
`IN_FENCE_FD` is waited for by the DRM core before `vc4_atomic_commit_tail`
programs the HVS; for a nonblocking commit the wait runs in the commit worker.
The statement "the commit tail does not wait for it" does not hold. The
`vc4_kms.c` facts above (no `wait_for_fences` call in vc4's own tail) are
unchanged and still read from source.

Tag for the boards: the board kernels (6.12.47 and 6.18.50 point releases) were
not the trees read, so the statement about them is inferred from the branch
read. No board run has yet shown it. Still not read: atomic commits carrying
the async flag, and the core's async-commit helper.

Consequence for the engine design (inferred, from the re-read): a successful
commit with `IN_FENCE_FD` on vc4 means the core waited for the fence before
scan-out programming. The earlier advice that the backend must wait in
userspace, or mark vc4 as "in-fence not honoured", does not follow from source
and is withdrawn. Whether a real v3d job fence is honoured end to end is a
board question (plan #469 v3d runs).

## 2. Does `prepare_fb` do implicit sync?

Read from source (2026-11-28): depends on generation.

- `vc4_plane.c:vc4_prepare_fb` (line 2715) calls
  `drm_gem_plane_helper_prepare_fb(plane, state)` then `vc4_bo_inc_usecnt`.
  It is wired as `.prepare_fb` only in `vc4_plane_helper_funcs` (line 2745),
  which is used when `vc4->gen < VC4_GEN_5` (`vc4_plane_init`, line 2848, helper choice at line 2887).
- `vc5_plane_helper_funcs` (line 2754) has no `.prepare_fb` and no
  `.cleanup_fb`. It is used for `gen >= VC4_GEN_5`, so both BCM2711 and
  BCM2712. Same in mainline v6.18 (`vc4_plane.c` lines 2418 and 2427).

So on the two Raspberry Pi boards the vc4 code itself installs no
`prepare_fb` for these planes. Correction, 2026-12-19: that does not mean no
implicit fence is collected. Read from source (re-read page
[`vc4-infence-board-kernels.md`](vc4-infence-board-kernels.md), answer 2, same
trees as in question 1): `drm_atomic_helper_prepare_planes` falls back to
`drm_gem_plane_helper_prepare_fb` for a `DRIVER_GEM` device when the plane has
no `.prepare_fb` (`drm_atomic_helper.c` 2619 to 2631 / 2827 to 2839 / 2759 to
2771 for 6.12 / 6.18 / mainline). That helper copies the `DMA_RESV_USAGE_WRITE`
fences of the GEM object into `state->fence` when no explicit fence is set,
and with an explicit `IN_FENCE_FD` it takes only kernel-usage fences and chains
them with the explicit one (`drm_gem_atomic_helper.c` 135 / 136 / 136). The
wait of question 1 then waits for it. So the implicit write fence is waited
for on vc4, and an explicit fence overrides the implicit write fences. For the
boards this is inferred from the branch read; whether v3d puts its job fence in
the BO's `dma_resv` as a write fence, and whether a PRIME-imported BO shares
that `resv`, is not settled by this page (re-read page, answer 2.4 and 4.2).
`drm_gem_fb_create` is the BCM2711/BCM2712 `fb_create` (`vc5_mode_funcs`,
line 1172 of `vc4_kms.c`), which does not change this.

## 3. Does an in-fence delay the flip event?

Read from source (2026-11-28), for the atomic path: the flip event is sent
from `vc4_crtc.c:vc4_crtc_handle_page_flip` (line 844), when the HVS display
list in use (`current_dlist`) equals the one this commit wrote, and from
`vc4_crtc_send_vblank` (line 625) for the disabled-CRTC case. Neither looks at
a fence.

Inferred from question 1 as corrected: the core waits for the in-fence before
the tail runs, so nothing is written to the HVS for that commit and no flip
event is sent until the fence signals (the re-read page, answer 3, says the
same, with the worker blocked and later commits on the CRTC queued behind it).
An unsignalled in-fence therefore delays the event, which matches what
`docs/sync-fences.md` assumes. This replaces an earlier inference of the
opposite; no board run has checked it.

`OUT_FENCE_PTR` (inferred, core): the core creates the out-fence per CRTC and
signals it when the CRTC's event is sent, so on vc4 it signals from
`vc4_crtc_handle_page_flip`. It reports "latched", not "released", which
matches the separate-events wish of SoW §7 only partly.

## 4. NONBLOCK and async page flips

Read from source (2026-11-28):

- `vc4_kms.c:vc4_atomic_commit_setup` (line 545) sets
  `state->legacy_cursor_update = false`, so the core's cursor fast path that
  would complete `commit->flip_done` early is off unless `firmware_kms`.
  NONBLOCK commits take the normal path: the tail runs on a workqueue, and
  commits on one FIFO serialise through `pending_commit`.
- `vc4_kms_load` (line 1175) sets `dev->mode_config.async_page_flip = true` (line 1215).
  `vc4_crtc.c:vc4_page_flip` (line 1114) routes `DRM_MODE_PAGE_FLIP_ASYNC` to
  `vc4_async_page_flip` (gen 4) or `vc5_async_page_flip` (gen 5 and up), else
  `drm_atomic_helper_page_flip`. Both async paths end in
  `vc4_async_page_flip_common` and `vc4_async_set_fence_cb` (line 986).
- `vc4_async_set_fence_cb` does implicit sync by hand: it reads
  `dma_resv_get_singleton(dma_bo->base.resv, DMA_RESV_USAGE_READ, &fence)` and
  completes the flip from a `dma_fence_add_callback`, or at once if there is no
  fence or it is signalled. This applies to the legacy flip ioctl with
  ASYNC on BCM2711 and BCM2712 too, so async legacy flips do wait for the
  buffer's resv fences, but they do not look at `IN_FENCE_FD`: that property
  exists only on atomic.
- Atomic async updates use `vc4_plane_atomic_async_check` (line 2667) and
  `vc4_plane_atomic_async_update` (line 2593). The check returns `-EINVAL`
  unless only `pos0`, `pos2` and `ptr0` words of the display list (and the
  LBM word) changed, so any other change falls back to a sync update.
  Nothing in either function reads `state->fence`.
- `vc4_async_page_flip_common` calls `WARN_ON(drm_crtc_vblank_get(crtc) != 0)`
  and the comment at line 1040 calls the whole async path a hand-made
  prepare_fb/cleanup_fb awaiting generic async page flip.

Inferred: the engine must not combine `IN_FENCE_FD` with the async flag and
expect a wait: an atomic commit with the async flag was not traced (re-read
page, answer 1.8). Legacy async flips wait for the resv fences by their own
callback, as above.

## What this means for the repository

Tags as marked.

1. In-fences on BCM2711 and BCM2712: read from source (rpi-6.12.y, rpi-6.18.y,
   mainline v6.18), the DRM core waits for `IN_FENCE_FD` before vc4's tail
   programs the HVS; the board kernels are inferred from that. No userspace
   wait is needed for this, and the earlier advice to add one is withdrawn.
2. Implicit write fences of the BO are collected by the core's fallback
   `prepare_fb` (read from source, same trees). Whether v3d attaches its job
   fence to the shared BO is a v3d question, see `v3d-source.md`.
3. Whether `OUT_FENCE_PTR` signals at the event or earlier needs core source
   not read here; it is inferred in question 3.
4. A hardware check of questions 1 to 3 belongs to a board run, not to this
   host reading. Mark any claim made from this file as read from source or
   inferred, never as a hardware result. Nothing here is an M1 to M3 claim.
