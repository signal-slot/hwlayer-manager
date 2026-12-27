# Q7 comparison: `kill -9` during a panthor fence hold on the NanoPC-T6, observed 2026-12-24

One board session on the first NanoPC-T6 (RK3588 VOP2, Mali-G610 driven by panthor, HDMI sink
captured by its NanoKVM). This is plan #486, item `kr-nanopc-t6`: the kernel-sourced comparison
for open question Q7 ([`open-questions.md`](open-questions.md)), "does the display recover when
the harness holding an acquire fence is killed with SIGKILL in the middle of a display run?".
The main Q7 measurement is the galcore one on the STM32MP257F-DK, an item of its own. Every
result below was observed 2026-12-24 (board `date -u`, about 06:41Z to 06:48Z) unless it is
tagged otherwise.

This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts
toward none of them.

**Short result.** The case applies to panthor, but only partly. A SIGKILLed holder **does**
leave the CRTC stuck: frame A stays on screen and a second commit from a fresh process blocks.
The kill does not end the fence. The dying harness hangs in the card file's release
(`drm_fb_release` → `flush_work`), so its panthor file is never closed and the group is never
destroyed. The stuck state ends **by itself** when panthor's own job timer ends the waiting job,
5.17 to 5.20 s after the fenced commit whatever the kill time (three runs). After that the
killed process exits, fbcon is restored, and the blocked second commit latches within about
40 ms. No reboot and no intervention were needed. There is no orphan left to release, and there
is no panthor equivalent of `galcore-release --signal-id`, so the Q7 release step has nothing to
act on here (it does not apply).

