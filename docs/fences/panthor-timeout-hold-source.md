# panthor timeout-hold after destroy-status: source reading

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #460, item `timeout-hold-source`, 2026-12-15. On the first nanopc-t6-2 session the
`panthor-probe` check `timeout-hold` FAILed in 2 of the 4 runs where it came right after
`destroy-status`
([`panthor-producer-run-nanopc-t6-2-2026-12-15.md`](panthor-producer-run-nanopc-t6-2-2026-12-15.md)).
This page reads the board logs, the probe and device code and the Linux panthor driver to
explain the most likely cause, and says what the probe could change. Nothing was run on a board
for this page. No code and no dated board page was changed. This is portability evidence only,
with no M1, M2 or M3 claim.

Every claim carries one of three tags:

- `observed`: read from a board log file in this repository. The file is named. The board
  sessions were on 2026-12-15.
- `read from source`: read from the code. Kernel lines are those of upstream stable `v6.18.65`
  (the kernel of nanopc-t6-2), with file and function. Repository lines are those of commit
  `623522e4`.
- `inferred`: reasoning from the above that no source line or log shows directly.

Short names used below:

- `RUN1` = `docs/fences/panthor-producer-run-nanopc-t6-2-2026-12-15/` (first session).
- `RUN2` = `docs/fences/panthor-producer-run-nanopc-t6-2-display-2026-12-15/` (second session).
- `PT` = `drivers/gpu/drm/panthor/`.
- `probe` = `tools/drm-harness/src/panthor_probe.rs`.
- `dev` = `crates/composition-fd/src/panthor.rs`.

## 1. Sources

| Item | Value | Tag |
|---|---|---|
| Kernel | Upstream stable tag `v6.18.65` (commit `4700e3adf3b2`), fetched on 2026-12-15 into the dependency cache with a sparse `git fetch --depth 1` of `drivers/gpu/drm/panthor/`, `drivers/gpu/drm/scheduler/`, `include/uapi/drm/panthor_drm.h` and `arch/arm64/boot/dts/rockchip/rk3588-base.dtsi` from `https://git.kernel.org/pub/scm/linux/kernel/git/stable/linux.git`. The board reports `6.18.65-current-rockchip64` (`RUN1/environment.txt`, `RUN2/environment.txt`) | read from source; the board kernel version is observed |
| Armbian patches and the board's own device tree | Not read. Kernel claims hold for the boards only as far as their files match upstream | inferred |
| Mali CSF firmware and GPU cache hardware | No source here. Where a point depends on them, the row says so | inferred |
| Earlier pages | [`panthor-teardown-source.md`](panthor-teardown-source.md) (fd close, destroy, the 5000 ms timer, CPU write), [`panthor-producer-run-nanopc-t6-2-2026-12-15.md`](panthor-producer-run-nanopc-t6-2-2026-12-15.md), [`panthor-producer-run-nanopc-t6-2-display-2026-12-15.md`](panthor-producer-run-nanopc-t6-2-display-2026-12-15.md) | cited, not changed |

## 2. What the logs show

Every run that included `timeout-hold`:

| Log file | Check right before `timeout-hold` | `timeout-hold` result | Tag |
|---|---|---|---|
| `RUN1/attempt1/panthor-probe.txt` | `destroy-status` (`ended_ms=0.281 recreate=ok new_job=signalled`) | **FAIL** `held_ms=0.109 status=1 signalled_without_release=yes ... group_state=0x0 timed_out=no` | observed |
| `RUN1/attempt2/panthor-probe.txt` | `destroy-status` (`ended_ms=0.236`) | PASS `held_ms=5128.948 status=-110 group_state=0x1 timed_out=yes` | observed |
| `RUN1/panthor-probe.txt` (final run) | `destroy-status` (`ended_ms=0.247`) | PASS `held_ms=5096.681 status=-110` | observed |
| `RUN1/probe-extra/destroy-status_timeout-hold.txt` | `destroy-status` (`ended_ms=0.029`), first check of the process | **FAIL** `held_ms=0.116 status=1 signalled_without_release=yes ... group_state=0x0 timed_out=no` | observed |
| `RUN1/probe-extra/cpu-release_timeout-hold.txt` | `cpu-release` (`signalled=yes value=1`) | PASS `held_ms=5125.748 status=-110` | observed |
| `RUN1/probe-extra/timeout-hold-alone.txt` | none (only check) | PASS `held_ms=5103.725 status=-110` | observed |
| `RUN2/panthor-probe.txt` | `destroy-status` (`ended_ms=0.283`) | PASS `held_ms=5053.139 status=-110` | observed |

