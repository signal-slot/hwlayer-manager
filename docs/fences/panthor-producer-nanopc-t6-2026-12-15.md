# Mali G610 under panthor as a producer fence source on the NanoPC-T6: source reading and design sketch

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #455, items `panthor-fence-source` and `panthor-board-survey`, 2026-12-15. Sections 7 and 8
hold the board observations and section 6 the final verdict.

The NanoPC-T6 boards have neither `sw_sync` nor `vgem`
([`vgem-board-survey-2026-12-14.md`](vgem-board-survey-2026-12-14.md),
[`in-fence-nanopc-t6-2026-12-12.md`](in-fence-nanopc-t6-2026-12-12.md)), so
drm-harness's F1, F2 and F4 are BLOCKED `no fence source`, and F3a is BLOCKED
because neither source can signal an error. This page asks whether the GPU
(Mali G610, kernel driver `panthor`) can give a real producer fence as a
`sync_file` in their place, and sketches how drm-harness would use one.

Sections 1 to 5 were read from source on the host and nothing in them was run on a board. <!-- claims-ok -->
Sections 7 and 8 are `observed (<board>, 2026-12-15)` from read-only surveys.
Every claim is tagged `read from source (v6.18.55)`, `read from source (Mesa 26.3.2)`,
`read from source (drm 0.15.0)`, `read from source (repo)`, `observed` or `inferred`.
This is portability evidence only. It makes no M1, M2 or M3 claim.

**Short result (source reading; the final verdict is section 6: feasible with conditions).** Yes, by raw panthor
ioctls (option (a) below). A job whose command stream waits on a 64-bit value
in a buffer the producer owns gives a `sync_file` that stays unsignalled until
the producer writes that value, and the producer can end it with an error
(`-ECANCELED` by destroying the group, `-ETIMEDOUT` by letting it run out).
The hold is capped by panthor's job timeout, 5000 ms (read from source), which keeps running while
a queue is blocked on a sync wait. So the default `--hold-ms 5000` would be
BLOCKED as a limit of the source, and runs would use a hold of at most about
4000 ms. All read from source (v6.18.55) or inferred; see the sections below.
EGL (option (b)) gives a real fence but no hold and no error. Vulkan (option
(c)) gives a hold with the same cap but no controlled error.

## 1. Scope and sources

| Item | Value | Tag |
|---|---|---|
| Board kernels | NanoPC-T6 `6.18.55-current-rockchip64`, second NanoPC-T6 `6.18.65-current-rockchip64`, both Armbian ([`vgem-board-survey-2026-12-14.md`](vgem-board-survey-2026-12-14.md) table row "NanoPC-T6"; [`in-fence-nanopc-t6-2026-12-12.md`](in-fence-nanopc-t6-2026-12-12.md) "Board"). The same page says `card1` is `panthor`, the GPU, and `card0` is `rockchip-drm` | read from source (repo) |
| Kernel source read | Upstream stable `v6.18.55` from `https://git.kernel.org/pub/scm/linux/kernel/git/stable/linux.git`, fetched 2026-12-15 with `git fetch --depth 1` of `refs/tags/v6.18.55`; commit `725bd2f3c81d54edccb66fead01d4c0c222e2231`. Line numbers below are those of this commit | read from source (v6.18.55) |
| Second board's kernel | `v6.18.65`, commit `4700e3adf3b24b39dd4929e9c6d62811ba3ccea8`, fetched the same way. `git diff --stat v6.18.55 v6.18.65` over `drivers/gpu/drm/panthor`, `drm_syncobj.c`, `drm_ioctl.c`, `drivers/gpu/drm/scheduler`, `sync_file.c`, `dma-fence-chain.c`, `include/uapi/drm/{panthor_drm,drm}.h` changes only `panthor_gpu.c`, `panthor_hw.c`, `panthor_mmu.c`, `panthor_sched.c`. The `panthor_sched.c` changes turn fence-context locks into `spinlock_irqsave` guards, add `queues.count > cs_slot_count` to group creation and make the group-destroy lookup atomic; `panthor_mmu.c` refuses `VM_BIND` mappings above the VM's user VA range. None changes a claim below; line numbers in `panthor_sched.c` shift by a few lines at `v6.18.65` | read from source (v6.18.55 vs v6.18.65) |
| Armbian patches | The board kernels are Armbian builds of these versions. Whether Armbian patches panthor, the scheduler or `drm_syncobj.c` was not read. The reading applies to the boards only as far as those files match upstream | inferred |
| Mesa source read | Tag `mesa-26.3.2` from `https://gitlab.freedesktop.org/mesa/mesa.git`, fetched 2026-12-15 with `git fetch --depth 1`; commit `959338a325b2ef29977b68cd67fd34df39a97093` (the newest `mesa-*` release tag listed by `git ls-remote` that day). The board's Mesa version is not known; if it differs, the Mesa section needs a re-read at that version | read from source (Mesa 26.3.2) |
| Rust crates read | `drm` 0.15.0 and `rustix` 1.1.6 from the workspace's cargo registry | read from source (drm 0.15.0) |
| Earlier reading | [`panthor-source.md`](panthor-source.md) read `v6.12`. Its job / `done_fence` / scheduler `finished` / syncobj / `sync_file` path is re-checked here at `v6.18.55` where this page depends on it | read from source (repo) |

Short names: `PT` = `drivers/gpu/drm/panthor/`, `core` = `drivers/gpu/drm/`,
`sched` = `drivers/gpu/drm/scheduler/`, `uapi` = `include/uapi/drm/` (all
at `v6.18.55`); `M` = Mesa `src/` at `mesa-26.3.2`; `drm-rs` = the `drm` 0.15.0
crate's `src/`.

## 2. Kernel path (read from source, v6.18.55)

### 2.1 Device, render node and caps

