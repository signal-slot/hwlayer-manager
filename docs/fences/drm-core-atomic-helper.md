# drm_atomic_helper.c: fence waits and out-fence signalling

Context: [docs/sync-fences.md](../sync-fences.md) §3.2 and §7. The vkms
side of the same question is in [vkms-source.md](vkms-source.md). Nothing here
was run: no vkms module, no hardware, no M1 to M3 claim.

Evidence tags: **read from source (Linux v6.18)** is a statement about
`drivers/gpu/drm/drm_atomic_helper.c`, the only kernel file read. **inferred**
is reasoning from that file or from general knowledge, not seen in the file.
**not read** means the answer lives in a file that was not opened.

Source pin: the file came from the node's existing sparse kernel checkout,
directory name `linux-v6.18`, read 2026-11-29. The checkout has no tag refs
and no Makefile, so the tag could not be confirmed from the tree itself; the
directory name is the only evidence for "v6.18". Line numbers below are in
that copy and move between tags. At the time of writing, no
`drm-core-atomic-uapi.md` or `drm-core-source.md` exists on this branch, so
nothing is linked to them.

## 1. `drm_atomic_helper_wait_for_fences`

| Question | Answer | Tag |
| --- | --- | --- |
| Which fences does it wait on? | Only `new_plane_state->fence`, for each plane in the state (`for_each_new_plane_in_state`, lines 1767 to 1784). Planes with a NULL fence are skipped. It does not look at the CRTC or at any dma-buf reservation object; its kernel-doc says a driver doing implicit sync must put the exclusive fence into `drm_plane_state` itself (lines 1743 to 1746). | read from source (Linux v6.18) |
| Interruptible? | Depends on `pre_swap`: `dma_fence_wait(new_plane_state->fence, pre_swap)` (line 1778). With `pre_swap` true the wait is interruptible, with false it is not. The comment says the interruptible form is used so userspace can interrupt the operation instead of blocking. | read from source (Linux v6.18) |
| Which callers use which mode? | `drm_atomic_helper_commit` calls it with `true` for blocking commits only (line 2194). `commit_tail` calls it with `false` (line 1979). So a blocking commit waits interruptibly in the ioctl path; a nonblocking commit waits uninterruptibly in the worker. | read from source (Linux v6.18) |
| Timeout? | None in this file. The call is `dma_fence_wait`, not `dma_fence_wait_timeout`, and no timer is set. Any timeout is inside `dma_fence_wait` or the fence implementation. | read from source (Linux v6.18) for the call used; the behaviour of `dma_fence_wait` itself is not read (it is in `include/linux/dma-fence.h` and `drivers/dma-buf/dma-fence.c`) |
| A fence that never signals | The wait does not end on its own. Blocking: only a signal ends it. Nonblocking: the worker stays blocked and, through `drm_atomic_helper_wait_for_dependencies`, so do later commits on the same CRTC. | inferred |
| Interrupted wait | The return value is passed up: `if (ret) return ret;` and the fence is not put or cleared (lines 1778 to 1780). In `drm_atomic_helper_commit` that becomes `goto err`, which calls `drm_atomic_helper_unprepare_planes` and returns the error to the ioctl (lines 2194 to 2196, 2237 to 2239). The error is returned before `drm_atomic_helper_swap_state`, so nothing was swapped. | read from source (Linux v6.18) |
| A fence that carries an error | The file never reads `fence->error` or calls `dma_fence_get_status` (grep of the whole file finds neither). Only the return value of `dma_fence_wait` is tested. So the helper itself neither fails the commit nor drops the plane update because of a fence error. | read from source (Linux v6.18) |
| Does `dma_fence_wait` return the fence error? | Believed no: it returns a positive remaining time, or a negative errno for an interrupted wait, and the fence's own `error` field is separate. This is the reason an errored fence would not stop the commit. | inferred (not read) |
| Nonblocking worker ignores the result | `commit_tail` calls `drm_atomic_helper_wait_for_fences(dev, state, false)` and discards the return value (line 1979). A wait failure in the worker therefore has no effect there. | read from source (Linux v6.18) |
| Side effect: deadline hint | Before waiting, it calls `set_fence_deadline`, which for commits touching active CRTCs without modeset computes the earliest next vblank and calls `dma_fence_set_deadline` on each plane fence (lines 1699 to 1734). | read from source (Linux v6.18) |
| Fence clean-up | After a successful wait the fence is put and the pointer set to NULL (lines 1782 and 1783). | read from source (Linux v6.18) |

Consequence for the engine's readiness token
([sync-fences.md](../sync-fences.md) §3.1, §3.2): an in-fence that signals
with an error still lets a helper-based driver scan out the buffer, as far as
this file shows. A driver may check the error itself; that is not read. The
host-side refusal of an errored token therefore has to happen in the engine
before submit, not be expected from the kernel. (inferred)

## 2. Nonblocking commit: where the fence wait happens

`drm_atomic_helper_commit(dev, state, nonblock)` in order (lines 2166 to 2240):

