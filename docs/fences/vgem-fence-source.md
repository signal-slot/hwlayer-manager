# vgem fences and sync_file export on the Raspberry Pi kernels: what the source says

Supports the plan to give `drm-harness` a fence source for kernels without
`CONFIG_SW_SYNC` (the Pi OS kernels of the Raspberry Pi 5 and 4, see
[in-fence-rpi5-2026-12-12.md](in-fence-rpi5-2026-12-12.md) and
[in-fence-rpi4-2026-12-12.md](in-fence-rpi4-2026-12-12.md)). Host reading only.
No board, no ssh, no module was touched. Nothing here is a hardware claim and
nothing here is an M1, M2 or M3 claim. The ioctl export side is in
[dma-buf-export-sync-file-source.md](dma-buf-export-sync-file-source.md) (v6.6);
the v3d producer side is in [v3d-source.md](v3d-source.md) (v6.6). This page
re-reads the export and v3d parts on the Pi branches only where they matter.

## Pin

Both branches of `github.com/raspberrypi/linux`, resolved through the GitHub
commits API on 2026-12-13:

| Branch | Head commit | Committer date |
| --- | --- | --- |
| `rpi-6.18.y` | `7b0090ac2e6ef164e94320a1a8e1617f542510f7` | 2026-12-11 |
| `rpi-6.12.y` | `02212865b4a1d97d139e83643b9c740ff1784458` | 2026-12-08 |

Files were fetched one at a time with `curl` from
`raw.githubusercontent.com/raspberrypi/linux/<commit>/<path>` into `$TMPDIR` on
2026-12-13 (no clone), the same paths on both branches unless stated:

- vgem: `drivers/gpu/drm/vgem/vgem_fence.c`, `vgem_drv.c`, `vgem_drv.h`,
  `include/uapi/drm/vgem_drm.h`.
- Config: `arch/arm64/configs/bcm2711_defconfig`, `bcm2712_defconfig`,
  `drivers/gpu/drm/Kconfig`, `drivers/dma-buf/Kconfig`.
- Core, for the questions below: `drivers/dma-buf/dma-buf.c`,
  `drivers/gpu/drm/drm_ioctl.c`, `include/drm/drm_gem_shmem_helper.h`,
  `include/linux/dma-resv.h` (6.18 only).
- v3d and syncobj, 6.18 only: `drivers/gpu/drm/v3d/v3d_submit.c`,
  `v3d_sched.c`, `drivers/gpu/drm/drm_syncobj.c`.

Not read: `dma-resv.c`, `sync_file.c`, `drm_gem.c`, `drm_prime.c` bodies, the
GPU scheduler (`sched_main.c`, `sched_entity.c`), any vendor patch outside the
files above, the userspace stack.

Tags: **read from source (rpi-6.18.y@7b0090ac)** and **read from source
(rpi-6.12.y@02212865)** name the branch and commit the statement was read at.
"both" means identical text on both. **inferred** is a conclusion from them,
from an unread file or from memory; it was not seen to happen.

## 1. Config: is vgem built, is the export ioctl compiled in