| Question | Answer | Where | Tag |
|---|---|---|---|
| Does panthor have a render node, and do the syncobj caps say yes? | Driver features are `DRIVER_RENDER`, `DRIVER_GEM`, `DRIVER_SYNCOBJ`, `DRIVER_SYNCOBJ_TIMELINE`, `DRIVER_GEM_GPUVA`. `DRM_IOCTL_GET_CAP` answers `DRM_CAP_SYNCOBJ` and `DRM_CAP_SYNCOBJ_TIMELINE` from these flags before its check for a KMS driver, so both read 1 on panthor | `PT`panthor_drv.c:1606-1607; `core`drm_ioctl.c:249-254 (caps), :257-259 (KMS-only caps after) | read from source (v6.18.55) |
| Is the render node enough? | Yes. Every panthor ioctl is declared `DRM_RENDER_ALLOW` (`DEV_QUERY`, `VM_CREATE`, `VM_DESTROY`, `VM_BIND`, `VM_GET_STATE`, `BO_CREATE`, `BO_MMAP_OFFSET`, `GROUP_CREATE`, `GROUP_DESTROY`, `GROUP_GET_STATE`, `TILER_HEAP_CREATE`, `TILER_HEAP_DESTROY`, `GROUP_SUBMIT`, `BO_SET_LABEL`, `SET_USER_MMIO_OFFSET`). So are `GET_CAP`, `VERSION` and all `DRM_IOCTL_SYNCOBJ_*` ioctls | `PT`panthor_drv.c:1456-1470; `core`drm_ioctl.c:626, :632, :699-722 | read from source (v6.18.55) |
| Is DRM master or a privilege needed? | Not for the objects below. Only group priorities `HIGH` and `REALTIME` need `CAP_SYS_NICE` or DRM master; `LOW` and `MEDIUM` do not | `uapi`panthor_drm.h:711-733; `PT`panthor_drv.c:782-807 | read from source (v6.18.55) |
| Which device-tree nodes does panthor bind? | `rockchip,rk3588-mali` and `arm,mali-valhall-csf` | `PT`panthor_drv.c:1686-1687 | read from source (v6.18.55) |
| Is the G610 a v10 (CSF) GPU? | Mesa's model table lists product id `PAN_PROD_ID(10, 8, 7)` as "G610" | `M`panfrost/model/pan_model.c:95 | read from source (Mesa 26.3.2) |

### 2.2 The submit ioctl and its sync ops

| Question | Answer | Where | Tag |
|---|---|---|---|
| How does a submit name fences? | `DRM_IOCTL_PANTHOR_GROUP_SUBMIT` takes `drm_panthor_group_submit` (group handle, array of `drm_panthor_queue_submit`). Each queue submit has `queue_index`, `stream_size`, `stream_addr`, `latest_flush` and an array of `drm_panthor_sync_op` | `uapi`panthor_drm.h:831-874, :879-888, :1076-1077 | read from source (v6.18.55) |
| What is a sync op? | `{flags, handle, timeline_value}`. Handle type in the low byte: `SYNCOBJ` (0) or `TIMELINE_SYNCOBJ` (1); bit 31 set means signal, clear means wait. `timeline_value` must be 0 for a plain syncobj; other flag bits are refused | `uapi`panthor_drm.h:189-225; `PT`panthor_drv.c:311-348 | read from source (v6.18.55) |
| What does a wait op do? | A wait op that names a syncobj signalled by an earlier job of the same submit uses that job's fence. Otherwise `drm_syncobj_find_fence(file, handle, point, 0, &fence)`, with flags 0, so no wait-for-submit. The fence becomes a scheduler dependency (`drm_sched_job_add_dependency`) | `PT`panthor_drv.c:597-640 (find at :627-629, dependency at :634) | read from source (v6.18.55) |
| Can a wait op name a syncobj that has no fence yet? | No. With flags 0, `drm_syncobj_find_fence` returns `-EINVAL` for a syncobj without a fence, and for a timeline point beyond the chain's last seqno (`dma_fence_chain_find_seqno` returns `-EINVAL`). It does not wait. So a submit cannot be made to wait for a fence that does not exist yet; the ioctl fails | `core`drm_syncobj.c:436-490 (`-EINVAL` at :477-478, return without waiting at :482-483); `drivers/dma-buf/dma-fence-chain.c`:90-99 | read from source (v6.18.55) |
| What does a signal op install? | The job's scheduler `finished` fence, after all jobs are armed and nothing can fail: `drm_syncobj_replace_fence()` for a plain syncobj, `drm_syncobj_add_point()` for a timeline point | `PT`panthor_drv.c:572-585 (push), :697-710 (called after the jobs are pushed), :971-1075 (`panthor_ioctl_group_submit`) | read from source (v6.18.55) |
| Does a job's error reach `finished`? | Yes. The scheduler's callback on the driver fence calls `drm_sched_job_done(s_job, f->error)`; a `run_job` that returns an error pointer sets that error on `finished` | `sched`sched_main.c:393 (callback), :1261-1276 (error or NULL from `run_job`) | read from source (v6.18.55) |

### 2.3 The objects a producer must create

