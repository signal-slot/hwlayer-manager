# Q7 kill -9 during a pvr-sw display hold on the Verdin AM62P (tidss, Torizon), observed 2026-12-24

One board session on the Toradex Verdin AM62P on its running Torizon OS (A53 Linux, `tidss` on
`/dev/dri/card0`, LVDS panel; `pvrsrvkm` software timeline as the fence source). This is plan #489,
item `kr-verdin-am62p`. It measures the open row of Q7 in [`open-questions.md`](open-questions.md):
does the display recover when the harness that holds an acquire fence is killed with SIGKILL during
a display run? The fence source predicts that it does, at once, because closing the `pvr-sw`
timeline signals every fence still pending on it. **This session refutes that prediction on this
board.** The page shape follows
[`kill-recovery-stm32mp257f-dk-2026-12-24.md`](kill-recovery-stm32mp257f-dk-2026-12-24.md). The kill
helper is the one from
[`kill-recovery-ok3572-c-2026-12-24/kill-run.sh`](kill-recovery-ok3572-c-2026-12-24/kill-run.sh),
adapted. The build, the container handling and the Torizon checks follow
[`readiness-latch-verdin-am62p-2026-12-24.md`](readiness-latch-verdin-am62p-2026-12-24.md) and
[`in-fence-verdin-am62p-2026-12-23.md`](in-fence-verdin-am62p-2026-12-23.md).

Every result below was observed 2026-12-24 (board `date -u`, which agreed with the task machine,
about 12:33Z to 12:58Z) unless it is tagged otherwise. Times in the steps are the board's
`/proc/uptime` of the boot they belong to. Kernel time stamps on the serial console use the same
clock.

This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts
toward none of them.
This is a non-milestone result: it is portability evidence only and says nothing about M1, M2 or M3.

FENCE-SOURCE pvr-sw

`pvr-sw` is a CPU-advanced software timeline inside `pvrsrvkm`, wrapped as a `sync_file`. It is
**not a producer** and not a GPU job fence. Every result below is about how the kernel's exit path,
the atomic commit path and `tidss` behave around a held in-fence whose owner dies. None of it is
about GPU completion.

## Short result

KILL-RECOVERY stuck pvr-sw kill -9 during a fence-hold on tidss card0: the fence was never signalled, the CRTC's commit path and every modeset-lock user stayed blocked until the kernel's hung_task panic rebooted the board 172.8 s after the kill

Recovered by: the kernel itself. Torizon runs with `kernel.hung_task_panic=1` (timeout 120 s) and `kernel.panic=5`. The hung-task check found the blocked tasks, the kernel panicked and rebooted the board into its normal Torizon boot chain. Nothing was rebooted by hand, nothing was reflashed and the boot chain was not switched. After the reboot `slint-fx-demo` was started again by hand (`docker start`).

| Verdict line | Result | Tag |
| --- | --- | --- |
| prediction "closing the timeline signals everything, so the display recovers at once" | **refuted**. 0.2 s after `kill -9` the harness was in `D` state in `do_exit` → `task_work_run` → `__fput` → `drm_release` → `drm_fb_release` → `flush_work`, with an empty fd table. B's commit worker was still in `dma_fence_default_wait` 14 s later and again at the panic, 172.8 s later. The pending `pvr-sw` fence was never signalled | observed 2026-12-24 |
| CRTC stuck after kill -9 | **yes**. The `rmfb` worker sat in `drm_atomic_helper_swap_state`. The helper's debugfs `dri/0/state` read (`grep`) and a second commit from a fresh process (`two-planes`, started 0.02 s after the kill) both blocked in `D` state in `drm_modeset_lock`, in `__drm_state_dump` and `drm_mode_getconnector`. No errno anywhere: everything waited. The camera showed frame A before and after the kill | observed 2026-12-24 |
| when the CRTC moved on | **only after the reboot**. Kill at uptime 194.41. Hung-task report at 366.82, `Kernel panic - not syncing: hung_task: blocked tasks` at 367.23, `Rebooting in 5 seconds`. On the new boot, `slint-fx-demo` (started by hand) held `card0` and its frames were on screen | observed 2026-12-24 |
| reboot needed | **yes**, done automatically by the hung-task panic, twice in this session (run 1 and run 2). Boot ids differ at start and end: see "Torizon boot chain" | observed 2026-12-24 |
| why the source's prediction fails (fd order) | The harness's timeline is fd 3 (`renderD128`) and `card0` is fd 4 (`kill2-fd.txt`). The exit path closed `card0` first, and that release waits for B's commit, which waits for the fence, which only the release of fd 3 would signal. So the timeline's release never ran. Inferred from the observed stacks and fd numbers plus the kernel's last-in-first-out `task_work` order. The kernel source was not read in this session | inferred |
| release by another process | **not available**. Unlike `galcore`, `pvr-sw` has no id that a second process could signal: the timeline is reachable only through the dead harness's file. Read from source (`fence_source.rs` `PvrSwDevice`, only `create`/`inc` on the owner's fd). Not measured, because nothing exists to try | read from source |

