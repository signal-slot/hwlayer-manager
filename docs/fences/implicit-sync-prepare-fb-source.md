# Implicit fences, IMPORT_SYNC_FILE and the explicit override on Linux 6.12 and Rockchip VOP2, read from source

Supports the harness scenarios `implicit-hold` and `implicit-override` and
[docs/sync-fences.md](../sync-fences.md) §3.2. It extends
[implicit-sync.md](implicit-sync.md) (read at v6.6) and
[dma-buf-export-sync-file-source.md](dma-buf-export-sync-file-source.md) to
v6.12, the base of the OK3572-C vendor kernel (6.12.58). Nothing here was run.
No board was used and no kernel was booted, so there is no hardware, vkms, M1,
M2 or M3 claim. Every figure below is a source line number, not a
measurement; nothing was timed and nothing is "not measured" except where
said.

## Pin

- Tag: `v6.12` of the stable kernel tree (`linux.git`), commit
  `adc218676eef25575469234709c2d87185ca223a` (the tag dereferences to it;
  commit date 2024-11-17). Read from a shallow clone (`--depth 1 --branch
  v6.12`) made on 2026-12-12; line numbers are of that checkout.
- Files read: `drivers/dma-buf/dma-buf.c`, `drivers/dma-buf/dma-resv.c`,
  `include/linux/dma-resv.h`, `include/uapi/linux/dma-buf.h`,
  `drivers/gpu/drm/drm_gem_atomic_helper.c`,
  `drivers/gpu/drm/drm_atomic_helper.c`, `drivers/gpu/drm/drm_atomic_uapi.c`,
  `drivers/gpu/drm/drm_prime.c`,
  `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`,
  `drivers/gpu/drm/rockchip/rockchip_drm_fb.c`,
  `drivers/gpu/drm/rockchip/rockchip_drm_gem.c`,
  `drivers/gpu/drm/rockchip/rockchip_drm_drv.c`. Only the passages cited
  were read; the rest of those files was searched with `grep`, not read.

Tags: **read from source (v6.12, file:line)** names the file and line at that
tag, directory omitted. **inferred** follows from the reads but is not itself
in the text read. **not read** marks what was not looked at.

## 1. IMPORT_SYNC_FILE: WRITE versus READ

| Statement | Tag |
| --- | --- |
| `dma_buf_import_sync_file` rejects any flag outside `DMA_BUF_SYNC_RW` and rejects zero flags, both with `-EINVAL`; an fd that is not a `sync_file` also gives `-EINVAL`. | read from source (v6.12, dma-buf.c:421-429) |
| `DMA_BUF_SYNC_WRITE` set: usage `DMA_RESV_USAGE_WRITE`; otherwise `DMA_RESV_USAGE_READ`. This is the inverse of `dma_resv_usage_rw()`, which is for the wait side. | read from source (v6.12, dma-buf.c:431-432) |
| Each fence of the (unwrapped) sync_file is added to `dmabuf->resv` with that usage, under `dma_resv_lock`. A sync_file with no fences does nothing and returns 0. | read from source (v6.12, dma-buf.c:434-448) |
| `DMA_RESV_USAGE_*` are ordered `KERNEL`, `WRITE`, `READ`, `BOOKKEEP`. `WRITE` is documented as the implicit write dependency, `READ` as the implicit read dependency. | read from source (v6.12, dma-resv.h:84, 92, 100, 116) |
| `dma_resv_usage_rw(write)` returns `DMA_RESV_USAGE_READ` for true and `DMA_RESV_USAGE_WRITE` for false: a new writer waits for readers and writers, a new reader for writers only. Export uses it at dma-buf.c:374. | read from source (v6.12, dma-resv.h:126-139; dma-buf.c:374) |
| An iterator started with usage U yields a fence only if its stored usage is `<= U`: the skip test is `fence_usage > cursor->usage`. So a wait or collect with `WRITE` sees `KERNEL` and `WRITE` fences and skips `READ` and `BOOKKEEP` ones; with `READ` it sees all but `BOOKKEEP`. | read from source (v6.12, dma-resv.c:507; locked variant; the unlocked variant tests `cursor->usage >= cursor->fence_usage` at dma-resv.c:402) |
| Dispatch of both ioctls is in `dma_buf_ioctl`. | read from source (v6.12, dma-buf.c:501, 503) |