| Step | What | Where | Tag |
|---|---|---|---|
| 1 | `DEV_QUERY` `GPU_INFO`, for `shader_present` and `tiler_present`: group creation refuses core masks outside them | `uapi`panthor_drm.h:408-431 (query), :738-811 (masks "should also be set in" `shader_present` / `tiler_present`); `PT`panthor_sched.c:3542-3550 (checks) | read from source (v6.18.55) |
| 2 | `VM_CREATE` (flags 0; `user_va_range` 0 lets the kernel choose and returns it). At `v6.18.65` a `VM_BIND` map above `user_va_range` is refused | `uapi`panthor_drm.h:436-464; v6.18.65 `PT`panthor_mmu.c (`range_overflows(op->va, op->size, vm->user_va_range)`) | read from source (v6.18.55, v6.18.65) |
| 3 | `BO_CREATE` for one small buffer that holds the command stream and the 64-bit wait value; `VM_BIND` (synchronous, no `DRM_PANTHOR_VM_BIND_ASYNC`) to map it; `BO_MMAP_OFFSET` and `mmap` of the DRM fd to write it from the CPU | `uapi`panthor_drm.h:582-591, :646-677, :682-691; `PT`panthor_drv.c:1270-1301 (sync bind) | read from source (v6.18.55) |
| 4 | `GROUP_CREATE` with one or two queues (`ringbuf_size` a power of two from 4 KiB to 64 KiB), priority `LOW` or `MEDIUM`, bound to the VM | `uapi`panthor_drm.h:696-706, :738-811; `PT`panthor_sched.c:3410-3411 (ring size), :3524-3550 | read from source (v6.18.55) |
| Tiler heap? | Not needed: `TILER_HEAP_CREATE` is a separate ioctl and `GROUP_CREATE` has no heap field. A command stream that only moves registers and waits or sets a sync value runs no tiler work | `uapi`panthor_drm.h:738-811, :944-977 | read from source (v6.18.55) for the fields; inferred that such a stream needs no heap |
| 5 | Syncobjs: generic `DRM_IOCTL_SYNCOBJ_CREATE` (plain, unsignalled) and, after the submit, `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD` | `core`drm_ioctl.c:699-704 | read from source (v6.18.55) |

### 2.4 Empty and sync-only jobs

| Question | Answer | Where | Tag |
|---|---|---|---|
| Is an empty command stream allowed? | Yes: `stream_size` and `stream_addr` both 0 ("serves as a synchronization point"). Size and address must be zero together; otherwise the address must be 64-byte aligned and the size 8-byte aligned | `uapi`panthor_drm.h:836-854; `PT`panthor_sched.c:3855-3863 | read from source (v6.18.55) |
| What fence does it signal? | It gets no fence of its own. `queue_run_job()` returns the queue's `last_fence`, so its `finished` signals when the queue's previous job is done. On a queue that never ran a job `last_fence` is NULL, and the scheduler signals `finished` at once (NULL `run_job` result) | `PT`panthor_sched.c:3897-3906 (no `done_fence` allocated), :3213-3216 (reuse), :3295-3296 (`last_fence` update); `sched`sched_main.c:1261-1276 | read from source (v6.18.55) |
| Can an empty job hold a fence? | Only through its wait ops, and those need a fence that already exists (2.2). An empty job therefore cannot make an unsignalled fence by itself | as above | inferred |
| Sync-only `VM_BIND`? | `DRM_PANTHOR_VM_BIND_OP_TYPE_SYNC_ONLY` with `DRM_PANTHOR_VM_BIND_ASYNC` is "just a synchronization point on a VM queue" and needs only a VM. It takes the same sync ops through the same submit context, so its signal ops install a real panthor `finished` fence. It has the same limit: nothing to wait on but existing fences | `uapi`panthor_drm.h:513-521; `PT`panthor_drv.c:1201-1268 | read from source (v6.18.55); "same limit" inferred |

### 2.5 From syncobj to `sync_file`

| Question | Answer | Where | Tag |
|---|---|---|---|
| Export | `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD` with `DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE` calls `drm_syncobj_export_sync_file()`: `drm_syncobj_find_fence(..., point, 0, ...)` then `sync_file_create()`; the fd is `O_CLOEXEC`. With `DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_TIMELINE` the point is taken from `args->point`, else 0 | `core`drm_syncobj.c:777-808, :881-910; `uapi`drm.h:940, :1265; `drivers/dma-buf/sync_file.c`:65-77 | read from source (v6.18.55) |
| Before the submit | Fails with `-EINVAL` (no fence in the syncobj, 2.2). Export must follow the `GROUP_SUBMIT` that carries the signal op, as [`panthor-source.md`](panthor-source.md) found at `v6.12` | `core`drm_syncobj.c:477-478 | read from source (v6.18.55) |
| Does `SYNCOBJ_SIGNAL` help? | No. `drm_syncobj_signal_ioctl` installs an already signalled stub fence (`drm_syncobj_assign_null_handle`); it does not signal a fence a job installed | `core`drm_syncobj.c:402-417, :1571-1602 | read from source (v6.18.55) |

### 2.6 How long a fence can stay unsignalled

| Question | Answer | Where | Tag |
|---|---|---|---|
| Job timeout | `JOB_TIMEOUT_MS` is 5000 and is the queue scheduler's `timeout` | `PT`panthor_sched.c:91, :3398 | read from source (v6.18.55) |
| Does the timeout run while a queue waits on a sync object? | Yes. The timeout is suspended while a queue is off its slot and not blocked, and kept running when it is blocked: "If the queue is blocked, we want to keep the timeout running, so we can detect unbounded waits and kill the group when that happens" | `PT`panthor_sched.c:1122-1129, :3260-3269; resumed when the queue is programmed, :1092-1095 | read from source (v6.18.55) |
| What happens at the timeout | `queue_timedout_job()` marks the group `timedout` and terminates it; `group_term_post_processing()` signals every in-flight job's `done_fence` with `-ETIMEDOUT` (`-EINVAL` for a fatal queue, `-ECANCELED` otherwise) | `PT`panthor_sched.c:3308-3341, :2081-2112 (error choice :2097-2102, signal :2110-2111 at `v6.18.55`) | read from source (v6.18.55) |
| How a blocked queue is noticed | When the firmware reports a queue blocked on `SYNC_WAIT`, the group is put on the scheduler's `waiting` list with the wait's address, reference value and condition (`>` or `<=`). `sync_upd_work` re-evaluates waiting groups by reading the sync value; it is queued on a `CSG_SYNC_UPDATE` event, after a group termination and after a reset | `PT`panthor_sched.c:1173-1200, :253-261, :2506-2534 (`gt ? value > ref : value <= ref` at :2524-2527), :2535-2575, :1644-1656 and :1731-1732 (`CSG_SYNC_UPDATE`), :2119, :2935 | read from source (v6.18.55) |
| Can a wait job be ended with an error on purpose? | Yes. `GROUP_DESTROY` marks the group `destroyed`; it is then evicted and terminated, and its in-flight fences signal with `-ECANCELED` (neither fatal nor timed out). The group cannot take new jobs after that (`group_can_run()` is false and job creation returns `-EINVAL`), so a new group is needed | `PT`panthor_sched.c:3661-3690, :1941-1947, :3886-3889, :2097-2102 | read from source (v6.18.55) |
| Third error path | A fault in the command stream sets `-EINVAL` on the faulting job's `done_fence` (`CS_INHERIT_FAULT` sets it on in-flight jobs up to the fault) | `PT`panthor_sched.c:1425-1440 | read from source (v6.18.55); using it on purpose not designed here |
| Net hold | A fence from a job that waits on a producer-written value can stay unsignalled about 5000 ms after the job starts running on the GPU, and then signals with `-ETIMEDOUT`. Scheduler dependencies (wait ops) are not timed, but they only chain to other existing fences, so they do not lengthen a hold the producer controls | from the rows above | inferred |

