# Expected outcomes with a panthor fence on RK3588 VOP2, read from source (v6.18.65)

Plan #460, item `panthor-expect-source`, 2026-12-15. This page says what the
Linux kernel source predicts for each `drm-harness` fence scenario when the
fence comes from a panthor GPU job (the wait job of
[`panthor-producer-nanopc-t6-2026-12-15.md`](panthor-producer-nanopc-t6-2026-12-15.md)
§5) and the display is the RK3588 VOP2. It is written so that the board page of
the NanoPC-T6-2 run can put the observed `VERDICT` line next to the expected one.
Nothing was run: no board was used and no kernel was booted. It is portability
evidence only and makes no M1, M2 or M3 claim.

Tags: **read from source (v6.18.65, file:line)** names a line of the files
named below at the pinned tag; **read from source (repo)** names a file of this
repository; **inferred** is a conclusion that no line states by itself;
**not read** marks what was not looked at.

## 1. Pin and files

- Tag `v6.18.65` of the stable kernel tree, commit
  `4700e3adf3b24b39dd4929e9c6d62811ba3ccea8` (the kernel of `nanopc-t6-2`,
  [`panthor-producer-nanopc-t6-2026-12-15.md`](panthor-producer-nanopc-t6-2026-12-15.md)
  §1 and §8). Fetched on 2026-12-15 with `git fetch --depth 1
  https://git.kernel.org/pub/scm/linux/kernel/git/stable/linux.git tag
  v6.18.65` into the dependency cache; the line numbers below are of that
  checkout.
- Files read (only the passages cited; the rest was searched with `grep`):
  `drivers/gpu/drm/drm_atomic_helper.c`, `drm_atomic_uapi.c`,
  `drm_gem_atomic_helper.c`, `drm_mode_config.c`, `drm_property.c`,
  `drm_prime.c`, `drm_gem.c`, `drm_syncobj.c`,
  `drivers/gpu/drm/scheduler/sched_main.c`, `sched_fence.c`,
  `drivers/gpu/drm/panthor/panthor_sched.c`, `panthor_drv.c`,
  `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`, `rockchip_drm_fb.c`,
  `rockchip_drm_drv.c`, `rockchip_drm_gem.c`,
  `drivers/dma-buf/dma-fence.c`, `dma-resv.c`, `dma-buf.c`, `sync_file.c`,
  `include/linux/dma-fence.h`, `include/linux/dma-resv.h`.
- Short names: `dah` = `drm_atomic_helper.c`, `dauapi` = `drm_atomic_uapi.c`,
  `gemah` = `drm_gem_atomic_helper.c`, `psched` = `panthor_sched.c`,
  `vop2` = `rockchip_drm_vop2.c`, `fence.h` = `include/linux/dma-fence.h`.
- Not read: the Armbian patches of the board kernel (the board kernels are
  Armbian builds; whether they change panthor, the scheduler or the DRM core
  was not read, as in the panthor producer page §1), the vendor firmware of
  the Mali CSF (its behaviour on a CPU write to a waited address is a board
  question of the probe item), and the panthor teardown on fd close (item
  `panthor-teardown-source`, a separate page).

The existing readings this page rests on and where v6.18.65 differs:

| Page | Read at | Re-check at v6.18.65 |
|---|---|---|
| [`rk3588-vop2-source.md`](rk3588-vop2-source.md) | v6.12 | Same structure; lines moved (`vop2_plane_helper_funcs` `vop2.c:1407-1411` was `:1443-1447`; mode-config funcs `rockchip_drm_fb.c:63-66`, tail `:27-29`). `fence`, `dma_resv` and `prepare_fb` still do not occur in `vop2.c`, `rockchip_drm_drv.c`, `rockchip_drm_fb.c`, `rockchip_drm_gem.c` (`grep`, no match). That page's "tail body not read" is now read: §2.2. |
| [`implicit-sync-prepare-fb-source.md`](implicit-sync-prepare-fb-source.md) | v6.12 | `drm_gem_plane_helper_prepare_fb` unchanged (`gemah:136-198`; usage line `:160`, singleton `:171`, chain `:183`, store `:192`). `dma_buf_import_sync_file` unchanged in effect (`dma-buf.c:467-512`, dispatch `:561-562`). Line numbers only differ. |
| [`errored-fence.md`](errored-fence.md) | notes only | Its open points 1 to 3 and the LCDIF/vkms difference are answered in §2.1 below. |
| [`timeout-policy.md`](timeout-policy.md) | host source | Kernel claims there ("no timeout in the helper's wait", "an in-fence that signals with an error would make a blocking commit fail") are re-read in §2.1; the second one does not hold at v6.18.65. |
| [`imx95-board-check-design.md`](imx95-board-check-design.md) §4 | design | The VERDICT criteria are used as the expected wording; §3 and §4 below. |

