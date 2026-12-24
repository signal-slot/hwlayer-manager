# i.MX 8M Nano GPU (GC7000UL) under etnaviv: fence export, read from source

Date: 2026-12-24. **No board was used.** Nothing here is measured. Statements
carry one of three tags: `read from source (linux@v6.18 7d0a66e4bb90)`, `inferred`
(a conclusion drawn from what was read) and `not measured` (needs the board).
Which GPU driver the board actually runs is recorded by the board-facts page
(`docs/observed/imx8mn-board-facts-2026-12-24.md`, written by another item);
this page does not know it.

This page covers only what is specific to the i.MX 8M Nano. etnaviv in general
(submit flags, scheduler finished fence, hardware fence, hang handling,
implicit sync) is in [`docs/fences/etnaviv-source.md`](../fences/etnaviv-source.md),
read at v6.6. It is not repeated here; this page re-checks the parts it needs
at v6.18 and cites its sections.

## Pinned tree

| Item | Value |
| --- | --- |
| Tree | mainline Linux `torvalds/linux`, tag `v6.18` |
| Tag object | `f7b88edb52c8dd01b7e576390d658ae6eef0e134` |
| Commit | `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` (peeled, checked out) |
| Fetch | shallow, sparse: `drivers/gpu/drm/etnaviv/`, `include/uapi/drm/etnaviv_drm.h`, `arch/arm64/boot/dts/freescale/imx8mn.dtsi` |

Paths below are relative to the tree root. Tag shorthand: **[src]** =
`read from source (linux@v6.18 7d0a66e4bb90)`. Lines were counted on the
checked-out files.

## 1. The GPU node and what identifies it

- [src] `arch/arm64/boot/dts/freescale/imx8mn.dtsi:1265-1266`: the GPU node is
  `gpu@38000000` with `compatible = "vivante,gc"`. The compatible is the generic
  one; the DT carries no model or revision.