### 2.7 Command stream for a wait job (encoding read from Mesa's genxml)

| Item | Value | Where | Tag |
|---|---|---|---|
| Instruction size | 64 bits; opcode in bits 56-63 | `M`panfrost/genxml/v10.xml:584 | read from source (Mesa 26.3.2) |
| `MOVE48` | opcode 1; 48-bit immediate in bits 0-47, destination register in bits 48-55 | `M`panfrost/genxml/v10.xml:537, :592-596 | read from source (Mesa 26.3.2) |
| `SYNC_SET64` / `SYNC_ADD64` | opcodes 52 / 51; data register bits 32-39, address register bits 40-47, plus error-propagate, scope, wait mask and signal slot fields | `M`panfrost/genxml/v10.xml:572-573, :853-871 | read from source (Mesa 26.3.2) |
| `SYNC_WAIT64` | opcode 53; error-reject bit 0, condition bits 28-31, data register bits 32-39, address register bits 40-47 | `M`panfrost/genxml/v10.xml:574, :873-879; conditions at :492 | read from source (Mesa 26.3.2) |
| A wait job | `MOVE48` the wait value's GPU address into a register pair, `MOVE48` the reference `p - 1` into another, `SYNC_WAIT64` with condition "greater than". Four to six instructions | from the rows above; register pairs and the exact register file not read | inferred |
| Release from the CPU | Mesa panvk's `vkSetEvent` on CSF is only a CPU write of the event's sync value (`seqno = 1`), with no ioctl | `M`panfrost/vulkan/csf/panvk_vX_event.c:78-89 | read from source (Mesa 26.3.2) |
| Does the GPU see a CPU write? | Panvk relies on it. Whether the firmware re-checks a resident queue's wait by itself was not read (firmware, no source). For a group taken off its slot, the kernel re-checks only in `sync_upd_work` (row in 2.6), which a CPU write alone does not queue. A release that is also a GPU job (`SYNC_SET64` on a second queue of the same group) raises `CSG_SYNC_UPDATE` and is the path the kernel source covers | `PT`panthor_sched.c:1644-1656 | inferred; check on the board in the code item |

## 3. Mesa path (read from source, Mesa 26.3.2)

### 3.1 Gallium panfrost on panthor and `EGL_ANDROID_native_fence_sync`

| Question | Answer | Where | Tag |
|---|---|---|---|
| Is the panfrost gallium driver used for a panthor device? | Yes. The kmod layer maps kernel driver `panthor` to `panthor_kmod_ops`; the DRM target helper registers `panthor` as an alias of the panfrost screen; the pipe loader lists `panthor` among the drivers it loads; kmsro (display card plus a GPU render node) creates a panfrost render-only screen when the render device is `panthor` | `M`panfrost/lib/kmod/pan_kmod.c:24-33; `M`gallium/auxiliary/target-helpers/drm_helper.h:332-336; `M`gallium/auxiliary/pipe-loader/pipe_loader_drm.c:84, :382-383; `M`gallium/winsys/kmsro/drm/kmsro_drm_winsys.c:110-115 | read from source (Mesa 26.3.2) |
| Is `native_fence_fd` set? | Yes, without an architecture condition, in `panfrost_init_screen_caps()` | `M`gallium/drivers/panfrost/pan_screen.c:675, :912 | read from source (Mesa 26.3.2) |
| `fence_get_fd` | `panfrost_fence_get_fd()` exports the fence's syncobj with `pan_kmod_sync_export_file()`, which calls the device's sync provider's `export_sync_file`; for panthor that provider is `util_sync_provider_drm(fd)` (the generic syncobj ioctls) | `M`gallium/drivers/panfrost/pan_fence.c:56-64; `M`gallium/drivers/panfrost/pan_screen.c:1134; `M`panfrost/lib/kmod/pan_kmod.h:1121-1128; `M`panfrost/lib/kmod/panthor_kmod.c:341 | read from source (Mesa 26.3.2) |
| Which fence ends up in it? | On CSF, each batch submit signals a point of the VM's timeline syncobj, and that point is transferred to the context's binary syncobj; a flush's fence is a `sync_file` snapshot of the context syncobj | `M`gallium/drivers/panfrost/pan_csf.c:930-946, :752-753, :562; `M`gallium/drivers/panfrost/pan_fence.c:108-130 | read from source (Mesa 26.3.2) |
| In-fences | An in-fence fd is imported into a syncobj and becomes a wait op of the next submit | `M`gallium/drivers/panfrost/pan_csf.c:683-698 | read from source (Mesa 26.3.2) |
| Implicit sync promotion | Panthor kmod imports fences into exported dma-bufs with `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` and exports with `DMA_BUF_IOCTL_EXPORT_SYNC_FILE` (the promotion [`panthor-source.md`](panthor-source.md) said userspace must do) | `M`panfrost/lib/kmod/panthor_kmod.c:582-596, :689-698, :784-806 | read from source (Mesa 26.3.2); when it is called not read |
| EGL extension | `dri2_setup_screen()` sets `ANDROID_native_fence_sync` when `dri_fence_get_caps()` reports `__DRI_FENCE_CAP_NATIVE_FD`, which it does when the screen's `native_fence_fd` cap is set | `M`egl/drivers/dri2/egl_dri2.c:637, :650, :723-725; `M`gallium/frontends/dri/dri_helpers.c:81-90; `M`egl/main/eglapi.c:543 | read from source (Mesa 26.3.2) |
| Through which EGL platforms? | Every platform that calls `dri2_setup_screen()`: GBM (`platform_drm.c`), surfaceless, device, Wayland, X11, Android | `M`egl/drivers/dri2/platform_drm.c:716; `platform_surfaceless.c`:402; `platform_device.c`:350; `platform_wayland.c`:2817, :3315; `platform_x11.c`:1100; `platform_android.c`:1215 | read from source (Mesa 26.3.2) |
| When is the fd available? | `eglDupNativeFenceFDANDROID` returns the fd only after the rendering was flushed; before that it fails with `EGL_BAD_PARAMETER` | `M`egl/drivers/dri2/egl_dri2.c:2946-2970 | read from source (Mesa 26.3.2) |
| Can EGL hold the fence or make it fail on purpose? | Neither is in this path: the fence signals when the flushed GPU work finishes, and an error needs a GPU fault or the 5000 ms job timeout (2.6). A shader spinning on a CPU-written buffer would hold it, with the same 5000 ms cap; not read | from the rows above | inferred |