## 2. What the kernel does with the fence (read from source)

### 2.1 An errored fence is a signalled fence

| # | Statement | Tag |
|---|---|---|
| 1 | The panthor job's `done_fence` is signalled with an error by `group_term_post_processing()`: for each in-flight job `dma_fence_set_error(job->done_fence, err)` then `dma_fence_signal_locked`. `err` is `-EINVAL` for a fatal queue, else `-ETIMEDOUT` if `group->timedout`, else `-ECANCELED`. | read from source (v6.18.65, `psched:2081-2112`; choice `:2097-2102`; set and signal `:2109-2110`) |
| 2 | `GROUP_DESTROY` sets `group->destroyed` and, for a group on a firmware slot, queues the scheduler tick immediately; a group not on a slot gets its `term` work queued. `group_can_run()` is false when `destroyed` or `timedout` is set, so the termination path above reports `-ECANCELED` for a destroy that is not a timeout. The ioctl returns 0 at once; the fence is signalled later by that work. | read from source (v6.18.65, `psched:3662-3690`, `:1940-1946`, `:2133`); "returns before the fence is signalled" is inferred |
| 3 | The fence that the harness exports is the scheduler's `finished` fence of the job: panthor pushes `&job->base.s_fence->finished` into the out-sync syncobj, and `drm_syncobj` exports a syncobj fence as a `sync_file`. | read from source (v6.18.65, `panthor_drv.c:502`, `:565-584`; `drm_syncobj.c:792`) |
| 4 | The `finished` fence takes the error of the job's `done_fence`: the scheduler callback calls `drm_sched_job_done(s_job, f->error)`, and `drm_sched_fence_finished()` sets that error before signalling. | read from source (v6.18.65, `sched_main.c:389-393`, `:368-380`; `sched_fence.c:80-85`) |
| 5 | The `finished` fence has no `wait` op, so `dma_fence_wait_timeout()` uses `dma_fence_default_wait()`, which leaves the loop when the signalled bit is set and returns the remaining timeout, not the error. | read from source (v6.18.65, `sched_fence.c:189-194`; `dma-fence.c:501-531`, `:778-826`) |
| 6 | `dma_fence_wait()` returns `0` or `-ERESTARTSYS` only: `ret < 0 ? ret : 0`. A fence that signalled with an error and was waited for returns 0. | read from source (v6.18.65, `fence.h:632-644`, doc `:620-631`) |
| 7 | `drm_atomic_helper_wait_for_fences()` calls `dma_fence_wait(new_plane_state->fence, pre_swap)`, returns early only if that is non-zero, then drops the fence and sets it to `NULL`. It never reads the fence's error. Its documentation says "Returns zero if success or < 0 if dma_fence_wait() fails". | read from source (v6.18.65, `dah:1833-1864`, wait `:1854`, drop `:1858-1859`) |
| 8 | No `fence->error`, `dma_fence_get_status` or `dma_fence_set_error` appears in `drm_atomic_helper.c`, `drm_atomic_uapi.c`, `drm_gem_atomic_helper.c`, `rockchip_drm_vop2.c`, `rockchip_drm_drv.c`, `rockchip_drm_fb.c` (`grep`, no match). Nothing in the commit path tests the error before programming the planes. | read from source (v6.18.65, `grep` of those files) |
| 9 | For a nonblocking commit the wait is in `commit_tail()` (run by the worker queued at `dah:2307`) as `drm_atomic_helper_wait_for_fences(dev, state, false)`, and its return value is not used. For a blocking commit it is `wait_for_fences(dev, state, true)` before `swap_state` and only a non-zero (interrupted) return aborts the commit. | read from source (v6.18.65, `dah:2055`, `:2270-2272`, `:2307-2309`) |

Conclusion (inferred from rows 1 to 9): an errored panthor fence behaves
exactly like a successful one in the DRM core and in VOP2. The commit waits for
the signal, then proceeds, and the frame is scanned out. The error status is
visible only to code that asks the fence (`SYNC_IOC_FILE_INFO` reports
`dma_fence_get_status`, which is the negative errno for an errored fence:
`sync_file.c:323`, `dma-fence.c:702-713`). This closes open point 1 and 2 of
[`errored-fence.md`](errored-fence.md) §4: both notes that disagreed there were
describing a different part of the path; at v6.18.65 the wait returns 0 and the
error is not tested. The vkms note's "would fail" does not hold for the default
wait of this fence type (row 6); a fence whose own `wait` op returned a negative
value would be the exception (`fence.h:627-629`), and neither the panthor
queue fence nor the scheduler `finished` fence has such an op (rows 3, 5; the
panthor queue fence ops were not read, but `job->done_fence` is never waited by
the display, only its `finished` wrapper is).

