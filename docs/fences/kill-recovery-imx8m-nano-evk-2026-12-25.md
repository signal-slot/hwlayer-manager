# Q7 kill -9 during a galcore display hold on the i.MX 8M Nano EVK (LCDIF, `imx-drm`, one plane), observed 2026-12-25

One board session on the NXP i.MX 8M Nano EVK (Vivante `galcore` 6.4.11.p4, ABI `nxp-6.4.11`; LCDIF
under `imx-drm`, `/dev/dri/card1`, `HDMI-A-1`, one plane). This is plan #491, item `q7-kill`. It
measures the Q7 question of [`open-questions.md`](open-questions.md) on this board: does the display
recover when the harness that holds a galcore acquire fence is killed with SIGKILL during a display
hold, and does `drm-harness galcore-release --signal-id` from a second process unblock it without a
reboot? The procedure, the helper and the page shape follow the Armadillo-X2 run,
[`kill-recovery-armadillo-x2-2026-12-24.md`](kill-recovery-armadillo-x2-2026-12-24.md), step for step
(stop, holder, kill with captures at 0.5 s and 2.5 s, second commit, release, third commit, restore,
orphan check). The one addition is the kernel's view: this kernel has debugfs, so the DRM state
(`dri/1/state`, `dri/1/framebuffer`) was read at every capture point.