Correction to an earlier note: `dma-buf-export-sync-file-source.md` §2 says
`dma_resv_usage_rw` "returns the write usage for true". At v6.12 it returns
the READ usage for true (dma-resv.h:138). The conclusion there (READ flag
selects the writers, WRITE flag selects writers and readers) is unchanged,
because the iterator rule above makes `READ` usage include `WRITE` fences.
The §2 of [`dma-buf-export-sync-file-source.md`](dma-buf-export-sync-file-source.md) was corrected on 2026-12-12 and now agrees with this page. (read from source (v6.12, dma-resv.h:126-139))

Consequence for a harness that wants the display to wait: the fence must be
imported with `DMA_BUF_SYNC_WRITE`. A fence imported with `DMA_BUF_SYNC_READ`
is stored with `READ` usage, which a wait at `WRITE` usage skips (see §2).
(inferred from the table rows above)

## 2. prepare_fb: explicit fence versus implicit fences

`drm_gem_plane_helper_prepare_fb`, drm_gem_atomic_helper.c:135-197.

| Statement | Tag |
| --- | --- |
| It starts from `state->fence`, the plane's `IN_FENCE_FD` fence if one was set, taking its own reference. A plane without a framebuffer returns 0 at once. | read from source (v6.12, drm_gem_atomic_helper.c:138, 143-144) |
| `usage = fence ? DMA_RESV_USAGE_KERNEL : DMA_RESV_USAGE_WRITE;` | read from source (v6.12, drm_gem_atomic_helper.c:159) |
| The comment says the point is that explicit fencing can overrule implicit fencing, and that obeying both would remove the benefit of explicit fencing. | read from source (v6.12, drm_gem_atomic_helper.c:146-158) |
| Per framebuffer plane it calls `dma_resv_get_singleton(obj->resv, usage, &new)`. With `usage` `KERNEL` this collects only kernel-usage fences of the buffer. `dma_resv_get_singleton` returns no fence for none, the fence itself for one, a `dma_fence_array` for several. | read from source (v6.12, drm_gem_atomic_helper.c:170; dma-resv.c:626-661) |
| When an explicit fence exists and `new` is not empty, they are chained (`dma_fence_chain_init(chain, fence, new, 1)`), so the result waits for both. When there is no explicit fence, `new` becomes the plane fence. | read from source (v6.12, drm_gem_atomic_helper.c:174-187) |
| The result replaces `state->fence`. | read from source (v6.12, drm_gem_atomic_helper.c:190-191) |

Answer to "replace or chain": with an explicit fence the explicit fence
replaces the implicit WRITE fences, and only `KERNEL` usage fences of the
buffer are still chained to it. `WRITE`-usage fences (what
`IMPORT_SYNC_FILE` with `DMA_BUF_SYNC_WRITE` adds) are not waited. `READ` and
`BOOKKEEP` fences are not waited in either case. Without an explicit fence the
`WRITE` and `KERNEL` fences are merged and waited; `READ`-usage fences are
not. (read from source (v6.12, drm_gem_atomic_helper.c:159, 170-187;
dma-resv.c:507) for each part; the sum is inferred)

The function's doc comment still says "exclusive fence"
(drm_gem_atomic_helper.c:122); the code uses usage classes, as in
implicit-sync.md. (read from source (v6.12, drm_gem_atomic_helper.c:122, 159))

Where the explicit fence comes from: the `IN_FENCE_FD` property handler
refuses a second set (`-EINVAL` if `state->fence` is already set), accepts
`-1` as "none", and otherwise stores `sync_file_get_fence(val)` in
`state->fence`; a bad fd is `-EINVAL`. (read from source (v6.12,
drm_atomic_uapi.c:486-495))