Evidence directory:
[`kill-recovery-nanopc-t6-2026-12-24/`](kill-recovery-nanopc-t6-2026-12-24/) (raw outputs,
redacted with `scripts/redact-board-log.sh`; the board's work directory is shown as `<dir>`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, `vop2/summary`, `getty@tty1`, display units, `lsmod` hash, harness md5, panthor `dmesg` before the session, DRM clients |
| `fence-caps.txt` | `drm-harness fence-caps` |
| `fence-hold-baseline.txt` | preflight short run: `fence-hold --fence-source panthor --hold-ms 3000`, not killed, under `display-guard.sh run --drm-master` |
| `kill-run.sh` | board-side helper used for the kill runs (written for this item, not a repository script) |
| `kill1.*`, `kill2.*`, `kill3.*` | the three kill runs: `.log` (helper timeline, uptime-stamped), `.txt` (harness output up to the kill), `-second.txt` (second commit after the run), `-fd.txt` (harness fds just before the kill), `-stack.txt` (kernel stack of the killed harness 200 ms after the kill), `-state.txt` (DRM debugfs state polls), `kill3-second-during.txt` (second commit started right after the kill) |
| `livecheck.txt` | a normal `two-planes --seconds 10` run (no kill), used to check the KVM |
| `dmesg-session.txt` | panthor and DRM `dmesg` lines of this session, plus the two console markers (read only) |
| `after.txt` | display state, `getty@tty1`, `lsmod` hash, `drm-harness` processes after the session |
| `kvm/` | six KVM stills (see "KVM stills") |

## Build and board

- Commit built: `b5f2add8160c` (tip of `main` when this item started). Built with
  `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task
  machine: aarch64 musl, statically linked. The board binary's md5 matched the built one.
  `tools/drm-harness` was not changed.
- Kernel `6.18.55-current-rockchip64` (Armbian), the same as the 2026-12-23 session. Up about
  10.9 h at the start; the board had been rebooted since 2026-12-23 (by someone else; the uptime
  is lower). Not rebooted by this session.
- DRM: `card0` driver `rockchip-drm`, `card1` and `renderD128` driver `panthor`.
  `card0-HDMI-A-1 connected enabled`, `card0-HDMI-A-2 disconnected`. Before the session
  `vop2/summary` showed `Video Port0: ACTIVE`, HDMI-A-1, `1920x1080p60`, one XR24 plane (fbcon).
- Fence caps: planes 33 to 75 `IN_FENCE_FD yes`; CRTCs 81, 82 `OUT_FENCE_PTR yes`. A and B use
  planes 57 and 63.
- No display server: every `display-guard.sh` stop and restore printed `DISPLAY-GUARD none`.
  `getty@tty1.service` was `active` before and after. No other DRM or GPU client was open at the
  start (empty `clients` lists in debugfs); the last console lines of another project's GPU runs
  were about one hour old.
- The `lsmod` hash differs from the 2026-12-23 page (the board was rebooted since); it was the
  same before and after this session (101 lines).

## Preflight (0)

| Question | Answer | Tag |
| --- | --- | --- |
| What holds the fence? | A GPU job the harness submits on panthor queue 0 that waits (`SYNC_WAIT64`) for a value in a buffer of its own; the harness's release job (queue 1) sets the value. The fence handed to the plane is the job's `finished` fence exported as a `sync_file` (`PanthorDevice` in `tools/drm-harness/src/fence_source.rs`) | read from source |
| Does the kernel end that fence by itself? | Yes, two ways read from source: (a) the last close of the panthor file runs `panthor_postclose` → group destroy → the waiting job's fence ends with `-ECANCELED` ([`panthor-teardown-source.md`](panthor-teardown-source.md) §2); (b) panthor's job timer ends a waiting job with an error after about 5 s (`PANTHOR_JOB_TIMEOUT_MS = 5000` in the harness; the 2026-12-23 page's `kvm3` paused hold) | read from source; (b) also observed 2026-12-23 |
| So can anything be orphaned? | Not past panthor's job timer. Whether the **kill** ends the fence (way a) was the open point. It does not: see "Why the kill does not end the fence" | observed 2026-12-24 |
| Can the harness hold a commit and be killed mid-hold? | Yes. `fence-hold` prints `step label=fence-hold-start` right after the fenced commit and then waits `--hold-ms` (capped at 4000 for panthor; 4000 used here). It does not print its pid in this scenario; the helper took the pid with `pidof` and sent `kill -9` after the label. SIGKILL cannot be caught, so the harness's own cleanup never runs | read from source; observed 2026-12-24 |
| Short run | `fence-hold-baseline.txt`: `VERDICT fence-hold PASS no latch for 3000 ms, frame A kept on its planes`, `fence_cleanup signalled_to=1 result=ok`, exit 0 | observed 2026-12-24 |

Decision: **the case applies** (a kill-during-hold can be run cleanly with the unchanged harness,
and it does leave a stuck window). No harness change is needed (not HARNESS-CHANGE-NEEDED). The
"release orphaned ids from a second process" step does not apply to panthor: nothing is left
orphaned once the job timer fires, and panthor has no by-id release from another process.

## Procedure (1)

`kill-run.sh <dir> <name> 4000 <K>`, run detached on the board:

1. reads the debugfs plane state, then starts `display-guard.sh run --drm-master <state> --
   drm-harness fence-hold --fence-source panthor --hold-ms 4000`;
2. waits for `label=fence-hold-start`, then for a go-file or `K` ms, saves the harness's fd list
   and sends `kill -9` to the `drm-harness` pid;
3. 200 ms later saves the killed process's state, `wchan` and kernel stack; polls the debugfs state
   every ~20 ms (300 reads) and whether the harness is still alive every 10 ms;
4. with `SECOND_DURING=1` (run 3) starts a second commit right after the kill: a fresh process,
   `timeout 20 display-guard.sh run --drm-master ... drm-harness two-planes --seconds 1`;
5. after all that runs one more such second commit, and reads the state again.

| Run | Kill after the fenced commit | Second commit during the stuck window |
| --- | --- | --- |
| `kill1` | 1.05 s (go-file after a KVM screenshot) | no |
| `kill2` | 0.35 s | no |
| `kill3` | 0.35 s | yes, started 10 ms after the kill |

The hold was 4000 ms in every run, within the panthor limit. No hold above 4000 ms was run.

## Results

Times are board uptime in seconds (`/proc/uptime`, from the `.log` files); the fenced commit time
is the harness's `fence-hold-start` `t_ns` (CLOCK_MONOTONIC; the two clocks agreed within the
10 ms polling here, an approximation). All observed 2026-12-24.

| Run | Fenced commit | `kill -9` | Killed harness gone / fbcon back on plane 33 | Commit to recovery | Kill to recovery | panthor `job timeout` line for the killed pid |
| --- | --- | --- | --- | --- | --- | --- |
| `kill1` | 39183.841 | 39184.89 | 39189.04 to 39189.07 / 39189.04 | 5.20 s | 4.15 s | 39190.561 (commit + 6.72 s) |
| `kill2` | 39243.755 | 39244.10 | 39248.94 / 39248.93 | 5.18 s | 4.84 s | 39250.467 (commit + 6.71 s) |
| `kill3` | 39295.986 | 39296.33 | 39301.16 / 39302.25 (the second commit held the planes until then) | 5.17 s | 4.83 s | 39302.693 (commit + 6.71 s) |

Recovery follows the **fenced commit** (5.17 to 5.20 s after it), not the kill (kills 0.35 s and
1.05 s after the commit). That is panthor's 5 s job timer ending the waiting job (inferred from
the timing and from the `job timeout` lines naming the killed pids; the lines were printed about
1.5 s after the display recovered, and why they come later was not read through).

### Is the CRTC stuck? (observed 2026-12-24)

| Check | Result |
| --- | --- |
| Killed harness | stays alive in state `D`, `wchan=__flush_work`, stack `drm_fb_release` → `drm_file_free` → `drm_release` → `__fput` → `task_work_run` → `do_exit` (`kill2-stack.txt`, `kill3-stack.txt`), until the recovery time above |
| Second commit, fresh process, started 10 ms after the kill (`kill3-second-during.txt`) | **blocks, does not fail**: started 39296.34, its frame was on planes 57 and 63 at 39301.20 (40 ms after the killed harness was gone), `commit ... commit_us=2471`, `VERDICT two-planes PASS`, exit 0 at 39302.25 (5.91 s in all, of which `--seconds 1` was its own hold) |
| Debugfs state reads | block too: the first poll after the kill printed at once, the next one only at the recovery time (`kill2-state.txt`, `kill3-state.txt`; in `kill1.log` the poll loop itself stalled 4.1 s) |
| Software plane state right after the kill | planes 57 and 63 already `fb=0` (the dying process's framebuffer removal had updated the state; its commit was what waited) |
| KVM | frame A (red over green) after the kill, in `kill2` and `kill3` (stills below) |
| `display-guard` restore | nothing to restore (`DISPLAY-GUARD none`); the guard returned 137 (the harness was killed) once the harness was gone |

### Does it recover, and how? (observed 2026-12-24)

- Yes, by itself, in all three runs, without a reboot, a module reload, a second process
  releasing anything, or any other intervention.
- After the recovery fbcon is back on plane 33 (`fb=90 allocated by [fbcon]`); in `kill3` the
  blocked second commit first latched its frame and fbcon came back when it ended.
- The later second commit of each run (`kill*-second.txt`) passed at once:
  `VERDICT two-planes PASS`, `commit_us` 10121 / 15294 / 16135.
- Not measured: whether frame B ever reached the screen between the fence's end and the plane
  removal (debugfs was blocked over that instant and the KVM cannot resolve it).
- With which error the fence ended (`-ETIMEDOUT` expected for a timed-out group): not measured;
  nothing was left alive to read it.

### Why the kill does not end the fence

Observed 2026-12-24: the killed harness's fds were `3 -> /dev/dri/renderD128` (panthor) and
`4 -> /dev/dri/card0` (`kill2-fd.txt`, `kill3-fd.txt`), and 200 ms after the kill it was blocked
in the **card** file's `drm_fb_release`, which waits (`flush_work`) for the framebuffer removal
commit; that commit waits behind the fenced commit, which waits on the panthor fence. The panthor
group was still alive afterwards (its job timed out, as the `job timeout` lines show), so the
render file's `postclose`, which would have destroyed the group and ended the fence with
`-ECANCELED`, had not run. So the card release ran first and the render release could not run
before the fence ended: a wait cycle that only panthor's job timer breaks. The order of the
deferred file releases at exit is a kernel detail that was not read here (inferred). A holder
whose fence has no kernel timer would stay in this state: this is the panthor side of Q7's
galcore question.

## KVM stills (screen observation)

| Still | Taken | Shows | Tag |
| --- | --- | --- | --- |
| [`kvm/before-console.jpg`](kill-recovery-nanopc-t6-2026-12-24/kvm/before-console.jpg) | before the session | the text console | observed 2026-12-24 |
| [`kvm/kill2-after-kill-frame-a.jpg`](kill-recovery-nanopc-t6-2026-12-24/kvm/kill2-after-kill-frame-a.jpg) | `kill2`, between uptime 39244.13 and 39246.20 (after the kill at 39244.10, before recovery at 39248.93) | **frame A**, red over green | observed 2026-12-24 |
| [`kvm/kill3-after-kill-frame-a.jpg`](kill-recovery-nanopc-t6-2026-12-24/kvm/kill3-after-kill-frame-a.jpg) | `kill3`, after uptime 39296.78 and before 39302.14 (kill 39296.33, recovery 39301.16) | **frame A** | observed 2026-12-24 |
| [`kvm/kill3-after-recovery-still-frame-a.jpg`](kill-recovery-nanopc-t6-2026-12-24/kvm/kill3-after-recovery-still-frame-a.jpg) | about uptime 39337, 35 s after recovery, while debugfs and `vop2/summary` showed only the fbcon plane | still frame A (see the limit below) | observed 2026-12-24 |
| [`kvm/livecheck-after-exit-still-two-planes.jpg`](kill-recovery-nanopc-t6-2026-12-24/kvm/livecheck-after-exit-still-two-planes.jpg) | about uptime 39425, 26 s after a normal (not killed) `two-planes` run had exited | still the `two-planes` picture | observed 2026-12-24 |
| [`kvm/end-console.jpg`](kill-recovery-nanopc-t6-2026-12-24/kvm/end-console.jpg) | end of the session | the text console with the three `job timeout` lines and the first marker | observed 2026-12-24 |

Limits of these stills:

- **After any harness exit, killed or not, the KVM kept showing the harness's last picture**
  while debugfs showed fbcon back on plane 33. It changed to the console only after new console
  output (a `/dev/kmsg` marker line written at 39348.7, and again at 39437.2), and the newest line
  appeared one still later. During the 10 s `livecheck` run itself the stills showed the console,
  not the run's picture. So the KVM picture lags, and this page does not use the KVM to time the
  recovery; debugfs and the second commit do. Whether the lag is in the KVM capture or in the
  board not scanning out the restored fbcon until fbcon redraws was not measured. It matters for
  every KVM-based "display came back" verdict, including the other Q7 items.
- That frame A was on screen after the kill is consistent with debugfs (A's framebuffers on
  planes 57 and 63 during the hold) and with the 2026-12-19 F1 still; with the lag above it is a
  screen observation, not a timing.
- The console stills carry kernel log text of this board (job timeout lines with pids, other
  projects' run labels); nothing that identifies the board or a host. JPEG metadata removed with
  `scripts/strip-photo-meta.py`; `--check` reports `CLEAN` for all six.

## dmesg (read only)

`dmesg-session.txt`:

```
[39190.561144] panthor fb000000.gpu: [drm] job timeout: pid=1018219, comm=drm-harness, seqno=1
[39250.467373] panthor fb000000.gpu: [drm] job timeout: pid=1024054, comm=drm-harness, seqno=1
[39302.693374] panthor fb000000.gpu: [drm] job timeout: pid=1028162, comm=drm-harness, seqno=1
[39348.721786] kr-q7-marker 39347.11
[39437.197780] kr-q7-marker2 39435.58
```

One `job timeout` per kill run, each naming the killed harness. No GPU fault, reset or DRM error
line. The baseline and the second commits wrote nothing. The two markers were written by this
session to test the KVM (above).

## Verdict lines

```
KILL-RECOVERY recovered reboot=no (by itself, panthor job timer, 5.17-5.20 s after the fenced commit; no release step) observed 2026-12-24
KILL-RECOVERY nanopc-t6 source=panthor applies=yes (partly: stuck window bounded by panthor's job timer; no orphan, release-by-id step not applicable) observed 2026-12-24
KILL-RECOVERY nanopc-t6 stuck=yes (frame A kept, second commit blocked, killed harness in D in drm_fb_release) observed 2026-12-24
KILL-RECOVERY nanopc-t6 recovered=yes (by itself, panthor job timer; no release step) observed 2026-12-24
KILL-RECOVERY nanopc-t6 time_to_recovery=5.17-5.20 s after the fenced commit, 4.15-4.84 s after the kill (3 runs) observed 2026-12-24
KILL-RECOVERY nanopc-t6 reboot_needed=no observed 2026-12-24
```

These are lines of this page, not output of a harness verdict; the harness has no kill-recovery
scenario.

## Tags used

- **observed 2026-12-24**: read from the board output, the helper's log, debugfs, `/proc` or a KVM
  still on that day.
- **screen observation**: what the KVM showed, a subset of observed (see its limits).
- **read from source** / **inferred**: marked where used.

## Not measured

- Whether frame B was scanned out between the fence's end and the plane removal.
- The error the fence ended with.
- Why the `job timeout` line comes about 1.5 s after the display recovered.
- Whether the post-exit KVM lag is the KVM or the board (see "KVM stills").
- The case with a holder that keeps its card file open (for example a compositor that is not
  killed while its fence producer is): not part of this item.
- Console and power were not leased and not needed.

## Leaving the board as found

- `display-guard.sh` stopped nothing (`DISPLAY-GUARD none` on every stop and restore), so there
  was nothing to restore; `getty@tty1.service` `active` at the end (`after.txt`).
- After the session: `card0-HDMI-A-1` `connected` `enabled`; `vop2/summary` `Video Port0:
  ACTIVE`, HDMI-A-1, `1920x1080p60`, one XR24 plane (fbcon); the KVM showed the text console.
- `lsmod` hash and line count (101) the same before and after; no module loaded or unloaded. No
  tunable, udev, seat or DRM configuration written; no package installed; not reflashed; not
  rebooted.
- No `drm-harness` process left. The work directory under `/tmp` and the (empty) display-guard
  state files listed in `after.txt` were removed afterwards; the `/tmp` listing then had the same
  three entries as at the start. The only lasting trace is the five `dmesg` lines above.