### 3.2 panvk (Vulkan)

| Question | Answer | Where | Tag |
|---|---|---|---|
| Extensions | `KHR_external_fence`, `KHR_external_fence_fd`, `KHR_external_semaphore_fd` and `KHR_timeline_semaphore` are advertised for every arch | `M`panfrost/vulkan/panvk_vX_physical_device.c:66-67, :71, :134 | read from source (Mesa 26.3.2) |
| Sync type | The DRM syncobj type built from the kmod sync provider; on arch 10 and later it has native timelines | `M`panfrost/vulkan/panvk_physical_device.c:367-397 (arch check at :382-383) | read from source (Mesa 26.3.2) |
| `SYNC_FD` | The runtime offers `VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_SYNC_FD_BIT` for binary semaphores only, when the sync type can export a `sync_file`; the export is `vk_drm_syncobj_export_sync_file()` | `M`vulkan/runtime/vk_semaphore.c:50-51, :71-72, :684; `M`vulkan/runtime/vk_drm_syncobj.c:421-430, :683 | read from source (Mesa 26.3.2) |
| Hold | `vkCmdWaitEvents` in a submit plus a host `vkSetEvent` (a CPU write, 2.7) holds the semaphore, under the same 5000 ms job timeout | `M`panfrost/vulkan/csf/panvk_vX_event.c:78-89 | read from source for `vkSetEvent`; the rest inferred |
| Error | Only by a GPU fault or the job timeout, which panvk would report as device loss | not read | inferred |

## 4. Options compared (inferred)

| | (a) raw panthor ioctls | (b) EGL helper process | (c) Vulkan |
|---|---|---|---|
| What runs on the board | drm-harness only | a C helper linked to libEGL + GBM or surfaceless, sending the fd to the harness | a helper linked to the Vulkan loader + panvk |
| Userspace needed on the board | none beyond the kernel and its GPU firmware | Mesa libEGL with panfrost (version unknown) and a way to build the helper | Vulkan loader and panvk |
| Fence handed over | the job's `finished` via syncobj export (2.5) | Mesa's syncobj export (3.1) | Mesa's syncobj export (3.2) |
| Hold for F1 and F4 | yes, until the producer writes the wait value, at most about 5000 ms after the job starts (2.6); a 4000 ms limit leaves a margin (inferred) | no: the fd exists only after flush and signals when the work ends | yes, with the same cap |
| Signal for F2 | `SYNC_SET64` job or CPU write (2.7) | n/a | `vkSetEvent` |
| Errored fence for F3a | yes: `GROUP_DESTROY` (`-ECANCELED`) at once, or the timeout (`-ETIMEDOUT`) | no controlled way | no controlled way (device loss) |
| Unsafe code | `drm` 0.15 already has safe `create_syncobj`, `syncobj_to_fd(handle, export_sync_file)`, `destroy_syncobj` on any `AsFd` device (read from source (drm 0.15.0): `drm-rs`control/mod.rs:829-849: `create_syncobj` at :829, `destroy_syncobj` at :835, `syncobj_to_fd` at :841). The panthor ioctls, the `mmap` of the buffer and the instruction words have no safe API: `rustix::ioctl::ioctl` is `unsafe` (`rustix` 1.1.6 `src/ioctl/mod.rs`:91). They would go into `composition-fd`, the one crate besides `composition-ffi` exempt from `#![forbid(unsafe_code)]` (read from source (repo): `CONTRIBUTING.md`:72-77; `crates/composition-fd/src/lib.rs`:15-45), as the `vgem` ioctls did; drm-harness stays `#![forbid(unsafe_code)]` (`tools/drm-harness/src/main.rs`:9) | the helper is C; the harness receives the fd over `SCM_RIGHTS`, which it already does for producer buffers and release fences (read from source (repo): `tools/drm-harness/src/producer.rs`:1-23) | `ash` or a C helper; either is new unsafe or new C |
| Risk | the command-stream encoding and the CPU-write release can only be checked on the board | a fence that is real but cannot serve F1, F3a or F4 | a new toolchain dependency for the same cap as (a) |
| Fits | F1, F2, F3a, F4 (hold up to the cap) | F2-like "real producer" latency only | F1, F2, F4 |

Verdict of the comparison: (a). It is the only option that gives both a
controlled hold and a controlled error, and it needs nothing on the board
beyond what the kernel already has. (b) is worth keeping only as a later
"real renderer" producer for latency, not as the in-fence source. (inferred)

## 5. Design sketch: `--fence-source panthor` (inferred; no code in this item)

