# v3d job fence as a producer fence source for drm-harness: design, re-read at the Raspberry Pi board kernels

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #469, item `v3d-design`, 2026-12-19. This page designs
`drm-harness --fence-source v3d`, the Raspberry Pi counterpart of the panthor
source ([`panthor-producer-nanopc-t6-2026-12-15.md`](panthor-producer-nanopc-t6-2026-12-15.md) §5,
`tools/drm-harness/src/fence_source.rs` `PanthorSource`). It starts from
[`v3d-source.md`](v3d-source.md), which was read at mainline `v6.6`, and from the v3d
section of [`fence-source-rpi-2026-12-14.md`](fence-source-rpi-2026-12-14.md). It
re-reads the driver at the vendor-tree commits that match the kernels the two
boards run.

This page comes from reading source on the host only. No board was touched,
nothing was run, and no code was written for this item. Every claim carries
one of four tags: **read from source (&lt;tree&gt; &lt;ref&gt;)**, **observed
(&lt;date&gt;, &lt;page&gt;)** for a fact a dated board page in this repository
records, **inferred**, or **not read**. All of it is portability evidence and
claims nothing for M1, M2 or M3. Every timing below is either a constant read
from source or a target chosen by this design. None was taken on a board.

**Short result.**

- **Mechanism (both boards): (a), a CPU-released hold.** The hold sits in the
  *render* control list (RCL) of a `SUBMIT_CL` job. That job's scheduler
  finished fence is the `out_sync` fence. The hold is a straight chain of
  `Branch to Sub-list` calls into one NOP block. The first packet of that
  block is a `Branch` whose 32-bit address word the CPU rewrites:
  - to release, the CPU points the word at the rest of the RCL (a no-op render
    that ends with `End of rendering`);
  - for F3a, the CPU points the word at the `Branch` itself. The CLE then
    spins in place, the v3d hang check sees no progress and resets the GPU,
    and the fence ends with `-ECANCELED`.
- **Why the hang check allows a long hold.** It only reads the control-list
  current and return addresses every 500 ms (read from source). The chain
  never loops, so every sample differs from the one before and the job is
  never reset while it holds.
- **Run-out bound.** The chain has a finite length. A hold that is never
  released therefore ends by itself, with a plain signal, after a run-out
  target of 12000 ms. This is option (b) built in as a dead-man bound, so a
  crashed harness cannot block the GPU for longer.
- **Hold limit:** 10000 ms (`V3D_HOLD_LIMIT_MS`). This limit is set by this
  design, not by the kernel.
- **Scenarios.** With this source, F1, F2, F3a, F4, `implicit-hold` and
  `implicit-override` can run on both boards. Whether they PASS depends on
  the display side (vc4), and is not decided here.
- **Per board.** The Pi 4 (V3D 4.2) and the Pi 5 (V3D 7.1) use the same
  mechanism. The only differences are the configuration packets of the
  binning and rendering lists.
- **What has to be checked on the board first.** The CPU write must become
  visible to the CLE, and a hold in the RCL must not upset the render CLE.
  `drm-harness v3d-probe` checks both (§8) before any scenario run is
  trusted.

## 1. Board kernels and the source read

### 1.1 What the boards run

| Board | Kernel string | Where recorded | Tag |
|---|---|---|---|
| Raspberry Pi 5 (BCM2712) | `6.18.50+rpt-rpi-2712` | [`in-fence-rpi5-2026-12-14.md`](in-fence-rpi5-2026-12-14.md) "Build and board" and `in-fence-rpi5-2026-12-14/source-facts.txt` line 3; also `release-producer-rpi5-2026-12-13/environment.txt` line 1 | observed (2026-12-14, 2026-12-13, those pages) |
| Raspberry Pi 4 (BCM2711) | `6.12.62+rpt-rpi-v8` | [`in-fence-rpi4-2026-12-14.md`](in-fence-rpi4-2026-12-14.md) line 40; `release-producer-pending-rpi4-2026-12-13/environment.txt` line 1; `release-producer-rpi4-2026-12-12/environment.txt` line 1 | observed (2026-12-14, 2026-12-13, 2026-12-12, those pages) |
| Both | `card0` is `v3d`, the display card is `vc4`; v3d is already present, so nothing has to be loaded | [`fence-source-rpi-2026-12-14.md`](fence-source-rpi-2026-12-14.md) "Board facts"; `in-fence-rpi5-2026-12-14.md` "Build and board" | observed (2026-12-12, 2026-12-14, those pages) |

[`kernel-versions.md`](kernel-versions.md) also lists `6.12.47+rpt-rpi-v8` and
`6.18.50+rpt-rpi-2712` for the 2026-11-27 property probes. The 6.12.47 string
belongs to the reTerminal ([`vgem-board-survey-2026-12-14.md`](vgem-board-survey-2026-12-14.md)), not to the Pi 4.
Observed (2026-11-27 and 2026-12-14, those pages).

### 1.2 Tree and commits read

**Tree.** `https://github.com/raspberrypi/linux`, fetched 2026-12-19. The
branches `rpi-6.12.y` and `rpi-6.18.y` were fetched with
`git fetch --filter=blob:none --shallow-since=...` into `$TMPDIR`, and files
were read with `git show <commit>:<path>`. No clone was kept.

**How a commit was picked for each kernel.** The vendor tree merges upstream
stable into the `rpi-*` branch. The "Linux 6.x.y" stable commits are
therefore ancestors on that branch:

- **6.12.62:** stable commit `53d3c6ddbb`; the next stable, 6.12.63, is
  `567bd8cbc2`.
- **6.18.50:** stable commit `7cfc41f8e`; the next stable, 6.18.51, is
  `f6388029e`.

For each kernel, the window is every first-parent commit of the `rpi-*`
branch that contains that stable release and not the next one. The last
commit of the window is the pin. The pinned commit's `Makefile` reads
`SUBLEVEL = 62` or `SUBLEVEL = 50`. This was read from source.

**Same code across the window.** `git diff --stat <first> <last>` over
`drivers/gpu/drm/v3d`, `include/uapi/drm/v3d_drm.h`,
`drivers/gpu/drm/scheduler`, `drivers/gpu/drm/drm_syncobj.c` and
`drivers/dma-buf` is empty in both windows. So whichever commit of the window
the board was built from, these files are the ones read here (read from
source). The exact build commit of the Pi OS package is not recorded on any
page. That it falls inside the window is inferred from the version string.
Debian packaging patches on top of the tree were not read.