The runbook ([`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md) §7) says never to send
SIGKILL to a harness during a display run. This session is the exception the plan authorised, for
this session only. Every other safeguard was kept: no GPU job, no galcore debugfs read, no tunable or
module change, only ids from this session's own `galcore_fence` records were passed to
`galcore-release`, and display-guard was run around the session.

Every result below was observed 2026-12-25 (board `date -u` 00:38:39Z to 00:42:11Z) unless tagged
otherwise. The board's UTC and the task machine's UTC agreed to within the console round trip (the
release record on the host is 00:40:34Z, the board's release line 00:40:41Z, typed one after the
other). Times in the steps are board `date -u` and board `/proc/uptime` seconds, as the evidence
files print them.

Portability evidence only, never M1-M3.
This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts toward
none of them.

FENCE-SOURCE galcore

`galcore` here is a Vivante user signal wrapped as a native fence. It is **not a producer** and not a
GPU job fence: the harness creates the fence, and the signal is set from the CPU (here by
`galcore-release` in a second process). Every result below is about how the kernel's atomic commit
path and LCDIF under `imx-drm` behave around an orphaned in-fence, not about GPU completion.

**One plane.** `imx-drm` on this SoC has one plane in total (primary 33 on CRTC 35), so every display
harness call used `--frame-layers 1`: frames A and B are each one full-screen 1920x1080 buffer on
plane 33, and B's buffer carries the `IN_FENCE_FD` (`fence_frame_layers scenario=fence-hold
layers=1`, `plan ... layers=1 assigned=1 planes=33` in every run).

**Screen: not watched (KVM unavailable).** The NanoKVM was not leased to this session. No picture is
claimed anywhere on this page. Latching is judged from the harness's own latch lines and the kernel
state (debugfs, `/proc` stacks).

## Short result

| Verdict line | Result | Tag |
| --- | --- | --- |
| CRTC stuck after kill -9 | **yes**. The killed harness could not finish exiting: `D` state in `drm_release` → `drm_fb_release` → `flush_work` for the 62.6 s up to the release. B's nonblocking commit worker waited in `dma_fence_default_wait` under `drm_atomic_helper_wait_for_fences` (the pending commit), the `rmfb` worker waited in `drm_atomic_helper_swap_state`, and every modeset-lock user blocked in `D`: a second commit from a fresh process (in `drm_modeset_lock_all_ctx` from `GETPROPERTIES`), the connector poll worker, the self-refresh helper worker, and the debugfs `state` reads. No errno, no kernel line | observed 2026-12-25 |
| release by id | `galcore_release signal_id=1841 result=set`, `exit=0`, from a second process, 62.6 s after the kill (uptime 18401.23 → 18463.80). The only id released was the one in the holder's own log, printed by `scripts/galcore-orphan-ids.sh --command` | observed 2026-12-25 |
| recovered after the release | **yes, at the kernel level, at once**: 3 s later the killed harness was gone, all workers idle, no task with a DRM frame in its stack. The two blocked debugfs `state` reads returned 0.11 s after the release | observed 2026-12-25 |
| second run (started before the release, blocked) | **committed and latched** once unblocked: `master=yes`, `fence_hold hold_ms=1000 b_latched_in_hold=false a_released_in_hold=false b_dropped=false b_presented_after_signal=true`, `VERDICT fence-hold PASS no latch for 1000 ms, frame A kept on its planes`. This differs from the X2, where the same second commit failed `not DRM master` | observed 2026-12-25 |
| third run (fresh process after the release) | **committed and latched**: `master=yes`, same `fence_hold` line (`b_presented_after_signal=true`), `fence-hold-frame-b-shown`, `VERDICT fence-hold PASS ...`, `third exit=0`; debugfs showed its framebuffer on plane 33 in the hold and after the signal | observed 2026-12-25 |
| compositor | `weston.service` stopped by display-guard before, `DISPLAY-GUARD restored weston.service active` after the release; weston then held `card1` and its framebuffer was on plane 33 (debugfs) | observed 2026-12-25 |
| reboot / power cycle needed | **no**. Same boot id at the start and the end; the power switch was not used | observed 2026-12-25 |

KILL-RECOVERY stuck until released; release_by_id=ok reboot=no compositor=weston-restored

Recovered by: `drm-harness galcore-release --signal-id 1841` (the holder's own id) from a second process, 62.6 s after the kill; no reboot, no power cycle. The blocked second commit then passed, and a third commit from a fresh process passed.

```
KILL-RECOVERY imx8m-nano-evk source=galcore applies=yes (orphaned CPU-signalled in-fence, no timer ends it) observed 2026-12-25
KILL-RECOVERY imx8m-nano-evk stuck=yes (killed harness in D in drm_fb_release, commit worker in dma_fence_default_wait, second commit and debugfs state reads blocked on modeset locks) observed 2026-12-25
KILL-RECOVERY imx8m-nano-evk recovered=yes (by galcore-release --signal-id 1841, all blocked tasks moved within 3 s; second and third runs PASS) observed 2026-12-25
KILL-RECOVERY imx8m-nano-evk reboot_needed=no observed 2026-12-25
```

So, on this board, as on the Armadillo-X2 and the STM32MP257F-DK: an orphaned galcore in-fence left
by `kill -9` hangs the CRTC's commit path and every modeset-lock user until the fence is signalled,
and `galcore-release --signal-id` with the holder's own id unblocks it at once, with no reboot
(observed 2026-12-25, one run, one id).

## Evidence

Evidence directory:
[`kill-recovery-imx8m-nano-evk-2026-12-25/`](kill-recovery-imx8m-nano-evk-2026-12-25/). Raw outputs
were passed through `scripts/redact-board-log.sh` (it changed nothing in them). Then the board's work
directory was replaced by `<dir>`, the display-guard state file by `/tmp/<state>`, the boot id cut to
its first 8 hex digits (`155d7909-...`), the per-boot systemd directory names in the `/tmp` listings
by `systemd-private-<boot>-...-<rand>`, and the `dma_addr=` / `vaddr=` values of the debugfs
framebuffer dumps by `<addr>`.

| File | What |
| --- | --- |
| `build.txt` | commit, build command, toolchain, size, sha256 on host and board, the console transfer |
| `environment.txt` | kernel, boot id, DRM cards and drivers, connector, `/dev/galcore`, `CONFIG_SYNC_FILE`/`SW_SYNC`/`DRM_VGEM`/`DEBUG_FS`, weston state, display processes and device holders, `lsmod`, `dmesg` line count, galcore `dmesg` lines (none) |
| `fence-source-check.txt`, `fence-caps.txt` | preflight `fence-source-check --fence-source galcore` (weston up) and `fence-caps --device /dev/dri/card1` |
| `dbg-weston-before-stop-state.txt` | debugfs `state` with weston up, before the stop |
| `step1-stop.txt` | `display-guard.sh stop` and the device holders afterwards |
| `kill-run.sh` | the board-side helper: held commit, debugfs reads, kill, `/proc` captures, second commit |
| `run.log` | the helper's timeline (`/proc/uptime`) |
| `holder.log`, `holder-in-hold.txt` | the held commit's log, and its state, stack and fds in the hold |
| `kill-0.5s.txt`, `kill-2.5s.txt` | the killed pid's state, wchan and stack, and every `D`-state task, 0.5 s and 2.5 s after the kill |
| `second-20s.txt`, `second.log` | the second commit 20 s after its start (state, stack, fds; the killed pid; `D`-state tasks), and its log |
| `drm-tasks-before-release.txt` | every task with a DRM or fence frame in its stack just before the release, `dmesg` line count |
| `dbg-<n>-<when>-state.txt`, `dbg-<n>-<when>-framebuffer.txt` | debugfs `dri/1/state` and `dri/1/framebuffer`: 0 before the hold, 1 in the hold, 2 0.5 s after the kill, 3 20 s into the second commit, 4 after the release, 5 in the third commit's hold, 6 after its signal. Each starts with the read's start uptime and ends with `read-done uptime=` when the read returned |
| `orphan-release.txt` | the host run of `galcore-orphan-ids.sh --command` on `holder.log` and the holder's `galcore_fence` record |
| `step4-release.txt` | `galcore-release` from a second process; the blocked tasks 3 s later; `second.log` |
| `third-run.txt`, `third.log` | the third commit from a fresh process (start, exit status, log) |
| `step5-restore.txt`, `orphan-check.txt` | `display-guard.sh restore`; release-by-id check of the session's ids afterwards |
| `end-state.txt`, `board-tmp-before.txt`, `board-tmp-after.txt` | end state (§8 of the runbook) and `ls -a /tmp` before and after |

## Build and board

- Commit built: `2f60b1b4e3e2` (tip of `main` when this item started). Built with
  `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (toolchain
  `rustup`, rustc 1.100.1, `rust-lld`), with the size-reducing `CARGO_PROFILE_RELEASE_*` variables
  of the 2026-12-24 Nano page in the environment: aarch64 musl, static, stripped, 1249096 bytes,
  sha256 `823ca178b5fe05f7f503b157b3e03d425e84f0fbccb967ec93ba7d604322f27c`, the same on the board.
  No code was changed (`build.txt`).
- Access: serial console only (no ssh). The harness, `display-guard.sh` and `kill-run.sh` went to a
  `mktemp -d` work directory under `/tmp` as one xz/base64 stream typed into the console, checked by
  sha256; the evidence came back the same way (`build.txt`).
- NXP i.MX Distro with Wayland and XWayland, kernel `6.18.20-2.0.0-gb096ce610e95`, up about 5.1 h at
  the start; not rebooted by this session (same boot id at the start and the end).
- DRM: `card0` is `galcore`, `card1` is `imx-drm`. `card1-HDMI-A-1 status=connected enabled`,
  1920x1080. `/dev/galcore` `crw-rw-rw- root video`; run as root on the console.
  `CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`, `# CONFIG_DRM_VGEM is not set`,
  `CONFIG_DEBUG_FS=y`; `dri/1` is `imx-drm`.
- Fence caps (`card1`): `plane 33: IN_FENCE_FD yes`, `crtc 35: OUT_FENCE_PTR yes`.
- Display before: `weston.service` and `weston.socket` active; weston held `card1` and `/dev/galcore`,
  `weston-keyboard` and `weston-desktop-shell` held `/dev/galcore`, `seatd` held `card1`. Debugfs:
  plane 33 scanned out weston's framebuffer 39 (`dbg-weston-before-stop-state.txt`).

### Preflight (read from source, then observed 2026-12-25)

- (a) `fence-hold` with `--fence-source galcore` logs `galcore_fence point=1 signal_id=<id>` when it
  makes the fence, before B's commit, then prints `step label=fence-hold-start` and waits `--hold-ms`
  in its event loop (read from source, as on the X2 page). Observed: the record and the step line
  0.10 s after the start.
- (b) The case applies on `Nxp6_4_11` (read from source): `GalcoreSource` is not crash-safe; closing
  `/dev/galcore` does not signal an unset fence and no timer ends one.
- (c) Both recovery entry points exist on this commit: `drm-harness galcore-release --signal-id`
  and `scripts/galcore-orphan-ids.sh` (read from source; both ran below).
- (d) On the board, with weston up: `FENCE-SOURCE galcore reason=opened`, `GALCORE-SOURCE
  abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.037`, `fence_source_check
  source=galcore held=0 result=opened`, exit 0 (CPU set-to-readable, not a GPU time). `fence-caps`
  exit 0.
- (e) The pid: the helper took `$!` of the `setsid` background start; `/proc/<pid>/comm` read
  `drm-harness` at once and just before the kill (the helper sends no kill otherwise). In the hold
  the process was in `S` state in its event loop (`holder-in-hold.txt`).

The case applies, so no `KILL-RECOVERY BLOCKED` line.

## Steps (board clock, observed 2026-12-25)

1. **00:39:08 stop.** `sh display-guard.sh stop /tmp/<state>` printed `DISPLAY-GUARD stopped
   weston.service` (exit 0; systemd noted that `weston.socket` stayed active). `weston.service:
   inactive`; no process held `/dev/dri/*` or `/dev/galcore` afterwards (`step1-stop.txt`). Debugfs
   then: plane 33 on the fbcon framebuffer 40 (`dbg-0-before-hold-state.txt`).
2. **00:39:25 hold** (uptime 18389.05). `sh kill-run.sh <dir> 60000 10000`, started detached with
   `setsid`, logging to `<dir>/holder.log`:

   ```
   ./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
     --fence-source galcore --frame-layers 1 --hold-ms 60000 fence-hold
   ```

   `session ... driver=imx-drm master=yes`, frame A committed on plane 33, then
   `galcore_fence point=1 signal_id=1841`, `commit step=fence-hold-b submission=2 fenced=yes
   planes=33` and `step label=fence-hold-start` (uptime 18389.15). Holder pid 14029.
   Debugfs 1 s into the hold (`dbg-1-in-hold-*`, read returned at once): plane 33 `crtc=crtc-0
   fb=44 allocated by = drm-harness`, CRTC 35 `enable=1 active=1`; the framebuffer list holds 44 and
   43 (both `drm-harness`) and fbcon's 40. The `state` file prints the software state that B's
   nonblocking commit already swapped in, so `fb=44` is B's buffer while the hardware still scanned
   out A (inferred: 44 is the second framebuffer the harness made; the harness's later
   `b_latched_in_hold=false` in the other runs shows that this state is ahead of the scanout). It does
   not tell scanout from pending; the pending commit shows in the worker stacks below.
3. **00:39:38 kill** (uptime 18401.22, 12.1 s into the 60 s hold, on the 10 s timer counted after
   the debugfs read; no `go` file). `kill -9 14029` (that pid only, comm checked), `kill_rc=0`.
   0.5 s and 2.5 s later `/proc/14029` was **still there**, in state `D` with `wchan=__flush_work`,
   with an empty fd table. Its stack is `do_exit` → `task_work_run` → `__fput` → `drm_release` →
   `drm_file_free` → `drm_fb_release` → `flush_work`. B's commit worker (`kworker/u16:2+events_unbound`,
   `D`) was in `dma_fence_default_wait` ← `dma_fence_wait_timeout` ←
   `drm_atomic_helper_wait_for_fences` ← `commit_tail` ← `commit_work`: the commit was **pending**.
   A third `D` task, `kworker/0:0+events`, waited in `drm_modeset_lock` ←
   `drm_atomic_get_crtc_state` ← `drm_self_refresh_helper_entry_work`. The holder's last log line is
   still `step label=fence-hold-start` (no `fence_cleanup`).
   Debugfs 0.5 s after the kill (`dbg-2-after-kill-0.5s-*`): the `framebuffer` read returned at once
   (18402.80) and still listed 44, 43 and 40; the `state` read **blocked**: at 2.5 s its `cat` was in
   `D` in `drm_modeset_lock` ← `__drm_state_dump` ← `drm_state_info` (`kill-2.5s.txt`).
4. **00:39:43 second commit** (uptime 18405.90). From a fresh process, in the background under
   `setsid timeout 300`: `./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile
   generic --fence-source galcore --frame-layers 1 --hold-ms 1000 fence-hold`. 20 s later the
   harness (pid 16310, child of the `timeout` pid 16307) was in state `D` in
   `drm_modeset_lock_all_ctx` ← `drm_mode_obj_get_properties_ioctl`, with `/dev/galcore` and
   `/dev/dri/card1` open. Its log ended at the `GALCORE-SOURCE` line: it was **blocked**, with no
   error and no errno (`second-20s.txt`). The connector poll worker (`kworker/0:3+events`) had
   joined the `D` list in `drm_modeset_lock` ← `drm_helper_probe_detect_ctx` ←
   `output_poll_execute`. A second debugfs `state` read (`dbg-3-second-after-20s-state.txt`) blocked
   too; the `framebuffer` read returned at once, same three framebuffers.
5. **00:40:30 before the release** (`drm-tasks-before-release.txt`). Eight tasks had a DRM or fence
   frame in their stack: the killed harness (`D`, `__flush_work`), the commit worker (`D`,
   `dma_fence_default_wait`), the second commit (`D`, `drm_modeset_lock_all_ctx`), the self-refresh
   and poll workers (`D`, `drm_modeset_lock`), the two debugfs `cat`s (`D`, `drm_modeset_lock`), and
   the `rmfb` worker `kworker/0:2+events` (`S`, `drm_atomic_helper_swap_state`). That is the chain of
   the X2 and STM32 runs: closing the dead file removes its framebuffers through the `rmfb` worker
   and waits for it; that worker's commit waits for B's commit and holds the modeset locks meanwhile
   (that it holds them is inferred from the other tasks waiting on them). Kernel log: 737 lines, no
   new line.
6. **00:40:41 release** (uptime 18463.80). On the host, `sh scripts/galcore-orphan-ids.sh --command
   holder.log` (the holder's log copied from the board, sha256 equal) printed `drm-harness
   galcore-release --signal-id 1841` (rc 0). Run on the board from a new process:

   ```
   galcore_release signal_id=1841 result=set
   exit=0
   ```

7. **00:40:44, 3 s after the release** (`step4-release.txt`): the killed harness 14029 was **gone**,
   the second commit's `timeout` and harness were gone (finished), the commit, `rmfb`, self-refresh
   and poll workers were idle (`I`, `worker_thread`), both debugfs `cat`s had returned, and no task
   had a DRM frame in its stack. No new kernel line. The two blocked `state` reads returned at uptime
   18463.91, 0.11 s after the release, and printed plane 33 `crtc=(null) fb=0` and CRTC 35
   `enable=0 active=0`: the state the `rmfb` worker's commit left when it removed the dead file's
   last framebuffer (inferred from the order; the reads waited on the locks that commit held).
   The second commit's log after the unblock (excerpt; full log in `second.log`):

   ```
   session scenario=fence-hold source=master device=/dev/dri/card1 driver=imx-drm master=yes profile=generic producers=local
   galcore_fence point=1 signal_id=1845
   commit step=fence-hold-b submission=2 fenced=yes planes=33
   fence_hold hold_ms=1000 b_latched_in_hold=false a_released_in_hold=false b_dropped=false b_presented_after_signal=true
   VERDICT fence-hold PASS no latch for 1000 ms, frame A kept on its planes
   fence_cleanup signalled_to=1 result=ok
   ```

   It became DRM master, committed A, held B for 1 s without a latch and saw B presented after its
   own signal. Unlike on the X2, it was not refused master although it opened the card while the
   dead harness's file was still open (see "What is not separated"). Its exit status was not
   captured (the `timeout` wrapper had exited by then).
   Debugfs at 00:40:57 (`dbg-4-after-release-*`, read returned at once): plane 33 `fb=40 allocated
   by = [fbcon]`, and only fbcon's framebuffer 40 left: no framebuffer of the killed or the second
   harness remained.
8. **00:41:08 third commit.** From a fresh process, with no other DRM client:
   `./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic --fence-source
   galcore --frame-layers 1 --hold-ms 1000 --hold-after-signal-ms 15000 fence-hold` (under `timeout
   120`). `master=yes`, `galcore_fence point=1 signal_id=1848`, `fence_hold hold_ms=1000
   b_latched_in_hold=false a_released_in_hold=false b_dropped=false b_presented_after_signal=true`,
   `step label=fence-hold-frame-b-shown`, `VERDICT fence-hold PASS no latch for 1000 ms, frame A kept
   on its planes`, `fence_cleanup signalled_to=1 result=ok`, `third exit=0` at 00:41:24. Debugfs
   0.6 s after its start, in the hold (`dbg-5-third-in-hold-*`), and 4.6 s after its start, after the
   signal (`dbg-6-third-after-signal-*`): both reads returned at once, plane 33 `crtc=crtc-0 fb=44
   allocated by = drm-harness`, framebuffers 44, 43 (`drm-harness`) and 40 (fbcon). As in step 2,
   the `state` file cannot tell the hold from the latched B; the latch comes from the harness's
   `b_presented_after_signal=true` and `fence-hold-frame-b-shown` lines.
9. **00:41:36 restore and orphan check.** `display-guard.sh restore /tmp/<state>` printed
   `DISPLAY-GUARD restored weston.service active`, `restore exit=0`. Then
   `drm-harness galcore-release --signal-id 1841 --signal-id 1845 --signal-id 1848` (the session's
   three `galcore_fence` ids) answered `result=failed step=signal status=-19` for each (exit 1). As on
   the X2, `-19` means the id is no longer in the driver's signal table, so no fence of the session
   was left pending. The ids in between (1842 to 1844, 1846, 1847) were in none of the session's
   `galcore_fence` records and were not touched. This check ran after weston had started again; it
   should have run before the restore (see "What is not separated").
10. **00:42:11 end state** (`end-state.txt`), see below.

## Screen

Not watched (KVM unavailable): the NanoKVM was not leased to this session. No still was taken and no
picture is claimed. Where the X2 page has KVM stills, this page has the debugfs reads of steps 2 to 8
and the harness latch lines.

## What is not separated

- **Whether the held commit's frame B itself reached the screen after the release.** Its owner was
  dead, so no flip event was read, and the screen was not watched. The commit worker left
  `drm_atomic_helper_wait_for_fences` and went idle, and the `rmfb` commit that waited on it then
  finished (observed 2026-12-25); that B latched for a frame before the `rmfb` commit turned the CRTC
  off is inferred, not measured.
- **What the debugfs `state` file shows.** It prints the latest swapped-in software state, not what
  the LCDIF scans out: with B's commit pending it already shows B's framebuffer (step 2). The pending
  commit is read from the worker stacks, not from debugfs. While the commit path is stuck the `state`
  read itself blocks on the modeset locks; the `framebuffer` read does not.
- **Why the second commit became master here and not on the X2.** On both boards it opened the card
  while the killed harness's file was still being released. Here it printed `master=yes` once
  unblocked; on the X2 it failed `not DRM master (Resource busy)`. Which step of `drm_release` gives
  up master on 6.18 compared with the X2's 6.12 is not measured (one run on each board).
- **Which lock each blocked task waited on, exactly.** Read from the stacks only; no lockdep.
- **How long the hang would last without a release:** not measured beyond the 62.6 s observed; no
  hung-task line was printed in that time (737 kernel log lines throughout). On the reading of the
  stacks (an untimed `dma_fence_default_wait`) it lasts until the fence is signalled or the board
  restarts (inferred).
- **The orphan check after the restore.** It ran after weston, a galcore client, was started again.
  It passed only the session's own ids and all three answered `-19`, so nothing was set (observed
  2026-12-25); still, the runbook's order (release and checks first, compositor afterwards) would put
  it before the restore next time.
- **A compositor started while the path is stuck:** not measured; weston was restored only after the
  release.
- **A GPU-signalled galcore fence, other ids, other boards and other kernels:** not measured. One run,
  one id, one board, kernel `6.18.20-2.0.0-gb096ce610e95`.

## Tags used

- **observed 2026-12-25**: read from board output, `/proc`, debugfs or a harness log on that (real
  UTC) day.
- **read from source** / **inferred** / **not measured**: as in the design note, marked where used.

## End state (observed 2026-12-25)

- **Display stack as found**: `weston.service: active`; weston holds `card1` and `/dev/galcore`,
  `weston-keyboard` and `weston-desktop-shell` hold `/dev/galcore`, `seatd` holds `card1` (as before
  the session). Debugfs: plane 33 `fb=44 allocated by = weston`. `card1-HDMI-A-1 connected enabled`.
  The screen was not watched (KVM unavailable).
- **No session process left**: `drm-harness processes: 0`, no task in `D` state, no holder of
  `/dev/galcore` or `/dev/dri/*` from the session. No galcore fence of the session pending (ids
  1841, 1845 and 1848 answer `-19`).
- **What recovered it**: `galcore-release --signal-id 1841` (the holder's own id) from a second
  process. **No reboot and no power cycle** (same boot id `155d7909-...` at the start and the end;
  the power switch was not used), no reflash, no SIGTERM to leftovers needed.
- The work directory, the display-guard state file and the evidence archive under `/tmp` were
  removed. The `ls -a /tmp` afterwards equals the one before except for `.q7-tmp-before.txt`, the
  file the listing was written to first (it lists itself; `board-tmp-before.txt`,
  `board-tmp-after.txt`).
- No new kernel line (737 lines at the start and at the end). `lsmod` names hash `f6827b457c1b9461`
  before and after. No tunable, udev, seat, DRM, boot loader or U-Boot environment change, no
  galcore debugfs read, nothing persisted, no package installed.