Beside `SwSync` and `Vgem` in `tools/drm-harness/src/fence_source.rs`
(`Requested` at :21-26, `Choice` at :63-67, `VgemState` / `choose_vgem` at
:101-124, `VgemSource` at :221-306, `open_vgem` at :310-323; read from source
(repo)):

- **Name.** `Requested::Panthor`, parsed from `panthor` only (the usage error
  becomes "expected auto, sw_sync, vgem, panthor or none"). `auto` keeps its
  present rule and never picks it. `Choice::Panthor`, source line
  `FENCE-SOURCE panthor reason=opened`.
- **Opening.** Find the render node whose driver is `panthor`: the
  `composition_fd::vgem::find_card_node` / `driver_name` pattern
  (`crates/composition-fd/src/vgem.rs`:276-300, read from source (repo)),
  extended to `renderD*` nodes. Open it read-write; check `DRM_CAP_SYNCOBJ` is
  1 with `drm` 0.15's `get_driver_capability(DriverCapability::SyncObj)`
  (read from source (drm 0.15.0): `drm-rs`lib.rs:156, :306-309). Nothing is
  loaded or configured.
- **Setup** (new `composition_fd::panthor` module, unsafe there): `DEV_QUERY`
  GPU info; `VM_CREATE`; one `BO_CREATE` of one page holding the wait value
  (8 bytes) and the wait and release command streams; synchronous `VM_BIND`;
  `BO_MMAP_OFFSET` and `mmap`; `GROUP_CREATE` with two queues (0 = wait jobs,
  1 = release jobs), priority `MEDIUM`, core masks from the GPU info.
- **Timeline.** The wait value is the timeline. `create(point)` submits on
  queue 0 a job whose stream waits for `value > point - 1`, with a signal op
  on a new plain syncobj, then exports that syncobj as a `sync_file` and
  destroys the handle (the fd keeps the fence, [`panthor-source.md`](panthor-source.md)
  row "What does an exported fd hold?"). Jobs on one queue run in order, so
  points must be created in increasing order, as the scenarios do.
- **Signal.** `signal_to(point)` submits on queue 1 a job that sets the value to
  `point` (`SYNC_SET64`), so the kernel sees `CSG_SYNC_UPDATE` (2.6). A plain
  CPU write through the mapping is the fallback to test on the board.
  `signal_all()` sets `u32::MAX`.
- **Hold limit.** `hold_limit_ms()` returns `PANTHOR_HOLD_LIMIT_MS` =
  5000 ms (`JOB_TIMEOUT_MS`, read from source (v6.18.55)) less a 1000 ms margin,
  so 4000 ms (inferred). With the default `--hold-ms 5000`, `fence-hold`,
  `fence-timeout`, `implicit-hold` and `implicit-override` are BLOCKED through
  `blocked_by_hold_limit` (`tools/drm-harness/src/fences.rs`:374-393, read
  from source (repo)); runs on the board pass `--hold-ms 3000` or similar.
  `hold_over_limit` (`fence_source.rs`:167-176) words its reason for `vgem`
  ("signals its fences itself", `VGEM_HOLD_MARGIN_MS`); it would take the
  source's margin and wording as parameters, since a panthor fence ends with
  an error, not a plain signal.
- **Error case (F3a).** A new `FenceSource` method, for example
  `fn fail(&mut self, point: u32) -> io::Result<Option<i32>>`, default
  `Ok(None)` ("this source cannot signal an error", so `sw_sync` and `vgem`
  keep F3a BLOCKED). Panthor: `GROUP_DESTROY` while the point's job waits; the
  fence signals with `-ECANCELED` (2.6). The harness reads the status with
  `composition_fd::sync_file::file_info` (`crates/composition-fd/src/sync_file.rs`:125,
  read from source (repo)) and then creates a new group for later points.
- **Cleanup.** Every path ends with `signal_all()`, then `GROUP_DESTROY`,
  `VM_DESTROY` and closing the fd; a job still waiting is cancelled by the
  destroy at the latest, so no fence outlives the session (inferred from 2.6).
- **BLOCKED reasons** (`FENCE-SOURCE none reason=...`, same style as vgem):
  `panthor-not-present` (no render node with driver `panthor`),
  `panthor-lookup-failed-<kind>`, `panthor-permission-denied`,
  `panthor-open-failed-<kind>`, `panthor-no-syncobj` (cap 0),
  `panthor-setup-failed-<step>` (`dev-query`, `vm-create`, `bo-create`,
  `vm-bind`, `mmap`, `group-create`; e.g. GPU firmware not loaded),
  `panthor-group-unusable` (`GROUP_GET_STATE` reports timed out or fatal and a
  new group cannot be made). Holds over the limit are BLOCKED with the limit
  as above, never a pass.
- **Host tests with a fake** (no GPU on the host), mirroring the vgem tests
  (`fence_source.rs`:325-552): a `PanthorDevice` trait (`wait_job(point)`,
  `release(value)`, `cancel()`, `recreate()`) with a fake that records calls;
  tests for parsing by name only; every `PanthorState` to its reason line;
  "no panthor node" opens nothing; timeline order (points 1..3, `signal_to(2)`
  releases 1 and 2 only, repeated calls do not release again); `signal_all`
  idempotent; a failed export releases and keeps nothing pending;
  `hold_limit_ms() == Some(4000)` and `--hold-ms 5000` BLOCKED, 4000 allowed;
  `fail()` cancels, reports the errno and recreates the group, and the next
  `create` works; `sw_sync` and `vgem` keep `fail() == Ok(None)`. In
  `composition-fd`: ioctl numbers and struct sizes against the uapi header (as
  `vgem.rs` does), and the instruction words against the genxml bit layouts
  (2.7), all host-only.

Board checks that the code item would need (not run here): the wait job holds
and the release ends it; a CPU-write release; the error status after
`GROUP_DESTROY`; the actual hold before the timeout.

## 6. Feasibility verdict (final, after the board survey)

