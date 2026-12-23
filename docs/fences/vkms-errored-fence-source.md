# vkms: an errored in-fence through a blocking and a nonblocking commit (read from source)

Answers the question that [vkms-source.md](vkms-source.md) §8 left open and
[open-questions.md](open-questions.md) Q2 lists as "still open": what does a
blocking `DRM_IOCTL_MODE_ATOMIC` commit on vkms return when its
`IN_FENCE_FD` fence ends with an error (`dma_fence_set_error`, then signal)?
And what does the nonblocking path do with that fence, given that vkms
installs its own `atomic_commit_tail`?

**Nothing was run.** No vkms module was loaded, no VM was started, and no
DRM, udev or seat setting was touched on the node that wrote this note. No
device was used. Nothing here is a hardware result or an M1 to M3 claim.

Evidence tags, as in vkms-source.md: **read from source** is a statement
about a function in the tree at the pinned tag, written as `file:function`
(line numbers are at that tag and move between tags). **inferred** is a
conclusion drawn from that source and not seen to happen. **not measured**
is anything that would need a run.

## Pinned trees

Shallow sparse checkouts of the stable tree
(`https://git.kernel.org/pub/scm/linux/kernel/git/stable/linux.git`,
paths `drivers/gpu/drm`, `drivers/dma-buf`, `include/linux`, `include/drm`,
`include/uapi/drm`), fetched from kernel.org (the GitHub mirror was not
needed) and read 2026-12-23:

| Label | Tag | Commit | Why |
| --- | --- | --- | --- |
| v6.6 | `v6.6` | `ffc253263a1375a65fa6c9f62a893e9767fbebfa` | the baseline pin of vkms-source.md |
| v7.3 | `v7.3.6` | `1a0388846138eda9f6eb4258ff227a223afc2f52` | the newest pin of vkms-source.md |

Kernels between the pins are not read here (another item of the plan does
that).

One naming change between the pins (read from source): at v7.3.6 the atomic
state type is `struct drm_atomic_commit` and its helpers are
`drm_atomic_commit_get`, `drm_atomic_commit_put` and
`drm_atomic_commit_clear`; at v6.6 the type is `struct drm_atomic_state` with
`drm_atomic_state_get/put/clear`. The function `drm_atomic_commit()` has the
same name and body at both tags. The trace below is otherwise the same at
both tags unless a cell says so.

## 1. Short answers