Corrections and facts:

| Point | Detail | Tag |
|---|---|---|
| Count | The item's brief says the second session passed 5/5. The logs show one `timeout-hold` run in `RUN2`. The 5 is the count of PASS holds over both sessions, which lie between 5053.139 and 5128.948 ms (observed 2026-12-15). Right after `destroy-status` the check PASSed 3 times and FAILed 2 times. It PASSed in both runs without `destroy-status` before it | observed (`RUN1/*`, `RUN2/panthor-probe.txt`, as listed above) |
| The FAIL is early, not late | Both FAILs ended **0.1 ms** after the check started, with status **1**: signalled without error. The job was pending when submitted: `timeout_hold` first runs `pending_first`, and a fence already ended there would print `ended_before_release=yes` instead (`probe`:456-472, :685-688). Neither the 8000 ms bound nor the 5000 ms kernel timer was reached | observed (`RUN1/attempt1/panthor-probe.txt`, `RUN1/probe-extra/destroy-status_timeout-hold.txt`); the reading of the words is read from source (`probe`) |
| No timeout in the kernel log for the FAILs | `RUN1/dmesg-panthor-session.txt` has 3 `job timeout` lines from `drm-harness` and `RUN1/dmesg-panthor.txt` 1 more. There are 6 `RUN1` runs with `timeout-hold`, 2 of them FAILs, so 4 timeouts are expected; the count matches. No fault or reset line | observed (`RUN1/dmesg-panthor-session.txt`, `RUN1/dmesg-panthor.txt`); the matching of lines to runs is inferred from the counts |
| The CPU's read of the value lags the GPU | `gpu-release` prints the value read right after its fence signalled. Its point is `read_value() + 1` taken after the `hold` check's cleanup release had set 1, so 2 is expected. `RUN1/panthor-probe.txt` and `RUN2/panthor-probe.txt` print `value=2`, but `RUN1/attempt1` and `RUN1/attempt2` print `value=1`. So in 2 of 4 runs the CPU read a value lower than the one the GPU had just acted on, either when the point was computed or after the signal | observed (the four files); the "expected 2" is read from source (`probe`:363-389, :431, :500-540); the reading is inferred |
| A CPU write that the GPU does not see | `cpu-release` with `signalled=no within_ms=2000 value=3`, then a GPU release ended the wait 2.1 ms later (`RUN1/attempt2/panthor-probe.txt`, `RUN2/panthor-probe.txt`) | observed |

## 3. What the FAIL rules out

The FAIL is "pending at submit, then signalled with status 1 after 0.1 ms". Each cause the item
asked about is checked against that.