| Short name | Board | Window first..last (pin = last) | Tag |
|---|---|---|---|
| `R612` | Pi 4, 6.12.62 | `f8e11438119e` (merge of stable 6.12.62, 2025-12-16) .. **`a1073743767f`** (2025-12-16) | read from source (rpi-6.12.y) |
| `R618` | Pi 5, 6.18.50 | `a7baf4500f23` (merge of stable 6.18.50, 2026-09-08) .. **`0c0042cbe171`** (2026-09-11) | read from source (rpi-6.18.y) |

**Files read at both pins.** All under `drivers/gpu/drm/v3d/` unless a path is
given:

- `v3d_submit.c`, `v3d_sched.c`, `v3d_irq.c`, `v3d_fence.c`, `v3d_drv.c`,
  `v3d_drv.h`, `v3d_gem.c`, `v3d_bo.c`, `v3d_regs.h`;
- `include/uapi/drm/v3d_drm.h`;
- under `drivers/gpu/drm/scheduler/`: `sched_main.c`, `sched_entity.c`;
- `drivers/gpu/drm/drm_syncobj.c`;
- `drivers/gpu/drm/drm_ioctl.c` (at `R618` only).

Below, `V` stands for `drivers/gpu/drm/v3d/`, `S` for
`drivers/gpu/drm/scheduler/` and `U` for `include/uapi/drm/`. Line numbers
are given as `R612:line / R618:line`.

**Userspace references read for the control-list (CL) encoding.** These are
read from source:

- **Mesa** tag `mesa-26.3.2`, commit `959338a325b2`, sparse fetch on
  2026-12-19 (the same tag as the panthor page):
  - `src/broadcom/cle/v3d_packet.xml`. Packets that carry `min_ver`/`max_ver`
    differ between V3D 4.2 and 7.1; the others are shared.
  - `src/broadcom/vulkan/v3dvx_meta_common.c`, `emit_rcl_prologue` (lines
    45-186), which emits the 4.2 and 7.1 RCL prologues side by side.