| Question | Answer | Tag |
| --- | --- | --- |
| Does `dma_fence_wait` on a fence that signalled with an error return the error? | **No. It returns 0.** The default wait tests only the signalled bit and never reads `fence->error`; `dma_fence_wait` maps every non-negative result to 0. The only negative result for a `sw_sync` fence (no `.wait` op) is `-ERESTARTSYS` from a signal. The claim in vkms-source §8 ("`dma_fence_wait` returns the fence error ... so a blocking commit would fail") **is wrong** at both tags. | read from source (`include/linux/dma-fence.h:dma_fence_wait`, `drivers/dma-buf/dma-fence.c:dma_fence_wait_timeout`, `dma_fence_default_wait`, `drivers/dma-buf/sw_sync.c:timeline_fence_ops`) |
| Blocking commit, in-fence errored (before the commit or during the wait): ioctl return value | **0**, so `ioctl()` returns 0 and `errno` is not set by it. | read from source (call chain in §2); the end-to-end value inferred from that chain, not measured |
| Blocking commit, errored in-fence: is the frame committed? | **Yes.** The state is swapped, vkms programs the planes, the flip event (if asked for) is delivered at the next simulated vblank, and the `OUT_FENCE_PTR` fence signals without an error. The ioctl returns after the flip is done. The fence error is read by nothing in this path. | read from source (§2 rows 6 to 9); the order of these steps is inferred from the call order, not measured |
| Blocking commit, a signal arrives while the in-fence is still pending | the interruptible wait returns `-ERESTARTSYS`, the commit is unwound before the state swap (nothing committed, out-fence pointer rewritten to -1), and the ioctl returns `-ERESTARTSYS`. Userspace sees `EINTR` or a transparent restart, depending on the signal handler's `SA_RESTART`; that conversion is in the arch signal code, outside the files read. | read from source (DRM side); the errno conversion inferred |
| Nonblocking commit, errored in-fence: ioctl return value | **0** (if check and setup pass); the ioctl does not wait for any fence. | read from source (`drm_atomic_helper.c:drm_atomic_helper_commit`, `nonblock` branch) |
| Nonblocking commit, errored in-fence: what happens to the fence? | The commit worker runs the helper's static `commit_tail`, which calls `drm_atomic_helper_wait_for_fences(dev, state, false)` **before** it calls vkms's `atomic_commit_tail` hook. The wait returns 0 (its result is not used anyway), the fence is put and cleared, and vkms commits the frame; event and out-fence follow at the next vblank, the out-fence without an error. The error is read by nothing. | read from source; outcome inferred, not measured |
| Does vkms's own `atomic_commit_tail` skip the fence wait for nonblocking commits? | **No.** vkms replaces only the `atomic_commit_tail` hook, which the helper's static `commit_tail` calls after its own fence wait. So a nonblocking vkms commit **does** wait for a pending in-fence, in the worker (uninterruptibly). This contradicts vkms-source §1 (nonblocking row) and §4.1 (rows 3 and 4), which say the default `commit_tail` is not used and the fence is not waited on; see §4. | read from source (`drm_atomic_helper.c:commit_tail`, `drivers/gpu/drm/vkms/vkms_drv.c:vkms_mode_config_helpers`) |
| Does closing a `sw_sync` timeline fd end its pending fences with an error? | **Yes, `-ENOENT`**, when the close drops the last reference to the timeline file: `sw_sync_debugfs_release` sets `-ENOENT` on every still-pending point and signals it. vkms-fence-sources.md is right; the module doc of `crates/composition-fd/src/sw_sync.rs` ("Closing the timeline descriptor signals nothing by itself") is wrong on that point. | read from source (`drivers/dma-buf/sw_sync.c:sw_sync_debugfs_release`) |

## 2. Blocking commit, function by function

The fence is a `sw_sync` point (the errored source the plan uses), so
`fence->ops` is `timeline_fence_ops`. Row numbers are referred to above.

