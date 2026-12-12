# RK3588 VOP2 fence path, read from source

Scope: how the Rockchip VOP2 DRM driver treats plane in-fences, implicit
sync, the vblank event and `OUT_FENCE_PTR`, for the design in
`docs/sync-fences.md`. Host reading only. Nothing here was run on a board, so
it makes no M1 to M3 claim.

## Pinned ref and files read

Read from source (v6.12), whole files from mainline Linux tag v6.12, by raw
URL, nothing else fetched:

- `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` (`https://raw.githubusercontent.com/torvalds/linux/v6.12/drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`)
- `drivers/gpu/drm/rockchip/rockchip_drm_drv.c` (same URL form)
- `drivers/gpu/drm/rockchip/rockchip_drm_fb.c` (same URL form)
- `drivers/gpu/drm/drm_gem_atomic_helper.c` (same URL form)

Line numbers below are v6.12 of those files, abbreviated `vop2.c`, `drv.c`,
`fb.c` and `gem_helper.c`.

Kernel caveat: the recorded RK3588 probe is from kernel
`6.18.55-current-rockchip64`, not v6.12. Statements about that kernel from this
v6.12 read hold only as inferred.

Not read: the DRM core (`drm_atomic_helper.c`, `drm_atomic_uapi.c`). Claims
about it are inferred from helper names.

## Recorded probe

Observed 2026-11-27 (recorded probe): `crates/composition-drm/tests/data/rk3588/props-2026-11-27.txt`
(header `# kernel: 6.18.55-current-rockchip64`, `FriendlyElec NanoPC-T6 (RK3588, VOP2, driver rockchip)`)
lists `IN_FENCE_FD (id 18)` on the planes and `OUT_FENCE_PTR (id 19)` on the
CRTCs. `docs/fences/property-presence.md` rows for RK3588 give 8/8 planes
(ids 33 39 45 51 57 63 69 75) and 2/2 CRTCs (ids 81 82), observed 2026-11-27
(recorded probe), and again observed 2026-11-28 (recorded probe) in
`verify-probe-2026-11-28.txt`.

## 1. Atomic helper fence wait?

Read from source (v6.12): yes, through the default helpers.

- `fb.c:72-76` `rockchip_drm_mode_config_funcs` sets
  `.atomic_check = drm_atomic_helper_check` and
  `.atomic_commit = drm_atomic_helper_commit`.
- `fb.c:27-29` `rockchip_mode_config_helpers` sets
  `.atomic_commit_tail = drm_atomic_helper_commit_tail_rpm`, installed at
  `fb.c:92` (`helper_private`), called from `drv.c:174`.
- `wait_for_fences` does not appear in `vop2.c`, `drv.c` or `fb.c`.

Inferred: `drm_atomic_helper_commit_tail_rpm` is the stock tail and, like
`drm_atomic_helper_commit_tail`, calls `drm_atomic_helper_wait_for_fences`
before programming planes. VOP2 has no custom tail that would skip it, unlike
vc4. Not determined from the files read: the body of the tail, since
`drm_atomic_helper.c` was not fetched.

Inferred: `vop2_plane_helper_funcs` (`vop2.c:1443-1447`) has only
`atomic_check`, `atomic_update` and `atomic_disable`; none of the VOP2
functions read `plane_state->fence` (`fence` does not occur in the three
Rockchip files read), so the wait is entirely the core's.

## 2. Does `prepare_fb` attach implicit fences?

Read from source (v6.12): VOP2 sets no `.prepare_fb` and no `.cleanup_fb`
(`vop2.c:1443-1447`).

Read from source (v6.12): `gem_helper.c:132-133` says
`drm_gem_plane_helper_prepare_fb` "is the default implementation for GEM
drivers of `drm_plane_helper_funcs.prepare_fb` if no callback is provided".
The function (`gem_helper.c:135-198`) takes `state->fence`, and adds the
`dma_resv` fences of each framebuffer GEM object with
`dma_resv_get_singleton` (`:170`). It uses `DMA_RESV_USAGE_WRITE` when no
explicit fence is set and only `DMA_RESV_USAGE_KERNEL` when one is set
(`:159`, comment `:141-158`), chaining the two with `dma_fence_chain_init`
(`:182`). So an explicit `IN_FENCE_FD` overrules implicit sync.

Inferred: the default is applied by `drm_atomic_helper_prepare_planes` in the
core (not read), and Rockchip framebuffers are GEM-backed
(`fb.c:47` `drm_gem_fb_init_with_funcs`, `drm_gem_fb_destroy` at `fb.c:22`), so
VOP2 gets implicit sync by default and an explicit fence replaces it.

## 3. `IN_FENCE_FD` on planes and `OUT_FENCE_PTR` on CRTCs?

Not found in the files read: none of the four files creates either property
(no `fence` property code in `vop2.c`, `drv.c`, `fb.c`).

Inferred: DRM core creates `IN_FENCE_FD` on every plane and `OUT_FENCE_PTR`
on every CRTC of an atomic driver (`drm_mode_config` setup in the core, not
read). This agrees with the recorded probe above, observed 2026-11-27
(recorded probe), on kernel 6.18.55, which is not v6.12.

## 4. When is the vblank event or out-fence signalled?

Read from source (v6.12):

- `vop2.c:2487-2505` `vop2_crtc_atomic_flush` calls `vop2_cfg_done(vp)`
  (`:2494`; helper at `:300`), then under `event_lock` moves
  `crtc->state->event` to `vp->event`, takes `drm_crtc_vblank_get` (`:2499`).
  It does not call `drm_crtc_arm_vblank_event`; the event is stored by hand.
- `vop2.c:2567` `vop2_isr`: on `VP_INT_FS_FIELD` (`:2595`) it calls
  `drm_crtc_handle_vblank` (`:2596`). If `vp->event` is set and the
  `RK3568_REG_CFG_DONE` bit of that video port is clear (`:2599-2601`), it
  calls `drm_crtc_send_vblank_event(crtc, vp->event)` (`:2602`), clears
  `vp->event` and calls `drm_crtc_vblank_put` (`:2604`).
  So the event is sent at the first frame-start interrupt after the hardware
  has taken the register update (config-done latched).
- Disabled-CRTC case: `vop2.c:1045-1050` sends `crtc->state->event`
  immediately from the disable path.
- Nothing in these paths looks at a fence.

Inferred: the core attaches the `OUT_FENCE_PTR` out-fence to the CRTC's event
and signals it when that event is sent, so on VOP2 the out-fence signals at
`vop2.c:2602`. That is "latched" (register update taken at frame start), not
"released" (previous buffer free). Not determined from the files read: the
exact core call that signals it.

## What this means for the repository

All inferred unless a line above says read from source.

1. VOP2 uses the default atomic commit and a stock tail, so the core can wait
   for `IN_FENCE_FD` before scanout, unlike vc4. Not verified: tail body not
   read, no vkms or board check.
2. An explicit `IN_FENCE_FD` suppresses the implicit fence; the engine need not
   avoid setting both.
3. The out-fence signals at the vblank event after config-done, matching a
   "latched" event only.
4. Nothing here is a hardware or measured result. A check that the wait really <!-- claims-ok -->
   happens belongs to a board plan.
