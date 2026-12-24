# Q7 kill -9 during a galcore display hold on the Armadillo-X2 (LCDIF, `imx-drm`, one layer), observed 2026-12-24

One board session on the Armadillo-X2 (i.MX 8M Plus, Vivante `galcore`, ABI `nxp-6.4.11`; LCDIF
under `imx-drm`, HDMI sink captured by its NanoKVM). This is plan #489, item `kr-armadillo-x2`. It
measures the open row of Q7 in [`open-questions.md`](open-questions.md): does the display recover
when the harness that holds a galcore acquire fence is killed with SIGKILL during a display run, and
does `drm-harness galcore-release --signal-id` from a second process unblock it without a reboot?
The procedure and the page shape follow the STM32MP257F-DK run of the same day,
[`kill-recovery-stm32mp257f-dk-2026-12-24.md`](kill-recovery-stm32mp257f-dk-2026-12-24.md). This is
the board where orphaned signal ids were first seen
([`in-fence-armadillo-x2-2026-12-22.md`](in-fence-armadillo-x2-2026-12-22.md): kill -9 and release by
id with no display). F1–F4 with one layer passed here on 2026-12-23
([`in-fence-armadillo-x2-2026-12-23.md`](in-fence-armadillo-x2-2026-12-23.md)), and F5 on 2026-12-24
([`readiness-latch-armadillo-x2-2026-12-24.md`](readiness-latch-armadillo-x2-2026-12-24.md)).