| # | Step | v6.6 | v7.3.6 | Tag |
| --- | --- | --- | --- | --- |
| 1 | `DRM_IOCTL_MODE_ATOMIC` is dispatched to `drm_mode_atomic_ioctl` (flag `DRM_MASTER`); `drm_ioctl` returns `drm_ioctl_kernel`'s result unchanged, with no `-ERESTARTSYS` or `-EINTR` translation in the file. | `drivers/gpu/drm/drm_ioctl.c:drm_ioctls` (line 686), `drm_ioctl` (812, return 909) | `drm_ioctl.c:drm_ioctls` (714), `drm_ioctl` (834, return 931) | read from source |
| 2 | In-fence import: `IN_FENCE_FD` on a plane runs `state->fence = sync_file_get_fence(val)`; a second set on the same plane state is `-EINVAL`, `-1` is no fence, an fd that is not a sync_file is `-EINVAL`. `sync_file_get_fence` takes a reference on `sync_file->fence` and does not consume the fd. Nothing here looks at the fence's status, so an already-errored fence is accepted like any other. | `drivers/gpu/drm/drm_atomic_uapi.c:drm_atomic_plane_set_property` (528 to 537); `drivers/dma-buf/sync_file.c:sync_file_get_fence` (103) | `drm_atomic_uapi.c:drm_atomic_plane_set_property` (551 to 560); `sync_file.c:sync_file_get_fence` (103) | read from source |
| 3 | `vkms_prepare_fb` calls `drm_gem_plane_helper_prepare_fb`. With an explicit fence set it chains only `DMA_RESV_USAGE_KERNEL` fences of the buffer onto it (`dma_fence_chain_init`); a vkms shmem buffer normally has none, so `plane_state->fence` stays the sync_file's fence. Neither `dma-fence-chain.c` nor `dma-fence-array.c` sets a `.wait` op, so even a chained fence goes through the default wait. | `drivers/gpu/drm/vkms/vkms_plane.c:vkms_prepare_fb` (160, call 172); `drivers/gpu/drm/drm_gem_atomic_helper.c:drm_gem_plane_helper_prepare_fb` (135) | `vkms_plane.c:vkms_prepare_fb` (181, call 193); `drm_gem_atomic_helper.c:drm_gem_plane_helper_prepare_fb` (114) | read from source; "normally has none" inferred |
| 4 | Without `TEST_ONLY` and `NONBLOCK`, `drm_mode_atomic_ioctl` calls `ret = drm_atomic_commit(state)`. `drm_atomic_commit` runs `drm_atomic_check_only` and then `config->funcs->atomic_commit(dev, state, false)`; vkms sets `.atomic_commit = drm_atomic_helper_commit`. | `drm_atomic_uapi.c:drm_mode_atomic_ioctl` (1326, call 1476); `drivers/gpu/drm/drm_atomic.c:drm_atomic_commit` (1498); `vkms_drv.c:vkms_mode_funcs` (144) | `drm_atomic_uapi.c:drm_mode_atomic_ioctl` (1611, call 1770); `drm_atomic.c:drm_atomic_commit` (1854); `vkms_drv.c:vkms_mode_funcs` (126) | read from source |
| 5 | `drm_atomic_helper_commit` with `nonblock = false`: `state->async_update` is false (it is set only for legacy cursor updates, and `drm_atomic_helper_async_check` refuses a plane with a fence anyway); `drm_atomic_helper_setup_commit`, `drm_atomic_helper_prepare_planes`, then `ret = drm_atomic_helper_wait_for_fences(dev, state, true)`; `if (ret) goto err`. | `drivers/gpu/drm/drm_atomic_helper.c:drm_atomic_helper_commit` (2003, wait 2031, `err:` 2074); `drm_atomic_helper_check` (async_update 1082); `drm_atomic_helper_async_check` (fence refusal) | `drm_atomic_helper.c:drm_atomic_helper_commit` (2251, wait 2279, `err:` 2322); `drm_atomic_helper_check` (1133); `drm_atomic_helper_async_check` | read from source |
| 6 | `drm_atomic_helper_wait_for_fences(dev, state, pre_swap = true)`: `set_fence_deadline`, then for each new plane state with a fence `ret = dma_fence_wait(fence, pre_swap)`; `if (ret) return ret;` otherwise `dma_fence_put` and `fence = NULL`. `pre_swap` is the interruptible flag. Kernel-doc: "Returns zero if success or < 0 if dma_fence_wait() fails." The fence's error status is not read. | `drm_atomic_helper.c:drm_atomic_helper_wait_for_fences` (1594, wait 1615) | `drm_atomic_helper.c:drm_atomic_helper_wait_for_fences` (1840, wait 1861) | read from source |
| 7 | `dma_fence_wait(fence, intr)` = `dma_fence_wait_timeout(fence, intr, MAX_SCHEDULE_TIMEOUT)`, then `return ret < 0 ? ret : 0`. Its kernel-doc: "-ERESTARTSYS if interrupted by a signal, or 0 if the fence was signaled. Other error values may be returned on custom implementations." | `include/linux/dma-fence.h:dma_fence_wait` (612) | `include/linux/dma-fence.h:dma_fence_wait` (742) | read from source |
| 8 | `dma_fence_wait_timeout` enables signalling and calls `ops->wait` if the fence has one, else `dma_fence_default_wait`. `sw_sync`'s `timeline_fence_ops` has no `.wait`, so the default wait runs. v7.3.6 reads `ops` under RCU and calls `dma_fence_enable_signaling` (v6.6: `dma_fence_enable_sw_signaling`); same outcome. | `drivers/dma-buf/dma-fence.c:dma_fence_wait_timeout` (501); `sw_sync.c:timeline_fence_ops` (174) | `dma-fence.c:dma_fence_wait_timeout` (525); `sw_sync.c:timeline_fence_ops` (193) | read from source |
| 9 | `dma_fence_default_wait`: `ret = timeout`; if the signalled bit is set it returns `ret` at once; if `intr` and a signal is pending it returns `-ERESTARTSYS`; otherwise it sleeps until the signalled bit is set (`ret` stays > 0) or a signal arrives (`-ERESTARTSYS`). `fence->error` is never read. In the whole of `dma-fence.c`, `fence->error` is written only in `dma_fence_release` (`-EDEADLK` for a leaked unsignalled fence) and `__dma_fence_init` (`0`); the signal functions do not touch it. | `dma-fence.c:dma_fence_default_wait` (761); `fence->error` at 554 and 1020 | `dma-fence.c:dma_fence_default_wait` (812, uses `dma_fence_test_signaled_flag`); `fence->error` at 602 and 1085 | read from source |
| 10 | So for a fence that ends with `dma_fence_set_error(f, -E...)` then `dma_fence_signal`, whether it errored before the commit or while the commit waits, `dma_fence_wait` returns **0**, `drm_atomic_helper_wait_for_fences` returns **0**, and the fence is put and cleared. `dma_fence_set_error` (inline) only stores `fence->error` and warns if the fence is already signalled. | rows 6 to 9; `include/linux/dma-fence.h:dma_fence_set_error` (562) | rows 6 to 9; `dma-fence.h:dma_fence_set_error` (692) | read from source; the combined result inferred |
| 11 | `drm_atomic_helper_swap_state(state, true)` (the "point of no return"), `drm_atomic_commit_get`/`drm_atomic_state_get`, then `commit_tail(state)` in the ioctl's own thread. `commit_tail` calls `drm_atomic_helper_wait_for_fences(dev, state, false)` again (all fences already NULL, so a no-op), `drm_atomic_helper_wait_for_dependencies`, then `funcs->atomic_commit_tail` = `vkms_atomic_commit_tail`. `drm_atomic_helper_commit` returns 0. | `drm_atomic_helper.c:drm_atomic_helper_commit` (swap 2042, `commit_tail` 2070); `commit_tail` (1792, wait 1816, hook 1829) | `drm_atomic_helper.c:drm_atomic_helper_commit` (swap 2290, `commit_tail` 2318); `commit_tail` (2040, wait 2064, hook 2077) | read from source |
| 12 | `vkms_atomic_commit_tail`: `commit_modeset_disables`, `commit_planes`, `commit_modeset_enables`, `fake_vblank`, `commit_hw_done`, `wait_for_flip_done`, `flush_work` of each CRTC's composer work, `cleanup_planes`. No fence call, no read of a fence error. | `vkms_drv.c:vkms_atomic_commit_tail` (64) | `vkms_drv.c:vkms_atomic_commit_tail` (65) | read from source |
| 13 | Flip event and out-fence: the event armed in `vkms_crtc_atomic_flush` is sent at the next simulated vblank; `drm_send_event_helper` completes `flip_done` (`event->base.completion = &commit->flip_done` from `drm_atomic_helper_setup_commit`), then signals the out-fence with `dma_fence_signal_timestamp`/`dma_fence_signal` (no `dma_fence_set_error`), then queues the user event. `wait_for_flip_done` in row 12 therefore returns once the event is sent. | `drivers/gpu/drm/drm_file.c:drm_send_event_helper` (776); `drm_atomic_helper.c:drm_atomic_helper_setup_commit` (2323); vkms-source §4.2 | `drm_file.c:drm_send_event_helper` (746); `drm_atomic_helper_setup_commit` (2569); vkms-source §4.2 | read from source |
| 14 | Back in `drm_mode_atomic_ioctl`: `out:` runs `complete_signaling(..., install_fds = !ret)`. With `ret == 0` it `fd_install`s the out-fence sync_file fds and returns. `ret` is not `-EDEADLK`, so no backoff; the ioctl returns `ret` = **0**. | `drm_atomic_uapi.c:drm_mode_atomic_ioctl` (`out:` 1479, return at the end); `complete_signaling` (1276) | `drm_atomic_uapi.c:drm_mode_atomic_ioctl` (`out:` 1773); `complete_signaling` (1547) | read from source |
| 15 | Result for userspace: `ioctl(fd, DRM_IOCTL_MODE_ATOMIC, ...)` returns 0, `errno` is untouched, the out-fence fd written to `OUT_FENCE_PTR` is valid and already signalled (status 1, not an error) by the time the ioctl returns or within microseconds of it, and the `DRM_EVENT_FLIP_COMPLETE` is readable. The new framebuffer is the plane state and is composed. | rows 1 to 14 | rows 1 to 14 | inferred (from the source above); not measured |