- [src] `imx8mn.dtsi:1267-1288`: one interrupt, four clocks
  (`reg`, `bus`, `core`, `shader`), `power-domains = <&pgc_gpumix>`. One GPU
  core is described, so etnaviv sees one core (no separate 2D core on this SoC's DT).
- [src] `drivers/gpu/drm/etnaviv/etnaviv_gpu.c:1868`: the platform driver
  matches `vivante,gc`. `etnaviv_drv.c:627-631` builds the component match from
  every available `vivante,gc` node.
- [src] `etnaviv_gpu.c:358-382` (`etnaviv_hw_identify`): model, revision,
  customer id, product id and eco id are read from the chip's registers
  (`VIVS_HI_CHIP_MODEL`, `_REV`, `_CUSTOMER_ID`, `_PRODUCT_ID`, `_ECO_ID`) at probe.
  Line 428 prints `model: GC%x, revision: %x`.
- Inferred: the name "GC7000UL" is NXP's marketing name. The kernel never uses
  it; it identifies the core as model `0x7000` plus a revision read from the chip.
  That the Nano's core is GC7000UL comes from NXP documentation, not from this
  tree. `not measured` on the board (the `model:` and `revision:` log line, or
  `ETNAVIV_PARAM_GPU_MODEL`/`_REVISION` via `etnaviv_gpu.c:45-51`).

## 2. hwdb support

- [src] `etnaviv_hwdb.c:265-292` (`etnaviv_fill_identity_from_hwdb`): a hwdb row
  matches on exact `model` and `revision`, and on `product_id`, `customer_id`
  and `eco_id` unless the row holds `~0U` (don't care). On a match the whole
  identity is copied and the three ids are restored.
- [src] `etnaviv_gpu.c:436-439`: on a hwdb match the function returns and the
  remaining feature registers are not read ("as they might be wrong"). On a miss
  the driver reads the feature registers from the chip (line 439 onward), so a
  missing row is not by itself fatal.
- [src] `etnaviv_gpu.c:835`: probe fails with `-ENXIO` only if the model reads 0
  ("Unknown GPU model").
- [src] `etnaviv_hwdb.c` has four rows with model `0x7000`: revision `0x6202`
  (product `0x70003`, customer `0`, line 73-77), `0x6203` (product `0x70003`,
  customer `0x4`, line 105-109), `0x6204` (product, customer `~0U`, eco `0`,
  line 137-141) and `0x6214` (product, customer and eco all `~0U`, line 168-172).
  The `0x6204` row has 2 shader cores and 1 pixel pipe (lines 145-148); the
  `0x6214` row has 4 shader cores and 2 pixel pipes (lines 176-180). Other rows:
  `0x400`/`0x4652` (line 10), `0x520`/`0x5341` (line 42), `0x8000`/`0x7120`
  (line 200), `0x8000`/`0x8002` (line 232). The tree has no GC7000UL-named row.
- Inferred: whether the Nano has a hwdb entry depends on the revision (and
  customer id) its chip reports. If it reports one of `0x6202`, `0x6203`
  (customer 4), `0x6204` or `0x6214`, it is a hwdb hit. This page does not say
  which, because the Nano's revision is not in the source; I did not map a
  revision to the Nano from memory.
- `not measured`: the revision, customer id and whether the hwdb matched on the
  board. Where to read it: the `model:` line of the kernel log and the GPU params.
- Inferred: a shader-core count differing between the `0x6204` and `0x6214` rows
  means the choice matters for what userspace sees (Mesa reads the identity
  through `GET_PARAM`); it does not change the fence path.

## 3. Submit with sync_file in and out

Section 1 of `docs/fences/etnaviv-source.md` (v6.6) describes the paths. At
v6.18 they read the same:

- [src] `include/uapi/drm/etnaviv_drm.h:186-193`: `ETNA_SUBMIT_NO_IMPLICIT`
  0x1, `ETNA_SUBMIT_FENCE_FD_IN` 0x2, `ETNA_SUBMIT_FENCE_FD_OUT` 0x4,
  `ETNA_SUBMIT_SOFTPIN` 0x8. `fence_fd` is one in/out field (line 208), `fence`
  a driver id (line 198).
- [src] `etnaviv_gem_submit.c:449`: unknown flags are rejected with the
  `ETNA_SUBMIT_FLAGS` mask.
- [src] `etnaviv_gem_submit.c:552-563` (FENCE_FD_IN): `sync_file_get_fence()`;
  NULL gives `-EINVAL`; otherwise `drm_sched_job_add_dependency()`. The in-fence
  is a scheduler dependency, so it gates the job, not the ioctl. It is any
  sync_file, from any driver (inferred; `sync_file_get_fence` is generic and not read).
- [src] `etnaviv_gem_submit.c:507-511` (FENCE_FD_OUT): the fd is reserved
  early with `get_unused_fd_flags(O_CLOEXEC)`.
- [src] `etnaviv_gem_submit.c:594-611`: after the job is pushed
  (`etnaviv_sched_push_job`, line 588) and the object fences attached
  (line 592), `sync_file_create(submit->out_fence)` and `fd_install()`. The
  comment at 595-600 and the `-ENOMEM` branch at 601-609 keep the late-failure
  window: job queued, no fd returned.
- [src] `etnaviv_gem_submit.c:614-615`: `args->fence_fd = out_fence_fd`
  (-1 when not requested), `args->fence = submit->out_fence_id`. Error path
  `put_unused_fd` at 627-628.
- [src] `etnaviv_sched.c:121-123`: `out_fence` is the scheduler *finished*
  fence (`sched_job.s_fence->finished`), and it is registered in
  `gpu->user_fences` under `out_fence_id`. So the exported sync_file is the
  finished fence, not the hardware fence.
- [src] `drivers/gpu/drm/etnaviv/Kconfig:3-13`: `DRM_ETNAVIV` selects
  `SYNC_FILE` and `DRM_SCHED`. A kernel with etnaviv therefore has sync_file;
  no extra option such as `CONFIG_SW_SYNC` is needed for submit fences.
- Inferred: the sync_file signals when the finished fence signals, which
  follows the hardware fence; that link is in drm_sched core, not read here.

How the hardware fence signals, at v6.18:

- [src] `etnaviv_gpu.c:1143-1148`: signalled when
  `(s32)(gpu->completed_fence - seqno) >= 0`; one timeline per GPU core,
  `fence_context` from `dma_fence_context_alloc(1)` (line 1804), seqno
  `++gpu->next_fence` (line 1181).
- [src] `etnaviv_gpu.c:1618-1622`: the interrupt handler advances
  `completed_fence` and calls `dma_fence_signal_timestamp()`.
- [src] `etnaviv_gpu.c:1581-1585`: an MMU exception sets the FAULT state and
  calls `drm_sched_fault()`; the fence is not signalled there.
- [src] `etnaviv_sched.c:20-31`: `run_job` skips a job whose finished fence
  already has an error ("skipping bad job") and returns NULL.
- [src] `etnaviv_sched.c:148`: job timeout 500 ms (`msecs_to_jiffies(500)`).
  Hang recovery is `etnaviv_gpu_recover_hang` (`etnaviv_gpu.c:1474`);
  conclusions about a late signal after a hang are in `etnaviv-source.md`
  section 4.

## 4. Implicit-sync reservation handling

- [src] `etnaviv_gem_submit.c:177-193` (`submit_fence_sync`): per buffer,
  `dma_resv_reserve_fences(robj, 1)`; unless `ETNA_SUBMIT_NO_IMPLICIT`,
  `drm_sched_job_add_implicit_dependencies(..., bo->flags & ETNA_SUBMIT_BO_WRITE)`.
  So a GPU job reading or writing a buffer waits on the fences the reservation
  object already holds (selection in the scheduler helper, not read).
- [src] `etnaviv_gem_submit.c:196-209` (`submit_attach_object_fences`): after
  the push, `out_fence` is added to each buffer's `dma_resv` as
  `DMA_RESV_USAGE_WRITE` for a write buffer and `_READ` otherwise. This does not
  depend on `FENCE_FD_OUT` or on `NO_IMPLICIT`.
- Inferred: a buffer rendered by the Nano's GPU carries its job fence on the
  buffer, so an importer that does implicit sync sees it, and an explicit
  consumer needs `FENCE_FD_OUT`.

## 5. The render node

- [src] `etnaviv_drv.c:503`: `driver_features = DRIVER_GEM | DRIVER_RENDER`.
  There is no `DRIVER_MODESET` and no `DRIVER_ATOMIC`: etnaviv is a render-only
  DRM device, with no connector, plane or CRTC.
- [src] `etnaviv_drv.c:475-488`: every etnaviv ioctl, including `GEM_SUBMIT`
  and `WAIT_FENCE`, is `DRM_RENDER_ALLOW`, so the submit and out-fence path works
  from the render node without master.
- [src] `etnaviv_drv.c:618-680` and `etnaviv_gpu.c:1868`: one virtual platform
  device, with a component per available `vivante,gc` node, produces one
  `drm_device`; on this DT that is one core. Inferred: one render node.
- [src] `etnaviv_drv.c:654-655`: the virtual device uses a 40-bit DMA mask and a
  32-bit coherent mask. Inferred: buffers and command buffers the GPU uses can
  sit in CMA or system memory; the display's LCDIF must be able to scan a buffer
  etnaviv allocated; whether it can (contiguity, cache mode) is for the
  display-driver pages, not read here.
- `not measured`: the node names (`/dev/dri/renderD*` against the display
  `card*`) on the board.

## 6. What this means for a GPU producer feeding IN_FENCE_FD on the mxsfb plane

All inferred, from sections 3-5 plus `docs/fences/etnaviv-source.md` section 6:

1. The producer must use the etnaviv render node and set
   `ETNA_SUBMIT_FENCE_FD_OUT` (with `ETNA_SUBMIT_BO_WRITE` on the target) to get
   an fd. The fd is a sync_file of the scheduler finished fence. That is the
   fd for a KMS `IN_FENCE_FD` on the plane, which is a generic DRM atomic
   property (not read here, and whether the mxsfb/LCDIF plane exposes it is the
   task of the display-driver pages).
2. The producer and the consumer are two DRM devices: the fence crosses
   devices only as the sync_file, or as the `dma_resv` of a shared dma-buf. The
   buffer must also be shared as a dma-buf and be importable by the LCDIF
   driver; that import is not read.
3. No hardware fence, error status or timeout reaches the display commit on a
   GPU hang within etnaviv (see `etnaviv-source.md` section 4), so the engine's
   readiness timeout has to bound the wait.
4. The scenario needs only the generic sync_file API in the display
   path; nothing in the etnaviv submit path depends on the SoC.
5. `not measured`: everything above on a real board: that etnaviv binds the
   GPU, which revision it sees, that a submit returns a signalled fd, and that
   the LCDIF plane accepts it. These belong to the later F1-F5 work, which this
   page does not design.

## 7. The NXP alternative: galcore

- Inferred: NXP's BSP kernels ship the Vivante `galcore` driver (`gpu-viv`)
  for this GPU instead of etnaviv. It is not in mainline and not in the tree
  read here, which has no `galcore` or `gpu-viv` files in the sparse paths read;
  this page does not read it. Its DT node would not be `vivante,gc` (inferred,
  not read), so the two drivers are alternatives for the same hardware, and a
  vendor kernel with galcore has no etnaviv render node and a different fence
  export path.
- `not measured` and not in this page: which of the two the board runs. The
  board-facts page, `docs/observed/imx8mn-board-facts-2026-12-24.md`, records
  the driver as read on the board. If it shows galcore, sections 2-6 do not
  apply to that kernel; they describe mainline etnaviv only.

## Not read

- The `drm_sched` core (implicit dependency selection, finished-fence
  signalling, error on a dropped job) and `sync_file` code.
- The GPU power and clock handling (`pgc_gpumix`), the MMU code and the GPU
  reset line behaviour.
- `galcore`, the NXP vendor tree, and the Nano's DT as shipped by any board
  vendor (the EVK DT is another item's page).