So, on this board: SIGKILL (and, in run 1, SIGHUP) of a harness that holds a `pvr-sw` in-fence on a
pending `tidss` commit deadlocks the dying process's own exit path. The display stays on frame A,
every DRM client that needs the modeset locks blocks, and on Torizon the hung-task watchdog panics
and reboots the board after 120 to 240 s (observed 172.8 s after the kill in run 2; about 190 s in run 1, inferred, since its time of death was not measured). The "crash-safe" note
on `pvr-sw` holds for a fence-only process (no `card0` open) but **not** for a harness that also has
the commit on `card0` (inferred from this session; the fence-only case was not measured here).

## Preflight (read from source, then observed 2026-12-24)

The claim, quoted from the tree at `e670d353` (read only, nothing changed):

- `tools/drm-harness/src/fences.rs:500-502`, `open_pvr_sw_source`: "Dropping the source (after
  [`FenceGuard`]'s `signal_all`) closes the timeline, which signals any fence still pending."
- `crates/composition-fd/src/pvr.rs:38-41`: "Closing the last fd of the timeline signals every
  outstanding fence (`L/pvr_sync_file.c:200-233`), so a killed process releases them (`inferred`)."
- `crates/composition-fd/src/pvr.rs:311-313`, `SwTimeline`: "Dropping it closes the file, which
  signals every outstanding fence."
- `tools/drm-harness/src/fence_source.rs:2371-2372`, `PvrSwDevice`: "Dropping it closes its fd,
  which signals every fence still pending on it (`L/pvr_sync_file.c:200-233`, `read from source`)."

The case applies: the source opens on this board and `fence-hold` runs with it. The "killed process
releases them" step was tagged `inferred` in the source. This session measured it on 2026-12-24.

- `fence-source-check --fence-source pvr-sw` (demo container up): `FENCE-SOURCE pvr-sw
  reason=opened`, `PVR-SW-SOURCE first_point=1 release_ms=0.032`, exit 0 (`fence-source-check.txt`).
- `fence-caps --device /dev/dri/card0`: planes 31 and 41 `IN_FENCE_FD yes`, CRTC 38 `OUT_FENCE_PTR
  yes` (`fence-caps.txt`).
- `fence-hold --fence-source pvr-sw` prints `step label=fence-hold-start` after B's fenced commit
  and then waits in its event loop. Observed: the harness was in `S` state (`wchan=do_sys_poll`)
  during the hold, so it was not inside an ioctl when killed (`kill2-before-kill-sync.txt`).

## Evidence

Evidence directory:
[`kill-recovery-verdin-am62p-2026-12-24/`](kill-recovery-verdin-am62p-2026-12-24/). Raw outputs were
passed through `scripts/redact-board-log.sh`. The redactor turned the PowerVR BVNC in the `PVR_K`
lines into `<ip>`, because it looks like an IPv4 address. It is the BVNC of the firmware name
`rgx.fw.36.53.104.796`. The serial-console files are transcribed excerpts. Board serial numbers,
the host name and the console device are left out.