| Statement | Tag |
| --- | --- |
| `bcm2711_defconfig` and `bcm2712_defconfig` contain no `CONFIG_DRM_VGEM` line, neither `=y`/`=m` nor `# ... is not set`. `CONFIG_DRM_VGEM` is therefore not enabled by the defconfig. | read from source (rpi-6.18.y@7b0090ac), (rpi-6.12.y@02212865): all four defconfig files |
| The same four files contain no `CONFIG_SYNC_FILE` line, no `CONFIG_SW_SYNC` line and no `CONFIG_DMABUF_SELFTESTS` line. | read from source (rpi-6.18.y@7b0090ac), (rpi-6.12.y@02212865) |
| The same four files set `CONFIG_UDMABUF=y` and `CONFIG_DMABUF_HEAPS=y` (6.18: bcm2711 line 1523-1524, bcm2712 1524-1525; 6.12: bcm2711 1494-1495, bcm2712 1496-1497). | read from source (rpi-6.18.y@7b0090ac), (rpi-6.12.y@02212865) |
| `config DRM_VGEM` is `tristate "Virtual GEM provider"`, `depends on DRM && MMU`, `select DRM_GEM_SHMEM_HELPER`. Its default is not `y`, so with no defconfig line it is off unless something else selects it (inferred: nothing in the files read does). | read from source, both (`drivers/gpu/drm/Kconfig:287-294` on 6.18; the block diffs equal on 6.12) |
| `config DRM` has `select SYNC_FILE` (6.18 `Kconfig:15`, 6.12 `Kconfig:18`). `SYNC_FILE` is a `bool` with `default n` (`drivers/dma-buf/Kconfig`). So `CONFIG_SYNC_FILE=y` follows from `CONFIG_DRM` being enabled; the defconfig needs no explicit line. That the built kernels have it is inferred, since the defconfig is not the final `.config`. | read from source (rpi-6.18.y@7b0090ac), (rpi-6.12.y@02212865) for the select; inferred for the built kernel |
| `SW_SYNC` is `bool`, `default n`, `depends on SYNC_FILE` and `depends on DEBUG_FS`. A module cannot provide it; it needs a kernel rebuild. This matches the recorded `# CONFIG_SW_SYNC is not set`. | read from source, both (`drivers/dma-buf/Kconfig`; the `SYNC_FILE` block diffs equal on 6.12 and the `SW_SYNC` line is present there) |
| Consequence for vgem: the stock defconfig does not build vgem at all. Whether a Pi OS kernel ships `vgem.ko` is a property of the distribution kernel config and package, which this page cannot read. The board survey settles it (`modinfo`, `/lib/modules`); nothing here does. | inferred |

## 2. UAPI: ioctl numbers and structs

`include/uapi/drm/vgem_drm.h` is byte-identical on both branches (diff
empty). (read from source, both)

| Statement | Tag |
| --- | --- |
| `DRM_VGEM_FENCE_ATTACH` is `0x1` and `DRM_VGEM_FENCE_SIGNAL` is `0x2`, offsets from `DRM_COMMAND_BASE`. | read from source, both (`vgem_drm.h`) |
| `DRM_IOCTL_VGEM_FENCE_ATTACH` is `DRM_IOWR(DRM_COMMAND_BASE + 0x1, struct drm_vgem_fence_attach)`; `DRM_IOCTL_VGEM_FENCE_SIGNAL` is `DRM_IOW(DRM_COMMAND_BASE + 0x2, struct drm_vgem_fence_signal)`. | read from source, both |
| `struct drm_vgem_fence_attach { __u32 handle; __u32 flags; __u32 out_fence; __u32 pad; }`, 16 bytes. `VGEM_FENCE_WRITE` is `0x1` and is the only flag. `out_fence` is written by the kernel. | read from source, both |
| `struct drm_vgem_fence_signal { __u32 fence; __u32 flags; }`, 8 bytes. `flags` must be zero. | read from source, both (`vgem_drm.h`; `vgem_fence.c:199`) |
| The numeric ioctl codes (the `_IOC` value with `DRM_IOCTL_BASE` `'d'` and `DRM_COMMAND_BASE` `0x40`) are not spelled out in the sources read; `DRM_COMMAND_BASE` lives in `drm.h`, not read. Computed: ATTACH `0xC0106441`, SIGNAL `0x40086442`. | inferred |

`out_fence` is a per-open-file idr id (starting at 1), not a file descriptor.
It is only valid on the same DRM fd that attached it. (read from source, both:
`vgem_fence.c:157`, `vgem_fence_open` `idr_init_base(..., 1)`, `vgem_drv.h`
`struct vgem_file`)

## 3. Attach and signal semantics