### 2.2 VOP2 commit path

| # | Statement | Tag |
|---|---|---|
| 10 | VOP2 plane helpers: `atomic_check`, `atomic_update`, `atomic_disable`; no `prepare_fb`, no `cleanup_fb`. | read from source (v6.18.65, `vop2:1407-1411`) |
| 11 | `drm_atomic_helper_prepare_planes()` calls `drm_gem_plane_helper_prepare_fb()` for a plane without `prepare_fb` when the driver has `DRIVER_GEM`; Rockchip declares `DRIVER_MODESET \| DRIVER_GEM \| DRIVER_ATOMIC`. | read from source (v6.18.65, `dah:2812-2845`; `rockchip_drm_drv.c:233`) |
| 12 | Mode config: `atomic_commit = drm_atomic_helper_commit`, `atomic_check = drm_atomic_helper_check`, `atomic_commit_tail = drm_atomic_helper_commit_tail_rpm`. The tail runs `commit_modeset_disables`, `commit_modeset_enables`, `commit_planes`, `fake_vblank`, `commit_hw_done`, `wait_for_vblanks`, `cleanup_planes`; no fence step. The wait comes before it, in `commit_tail()`. | read from source (v6.18.65, `rockchip_drm_fb.c:27-29`, `:63-66`; `dah:2010-2026`, `:2055`, `:2069`) |
| 13 | `vop2_crtc_atomic_flush()` calls `vop2_cfg_done()` and stores the page-flip event in `vp->event`; the interrupt handler for RK3588 (version below RK3576) sends it with `drm_crtc_send_vblank_event()` at the next frame-start interrupt once the CFG_DONE bit of that video port is clear. So the `Presented`/flip event of frame B arrives after the wait returned plus the hardware taking the register update. | read from source (v6.18.65, `vop2:1850-1873`, `:2220-2243`) |
| 14 | A nonblocking commit that finds the previous commit of the same plane, CRTC or connector not yet at `flip_done` returns `-EBUSY`; a blocking commit waits for the previous one (`flip_done`, 10 s timeout then an error log). A held frame B therefore also holds back any later nonblocking commit on that output. | read from source (v6.18.65, `dah:2582`, `:2604`, `:1956`); consequence for the harness inferred |
| 15 | `set_fence_deadline()` calls `dma_fence_set_deadline()` on each plane fence before the wait; the scheduler `finished` fence forwards it to its parent, and panthor's queue fence ops have no `set_deadline` that this reading found. The deadline only matters for a boost, not for the wait. | read from source (v6.18.65, `dah:1775-1808`, `:1841`; `sched_fence.c`, `drm_sched_fence_set_deadline_finished`; `grep set_deadline panthor/*.c` no match); effect inferred |

The `composition-drm` backend commits frame B nonblocking with a page-flip event
(`crates/composition-drm/src/lib.rs:1408-1412`, read from source (repo)): only
the first commit of an output (A, the modeset) is blocking. So in every scenario
below the wait is in the commit worker, the ioctl returns at once, and the
harness sees the effect only through the missing or arriving flip event.

### 2.3 Implicit sync on a VOP2 framebuffer

| # | Statement | Tag |
|---|---|---|
| 16 | `DMA_BUF_IOCTL_IMPORT_SYNC_FILE`: flags outside `DMA_BUF_SYNC_RW` or zero flags give `-EINVAL`; an fd that is not a `sync_file` gives `-EINVAL`; `DMA_BUF_SYNC_WRITE` stores usage `WRITE`, else `READ`; each unwrapped fence is added with `dma_resv_add_fence`. | read from source (v6.18.65, `dma-buf.c:480-503`) |
| 17 | `drm_gem_plane_helper_prepare_fb`: `usage = fence ? DMA_RESV_USAGE_KERNEL : DMA_RESV_USAGE_WRITE`; per framebuffer plane `dma_resv_get_singleton(obj->resv, usage, &new)`; with an explicit fence and a non-empty `new` they are chained; without an explicit fence `new` becomes `state->fence`. | read from source (v6.18.65, `gemah:160`, `:171`, `:174-190`) |
| 18 | The unlocked iterator that `dma_resv_get_singleton` uses (through `dma_resv_get_fences`) yields a fence only if it is **not signalled** and `cursor->usage >= fence_usage`. A fence that is already signalled (also one signalled with an error) is skipped, and `dma_resv_add_fence` replaces a signalled old entry. | read from source (v6.18.65, `dma-resv.c:402-403`, `:300-316`, `dma_resv_get_singleton` `:627-660`) |
| 19 | Usage order is `KERNEL`, `WRITE`, `READ`, `BOOKKEEP`; an iterator at `WRITE` skips `READ` entries. | read from source (v6.18.65, `dma-resv.h:84`, `:92`, `:100`, `:116`; `dma-resv.c:508`) |
| 20 | The dumb buffer is a GEM object with `obj->resv = &obj->_resv`; Rockchip's object funcs have no `export`, so PRIME export is `drm_gem_prime_export`, whose dma-buf has `.resv = obj->resv`. A fence imported on the dma-buf lands in the reservation object that `prepare_fb` reads for the framebuffer. | read from source (v6.18.65, `drm_gem.c:191-193`; `rockchip_drm_gem.c:273-280`; `drm_prime.c:386-392`, `:915-931`); identity of the objects inferred; that the harness frame is built from the same handle is the harness's business (see `implicit-sync-prepare-fb-source.md` §4) |

