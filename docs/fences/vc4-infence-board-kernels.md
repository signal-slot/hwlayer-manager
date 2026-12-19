# vc4 in-fence and implicit-fence wait at the Raspberry Pi board kernels, read from source

Scope: how the display side of a Raspberry Pi 4 (BCM2711) and a Raspberry Pi 5
(BCM2712) waits on an `IN_FENCE_FD` and on the implicit `dma_resv` fences of a
buffer that v3d rendered, for the X-10 question of whether a display controller
honours a real GPU producer fence. This is a re-read of `docs/fences/vc4-source.md`
at the branches of the Pi vendor kernels. Host reading only: no board was
touched. The page is portability evidence only and makes no M1 to M3 claim.

## Pinned branches

Read from source on 2026-12-19. Single files were fetched with
`https://raw.githubusercontent.com/raspberrypi/linux/<branch>/<path>` (branch
name, not commit id). The head commit of each branch was then read from the
GitHub API. A branch can move between the file fetch and the API call, so the
branch name is the pin and the commit id is the head seen at that time.

| Tree | Pin | Head commit seen |
| --- | --- | --- |
| raspberrypi/linux `rpi-6.12.y` (BCM2711, board kernel 6.12.47+rpt-rpi-v8) | branch name | fefecb86ee4660ce19924b2d36c61c8e5a9e883e |
| raspberrypi/linux `rpi-6.18.y` (BCM2712, board kernel 6.18.50+rpt-rpi-2712) | branch name | 0ee8ea6879f3fb11df93ec906ccc37a7ef93fc1f |
| mainline Linux `v6.18` (compared where it differs) | tag, raw URL on `torvalds/linux/v6.18` | 7d0a66e4bb9081d75c82ec4957c50034cb0ea449 |

The board kernels are the strings recorded in `docs/fences/kernel-versions.md`
(rows for `bcm2711` and `bcm2712`, 2026-11-27 probes). They are point releases
of those branches, not the head read here, so every statement about the boards
is inferred from the branch read (inferred). The earlier page
`docs/fences/vc4-source.md` pinned `rpi-6.18.y` at 16ae2649dcfa; the line
numbers of the vc4 files below agree with it for `vc4_plane.c` and
`vc4_crtc.c` within a few lines. Its core-helper statements do not hold, see
"Correction to vc4-source.md".

Files read, all under `drivers/gpu/drm/` unless noted: `vc4/vc4_kms.c`,
`vc4/vc4_plane.c`, `vc4/vc4_crtc.c`, `vc4/vc4_drv.c`, `vc4/vc4_bo.c` (rpi
branches only), `drm_atomic_helper.c`, `drm_gem_atomic_helper.c`,
`drm_atomic_uapi.c`, and `drivers/dma-buf/dma-fence.c` (rpi-6.18.y only,
only checked for a timeout default, see 3). The vc4 files were read on all
three trees wherever a mainline line number is given; the mainline fetches
were re-made and every line number below re-checked on 2026-12-19. Line
numbers are given as `6.12 / 6.18 / mainline v6.18` where they differ.

## Answers

### 1. How an `IN_FENCE_FD` on a vc4 plane is waited on before scan-out

1. The property handler stores the fence in the plane state: `sync_file_get_fence(val)`
   at `drm_atomic_uapi.c` 493 / 499 / 495, in the `prop_in_fence_fd` branch
   (486 / 492 / 488). A second `IN_FENCE_FD` on the same state gives `-EINVAL`.
   Read from source.
2. vc4 has its own commit tail, `vc4_atomic_commit_tail` (`vc4_kms.c` 388 / 422 /
   377), installed as `.atomic_commit_tail` (1129 / 1160 / 1093). It contains no
   call to `drm_atomic_helper_wait_for_fences` (grep of the file, 0 hits on
   all three trees). Read from source.
3. That does not mean vc4 skips the wait. The core wraps the driver tail:
   `commit_tail()` calls `drm_atomic_helper_wait_for_fences(dev, state, false)`
   (`drm_atomic_helper.c` 1845 / 2053 / 1979; in 6.12 the `commit_tail()`
   parameter is named `old_state`, the same state being committed) before it
   chooses between `funcs->atomic_commit_tail` (1858 / 2066 / 1992) and the
   default tail. So the wait runs before vc4's tail on every path that reaches
   `commit_tail()`. Read from source.