**Feasible with conditions** (portability evidence only, no M1-M3 claim).

What the surveys showed (sections 7 and 8): on both boards a render node is
bound to `panthor` 1.5.0, the CSF firmware loaded without a panthor error,
`DRM_CAP_SYNCOBJ` and the timeline cap are 1, `CONFIG_SYNC_FILE=y`, and the
lease user (root) can open the node. The conditions of the preliminary verdict
hold on both boards. What is not shown: no GPU job was ever submitted, so no
real job fence, wait, release or error status was seen. Exporting the
syncobj of a job needs a submit.

What a GPU-backed fence source in drm-harness would need:

1. **A way to submit a job.** drm-harness must carry its own raw panthor
   uAPI (option (a), section 5): `VM_CREATE`, `BO_CREATE`, `VM_BIND`,
   `GROUP_CREATE` of a compute group (no tiler heap), `GROUP_SUBMIT` with a
   syncobj as out-sync, and `GROUP_DESTROY`. It needs no Mesa, no libdrm and no
   compiler. That is the only route that works on both boards: nanopc-t6-2 has
   no Mesa or compiler at all.
2. **A command stream** the code builds itself: a `SYNC_WAIT` on a value in a
   producer-owned buffer, with the producer writing the value to release. This
   was read from source only; the Mali firmware's behaviour on a CPU write to
   a waited address is unconfirmed (section 9).
3. **A hold cap of about 4000 ms**, because panthor's job timeout is 5000 ms
   and keeps running while the queue waits (read from source). `--hold-ms`
   above that must report BLOCKED, with a reason naming the limit.
4. **The error case (F3a)** by `GROUP_DESTROY` while the job waits
   (`-ECANCELED`) or by letting it time out (`-ETIMEDOUT`); both inferred, to be
   checked on the board first.
5. **Access**: the render node must be openable (root, or the `render` group),
   and only the render node, never card0 or card1 master.
6. **Honest BLOCKED reasons** where the node, the cap, the firmware or the
   sync_file export is missing, so a board without panthor stays BLOCKED as now.
7. **Board checks before relying on it** (first board, then second): that the
   wait job holds, that the release ends it, the error status after
   `GROUP_DESTROY`, and how long the hold really lasts.

Two cheaper, narrower routes exist and do not replace item 1:

- The first board has Mesa 25.0.7 with `EGL_ANDROID_native_fence_sync`
  (observed). A GL client could export a real GPU fence from it, but with no
  hold and no error (option (b)); that could only give a quick real fence
  there, not F1/F2/F4 with a hold, and not F3a. The second board has no Mesa.
- Vulkan (option (c)) is not available on either board (no ICD).

Section 3 was read from Mesa 26.3.2 and the first board has 25.0.7; this does
not change the verdict, because the recommended route does not use Mesa.
The kernel readings (v6.18.55) match the first board's kernel exactly and the
second board's one stable release later.

## 7. Board survey: nanopc-t6

Read-only, over ssh, 2026-12-15 (after the liftoff rerun, same boot). Raw redacted outputs
are in `panthor-producer-nanopc-t6-2026-12-15/nanopc-t6/`.
Nothing was installed, loaded or changed, no display commit, no reboot, card0 not
opened. The probe (GET_VERSION, GET_CAP, one syncobj) is the same `probe.py` as on
the second board, run through python3 on stdin; nothing was left on the board.

- observed (nanopc-t6, 2026-12-15): kernel `6.18.55-current-rockchip64`, aarch64, Armbian 26.8.10 (trixie), boot at 2026-12-15 01:54 UTC (`uname.txt`).
- observed (nanopc-t6, 2026-12-15): `CONFIG_DRM_PANTHOR=m`, `CONFIG_DRM_PANFROST=m`, `CONFIG_DRM_SCHED=m`, `CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`, `# CONFIG_DRM_VGEM is not set` (`config.txt`).
- observed (nanopc-t6, 2026-12-15): panthor is card1 + renderD128 (by-path `platform-fb000000.gpu-card` / `-render`, DRIVER=panthor, compatible `rockchip,rk3588-mali`); card0 is rockchip-drm. Module `panthor` loaded (`dri.txt`, `dri-sysfs.txt`).
- observed (nanopc-t6, 2026-12-15): the lease user is root (uid 0), so it can open renderD128 (mode crw-rw---- root:render); a non-root user would need the `render` group (`dri.txt`).
- observed (nanopc-t6, 2026-12-15): kernel log: `Mali-G610 id 0xa867`, `CSF FW using interface v1.5.0`, `Initialized panthor 1.5.0 for fb000000.gpu on minor 1`, "Firmware protected mode entry not be supported, ignoring"; no panthor error line (`dmesg.txt`). Firmware files for several Mali architectures sit under `/lib/firmware/arm/mali/`.
- observed (nanopc-t6, 2026-12-15): **this board has Mesa**: Debian packages `libegl-mesa0`, `libgbm1`, `libgl1-mesa-dri`, `mesa-libgallium` at `25.0.7-2+deb13u1`, libdrm `2.4.124-2` (with `-dev`), `libvulkan1` (loader 1.4.309). The dri directory has `panfrost_dri.so`, `panthor_dri.so`, `rockchip_dri.so`. No Mesa Vulkan driver package, and no Vulkan ICD directory (`packages.txt`; the loader version string is partly redacted there by the IP rule).
- observed (nanopc-t6, 2026-12-15): `gcc` and `cc` are present, `python3` is present; `eglinfo`, `es2_info` and `glxinfo` exist only under the Debian arch-suffixed name `*.aarch64-linux-gnu` (from `mesa-utils-bin`); `vulkaninfo` and `modetest` are missing (`tools.txt`).
- observed (nanopc-t6, 2026-12-15): `eglinfo.aarch64-linux-gnu -p surfaceless` (already installed; surfaceless only, which opens the render node, not card0): EGL 1.5, vendor Mesa Project, renderer `Mali-G610 (Panfrost)`, Mesa `25.0.7-2+deb13u1`, and the surfaceless display extension list holds **`EGL_ANDROID_native_fence_sync`**, `EGL_KHR_fence_sync` and `EGL_KHR_wait_sync` (`eglinfo.txt`).
- observed (nanopc-t6, 2026-12-15): `VK_KHR_external_fence_fd` and `VK_KHR_external_semaphore_fd` are not observable: no `vulkaninfo`, no Mesa Vulkan ICD (panvk) installed.
- observed (nanopc-t6, 2026-12-15): probe on renderD128: GET_VERSION `panthor 1.5.0` "Panthor DRM driver"; `DRM_CAP_SYNCOBJ` = 1; `DRM_CAP_SYNCOBJ_TIMELINE` = 1; one unsignalled, never-submitted syncobj: CREATE ok, HANDLE_TO_FD with EXPORT_SYNC_FILE returned **EINVAL**, DESTROY ok (`probe-output.txt`).
- observed (nanopc-t6, 2026-12-15): a Mesa 26.2.1 source/build tree and GL test binaries from earlier yakogl work exist under root's home (library files found by `find`); they were not run.
- inferred: EINVAL on the empty syncobj is the expected "no fence attached yet" answer, as on the second board; it says nothing against a real job fence.
- inferred: unlike the second board, EGL fence export (option (b)) is observable here today: a GL client on surfaceless Panfrost can call `eglCreateSyncKHR(EGL_SYNC_NATIVE_FENCE_ANDROID)` and `eglDupNativeFenceFDANDROID`. Not tried, because it submits a GPU job (non-goal for this read-only survey).