## 3. Rockchip VOP2: which prepare_fb, and where the commit waits

| Statement | Tag |
| --- | --- |
| `vop2_plane_helper_funcs` sets `atomic_check`, `atomic_update` and `atomic_disable` only: there is no `prepare_fb` and no `cleanup_fb`. | read from source (v6.12, rockchip_drm_vop2.c:1443-1447) |
| The plane funcs use the stock atomic helpers for state and updates (`drm_atomic_helper_update_plane` and the state duplicate/destroy helpers). | read from source (v6.12, rockchip_drm_vop2.c:1449-1457) |
| The helper table is attached to each window with `drm_plane_helper_add`. | read from source (v6.12, rockchip_drm_vop2.c:2656) |
| The driver declares `DRIVER_MODESET \| DRIVER_GEM \| DRIVER_ATOMIC`. | read from source (v6.12, rockchip_drm_drv.c:230) |
| `drm_atomic_helper_prepare_planes`: if a plane has no `prepare_fb` and the device has `DRIVER_GEM`, it calls `drm_gem_plane_helper_prepare_fb` itself. | read from source (v6.12, drm_atomic_helper.c:2599-2612) |
| So VOP2 planes get the generic helper of §2. No VOP2-specific fence logic was found: the words `fence` and `dma_resv` do not occur in `rockchip_drm_vop2.c` or `rockchip_drm_fb.c`. | read from source (v6.12, `grep` of both files, no match for `fence` or `dma_resv`) |
| Mode config: `atomic_check = drm_atomic_helper_check`, `atomic_commit = drm_atomic_helper_commit`, and `atomic_commit_tail = drm_atomic_helper_commit_tail_rpm`. | read from source (v6.12, rockchip_drm_fb.c:72-76, 27-28) |
| Blocking commit: `drm_atomic_helper_commit` runs `prepare_planes`, then, when not nonblocking, `drm_atomic_helper_wait_for_fences(dev, state, true)` before the point of no return. With `pre_swap` true the wait is interruptible. | read from source (v6.12, drm_atomic_helper.c:2029-2037; 1618) |
| Nonblocking commit: the wait is in the commit work (`commit_tail`), `drm_atomic_helper_wait_for_fences(dev, old_state, false)`, before `atomic_commit_tail` is called. | read from source (v6.12, drm_atomic_helper.c:1819, 1832-1835) |
| `drm_atomic_helper_wait_for_fences` waits with `dma_fence_wait` on each new plane state's `fence` and clears it afterwards. | read from source (v6.12, drm_atomic_helper.c:1607-1624) |
| The commit tail (`commit_tail_rpm`) programs the planes after that wait. | read from source (v6.12, drm_atomic_helper.c:1774-1783, 1819) |

So on VOP2 the fence that gates the flip is `new_plane_state->fence` as built
by §2, waited in `drm_atomic_helper_wait_for_fences`, in the ioctl for a
blocking commit and in the commit worker for a nonblocking one. (inferred
from the rows above)

Not read: `vop2_plane_atomic_update` for any waiting of its own, the
vblank/event path, and what releases the previous framebuffer. Whether "the
previous frame stays and its buffers are not released" holds is therefore not
answered here beyond: the new state's planes are not programmed before the
wait returns. (inferred; `atomic_update` body not read)

## 4. A dumb buffer exported with PRIME and given a fence