4. Blocking atomic commit: `drm_atomic_helper_commit` also waits earlier, with
   `drm_atomic_helper_wait_for_fences(dev, state, true)` (2060 / 2268 / 2194),
   after `prepare_planes` and before `swap_state`. The `true` makes the wait
   interruptible. `drm_atomic_helper_wait_for_fences` (1630 / 1838 / 1757) walks
   every plane in the new state, calls `dma_fence_wait(new_plane_state->fence, pre_swap)`
   (1651 / 1859 / 1778) and clears the fence. The later wait in `commit_tail()`
   then finds no fence. Read from source.
5. Nonblocking atomic commit: the wait at step 4 is skipped (`if (!nonblock)`),
   and the work is queued on `system_unbound_wq` (2097 / 2305 / 2231) to
   `commit_work` -> `commit_tail()`. The wait therefore happens in the worker,
   with `intr = false`, before vc4's tail touches the HVS. Read from source.
6. Order inside the vc4 tail: after the core wait, `vc4_atomic_commit_tail`
   waits for the previous commit of each HVS FIFO with `drm_crtc_commit_wait`
   (`vc4_kms.c` 433 / 467 / 421), then programs the planes with
   `drm_atomic_helper_commit_planes`. So a fence wait precedes any write of
   the display list. Read from source.
7. The vc4 legacy flip with `DRM_MODE_PAGE_FLIP_ASYNC` is a separate path, see 2.
   It never sees `IN_FENCE_FD`, which exists only on atomic. Read from source.
8. Async atomic updates (`atomic_async_check` / `atomic_async_update` in
   `vc4_plane.c`) go through `drm_atomic_helper_prepare_planes` and then the
   core's `drm_atomic_helper_async_commit` (`drm_atomic_helper_commit`, 2247 to
   2252 in 6.18) and skip `commit_tail()`. Whether that core path waits for
   `state->fence` was not read (inferred: it does not, because the wait calls
   are in the two places above). vc4 sets `dev->mode_config.async_page_flip = true`
   (`vc4_kms.c` 1184 / 1215 / 1148), but an atomic commit with the
   `DRM_MODE_PAGE_FLIP_ASYNC` flag was not traced. Not read.

Conclusion for 1 (read from source for the call chain, inferred for the boards):
on the Pi vendor kernels a normal atomic commit with `IN_FENCE_FD` waits for the
fence with `dma_fence_wait` in the DRM core, before the HVS is programmed. The
fence is honoured by the core helper, not by vc4 code.

### 2. Implicit `dma_resv` fences of a v3d-rendered buffer

1. Which `prepare_fb` the plane has. `vc4_prepare_fb` (`vc4_plane.c` 2609 / 2715 /
   2388) calls `drm_gem_plane_helper_prepare_fb` (2620 / 2726 / 2399). It is the
   `.prepare_fb` of `vc4_plane_helper_funcs` (2639 / 2745 / 2418) only. The
   plane helper is chosen in `vc4_plane_init` by `vc4->gen >= VC4_GEN_5` ->
   `vc5_plane_helper_funcs` (2773 / 2887 / 2543), which has no `.prepare_fb`
   (2648 / 2754 / 2427). Read from source.
2. The core fills the gap. `drm_atomic_helper_prepare_planes` (the `prepare_fb`
   branch at 2619 to 2631 / 2827 to 2839 / 2759 to 2771) calls the driver's
   `prepare_fb` if set, else for a `DRIVER_GEM` device calls
   `drm_gem_plane_helper_prepare_fb(plane, new_plane_state)` itself (2629 / 2837 /
   2769). vc5 planes therefore do get the GEM helper. Read from source.
3. What the helper attaches. `drm_gem_plane_helper_prepare_fb`
   (`drm_gem_atomic_helper.c` 135 / 136 / 136) takes `DMA_RESV_USAGE_WRITE`
   fences of each plane's GEM object when no explicit fence is set
   (`usage = fence ? DMA_RESV_USAGE_KERNEL : DMA_RESV_USAGE_WRITE`, 159 / 160 / 160).
   With an explicit `IN_FENCE_FD` it takes only `DMA_RESV_USAGE_KERNEL` fences
   and chains them with the explicit one. The result is stored in
   `state->fence`, which the wait of answer 1 then waits on. Read from source.
   So an explicit fence overrides the implicit write fences; a buffer with no
   explicit fence is held for its write fences. This matches the "implicit-hold"
   and "implicit-override" scenarios of the board run.
4. Whether v3d puts its job fence into the BO's `dma_resv` as a write fence is
   a v3d question, read in `docs/fences/v3d-source.md` and not re-read here.
   Inferred: if v3d attaches the job's done fence with write usage to the
   shared BO, the wait above holds the flip for it.
