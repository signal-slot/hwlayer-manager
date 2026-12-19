# RK3588 VOP2 in-fence and implicit-fence wait, read at v6.18

Scope: how an `IN_FENCE_FD` on a plane, and the implicit `dma_resv` fences of
the buffer, are waited for before the Rockchip VOP2 scans out a new buffer.
This re-reads `docs/fences/rk3588-vop2-source.md` (pinned at v6.12) at the
kernel line the NanoPC-T6 runs (6.18.55, see
`docs/fences/panthor-producer-nanopc-t6-2026-12-15.md`). Host-only source
reading. No board was touched and nothing was run.

This page is portability evidence only. It makes no M1 to M3 claim.

## Pinned ref and files read

Read from source (v6.18): whole files from mainline Linux tag v6.18, fetched
one by one from `https://raw.githubusercontent.com/torvalds/linux/v6.18/<path>`:

- `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` (`vop2.c` below)
- `drivers/gpu/drm/rockchip/rockchip_drm_drv.c` (`drv.c`)
- `drivers/gpu/drm/rockchip/rockchip_drm_fb.c` (`fb.c`)
- `drivers/gpu/drm/drm_atomic_helper.c` (`helper.c`)
- `drivers/gpu/drm/drm_gem_atomic_helper.c` (`gem_helper.c`)

Kernel caveat: the board runs 6.18.55, a stable release of the 6.18 line. v6.18
is the tag, not 6.18.55. Anything said about 6.18.55 from this reading is
inferred (stable point releases rarely touch these paths, not checked).
The `-current-rockchip64` build may also carry vendor patches; not read.

## 1. IN_FENCE_FD to a wait before scanout

Read from source (v6.18), step by step:

1. `fb.c:62-66` `rockchip_drm_mode_config_funcs` sets
   `.atomic_check = drm_atomic_helper_check` and
   `.atomic_commit = drm_atomic_helper_commit`; installed at `drv.c:174` via
   `rockchip_drm_mode_config_init` (`fb.c` end of file).
2. `fb.c:27-29` sets `.atomic_commit_tail = drm_atomic_helper_commit_tail_rpm`
   in `rockchip_mode_config_helpers`, installed as
   `dev->mode_config.helper_private`. `drv.c:230` has
   `DRIVER_MODESET | DRIVER_GEM | DRIVER_ATOMIC`.
3. `helper.c:2166` `drm_atomic_helper_commit`: runs
   `drm_atomic_helper_prepare_planes` (`:2189`), then, for a blocking commit
   only, `drm_atomic_helper_wait_for_fences(dev, state, true)` (`:2194`)
   before `drm_atomic_helper_swap_state` (the point of no return). A
   non-blocking commit queues `commit_work` (`:2231`) instead, and the wait
   moves into the work.
4. `helper.c:1955` `commit_tail` calls
   `drm_atomic_helper_wait_for_fences(dev, state, false)` at `:1979`, then
   `drm_atomic_helper_wait_for_dependencies` (`:1981`), and only then the
   driver's `atomic_commit_tail` (`:1992-1995`), here
   `drm_atomic_helper_commit_tail_rpm` (`helper.c:1934`).
   So the plane fence is waited before any plane or CRTC register is written.
   For a blocking commit it is waited a second time post-swap, but `fence` is
   cleared after a successful first wait (`helper.c:1782-1783`), so the second
   call finds nothing.
5. `helper.c:1757-1788` `drm_atomic_helper_wait_for_fences`: for every plane in
   the new state with `new_plane_state->fence` set, `dma_fence_wait(fence,
   pre_swap)` (`:1778`), then `dma_fence_put` and `fence = NULL`
   (`:1782-1783`).
6. `vop2.c:1404-1408` `vop2_plane_helper_funcs` has only `atomic_check`,
   `atomic_update`, `atomic_disable`. The string `fence` does not occur in
   `vop2.c`, `drv.c` or `fb.c` (grep, v6.18). VOP2 has no custom wait and no
   custom tail that would skip the core one.