### Difference from the source reading

- observed vs read from source: the board's Mesa is **25.0.7** (Debian), not the 26.3.2 section 3 was read from. The EGL extension `EGL_ANDROID_native_fence_sync` is there on 25.0.7, so the option (b) conclusion needs no change; the finer details of section 3 (file and function names) are not confirmed for 25.0.7. (read from source: 26.3.2; observed: 25.0.7)
- observed vs read from source: the kernel is `6.18.55` here and `6.18.65` on the second board; section 2 was read from `v6.18.55`, so it matches this board exactly and the second board one stable release later (not diffed).

Results: see the list above.

## 8. Board survey: nanopc-t6-2

Done by item `survey-t6-2`, 2026-12-15 (read-only, same rules, no re-survey here). Raw redacted
outputs and the item's notes: `panthor-producer-nanopc-t6-2026-12-15/nanopc-t6-2/`.

- observed (nanopc-t6-2, 2026-12-15): kernel `6.18.65-current-rockchip64` (`uname.txt`).
- observed (nanopc-t6-2, 2026-12-15): `CONFIG_DRM_PANTHOR=m`, `CONFIG_DRM_PANFROST=m`, `CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`, `# CONFIG_DRM_VGEM is not set` (`config.txt`).
- observed (nanopc-t6-2, 2026-12-15): panthor is card1 + renderD128, DRIVER=panthor, compatible `rockchip,rk3588-mali`; card0 is rockchip-drm.
- observed (nanopc-t6-2, 2026-12-15): kernel log: `Mali-G610 id 0xa867`, CSF firmware interface v1.5.0, `Initialized panthor 1.5.0 for fb000000.gpu on minor 1`, "Firmware protected mode entry not be supported, ignoring".
- observed (nanopc-t6-2, 2026-12-15): **no Mesa**: none of libegl1, libgbm1, libgl1-mesa-dri, mesa-vulkan-drivers, libvulkan1 installed; no libEGL, libgbm, libvulkan, panfrost_dri or libGLES file on the root filesystem; no libdrm package. `eglinfo`, `es2_info`, `vulkaninfo`, `modetest`, `gcc` and `cc` are missing, so `EGL_ANDROID_native_fence_sync`, `VK_KHR_external_fence_fd` and `VK_KHR_external_semaphore_fd` are not observable there (`packages.txt`, `tools.txt`).
- observed (nanopc-t6-2, 2026-12-15): probe on renderD128 (python3 ctypes via stdin; `probe.py`): GET_VERSION `panthor 1.5.0`; `DRM_CAP_SYNCOBJ` = 1; `DRM_CAP_SYNCOBJ_TIMELINE` = 1; syncobj CREATE ok, HANDLE_TO_FD EXPORT_SYNC_FILE EINVAL, DESTROY ok (`probe-output.txt`).
- inferred: the same reading as for the first board (EINVAL is "no fence attached yet"). The second board has no userspace to submit a job today.

### Comparison

| | nanopc-t6 | nanopc-t6-2 |
|---|---|---|
| kernel | 6.18.55 | 6.18.65 |
| panthor / render node | 1.5.0, renderD128 | 1.5.0, renderD128 |
| SW_SYNC / VGEM | unset / unset | unset / unset |
| DRM_CAP_SYNCOBJ / TIMELINE | 1 / 1 | 1 / 1 |
| syncobj to sync_file, empty | EINVAL | EINVAL |
| Mesa | 25.0.7 (panfrost, panthor dri) | none |
| `EGL_ANDROID_native_fence_sync` | present (surfaceless) | not observable |
| Vulkan ICD / `VK_KHR_external_*_fd` | none / not observable | none / not observable |
| gcc, python3 | yes, yes | no, yes |

## 9. Not read, not claimed

- Armbian's patches to the board kernels; the boards' Mesa versions and build
  options (whether panfrost, EGL GBM/surfaceless/device and panvk are built).
- The Mali CSF firmware: whether it re-evaluates a resident queue's
  `SYNC_WAIT` after a CPU write; the register file and register-pair rules of
  `MOVE48` beyond the genxml fields.
- Whether a group taken off its slot while blocked keeps its timeout exactly
  as read; the exact start of the 5000 ms window (read from source: the value only) for the second and later
  jobs of a queue.
- `panthor_postclose` (what closing the fd does to groups still waiting).
- Any timing, throughput or hardware behaviour.