| Candidate | What it would produce | Verdict | Tag |
|---|---|---|---|
| The probe's bound is too short | `timeout_hold` waits `TIMEOUT_WAIT` = `PANTHOR_JOB_TIMEOUT_MS + 3000` = 8000 ms (`probe`:75-78; `tools/drm-harness/src/fence_source.rs`:272). A short bound gives `not_ended_within_ms=8000 status=pending` (`probe`:705-713), not status 1 at 0.1 ms. The largest PASS hold (5128.948 ms, `RUN1/attempt2/panthor-probe.txt`) is 2871 ms under the bound | ruled out | read from source; observed |
| The timeout is counted from job start, not from submit | Each queue's `drm_gpu_scheduler` has `.timeout = msecs_to_jiffies(JOB_TIMEOUT_MS)` (`PT`panthor_sched.c:91, `group_create_queue` :3396). It is armed in `drm_sched_job_begin()` when the job is popped to run (`drivers/gpu/drm/scheduler/sched_main.c`:501-508). It is suspended while a queue that is not blocked waits for a CSG slot (`queue_run_job` :3259-3269), and the earlier page's section 6 covers the restarts. Every one of these moves the `-ETIMEDOUT` later than 5000 ms after submit, which fits the 5053 to 5129 ms PASS holds. None can end a job early with status 1, because the timeout path always sets `group->timedout` (`queue_timedout_job` :3307-3340) and so `-ETIMEDOUT` (`group_term_post_processing` :2097-2102) | ruled out as the cause of the FAIL | read from source; that the PASS holds fit is inferred |
| The previous group's teardown still holds a CSG slot or the scheduler | `GROUP_DESTROY` of a resident group queues a tick; a group off a slot gets its `term` work at once (`panthor_group_destroy` :3662-3700). A new group that waits for a free slot is not run. Its timer is suspended meanwhile (:3259-3269), so this delays the new job: the hold gets longer or stays pending. It cannot end it early. The new group took its first job and signalled it before `timeout-hold` began (`recreate=ok new_job=signalled` in all four `destroy-status` lines), so it already had a slot | ruled out as the cause of an early end | read from source; observed (`RUN1/*`, `RUN2/panthor-probe.txt`); the slot conclusion is inferred |
| The old group's error leaks onto the new group | `group_term_post_processing()` writes only the dying group's own `syncobjs` (:2113-2118) and gives its fences an error (:2108-2110). The new group's `syncobjs` is a new kernel BO, zeroed at creation (`panthor_group_create` :3600-3618). An error would show as a negative status, and the FAIL lines show `status=1` and `group_state=0x0` | ruled out | read from source; observed |
| The new group's state is bad | `group_state=0x0` (no `TIMEDOUT`, no `FATAL_FAULT`) in both FAIL lines | ruled out | observed |

So which kernel path gives status 1? A job's `done_fence` is signalled without error in one place,
`group_sync_upd_work()`, when the group's kernel syncobj for that queue has
`seqno >= done_fence->seqno` (`PT`panthor_sched.c:2974-3014, compare at :2995). The seqno is
assigned when the job is run (`queue_run_job` :3227-3231). It is written by the GPU's own
`SYNC_ADD64` that the kernel puts after the `CALL` of the user stream in every job (`prepare_job_instrs`
:3102-3155; the add at :3150-3152). The only other writer is `group_term_post_processing()`, and it
also sets an error. So in both FAILs the GPU ran the wait job's user stream to its end and did not
block in `SYNC_WAIT64`. (Read from source for the kernel path; inferred for what the GPU did.)

## 4. Why the GPU did not block: candidates, most likely first

### H1 (most likely): the probe chose a point the GPU had already reached, because the CPU read a stale value