- **IGT** `igt-gpu-tools`, commit `195e35b731b0` (2026-12-16),
  `lib/igt_v3d.c` `igt_v3d_noop_job` (lines 230-359): a hand-built no-op
  `SUBMIT_CL` job that uses V3D 4.2 packets only
  (`lib/v3d/v3d_packet.h` line 4: "Packets, enums and structures for
  V3D 4.2").

### 1.3 What changed since the v6.6 reading

These points come from comparing the two pins with [`v3d-source.md`](v3d-source.md):

- **The submit path moved to `V`v3d_submit.c.** The semantics are those of
  v6.6. In-syncs are added with `drm_sched_job_add_syncobj_dependency(...,
  0)`, and `-ENOENT` is ignored (`R612:249-260 / R618:209-220`). `out_sync`
  gets `drm_syncobj_replace_fence(sync_out, done_fence)`
  (`R612:313 / R618:279`). `done_fence` is `&job->base.s_fence->finished`
  (`R612:280 / R618:246`). Read from source.
- **A CPU queue exists on both pins** (`V3D_CPU`, `DRM_IOCTL_V3D_SUBMIT_CPU`,
  `U`v3d_drm.h `R612:577 / R618:579`). Its jobs (indirect CSD, timestamp and
  performance queries) run synchronously and return no hardware fence ("Synchronous
  operation, so no fence to wait on", `V`v3d_sched.c `R618:701`). So a CPU
  job cannot hold. Read from source.
- **Hang check.** It is the same as at v6.6 on both pins. The only
  difference is that `R618` returns `DRM_GPU_SCHED_STAT_NO_HANG` where
  `R612` re-adds the job by hand and returns `NOMINAL`. The effect is the
  same: the job stays and the 500 ms timer is re-armed. Details in §2.3.
  Read from source.
- **Reset counters.** `R618` adds `DRM_V3D_PARAM_GLOBAL_RESET_COUNTER` and
  `DRM_V3D_PARAM_CONTEXT_RESET_COUNTER` (`U`v3d_drm.h `R618:297-298`,
  `V`v3d_drv.c `R618:124-131`). `R612` has neither. This is the only uAPI
  difference between the two pins (`diff` of the headers). Read from source.

## 2. Kernel facts the design rests on

### 2.1 Device, node, access

| Question | Answer | Where | Tag |
|---|---|---|---|
| Render node, syncobj | Driver features are `DRIVER_GEM \| DRIVER_RENDER \| DRIVER_SYNCOBJ`. There is no `DRIVER_SYNCOBJ_TIMELINE`, so plain syncobjs only | `V`v3d_drv.c `R612:247-249 / R618:275-277` | read from source (R612, R618) |
| Ioctls on the render node | `SUBMIT_CL`, `SUBMIT_TFU`, `SUBMIT_CSD` and `SUBMIT_CPU` are `DRM_RENDER_ALLOW \| DRM_AUTH`; the others are `DRM_RENDER_ALLOW`. `DRM_AUTH` is not checked for a render client (`drm_ioctl_permit`: `(flags & DRM_AUTH) && !drm_is_render_client(...)`) | `V`v3d_drv.c `R612:230-243 / R618:258-271`; `drivers/gpu/drm/drm_ioctl.c` `R618:599` | read from source (R612, R618; drm_ioctl.c at R618 only) |
| Which V3D | `brcm,2711-v3d` is `V3D_GEN_42`; `brcm,2712-v3d` is `V3D_GEN_71`. At probe the kernel computes `ver = TVER * 10 + REV` from `V3D_HUB_IDENT1` (bits 3:0 and 7:4) and WARNs if it differs from the compatible's value | `V`v3d_drv.c `R612:275-276, 379 / R618:302-303, 419`; `V`v3d_regs.h `R618:46-49` | read from source (R612, R618) |
| Telling the generation from userspace | `DRM_V3D_PARAM_V3D_HUB_IDENT1` (param 1) returns that register. `value` must be 0 on input, or the call fails with `-EINVAL` | `V`v3d_drv.c `R612:77 / R618:80`, reg map `R618:58-66` | read from source (R612, R618) |
| CSD present | `v3d_has_csd()` is `ver >= 41`, so it is true on both boards | `V`v3d_drv.h `R612:220` | read from source (R612) |
| BO mapping | v3d BOs are shmem with `map_wc = true` | `V`v3d_bo.c `R612:94 / R618:93` | read from source (R612, R618) |
| CPU mapping is write-combined | The shmem helper maps a `map_wc` BO write-combined | `drm_gem_shmem_helper.c` | not read; inferred |

### 2.2 The job and its fence

| Question | Answer | Where | Tag |
|---|---|---|---|
| Which jobs a `SUBMIT_CL` makes | Always a render job. A bin job only if `bcl_start != bcl_end`. A cache-clean job only with `DRM_V3D_SUBMIT_CL_FLUSH_CACHE` | `V`v3d_submit.c `R612:1001 / R618:974`, `R618:994-1008` | read from source |
| Which fence `out_sync` gets | That of `last_job`: the render job when the flush flag is clear | `R612:1035 / R618:1008`; `R618:1062-1068` | read from source |
| Bin and render order | The render job depends on the bin job's finished fence (`drm_sched_job_add_dependency`) | `R618:1036-1044` | read from source |
| Does a bin error reach the render fence? | No. The scheduler marks a job's finished fence with an error only for a guilty entity (`S`sched_entity.c `R618:478-480`), on SIGKILL teardown (`-ESRCH`, `R618:213`) or from `run_job`. An errored dependency only stops the same-scheduler shortcut (`R618:417`). v3d entities are made with `guilty = NULL` (`V`v3d_drv.c `R618:156-158`) | as cited | read from source (R618); the same at R612 inferred from the matching lines `R612:226, 490` |
| How the job starts and ends | `run_job` invalidates caches, makes the hardware fence and writes the list's start and end registers (`V3D_CLE_CT1QBA/CT1QEA` for render). Writing the end register starts the list. `V3D_INT_FRDONE` signals the render fence, `V3D_INT_FLDONE` the bin fence | `V`v3d_sched.c `R612:286-328 / R618:272-314`; `V`v3d_irq.c `R612:122-131 / R618:122-131` | read from source |
| One job per queue at a time | `credit_limit = 1` (`R618`), `hw_jobs_limit = 1` (`R612`). Render jobs of all clients take turns on the one render CLE | `V`v3d_sched.c `R618:869`, `R612:872` | read from source |
| Implicit fences | Every BO in `bo_handles` gets the job's finished fence as a WRITE fence. The job also waits on the BOs' existing fences (`drm_sched_job_add_implicit_dependencies(..., true)`) | `V`v3d_submit.c `R612:77, 303 / R618:36, 269` | read from source |
| Closing the DRM fd | `v3d_postclose` destroys each entity. Queued jobs are flushed, or killed with `-ESRCH` only when the process dies by SIGKILL. A job already on the hardware keeps running; only its `file_priv` is cleared | `V`v3d_drv.c `R618:180-198`; `S`sched_entity.c `R618:283-316` | read from source (R618) |

### 2.3 Timeout, hang check, reset (the hold limit)

| Question | Answer | Where | Tag |
|---|---|---|---|
| Job timeout | 500 ms for every queue | `V`v3d_sched.c `R612:874` (`hang_limit_ms = 500`) / `R618:870` (`.timeout = msecs_to_jiffies(500)`) | read from source |
| Hang check for bin and render | On each timeout `v3d_cl_job_timedout` reads `V3D_CLE_CTNCA(q)` and `V3D_CLE_CTNRA(q)`, the current and return address of that queue's CLE. If either differs from the values saved at the previous timeout, it saves them and does not reset, and the timer is re-armed. Only a job whose two addresses are unchanged over one full period is reset | `R612:763-788 / R618:761-782` (compare at `R612:776 / R618:774`); `S`sched_main.c `R618:571-578` | read from source |
| First sample | The saved values start at 0, because the job is zero-allocated (`v3d_job_allocate` uses `kcalloc`). The first timeout therefore always counts as progress | `V`v3d_submit.c `R618:160-169` | read from source (R618) |
| Kernel cap on a progressing CL job | None. No other watchdog exists in the files read | as above | read from source; "no other watchdog" holds within the files read |
| CSD, TFU, CPU | CSD compares the remaining-batch counter. A single-batch shader that spins makes no batch progress and is reset (`R618:811-827`). TFU resets without a progress check (`R618:803-808`). CPU and cache-clean jobs have no timeout handler at `R618` | as cited | read from source |
| What a reset does | It takes `reset_lock`, stops every queue's scheduler, raises the bad job's karma, calls `v3d_reset` (logs `Resetting GPU for hang.`), and calls `drm_sched_resubmit_jobs` and `drm_sched_start` on every queue | `V`v3d_sched.c `R612:723-749 / R618:722-758`; `V`v3d_gem.c `R612:129 / R618:134` | read from source |
| The bad job's fence | `hang_limit` is 0 (`job_hang_limit = 0` at `R612`; not set in `drm_sched_init_args` at `R618`, so 0). Karma 1 is therefore greater than 0: resubmit sets `-ECANCELED` on the bad job's finished fence. v3d's `run_job` then returns NULL for an errored job. `drm_sched_start` ends a job that has no hardware fence with `-ECANCELED` | `S`sched_main.c `R612:741-747, 700 / R618:745-751, 704`; `V`v3d_sched.c `R612:293-295 / R618:279-281`; `S`sched_main.c `R618:1318` | read from source |
| Other clients | Jobs of other clients on the hardware at reset time are resubmitted (run again), not failed | as above | read from source |
| Reset visible from userspace | `R618`: `DRM_V3D_PARAM_GLOBAL_RESET_COUNTER` (15) and `..._CONTEXT_RESET_COUNTER` (16). `R612`: only the kernel log line | `V`v3d_drv.c `R618:124-131`, `V`v3d_sched.c `R618:742-746` | read from source |

Consequences (inferred from the rows above):

- **A CL job is never cut short while its addresses move.** A render list
  that keeps advancing through *distinct* addresses is never reset, however
  long it runs.
- **A spinning or stalled CL job is reset.** Its fence ends with
  `-ECANCELED` between 500 and 1000 ms after it stops moving, plus the reset
  itself.
- **A loop is unsafe.** If the two samples of a looping list happen to fall
  on the same position, the job is reset.

### 2.4 Cache and fetch path of the CLE

| Question | Answer | Where | Tag |
|---|---|---|---|
| Caches flushed before each job | `v3d_invalidate_caches`: L3 flush, L2C invalidate (V3D 3.2 only), L2T flush, slice-cache invalidate. It runs at the start of bin, render and CSD `run_job`, and not during a job | `V`v3d_gem.c `R618:262-273`; `V`v3d_sched.c `R618:238, 292, 392` | read from source |
| Does the CLE read through L2T? | The MMU-violation decoder lists the CLE as its own AXI client, separate from L2T: ids `0x80-0x88` on 4.1/4.2 and `0x30-0x38` on 7.1. The CLE therefore fetches from memory over its own bus port | `V`v3d_irq.c `R618:179-197` | read from source (the table); "not through L2T" inferred |
| CLE prefetch depth | Not in the kernel source | — | not read. A board question (§8 `cpu-release`) |

### 2.5 CL packets used (encoding)

| Packet | Code, length | Versions | Where | Tag |
|---|---|---|---|---|
| NOP | 1, 1 byte | shared | `v3d_packet.xml:428` | read from source (Mesa 26.3.2) |
| Flush | 4, 1 | shared | `:429` | read from source (Mesa 26.3.2) |
| Start Tile Binning | 6, 1 | shared | `:431` | read from source (Mesa 26.3.2) |
| End of rendering | 13, 1 | shared | `:438` | read from source (Mesa 26.3.2) |
| Branch | 16, 5 (32-bit address, bits 0-31 of the payload) | shared | `:448-450` | read from source (Mesa 26.3.2) |
| Branch to Sub-list | 17, 5 (32-bit address) | shared | `:452-454` | read from source (Mesa 26.3.2) |
| Return from sub-list | 18, 1 | shared | `:456` | read from source (Mesa 26.3.2) |
| Flush VCD cache | 19, 1 | shared | `:457` | read from source (Mesa 26.3.2) |
| Number of Layers | 119, 2 | shared | `:939-941` | read from source (Mesa 26.3.2) |
| Tile Binning Mode Cfg | 120, 9 | **differs**: `max_ver="42"` (`:943-965`) vs `min_ver="71"` (`:967-994`, log2 tile size instead of BPP and RT count) | as cited | read from source (Mesa 26.3.2) |
| Tile Rendering Mode Cfg (Common / Color / ZS clear / RT parts) | 121, sub-typed | **differs** (`:996-1162`). 4.2 uses `Color` and `Clear Colors Part1-3`; 7.1 uses `Render Target Part1-3`. Clearing is `Clear Tile Buffers` (4.2) versus `Clear Render Targets` (code 25, 7.1 only, `:485`) | `v3dvx_meta_common.c:45-186, 233-241` | read from source (Mesa 26.3.2) |
| Tile list, supertile and store packets of the no-op render | 20, 21, 23, 26, 27, 29, 122, 123, 125, 126 | layouts per `v3d_packet.xml`; a no-op 4.2 sequence is in IGT `igt_v3d_noop_job` | `igt_v3d.c:269-334` | read from source (Mesa 26.3.2, IGT 195e35b731b0) |

Packets with no `cl="R"` attribute (`NOP`, `Branch`, `Branch to Sub-list`,
`Return`) appear in both bin and render lists in Mesa's own use. That they
are valid before the rendering configuration is inferred (§8 checks it).

## 3. Candidates and the choice

| Candidate | What it would be | Verdict | Why (tags) |
|---|---|---|---|
| **(a1) CPU-released hold in the RCL, straight sub-list chain** | §4 | **chosen, both boards** | Holds as long as the chain lasts, because the hang check sees progress (§2.3, read from source). The CPU ends it at a chosen time by one aligned 32-bit store into a WC-mapped BO, which the CLE fetches over its own port (§2.4; visibility inferred, board check §8). The out-fence is the render finished fence (§2.2, read from source). F3a by stall plus reset gives `-ECANCELED` (§2.3, read from source). Self-terminating (inferred) |
| (a2) Looping CL (Branch back to the start) | `[NOP x N][Branch start]`, released by rewriting the Branch | rejected | The positions repeat, so two 500 ms samples can coincide and reset the job: probabilistic (inferred from §2.3). It also never ends if the harness dies (inferred) |
| (a3) Hold in the bin list (BCL) | as (a1), in the bin CLE | rejected | The `out_sync` fence is the render job's. A bin error does not reach it (§2.2, read from source), so F3a would see a plain signal |
| (a4) Compute shader polling a BO (CSD) | QPU loop on a TMU load | rejected | The CSD hang check counts batches. A one-batch spin is reset at 500-1000 ms (§2.3, read from source). It would also need hand-assembled QPU code for two ISAs and TMU/L2T coherence with CPU writes (not read; inferred hard) |
| (b) Fixed-duration job only | job length chosen by chain size, no release | not chosen as the source; **kept as the run-out bound of (a1)** | F1 and F4 would work, but F2's signal time would not be the harness's choice, so F2 would measure the run-out, not a release (inferred) |
| CPU queue / TFU / syncobj tricks | — | no hold | CPU jobs are synchronous with no fence; TFU is reset without a progress check; an empty syncobj cannot be a dependency or be exported ([`fence-source-rpi-2026-12-14.md`](fence-source-rpi-2026-12-14.md); §1.3, §2.3; read from source) |
| (c) none | — | not needed | (a1) exists |
| F3a alternative: helper process killed by SIGKILL | a second DRM fd in a child process queues a job behind a holding job and exports its fence, then the child is SIGKILLed: `drm_sched_entity_kill` ends the queued job with `-ESRCH` without a GPU reset | not chosen; noted | read from source (`S`sched_entity.c `R618:213, 297-316`). It needs a child process, fd passing and SIGKILL semantics, and the error is `ESRCH` (3), not `ECANCELED`. Stall plus reset is simpler (inferred) |

Relation to [`fence-source-rpi-2026-12-14.md`](fence-source-rpi-2026-12-14.md):

- **What still stands.** "Not a userspace-controlled hold" stays true for the
  fence object: no v3d ioctl signals or delays it.
- **What this page adds.** The job behind the fence *can* be made to last
  until the CPU says so, by building the job's own control list that way and
  writing into it. That page left this case open; this page answers it from
  source (inferred, board check §8).
- That page is not edited.

## 4. The hold job (both boards)

All of this is inferred design, built on §2.

### 4.1 Buffers of one point

There is one *program BO* per fence (point). It holds:

```
BCL   (bin):    Number of Layers(1); Tile Binning Mode Cfg(1x1, gen-specific);
                Flush VCD cache; Start Tile Binning; Flush
ICL   (generic tile list, as IGT/Mesa):
                Tile Coordinates Implicit; End of Loads; Branch to Implicit Tile List;
                Store Tile Buffer General(none); [Clear ... gen-specific]; End of Tile Marker;
                Return from sub-list
BLOCK (NOP block, B bytes, 8-byte aligned start):
    +0  NOP, NOP, NOP
    +3  Branch            opcode 16
    +4  u32 GATE          = VA(BLOCK+8)       <- the one word the CPU rewrites
    +8  NOP x (B - 9)
  +B-1  Return from sub-list
RCL   (render, rcl_start):
    CHAIN: Branch to Sub-list(VA BLOCK)  x S      (5 bytes each, no loop)
    EXIT:  the gen-specific no-op render prologue (Tile Rendering Mode Cfg ...,
           Tile List Initial Block Size, Multicore Rendering Tile List Set Base,
           Multicore Rendering Supertile Cfg), Start Address of Generic Tile List
           (ICL), Supertile Coordinates(0,0), End of rendering
    rcl_end = end of EXIT
```

The fence also uses one tile-alloc BO (131 pages, as IGT) and one tile-state
BO (one page). They are per point, because the bin job of point *p+1* runs
while the render job of point *p* holds (§2.2: separate queues).

`SUBMIT_CL` fields:

- list ranges: `bcl_start/end` and `rcl_start/end` as above;
- tile memory: `qma/qms` from the tile-alloc BO, `qts` from the tile-state
  BO;
- `bo_handles`: all three BOs;
- `out_sync`: a new syncobj;
- `flags = 0`, no extensions.

After the ioctl, the syncobj is exported as a `sync_file` and the handle is
destroyed, as in panthor.

### 4.2 Hold, release, stall, run-out

- **Hold.** After the bin job, the render CLE walks CHAIN. Each segment calls
  BLOCK. GATE first branches to BLOCK+8, so the call runs the NOPs and
  returns to the next segment. `CTCA` and `CTRA` (the return address, which
  is unique per segment) differ at every 500 ms sample, so the job is never
  reset (§2.3).
- **Release (`signal_to`).** An aligned 32-bit store of `VA(EXIT)` into GATE,
  then a store barrier: `dsb st` in `composition-fd`, because the mapping is
  write-combined (inferred). The next call of BLOCK branches to EXIT; the
  no-op render runs; `FRDONE` signals the fence with status 1. Latency: at
  most one BLOCK duration, plus the no-op render and the interrupt. The CLE
  leaves BLOCK by a `Branch`, so its return address is left set; EXIT's own
  tile-list call sets it again (inferred, board check §8).
- **Stall (`fail`).** Store `VA(BLOCK+3)` into GATE. The CLE then spins on a
  `Branch` to itself, so `CTCA` and `CTRA` stay constant. Within 500-1000 ms
  the hang check resets the GPU, and the fence ends with `-ECANCELED`
  (§2.3). Other v3d clients' jobs are resubmitted. On `R618` the reset
  counters rise; on `R612` only the kernel log shows it.
- **Run-out (dead-man bound).** If nobody writes GATE, the chain ends after
  S segments and falls through into EXIT. The fence then signals with
  status 1. A crashed harness thus blocks the render queue for at most one
  run-out per pending point (§2.2: the job keeps running after the fd
  closes).
- **Order.** Render jobs of one fd run in submission order (one entity, one
  credit). Points must therefore be created in increasing order, as in
  panthor. `signal_to(p)` stores the EXIT address into the GATE of every
  pending point ≤ p. A queued job whose GATE is already set leaves at its
  first call.

### 4.3 Sizing (calibration at open)

The CLE's NOP rate is unknown (not read). The source therefore times it once
at open:

1. Submit an empty-chain job (S = 0) and a job with S = 1024 and B = 4096.
   Time each from the return of the ioctl to the fence's POLLIN.
2. `t_seg(4096) = (T1 - T0) / 1024`. Assume `t_seg(B)` grows linearly with
   `B` (inferred).
3. Take B as the smallest of {4096, 16384, 65536, 262144} for which
   `S = ceil(1.25 * V3D_RUNOUT_MS / t_seg(B))` gives a program of
   `5*S + B + exit` ≤ `V3D_PROGRAM_CAP` = 8 MiB.
4. If even 262144 does not fit, the source is not opened
   (`v3d-calibration-failed-too-fast`).

Release latency is then about `t_seg(B)`. It is reported, not assumed.

**Self-test at open.** Submit one sized job. Check that its fence is still
pending after 50 ms, release it, and check that it signals with status 1
within `V3D_RELEASE_WAIT` (100 ms). Otherwise the source is not opened
(`v3d-self-test-failed-*`). The FENCE-SOURCE line therefore says `opened`
only on a kernel and GPU where the hold, the CPU release and the status have
just worked (inferred design).

### 4.4 Constants (harness side)

| Constant | Value | Tag |
|---|---|---|
| `V3D_HANG_CHECK_MS` | 500 | read from source (`R612:874 / R618:870`) |
| `V3D_RUNOUT_MS` | 12000 (target; S sized for 1.25x this) | inferred design choice |
| `V3D_HOLD_MARGIN_MS` | 2000 | inferred design choice |
| `V3D_HOLD_LIMIT_MS` | 10000 = run-out less margin | inferred design choice |
| `V3D_FAIL_WAIT` | 2500 ms (two hang-check periods, reset, slack) | inferred from §2.3 |
| `V3D_RELEASE_WAIT` | 100 ms (self-test bound) | inferred design choice |
| `V3D_PROGRAM_CAP` | 8 MiB per point | inferred design choice |

### 4.5 V3D 4.2 (Pi 4) versus 7.1 (Pi 5)

| Item | 4.2 / BCM2711 / `R612` | 7.1 / BCM2712 / `R618` | Tag |
|---|---|---|---|
| Generation from `HUB_IDENT1` | 42 | 71 | read from source (§2.1) |
| Hold mechanism, GATE, chain | same | same | inferred (shared packets, §2.5) |
| `Tile Binning Mode Cfg` | `max_ver=42` layout (BPP, RT count) | `min_ver=71` layout (log2 tile width/height) | read from source (Mesa 26.3.2) |
| RCL prologue | `Common` (4.2), `Color`, `ZS Clear Values`, `Clear Tile Buffers` | `Common` (7.1), `Render Target Part1`, `ZS Clear Values` (7.1), `Clear Render Targets` | read from source (Mesa 26.3.2 `v3dvx_meta_common.c:45-186, 233-241`) |
| A known-good no-op job | IGT `igt_v3d_noop_job` (4.2 packets) | none read; build it from Mesa's 7.1 prologue | read from source (IGT); 7.1 sequence inferred |
| CLE AXI ids | `0x80-0x88` | `0x30-0x38` | read from source (`V`v3d_irq.c `R618:179-197`) |
| Hang check, reset, `-ECANCELED` | same; the job is re-added by hand and the call returns `NOMINAL` | same; `NO_HANG` | read from source |
| Reset visible | kernel log only | reset counters (params 15, 16) and the kernel log | read from source |
| Other differences that do not matter here | TFU registers, CSD `CFG7`, GMP-violation interrupt only below 71, the GFXH-1897 wait in `v3d_clean_caches` only below 71 | | read from source (`V`v3d_sched.c `R618:346-358, 416-417`; `V`v3d_irq.c `R618:140-141`; `V`v3d_gem.c `R618:221-227`) |

## 5. Hold limit

- **The kernel sets none.** For a CL job that keeps moving through distinct
  addresses, it imposes no hold limit (§2.3, read from source).
- **The design's limit is 10000 ms** (`V3D_HOLD_LIMIT_MS`): the 12000 ms
  run-out target less a 2000 ms margin. The margin covers the hold starting
  before frame B is committed, calibration error and queueing behind the bin
  job (inferred).
- **What the default run does.** The default `--hold-ms 5000` runs. A hold
  above 10000 ms is BLOCKED by `hold_over_limit` with the v3d wording (§6),
  never passed.
- **Unlike panthor (5000 ms) and vgem (10 s),** the v3d bound is the source's
  own choice, and the fence ends with a plain signal, not an error, when it
  is reached (inferred).

## 6. Exact output formats

**Fence-source lines** (`source_line`, `choose_v3d`, same style as panthor):

```
FENCE-SOURCE v3d reason=opened
FENCE-SOURCE none reason=v3d-not-tried                 (choose() when --fence-source v3d; like panthor-not-tried)
FENCE-SOURCE none reason=v3d-not-present               (no render node whose driver is v3d)
FENCE-SOURCE none reason=v3d-lookup-failed-<kind>      (sysfs lookup failed; <kind> = io::ErrorKind lowercased)
FENCE-SOURCE none reason=v3d-permission-denied
FENCE-SOURCE none reason=v3d-open-failed-<kind>
FENCE-SOURCE none reason=v3d-no-syncobj                (DRM_CAP_SYNCOBJ is 0)
FENCE-SOURCE none reason=v3d-unknown-gen-<n>           (HUB_IDENT1 gives a generation other than 42 or 71)
FENCE-SOURCE none reason=v3d-setup-failed-<step>       (<step> = get-param, bo-create, bo-offset, mmap, syncobj)
FENCE-SOURCE none reason=v3d-calibration-failed-<what> (<what> = submit, export, timeout, status, too-fast)
FENCE-SOURCE none reason=v3d-self-test-failed-<what>   (<what> = hold, release, status)
```

**Information line.** One line, printed right after `FENCE-SOURCE v3d
reason=opened` and only then:

```
V3D-SOURCE gen=<42|71> block_bytes=<B> segments=<S> segment_us=<x.x> runout_ms=<n> release_ms=<x.xxx>
```

**Hold over the limit** (`hold_end("v3d")`). The margin is
`V3D_HOLD_MARGIN_MS`; the wording is `the hold chain of a v3d job runs out
and the job ends by itself (a signal, not an error) after`. The resulting
verdict reason reads:

```
fence source v3d cannot hold 12000 ms (the hold chain of a v3d job runs out and the job ends by itself (a signal, not an error) after 12000 ms; holds up to 10000 ms)
```

**Probe lines.** `drm-harness v3d-probe [--render-node PATH] [--hold-ms N]
[--checks LIST]` opens only the v3d render node, never a card node or a
display. It prints one line per check, in this order:

```
V3D-PROBE ident PASS gen=<42|71> csd=<0|1> cpu_queue=<0|1> multisync=<0|1> reset_counter=<n|na>
V3D-PROBE calibrate PASS block_bytes=<B> segment_us=<x.x> segments=<S> runout_ms_expected=<n>
V3D-PROBE hold PASS held_ms=<n> status=0
V3D-PROBE cpu-release PASS signal_ms=<x.xxx> status=1
V3D-PROBE progress PASS held_ms=<n> resets=<n|na>
V3D-PROBE runout PASS runout_ms=<n> status=1 resets=<n|na>
V3D-PROBE stall-status PASS error_ms=<n> status=<-125> resets=<n|na>
V3D-PROBE after-stall PASS signal_ms=<x.xxx> status=1
```

What each check does:

- **`ident`**: reads `HUB_IDENT1` and the support params.
- **`hold`**: holds for `--hold-ms`.
- **`progress`**: holds for at least 3000 ms, six hang-check periods, and
  shows that no reset happened.
- **`runout`**: does not release, and times the run-out.
- **`stall-status`**: is the F3a path.
- **`after-stall`**: a new hold and release after the reset.

`resets` is the change in `DRM_V3D_PARAM_GLOBAL_RESET_COUNTER` on `R618`, and
`na` on `R612`, where the parameter does not exist. There the run's
`dmesg-diff.txt` is the evidence.

A check that cannot run prints `V3D-PROBE <check> BLOCKED reason=<a v3d-*
reason above>`. A failed check prints `V3D-PROBE <check> FAIL <key=value
...>`. For example, `cpu-release FAIL signalled=no`: the run-out then ends
the job.

**Page names.**

- `docs/fences/v3d-producer-run-<board>-<YYYY-MM-DD>.md`, where `<board>` is
  `rpi5` or `rpi4`, with raw files in
  `docs/fences/v3d-producer-run-<board>-<YYYY-MM-DD>/`.
- The checker (`check-fence-board-page.sh`) is taught these names by item
  `v3d-board-script`.

## 7. Scenario mapping

Everything in this section is inferred design.

- **"Runnable"** means the source does not BLOCK the scenario.
- **The verdict** then depends on the display driver.
  [`vc4-source.md`](vc4-source.md) §1 read that vc4's commit tail does not
  wait on `IN_FENCE_FD`, and §2 that the `vc5` plane functions have no
  `prepare_fb`. A FAIL on F1, F4 or `implicit-hold` would therefore be a vc4
  result, not a source fault. This is a hypothesis from that page, not a
  result.

| Scenario | Pi 5 (`R618`, V3D 7.1, KVM pictures) | Pi 4 (`R612`, V3D 4.2, no capture) | Source behaviour |
|---|---|---|---|
| F1 `fence-hold` | runnable for `--hold-ms` ≤ 10000; BLOCKED above, with the v3d limit (§6) | same; screen verdicts not observable (no capture) | GATE holds; release at the end of the hold |
| F2 `fence-signal` | runnable; `--repeats` jobs, one at a time | same | signal = GATE store; latency includes ≤ one BLOCK, the no-op render and `FRDONE` |
| F3a `fence-error` | runnable: `fail()` stalls GATE; the fence ends with errno 125 within `V3D_FAIL_WAIT`. Costs one v3d GPU reset; reset counter +1 | same; the reset shows only in the kernel log | if no `-ECANCELED` within 2500 ms: FAIL with the reason, never PASS |
| F3b `fence-badfd` | needs no source; unchanged | same | — |
| F4 `fence-timeout` | runnable for holds ≤ 10000 | same | as F1 |
| `implicit-hold` | runnable: the v3d `sync_file` is imported as a write fence into frame B's dumb-buffer dma-bufs | same | as F1 |
| `implicit-override` | runnable | same | the implicit fence is held; the explicit fence is already signalled |
| any, with `FENCE-SOURCE none reason=v3d-*` | BLOCKED `no fence source` (F3a: same), as today | same | — |

**Pi 4.** This would be the first in-fence the board can hold. It has no
`sw_sync` and no vgem (observed 2026-12-14,
[`fence-source-rpi-2026-12-14.md`](fence-source-rpi-2026-12-14.md)).

## 8. Board checks before a scenario run trusts the source

These belong to the board items `rpi5-v3d-run` and `rpi4-v3d-run`, through
`v3d-probe`. All of them are inferred and need a run. None has been made.

1. **A hold in the RCL runs at all on 4.2 and 7.1.** `NOP` and the sub-list
   calls before the rendering configuration must not fault the render CLE.
   `hold`, then `cpu-release` status 1, show it.
2. **The CPU store reaches the CLE.** CLE prefetch and the write buffer must
   not hide it: `cpu-release`, and `signal_ms` stays at or below about one
   `segment_us`.
3. **The hang check never fires during a hold** (`progress`: `resets=0` on
   the Pi 5; no `Resetting GPU for hang.` in the Pi 4's log).
4. **The run-out ends with status 1,** close to the expected value
   (`runout`).
5. **The stall ends the fence with `-ECANCELED`** within 2500 ms, and a new
   job works afterwards (`stall-status`, `after-stall`).
6. **The 7.1 no-op render prologue** built from Mesa's packets completes
   (every check on the Pi 5).
7. **Nothing else uses v3d during the run.** A desktop compositor would be
   stalled by holds and hit by the F3a reset. The previous Pi runs showed a
   tty console (observed 2026-12-14, `in-fence-rpi5-2026-12-14.md`).

If check 2 fails on a board, the source still self-tests at open and reports
`v3d-self-test-failed-release`. The scenarios are then BLOCKED, and none is
passed on the run-out alone.

## 9. Split: `composition-fd` (raw) and `drm-harness` (safe)

`unsafe` is allowed only in `composition-fd` and `composition-ffi`
(read from source (repo): `CONTRIBUTING.md`, cited by the panthor page §4).
`drm-harness` stays `#![forbid(unsafe_code)]`.

### 9.1 `crates/composition-fd/src/v3d.rs` (new; item `v3d-fd`)

**uAPI.** Request numbers and `#[repr(C)]` structs from `U`v3d_drm.h at
`R612`/`R618`. The numbers are computed with `_IOWR('d', 0x40 + nr, size)`
(inferred arithmetic; the host test pins them):

| Request | nr | Size (bytes) | Number |
|---|---|---|---|
| `SUBMIT_CL` | 0x00 | 72 | `0xC0486440` |
| `WAIT_BO` | 0x01 | 16 | `0xC0106441` |
| `CREATE_BO` | 0x02 | 16 | `0xC0106442` |
| `MMAP_BO` | 0x03 | 16 | `0xC0106443` |
| `GET_PARAM` | 0x04 | 16 | `0xC0106444` |
| `GET_BO_OFFSET` | 0x05 | 8 | `0xC0086445` |

Layouts:

- `drm_v3d_submit_cl`: ten `u32` (`bcl_start` .. `qts`), `bo_handles: u64`
  at 40, `bo_handle_count` 48, `flags` 52, `perfmon_id` 56, `pad` 60,
  `extensions: u64` at 64.
- Param ids: `HUB_IDENT1 = 1`, `SUPPORTS_CSD = 8`,
  `SUPPORTS_MULTISYNC_EXT = 11`, `SUPPORTS_CPU_QUEUE = 12`,
  `GLOBAL_RESET_COUNTER = 15`, `CONTEXT_RESET_COUNTER = 16`.

**Lookup.** `find_render_node` for driver `v3d`, reusing or generalising
panthor's `find_render_node`.

**Generation.** `Gen::{V42, V71}`, from `HUB_IDENT1`
(`TVER * 10 + REV`).

**`cl` submodule.** Pure functions returning `Vec<u8>`/`[u8; N]` for every
packet in §2.5. The shared ones take no `Gen`; the gen-specific ones take
`Gen`, or are split `_v42` / `_v71`.

**`program` submodule.** Pure. `HoldProgram::build(gen, base_va, block_bytes,
segments)` returns:

- the image bytes;
- offsets and VAs: BCL range, RCL range, ICL, BLOCK, GATE word offset (a
  multiple of 4), `exit_va`, `stall_va` (= BLOCK+3).

**`Producer` (unsafe I/O):**

- `open(path) -> Result<Producer, SetupError>`. Steps, each named in the
  error: `open`, `version`, `driver`, `syncobj-cap`, `get-param`, `gen`.
- `hold_job(block_bytes, segments) -> io::Result<(HoldJob, OwnedFd)>`:
  - creates the program, tile-alloc and tile-state BOs;
  - gets their offsets and mmaps the program BO;
  - writes the image, submits `SUBMIT_CL` with a new syncobj as `out_sync`;
  - exports the syncobj as a `sync_file` and destroys the handle.
- `release(&HoldJob)`, `stall(&HoldJob)`: a volatile aligned `u32` store to
  GATE, then `dsb st`.
- `retire(HoldJob)`: munmap and GEM close. Safe while the job runs, because
  the job holds BO references (inferred from `v3d_lookup_bos`, not read).
- `reset_counter() -> io::Result<Option<u64>>`: `None` when the param is
  refused (`R612`).
- `Drop`: releases every live GATE, then closes.

### 9.2 `tools/drm-harness/src/fence_source.rs` (safe; item `v3d-harness`)

- **Choosing.** `Requested::V3d`, parsed from `v3d` only. The usage text
  becomes "expected auto, sw_sync, vgem, panthor, v3d or none". `auto` never
  picks it. `choose()` returns `v3d-not-tried`. `Choice::V3d` with
  `source_line` as in §6.
- **States.** `V3dState`: `NotPresent`, `LookupError(kind)`,
  `OpenError(kind)`, `NoSyncobj`, `UnknownGen(n)`, `SetupFailed(V3dStep)`,
  `CalibrationFailed(&'static str)`, `SelfTestFailed(&'static str)`,
  `Opened`. Then `choose_v3d`, `open_v3d(find, open)` (generic, as
  `open_panthor`) and `v3d_state_of(step, &io::Error)`.
- **`V3dDevice` trait** (the fake in tests, the `composition_fd::v3d`
  producer on the board):
  - `hold_job() -> io::Result<(Self::Job, OwnedFd)>`;
  - `release(&mut self, &Self::Job)`;
  - `stall(&mut self, &Self::Job)`;
  - `retire(&mut self, Self::Job)`;
  - `fence_status(fd, wait) -> io::Result<i32>`, with a default that polls
    and reads `sync_file` info, as `PanthorDevice`.
- **`V3dSource<D>`.** Its `pending` list holds `(point, job, dup fd)`.
  - `create(point)` refuses a point not after the newest pending one. A
    failed export releases and retires.
  - `signal_to(p)` releases every pending point ≤ p. A fence found already
    signalled (status 1) before its release is an error naming the run-out,
    except in `signal_all`, as vgem's `ETIMEDOUT` handling.
  - `signal_all` is idempotent; later points work.
  - `hold_limit_ms() = Some(V3D_HOLD_LIMIT_MS)`.
  - `fail(point)`:
    1. releases every pending point below `point`;
    2. stalls `point`;
    3. waits up to `V3D_FAIL_WAIT`;
    4. returns `Ok(Some(-status))` for a negative status, and an error for
       status 0 (`TimedOut`) or 1 ("ended without an error").
    Points above `point` stay pending and are still released later.
- **`hold_end("v3d")`** wording as in §6. The constants are those of §4.4.
- **Wiring.** `fences.rs` and `implicit_sync.rs` get the `v3d` arm next to
  `panthor` (`open_v3d_source`). Their module docs list the v3d limit.
- **Probe.** `v3d_probe.rs` holds the `v3d-probe` subcommand (§6), on the
  model of `panthor_probe.rs`.

### 9.3 Host tests

**`composition-fd` (`v3d.rs`, host only):**

1. Request numbers equal the values in §9.1.
2. Struct sizes and field offsets (`submit_cl` 72, `bo_handles` at 40,
   `extensions` at 64; `create_bo`, `mmap_bo`, `get_param` 16;
   `get_bo_offset` 8). Param ids as in §9.1.
3. Shared packet bytes:
   - `NOP = [1]`, `Flush = [4]`, `Start Tile Binning = [6]`,
     `End of rendering = [13]`, `Return = [18]`, `Flush VCD cache = [19]`;
   - `Branch = [16, le32 addr]`, `Branch to Sub-list = [17, le32 addr]`;
   - `Number of Layers(1) = [119, 0]`.
4. Gen-specific packets (`Tile Binning Mode Cfg` 4.2 and 7.1, the RCL
   prologue packets, `Clear Tile Buffers` / `Clear Render Targets`) against
   bytes worked out by hand from the `v3d_packet.xml` bit positions. The 4.2
   no-op job equals IGT's sequence.
5. `HoldProgram` layout:
   - GATE is 4-aligned at BLOCK+4, and its initial value is BLOCK+8;
   - BLOCK ends with `Return`;
   - CHAIN is S x `[17, le32 BLOCK]` with no `Branch` back;
   - EXIT follows CHAIN directly, and `rcl_end` is the end of EXIT;
   - `exit_va` and `stall_va` are inside the BO;
   - the image fits `V3D_PROGRAM_CAP`, and sizing refuses programs that do
     not.
6. Generation decode: 42 and 71 accepted; 33 and 41 give `UnknownGen`.
7. Setup steps carry harness names. Opening a missing path fails at `open`.
   A regular file fails at `version`. The sysfs lookup finds only a `v3d`
   render node (fixture tree, as panthor's test).
8. Board-only, `#[ignore]`: a hold job stays pending until released.

**`drm-harness` (`fence_source.rs` with a fake `V3dDevice`):**

1. `v3d` parses by name only; `auto` never picks it; the usage text.
2. Every `V3dState` maps to its exact reason line (§6); `opened` maps to
   `FENCE-SOURCE v3d reason=opened`.
3. No v3d node: nothing is opened. Failed open, setup, calibration and
   self-test give their reasons.
4. Points are created in increasing order; an out-of-order point is refused.
5. `signal_to(2)` with 1..3 pending releases 1 and 2 once; repeated calls do
   nothing.
6. `signal_all` is idempotent; a new point works afterwards.
7. A failed export releases and retires; nothing stays pending.
8. A fence that ran out before `signal_to`: `TimedOut` naming the run-out.
   Ignored in `signal_all`.
9. `hold_limit_ms() == Some(10000)`. `hold_over_limit("v3d", 10000, ..)` is
   `None`. `12000` gives the exact §6 string.
10. `fail()` releases lower points, stalls the right job and returns
    `Some(125)` for status -125. It errors on status 0 after the wait, on
    status 1, and on a point that is not pending. Higher points stay
    pending.
11. `fences.rs`: `pre_verdict("fence-error", .., "v3d", ..)` runs F3a; the
    hold-limit BLOCKED for v3d; `sw_sync` and vgem still give `fail() ==
    Ok(None)` (existing test).
12. `v3d_probe.rs`: every line format of §6, including BLOCKED and FAIL.

## 10. Not read, not claimed

- The exact Pi OS build commit and its Debian patches (§1.2).
- `drm_gem_shmem_helper.c` (the WC CPU mapping) and the body of
  `v3d_lookup_bos` (BO references).
- The CLE's prefetch and fetch path beyond the AXI-id table; the NOP
  execution rate.
- Hardware documentation for `Branch` inside a sub-list and for CL packets
  before the rendering configuration.
- Mesa's or IGT's 7.1 no-op job as a whole: IGT has 4.2 only, and the 7.1
  prologue is from `v3dvx_meta_common.c`.
- Whether vc4 waits on any of it (see [`vc4-source.md`](vc4-source.md)).
- Any timing on a board: none was taken for this page.
