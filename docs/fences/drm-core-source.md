# DRM core fence semantics, read from source (v6.6 and v6.18)

Date: 2026-11-29. How the Linux DRM core handles the two atomic fence
properties — `IN_FENCE_FD` on planes and `OUT_FENCE_PTR` on CRTCs — read from
mainline kernel source at two pins. Input to [`../sync-fences.md`](../sync-fences.md)
§3.2 and §7. It answers the errored-fence points left open by
[`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md) (Open questions) and
[`vkms-source.md`](vkms-source.md) (§8 "Not covered"), and backs the
core-helper rows of [`imx95-dpu-source.md`](imx95-dpu-source.md) and
[`vc4-source.md`](vc4-source.md). **Nothing here is a host run, a vkms run, a
hardware run, a timing measurement or an M1–M3 claim.** No device was used.
Rows say what the code at a pin does, not what any running kernel does.

Tags: **read from source** = the cited file and function, at the named pin, as
fetched; **inferred** = a conclusion drawn from what was read. Citations are
`file:function` — the fetches give no line numbers.

## Trees and pins

| Label | Tag | Commit | Why |
|---|---|---|---|
| v6.6 | `v6.6` | `ffc253263a1375a65fa6c9f62a893e9767fbebfa` | the baseline pin of the fence work; the `v6.6` tag object resolves to this commit (`git ls-remote refs/tags/v6.6^{}`) |
| v6.18 | `v6.18` | `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` | the comparison pin; same check for `refs/tags/v6.18^{}` |

Files read at each pin, named as cited below: `drm_atomic_uapi.c`,
`drm_atomic_helper.c`, `drm_gem_atomic_helper.c`
(all under `drivers/gpu/drm/`), `sync_file.c`, `dma-fence.c` (both under
`drivers/dma-buf/`), and `include/linux/dma-fence.h` for the
`dma_fence_wait` / `dma_fence_set_error` definitions only.

## How this was read, and its limits

- Each file was fetched as text at the named tag through web fetch tools that
  answer questions about the fetched text but enforce a short quote limit.
  The code is therefore described, not reproduced; the short quoted fragments
  below are as the tools returned them. Nothing was cloned, checked out or
  compiled, and there are no line numbers.
- The two long files were read through fetch windows, not whole at once:
  everything cited from `drm_atomic_helper.c` (both pins) lies in the first
  ~100 000 characters (the fence and commit functions); the file tails
  (legacy `set_config`/page-flip helpers, ~17 000 chars at v6.6 and ~24 000
  at v6.18) were seen only as a list of function names at v6.6 and not read
  at v6.18 — neither tail holds fence code. For
  `drm_gem_atomic_helper.c`, `drm_atomic_uapi.c`, `sync_file.c` and
  `dma-fence.c` the read covered the whole file at v6.6, and whole file or
  near-whole at v6.18 (`dma-fence.c` v6.18 ended at `dma_fence_describe`,
  with a debugfs tail not seen — none of it fence-relevant;
  `drm_gem_atomic_helper.c` v6.18 was read through the GitHub rendered view,
  which gives the same text with a quote limit).
- Cross-checks that agree with these reads (each an independent fetch at its
  own pin): [`vkms-source.md`](vkms-source.md) read the same core functions
  at v6.6 and v7.3.6, and [`imx95-dpu-source.md`](imx95-dpu-source.md) at
  its pin. Where this note says "both", it means read at both pins here, not
  by citation of those notes.
- Out of scope and not read: where the out-fence is actually *signalled*
  (`drm_file.c`, `drm_vblank.c`) — read at `v7.0` in
  [`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md) §4: one locked call,
  `drm_send_event_helper`, completes the event and signals the event's fence;
  `drm_crtc_create_fence` in `drm_crtc.c` (only its call in
  `prepare_signaling` was read); and property *creation/attachment*
  (`drm_mode_config.c`, `drm_plane.c`, `drm_crtc.c`) — read in
  [`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md) §3; what recorded probes
  list is [`property-presence.md`](property-presence.md).
- Vendor kernels may differ from these pins. Nothing here says what any
  board's running kernel does.

One fact first, because everything waits on it: the *core* never touches the
hardware. `drm_atomic_uapi.c` only records properties; the waiting is done by
the commit helpers most display drivers run (`drm_atomic_helper_commit` and
friends), and a driver that runs its own commit (vkms) is not covered by them.

## a. What the core validates when a plane gets `IN_FENCE_FD`

| Fact | Where | Pin | Tag |
|---|---|---|---|
| `IN_FENCE_FD` is an ordinary atomic plane property: the ioctl passes every property through `drm_atomic_set_property`, which dispatches to `drm_atomic_plane_set_property`; no interception in the ioctl loop | `drm_atomic_uapi.c:drm_mode_atomic_ioctl` | both | read from source |
| Value `-1` is accepted as "no fence": `if (U642I64(val) == -1)` → `return 0;` | `drm_atomic_uapi.c:drm_atomic_plane_set_property` | both | read from source |
| A fence already set on this plane state is an error: `if (state->fence)` → `return -EINVAL;`. Two `IN_FENCE_FD` writes for the same plane in one commit fail; the second never replaces the first | same | both | read from source |
| Any other value is converted with `state->fence = sync_file_get_fence(val);`; `NULL` gives `return -EINVAL;`. Value `0` is not special — fd 0 is resolved like any fd and must itself be a sync file | same | both | read from source |
| `drm_atomic_uapi.c` contains no range check of property values against the property's min/max (whole-file answer); an unresolvable fd therefore lands on the `-EINVAL` above. **A bad fd is reported as `-EINVAL` from the `ioctl(DRM_IOCTL_MODE_ATOMIC)` return**, not from the property's own errno machinery | `drm_atomic_uapi.c` (whole-file) | both | read from source (absence); inferred (that all bad fds land on that `-EINVAL`) |
| `sync_file_get_fence(int fd)`: `fget` failure (invalid fd) → `NULL`; `file->f_op != &sync_file_fops` → `NULL` after `fput`; on success the caller receives a `dma_fence_get` reference | `sync_file.c:sync_file_get_fence` | both | read from source |
| `get` never echoes the fd back: reading `IN_FENCE_FD` returns `*val = -1;` even when a fence is set | `drm_atomic_uapi.c:drm_atomic_plane_get_property` | both | read from source |
| Setting the property only validates existence; no wait happens there. The ioctl DOC comment on the test-only path says "it will only check if the Sync File is a valid one." | `drm_atomic_uapi.c` (DOC comment) | v6.6 | read from source |
| An async update refuses a plane state that has a fence: `if (new_plane_state->fence)` → `"missing fence for async update"` → `return -EINVAL;` (the new v6.18 async-flip check keeps the same rejection) | `drm_atomic_helper.c:drm_atomic_helper_async_check` | both | read from source |
| Implicit fences join the same slot. When a plane has no `funcs->prepare_fb`, `drm_atomic_helper_prepare_planes` runs `WARN_ON_ONCE(funcs->cleanup_fb); if (!drm_core_check_feature(dev, DRIVER_GEM)) continue;` and otherwise calls `drm_gem_plane_helper_prepare_fb`. There: `usage = fence ? DMA_RESV_USAGE_KERNEL : DMA_RESV_USAGE_WRITE;` — with an explicit `IN_FENCE_FD` fence already set only kernel fences are added, per the comment "explicit fencing can be used to overrule implicit fencing"; otherwise `DMA_RESV_USAGE_WRITE` fences. Fences are combined with `dma_fence_chain_init` and stored back in `state->fence` | `drm_atomic_helper.c:drm_atomic_helper_prepare_planes`, `drm_gem_atomic_helper.c:drm_gem_plane_helper_prepare_fb` | both (read at each pin; identical) | read from source |

## b. When `OUT_FENCE_PTR` is accepted; TEST_ONLY; failed commits

| Fact | Where | Pin | Tag |
|---|---|---|---|
| Setting `OUT_FENCE_PTR` to `0` (NULL) is a no-op: `if (!fence_ptr)` → `return 0;` | `drm_atomic_uapi.c:drm_atomic_crtc_set_property` | both | read from source |
| A non-null pointer is armed at *set* time: `if (put_user(-1, fence_ptr))` (failure → `-EFAULT`), then the pointer is stored (`set_out_fence_for_crtc`). The user variable already reads `-1` before the commit runs | same | both | read from source |
| Reading the property returns `*val = 0;` | `drm_atomic_uapi.c:drm_atomic_crtc_get_property` | both | read from source |
| Ioctl order: property loop → `prepare_signaling(...)` → branch: `TEST_ONLY` → `drm_atomic_check_only`; `NONBLOCK` → `drm_atomic_nonblocking_commit`; else → `drm_atomic_commit` → then `complete_signaling(dev, state, fence_state, num_fences, !ret)`; `-EDEADLK` retries | `drm_atomic_uapi.c:drm_mode_atomic_ioctl` | both | read from source |
| `TEST_ONLY` never produces an out-fence: `prepare_signaling` begins `if (arg->flags & DRM_MODE_ATOMIC_TEST_ONLY)` → `return 0;`. No fd is allocated; the user pointer keeps the `-1` written at set time. A backend must not treat `-1` as a closeable fd | `drm_atomic_uapi.c:prepare_signaling` | both | read from source |
| `TEST_ONLY` *combined with* `DRM_MODE_PAGE_FLIP_EVENT` is rejected: `(arg->flags & DRM_MODE_ATOMIC_TEST_ONLY) && (arg->flags & DRM_MODE_PAGE_FLIP_EVENT)` → `-EINVAL` | `drm_atomic_uapi.c:drm_mode_atomic_ioctl` | both | read from source |
| `IN_FENCE_FD` on a `TEST_ONLY` commit is accepted: the fence is stored and validated only (DOC row above); it is never waited for (the check-only path runs no commit tail) | `drm_atomic_uapi.c` | v6.6 | read from source (storage/DOC); inferred (never waited) |
| For each CRTC state with an out-fence pointer `prepare_signaling` allocates a vblank event under `if (arg->flags & DRM_MODE_PAGE_FLIP_EVENT || fence_ptr)` — an event is created for a fence-only request too — and builds the fence with `fence = drm_crtc_create_fence(crtc)` (failure → `-ENOMEM`) | `drm_atomic_uapi.c:prepare_signaling` | both | read from source |
| `setup_out_fence` allocates the fd (`fence_state->fd = get_unused_fd_flags(O_CLOEXEC)`), creates the sync file (`sync_file_create(fence)`), and only then publishes the number: `put_user(fence_state->fd, fence_state->out_fence_ptr)` — after everything that can fail. The fd is **not installed yet** | `drm_atomic_uapi.c:setup_out_fence` | both | read from source |
| On commit success `complete_signaling(..., install_fds = true)` runs `fd_install(fence_state[i].fd, fence_state[i].sync_file->file)`; the fd becomes usable only there | `drm_atomic_uapi.c:complete_signaling` | both | read from source |
| On commit failure (`!ret`) everything is undone: event cancelled (`drm_event_cancel_free`), `fput(fence_state[i].sync_file->file)`, `put_unused_fd(fence_state[i].fd)`, and `put_user(-1, fence_state[i].out_fence_ptr)` rewrites `-1` into the user pointer; the ioctl returns the commit's own error | same | both | read from source |
| A failed `drm_atomic_commit`/`drm_atomic_nonblocking_commit` therefore reaches userspace as that commit error (each is a helper return; see c) with the out-fence revoked to `-1`. On `TEST_ONLY` the answer is whatever `drm_atomic_check_only` returns, with the pointer at `-1` | rows above | both | read from source (flow); inferred (that this is the observable userspace shape) |
| The fd number sits in the user variable between the `put_user(fd, ...)` and the ioctl return, and is rewritten to `-1` on the failure path | `setup_out_fence`/`complete_signaling` order | both | read from source (order); inferred (that a caller reading early races the revocation) |

## c. Where the commit waits on in-fences; blocking, nonblocking, timeout

Rows read from `drm_atomic_helper.c` at **both pins** unless the Pin column
says otherwise. `commit_tail` is the helper's own tail; a driver's
`funcs->atomic_commit_tail` (or a whole driver-owned commit, as on vkms —
[`vkms-source.md`](vkms-source.md)) changes what runs after the wait, not the
facts below.

| Step | Fact | Where | Pin | Tag |
|---|---|---|---|---|
| 1 | `drm_atomic_helper_setup_commit(state, nonblock)`, `INIT_WORK(&state->commit_work, commit_work)` | `drm_atomic_helper.c:drm_atomic_helper_commit` | both | read from source |
| 2 | `drm_atomic_helper_prepare_planes(dev, state)` (implicit fences join `state->fence`; a) | same | both | read from source |
| 3 | Blocking (no `NONBLOCK`): `ret = drm_atomic_helper_wait_for_fences(dev, state, true)` — **before** `drm_atomic_helper_swap_state(state, true)`. With a blocking commit the ioctl itself waits here | same | both | read from source |
| 4 | Nonblocking: that inline wait is skipped (`if (!nonblock)`); `swap_state` runs inline and the work is queued on `system_unbound_wq` (`queue_work(system_unbound_wq, &state->commit_work)`); v6.18 additionally takes `drm_atomic_state_get(state)` before queuing | same | both | read from source |
| 5 | `commit_work` runs `commit_tail(state)`, whose first fence step is `drm_atomic_helper_wait_for_fences(dev, state, false)` — before `drm_atomic_helper_wait_for_dependencies` and before `funcs->atomic_commit_tail`, hence before any hardware programming. A nonblocking commit waits in its worker, not in the ioctl | `drm_atomic_helper.c:commit_tail` | both | read from source |
| 6 | Both modes therefore wait on every `plane_state->fence` before the driver programs hardware; the difference is *where the caller blocks* (ioctl vs kernel worker) | rows 3–5 | both | inferred |
| 7 | The wait: `ret = dma_fence_wait(new_plane_state->fence, pre_swap)`; loop `for_each_new_plane_in_state`, skip `if (!new_plane_state->fence)`. `pre_swap` *is* the interruptible flag (kernel-doc `@pre_swap: If true, do an interruptible wait, and @state is the new state.`): interruptible for the pre-swap wait, **uninterruptible** inside `commit_tail` | `drm_atomic_helper.c:drm_atomic_helper_wait_for_fences` | both | read from source |
| 8 | No timeout anywhere: `dma_fence_wait` is `dma_fence_wait_timeout(fence, intr, MAX_SCHEDULE_TIMEOUT)` (kernel-doc comment: "cannot timeout with MAX_SCHEDULE_TIMEOUT"), and `wait_for_fences` passes no timeout of its own. A held fence holds the blocking ioctl (interruptible) or the `commit_tail` worker (uninterruptible) until it signals; the wait returns only its own result | `include/linux/dma-fence.h:dma_fence_wait`, `dma-fence.c:dma_fence_wait_timeout` | both | read from source; inferred (the holding consequence) |
| 9 | Before waiting, `set_fence_deadline(dev, state)` runs (first statement of `wait_for_fences`): the earliest `drm_crtc_next_vblank_start` of the state's CRTCs, applied with `dma_fence_set_deadline(fence, vbltime)`. A hint to the signer, not a timeout | `drm_atomic_helper.c:set_fence_deadline` | both | read from source |
| 10 | Failed wait pre-swap (blocking): `if (ret) return ret;` — the `dma_fence_put` is *after* that check, so the fence is not put on the error path; the error reaches `drm_atomic_helper_commit` and returns to the ioctl. Nothing has been written to hardware. The unwinding differs by pin: v6.6 `err:` runs `drm_atomic_helper_cleanup_planes(dev, state);`, v6.18 runs `drm_atomic_helper_unprepare_planes(dev, state);` | `drm_atomic_helper_wait_for_fences`, `drm_atomic_helper_commit` | both | read from source |
| 11 | Failed wait inside `commit_tail`: the return value is **not checked** (bare call); `funcs->atomic_commit_tail` runs regardless | `commit_tail` | both | read from source (absence of a check) |
| 12 | Success: `dma_fence_put(new_plane_state->fence); new_plane_state->fence = NULL;` — the in-fence is gone before `commit_planes`/`atomic_flush` run | `drm_atomic_helper_wait_for_fences` | both | read from source |
| 13 | The wait's only failure mode is the wait result: `dma_fence_wait_timeout` returns `-ERESTARTSYS` when an interruptible wait is interrupted, `0` on timeout (unreachable via `dma_fence_wait`), remaining jiffies on success; the default wait tests only `DMA_FENCE_FLAG_SIGNALED_BIT` | `dma-fence.c:dma_fence_wait_timeout`, `dma_fence_default_wait` | both | read from source |
| 14 | An async update/flip with a fence set on the new plane state is refused: `if (new_plane_state->fence)` → `"missing fence for async update"` → `-EINVAL` | `drm_atomic_helper.c:drm_atomic_helper_async_check` | both (read at each pin) | read from source |

## d. A fence that signals with an error (`dma_fence_get_status < 0`)

The question, as left open: [`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md)
("Errored fences: where does the kernel decide not to show the frame, if
anywhere? Not found in the files read."), [`vkms-source.md`](vkms-source.md)
§8 (which assumed "`dma_fence_wait` returns the fence error"), and the F3
probe design in [`imx95-board-check-design.md`](imx95-board-check-design.md).

| Fact | Where | Pin | Tag |
|---|---|---|---|
| v6.6 carries a per-fence error status: `dma_fence_get_status` doc — `0` "if the fence has not yet been signaled", `1` "if the fence has been signaled without an error condition", "a negative error code if the fence has been completed in err"; producers set it with `dma_fence_set_error` (a `static inline` in `include/linux/dma-fence.h`); `dma_fence_signal` takes no error argument | `dma-fence.c:dma_fence_get_status`, `include/linux/dma-fence.h` | v6.6 | read from source |
| v6.18 is the same: `dma_fence_get_status` is still defined and exported with the same three-way doc; `dma_fence_signal` still has no error argument; `fence->error` appears in this file only in `dma_fence_release` (`fence->error = -EDEADLK;` when forcing a leaked fence) | same files | v6.18 | read from source |
| No wait path consults the status: `dma_fence_wait_timeout` / `dma_fence_default_wait` test `test_bit(DMA_FENCE_FLAG_SIGNALED_BIT, &fence->flags)` and never inspect `fence->error`; waiting never returns the fence's error — only `0` or the wait's own result | `dma-fence.c` | both | read from source (absence of status checks in the wait paths) |
| The DRM files never read the status: no `dma_fence_get_status` and no fence-error check in `drm_atomic_helper.c` (whole-fence-region answer at each pin) or in `drm_gem_atomic_helper.c` (whole-file answer at each pin); in `sync_file.c` it appears only in the fence-info report (`sync_fill_fence_info` / `sync_file_ioctl_fence_info`: `info->status = dma_fence_get_status(...)`, read at both pins), and in `drm_atomic_uapi.c` it is NOT FOUND at v6.18 (whole-file answer) — at v6.6 the identifier was not probed explicitly, and no fence-handling line read there references any status | all cited | both | read from source (absence) |
| So an `IN_FENCE_FD` fence that signals **with an error** passes `dma_fence_wait` with `ret == 0`, exactly like a clean fence, is put and cleared, and **the commit proceeds and the buffer is programmed and scanned out**. "Refuse to show an errored buffer" is not core behaviour at either pin | rows above + c | both | read from source (absence of any check); inferred (the consequence for scanout, from the wait-then-program order of c) |
| The error is not forwarded: the plane state's fence is cleared inside `wait_for_fences` before `commit_tail` programs hardware; the out-fence is a *different* fence (`drm_crtc_create_fence` per out-fence request) signalled by the vblank-event machinery — `drm_send_event_helper` read at `v7.0` in [`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md) §4 — which never references the in-fence. The vblank event carries no fence status either | c, `drm_atomic_uapi.c:prepare_signaling`; signalling out of scope (see limits) | both | read from source (distinct fences; clearing); inferred (signalling ignores in-fence status: no reference to it survives to the signalling path) |
| The vkms note's premise is therefore wrong: at these pins `dma_fence_wait` does **not** return a fence error. A blocking commit with an errored-but-signalled in-fence **succeeds**; only a signal (not the fence) can abort the pre-swap wait, with `-ERESTARTSYS` | rows above | both | read from source; inferred (the conclusion sentence) |

## e. v6.6 vs v6.18

Read comparisons, row by row against what a and b read at both pins:

| Area | v6.6 → v6.18 | Tag |
|---|---|---|
| `IN_FENCE_FD` set/get (`-1`, double-set `-EINVAL`, `sync_file_get_fence` → `-EINVAL`, get `-1`) | identical | read from source (both pins) |
| `OUT_FENCE_PTR` set/get (`put_user(-1)`, NULL no-op, `-EFAULT`) | identical | read from source (both pins) |
| ioctl order (`prepare_signaling` → branch → `complete_signaling(!ret)`); `TEST_ONLY` skips out-fences; `TEST_ONLY + PAGE_FLIP_EVENT → -EINVAL`; event created for fence-only; `setup_out_fence` `put_user(fd)`; `complete_signaling` `fd_install` / full unwind with `put_user(-1)` | identical | read from source (both pins) |
| uapi around the fences: v6.18 added the atomic async-flip path (`DRM_MODE_PAGE_FLIP_ASYNC` → `set_async_flip(state);`, `drm_atomic_set_property(..., async_flip)`), and `prepare_signaling` runs before that branch | fence-adjacent, not fence-visible: the async check still refuses fenced planes (`-EINVAL`, read at both pins) | read from source (both pins) |
| `sync_file.c` (`sync_file_get_fence` NULL semantics + reference; status only in the info report) | identical | read from source (both pins) |
| `dma-fence.c` / `include/linux/dma-fence.h` (`dma_fence_wait` = wait_timeout with `MAX_SCHEDULE_TIMEOUT`; `dma_fence_get_status` 0/1/−errno, exported; `dma_fence_set_error` inline; signal takes no error; default wait checks only the signalled bit) | identical on all these points | read from source (both pins) |
| `drm_gem_atomic_helper.c` (`usage = fence ? KERNEL : WRITE`, chain, store) | identical | read from source (both pins) |
| `drm_atomic_helper.c` (wait placement `pre_swap=true` pre-swap / `false` in `commit_tail`, `dma_fence_wait(fence, pre_swap)` with no timeout, deadline first, fence put+cleared on success only, `commit_tail` ignoring the wait result, GEM fallback, async fence rejection) | identical, each read at both pins | read from source (both pins) |
| `drm_atomic_helper.c` pre-swap error unwinding | differs: v6.6 `err:` calls `drm_atomic_helper_cleanup_planes`, v6.18 `drm_atomic_helper_unprepare_planes`. Either way the error returns to the ioctl with nothing programmed | read from source (both pins) |
| `drm_atomic_helper.c` nonblock queue | v6.18 takes `drm_atomic_state_get(state)` before `queue_work(system_unbound_wq, ...)`; v6.6 does not show it | read from source (both pins) |

In one line: **no fence-semantics difference between v6.6 and v6.18 in any
file read** — the only changes around these paths are bookkeeping (which
unwind helper the pre-swap error path calls, and a state reference taken
before queueing the nonblock work).

## Answers, in one line each

- **(a)** The core stores only a valid sync-file reference on the plane:
  `-1` accepted, a second fence `-EINVAL`, any fd that is not a resolvable
  sync file `-EINVAL` from the atomic ioctl; no wait at set time.
- **(b)** `OUT_FENCE_PTR` is honoured only on real commits: `TEST_ONLY` (and
  `TEST_ONLY`+event) never produce an fd and leave `-1`; a failed commit
  installs nothing, returns the commit error and rewrites `-1` over the
  pointer; the fd is published uninstalled and `fd_install`ed only on success.
- **(c)** Blocking commits wait (interruptibly) before the state swap in the
  ioctl; nonblocking commits wait in the commit worker inside `commit_tail`
  (uninterruptibly, return value ignored) — in both cases before any hardware
  programming; no timeout applies; the vblank deadline is a hint only.
- **(d)** A fence that signals with an error passes the wait like a clean
  one: nothing in the read core files inspects `dma_fence_get_status`, the
  frame **is** scanned out, and the error reaches neither the out-fence nor
  the vblank event. At v6.18 the same, with the status machinery still
  present but unused by DRM.
- **(e)** The two pins are identical on every fence-semantics point read;
  the changes found around these paths are bookkeeping only (pre-swap
  error-path unwind helper; a state reference before the nonblock
  `queue_work`).

## Open questions

- Where exactly the out-fence signals (event machinery) was cited from the
  `v7.0` read in [`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md); a
  v6.6/v6.18 read of `drm_file.c`/`drm_vblank.c` would close that.
- Whether the v6.18 ioctl DOC comment about test-only fence validation is
  unchanged from v6.6 (a; the v6.6 comment was read).
- `drm_atomic_helper.c` v6.18: the file tail beyond the read window (legacy
  helpers) was not fetched; it holds no fence code per the v6.6 read, but
  that was not verified at v6.18.
- Which driver-visible properties exist for a given running kernel is a
  probe question regardless of what these pins say
  ([`property-presence.md`](property-presence.md)).