Not read: `drm_atomic_uapi.c`, the code that turns `IN_FENCE_FD` into
`plane_state->fence` (`sync_file_get_fence`). Inferred: it fills
`drm_plane_state.fence` from the fd at atomic-ioctl time, which is what
`wait_for_fences` consumes; the property is core-created, not in the Rockchip
files (agrees with `rk3588-vop2-source.md` section 3 and the recorded probe
there).

Inferred: the `_rpm` tail differs from the default tail only in ordering
(`modeset_enables` before `commit_planes` with `DRM_PLANE_COMMIT_ACTIVE_ONLY`,
`helper.c:1940-1943`); both come after the `commit_tail` wait, so the wait
precedes scanout of the new buffer in both.

Also read from source (v6.18): `helper.c:1699-1735` `set_fence_deadline` runs at
the start of `wait_for_fences` (`:1765`) and calls `dma_fence_set_deadline` with
the next vblank start for every plane fence on an active CRTC. Whether the
panthor fence uses the deadline hook was not read (belongs to the panthor
pages).

## 2. Implicit fences from the BO's dma-resv

Read from source (v6.18): yes, by the default plane helper.

- VOP2 sets no `.prepare_fb` and no `.cleanup_fb` (`vop2.c:1404-1408`).
- `helper.c:2736` `drm_atomic_helper_prepare_planes`: per plane, if
  `funcs->prepare_fb` is set it is called; otherwise (`:2764-2770`) it
  asserts no `cleanup_fb` (`WARN_ON_ONCE`) and, because `drv.c:230` has
  `DRIVER_GEM`, calls `drm_gem_plane_helper_prepare_fb(plane, new_plane_state)`.
- `gem_helper.c:136-199` `drm_gem_plane_helper_prepare_fb`: starts from
  `state->fence` (the explicit fence, `:139`); picks
  `usage = fence ? DMA_RESV_USAGE_KERNEL : DMA_RESV_USAGE_WRITE` (`:160`,
  rationale comment `:148-159`); for each framebuffer plane takes
  `dma_resv_get_singleton(obj->resv, usage, &new)` (`:171`); if both an
  explicit fence and a resv fence exist they are joined with
  `dma_fence_chain_init` (`:183`), else the resv fence alone becomes the plane
  fence (`:187`). Result stored in `state->fence` (`:192`).
- Framebuffers are GEM-backed: `fb.c` `rockchip_fb_create` uses
  `drm_gem_fb_init_with_funcs`, so `drm_gem_fb_get_obj` works.

Consequences, read from source (v6.18):

- implicit-hold (no `IN_FENCE_FD`): the plane waits for the BO's
  `DMA_RESV_USAGE_WRITE` fences, which includes a producer's write fence if the
  producer attached one to the resv.
- implicit-override (`IN_FENCE_FD` set): only `DMA_RESV_USAGE_KERNEL` fences of
  the BO are added to the explicit fence; a pending write fence on the resv is
  not waited for. So the explicit fence overrides implicit sync.

Inferred: whether a given producer (panthor, sw_sync) puts its fence into the
BO's resv is not decided by display code; this page reads only the display
side. Whether the resv carries a write fence in the board runs depends on the
producer and is not read here.

## 3. Interruptible, timeout, and a fence that never signals

Read from source (v6.18):

- `dma_fence_wait(fence, intr)` is called with `intr = pre_swap`
  (`helper.c:1778`). Blocking commit pre-swap (`:2194`): interruptible; a
  signal makes `wait_for_fences` return the error (`-ERESTARTSYS` is inferred,
  the value comes from `dma_fence_wait`, not read), and
  `drm_atomic_helper_commit` goes to `err` (`:2237-2239`), unprepares planes
  and returns it to the ioctl. No state was swapped, so nothing is committed.
- Non-blocking commit (what a compositor with `DRM_MODE_ATOMIC_NONBLOCK`
  uses): the wait runs in `commit_tail` on `system_unbound_wq` (`:2231`)
  with `intr = false`, uninterruptible. The return value is ignored
  (`helper.c:1979`).