### 2.1 The error path that does exist: a signal during a pending wait

| # | Step | v6.6 | v7.3.6 | Tag |
| --- | --- | --- | --- | --- |
| E1 | While the fence is still unsignalled, a signal to the calling thread makes `dma_fence_default_wait` return `-ERESTARTSYS` (row 9). `dma_fence_wait` passes it on; `drm_atomic_helper_wait_for_fences` returns it without putting the fence. | rows 6 to 9 | rows 6 to 9 | read from source |
| E2 | `drm_atomic_helper_commit` jumps to `err:`: v6.6 calls `drm_atomic_helper_cleanup_planes(dev, state)`, v7.3.6 calls `drm_atomic_helper_unprepare_planes(dev, state)`, and returns the error. No state was swapped. | `drm_atomic_helper.c:drm_atomic_helper_commit` (2074) | `drm_atomic_helper.c:drm_atomic_helper_commit` (2322) | read from source |
| E3 | `drm_mode_atomic_ioctl`: `complete_signaling(..., install_fds = false)` cancels the event it allocated (`drm_event_cancel_free`), drops the out-fence sync_file and the reserved fd, and writes -1 to `OUT_FENCE_PTR`. v7.3.6 also puts `crtc_state->commit` when `abort_completion` is set. `-ERESTARTSYS` is not `-EDEADLK`, so the ioctl returns `-ERESTARTSYS`. The plane state (with its fence reference) is dropped with `drm_atomic_state_put` / `drm_atomic_commit_put`. | `drm_atomic_uapi.c:complete_signaling` (1276), `drm_mode_atomic_ioctl` (1479 to 1494) | `drm_atomic_uapi.c:complete_signaling` (1547), `drm_mode_atomic_ioctl` (1773 to 1788) | read from source |
| E4 | `-ERESTARTSYS` is a kernel-internal code: on return to user space the signal code turns it into `EINTR` (handler without `SA_RESTART`) or restarts the ioctl (with `SA_RESTART`, or for a signal with no handler that does not kill). The arch signal code is outside the sparse checkout. | `include/linux/errno.h` (kernel-internal restart codes) | same | inferred |