| Step | Detail | Tag |
|---|---|---|
| The probe takes the point from a CPU read | `run_check` and `after_destroy` both use `point = dev.read_value() + 1` (`probe`:431, :648). `read_value` is a volatile read of the buffer through the CPU mapping (`dev`:1369-1371) | read from source |
| The GPU caches that buffer, the CPU does not | The sync word and the streams share one BO. Its `VM_BIND` op has only `VM_BIND_OP_TYPE_MAP` (`dev`:1136), with no `DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED`. So `flags_to_prot()` adds `IOMMU_CACHE` (`PT`panthor_mmu.c:1008-1016), and `mair_to_memattr()` turns that into write-back memory with Mali-internal shareability when the device is not coherent (:2008-2045). The CPU mapping is write-combined when the device is not coherent (`PT`panthor_gem.c:239, `ptdev->coherent` from the DMA attribute in `panthor_gpu_coherency_init`, panthor_device.c:26-28) | read from source |
| The RK3588 GPU is not coherent | The `gpu` node of `rk3588-base.dtsi` (compatible `rockchip,rk3588-mali`) has no `dma-coherent`. No node in that file has it | read from source (upstream device tree); the board's patched tree is not read, inferred to match |
| When the kernel flushes the GPU caches | Each job starts with `FLUSH_CACHE2.clean_inv_all`, and `WAIT(0)` waits for it before the `CALL` (`prepare_job_instrs` :3106-3110, :3127-3130). The probe passes `latest_flush: 0` (`dev`:1263), which the uapi documents as "If you want the cache flush to happen unconditionally, pass a zero here" (`include/uapi/drm/panthor_drm.h`:857-867). Nothing cleans the caches after the user stream: after the `CALL` come only the kernel's own `SYNC_ADD64` to its syncobjs BO, which is mapped `MAP_UNCACHED` (`panthor_group_create` :3600-3607), and `ERROR_BARRIER` | read from source |
| So a release write can stay in the GPU L2 | A release job's `SYNC_SET64` (`dev`:1351-1358, the stream in `cs::release_stream`) writes the sync word through the GPU's cache. Other GPU jobs see the new value at once. The CPU sees it only after the line is cleaned to memory: by a later job's start-of-job flush, an eviction or a power-down. Whether `SyncScope::System` makes the store write through is up to the hardware and firmware, and there is no source for that here | kernel part read from source; the hardware part inferred |
| How that gives the FAIL | In `after_destroy` the new wait job waits for point P and the release job R1 sets P. The fence signals, so the GPU saw P. `finish()` then queues a second release R2 of the same P on queue 1 and returns without waiting for it (`probe`:367-389, release at :369-373). `timeout_hold` reads the value at once. If neither R2's start-of-job flush nor anything else has cleaned R1's line yet, the CPU reads P-1. The new point is then P, the job waits for "value > P-1", the GPU sees P in L2, passes at once, runs the kernel's `SYNC_ADD64`, and the fence signals with status 1 about 0.1 ms later. If R2's flush ran first, the read gives P, the point is P+1, the job blocks, and the check PASSes with `-ETIMEDOUT`. That race explains the 2 FAILs in 5 | inferred |
| Why only after destroy-status | What matters is whether the last write to the sync word came from the GPU, not the group teardown. Before `timeout-hold`: alone, the value is 0 and was never written by the GPU. After `cpu-release`, the last write was the CPU's own (`value=1`), and the cleanup release writes the same value, so a lagging read cannot be lower. After `destroy-status`, the last writes are the GPU releases R1 and R2 of `after_destroy`. In the full runs `destroy-status` is always right before `timeout-hold` (`probe`:37-62). So "after destroy-status" is likely a stand-in for "after a GPU-only release" | inferred from `probe` and the logs in section 2 |
| Evidence that fits | The `gpu-release` lines with `value=1` (section 2) show the CPU reading less than the GPU had acted on, in 2 of 4 runs. The `cpu-release` runs that did not signal (section 2) show the opposite direction: a CPU write to memory not seen by a GPU wait that reads through L2 until a GPU release's start-of-job flush invalidates it. Both directions follow from a cached GPU mapping on a non-coherent device. The teardown page's reading, that the kernel has no hook for a CPU write (its section 5), still holds; this adds a cache reason on top of it | observed (the log lines); the explanation is inferred |

### H2 (possible, less likely): the GPU ran a stale copy of the wait stream

| Point | Detail | Tag |
|---|---|---|
| Mechanism | `wait_job` writes the stream into a new 64-byte slot through the write-combined CPU mapping, then issues `fence(SeqCst)` (`write_slot`, `dev`:1228-1237). If the GPU fetched the slot before those stores reached memory, it would read zeros (`NOP`), return from the `CALL` at once and signal with status 1, the same symptom | read from source for the code; the effect is inferred |
| What argues against it | The kernel flushes and invalidates L2 and the load/store caches before the `CALL` and waits for the flush (`prepare_job_instrs` :3106-3130). `queue_run_job` issues `wmb()` before it moves the ring's `INSERT` and rings the doorbell (:3249-3255, :3283). H2 needs a CPU write-buffer delay across the ioctl, or a command-stream instruction prefetch that the flush does not cover. Neither is in the kernel source. H2 also does not explain why the FAIL follows the check order | inferred |

### H3 (unlikely): the old group's command stream wrote into the new group's memory

