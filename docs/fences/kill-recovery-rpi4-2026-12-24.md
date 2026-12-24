# Q7 kill -9 during a v3d display hold on the Raspberry Pi 4 (BCM2711, vc4 display, no KVM), observed 2026-12-24

One board session on the Raspberry Pi 4 (V3D 4.2 under `v3d`, display on `vc4-drm`). This is plan
#489, item `kr-rpi4`. It measures the open row of Q7 in [`open-questions.md`](open-questions.md):
does the display recover when the harness that holds an acquire fence is killed with SIGKILL during
a display run? The page shape follows
[`kill-recovery-stm32mp257f-dk-2026-12-24.md`](kill-recovery-stm32mp257f-dk-2026-12-24.md); the kill
helper is adapted from the OK3572-C one
([`kill-recovery-ok3572-c-2026-12-24/kill-run.sh`](kill-recovery-ok3572-c-2026-12-24/kill-run.sh));
the board facts are those of
[`readiness-latch-rpi4-2026-12-24.md`](readiness-latch-rpi4-2026-12-24.md) and
[`v3d-producer-run-rpi4-2026-12-21.md`](v3d-producer-run-rpi4-2026-12-21.md).

The runbook ([`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md) §7) says never to send
SIGKILL to a harness during a display run. This session is the exception plan #489 authorised, for
this session only. Every other safeguard was kept: no GPU job besides the harness's own, no v3d
register read, no tunable or module change, and display-guard wrapped every run.

Every result below was observed 2026-12-24 (real UTC day; the board's `date -u` agreed with the task
machine, session about 12:36Z to 12:39Z) unless tagged otherwise. Times in the steps are the board's
`/proc/uptime` in seconds, as the evidence files print them.

This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts toward
none of them.
This is a non-milestone result: it is portability evidence only and says nothing about M1, M2 or M3.

**No screen observation.** This board has no KVM or camera. Every display statement comes from the
vc4 debugfs plane state (`/sys/kernel/debug/dri/1/state`, read under `timeout 2`) and from a second
commit by a fresh process, never from a picture. Every KVM still row below is not measured.

FENCE-SOURCE v3d

`v3d` here is a real GPU job: a render control list that spins on a gate in a BO until a CPU store
releases it, or until its finite chain runs out (design note
[`v3d-producer-design.md`](v3d-producer-design.md) §4.2). The acquire fence is that job's render
finished fence.

KILL-RECOVERY recovered reason=v3d-chain-runout display back with no action about 15.1 s after the hold started, 3 of 3 kills

## Short result

| Verdict line | Result | Tag |
| --- | --- | --- |
| CRTC stuck after kill -9 | **yes, for a bounded time**. The killed harness stayed in `D` state in `do_exit` → `drm_release` → `drm_fb_release` → `flush_work`; vc4's nonblocking commit worker sat in `dma_fence_default_wait` under `drm_atomic_helper_wait_for_fences`; every reader of the modeset locks blocked in `drm_modeset_lock`: the debugfs `state` read (all 3 runs) and the second commit started right after the kill (`drm_mode_getconnector`, run 2). Nothing failed with an errno | observed 2026-12-24 |
| How long | 13.09 s, 13.08 s and 7.12 s after the kill (kills at 2.02 s, 2.02 s and 8.02 s into the hold). Measured from the hold start it is the same each time: **15.11 s, 15.10 s, 15.14 s**, against `V3D-SOURCE ... runout_ms=15000`. The hang ends when the orphaned v3d job runs out, not at a time set by the kill | observed 2026-12-24 |
| recovered without action | **yes**. At run-out the killed harness finished exiting, the blocked debugfs read returned, and the debugfs plane state went back to fbcon's framebuffer on plane 89 (runs 1 and 3) or to the second commit's frame (run 2) | observed 2026-12-24 |
| second commit from a fresh process | run 2 (started 0.01 s after the kill): **blocked** 13 s in `GETCONNECTOR`, then went ahead: `VERDICT two-planes PASS 2 buffers on planes 89,125 (bottom,top)`, exit 0. After each run (17 to 23 s after the recovery): `VERDICT two-planes PASS`, exit 0, three of three | observed 2026-12-24 |
| GPU reset | **none**. No new kernel line in the whole session (`dmesg-diff.txt`: 508 lines before and after, `Resetting GPU` count 0). The orphaned job was not reset by the hang check; it ran out with a plain signal (inferred from the source and from the absence of a reset line) | observed 2026-12-24 |
| reboot needed | **no**. Same boot id (prefix `e083273e`) at start and end. Not reflashed | observed 2026-12-24 |
| KVM stills | not measured (no KVM on this board) | not measured |

So, on this board and kernel: a v3d acquire fence orphaned by `kill -9` hangs the CRTC's commit path,
the killed process's exit and every modeset-lock user, but only until the hold chain runs out, about
15 s after the job was submitted (at most `runout_ms`, so at most about 15 s after the kill). Then
everything recovers by itself, with no release, no reset and no reboot.

Recovered by: the v3d hold job's own run-out (the chain ends and its fence signals, about 15.1 s
after the hold started), with no action from this session. No job timeout or GPU reset was involved,
no ssh reboot, no serial action.

## Preflight: does the case apply? (read from source, then observed 2026-12-24)

Read from `tools/drm-harness/src/fence_source.rs` (`V3dSource`, `V3D_RUNOUT_MS`,
`V3D_HOLD_LIMIT_MS`) and `tools/drm-harness/src/fences.rs` (`hold`), and the source readings of
[`v3d-producer-design.md`](v3d-producer-design.md) §2.2, §2.3 and §4.2, at commit `e670d3536488`:

- `fence-hold` commits frame A, makes one fence with `create(1)` (a sized hold job, its render
  fence handed out as a `sync_file`), commits B with it, prints `step label=fence-hold-start` and
  waits `--hold-ms` in its event loop before `signal_now` (the CPU store into the gate). A kill
  during that wait leaves the job unreleased (read from source).
- `V3dSource` has no `Drop` that releases pending jobs, and a killed process runs no destructor
  anyway. The job is already on the hardware; closing the render node (`v3d_postclose`) does not
  stop a job on the hardware (design §2.2, read from source there, R618).
- The hang check does not end it: the chain moves the CLE's current address, which the 500 ms
  timeout handler counts as progress (design §2.3, read from source there). So no reset and no
  `-ECANCELED` (read from source).
- The chain is sized for `V3D_RUNOUT_FACTOR` × `V3D_RUNOUT_MS` = 1.25 × 12000 ms; it then falls
  into EXIT and the fence signals with status 1 (design §4.2). `V3D_HOLD_LIMIT_MS` = 10000 caps
  `--hold-ms` below that (read from source).

**Prediction (stated before the run):** the case applies. A kill -9 during the hold leaves an
unsignalled fence, but a bounded one: it signals by itself at the chain's run-out, about
`runout_ms` after the job was submitted. Until then a vc4 commit waiting on it and whatever waits
behind it would be stuck, as on the STM32 galcore page; after it everything should recover with no
action. Observed: as predicted (see "Short result"). No `BLOCKED` reason applied.

`fence-source-check` does not take `v3d` on this build: it printed `--fence-source: expected pvr-sw
or galcore, got 'v3d'`, exit 2 ([`fence-source-check.txt`](kill-recovery-rpi4-2026-12-24/fence-source-check.txt)).
The source was instead shown to open by each `fence-hold` run itself: `FENCE-SOURCE v3d
reason=opened` and `V3D-SOURCE gen=42 block_bytes=4096 segments=880241 segment_us=17.0
runout_ms=15000 release_ms=1.122` (baseline; the kill runs printed `runout_ms=15000` too).

## Evidence

Evidence directory: [`kill-recovery-rpi4-2026-12-24/`](kill-recovery-rpi4-2026-12-24/). Raw outputs
were passed through `scripts/redact-board-log.sh` (it changed no line). The board's scratch
directory is shown as `<dir>`. The full kernel log was not committed (only its diff, which is empty).

| File | What |
| --- | --- |
| `build.txt` | commit, build command, toolchain route, size, sha256 on host and board |
| `environment.txt` | kernel, boot id prefix, DRM nodes and drivers, connectors, boot target, `getty@tty1`, `display-guard.sh detect`, `/dev/dri` holders, `lsmod` count and names hash, v3d/vc4 kernel lines, debugfs names, active planes |
| `fence-caps.txt`, `fence-source-check.txt` | `fence-caps --device /dev/dri/card1`; `fence-source-check --fence-source v3d` (usage error, see above) |
| `fence-hold-baseline.txt` | `fence-hold --fence-source v3d --hold-ms 10000` with no kill, under display-guard |
| `kill-run.sh` | the adapted kill helper (see "Helper") |
| `guard-killN.txt` | display-guard's output around run N |
| `killN.log` | the helper's timeline from `/proc/uptime`: hold start, kill, harness state letter changes, second commits, state before and after |
| `killN.txt`, `killN-fd.txt` | the killed harness's output and its fds just before the kill |
| `killN-stack.txt` | 0.2 s after the kill: the harness's state, wchan, stack, fds; `D`-state tasks (runs 2 and 3: with each one's kernel stack); v3d debugfs `clients` |
| `killN-dstate.txt` | `D`-state tasks every 2.5 s for 15 s |
| `killN-state.txt` | the vc4 debugfs plane state poll, each read stamped at start and end, for 30 s from the kill |
| `kill2-second-during.txt`, `killN-second.txt` | the second commit started right after the kill (run 2) and the one after each run |
| `dmesg-diff.txt` | kernel lines new over the session (none) |
| `end-state.txt`, `board-tmp.txt` | end state (runbook §8) and `/tmp` before and after |

## Build and board

- Commit built: `e670d3536488` (tip of `main` when this item started). Built on the task machine
  with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`
  (route `rustup`, rustc 1.100.1, aarch64 musl, static), 2377288 bytes, sha256
  `74e0104f59ace4cf374839944c05a7f37cd0f8acfd30a374c7539f2542681cf8`, the same on the board. No
  code was changed.
- Kernel `6.12.62+rpt-rpi-v8` (as on 2026-12-21 and 2026-12-24), up about 2.1 h at the start, not
  rebooted by this session.
- DRM: `card0` and `renderD128` driver `v3d` (the GPU, the fence source); `card1` driver `vc4-drm`
  (the display; every run used `--device /dev/dri/card1 --connector HDMI-A-1`). Debugfs `dri/1` is
  vc4 (`vc4 dev=gpu`), `dri/0` is v3d. `card1-HDMI-A-1 connected enabled`, `HDMI-A-2
  disconnected`, `Writeback-1 unknown`. As the earlier rpi4 pages found.
- Fence caps: every vc4 plane `IN_FENCE_FD yes`, every CRTC `OUT_FENCE_PTR yes`.
- Display stack as found: boot target `multi-user.target`, no display unit (`display-guard.sh
  detect` empty), `getty@tty1` active, no process holding a `/dev/dri` node; plane 89 on
  `pixelvalve-2` with fb 719 allocated by `[fbcon]`. Every `display-guard.sh run --drm-master`
  printed `DISPLAY-GUARD none` before and after (nothing to stop or restore).
- Run as root through `sudo -n` over ssh (debugfs needs root).
- The serial console was leased but its adapter reported the connection closed
  (`unavailable: the adapter closed the connection`) for the whole session, so kernel messages were
  read with `dmesg` over ssh instead. It was not needed for recovery.

## Helper

[`kill-run.sh`](kill-recovery-rpi4-2026-12-24/kill-run.sh) is the OK3572-C helper adapted: `--fence-source v3d`,
`/dev/dri/card1`, `HDMI-A-1`, the vc4 debugfs state at `dri/1/state` reduced to the planes that have
a CRTC, no kbase or `sync/info` reads (this kernel has no debugfs `sync`), the plane poll every
~50 ms for 30 s by `/proc/uptime` (not 300 reads, so that it covers the ~15 s run-out), a `D`-task
list every 2.5 s, and the harness's `/proc/<pid>/stat` state letter instead of `kill -0` (which
succeeds on a zombie). Run 1 used the same helper without the per-`D`-task stack dump, which was
added before run 2; nothing else differs.

## Steps (board `/proc/uptime` seconds, observed 2026-12-24)

0. **Baseline** (no kill): `fence-hold --fence-source v3d --hold-ms 10000`: `VERDICT fence-hold PASS
   no latch for 10000 ms, frame A kept on its planes`, `b_presented_after_signal=true`, exit 0.
1. **Run 1**, kill 2000 ms into the hold. Hold start 7633.03; plane state then: plane 89 fb 725 and
   plane 125 fb 726, both `allocated by = drm-harness` (frame A). Harness fds: `renderD128`,
   `card1` and four `sync_file`s. **Kill -9 at 7635.05.** 0.2 s later the harness was `D` in
   `__flush_work` (`drm_fb_release` under `drm_release` from `do_exit`) with an empty fd table, and
   still listed in v3d's debugfs `clients`. `D` tasks: vc4's commit worker
   (`kworker/...+events_unbound`, `dma_fence_default_wait`), the harness, and the poll's own `cat`
   of `dri/1/state` (`drm_modeset_lock`). The same three were `D` at every 2.5 s check up to
   7647.75. The first plane-state read started 7635.06 and returned at **7648.12** (blocked
   13.06 s; `timeout 2` could not end it). The harness left `D` and was gone at **7648.14**
   (13.09 s after the kill, 15.11 s after the hold start), exit status 137. Next read (7648.18) and
   all 237 after it: plane 89 fb 719 `[fbcon]`, no plane 125. Second commit 7665.12 to 7666.23:
   `VERDICT two-planes PASS 2 buffers on planes 89,125 (bottom,top)`, exit 0; state after it:
   fbcon on plane 89.
2. **Run 2**, kill 2000 ms into the hold, second commit started right after the kill. Hold start
   7689.11, **kill -9 at 7691.13**, second commit started 7691.14. 0.2 s later: the harness `D` in
   the same stack; the commit worker in `dma_fence_default_wait` ←
   `drm_atomic_helper_wait_for_fences` ← `commit_tail` ← `commit_work`; the second commit's
   harness `D` in `drm_modeset_lock` ← `drm_mode_getconnector`; the `cat` in `drm_modeset_lock` ←
   `__drm_state_dump`. The plane read blocked
   7691.14 to **7704.20**; the harness was a zombie at **7704.21** (13.08 s after the kill, 15.10 s
   after the hold start). From 7704.26 the state showed the second commit's frame (plane 89 fb 723,
   plane 125 fb 724, `allocated by = drm-harness`), for 15 reads, then fbcon from 7705.33. The
   second commit printed `VERDICT two-planes PASS 2 buffers on planes 89,125 (bottom,top)` and
   exited 0 at 7705.28. The later second commit (7721.21 to 7722.32) passed the same way, exit 0.