| File | What |
| --- | --- |
| `build.txt` | commit, build command, toolchain, size, sha256 on host and board |
| `torizon-check-before.txt` | `scripts/am62p-torizon-check.sh` over ssh before anything else |
| `environment.txt` | kernel, uptime, boot id, DRM nodes and drivers, connector, `docker ps`, `card0` holders, `display-guard.sh detect`, `getty@tty1`, `lsmod`, dmesg count, debugfs `dri/0` names, sync debugfs (absent), plane/CRTC state, `PVR_K`/`tidss` lines |
| `fence-source-check.txt`, `fence-caps.txt` | preflight |
| `kill-run.sh` | the adapted kill helper (see its header) |
| `run1-stop-and-hold.txt` | run 1: `docker stop`, `card0` holders, the start of the helper and its logs up to the hold |
| `run1-stuck-stacks.txt` | run 1: stacks of the commit worker, the `rmfb` worker and the dying harness, with `SigPnd`/`ShdPnd`, the empty fd table, the display-guard output |
| `run1-second-commit-after-reboot.txt` | the check of run 1's second commit, which found the board freshly rebooted (uptime 61.85) |
| `run1-after-panic-reboot.txt` | first look after the run-1 panic: boot id, hung-task and panic sysctls, containers, `card0` holders |
| `serial-run1.txt`, `serial-run2.txt` | the hung-task reports, the panics and the boot back into Torizon, from the serial console |
| `torizon-check-run2-before.txt` | Torizon check before run 2 |
| `run2-start.txt` | run 2 start through `systemd-run` and the helper's log up to the hold |
| `kill2.log`, `kill2.txt` | the helper's log and the holder's own output (run 2) |
| `kill2-before-kill-sync.txt`, `kill2-fd.txt` | the holder's state and its fd table just before the kill |
| `kill2-stack.txt` | 0.2 s after `kill -9`: state, `wchan`, kernel stack, fd table, `D`-state tasks |
| `kill2-state.txt` | the debugfs plane-state poll: empty, because its first read blocked (header line added by hand) |
| `kill2-second-during.txt` | the second commit's output: only its `harness version=` line |
| `run2-stacks.txt` | 14 s after the kill: every task with a DRM or fence frame in its stack |
| `restore-demo.txt`, `after.txt`, `end-state.txt`, `torizon-check-end.txt` | `docker start slint-fx-demo` and the end state, with two dated `TORIZON UP` checks |
| `camera/` | five stills of the panel, second of each pair, metadata stripped (`scripts/strip-photo-meta.py --check`: `CLEAN` for all five) |

## Build and board