| Statement | Tag |
| --- | --- |
| Dumb create goes through `rockchip_gem_dumb_create` (the driver's `dumb_create`) to `rockchip_gem_create_with_handle`. | read from source (v6.12, rockchip_drm_drv.c:231; rockchip_drm_gem.c:401, 414) |
| The GEM object is initialised with `drm_gem_object_init`, which sets `obj->resv` to the object's own `_resv` when none is given. | read from source (v6.12, rockchip_drm_gem.c:298; drm_gem.c:163-165) |
| `rockchip_gem_object_funcs` has no `.export`, so PRIME export takes the `drm_gem_prime_export` branch. | read from source (v6.12, rockchip_drm_gem.c:273-280; drm_prime.c:390-393) |
| `drm_gem_prime_export` builds the dma-buf with `.resv = obj->resv`: the dma-buf and the GEM object share one reservation object. | read from source (v6.12, drm_prime.c:906-914) |
| A fence added to the dma-buf with `IMPORT_SYNC_FILE` goes to `dmabuf->resv` (dma-buf.c:444), which is `obj->resv`, the object the helper of §2 reads for the framebuffer. | read from source (v6.12) for each step; the identity of the two objects is inferred |

Answer: yes, without `IN_FENCE_FD` and with the fence imported as
`DMA_BUF_SYNC_WRITE`, the commit waits for it, provided the framebuffer was
created (`ADDFB2`) from a GEM handle of that same object, so that
`drm_gem_fb_get_obj` returns the exported object. With `DMA_BUF_SYNC_READ` it
does not. (inferred from §1-§3; not run)

A PRIME import into the same device (`drm_gem_prime_import`) returning the
original GEM object was not read; the harness should add the framebuffer from
the original dumb handle, not from a re-imported one. (not read)

## 5. What this means for the harness scenarios

| Scenario | Setup | Expected by the source | Tag |
| --- | --- | --- | --- |
| `implicit-hold` | dumb buffer exported with PRIME; unsignalled sw_sync fence imported with `DMA_BUF_SYNC_WRITE`; commit without `IN_FENCE_FD` | the flip is held until the fence signals: fence usage `WRITE` is collected at `WRITE` usage and waited in `wait_for_fences`. A blocking commit blocks in the ioctl (interruptibly); a nonblocking one returns and the flip waits in the commit worker. | inferred from §1-§4 |
| `implicit-hold`, wrong import | same, imported with `DMA_BUF_SYNC_READ` | not held, because `READ` usage is skipped at `WRITE`. A harness that imports READ would see no hold and could misreport. | inferred from §1, §2 |
| `implicit-override` | same fence imported as WRITE, and the commit also sets `IN_FENCE_FD` to an already signalled fence | explicit wins: the usage drops to `KERNEL`, the imported WRITE fence is not collected, the flip is not held by it. If `IN_FENCE_FD` is itself unsignalled, the flip waits for that fence and only that one. | inferred from §2 (drm_gem_atomic_helper.c:146-159) |
| `implicit-override`, KERNEL fence | none made by the harness | a `KERNEL`-usage fence on the buffer would still be chained to the explicit one; nothing in the harness creates one, since `IMPORT_SYNC_FILE` only stores `WRITE` or `READ`. | inferred from dma-buf.c:431-432, drm_gem_atomic_helper.c:174-187 |

The unsignalled sw_sync fence must be signalled by the harness before the
test ends, otherwise the commit worker (nonblocking) or the ioctl (blocking)
stays blocked. A blocking commit is interruptible only by a signal
(`pre_swap` true). (inferred from drm_atomic_helper.c:1618)

What the source does not decide: whether the previous frame's buffers are
released (page flip event, out-fence) while the flip is held. The out-fence of
a CRTC is created in the commit path and was not read here; see the sibling
note on the out-fence timestamp. (not read)

## 6. The Forlinx vendor kernel

The OK3572-C vendor kernel (Forlinx 6.12.58) source was not read. A probe of
the vendor's public GitHub organisation listing on 2026-12-12 showed a single
repository named `Test`; no kernel tree was found. No other location was
tried, and no board was used to look at the running kernel. Everything above
holds for mainline v6.12 only. A vendor tree may carry its own `prepare_fb`
for VOP2, its own dumb-buffer export or other changes to the commit path; the
v6.12.58 stable changes between v6.12 and 6.12.58 were not read either. So
the §5 expectations for the OK3572-C stay inferred until the board scenario
itself is run. (not read)

## Not verified

- Nothing was run: the sync_file import, the commit wait and the override are
  source readings only.
- VOP2 `atomic_update` and anything after the wait.
- Release of the previous framebuffer and the CRTC out-fence under a held
  flip.
- The vendor kernel (§6).