1. `drm_atomic_helper_setup_commit(state, nonblock)` (line 2183).
2. `drm_atomic_helper_prepare_planes` (line 2189).
3. If `!nonblock`: `drm_atomic_helper_wait_for_fences(dev, state, true)` (lines 2193 to 2197).
4. `drm_atomic_helper_swap_state(state, true)` (line 2205), the stated point of no return.
5. `nonblock` true: `queue_work(system_unbound_wq, &state->commit_work)`, then return 0. `nonblock` false: `commit_tail(state)` inline (lines 2229 to 2235).

| Question | Answer | Tag |
| --- | --- | --- |
| Is the fence wait in the worker for a nonblocking commit? | Yes. The wait in the ioctl path is guarded by `if (!nonblock)`. For `nonblock` the worker runs `commit_work` then `commit_tail`, whose first action is `drm_atomic_helper_wait_for_fences(dev, state, false)`. The kernel-doc says the same: for nonblocking commits all waiting happens after `drm_atomic_helper_swap_state` (lines 1748 to 1753). | read from source (Linux v6.18) |
| When does the ioctl return? | For a nonblocking commit, right after `queue_work` with 0, before any fence has been waited on. The software state is already swapped at that point. | read from source (Linux v6.18) |
| Blocking commit | Waits (interruptibly) for all plane fences before the swap, then runs `commit_tail` inline, which waits again (no-op, the fences were cleared) and then dependencies and hardware. The ioctl returns after the commit tail finished, including `drm_atomic_helper_wait_for_vblanks`. | read from source (Linux v6.18) for the order; the no-op second wait follows from lines 1782 to 1783 |
| Implication for a vkms test | A test that commits with `DRM_MODE_ATOMIC_NONBLOCK` and a pending in-fence can expect the ioctl to return before the fence signals, but only if the driver uses `drm_atomic_helper_commit` and nothing earlier blocks. It must not expect that for a blocking commit: the ioctl then waits on the fence and would hang unless something else signals it (a timeout in the test, or a second thread). | inferred from the order above |
| Caveat: `-EBUSY` | With `nonblock`, `drm_atomic_helper_setup_commit` fails with `-EBUSY` if the previous commit on the same CRTC, plane or connector has not completed `flip_done` (`stall_checks`, lines 2296 to 2318, and lines 2500 to 2529). So a second nonblocking commit issued while the first is held by a pending fence is refused with `-EBUSY` instead of queueing. | read from source (Linux v6.18) |
| Caveat: the driver's own tail | `commit_tail` calls `funcs->atomic_commit_tail` if the driver set one, else the default. The fence wait (line 1979) is before that call, so it is in `commit_tail` and not in the driver tail. A driver with its own `atomic_commit` hook that does not call `drm_atomic_helper_commit` does not get this file's wait at all. vkms specifics are in [vkms-source.md](vkms-source.md); this file does not show them. | read from source (Linux v6.18) for the placement; vkms behaviour not read here |

## 3. Where the event / out-fence is signalled

The CRTC out-fence itself (`OUT_FENCE_PTR`) is created and attached in the
atomic uapi code, which was not read. Within this file only the CRTC event
(`drm_crtc_state.event`, the object a flip event or out-fence is tied to) is
visible.

| Question | Answer | Tag |
| --- | --- | --- |
| Does this file create or signal an out-fence? | No mention of `out_fence` or `OUT_FENCE` anywhere in the file (grep). It handles `new_crtc_state->event` only. How an out-fence is bound to the event is not read. | read from source (Linux v6.18) for the absence; the binding is not read |
| `drm_atomic_helper_setup_commit` and the event | For each CRTC in the state it allocates a `drm_crtc_commit`. If both old and new CRTC are inactive, or it is a legacy cursor update, `flip_done` is completed immediately (lines 2465 to 2474). Otherwise, if userspace did not request an event, it allocates one itself; either way `event->base.completion = &commit->flip_done` (lines 2476 to 2485). So `flip_done` completes when the event is sent. | read from source (Linux v6.18) |
| Who sends the event for CRTCs with a vblank? | Not this file. The only `drm_crtc_send_vblank_event` call is inside `drm_atomic_helper_fake_vblank` (line 2627). The driver (or the vblank code) sends it. The kernel-doc of `drm_atomic_helper_wait_for_dependencies` states the contract: the event is sent by calling `drm_crtc_send_vblank_event` on `drm_crtc_state.event` (lines 2552 to 2553). | read from source (Linux v6.18) |
| `drm_atomic_helper_fake_vblank` | Called from both `drm_atomic_helper_commit_tail` (line 1914) and `_tail_rpm` (line 1945), after the plane and modeset steps and before `commit_hw_done`. For each CRTC with `no_vblank` set and a non-NULL `event`, it sends the event at once under `dev->event_lock` and clears the pointer (lines 2619 to 2632). | read from source (Linux v6.18) |
| What do drivers without vblank get? | A CRTC with `drm_crtc_state.no_vblank` true gets its event sent immediately in `drm_atomic_helper_fake_vblank`, i.e. at the end of the hardware commit step, not at any real scanout boundary. The doc comment names oneshot writeback connectors and CRTCs without a vblank interrupt (lines 2599 to 2608). This only helps drivers whose tail is the default one or that call the function themselves. | read from source (Linux v6.18) |
| Consequence for the latched event | For a no-vblank CRTC the event, and hence anything tied to it, means "commit step done", not "latched by hardware". For a vblank CRTC it means whatever the driver's vblank path means. | inferred |
| `drm_atomic_helper_commit_hw_done` | Completes `commit->hw_done` for each CRTC and records the commit as `old_crtc_state->commit`. It does not send events; it has `WARN_ON(new_crtc_state->event)` ("backend must have consumed any event by now", line 2674). If a `fake_commit` exists (planes/connectors without a CRTC) it completes both `hw_done` and `flip_done` there (lines 2678 to 2681). | read from source (Linux v6.18) |
| So, is the out-fence signalled in `commit_hw_done`? | No. `commit_hw_done` is the software hand-off point (`hw_done`), the event is sent before it for no-vblank CRTCs and by the driver for others. A driver that leaves the event unsent at `commit_hw_done` trips the `WARN_ON`. | read from source (Linux v6.18) |
| Order inside the default tail | modeset disables, planes, modeset enables, `fake_vblank`, `commit_hw_done`, `wait_for_vblanks`, `cleanup_planes` (lines 1908 to 1920). | read from source (Linux v6.18) |