5. BO type. On both boards the vc4 display device is `vc5_drm_driver`, selected
   by `gen > VC4_GEN_4` (`vc4_drv.c` 330 to 333 in 6.12, 333 to 336 in 6.18). It has no `DRIVER_RENDER` and no
   `DRIVER_SYNCOBJ` (`vc5_drm_driver` is at `vc4_drv.c` 243 / 245; those
   two flags are only on `vc4_drm_driver`, whose features list them at
   219 to 220 in 6.18) and creates dumb buffers
   with `drm_gem_dma_dumb_create_internal` (`vc5_dumb_create`, `vc4_drv.c` 79 / 80),
   so these are plain `drm_gem_dma` objects whose `resv` is the GEM object's own.
   `struct vc4_bo` wraps `drm_gem_dma_object` (`vc4_drv.h` 251 to 252 in 6.18),
   and vc4's own BO ioctls and BO cache belong to `vc4_drm_driver` (BCM2835
   family). Read from source for 6.18; 6.12 `vc4_drv.h` was fetched but this
   struct was not looked up there (inferred equal). The BCM2711 and the BCM2712
   differ here only by `vc4->gen` (`VC4_GEN_5` versus `VC4_GEN_6_C` / `VC4_GEN_6_D`),
   not by BO type: no separate `drm_gem_dma` versus `vc4_bo` split exists for
   the display device. The earlier idea of "vc4's own BO type for BCM2711" does
   not apply to the display device; read from source (`vc4_drv.c` 330 / 333).
6. `vc4_fb_create` (`vc4_kms.c` 585 in 6.18, ends in `drm_gem_fb_create`, 626)
   is the legacy `vc4_mode_funcs` hook and carries `WARN_ON_ONCE(vc4->gen > VC4_GEN_4)`
   (593); `vc5_mode_funcs` uses plain `drm_gem_fb_create` (1172). Read from source.
   `drm_gem_fb_create` attaches the GEM objects from the handles, which is what
   `drm_gem_fb_get_obj` in answer 2.3 reads.
7. Legacy async flip. `vc4_page_flip` (`vc4_crtc.c` 1089 / 1105 / 1085) sends
   `DRM_MODE_PAGE_FLIP_ASYNC` to `vc5_async_page_flip` for gen 5 and up. The
   common path reads `dma_resv_get_singleton(dma_bo->base.resv, DMA_RESV_USAGE_READ, ...)`
   (1001 / 1017 / 972) and completes the flip from a `dma_fence_add_callback`,
   or at once if no fence is pending. Read from source. This uses `USAGE_READ`,
   which includes write fences and also readers' fences, a stricter set than
   the atomic path's `USAGE_WRITE` (inferred from the usage ordering of
   `dma_resv`, whose header was not read).

### 3. A fence that never signals

1. Blocking atomic commit: the ioctl thread sits in
   `dma_fence_wait(fence, true)` (answer 1.4). With no timeout in the call,
   a signal interrupts it and the ioctl returns the error from `dma_fence_wait`
   (`wait_for_fences` returns it, `drm_atomic_helper_commit` goes to `err:` and
   `unprepare_planes`). Read from source for the call; the "no timeout" is
   inferred, because `dma_fence_wait` is an inline in `include/linux/dma-fence.h`
   that was not read (`dma_fence_wait_timeout` documents `MAX_SCHEDULE_TIMEOUT`
   in `dma-fence.c` 487 / 501 in 6.18).
2. Nonblocking atomic commit: the commit ioctl returns at once and the worker
   blocks in uninterruptible `dma_fence_wait(fence, false)` (answer 1.5) with no
   timeout in the source read. Nothing is written to the HVS for that commit.
   The CRTC's `OUT_FENCE_PTR` fence and the flip event of that commit are not
   signalled while the worker is stuck (inferred: they are signalled from the
   vc4 tail and page-flip interrupt, `vc4_crtc.c` `vc4_crtc_handle_page_flip`).
   Later commits on the same CRTC queue behind it, because the core sets up
   commit completion dependencies in `drm_atomic_helper_setup_commit`
   (called at 2257 in 6.18; not read in detail) and vc4 waits for the previous
   commit per FIFO (answer 1.6). A hung-task warning for the worker is the
   expected kernel-side symptom (inferred, not a vc4 line).
3. No vc4 code path reads `fence->ops` or sets a timeout on the in-fence
   (grep of the vc4 files for `dma_fence_wait` found only the async cb path).
   Read from source. The picture of the screen stays on the previous buffer.