Read from `vgem_fence.c`; the two branches differ only in kernel API
renames (`timer_delete_sync` vs `del_timer_sync`, `timer_container_of` vs
`from_timer`) and 6.12 additionally has `fence_value_str` and
`timeline_value_str` debug hooks. Behaviour is the same.

| Statement | Tag |
| --- | --- |
| Attach with any flag other than `VGEM_FENCE_WRITE`, or with `pad != 0`, returns `-EINVAL`. An unknown handle returns `-ENOENT`. | read from source, both (`vgem_fence.c:122-130`) |
| The fence is created before the conflict check. It is a plain `dma_fence` with driver name `vgem`, timeline name `unbound`, a fresh fence context each time (`dma_fence_context_alloc(1)`) and seqno 1. | read from source, both (`vgem_fence.c:38-46, 78-80`) |
| **Conflict check, EBUSY.** `usage = dma_resv_usage_rw(flags & VGEM_FENCE_WRITE)`; `if (!dma_resv_test_signaled(resv, usage)) return -EBUSY`. `dma_resv_usage_rw(true)` is `DMA_RESV_USAGE_READ` and `dma_resv_usage_rw(false)` is `DMA_RESV_USAGE_WRITE`. So attach with `VGEM_FENCE_WRITE` is refused if any unsignalled fence of usage `<= READ` (writers and readers) is on the BO; attach without it is refused if an unsignalled writer is. The header comment says the same ("an exclusive fence when adding a read, or any fence when adding a write"). The check is not under the resv lock (it runs before `dma_resv_lock`). | read from source, both (`vgem_fence.c:138-144`, `dma-resv.h:126-135` on 6.18); that `test_signaled` at usage U sees fences stored with usage `<= U` is in `dma-resv.c`, not read: inferred |
| On `-EBUSY` the fence just created is signalled and dropped, so a refused attach leaves nothing behind. | read from source, both (`vgem_fence.c:164-168`) |
| **How the fence enters the dma_resv.** `dma_resv_lock`, `dma_resv_reserve_fences(resv, 1)`, then `dma_resv_add_fence(resv, fence, usage)` with usage `DMA_RESV_USAGE_WRITE` when `VGEM_FENCE_WRITE` is set, else `DMA_RESV_USAGE_READ`; `dma_resv_unlock`. The resv is `obj->resv` of the GEM object, which for an exported dma-buf is the dma-buf's resv (inferred: standard prime export shares `obj->resv`; `drm_prime.c` not read). | read from source, both (`vgem_fence.c:139-152`); inferred for the sharing |
| The fence is recorded in the file's idr and the idr id is returned in `out_fence`. If idr allocation fails the fence is signalled and dropped, but it has already been added to the resv (signalled by then). | read from source, both (`vgem_fence.c:154-168`) |
| **Auto-signal.** `#define VGEM_FENCE_TIMEOUT (10*HZ)`: ten seconds. `vgem_fence_create` arms a timer with `mod_timer(&fence->timer, jiffies + VGEM_FENCE_TIMEOUT)`; the timer handler calls `dma_fence_signal`. The source comment: "force the fence to expire within 10s to prevent driver hangs". The timer starts at creation, i.e. before the conflict check and before the fence is visible. The timer has no flag to disable or extend it. | read from source, both (`vgem_fence.c:30, 62-67, 82-85`) |
| **Signal.** `flags != 0` is `-EINVAL`. The id is looked up and replaced by NULL with `idr_replace`: an unknown or already-consumed id returns `-ENOENT` (an idr error pointer is returned as is). If the fence is already signalled (the 10 s timer won) the ioctl still signals (a no-op) and returns `-ETIMEDOUT`. Otherwise it signals and returns 0. An id can be signalled once. | read from source, both (`vgem_fence.c:199-215`) |
| **Close.** When the DRM fd is closed every still-recorded fence is signalled and put. A harness that dies releases its holds. | read from source, both (`vgem_fence_close`, `vgem_fence.c:226-238`) |
| A held fence therefore lasts at most about 10 s from attach. Any harness step that holds a plane or commit on it must be shorter than that, and any "held for" time a run records is bounded by it. The 10 s is a constant read from source, not a measurement. | inferred from the line above |

