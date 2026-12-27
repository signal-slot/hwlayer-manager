# Q7 kill -9 during a galcore display hold on the STM32MP257F-DK (LTDC, `stm` DRM), observed 2026-12-24

One board session on the STM32MP257F-DK (Vivante `galcore`, ABI `st-6.4.21`; LTDC under `stm` DRM,
HDMI sink captured by its NanoKVM). This is plan #486, item `kr-stm32mp257f-dk`. It measures the open
row of Q7 in [`open-questions.md`](open-questions.md): does the display recover when the harness that
holds a galcore acquire fence is killed with SIGKILL during a display run, and does `drm-harness
galcore-release --signal-id` from a second process unblock it without a reboot? The shape follows
[`readiness-latch-stm32mp257f-dk-2026-12-24.md`](readiness-latch-stm32mp257f-dk-2026-12-24.md) and the
earlier galcore pages of this board,
[`in-fence-stm32mp257f-dk-2026-12-22.md`](in-fence-stm32mp257f-dk-2026-12-22.md) (kill -9 and
release by id with no display) and
[`in-fence-stm32mp257f-dk-2026-12-23.md`](in-fence-stm32mp257f-dk-2026-12-23.md) (F1–F4, no kill).

The runbook ([`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md) §7) says never to send
SIGKILL to a harness during a display run. This session is the exception the plan authorised, for
this session only. Every other safeguard was kept: no GPU job, no galcore debugfs read, no tunable
or module change, only the id this session's holder printed was released, and display-guard
stopped and restored weston.

Every result below was observed 2026-12-24 (real UTC day, task machine, about 06:43Z to 06:48Z)
unless tagged otherwise. The board's own clock is not synchronised. It read 2026-12-23 17:28Z to
17:34Z during the session, 13 h 14 min 28 s behind real UTC (the offset was the same at the start
and at the end). Times in the steps are **board clock**, as the evidence files print them. The page
is dated by the real UTC day.

This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts
toward none of them.

FENCE-SOURCE galcore

`galcore` here is a Vivante user signal wrapped as a native fence. It is **not a producer** and
not a GPU job fence: the harness creates the fence, and the signal is set from the CPU (here by
`galcore-release` in a second process). Every result below is about how the kernel's atomic commit
path, LTDC and weston behave around an orphaned in-fence, not about GPU completion.

## Short result

| Verdict line | Result | Tag |
| --- | --- | --- |
| CRTC stuck after kill -9 | **yes**. Frame A stayed on screen. The killed harness could not finish exiting: it stayed in `D` state in `drm_release` → `drm_fb_release` → `flush_work`. A second commit from a fresh process blocked in `D` state in `drm_mode_getconnector` (modeset lock). The weston started by display-guard's restore also blocked in `D` state (`drm_modeset_lock_all_ctx`), and netdata's read of debugfs `dri/0/state` blocked too. Nothing failed with an errno: everything that needs the modeset locks waited | observed 2026-12-24 |
| display-guard restore while stuck | returned exit 0 and printed `restored ... active` for all three units, **while weston was blocked in the kernel** and the screen still showed frame A. The guard's `active` line does not show that the display works | observed 2026-12-24 |
| release by id | `galcore_release signal_id=141472 result=set`, exit 0, from a second process, 103 s after the kill (board clock 17:30:34 → 17:32:17). The only id released was the one in the holder's own log, printed by `scripts/galcore-orphan-ids.sh --command` | observed 2026-12-24 |
| recovered after the release | **yes, at the kernel level, at once**: within 3 s every blocked task had moved on. The commit worker left its fence wait, the killed harness finished exiting, netdata's `cat` returned, and the blocked second commit went ahead and passed (`VERDICT two-planes PASS`). **Weston did not come back by itself.** It had been started while the second-commit harness was DRM master, so its first commits after the unblock failed with `Permission denied` and the screen went dark. A second display-guard stop/restore cycle, with nothing blocked any more, brought weston's launcher back | observed 2026-12-24 |
| reboot needed | **no**. Same boot id at the start and the end. Not reflashed | observed 2026-12-24 |

So, on this board: an orphaned galcore in-fence left by `kill -9` hangs the CRTC's commit path and
every modeset-lock user until the fence is signalled. `galcore-release --signal-id` with the
holder's own id unblocks it at once, with no reboot. The compositor may still need a restart
afterwards (observed 2026-12-24, one run; see "What is not separated").

KILL-RECOVERY stuck reboot=no (stuck yes; released by id; recovered at the kernel level at once; weston needed a restart) observed 2026-12-24

Recovered by: `drm-harness galcore-release --signal-id` with the holder's own id from a second process, 103 s after the kill; no reboot.

## Evidence

Evidence directory:
[`kill-recovery-stm32mp257f-dk-2026-12-24/`](kill-recovery-stm32mp257f-dk-2026-12-24/). Raw outputs
were passed through `scripts/redact-board-log.sh`. The board's work directory is shown as `<dir>` and
the board's host name as `<host>`. The redactor turned the galcore version string in `environment.txt`
into `<ip>.1058597` (it looks like an IPv4 address) and two reserved-memory node names into `@<host>`.
The version is `6.4.21` build 1058597 (`fence-source-check.txt`).

| File | What |
| --- | --- |
| `build.txt` | commit, build command, toolchain route, size, sha256 on host and board |
| `environment.txt` | kernel, boot id, DRM node and driver, connector, display units, `getty@tty1`, `/dev/galcore` holders, `lsmod` line count and hash, galcore and DRM `dmesg` lines, debugfs `dri/0` entries (names only), with weston up |
| `fence-source-check.txt`, `fence-caps.txt` | preflight `fence-source-check --fence-source galcore` (weston up) and `fence-caps` |
| `step1-stop.txt` | `display-guard.sh stop`, units and holders afterwards |
| `step2-holder.txt`, `holder.log` | the held commit started in the background: pid, fds, its log up to the hold |
| `step2-kill.txt` | `kill -9` of that pid, `/proc/<pid>` after 0.5 s and 2.5 s, `D`-state tasks |
| `kernel-stacks.txt` | `/proc/<pid>/stack` of the commit worker, the killed harness and netdata's blocked `cat` |
| `step3a-second-commit.txt`, `second.log` | the second commit from a fresh process: state and stack after 20 s, every task with a DRM frame in its stack (including the `rmfb` worker) |
| `step3b-restore.txt`, `restore1.log` | the first `display-guard.sh restore` while stuck, weston's state, `D`-state tasks |
| `orphan-release.txt` | the host run of `galcore-orphan-ids.sh --command` on `holder.log` and the holder's `galcore_fence` record |
| `step4-release.txt` | `galcore-release` from a second process; state of every blocked task 3 s later; `second.log`; weston |
| `weston-first-restore.txt` | the `Permission denied` lines of the weston started in step 3b (transcribed, see the file header) and its journal lines |
| `step5-guard-cycle.txt` | the second display-guard stop/restore cycle that brought weston back |
| `end-state.txt`, `board-tmp-before.txt`, `board-tmp-after.txt` | end state (§8 of the runbook) and `/tmp` before and after |
| `kvm/` | six KVM stills, metadata stripped (`scripts/strip-photo-meta.py --check`: `CLEAN`) |

## Build and board

- Commit built: `b5f2add8160c` (tip of `main` when this item started). Built with
  `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (route `rustup`):
  aarch64 musl, static, 2366408 bytes, sha256
  `4f7bafc06b7fbf6d52ed5aded8eaf3bb15e41e3745e8b0dfd5ae967f4cdcd409`, the same on the board. No code
  was changed.
- Kernel `6.6.129` (ST OpenSTLinux), up about 1.4 h at the start. The boot id differs from the one
  of the 2026-12-24 readiness-latch session, so the board was rebooted between that session and this
  one. This session did not reboot it: the boot id was the same at its start and its end.
- DRM: `card0` driver `stm32-display` (DRM name `stm`), no render node, no `/dev/fb*` (no fbdev
  emulation). `card0-HDMI-A-1 status=connected enabled`. `/dev/galcore` mode `crw-rw-rw-`. Run as root
  over ssh.
- Fence caps: planes 34, 42, 49 `IN_FENCE_FD yes`; CRTC 41 `OUT_FENCE_PTR yes`.
- Preflight (weston up): `FENCE-SOURCE galcore reason=opened`, `GALCORE-SOURCE abi=st-6.4.21
  version=6.4.21 build=1058597 hw_type=2 release_ms=0.039`, exit 0 (CPU set-to-readable, not a GPU
  time).
- Display: weston was running (`display-manager`, `weston-graphical-session`, `seatd-weston` active;
  `weston`, `weston-keyboard`, `weston-desktop-shell` the only `/dev/galcore` holders).
- The image's netdata reads debugfs `dri/0/state` on its own (its `python.d.plugin` runs `cat` on it).
  That is how a process outside this session got caught by the stuck locks.

### Preflight against the procedure (read from source, then observed 2026-12-24)

- (a) `fence-hold` with `--fence-source galcore` logs `galcore_fence point=1 signal_id=<id>` when it
  makes the fence, before B's commit, and then prints `step label=fence-hold-start` and waits
  `--hold-ms` in its event loop (read from source, `tools/drm-harness/src/fences.rs` `hold`; Rust's
  stdout is line-buffered, so the lines reach the log at once). The scenario prints no pid. The pid
  was taken from the shell (`$!`) and checked with `/proc/<pid>/comm` = `drm-harness`. Observed: the
  log had the record and the step line within 0.2 s, and the process was in `S` state (sleeping in its
  event loop, not in an ioctl), so it could be killed cleanly. No harness change was needed.
- (b) The commit was really pending during the hold: the KVM showed frame A (red over green) after
  B's fenced commit (`kvm/1-hold-frame-a.jpg`).

## Steps (board clock, observed 2026-12-24)

1. **17:29:34 stop.** `sh display-guard.sh stop /tmp/<state>` stopped `display-manager`,
   `weston-graphical-session` and `seatd-weston` (exit 0). Nothing held `card0` or `/dev/galcore`
   afterwards. Still before: weston's launcher (`kvm/0-before-weston.jpg`; the first screenshot after the stop
   returned this last picture of weston, its clock reading 17:28). The next two captures failed: there
   is no picture until a DRM client drives the output.
2. **17:30:17 hold.** Started in the background with `setsid`, logging to `<dir>/holder.log`:

   ```
   ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
     --fence-source galcore --hold-ms 60000 fence-hold
   ```

   `session ... driver=stm master=yes`, frame A committed on planes 34/42, then
   `galcore_fence point=1 signal_id=141472`, `commit step=fence-hold-b submission=2 fenced=yes
   planes=34,42` and `step label=fence-hold-start` (frame A expected). Holder pid 19493 had
   `/dev/galcore`, `card0` and three `sync_file` fds open. KVM: **frame A** (`kvm/1-hold-frame-a.jpg`).
3. **17:30:34 kill.** `kill -9 19493` (that pid only), `kill_rc=0`. 0.5 s and 2.5 s later
   `/proc/19493` was **still there**, in state `D` with `wchan=__flush_work`, shown as
   `[drm-harness]`. Its fd table was already gone: no `card0` or `/dev/galcore` holder remained. The
   holder's last log line is still `step label=fence-hold-start`.
   - The stacks (`kernel-stacks.txt`) show the chain. B's nonblocking commit worker
     (`kworker/u4:0+events_unbound`) is in `dma_fence_default_wait` under
     `drm_atomic_helper_wait_for_fences`/`commit_tail`, waiting on the orphaned galcore fence. The
     killed harness is in `do_exit` → `__fput` → `drm_release` → `drm_file_free` → `drm_fb_release` →
     `flush_work`: closing the file removes its framebuffers through the `rmfb` worker and waits for
     it. That worker (`kworker/1:0+events`, state `S`) is in `drm_atomic_helper_swap_state` from
     `drm_framebuffer_remove`/`drm_mode_rmfb_work_fn`: its commit waits for B's commit and holds the
     modeset locks meanwhile (`step3a-second-commit.txt`; that it holds them is inferred from the
     other tasks waiting on them).
   - netdata's `cat /sys/kernel/debug/dri/0/state` (pid 19861) was in `D` state in `drm_modeset_lock`.
   - No new kernel line other than network-stack `icmp` lines (addresses withheld, not committed).
4. **KVM after the kill:** still **frame A** (`kvm/2-after-kill-frame-a.jpg`).
5. **17:31:12 second commit.** From a fresh process, in the background:
   `./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic --seconds 3
   two-planes` (a plain commit, no fence). 20 s later it was in state `D` in `drm_modeset_lock` under
   `drm_mode_getconnector`. Its log had only the `harness version=` line: it was **blocked**, with no
   error and no errno (`step3a-second-commit.txt`). It was left blocked to see whether the release
   would free it.
6. **17:31:45 restore while stuck.** `timeout 90 sh display-guard.sh --wait 30 restore /tmp/<state>`
   started the three units and printed `DISPLAY-GUARD restored ... active` for each, exit 0. weston
   (started 17:31:52) was then in `D` state in `drm_modeset_lock_all_ctx`, while systemd reported
   `weston-graphical-session.service active`. KVM: still **frame A** (`kvm/3-after-restore-frame-a.jpg`).
   The state was read 7 s after the restore started by the board clock, although the script had a
   45 s `sleep` there. Why the sleep ended early was not looked into (not measured). weston's state
   at that read is what the file shows.
7. **17:32:17 release.** `sh scripts/galcore-orphan-ids.sh --command holder.log` (on the host, with
   the holder's log copied from the board) printed `drm-harness galcore-release --signal-id 141472`
   (rc 0). Run on the board from a new process:

   ```
   galcore_release signal_id=141472 result=set
   exit=0
   ```

8. **17:32:20, 3 s after the release** (`step4-release.txt`): the killed harness 19493 was **gone**.
   The commit worker 14477 was idle (`I`, `worker_thread`). netdata's `cat` was gone. The second
   commit had gone ahead: `session ... master=yes`, `commit step=two-planes submission=1 ...
   commit_us=4535`, `VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top)`, and it had
   exited by 17:32:37 (its exit status was not captured; its log ends with the PASS line). No task
   with a DRM stack was left in `D` state. weston was in `S` (`do_epoll_wait`) with its two clients.
   No new kernel line from DRM, LTDC or galcore.
9. **Weston after the release.** The first weston's log shows its output enabled at 17:32:17.873
   and then `atomic: couldn't commit new state: Permission denied` / `repaint-flush failed:
   Permission denied` four times up to 17:32:19.209, after which it stopped repainting
   (`weston-first-restore.txt`). The second-commit harness had opened `card0` (and become DRM
   master, `master=yes`) before weston started, so weston was not master. After the harness exited,
   weston did not take master back by itself. KVM: a **dark screen**, neither frame B nor weston
   (`kvm/4-after-release-dark.jpg`; the screenshot before it still returned frame A, see the stills'
   limits). That the dark screen is the CRTC with its planes off after the harness's framebuffers
   were removed is inferred, not read.
10. **17:33:08 second guard cycle.** With nothing blocked, `display-guard.sh stop` then `restore`
    (both exit 0, all three units `restored ... active`). The new weston's log has 0 `Permission
    denied` lines. KVM: **weston's launcher** (`kvm/5-after-guard-cycle-weston.jpg`).
11. **17:33:47 end state** (`end-state.txt`), see below.

## KVM stills (screen observation)

As in the readiness-latch session, the KVM's first screenshot after a change often returned the
previous picture. Each still below is the second of a pair. The three frame A stills are
byte-identical (same static picture). One cannot tell from the bytes alone that the KVM did not
serve a cached frame, but the change to the dark picture came at the first pair after the release.

| When | KVM showed | File | Tag |
| --- | --- | --- | --- |
| before the stop (last picture, returned after it) | weston's launcher | [`kvm/0-before-weston.jpg`](kill-recovery-stm32mp257f-dk-2026-12-24/kvm/0-before-weston.jpg) | observed 2026-12-24 |
| in the hold, before the kill | **frame A**, red over green | [`kvm/1-hold-frame-a.jpg`](kill-recovery-stm32mp257f-dk-2026-12-24/kvm/1-hold-frame-a.jpg) | observed 2026-12-24 |
| after the kill | **frame A** | [`kvm/2-after-kill-frame-a.jpg`](kill-recovery-stm32mp257f-dk-2026-12-24/kvm/2-after-kill-frame-a.jpg) | observed 2026-12-24 |
| after the restore while stuck | **frame A** (weston blocked) | [`kvm/3-after-restore-frame-a.jpg`](kill-recovery-stm32mp257f-dk-2026-12-24/kvm/3-after-restore-frame-a.jpg) | observed 2026-12-24 |
| after the release | dark screen (weston not master) | [`kvm/4-after-release-dark.jpg`](kill-recovery-stm32mp257f-dk-2026-12-24/kvm/4-after-release-dark.jpg) | observed 2026-12-24 |
| after the second guard cycle | weston's launcher | [`kvm/5-after-guard-cycle-weston.jpg`](kill-recovery-stm32mp257f-dk-2026-12-24/kvm/5-after-guard-cycle-weston.jpg) | observed 2026-12-24 |

Frame B (blue over yellow) was never photographed. Between the release and the second harness's
own commit there were only milliseconds, and the second harness's frame (blue with a red rectangle,
3 s) was not caught either. The stills carry no text that identifies the board (weston's launcher
shows the board type and the board clock only).

## What is not separated

- **Whether B's pending commit itself reached the screen.** That it latched is inferred: the commit
  worker left `drm_atomic_helper_wait_for_fences` and went idle, and the `rmfb` work and the second
  commit, which both waited on it, then finished. Not photographed, not read from a flip event (its
  owner was dead).
- **Which lock the second commit and weston waited on, exactly.** Read from their stacks
  (`drm_modeset_lock` in `getconnector`, `drm_modeset_lock_all_ctx`). That the `rmfb` worker holds
  those locks while it waits in `swap_state` is inferred from the stacks, not read from lockdep.
- **Weston's failure after the release came from this test's own ordering:** the probe harness was
  started before the restore and became DRM master first. Whether a weston restored with no other
  DRM client queued comes back by itself once the fence is released was not measured. Nor was
  whether a nonblocking commit from a fresh process would return `EBUSY` instead of blocking: this
  probe blocked before any commit, in `GETCONNECTOR`.
- **How long the hang would last without a release:** not measured beyond the 103 s observed. On the
  reading of the stacks (an untimed `dma_fence_default_wait` in the commit worker) it lasts until
  the fence is signalled or the board reboots (inferred).
- **A GPU-signalled galcore fence, other galcore ids, other boards and other kernels:**
  not measured. One run, one id, one board, kernel 6.6.129.
- **Why the 45 s `sleep` of step 6 ended after 7 s of board clock:** not measured.
- The `lsmod` line count was 122 before and after, but the hash of the full listing differed
  (`c06a85776a6f2839` before, `7b890520e548ea4f` after). The listing includes the modules' use
  counts, which change with open device files. This session ran no `modprobe`, `insmod` or `rmmod`.
  A names-only hash was not taken before, so "no module changed" is inferred, not compared.

## Tags used

- **observed 2026-12-24**: read from board output, `/proc`, a harness or weston log, or a KVM still on
  that (real UTC) day.
- **screen observation**: what the KVM showed, a subset of observed.
- **read from source** / **inferred** / **not measured**: as in the design note, marked where used.

## End state (observed 2026-12-24)

- **Weston active**: `display-manager`, `weston-graphical-session`, `seatd-weston` and `getty@tty1`
  all `active`. `weston`, `weston-keyboard` and `weston-desktop-shell` are again the only
  `/dev/galcore` holders, and the KVM shows weston's launcher.
- **No galcore holder left from the session**, no `drm-harness` process, no task in `D` state.
  `card0-HDMI-A-1` `connected` `enabled`.
- **What recovered it**: the CRTC hang was cleared by `galcore-release --signal-id 141472` (the
  holder's own id) from a second process. Weston was then brought back by a second
  `display-guard.sh` stop/restore cycle. **No reboot** (same boot id
  `39565638-...` at the start and the end), no reflash, no SIGTERM to leftovers needed.
- The work directory and both display-guard state files under `/tmp` were removed. The `/tmp`
  listing afterwards equals the one before (`board-tmp-before.txt`, `board-tmp-after.txt`).
- No new kernel line from galcore, LTDC or DRM during the session (781 lines at the end, against 773
  before the stop; the new ones are network-stack `icmp` lines, not committed). No tunable, udev, seat
  or DRM configuration was written, no galcore debugfs file was read, and no package was installed.