- There is no timeout anywhere in this path: `dma_fence_wait` has no timeout
  argument, `dma_fence_wait_timeout` is not used by `wait_for_fences`, and
  neither the Rockchip files nor `commit_tail` add one.
- Consequence for a fence that never signals, read from source: a blocking
  commit blocks in an interruptible wait until a signal arrives; a non-blocking
  commit leaves a kernel worker stuck uninterruptibly in `commit_tail`,
  with `drm_atomic_helper_commit_hw_done` never reached.
- Inferred: a later commit on the same CRTC then waits in
  `drm_atomic_helper_setup_commit` / `wait_for_dependencies` for the stuck
  commit's completion (`setup_commit` was not read), so that CRTC would stall;
  scanout keeps showing the previous buffer because no register was written.
  Not checked here: any hung-task watchdog report.
- VOP2 itself never looks at the fence, so it cannot time out or cancel it.
  Only an eventual `dma_fence_signal` (or a producer's fence timeout/error
  signalling) releases it.

## 4. Differences from `rk3588-vop2-source.md` (v6.12)

Line numbers moved; the behaviour read is the same.

| item | v6.12 page | v6.18 (this page) |
|---|---|---|
| plane helper funcs | `vop2.c:1443-1447`, no `prepare_fb` | `vop2.c:1404-1408`, no `prepare_fb` |
| mode-config funcs | `fb.c:72-76` | `fb.c:62-66` |
| commit tail | `fb.c:27-29`, `_rpm`, `drv.c:174` | same, `fb.c:27-29`, `drv.c:174` |
| default prepare_fb | `gem_helper.c:135-198` | `gem_helper.c:136-199`, same logic |
| `atomic_flush` | `vop2.c:2487-2505` | `vop2.c:1847-1869` |
| ISR vblank event | `vop2.c:2567-2604` | `vop2.c:2202` `vop2_isr`; event send at `:2182` and `:2238` |

- Read from source (v6.18): the whole `helper.c` is now read, which closes the
  v6.12 page's "not determined" items: `wait_for_fences` is called in
  `commit_tail` (`:1979`) before the tail and in the blocking path pre-swap
  (`:2194`), and `drm_atomic_helper_prepare_planes` is what applies the default
  `drm_gem_plane_helper_prepare_fb` (`:2764-2770`). Those were inferred
  before; they are now read from source.
- New at v6.18 relative to that page: `set_fence_deadline` (`helper.c:1699`)
  is read; it was not mentioned there.
- Different at v6.18: `vop2_isr` handles the vblank event in two places
  (`vop2.c:2182` and `:2238`), a second copy in the per-video-port loop
  visible at v6.18. The latch logic (send the event only when the
  `RK3568_REG_CFG_DONE` bit of the port is clear) is the same as the v6.12
  description. The event/out-fence section was re-read only for line
  movement, not in full.
- No behavioural difference found in the fence wait. The statements about the
  out-fence signalling at the vblank event stay as in the v6.12 page.

## What was not read

- `drm_atomic_uapi.c` (`IN_FENCE_FD` to `plane_state->fence`),
  `drm_atomic_helper_setup_commit` and `wait_for_dependencies` bodies,
  `dma_fence_wait` itself.
- The vendor kernel's patches in `6.18.55-current-rockchip64`, and any
  difference between tag v6.18 and 6.18.55.
- The panthor side: whether it attaches its job fence to the BO's resv.
- vop2 hardware behaviour and the `OUT_FENCE_PTR` path beyond line movement.

## Reading for the repository

Everything below is read from source (v6.18) unless marked inferred.

1. VOP2 gets its plane in-fence wait entirely from the DRM core:
   `commit_tail` waits before the tail writes any VOP2 register, with no
   timeout.
2. Implicit fences are added by the default GEM `prepare_fb`; an explicit
   `IN_FENCE_FD` suppresses the BO's write fences and keeps only kernel ones.
3. A real GPU producer fence is honoured exactly like a sw_sync one at this
   level: the display code is fence-agnostic (inferred from the absence of any
   `fence` use in the Rockchip files). Whether the board does so is a board
   question; this reading is not a board result.
4. Portability evidence only. No M1 to M3 claim.