The runbook ([`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md) §7) says never to send
SIGKILL to a harness during a display run. This session is the exception the plan authorised, for
this session only. Every other safeguard was kept: no GPU job, no galcore debugfs read (this kernel
has no debugfs at all), no tunable or module change, only the id this session's holder printed was
released, and display-guard was run around the session.

Every result below was observed 2026-12-24 (board `date -u` 12:35:07Z to 12:37:10Z) unless tagged
otherwise. The board clock agreed with the task machine's UTC to within the few seconds of an ssh
round trip (12:33:47Z on the board, 12:33:53Z on the host, read one after the other), so no clock
offset applies. Times in the steps are board `date -u` and board `/proc/uptime` seconds, as the
evidence files print them.

This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts
toward none of them.
This is a non-milestone result: it is portability evidence only and says nothing about M1, M2 or M3.

FENCE-SOURCE galcore

`galcore` here is a Vivante user signal wrapped as a native fence. It is **not a producer** and
not a GPU job fence: the harness creates the fence, and the signal is set from the CPU (here by
`galcore-release` in a second process). Every result below is about how the kernel's atomic commit
path and LCDIF under `imx-drm` behave around an orphaned in-fence, not about GPU completion.

**One layer.** `imx-drm` has one plane per CRTC, so every display harness call of this session used
`--frame-layers 1`: frames A and B are each one full-screen 1920x1080 buffer on primary plane 35,
and B's buffer carries the `IN_FENCE_FD` (`fence_frame_layers scenario=fence-hold layers=1`,
`plan ... layers=1 assigned=1 planes=35` in every run). The results come from a different frame
shape than the two-layer STM32 run and are kept apart from it (inferred).

## Short result

| Verdict line | Result | Tag |
| --- | --- | --- |
| CRTC stuck after kill -9 | **yes**. Frame A stayed on screen. The killed harness could not finish exiting: it stayed in `D` state in `drm_release` → `drm_fb_release` → `flush_work` for the whole 48 s up to the release. B's nonblocking commit worker waited in `dma_fence_default_wait` under `drm_atomic_helper_wait_for_fences`, and the `rmfb` worker waited in `drm_atomic_helper_swap_state` behind it. A second commit from a fresh process blocked in `D` state in `drm_modeset_lock_all_ctx` (from the `GETPROPERTIES` ioctl). Nothing failed with an errno; no kernel line | observed 2026-12-24 |
| release by id | `galcore_release signal_id=97 result=set`, exit 0, from a second process, 48.3 s after the kill (uptime 6669.37 → 6717.68). The only id released was the one in the holder's own log, printed by `scripts/galcore-orphan-ids.sh --command` | observed 2026-12-24 |
| recovered after the release | **yes, at the kernel level, at once**: 3 s later the killed harness was gone, both workers were idle, and no task had a DRM frame in its stack. The blocked second commit went on, but **failed**: `VERDICT fence-hold FAIL not DRM master (Resource busy (os error 16))`. It had opened the card while the dying harness's file still held DRM master. The KVM then showed the kernel's fbcon console again | observed 2026-12-24 |
| display works again | **yes**: a third commit from a fresh process, started 13 s after the release with nothing else open, passed (`VERDICT fence-hold PASS no latch for 1000 ms, frame A kept on its planes`, exit 0, `master=yes`), and the KVM showed its frame B | observed 2026-12-24 |
| compositor | none on this image, before or after (OpenRC, no compositor process, no container; display-guard printed `no-systemd: units not managed` at stop and restore). So "weston comes back" does not apply here | observed 2026-12-24 |
| reboot needed | **no**. Same boot id at the start and the end. Not reflashed | observed 2026-12-24 |

KILL-RECOVERY stuck until released; release_by_id=ok reboot=no compositor=none-on-image

Recovered by: `drm-harness galcore-release --signal-id 97` (the holder's own id) from a second process, 48 s after the kill; no reboot, no reflash. The display was then driven again by a fresh process (third commit PASS).

```
KILL-RECOVERY armadillo-x2 source=galcore applies=yes (orphaned CPU-signalled in-fence, no timer ends it) observed 2026-12-24
KILL-RECOVERY armadillo-x2 stuck=yes (frame A kept, killed harness in D in drm_fb_release, second commit blocked in drm_modeset_lock_all_ctx) observed 2026-12-24
KILL-RECOVERY armadillo-x2 recovered=yes (by galcore-release --signal-id 97, all blocked tasks moved within 3 s) observed 2026-12-24
KILL-RECOVERY armadillo-x2 reboot_needed=no observed 2026-12-24
```

So, on this board, as on the STM32MP257F-DK: an orphaned galcore in-fence left by `kill -9` hangs
the CRTC's commit path and every modeset-lock user until the fence is signalled.
`galcore-release --signal-id` with the holder's own id unblocks it at once, with no reboot. A
client that opened the card while the dead harness still held master does not become master and
has to be restarted (observed 2026-12-24, one run; see "What is not separated").

## Evidence

Evidence directory:
[`kill-recovery-armadillo-x2-2026-12-24/`](kill-recovery-armadillo-x2-2026-12-24/). Raw outputs were
passed through `scripts/redact-board-log.sh` (it changed nothing in them). The board's work
directory is shown as `<dir>` and the display-guard state file as `/tmp/<state>`.

| File | What |
| --- | --- |
| `build.txt` | commit, build command, toolchain, size, sha256 on host and board |
| `environment.txt` | kernel, boot id, DRM cards and drivers, connectors, `/dev/galcore`, debugfs (absent), `CONFIG_SYNC_FILE`, display processes and device holders (none), containers (none), `lsmod`, galcore and DRM `dmesg` lines |
| `fence-source-check.txt`, `fence-caps.txt` | preflight `fence-source-check --fence-source galcore` and `fence-caps --device /dev/dri/card1` |
| `x2-display-state.txt` | `x2-display-state.sh` snapshots before and after (`compare`: `SAME`) |
| `step1-stop.txt` | `display-guard.sh stop` and the device holders afterwards |
| `kill-run.sh` | the board-side helper: held commit, kill, `/proc` captures, second commit |
| `run.log` | the helper's timeline (`/proc/uptime`) |
| `holder.log`, `holder-in-hold.txt` | the held commit's log, and its state, stack and fds in the hold |
| `kill-0.5s.txt`, `kill-2.5s.txt` | the killed pid's state, wchan and stack, and every `D`-state task, 0.5 s and 2.5 s after the kill |
| `second-20s.txt`, `second.log` | the second commit 20 s after its start (state, stack, fds; the killed pid; `D`-state tasks), and its log |
| `drm-tasks-before-release.txt` | every task with a DRM frame in its stack just before the release (including the `rmfb` worker), `dmesg` line count |
| `orphan-release.txt` | the host run of `galcore-orphan-ids.sh --command` on `holder.log` and the holder's `galcore_fence` record |
| `step4-release.txt` | `galcore-release` from a second process; the blocked tasks 3 s later; `second.log` |
| `third-run.txt`, `third.log` | the third commit from a fresh process (exit status and log) |
| `step5-restore.txt`, `orphan-check.txt` | `display-guard.sh restore`; release-by-id check of the session's ids afterwards |
| `end-state.txt`, `board-tmp-before.txt`, `board-tmp-after.txt` | end state (§8 of the runbook) and `ls -a /tmp` before and after |
| `kvm/` | four KVM stills, metadata stripped (`scripts/strip-photo-meta.py --check`: `CLEAN`) |

## Build and board

- Commit built: `e670d3536488` (tip of `main` when this item started). Built with
  `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (toolchain
  `active`, rustc 1.100.1, `rust-lld`): aarch64 musl, static, 2377288 bytes, sha256
  `74e0104f59ace4cf374839944c05a7f37cd0f8acfd30a374c7539f2542681cf8`, the same on the board. No code
  was changed. (The script needs bash; it was run with `bash`, see `build.txt`.)
- Armadillo Base OS on Alpine 3.24.1 (OpenRC), kernel `6.12.105-0-at`, up about 1.8 h at the start.
  The boot id differs from the one of the 2026-12-24 readiness-latch session, so the board had been
  rebooted since; this session did not reboot it (same boot id at its start and its end).
- DRM: `card0` is `galcore` (DRM name `vivante`), `card1` is `imx-drm`. `card1-HDMI-A-1
  status=connected enabled 1920x1080`, `LVDS-1` disconnected. `/dev/galcore` `crw------- root root`;
  run as root over ssh. `CONFIG_SYNC_FILE=y`. `# CONFIG_DEBUG_FS is not set`: there is no debugfs on
  this kernel, so no `dri/1/state` can be read. The CRTC was judged from `/proc` and from second and
  third commits, as the plan allows.
- Fence caps (`card1`): planes 32 and 35 `IN_FENCE_FD yes`; CRTCs 34 and 37 `OUT_FENCE_PTR yes`.
  The HDMI output is CRTC 37, primary plane 35.
- Display: no compositor, no GL client, no container and no holder of `/dev/galcore` or `/dev/dri/*`
  before the session. The screen showed the kernel's fbcon console. The harness and
  `galcore-release` were the only galcore clients throughout.

### Preflight (read from source, then observed 2026-12-24)

- (a) `fence-hold` with `--fence-source galcore` logs `galcore_fence point=1 signal_id=<id>` when it
  makes the fence, before B's commit (`GalcoreSource::create` logs the record before it hands the
  fence out, `fence_source.rs`; `hold` calls `new_fence` before `commit_fenced`, `fences.rs`). It then
  prints `step label=fence-hold-start` and waits `--hold-ms` in its event loop (`collect`) (read from
  source). Observed: the log had the record and the step line 0.12 s after the start.
- (b) The case applies on `Nxp6_4_11` (read from source): the module docs of `fence_source.rs` and
  `GalcoreSource` say the source is **not crash-safe**: closing `/dev/galcore` does not signal an
  unset fence, no timer ends one, so a killed holder leaves orphaned fences until `galcore-release`
  sets their ids. Nothing there depends on the ABI. On this board the orphaned ids were observed on
  2026-12-22 (no display).
- (c) Both recovery entry points exist on this commit: `drm-harness galcore-release --signal-id`
  (`main.rs`, `parse_galcore_release`; `run_galcore_release` in `fence_source.rs`) and
  `scripts/galcore-orphan-ids.sh` (read from source).
- (d) On the board: `FENCE-SOURCE galcore reason=opened`, `GALCORE-SOURCE abi=nxp-6.4.11
  version=6.4.11 build=1190909 hw_type=2 release_ms=0.030`, `fence_source_check source=galcore held=0
  result=opened`, exit 0 (CPU set-to-readable, not a GPU time). `fence-caps` exit 0 (above).
- (e) The pid: the scenario prints none. The helper took `$!` of the `setsid` background start and
  read `/proc/<pid>/comm` at once; that first read gave `setsid` (it raced `setsid`'s exec of the
  harness). The hold-time read (`holder-in-hold.txt`) and the read just before the kill gave
  `drm-harness`; the helper sends no kill unless the comm is `drm-harness`. In the hold the process
  was in `S` state in `do_sys_poll` (its event loop, not in an ioctl).

The case applies, so no `KILL-RECOVERY BLOCKED` line.

## Steps (board clock, observed 2026-12-24)

1. **12:35:16 stop.** `sh display-guard.sh stop /tmp/<state>` printed `DISPLAY-GUARD no-systemd:
   units not managed` (exit 0, empty state file). Nothing held `card1` or `/dev/galcore`. KVM before:
   the fbcon console (not committed: it shows the boot log).
2. **12:35:17 hold** (uptime 6658.89). `sh kill-run.sh <dir> 60000 30000`, started detached. It ran
   in the background with `setsid`, logging to `<dir>/holder.log`:

   ```
   ./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
     --fence-source galcore --frame-layers 1 --hold-ms 60000 fence-hold
   ```

   `session ... driver=imx-drm master=yes`, frame A committed on plane 35, then
   `galcore_fence point=1 signal_id=97`, `commit step=fence-hold-b submission=2 fenced=yes
   planes=35` and `step label=fence-hold-start` (uptime 6659.01). Holder pid 3178. KVM: **frame A**,
   red over green (`kvm/1-hold-frame-a.jpg`).
3. **12:35:27 kill** (uptime 6669.37, 10.4 s into the 60 s hold, on the `go` file). `kill -9 3178`
   (that pid only, comm checked), `kill_rc=0`. 0.5 s and 2.5 s later `/proc/3178` was **still
   there**, in state `D` with `wchan=__flush_work`. Its fd table was already empty. The stack is
   `do_exit` → `task_work_run` → `__fput` → `drm_release` → `drm_file_free` → `drm_fb_release` →
   `flush_work`. B's commit worker (`kworker/u16:3+events_unbound`, `D`) was in
   `dma_fence_default_wait` ← `dma_fence_wait_timeout` ← `drm_atomic_helper_wait_for_fences` ←
   `commit_tail` ← `commit_work`. The holder's last log line is still `step label=fence-hold-start`
   (no `fence_cleanup`). KVM after the kill: still **frame A** (`kvm/2-after-kill-frame-a.jpg`).
4. **12:35:30 second commit** (uptime 6672.77). From a fresh process, in the background under
   `setsid timeout 300`: `./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile
   generic --fence-source galcore --frame-layers 1 --hold-ms 1000 fence-hold` (one-layer, its own
   fence; its frame A commit is the plain commit under test). 20 s later it was in state `D` in
   `drm_modeset_lock_all_ctx` ← `drm_mode_obj_get_properties_ioctl`. Its log ended at the
   `GALCORE-SOURCE` line, before any plane or connector line: it was **blocked**, with no error and
   no errno (`second-20s.txt`). It was left blocked to see whether the release would free it.
   Busybox `timeout` keeps the command in its own pid, so pid 6630 is the harness itself.
   (The file's labels `second-timeout` and `second-harness pid=0 gone` come from the helper's guess
   that it would be a child.)
5. **12:36:04 before the release** (`drm-tasks-before-release.txt`). Four tasks had a DRM frame in
   their stack: the killed harness (`D`, `__flush_work`), the commit worker (`D`,
   `dma_fence_default_wait`), the second commit (`D`, `drm_modeset_lock_all_ctx`), and the `rmfb`
   worker `kworker/3:3+events` (`S`) in `drm_atomic_helper_swap_state` ← `drm_atomic_helper_commit` ←
   `drm_framebuffer_remove` ← `drm_mode_rmfb_work_fn`. That is the chain of the STM32 run: closing
   the dead file removes its framebuffers through the `rmfb` worker and waits for it. That worker's
   commit waits for B's commit and holds the modeset locks meanwhile. That it holds them is inferred
   from the second commit waiting on them. Kernel log: 424 lines, no new line. KVM: still **frame
   A** (`kvm/3-stuck-second-blocked-frame-a.jpg`).
6. **12:36:15 release** (uptime 6717.68). On the host, `sh scripts/galcore-orphan-ids.sh --command
   holder.log` (the holder's log copied from the board) printed `drm-harness galcore-release
   --signal-id 97` (rc 0). Run on the board from a new process:

   ```
   galcore_release signal_id=97 result=set
   exit=0
   ```

7. **12:36:18, 3 s after the release** (`step4-release.txt`): the killed harness 3178 was **gone**.
   The commit worker 49 and the `rmfb` worker 61 were idle (`I`, `worker_thread`). The second commit
   6630 was gone, and no task had a DRM frame in its stack. No new kernel line. The second
   commit's log, after the unblock:

   ```
   session scenario=fence-hold source=master device=/dev/dri/card1 driver=imx-drm master=no profile=generic producers=local
   error scenario=fence-hold message="not DRM master (Resource busy (os error 16)); stop the compositor that owns the device, or use another source"
   VERDICT fence-hold FAIL not DRM master (Resource busy (os error 16)); stop the compositor that owns the device, or use another source
   fence_cleanup signalled_to=0 result=ok
   ```

   It had opened `card1` while the dead harness's file was still open and master, so it did not
   become master. This is the same ordering effect as the weston of the STM32 run. Its exit status
   was not captured. KVM: the **fbcon console** (second still of the pair; the first still returned
   frame A). That `imx-drm`'s fbdev emulation took the output back when the last DRM file closed is
   inferred; the STM32 board has no fbdev emulation and showed a dark screen there.
8. **12:36:31 third commit.** From a fresh process, with no other DRM client:
   `./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic --fence-source
   galcore --frame-layers 1 --hold-ms 1000 --hold-after-signal-ms 15000 fence-hold` (under `timeout
   120`). `master=yes`, `galcore_fence point=1 signal_id=103`, `fence_hold hold_ms=1000
   b_latched_in_hold=false a_released_in_hold=false b_dropped=false b_presented_after_signal=true`,
   `VERDICT fence-hold PASS no latch for 1000 ms, frame A kept on its planes`, `fence_cleanup
   signalled_to=1 result=ok`, exit 0. KVM during its 15 s after the signal: **frame B**, blue over
   yellow (`kvm/4-third-commit-frame-b.jpg`).
9. **12:36:57 restore and orphan check.** `display-guard.sh restore /tmp/<state>` printed
   `DISPLAY-GUARD no-systemd: units not managed` (exit 0). No compositor and no `drm-harness`
   process. `drm-harness galcore-release --signal-id 97 --signal-id 103` answered
   `result=failed step=signal status=-19` for both (exit 1). As on 2026-12-23, `-19` means the id is
   no longer in the driver's signal table, so no fence of the session was left pending. The ids in
   between, 98 to 102, were not in any of the session's `galcore_fence` records and were not
   touched.
10. **12:37:10 end state** (`end-state.txt`), see below. KVM: the fbcon console again (second still
    of the pair; the first still returned frame B).

## KVM stills (screen observation)

The KVM's first screenshot after a change often returned the previous picture, as on the STM32 and
in the readiness-latch session. So each still was taken as a pair, and the still kept is the second
of its pair. Stills 1 to 3 are byte-identical (the same static frame A). One cannot tell from the
bytes alone that the KVM did not serve a cached frame. The change to fbcon came at the first pair
after the release, and frame B at the pair after the third commit. The stuck verdict rests on
`/proc` and the blocked second commit, not on these stills.

| When | KVM showed | File | Tag |
| --- | --- | --- | --- |
| before the stop | the fbcon console | not committed (boot log) | observed 2026-12-24 |
| in the hold, before the kill | **frame A**, red over green | [`kvm/1-hold-frame-a.jpg`](kill-recovery-armadillo-x2-2026-12-24/kvm/1-hold-frame-a.jpg) | observed 2026-12-24 |
| after the kill | **frame A** | [`kvm/2-after-kill-frame-a.jpg`](kill-recovery-armadillo-x2-2026-12-24/kvm/2-after-kill-frame-a.jpg) | observed 2026-12-24 |
| stuck, second commit blocked | **frame A** | [`kvm/3-stuck-second-blocked-frame-a.jpg`](kill-recovery-armadillo-x2-2026-12-24/kvm/3-stuck-second-blocked-frame-a.jpg) | observed 2026-12-24 |
| after the release | the fbcon console | not committed (boot log) | observed 2026-12-24 |
| third commit, after its own signal | **frame B**, blue over yellow | [`kvm/4-third-commit-frame-b.jpg`](kill-recovery-armadillo-x2-2026-12-24/kvm/4-third-commit-frame-b.jpg) | observed 2026-12-24 |
| end state | the fbcon console | not committed (boot log) | observed 2026-12-24 |

The held commit's frame B (whether the released commit reached the screen) was never photographed.
The committed stills carry no text and nothing that identifies the board.

## What is not separated

- **Whether the held commit's frame B itself reached the screen after the release.** That it
  latched is inferred: the commit worker left `drm_atomic_helper_wait_for_fences` and went idle, and
  the `rmfb` commit and the dead file's close, which waited on it, then finished. It was not
  photographed and not read from a flip event (its owner was dead).
- **Which lock the second commit waited on, exactly.** Its stack shows `drm_modeset_lock_all_ctx`
  in `GETPROPERTIES`. That the `rmfb` worker held the locks while it waited in `swap_state` is
  inferred from the stacks, not read from lockdep (no lockdep, no debugfs here).
- **The second commit's failure came from this test's ordering.** It was started before the release
  and opened the card while the dead harness was still master. Whether a client that opens the card
  only after the release becomes master by itself was shown once, by the third commit
  (`master=yes`, PASS). Whether a nonblocking commit from a fresh process would return `EBUSY`
  instead of blocking was not measured: this probe blocked before any commit.
- **How long the hang would last without a release:** not measured beyond the 48 s observed. On the
  reading of the stacks (an untimed `dma_fence_default_wait` in the commit worker) it lasts until
  the fence is signalled or the board reboots (inferred).
- **A compositor's recovery:** not measured; this image runs none (OpenRC, no compositor process,
  no container). The runbook's "release first, then restart the compositor" could not be exercised
  beyond display-guard's `no-systemd` stop and restore.
- **Plane state from the kernel:** not measured. `CONFIG_DEBUG_FS` is off, so no `dri/1/state`.
- **A GPU-signalled galcore fence, other ids, other boards and other kernels:** not measured. One
  run, one id, one board, kernel `6.12.105-0-at`.

## Tags used

- **observed 2026-12-24**: read from board output, `/proc`, a harness log or a KVM still on that
  (real UTC) day.
- **screen observation**: what the KVM showed, a subset of observed.
- **read from source** / **inferred** / **not measured**: as in the design note, marked where used.

## End state (observed 2026-12-24)

- **Display stack as found**: no compositor before and none after (none exists on this image, so
  the plan's "weston active" is not applicable). display-guard printed `no-systemd: units not
  managed` at stop and restore. `x2-display-state.sh compare` of the snapshots before and after
  printed `SAME`. The KVM shows the fbcon console, as before.
- **No session process left**: no `drm-harness` process, no holder of `/dev/galcore` or `/dev/dri/*`,
  no task in `D` state. No galcore fence of the session pending (ids 97 and 103 answer `-19`).
  `card1-HDMI-A-1` `connected` `enabled` 1920x1080.
- **What recovered it**: the CRTC hang was cleared by `galcore-release --signal-id 97` (the holder's
  own id) from a second process. A fresh process then drove the display again (third commit PASS).
  **No reboot** (same boot id `2cfe2265-...` at the start and the end), no reflash, no SIGTERM to
  leftovers needed.
- The work directory and the display-guard state file under `/tmp` were removed. The `ls -a /tmp`
  listing afterwards equals the one before (`board-tmp-before.txt`, `board-tmp-after.txt`; the
  directory `yakogl-kexec` that was there before was not touched).
- No new kernel line (424 lines at the start and at the end). `lsmod` names hash `9a8acd4fe8685eeb`
  before and after. No tunable, udev, seat, DRM, boot loader or U-Boot environment change, no
  galcore debugfs read, nothing persisted, no package installed. The console was leased but not
  used (nothing was sent to it).