3. **Run 3**, kill 8000 ms into the hold. Hold start 7728.88, **kill -9 at 7736.90**. Same `D`
   tasks and stacks. Plane read blocked 7736.92 to **7743.99**; harness gone at **7744.02** (7.12 s
   after the kill, 15.14 s after the hold start). Then fbcon on plane 89 for all 330 reads. Second
   commit 7766.94 to 7768.03: `VERDICT two-planes PASS 2 buffers on planes 89,125 (bottom,top)`,
   exit 0.
4. **End state** at 7777.94, see below.

### Timing table (observed 2026-12-24)

| Run | Kill after hold start (s) | Blocked plane read (s) | Harness gone after kill (s) | Gone after hold start (s) | Second commit | Result |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 2.02 | 13.06 | 13.09 | 15.11 | after: PASS | recovered, observed 2026-12-24 |
| 2 | 2.02 | 13.06 | 13.08 | 15.10 | during: blocked, then PASS; after: PASS | recovered, observed 2026-12-24 |
| 3 | 8.02 | 7.07 | 7.12 | 15.14 | after: PASS | recovered, observed 2026-12-24 |

## KVM stills (screen observation)

| When | KVM showed | File | Tag |
| --- | --- | --- | --- |
| in the hold, before the kill | not measured (no KVM) | none | not measured |
| right after the kill | not measured (no KVM) | none | not measured |
| after the run-out | not measured (no KVM) | none | not measured |
| after the second commit | not measured (no KVM) | none | not measured |