## 4. `setup_commit` and `wait_for_dependencies`: ordering against the previous commit

| Question | Answer | Tag |
| --- | --- | --- |
| What does a new commit wait on? | `drm_atomic_helper_wait_for_dependencies` loops over old CRTC, connector and plane states and calls `drm_crtc_commit_wait(old_*_state->commit)` for each (lines 2569 to 2591). Its doc says: all preceding commits touching the same CRTC must be committed to hardware (`hw_done`) and executed by the hardware (the event sent). | read from source (Linux v6.18) |
| Where is it called? | In `commit_tail`, line 1981, directly after the fence wait. So order in the worker is: own in-fences first, then the previous commit. | read from source (Linux v6.18) |
| Timeout of that wait | The helper reports an error (`commit wait timed out`) when `drm_crtc_commit_wait` returns nonzero and then carries on; it does not abort the commit. The timeout length is inside `drm_crtc_commit_wait`, not read. | read from source (Linux v6.18) for the error handling; length not read |
| What does `setup_commit` record? | One `drm_crtc_commit` per CRTC in the state with three completions: `flip_done`, `hw_done`, `cleanup_done` (`init_commit`, lines 2355 to 2363). Planes and connectors are linked to the commit of their CRTC (`new_plane_state->commit`, `new_conn_state->commit`), or to a per-state fake commit if they have no CRTC (lines 2509 to 2537). | read from source (Linux v6.18) |
| Previous-commit limits | Nonblocking: `-EBUSY` if the CRTC's latest commit has not completed `flip_done` (lines 2306 to 2318); same check on connectors and planes. Independent of that, a commit stalls interruptibly, with a 10 s timeout, on the cleanup of the second-previous commit so triple buffering does not stall (`wait_for_completion_interruptible_timeout(... cleanup_done, 10*HZ)`, lines 2332 to 2343). On timeout it logs an error and continues; a signal returns the negative error. | read from source (Linux v6.18) |
| What this means for our events | Mapping onto SoW §7: `hw_done` is a "submitted to hardware" point, `flip_done` (the event) is a "latched/executed" point, `cleanup_done` is where the old buffers are released (`drm_atomic_helper_commit_cleanup_done`, called at the end of `commit_tail`, line 2003; `drm_atomic_helper_cleanup_planes` is in the tail). A new commit is blocked until the previous one reached `hw_done` and the event, so the engine's "latched" for frame N can be taken to precede the start of hardware work for frame N+1 on the same CRTC. The 'release' of frame N's buffer is tied to cleanup, which a following commit does not wait for beyond the 10 s stall rule on the commit before. | inferred from the functions above; not checked against a driver or vkms run |
| Fence wait versus predecessor | A commit whose in-fence is slow holds its worker before `wait_for_dependencies`, and later nonblocking commits on that CRTC are refused with `-EBUSY` until its `flip_done`. A slow in-fence therefore backs up the submit path instead of queuing. | inferred |

## What was not read

- `dma_fence_wait`, `dma_fence_set_deadline`: whether a fence error is
  returned, and any internal timeout. **not read**
- `drm_atomic_uapi.c`: creation of the `OUT_FENCE_PTR` fence, fd export, how
  `IN_FENCE_FD` becomes `plane_state->fence`. **not read**
- `drm_crtc_commit_wait` and its timeout, `drm_crtc_send_vblank_event` and
  `drm_vblank.c`: **not read**
- Any driver's `atomic_commit_tail` (including vkms): **not read** here.

## Open points for the plan

- Whether any recorded driver relies on `drm_atomic_helper_fake_vblank`
  (no-vblank CRTCs) is not answered here.
- The `-EBUSY` rule means the vkms test must not issue a second nonblocking
  commit while the first still waits on its in-fence. (inferred)