## 4. Which ioctls the render node allows; dumb BOs and PRIME on vgem

| Statement | Tag |
| --- | --- |
| `vgem_ioctls[]` has exactly the two driver ioctls, both `DRM_RENDER_ALLOW`: `DRM_IOCTL_DEF_DRV(VGEM_FENCE_ATTACH, ..., DRM_RENDER_ALLOW)` and `DRM_IOCTL_DEF_DRV(VGEM_FENCE_SIGNAL, ..., DRM_RENDER_ALLOW)`. | read from source, both (`vgem_drv.c:86-89`) |
| `driver_features = DRIVER_GEM \| DRIVER_RENDER`: there is a render node and no `DRIVER_MODESET`/`DRIVER_ATOMIC`. So vgem is not a KMS device and has no primary-node display role. | read from source, both (`vgem_drv.c:110-112`) |
| `DRM_IOCTL_PRIME_HANDLE_TO_FD` and `DRM_IOCTL_PRIME_FD_TO_HANDLE` are `DRM_RENDER_ALLOW` in the core table. | read from source, both (`drm_ioctl.c`: 6.18 lines 661-662, 6.12 lines 610-611) |
| `DRM_IOCTL_MODE_CREATE_DUMB`, `MAP_DUMB` and `DESTROY_DUMB` are listed with flags `0`, i.e. **not** `DRM_RENDER_ALLOW`, in the core table. Whether the dispatcher lets a render node through for a `DRIVER_RENDER` driver without that flag is decided in `drm_ioctl()` (`drm_ioctl_permit`), not read: inferred that DUMB_CREATE must be issued on the **primary** node (`/dev/dri/cardN` of vgem), not on `renderD*`, and that a render-only seat may not be able to. The survey or the fd-vgem code should try card then render. | read from source, both for the table (`drm_ioctl.c`: 6.18 lines 689-691, 6.12 lines 636-638); inferred for the consequence |
| vgem uses `DRM_GEM_SHMEM_DRIVER_OPS`, which on 6.18 expands to `.gem_prime_import = drm_gem_shmem_prime_import_no_map` and `.dumb_create = drm_gem_shmem_dumb_create`, and on 6.12 to `.gem_prime_import_sg_table = drm_gem_shmem_prime_import_sg_table` and the same `.dumb_create`. On both, `dumb_create` is the shmem helper. vgem has no `gem_prime_export` of its own and no `prime_handle_to_fd` hook; export therefore uses the core default (inferred, `drm_prime.c` not read). | read from source, both (`drm_gem_shmem_helper.h`, `vgem_drv.c:110-125`); inferred for the export |
| `vgem_gem_create_object` sets `map_wc = true` ("vgem doesn't have any begin/end cpu access ioctls, therefore must use coherent memory or dma-buf sharing just wont work"). | read from source, both (`vgem_drv.c:93-108`) |
| The device is created at module init: 6.18 as a `faux_device` named `vgem`, 6.12 as a platform device named `vgem`, and registered with `drm_dev_register`. Unload (`vgem_exit`) unregisters it again. | read from source, both (`vgem_drv.c` `vgem_init`/`vgem_exit`) |
| Sequence a userspace tool would use: open vgem, `CREATE_DUMB`, `PRIME_HANDLE_TO_FD` (a dma-buf fd), `VGEM_FENCE_ATTACH` on the handle (a fence enters that dma-buf's resv), `DMA_BUF_IOCTL_EXPORT_SYNC_FILE` on the dma-buf fd, later `VGEM_FENCE_SIGNAL`. | inferred from the rows above |

A vgem dma-buf is a shmem BO on the host side. Whether the display driver of
either Pi can import and scan out such a buffer (vc4 on the 4 and 5) is a
separate question and not answered here; the fence only has to ride
`IN_FENCE_FD`, which the commit takes from a sync_file fd regardless of which
BO it came from. (inferred)

## 5. What DMA_BUF_IOCTL_EXPORT_SYNC_FILE returns on a vgem BO

`dma_buf_export_sync_file` reads the same on both branches in the parts that
matter (6.18 `dma-buf.c:410-440`; 6.12 text checked for the same lines).

| Statement | Tag |
| --- | --- |
| The function and its dispatch sit in `#if IS_ENABLED(CONFIG_SYNC_FILE)`; without it the ioctl is `-ENOTTY`. With `CONFIG_DRM` selecting `SYNC_FILE` (section 1) it is compiled in on a DRM kernel. | read from source, both |
| Flags other than `DMA_BUF_SYNC_RW`, and zero flags, return `-EINVAL`. The new fd is `O_CLOEXEC`. | read from source, both |
| `usage = dma_resv_usage_rw(flags & DMA_BUF_SYNC_WRITE)` then `dma_resv_get_singleton(dmabuf->resv, usage, &fence)`; a NULL result becomes `dma_fence_get_stub()` (an already-signalled fence), then `sync_file_create(fence)`. | read from source, both (`dma-buf.c`) |
| So with `DMA_BUF_SYNC_READ` only: usage is `DMA_RESV_USAGE_WRITE`, the singleton covers the writers of the BO. A vgem fence attached with `VGEM_FENCE_WRITE` (stored as `USAGE_WRITE`) **is** included and the exported sync_file is unsignalled until vgem signals it (or 10 s pass). A vgem fence attached without the flag (stored as `USAGE_READ`) is **not** included in a `DMA_BUF_SYNC_READ` export; that export returns the stub, already signalled. It would be included by an export with `DMA_BUF_SYNC_WRITE`. | read from source, both for the code path; inferred for the filtering rule (`dma-resv.c` not read, see the v6.6 page for the same inference) |
| With one fence in the set `dma_resv_get_singleton` returns that fence (inferred: `dma-resv.c` not read); the sync_file then wraps the vgem fence directly. With several it returns a `dma_fence_array` (inferred). | inferred |
| The sync_file is a snapshot: signalling the vgem fence later makes the sync_file signalled, but a fence attached after the export is not in it. | read from source (header comment of the export struct, v6.6 page) and inferred for vgem |
| To get a fence usable as `IN_FENCE_FD` for the first plane commit, the hold should therefore be attached with `VGEM_FENCE_WRITE` and exported with `DMA_BUF_SYNC_READ` (or with WRITE for either). | inferred |
| The import side of the implicit hold: `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` stores into the same resv (6.12 text: `usage = WRITE ? USAGE_WRITE : USAGE_READ`, `dma-buf.c:431-432`). It is not needed to export a vgem fence. | read from source (rpi-6.12.y@02212865) |

Which fence a KMS driver's `prepare_fb` picks up from the BO's resv when the
BO is a vgem BO is the subject of
[implicit-sync-prepare-fb-source.md](implicit-sync-prepare-fb-source.md);
whether vc4 does it was not read here.

## 6. v3d as the alternative (rpi-6.18.y)

Question: can userspace make a v3d job fence that stays unsignalled until it
says so?

| Statement | Tag |
| --- | --- |
| `v3d_job_init` takes wait dependencies only from syncobj handles (`drm_sched_job_add_syncobj_dependency(&job->base, file_priv, in_sync or in.handle, 0)`); an error other than `-ENOENT` aborts the submit. | read from source (rpi-6.18.y@7b0090ac) (`v3d_submit.c:182-221`) |
| `v3d_push_job` does `drm_sched_job_arm`, takes `done_fence = &job->base.s_fence->finished`, then `drm_sched_entity_push_job`. The job's fence is the scheduler's finished fence; no ioctl signals it. It signals when the job's `run_job` fence completes. | read from source (rpi-6.18.y@7b0090ac) (`v3d_submit.c:244-256`) |
| The done fence is written into the out syncobj with `drm_syncobj_replace_fence` and attached to the BO resvs by `v3d_attach_fences_and_unlock_reservation`. | read from source (rpi-6.18.y@7b0090ac) (`v3d_submit.c:284-293`; attach function seen, body not read) |
| CPU jobs (`v3d_cpu_job_run`) are synchronous: "Synchronous operation, so no fence to wait on" and `return NULL`. Same for the cache-clean job. So a CPU job gives no held fence. | read from source (rpi-6.18.y@7b0090ac) (`v3d_sched.c:705-740`) |
| A job fence can be held unsignalled only by making the job wait on another unsignalled dependency (a syncobj point), or by a GPU job that takes long. The first needs a userspace-controlled fence to begin with (the thing being sought); the second is not on-demand, and the hang timeouts (`timedout_job` hooks) reset a stuck GPU job. So v3d gives no release-at-will fence. A job waiting on a syncobj with no fence yet is refused or skipped, see the next section. | inferred from the rows above |
| v3d is also GPU-and-userspace-stack dependent (v3d command lists need a valid CL, Mesa or hand-written), a much larger surface than vgem's two ioctls. | inferred |

## 7. DRM syncobj export: an unsubmitted point has no sync_file

| Statement | Tag |
| --- | --- |
| `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD` with `DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE` calls `drm_syncobj_export_sync_file`, which calls `drm_syncobj_find_fence(file, handle, point, 0, &fence)` and then `sync_file_create(fence)`. | read from source (rpi-6.18.y@7b0090ac) (`drm_syncobj.c:788-818, 900-914`) |
| `drm_syncobj_find_fence` with flags `0` (no `WAIT_FOR_SUBMIT`) on a syncobj that holds no fence goes to `ret = -EINVAL` and returns without waiting. So an unsignalled, never-submitted syncobj (or timeline point not yet added) cannot be turned into a sync_file: the ioctl fails with `-EINVAL`. | read from source (rpi-6.18.y@7b0090ac) (`drm_syncobj.c:447-496`, flags `0` at line 799) |
| A syncobj becomes exportable only after something replaces or adds a fence in it. `DRM_IOCTL_SYNCOBJ_CREATE` plain makes an empty one; `SYNCOBJ_TRANSFER`/`SIGNAL` give it a stub or existing fence. A userspace-held unsignalled fence from syncobj alone is not available. | `SIGNAL`/`CREATE` paths not read: inferred |
| Importing a sync_file into a syncobj and re-exporting only passes along a fence that already exists. | inferred |

## 8. Result of the reading

- Source-wise vgem is the one candidate that offers userspace-controlled
  attach, hold and release of a fence on a dma-buf, via two render-allowed
  ioctls and the standard export; v3d and syncobj do not. (read from source
  as detailed above, conclusion inferred)
- The stock defconfigs do not enable `DRM_VGEM`. Usability on the boards is
  entirely a question of whether the installed Pi OS kernel ships `vgem.ko` or
  has it built in; this page cannot answer that. If it does not, there is no
  fence source without changing the kernel config and BLOCKED stays. (inferred)
- Constraints for any implementation: the hold lasts at most 10 s; attach with
  `VGEM_FENCE_WRITE` and export with `DMA_BUF_SYNC_READ`; the fence id is
  per DRM fd, so one fd must keep the attach and signal; `CREATE_DUMB` is
  probably needed on the card node; the module must be unloaded again if the
  harness loaded it. (inferred, sources as above)
- Nothing on this page was run. No timing is measured.