## What is not separated

- **Whether frame B itself was scanned out at the run-out.** The plane state went from frame A
  straight to fbcon (runs 1, 3) or to the second commit's frame (run 2) between two reads about
  60 ms apart; no read caught fb B. That B's commit completed is inferred from the commit worker
  leaving its fence wait and every task behind it moving on. Not read from a flip event (its owner
  was dead), not photographed.
- **That the fence signalled by run-out and not by an error.** Inferred: no `Resetting GPU` line,
  and the time matches `runout_ms`. The fence's status was not read (its only holders were the
  dead process and the kernel).
- **Why the killed process never reached closing the render node in the 13 s.** It was still in
  v3d's `clients` 0.2 s after the kill while blocked in the vc4 file's release. That the order of
  the deferred file releases put `card1` first is inferred. It does not matter for the outcome: the
  job on the hardware runs on either way (design §2.2, read from source).
- **What a compositor would do.** No display server runs on this board; fbcon took the plane back
  by itself. A restored weston was not tried here (see the STM32 page for that case on galcore).
- **Other kernels, a hold chain sized differently, a kill before the job is on the hardware**:
  not measured. Three runs, one board, kernel `6.12.62+rpt-rpi-v8`.

## Tags used

- **observed 2026-12-24**: read from board output, `/proc`, debugfs or a harness log on that day.
- **read from source** / **inferred** / **not measured**: as in the design note, marked where used.

## End state (observed 2026-12-24, runbook §8)

From [`end-state.txt`](kill-recovery-rpi4-2026-12-24/end-state.txt), by process and state checks:

- **Display stack as found**: boot target `multi-user.target`, no display unit active
  (`display-guard.sh detect` empty, as before), `getty@tty1` active, plane 89 on `pixelvalve-2`
  with fb 719 `[fbcon]` (the same fb id as before the session).
- **Nothing left from the session**: no `drm-harness` process, no task in `D` state, no process
  holding a `/dev/dri` node, v3d `clients` empty.
- `card1-HDMI-A-1 connected enabled`. `Writeback-1` reads `connected` afterwards (it read `unknown`
  before), as on the earlier rpi4 sessions; why is not measured.
- **What recovered it**: the v3d hold chain's own run-out, about 15.1 s after each hold started. No
  reboot (same boot id prefix `e083273e`, uptime continuous), no reflash, no SIGTERM to leftovers,
  no serial action.
- `lsmod`: 83 lines and the same names hash before and after; no module change. Kernel log: 508
  lines before and after, no new line, no GPU reset.
- The scratch directory and the display-guard state files under `/tmp` were removed; `/tmp` has the
  same four entries as before (`board-tmp.txt`).