- Commit built: `e670d353648832` (tip of `main` when this item started). Built with `bash
  scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (route `rustup`,
  rustc 1.100.1): aarch64 musl, static, 2377288 bytes, sha256
  `74e0104f59ace4cf374839944c05a7f37cd0f8acfd30a374c7539f2542681cf8`, the same on the board in both
  work directories. No code was changed.
- Board: Torizon OS 7.6.1+build.38 (scarthgap), kernel `6.6.138-7.6.1`, R5F remoteproc `offline`, up
  about 74 min at the first check (boot id `ee0f5193-…`).
- DRM: `card0` driver `tidss`, `card1` and `renderD128` driver `pvrsrvkm`. `card0-LVDS-1
  status=connected enabled`, 1024x600 at 58.843 Hz. No `/sys/kernel/debug/sync` on this kernel.
- Kernel tunables (read only, `run1-after-panic-reboot.txt`, `after.txt`): `hung_task_panic=1`,
  `hung_task_timeout_secs=120`, `hung_task_check_interval_secs=0` (the check runs every timeout),
  `panic=5`, `panic_on_oops=1`. None was written.
- Display: the demo container `slint-fx-demo` (process `shader-effects`) held `card0` and
  `display-guard.sh detect` listed no unit. As on the earlier AM62P pages, the container was
  stopped by hand (`docker stop`) for the run, and every display-guard run printed `DISPLAY-GUARD
  none`.
- User: the harness ran as the ordinary lease user (uid 1000 with its groups, through `setpriv`, which
  execs so the shell's `$!` is the harness's pid). The helper itself ran as root through `sudo`,
  because debugfs and `/proc/<pid>/stack` need root on this image.

## Steps

### Run 1: the harness died of SIGHUP, not of the planned kill (observed 2026-12-24)

1. **uptime 5067.64, `docker stop slint-fx-demo`**, exit 0. Nobody held `card0`. fbcon's fb 48 was
   on plane 31.
2. **5089.22, helper started** with `sudo -n setsid sh display-guard.sh run --drm-master … -- sh
   kill-run.sh <dir> kill1 120000 90000` from a one-shot ssh command. Hold start at 5089.36, with
   the harness's fbs 54 and 55 on planes 31 and 41.
3. **The ssh command ended about 3 s later.** The display-guard wrapper and the helper got SIGHUP.
   display-guard's HUP trap printed its restore (`DISPLAY-GUARD none`) and ended the helper. The
   harness was left with `PPid 1`, in `D` state, with `ShdPnd 0000000000000001` (SIGHUP) and an empty
   fd table (`run1-stuck-stacks.txt`, read at 5165 and 5231). How SIGHUP reached the harness, which
   was in the same process group, was not determined. The time of death was not measured: it is
   between 5089.39 (the helper's last read, harness in `S`) and 5165 (inferred: at the close of the
   ssh command, about 5092). The planned `kill -9` never ran: the helper was already gone when the
   go file was made.
4. The stacks were those of run 2 below: B's commit worker (`kworker/u8:4+events_unbound`, pid
   1835) in `dma_fence_default_wait` under `drm_atomic_helper_wait_for_fences`, the `rmfb` worker
   (`kworker/3:1+events`) in `drm_atomic_helper_swap_state` from `drm_framebuffer_remove`, and the
   harness in `do_exit` → `drm_release` → `drm_fb_release` → `flush_work`. Camera: frame A
   (`camera/1-run1-after-sighup-frame-a.jpg`, taken about 12:48:18Z, a few seconds before the panic).
5. A second commit from a fresh process was started at about 5233. At **5281.76** the kernel reported
   the commit worker and the harness `blocked for more than 122 seconds`, and at 5281.96 it printed
   `Kernel panic - not syncing: hung_task: blocked tasks` and `Rebooting in 5 seconds..`
   (`serial-run1.txt`). The board came back through U-Boot SPL, ATF and U-Boot, booting the same
   Torizon (`TORIZON UP` at 12:50:33Z, new boot id `75082b3f-…`). The second commit's output was in
   `/tmp` and was lost with the reboot. Whether it had blocked is not measured for run 1.

Run 1 is kept because it is a second instance of the same deadlock through a different
group-exit signal. It is not the planned measurement. Run 2 is.

### Run 2: kill -9 during the hold (observed 2026-12-24, boot `75082b3f-…`)

The helper was started with `sudo -n systemd-run --unit=kr-kill2 --collect -E SECOND_DURING=1 sh
display-guard.sh run --drm-master <state> -- sh kill-run.sh <dir> kill2 120000 90000`, so no ssh
session could signal it. The demo container was still stopped from run 1 (its restart policy is
`unless-stopped`). The evidence was copied off the board 4 s after the kill, before the expected
panic.

| uptime | Event | Tag |
| --- | --- | --- |
| 141.74 | before: fbcon fb 48 on plane 31, CRTC 38 `active=1` | observed 2026-12-24 |
| 141.89 | `step label=fence-hold-start`. Harness fbs 54 and 55 on planes 31 and 41 at 141.92. Harness in `S`, `wchan=do_sys_poll` | observed 2026-12-24 |
| 146.07 | harness fds: 3 `renderD128` (the `pvr-sw` timeline), 4 `card0`, 5, 6 and 8 `sync_file` | observed 2026-12-24 |
| ~168 to 188 | camera pair: **frame A**, red over green (`camera/2-run2-hold-frame-a.jpg`, about 12:51:41Z). The colours look pink over cyan in this and the later frame A stills because the room light had changed and with it the camera's white balance. The geometry is frame A's | observed 2026-12-24 |
| **194.41** | `kill -9 2558` (12:51:47.876Z). The second commit (`two-planes --seconds 1`, fresh process, under `timeout 30`) started at 194.43 | observed 2026-12-24 |
| 194.64 | harness `D`, `wchan=__flush_work`, stack `drm_fb_release` ← `drm_file_free` ← `drm_release` ← `__fput` ← `task_work_run` ← `do_exit`. Its fd table is empty. `D`-state tasks: the harness, `kworker/u8:3+events_unbound` (`dma_fence_default_wait`), the helper's `grep` on `dri/0/state` (`drm_modeset_lock`) and the second commit (`drm_modeset_lock`) | observed 2026-12-24 |
| 194.4 onward | the plane-state poll never produced a line. Its first read blocked (`kill2-state.txt` is empty), so the debugfs plane state could not be read after the kill | observed 2026-12-24 |
| 208.57 | unchanged. The `rmfb` worker `kworker/2:0+events` is in `drm_atomic_helper_swap_state` from `drm_mode_rmfb_work_fn`. The second commit's log holds only `harness version=` (`kill2-second-during.txt`). `timeout 30` could not end it either: it was still in `D` at the panic, 172 s later | observed 2026-12-24 |
| ~241 to 261 | camera pair: **frame A** (`camera/3-run2-after-kill-frame-a.jpg`, about 12:52:54Z) | observed 2026-12-24 |
| 366.82 to 367.13 | hung-task reports for the commit worker (pid 46), the harness (pid 2558), `grep` (8120) and the second commit (8124) | observed 2026-12-24 |
| **367.23** | `Kernel panic - not syncing: hung_task: blocked tasks`, `Rebooting in 5 seconds..`: **172.8 s after the kill** | observed 2026-12-24 |
| next boot | U-Boot SPL → ATF → U-Boot → the same Torizon, boot id `10751652-…` | observed 2026-12-24 |

The CRTC did not move on in that boot: no plane-state change could be read, the only commit
attempted blocked, and the panel kept frame A. Whether B's held commit would have latched if the
fence had ever been signalled was not measured, because it never was.

### After the reboot (observed 2026-12-24, boot `10751652-…`)

- uptime 59.32 (12:55:48Z): `docker start slint-fx-demo`, exit 0. 10 s later `slint-fx-demo Up 10
  seconds`, `running=true`, and `shader-effects` (pid 1119) held `card0` (`restore-demo.txt`). Camera:
  the demo's Shader Effects page (`camera/4-end-demo.jpg`).
- uptime 140.10: debugfs `dri/0/state` read at once (exit 0) with fb 53 `allocated by =
  shader-effects` on plane 31. No task in `D` state, no `drm-harness` process (`after.txt`).

## Camera stills (screen observation)

Each still is the second of a pair. The camera was only used to look; the decisions above come from
`/proc`, the stacks and the second commit, as the plan asked.

| When | Panel showed | File | Tag |
| --- | --- | --- | --- |
| before the session, demo up | Shader Effects demo | [`camera/0-before-demo.jpg`](kill-recovery-verdin-am62p-2026-12-24/camera/0-before-demo.jpg) | observed 2026-12-24 |
| run 1, after the SIGHUP, before the panic | frame A | [`camera/1-run1-after-sighup-frame-a.jpg`](kill-recovery-verdin-am62p-2026-12-24/camera/1-run1-after-sighup-frame-a.jpg) | observed 2026-12-24 |
| run 2, during the hold, before the kill | frame A | [`camera/2-run2-hold-frame-a.jpg`](kill-recovery-verdin-am62p-2026-12-24/camera/2-run2-hold-frame-a.jpg) | observed 2026-12-24 |
| run 2, about 66 s after the kill | frame A | [`camera/3-run2-after-kill-frame-a.jpg`](kill-recovery-verdin-am62p-2026-12-24/camera/3-run2-after-kill-frame-a.jpg) | observed 2026-12-24 |
| end, demo started again | Shader Effects demo | [`camera/4-end-demo.jpg`](kill-recovery-verdin-am62p-2026-12-24/camera/4-end-demo.jpg) | observed 2026-12-24 |

Frame B (blue over yellow) was never on the panel. A bright reflection of a room light covers part
of stills 0 and 1. The stills show no text that identifies the board.

## What is not separated

- **The fd-order explanation** (the `card0` release runs before the timeline's release and waits
  on the fence that release would signal) is inferred from the stacks, the fd numbers and the
  kernel's `task_work` order. The kernel source was not read. A harness that opened `card0` before
  the timeline, or a holder that keeps the fence on a separate process, was not measured.
- **Run 1's signal source.** SIGHUP is shown by `ShdPnd`, but how it reached the harness is not
  determined. Its time of death was not measured.
- **How long the hang would last without the panic:** not measured. On Torizon the hung-task panic
  ends it after one to two check periods of 120 s. A kernel without `hung_task_panic` would, on
  the reading of the stacks (an untimed `dma_fence_default_wait`), stay stuck until a reboot
  (inferred).
- **Any recovery without a reboot:** not measured and, for `pvr-sw`, not available from source (no
  release by id).
- **A GPU job fence from `pvrsrvkm`, other outputs and kernels, repeat runs of the planned kill:**
  not measured. One planned kill -9 and one accidental SIGHUP, LVDS-1 only, kernel `6.6.138-7.6.1`.
- **Kernel lines outside the serial console:** the journal is not persistent on this image (one
  boot listed), so the panics are known from the serial console only. Two lines of note: `[
  4920.001844] IOCTL failed: … status_code=0x80000007` came before the session's `docker stop`
  and is not attributed to it, and `tps65219 … System was put in shutdown due to timeout during an
  active or standby transition` came at the boot after run 1's panic.

## Tags used

- **observed 2026-12-24**: read from board output, `/proc`, a harness or helper log, the serial
  console or a camera still on that day.
- **screen observation**: what the camera showed, a subset of observed.
- **read from source** / **inferred** / **not measured**: as in the design note, marked where used.

## Torizon boot chain and end state

The board never left its Torizon boot chain. The session made no U-Boot, ostree, kernel,
device-tree, firmware or remoteproc change, no driver unbind, no tunable write, no package install
and no reflash. It started no reboot by hand. The two reboots were the kernel's own hung-task
panics, and each came back through the board's normal U-Boot → Torizon chain (observed 2026-12-24):

- `scripts/am62p-torizon-check.sh` over ssh: `TORIZON UP` (rc 0) at the start (`DATE
  2026-12-24T12:33:58Z`, `BOOT_ID ee0f5193-4728-4487-bb0a-deb47422745a`), before run 2 (`DATE
  2026-12-24T12:50:33Z`, `BOOT_ID 75082b3f-0f3f-4ed2-b71a-3aa31cecb9f7`), and twice at the end
  (`DATE 2026-12-24T12:57:08Z` and `DATE 2026-12-24T12:58:27Z`, both `BOOT_ID
  10751652-dbff-4c26-b3e0-07deaf990d6d`). The OS, kernel and ostree deployment lines are identical
  at the start and the end.
- **The boot id at the end is not the boot id at the start.** It changed at each panic. The two end
  checks share one boot id, so nothing rebooted the board after `slint-fx-demo` was brought back.
- `slint-fx-demo Up 2 minutes`, `shader-effects` (pid 1119) the only `card0` holder at 12:58:28Z.
  `card0-LVDS-1 connected enabled`, `getty@tty1` `active`, `lsmod` 89 lines with the same
  names-only hash as at the start (`ecfddf2d063cb8b14512e7b8fdc2b06e`). No `drm-harness` process, no
  `D`-state task. `/tmp` holds only the five `systemd-private-*` entries, as at the start (both work
  directories went with the reboots).

Final verdict line of `scripts/am62p-torizon-check.sh` over ssh (observed 2026-12-24, board `date
-u` 2026-12-24T12:58:27Z, `BOOT_ID 10751652-dbff-4c26-b3e0-07deaf990d6d`, the same as the end
check at 12:57:08Z, different from the session start):

```
TORIZON UP
```

## TORIZON UP (observed 2026-12-24)

Closing confirmation over ssh, run after the kill runs and doing nothing to the board
(evidence: `kill-recovery-verdin-am62p-2026-12-24/torizon-confirm-final.txt`).

- Start, board `date -u` 2026-12-24T15:24:21Z: `BOOT_ID e9b3914a-d760-4936-96af-630da27421f7`,
  `/proc/uptime` 1831.13 s, Torizon OS 7.6.1+build.38, `systemctl is-system-running` `running`.
- End, board `date -u` 2026-12-24T15:34:38Z: `BOOT_ID e9b3914a-d760-4936-96af-630da27421f7`,
  `/proc/uptime` 2448.09 s, same OS lines, `running`.
- Window length: 10 min 17 s. The boot ids match and the uptime grew by 617 s. The serial console
  showed nothing (no panic, no reboot) during the window.

```
TORIZON UP
```

The stable boot id covers only this closing window. The kill run itself rebooted the board twice
through the `hung_task` panic, so the boot id over the kill run was not the same (start
`ee0f5193-...`, end `10751652-...`); that result stands. The boot id at this window
(`e9b3914a-...`) also differs from the `10751652-...` of the run's last check at 12:58Z: the uptime
at the start of the window puts the boot at about 14:53Z, so the board rebooted once more between
the run's last check and this window. Nothing in this item caused or observed that reboot and its
cause is not known. Portability evidence only, a non-milestone result, never M1 to M3.