## 3. Expected outcomes per scenario

The harness names, verdict wording and observations are those of the tree at the
tip of `main` when this page was written
(`tools/drm-harness/src/fence_judge.rs`, `fences.rs`, `fence_badfd.rs`,
`implicit_sync.rs`, read from source (repo)); the F3a wording is the design's
(`imx95-board-check-design.md` §4) because the code for it is the item
`harness-panthor-fake` and was not landed when this page was written. Where the
landed text differs, the landed text wins and the expectation below applies to
its meaning.

Common setup (all scenarios): frame A is committed first without a fence
(blocking modeset), B is committed after it as a nonblocking page flip with a
flip event; a panthor point is a wait job that releases when the producer
writes a value above `point - 1` (design §5). `<hold>` stands for `--hold-ms`.

### 3.1 Expected-verdict table

| Scenario | Kernel behaviour expected (source) | Expected `VERDICT` line | Tag |
|---|---|---|---|
| F1 `fence-hold` | B's worker blocks in `dma_fence_wait` on the held panthor fence (`dah:2055`, `:1854`); no flip event for B, A's buffers are not released (the flip event and the cleanup of A's framebuffer follow the tail, `dah:2010-2026`). | `VERDICT fence-hold PASS no latch for <hold> ms, frame A kept on its planes` | read from source; the verdict is inferred |
| F2 `fence-signal` | Release job writes the value, the wait job and the `finished` fence signal (error 0), the worker proceeds, B is programmed, the flip event follows at the next frame-start interrupt after CFG_DONE (`vop2:2220-2243`). Per repetition one `latched`, then `Presented`, then `Released` of A's buffers. | `VERDICT fence-signal PASS presented after signal n=20 median_ms=<x> max_ms=<y> violations=0` (with `--repeats` other than 20, that `n`) | read from source; verdict inferred; latency values not measured |
| F3a `fence-error` | `GROUP_DESTROY` (or the 5 s timeout) signals the fence with `-ECANCELED` (`-ETIMEDOUT`): the wait returns 0 (rows 5 to 7), the error is not tested (row 8), the commit proceeds, **B is scanned out**; flip event follows as in F2; `SYNC_IOC_FILE_INFO` of the fence reports the negative errno. | `VERDICT fence-error FAIL frame B shown after an errored fence` (design wording; a kernel result recorded against the design policy "not displaying is preferable", `imx95-board-check-design.md` §4 F3; it is not a harness defect) | read from source for the kernel part; the verdict mapping is the design's |
| F3b `fence-badfd` | Needs no source. Negative (`-2`): range check of the property (`IN_FENCE_FD` is a signed range `-1..INT_MAX`) fails first; closed fd and a memfd: `sync_file_get_fence()` returns NULL and the property set returns `-EINVAL`. All three refused before any commit; A stays. | `VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22` | read from source (`drm_mode_config.c:298-303`; `drm_property.c` `drm_property_change_valid_get`; `dauapi:1018-1022`, `:488-497`; `sync_file.c:79-116`) |
| F4 `fence-timeout` | Two runs, each its own point: held `<hold>` ms, signalled, B latches. The engine's latch timeout (`hold/2` and `hold*2` by default) is a harness timer, not the kernel's; the kernel's wait does not care. Below L: a latch timeout is reported while held and B is not dropped; above L: none. B latches after each signal; no second timeout. | `VERDICT fence-timeout PASS below L=<hold/2>ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=<2*hold>ms: timeout_reported=no latched_after_signal=yes second_timeout=no` | read from source for the kernel part; the reported-timeout part is inferred from the design (§4 F4) and the engine, not from the kernel |
| `implicit-hold` | B committed without `IN_FENCE_FD`; the panthor fence sits as a `WRITE` entry on B's dma-buf; `prepare_fb` collects it at usage `WRITE` and stores it as `state->fence`; the worker waits for it. Held until the release, then B latches. | `VERDICT implicit-hold PASS no latch for <hold> ms with an unsignalled implicit write fence, frame A kept on its planes; B latched <ms> ms after the signal` | read from source (rows 16 to 20); verdict inferred |
| `implicit-override` | B committed with an already signalled `IN_FENCE_FD`; usage drops to `KERNEL`; the imported `WRITE` fence is not collected; B is not held and latches without waiting. | `VERDICT implicit-override PASS frame B latched <ms> ms after the commit with a signalled IN_FENCE_FD while the implicit write fence was unsignalled: the explicit fence overrides it` | read from source (`gemah:146-160`, row 17); verdict inferred |

`PASS` here means "the observation equals the expectation of the source". A
board page should print the observed line, this expected line, and for each
difference the cause from §3.2 to §3.8.

### 3.2 F1: hold

Expected observations (inferred from rows 7, 9, 12 to 14): no `latched` and no
`Presented` for B during `<hold>`; no `Released` for A's buffers; no `Dropped`;
after the release `Presented` for B, A released. Nothing in the kernel times
this wait out (the helper's wait is `MAX_SCHEDULE_TIMEOUT`, `fence.h:635-641`);
the only bound is panthor's own job timeout, §4.

What would make the observed verdict differ:

- **FAIL `frame B latched while the fence was unsignalled`** if the panthor
  fence signalled early. Causes in the source: the 5000 ms job timeout fired
  (`-ETIMEDOUT` signal, §4), the group was torn down or destroyed (`-ECANCELED`,
  rows 1, 2), the group was terminated by a GPU reset (not read), or the wait job
  was not blocking at all (the wait condition satisfied at once, for example the
  value already above `point - 1`, an encoding fault of the host module, not a
  kernel property). The harness's `--hold-ms` above the 4000 ms limit is BLOCKED
  before this can happen (§4).
- **FAIL `frame B dropped while the fence was unsignalled`** if the engine
  dropped B (a harness-side timeout), not a kernel result.
- **PASS with no hold in the picture** is not possible to tell from the harness
  log: the harness sees planes and events, not the panel (`imx95-board-check-design.md`
  §4 F1 note; the camera or a KVM picture decides what is on screen).
- **BLOCKED** reasons unrelated to the kernel wait: `IN_FENCE_FD missing on plane
  <id>`, a `panthor-*` source reason, or no connected output (the 2026-12-12
  NanoPC-T6-2 page recorded both HDMI connectors disconnected,
  [`in-fence-nanopc-t6-2-2026-12-12.md`](in-fence-nanopc-t6-2-2026-12-12.md)).

### 3.3 F2: signal

Expected (inferred from rows 7, 9, 12, 13): exactly one `latched`, then
`Presented`, then `Released` of A's buffers, per repetition; `latched + dropped =
submitted`; zero early presents (`violations=0`: B must not present during the
100 ms `PRE_SIGNAL_MS` before the signal). The size of `signal_to_presented_ms`
is not predicted here as a number: the kernel part is the wait wake-up plus up to
one refresh period to the next frame-start interrupt after CFG_DONE
(`vop2:2220-2243`, inferred); the producer part, a GPU `SYNC_SET64` job on the
second queue and the firmware's `CSG_SYNC_UPDATE`, has no source number (design
§2.7 row "Does the GPU see a CPU write?"; not read, firmware). A panthor
latency is therefore not comparable with a `sw_sync` latency of another board
without saying so.

What would make it differ:

- **FAIL `rep <n>: submission <id> not presented within 1000 ms of the signal`**
  if the release does not reach the waiting job: a CPU write the firmware does not
  see for a resident queue, or a release job on the second queue not run (panthor
  design §2.7). That is a producer problem, not a display one.
- **FAIL `violations=<n>`** if B presented during the pre-signal window, i.e.
  the fence was not held (see F1).
- The 20 repetitions use 20 points on one queue; they are ordered, each is
  released before the next is created (`fences.rs` signal loop, read from source
  (repo)), so they never approach the job timeout (§4).

### 3.4 F3a: errored fence (the question of this page)

**Expected: B is shown.** From rows 5 to 9 (§2.1): the errored panthor fence is
a signalled fence; `drm_atomic_helper_wait_for_fences` returns 0 and does not
read the error; the nonblocking worker ignores the return value anyway; nothing
after the wait, in the stock tail or in VOP2, consults the error. So after
`fail()` the kernel scans out frame B, the flip event arrives, A's buffers are
released, and the engine sees `Presented` for B and no `Dropped`. This is
the outcome the design called "may still run the commit", now read from source
rather than guessed (`imx95-board-check-design.md` §4 F3a, `errored-fence.md`
§3 "differ or silent"). Whether the engine ought to know is the readiness-token
side (`timeout-policy.md` (c)): the kernel offers no refusal.

Expected observations:

| Item | Expected | Tag |
|---|---|---|
| Fence status after `GROUP_DESTROY` | `-ECANCELED` (125, status `-125`), signalled after the destroy work ran | read from source (`psched:2097-2102`, `:3662-3690`) |
| Fence status after letting the job run out | `-ETIMEDOUT` (110, status `-110`) at about the job timeout | read from source (`psched:2099`, `:3307-3341`) |
| Status from a command-stream fault | `-EINVAL` (22), not used on purpose | read from source (`psched:2097`, `:1438`) |
| Kernel result for the commit | accepted, B scanned out, `Presented` for B | inferred from rows 5 to 9 |
| `VERDICT` | `fence-error FAIL frame B shown after an errored fence` | design wording; the mapping from "shown" to FAIL is the design's policy |
| Group afterwards | cannot take new jobs (`group_can_run()` false), a new group is needed before the next point | read from source (`psched:1940-1946`; panthor design §2.6) |

What would make it differ:

- **PASS** only if the kernel did *not* scan B out. Nothing in the source
  provides that, so a PASS on the board would be a surprise to explain, most
  likely a harness-side effect (the engine dropping B on its own, a refused commit
  for another reason, or B never committed).
- **Status 0 right after the destroy**: the ioctl returns before the fence is
  signalled (row 2, inferred). A harness that reads the status immediately after
  `GROUP_DESTROY` may see `0` ("active") and should wait for the signal.
- **`-ETIMEDOUT` instead of `-ECANCELED`**: if the harness reaches the destroy
  only after the 5000 ms job timeout, the fence has already signalled with
  `-ETIMEDOUT` (`group->timedout` has priority over `destroyed`, `psched:2097-2102`),
  and B was already scanned out at about 5 s. The errno recorded must be checked,
  not assumed.
- **`-EINVAL`**: a fault in the harness's own command stream (fatal queue), a
  host module defect; not an F3a result.
- The commit is also not refused when the errored fence is already signalled at
  commit time; it is simply an already-signalled in-fence.

### 3.5 F3b: bad descriptor

Needs no fence source; it is the same on every RK3588 board and does not depend
on panthor. Expected (read from source): all three cases refused with `EINVAL`
(22) by a `TEST_ONLY` request, so no commit, A stays and B's buffers stay usable.
Negative `-2`: the property's valid range is `-1..INT_MAX`, so
`drm_property_change_valid_get` fails and `-EINVAL` is returned at
`dauapi:1021-1022`; `-1` itself is "no fence" (`dauapi:491-492`) and is not a
bad case. Closed fd and not-a-`sync_file`: `sync_file_fdget()` returns NULL
(`fget` fails, or `f_op != &sync_file_fops`, `sync_file.c:79-93`) and the property
set returns `-EINVAL` (`dauapi:495-497`).

What would make it differ: a descriptor that happens to be open and a
`sync_file` (a closed number reused between creation and use) is accepted; the
harness takes the number from a memfd closed again before the request, so a
race with another thread opening a file is the only source cause (inferred).
BLOCKED if the plane has no `IN_FENCE_FD` or no output is connected.

### 3.6 F4: waiting versus `latch_timeout`

The kernel part equals F1 plus F2 twice. The two runs create one point each;
the second is created after the first was signalled and B latched, so the
panthor queue never has two pending points (the harness code, read from source
(repo), `fences.rs` `timeout_run`). The latch-timeout expectations are the
engine's: with `L` below `<hold>` a `latch_timeout` is reported while the
fence is held and the submission stays pending; with `L` above, none; after the
signal B latches and no second timeout follows. The kernel does not report
anything to the engine while the worker waits (rows 9, 13), so the timeout is
raised by the engine's clock alone (inferred; `timeout-policy.md` (a)).

What would make it differ:

- **FAIL `submission dropped while the fence was unsignalled`** if the engine
  dropped the submission on its timeout (a policy result, not a kernel one).
- **FAIL `frame B did not latch after the signal`** or **`second latch_timeout
  after the signal`** if the signal was late: the release job's latency is
  larger than `L` below, for example when `L` is shorter than the producer's own
  release time (not read).
- **`timeout_reported=no` below `L`** if the engine does not arm its latch
  timer while a frame waits on a readiness token; recorded, not a failure.
- With the defaults the second `L` is `2 * <hold>` (8000 ms at 4000): larger than
  panthor's 5000 ms, which is fine because the fence is released at `<hold>`;
  the latch timer, not the job timer, is what `L` is compared with.

### 3.7 `implicit-hold`

The panthor fence is imported with `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` and the
`DMA_BUF_SYNC_WRITE` flag (usage `WRITE`, row 16) on B's exported dma-buf. B is
committed with no `IN_FENCE_FD`, so `state->fence` is empty and `prepare_fb`
uses usage `WRITE` (row 17): the panthor `finished` fence is the plane fence and
the worker waits for it (rows 7, 9). Hold, then release, then B latches; same
observations as F1 and F2. This is the same kernel mechanism as in
[`implicit-sync-prepare-fb-source.md`](implicit-sync-prepare-fb-source.md) §5,
now at v6.18.65 and with a GPU fence in place of `sw_sync`.

What would make it differ:

- **FAIL `frame B latched while the implicit write fence was unsignalled (no wait
  on the dma-buf's fences ...)`** if the fence was not in the reservation object
  that `prepare_fb` reads: imported with `DMA_BUF_SYNC_READ` (usage `READ` is
  skipped at `WRITE`, row 19); the framebuffer was created from another GEM
  object than the exported one (row 20); or the fence was already signalled when
  `prepare_fb` ran, because **a signalled fence is skipped, and an errored but
  signalled fence too** (row 18). For a panthor fence the last case is a hold
  that ended before the commit (job timeout, group destroyed).
- **BLOCKED `no DMA_BUF_IOCTL_IMPORT_SYNC_FILE`** if the ioctl returns `ENOTTY`
  (`dma-buf.c:565-566`); not expected on v6.18.65 with `CONFIG_SYNC_FILE=y`.
- **BLOCKED `dma-buf export failed`**: PRIME export of the dumb buffer failed.
- **FAIL `frame B dropped, not latched after the signal`** is an engine result.
- **Implicit with an errored fence** is a separate case this scenario does not
  run: an errored fence on the dma-buf would be waited like any unsignalled one
  and, once signalled with an error, treated as signalled (rows 5 to 8), so B
  would be shown; if it was already signalled when `prepare_fb` ran it would not
  even be collected (row 18). Inferred.

### 3.8 `implicit-override`

Two points are created in order: the explicit one is released at once (a signalled
fence, `IN_FENCE_FD` of B), then the implicit one stays unsignalled on B's
dma-buf (`implicit_sync.rs` `over`, read from source (repo)). `state->fence` is
set from `IN_FENCE_FD` (`dauapi:488-497`), so `prepare_fb` uses usage `KERNEL`
(`gemah:160`); the imported `WRITE` entry is not collected (row 19) and only a
`KERNEL` entry of the buffer would be chained (`gemah:174-187`); the harness
creates none. The worker's wait is on the already signalled explicit fence and
returns at once, so B latches without waiting for the implicit fence, the flip
event follows within about a frame (inferred).

What would make it differ:

- **FAIL `frame B did not latch within <hold> ms with a signalled IN_FENCE_FD; it
  latched ... after the implicit write fence was signalled: the kernel waited for
  the implicit fence`** if some part of the kernel obeys both fences. Not
  expected from the source; a vendor or Armbian patch to `prepare_fb`, or a driver
  `prepare_fb` of its own, are the causes to check (not read for the Armbian
  kernel).
- **The implicit fence must still be unsignalled at the commit**: it is a later
  point on the same timeline, so its wait value is above the value that released
  the explicit point (design §5); it stays held until the harness writes its
  value. If it had already signalled, `prepare_fb` would skip it (row 18) and the
  scenario would pass for the wrong reason. Inferred.
- The implicit point stays pending after B latched until the guard releases all
  points at the end of the run; this must happen inside the 5000 ms job timeout
  of that job (§4), or the end-of-run release finds a fence that already signalled
  with `-ETIMEDOUT`, which is harmless to the display (§2.1) but ends the
  `GROUP` (the next scenario needs a new one).

## 4. The 4000 ms hold limit, per scenario

The panthor job timeout is 5000 ms (`JOB_TIMEOUT_MS`, `psched:91`, `:3396`) and
keeps running while a queue is blocked on a sync wait (`psched:1122-1129`,
`:3260-3269`; panthor design §2.6). At the timeout `queue_timedout_job()` marks
the group `timedout`, and `group_term_post_processing()` signals every in-flight
job with `-ETIMEDOUT` (`psched:3307-3341`, `:2097-2111`). From the display's
side that is just a signal (§2.1): a hold longer than the job timeout does not
fail; it ends in B being shown at about 5 s with an errored fence.

Scheduler details that matter for several points (read from source (v6.18.65)):

- The timer is one per queue scheduler (`psched:3396`); `drm_sched_job_begin()`
  re-arms it with `mod_delayed_work` for each job that starts
  (`sched_main.c:403-410`, `:501-508`), the finished job cancels it and the next
  pending job re-arms it (`sched_main.c:1127-1160`, `:1139`, `:1154`). So the
  timer runs from the **latest job start or the previous job's finish**, and
  fires on the head of the pending list.
- The timer is suspended while the group is off its firmware slot and not blocked,
  and resumes when the queue is programmed (`psched:1092-1095`, `:1122-1129`,
  `:3260-3269`): a group waiting for a slot does not use up its budget.
- Each queue has its own `drm_gpu_scheduler` with its own timeout
  (`psched:3385-3396` in the queue creation, `drm_sched_init` at `:3473`). The
  release jobs run on the second queue, so they do not touch the wait queue's
  timer.

Per scenario (limit `PANTHOR_HOLD_LIMIT_MS` = 5000 less a 1000 ms margin = 4000
ms; `--hold-ms` above it is BLOCKED with that reason, design §5):

| Scenario | Longest time one point is pending | Against 5000 ms |
|---|---|---|
| F1 | `<hold>` plus the commit and event collection after creation, one point | `<hold>` of 4000 leaves about 1000 ms. |
| F2 | `PRE_SIGNAL_MS` (100 ms) per repetition, 20 points one after the other | Far below; the 20 repetitions together are not bounded by the timer because each point is released before the next is created. |
| F3a | Time from creation to `fail()` (design: the destroy while the job waits) | If the harness holds `<hold>` before the destroy, same as F1. Past 5000 ms the status becomes `-ETIMEDOUT` and B is shown before the destroy (§3.4). |
| F3b | no fence | Not applicable; no limit applies and no BLOCKED by the hold limit. |
| F4 | Two points, one per run; each `<hold>` ms plus the signal wait. The second point is created after the first latched, so the pending list holds one job at a time. The total is about `2 * <hold>` plus the settle times, but no single point exceeds its own `<hold>`. | Each run is against its own 5000 ms; they do not add up (timer cancelled at finish, `sched_main.c:1139`). If several points were created back to back without being released (not what this harness does), each new job start re-arms the timer (`sched_main.c:507`), which only lengthens the older points' budget; a limit counted from the first creation stays conservative. |
| `implicit-hold` | `<hold>` plus the signal wait, one point | As F1. |
| `implicit-override` | The explicit point is released at once; the implicit point lives from its creation to the end-of-run release (hold window `<hold>` or until B latched, plus the post-run settle) | Counts as `<hold>` plus settle; BLOCKED when `<hold>` is above the limit like the others. |

Which scenarios the limit applies to is the harness's rule
(`blocked_by_hold_limit`, `tools/drm-harness/src/fences.rs:381-393`, read from
source (repo), and design §5): `fence-hold`, `fence-timeout`, `implicit-hold` and
`implicit-override` with a hold over the limit; with the default `--hold-ms 5000`
those four are BLOCKED (reason naming the limit), and the board page uses a hold of
4000 ms or less. `fence-signal` and `fence-badfd` are not held and are not
affected; `fence-error` is the item of `harness-panthor-fake`.

## 5. What would make any scenario differ: summary

| Cause | Scenarios | Evidence class |
|---|---|---|
| Panthor job timeout (5000 ms) reached, group `timedout` | F1, F3a, F4, implicit-hold, implicit-override | read from source (§4) |
| `GROUP_DESTROY` or a group teardown (also on fd close, see `panthor-teardown-source.md`) | all with a fence | read from source (§2.1 row 2) |
| GPU reset in between | all with a fence | not read |
| CPU write not seen by a resident queue, release only by a GPU job | F2, F4, implicit-hold | not read (firmware); the probe item decides |
| Armbian patches to panthor, the scheduler, `prepare_fb`, or `drm_atomic_helper` | all | not read |
| Fence imported with `DMA_BUF_SYNC_READ`, wrong GEM object, fence already signalled at `prepare_fb` | implicit-hold | read from source (rows 18 to 20) |
| No connected output, `IN_FENCE_FD` missing on a plane | all | observed on this board earlier (2026-12-12 page), not a kernel property |
| A later nonblocking commit while B is held: `-EBUSY` | any scenario after a held frame | read from source (row 14); the harness settles each scenario's pending commit before the next |
| Engine-side drop or latch timeout | F1, F4, implicit scenarios | engine behaviour, `timeout-policy.md` |

## 6. Not verified

- Nothing was run; every expected line is a prediction, not an observation.
- The Armbian kernel's patches and the Mali firmware behaviour.
- `vop2_plane_atomic_update` for any wait of its own (`grep` shows no
  `fence`); the whole VOP2 hardware path after the tail.
- The wording of the F3a verdict as it will land in `tools/drm-harness`.
- Timing: no number here is a measurement; the size of the signal-to-presented
  latency and the real length of a hold are board questions for the run page.
- The panthor queue fence ops (`panthor_queue_fence_ops`) and the teardown on fd
  close were not read here.