| Point | Detail | Tag |
|---|---|---|
| Mechanism | If the old group's kernel BOs were freed and their kernel VAs given to the new group's `syncobjs`, a late `SYNC_ADD64` from the old group's stream would raise the new queue's seqno by one | inferred |
| What argues against it | A group is released only after it has left its CSG slot (`group_release` warns on `csg_id >= 0`, :944-956), and its BOs are freed in `group_release_work` after that (:923-942). A resident group leaves the slot through the firmware `TERMINATE` handshake in the tick (teardown page, section 2). After that no stream of the old group runs. In the two FAIL runs the destroyed group had a single job, which never ran past its wait | read from source; the conclusion is inferred |

## 5. What the probe could change (proposals for a later item, none made here)

| Change | Effect | Recommendation | Tag |
|---|---|---|---|
| Take the point from the probe's own record, not from `read_value()`. Keep the highest value the probe released (CPU or GPU) and use that + 1, as `PanthorSource` already does with its `value` field (`tools/drm-harness/src/fence_source.rs`:636-674) | Removes H1 whatever the caches do. Print `read_value()` beside it as a diagnostic | **first choice** | inferred |
| Map the sync word uncached on the GPU: `DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED` for the page, or a separate uncached page for the sync word only, as the kernel does for its own syncobjs (`PT`panthor_sched.c:3600-3607) | The CPU read and the CPU-write release would see the same bytes as the GPU wait, which may also settle the `cpu-release` variance. It changes `composition_fd::panthor` and needs a board check | second, its own item | read from source for the flag; the effect inferred |
| Wait for the previous release before taking the next point: give the cleanup release in `finish()` a syncobj and wait for its fence | R2's start-of-job flush cleans R1's line, so the read would give P. This works only because both releases write the same value; it is a side effect, not a guarantee | not recommended alone | inferred |
| A longer bound | The FAIL ends at 0.1 ms; `TIMEOUT_WAIT` (8000 ms) is already 2871 ms above the longest hold | **no change needed** | observed; read from source |
| A fresh fd (a new `Producer`) for `timeout-hold` | A new VM and BO start at value 0, never written by the GPU, so H1 cannot happen. It would also rule out H3. But it hides the destroy-then-recreate path that F3a uses, so use it only to tell the hypotheses apart | diagnostic only | inferred |
| More words in the `timeout-hold` line: the point, the value read before the submit, the value after the signal, `read_status()`, and on a FAIL the value read again after one more GPU release job (its start-of-job flush cleans L2) | H1 predicts a FAIL with point = value-after-flush; H2 predicts point = value-after-flush + 1. One board session then settles it | with the first change | inferred |

## 6. Effect on the fence source and the scenarios

| Point | Detail | Tag |
|---|---|---|
| `--fence-source panthor` does not read the value back | `PanthorSource` keeps the wait value it last set (`value`, `tools/drm-harness/src/fence_source.rs`:636-638). `create` takes points from the caller and refuses one that is not above the newest pending or released value (:678-693). `release_to` raises the value only upward (:666-674). `fail()` cancels, reads the fence status and recreates without touching the value (:737-772). H1 cannot pick a point that is already reached on this path | read from source |
| What may still differ | A stale CPU view would touch the scenarios only if the device's CPU-write release were used. `PanthorDevice::release` allows either GPU or CPU (:592-594). With a cached GPU mapping a CPU write may not reach a blocked GPU wait until the next job's flush (section 4, H1, evidence row) | inferred |
| Status of the dated pages | The finding stays open on the dated board pages, unchanged; this page is the source reading only. Nothing here was checked on a board | not measured |

## 7. Not read, not claimed

- Armbian's kernel patches and the board's device tree, in particular whether that tree marks the
  GPU `dma-coherent`.
- Mali CSF firmware and GPU cache behaviour: whether a `SYNC_SET64` with system scope writes through
  to memory, whether the command-stream front end prefetches past a stream's end and keeps it across
  jobs, and whether `FLUSH_CACHE2` covers that prefetch.
- Mesa's handling of CPU-read sync objects on non-coherent Mali; not compared.
- No board session, no timing and no new log for this page.