No `-EINTR` is produced anywhere in this DRM path; only `-ERESTARTSYS`
(read from source: `drm_ioctl.c` has no translation, row 1).

## 3. Nonblocking commit (`DRM_MODE_ATOMIC_NONBLOCK`)

| # | Step | v6.6 | v7.3.6 | Tag |
| --- | --- | --- | --- | --- |
| N1 | `drm_mode_atomic_ioctl` calls `drm_atomic_nonblocking_commit`, which checks and calls `atomic_commit(dev, state, true)`, i.e. `drm_atomic_helper_commit` with `nonblock = true`. | `drm_atomic_uapi.c:drm_mode_atomic_ioctl` (1474); `drm_atomic.c:drm_atomic_nonblocking_commit` (1531) | `drm_atomic_uapi.c:drm_mode_atomic_ioctl` (1768); `drm_atomic.c:drm_atomic_nonblocking_commit` (1887) | read from source |
| N2 | The `if (!nonblock)` pre-swap wait is skipped; the state is swapped and `commit_work` is queued (`system_unbound_wq` at v6.6, `system_dfl_wq` at v7.3.6). `drm_atomic_helper_commit` returns 0, and so does the ioctl (out-fence fd installed by `complete_signaling`). No fence has been looked at yet. | `drm_atomic_helper.c:drm_atomic_helper_commit` (2042, 2068) | `drm_atomic_helper.c:drm_atomic_helper_commit` (2290, 2316) | read from source |
| N3 | The worker runs `commit_work` -> `commit_tail(state)`. Its first fence step is `drm_atomic_helper_wait_for_fences(dev, state, false)`, an **uninterruptible** wait whose return value is discarded. Only after it does `commit_tail` call `funcs->atomic_commit_tail` (vkms's hook). vkms sets only `vkms_mode_config_helpers.atomic_commit_tail`; it does not replace `commit_tail`, `commit_work` or `drm_atomic_helper_commit`. | `drm_atomic_helper.c:commit_work` (1845), `commit_tail` (1792, wait 1816, hook 1829); `vkms_drv.c:vkms_mode_config_helpers` (147) | `drm_atomic_helper.c:commit_work` (2093), `commit_tail` (2040, wait 2064, hook 2077); `vkms_drv.c:vkms_mode_config_helpers` (129) | read from source |
| N4 | With an errored (signalled) fence the wait returns 0 at once (rows 7 to 10); the fence is put and `plane_state->fence` set to NULL in `drm_atomic_helper_wait_for_fences`, i.e. it is not left to state destroy. With a fence still pending, the worker sleeps until it signals; if it then signals with an error, the same 0 follows. | rows 6 to 10; N3 | rows 6 to 10; N3 | read from source; the pending case inferred |
| N5 | `vkms_atomic_commit_tail` then commits the planes (row 12); the event is sent and the out-fence signalled without error at the next simulated vblank after that (row 13). Nothing reads the in-fence error. | rows 12, 13 | rows 12, 13 | read from source; outcome inferred |
| N6 | Outcome: the ioctl returns 0 before any fence is waited on; the errored frame is composed; the flip event arrives and the `OUT_FENCE_PTR` fence signals with status 1 (no error), one vblank after the in-fence signalled at most. The error is lost; userspace can see it only by querying the in-fence itself (`SYNC_IOC_FILE_INFO`, status < 0). | N1 to N5 | N1 to N5 | inferred; not measured |

## 4. Correction to vkms-source.md §1 and §4.1 (for the owner of that file)

vkms-source §1 (row "Does vkms wait for an in-fence on a
`DRM_MODE_ATOMIC_NONBLOCK` commit?": "No. Its own `atomic_commit_tail`
never calls `drm_atomic_helper_wait_for_fences`") and §4.1 rows 3 and 4
("vkms installs its own `atomic_commit_tail`, so the default `commit_tail`
helper is not used ... a nonblocking commit with a pending in-fence is not
held back by vkms") do not match the source at either tag:

- `drm_atomic_helper.c:commit_tail` is the static function the helper's
  commit worker always runs; it waits for fences and then calls
  `funcs->atomic_commit_tail`. What vkms replaces is that hook, whose default
  is `drm_atomic_helper_commit_tail` (which itself has no fence wait). Read
  from source (N3).
- So a nonblocking vkms commit is held in its worker until the in-fence
  signals; the flip event and out-fence wait for it. Inferred from N3, not
  measured. The F1 PASS on vkms of 2026-12-12 (vkms-source §7a) fits this
  reading (inferred; this note did not check which commit flags that run
  used).

This note does not edit vkms-source.md or open-questions.md (other items
own them); the Q2 row "vkms, `DRM_MODE_ATOMIC_NONBLOCK`" in open-questions.md
carries the same reading and needs the same correction.

## 5. `sw_sync`: does closing a timeline fd end its pending fences with an error?

| Fact | v6.6 | v7.3.6 | Tag |
| --- | --- | --- | --- |
| `sw_sync_debugfs_release` is the `.release` of `sw_sync_debugfs_fops`. Under `obj->lock` it walks `obj->pt_list` and, for each point, calls `dma_fence_set_error(&pt->base, -ENOENT)` then `dma_fence_signal_locked(&pt->base)`; then `sync_timeline_put(obj)`. | `drivers/dma-buf/sw_sync.c:sw_sync_debugfs_release` (309, fops 409) | `sw_sync.c:sw_sync_debugfs_release` (326, fops 482) | read from source |
| `pt_list` holds exactly the points not yet signalled: `sync_pt_create` adds a point to the list and the tree only `if (!dma_fence_is_signaled_locked(...))`, and `sync_timeline_signal` moves signalled points off the list. | `sw_sync.c:sync_pt_create`, `sync_timeline_signal` | same functions | read from source |
| `.release` runs when the last reference to the open file goes away, not on every `close()`; a `dup`ed or inherited timeline fd keeps the fences pending until the last one is closed. | VFS semantics (`fs/file_table.c` not in the checkout) | same | inferred |
| So closing the (only) timeline fd **does** end every pending fence with `-ENOENT`: signalled, `dma_fence_get_status` < 0, and through a sync_file `SYNC_IOC_FILE_INFO` status `-ENOENT`. | rows above | rows above | read from source; sync_file status inferred from `dma_fence_get_status` (see [drm-core-source.md](drm-core-source.md) §d) |
| [vkms-fence-sources.md](vkms-fence-sources.md) §1 ("Releasing the timeline signals every still-pending fence with `dma_fence_set_error(-ENOENT)`") is **right**. The module doc of `crates/composition-fd/src/sw_sync.rs` ("Closing the timeline descriptor signals nothing by itself; fences still pending keep the timeline alive in the kernel") is **wrong in its first clause**; its second clause (the points keep the timeline object alive) is not contradicted. That crate is not edited here. | | | read from source; the comparison inferred |

Consequence for a test (inferred): dropping a `composition_fd::sw_sync::Timeline`
with a fence still pending gives an errored fence, which per §2 and §3 a vkms
commit accepts and shows; a blocking commit returns 0.

## 6. Agreement with other notes

- [drm-core-source.md](drm-core-source.md) §c rows 7 to 13 and §d read the same
  helper and `dma-fence.c` at v6.6 and v6.18 and reach the same result (a
  fence that signals with an error passes the wait with `ret == 0` and the
  commit proceeds). This note adds v7.3.6, the ioctl return and vkms's commit
  tail. Read from source (both notes).
- [errored-fence.md](errored-fence.md) §3 recorded the vkms and LCDIF readings
  as two possibly incompatible statements. The LCDIF reading (only the wait
  result is checked, not the fence status) is the one that matches the
  source; the vkms §8 reading is wrong. Inferred from §2.

## 7. Not covered

- Any run. What a real kernel returns, the event timing and the out-fence
  status are **not measured**; `scripts/vkms-vm-test.sh` was not run by this
  item (another item of the plan adds and attempts a VM test).
- Kernels between v6.6 and v7.3.6 (another item reads them).
- Fences with a driver `.wait` op ("custom implementations" may return other
  values per the `dma_fence_wait` kernel-doc); only `sw_sync` points and
  `dma_fence_chain`/`dma_fence_array` wrappers (no `.wait`) were checked.
- A buffer that does carry `DMA_RESV_USAGE_KERNEL` fences (chained in row 3):
  `dma_fence_chain` error propagation was not traced; the wait result is 0
  either way (no `.wait` op), read from source.
- The arch signal code that maps `-ERESTARTSYS` to `EINTR` or a restart
  (outside the sparse checkout; inferred only).
- Writeback connector out-fences, implicit (`dma_resv`) fences that carry an
  error, and the legacy cursor async path (refuses a plane with a fence,
  row 5).
- Any board driver or hardware; nothing here is about M1 to M3.