4. For the board run, an unsignalled fence must be signalled by the harness (or
   the process must be killed, which drops the sync file reference) to release
   the worker. What the kernel does when the fence's signalling context
   disappears without signalling is a v3d question, not read here.

### 4. v3d - vc4 coupling

1. The two are separate DRM devices on BCM2711 and BCM2712. `vc4_drv.c`
   lists the match table `brcm,bcm2711-vc5` -> `VC4_GEN_5` and
   `brcm,bcm2712-vc6` -> `VC4_GEN_6_C` (528 / 530 in 6.18) and picks the
   display-only `vc5_drm_driver` for any gen above 4 (330 to 333 / 333 to 336). The 3D
   `vc4_drm_driver` with render node, syncobj and the vc4 V3D ioctls is for
   `VC4_GEN_4` (BCM2835 family). vc4 on these boards is "v3d-less": the
   `brcm,bcm2835-v3d` and `brcm,vc4-v3d` compatibles are in the component list
   of `vc4_drv.c` (298 to 300 in 6.18), but the 3D engine of BCM2711 and
   BCM2712 is driven by the separate `v3d` driver (the `drivers/gpu/drm/v3d`
   tree, not read here, read in `docs/fences/v3d-source.md`). Read from source
   for the vc4 side only.
2. The only link between them is shared buffers. A v3d BO exported through
   PRIME is imported into vc4 by `vc4_prime_import_sg_table` (`vc4_drv.c` 180 /
   181), set as `.gem_prime_import_sg_table` on both driver structs (229, 253 /
   232, 256). It refuses a buffer inside an swiotlb pool (186 in 6.12) and else
   calls `drm_gem_dma_prime_import_sg_table`. Read from source. Imported
   `drm_gem_dma` objects get their `resv` from the dma-buf (inferred; the PRIME
   import helper in the core was not read), so v3d's write fence on the
   exported dma-buf is the one `drm_gem_plane_helper_prepare_fb` finds in
   answer 2.3. This is inferred, not read.
3. Contiguity. `drm_gem_dma` needs a contiguous buffer, which the import
   helper enforces; v3d buffers that are not contiguous would fail to scan out.
   Inferred; the helper was not read and no board run shows it.
4. vc4's own exporter `vc4_prime_export` (`vc4_bo.c` 689 in 6.18) is for the
   vc4 BO type, not for the display device's dumb buffers. Read from source.

## Correction to `vc4-source.md`

`docs/fences/vc4-source.md` is not edited here. Two of its statements are
contradicted by the core files read on this page:

1. Its question 1 says vc4 never waits for `plane_state->fence` because the
   custom tail does not call `drm_atomic_helper_wait_for_fences`. The core's
   `commit_tail()` calls it before the driver tail (6.18 line 2053) and a
   blocking `drm_atomic_helper_commit` calls it before `swap_state` (2268). That
   earlier page marked the core as not read and the statement as inferred; the
   inference was wrong.
2. Its question 2 says vc5 planes get no implicit-sync fence because there is
   no `.prepare_fb`. `drm_atomic_helper_prepare_planes` falls back to
   `drm_gem_plane_helper_prepare_fb` (6.18 line 2837).

The fence-property consequence in that page ("the engine must wait in userspace
on vc4") therefore does not follow from source. A board run decides it; the
in-fence and implicit scenarios of the planned v3d runs are the check. The
planner should reconcile `vc4-source.md`, `sync-fences.md` section 3.2 and any
`status.md` row that cites it.

## Not read

- `drm_atomic_helper_setup_commit`, `drm_atomic_helper_async_commit`, `drm_crtc_commit_wait` internals.
- `include/linux/dma-fence.h` (the `dma_fence_wait` inline), `dma-resv.c`.
- `vc4/vc4_bo.c` on the mainline tree (only the two rpi branches).
- The `drivers/gpu/drm/v3d` tree, and whether v3d sets write-usage fences on
  the BO (see `v3d-source.md`).
- The PRIME import helper in `drm_prime.c`.
- Atomic commits with `DRM_MODE_PAGE_FLIP_ASYNC` (answer 1.8), the Pi firmware
  KMS (`firmware_kms`) path, and the HVS interrupt path in detail.
- The exact commit of the running board kernels: the 6.12.47 and 6.18.50 tags
  of the Pi kernel were not fetched. Branch heads were read instead.

## Status

Every statement above is tagged read from source or inferred. No board was
used and nothing was run. The page is portability evidence only. It makes no
M1 to M3 claim.