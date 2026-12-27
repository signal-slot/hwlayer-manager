# Q7 comparison: `kill -9` during a kbase-kcpu fence hold on the OK3572-C, observed 2026-12-24

This page records one board session on the Forlinx OK3572-C (RK3572 VOP2, Arm Mali driven by the
vendor kbase driver, HDMI captured by its NanoKVM). It is plan #486, item `kr-ok3572-c`: the
comparison for open question Q7 ([`open-questions.md`](open-questions.md)) on a board whose fence
comes from the kernel. Q7 asks: "does the display recover when the harness holding an acquire
fence is killed with SIGKILL in the middle of a display run?". The main Q7 measurement is the
galcore one on the STM32MP257F-DK, an item of its own. Every result below was observed 2026-12-24
(board `date -u`, 07:10Z to 07:17Z) unless it is tagged otherwise.

This page is **portability evidence only**. It says nothing about M1, M2 or M3: nothing here is
evidence for them, and it counts toward none of them.

**What the fence is.** The fence is the same one as on
[`readiness-latch-ok3572-c-2026-12-23.md`](readiness-latch-ok3572-c-2026-12-23.md) and
[`kbase-kcpu-fences-ok3572-c-2026-12-21.md`](kbase-kcpu-fences-ok3572-c-2026-12-21.md). It is a
kernel `dma_fence` of a kbase KCPU queue `FENCE_SIGNAL`. A `FENCE_WAIT` on a `sw_sync` gate that
the harness signals keeps it pending ([`kbase-kcpu-fence-design.md`](kbase-kcpu-fence-design.md)
§0, read from source). It is not a GPU job fence, and no GPU work takes part.

## Short result

All of the following was observed 2026-12-24.

- **The case applies to kbase-kcpu.** The unchanged harness can hold a commit and be killed
  cleanly. A SIGKILLed holder **does** leave the CRTC stuck:
  - frame A stays on the HDMI planes;
  - the killed harness hangs in D state in the card file's release (`drm_fb_release` →
    `flush_work`);
  - a second commit from a fresh process blocks in its connector probe (`drm_mode_getconnector` →
    `drm_modeset_lock`);
  - debugfs `state` reads block too.
- **The kill does not end the fence.** The dying process releases its card file first and blocks
  there. Its `sw_sync` timeline and `/dev/mali0` files are never closed, so the gate is never
  signalled and the kbase context is not torn down. After the kill, `sw_sync` debugfs still shows
  the harness's timeline with the point pending.
- **It recovers by itself, without a reboot,** when kbase's own KCPU fence-signal timeout
  (`fence_signal_timeout_ms` = 10000, enabled) fires and force-signals the `FENCE_SIGNAL` fence. The
  timeout callback runs about 10.0 to 10.2 s after the fenced commit. The force-signal follows
  3.07 s later, after a queue dump that times out. The killed harness is gone 0.05 to 0.06 s after
  the force-signal, and the blocked second commit latches at once.
- **Recovery came 13.14 to 13.37 s after the fenced commit**, whatever the kill time. The four
  killed runs were killed 1.05 s and 3.05 s after the commit, so recovery came 10.18 to 12.32 s
  after the kill.
- **No orphan is left to release.** kbase-kcpu has no by-id release from another process, so the Q7
  "release the orphaned ids from a second process" step does not apply here.
- **Each timeout left a kernel `WARNING`.** It is in kbase's queue-dump code
  (`mali_kbase_csf_cpu_queue.c:113`, in `kcpu_queue_timeout_worker`), and the kernel is now tainted
  `W` (512) until the next boot. No Oops and no BUG. See "dmesg".

Display-guard restored weston after every run (`DISPLAY-GUARD restored init.d/S49weston active`).
The board was not rebooted, not power-cycled and not reflashed.

## Evidence

Evidence directory:
[`kill-recovery-ok3572-c-2026-12-24/`](kill-recovery-ok3572-c-2026-12-24/). It holds raw outputs,
passed through `scripts/redact-board-log.sh`. The board's work directory under `/tmp` is shown as
`<dir>`.

| File | What |
| --- | --- |
| `environment.txt` | `date -u`, uptime, kernel, kbase timeout values (read with `cat`), kbase contexts, `sw_sync` info, weston pids, connectors, `lsmod`, harness sha256, Mali boot lines |
| `fence-caps.txt` | `drm-harness fence-caps` |
| `fence-hold-baseline.txt` | preflight short run: `fence-hold --fence-source kbase-kcpu --hold-ms 3000`, not killed, under `display-guard.sh run --drm-master` |
| `kill-run.sh` | the board-side helper used for the kill runs (written for this item, not a repository script; adapted from the NanoPC-T6 item's helper) |
| `kill1.*` … `kill5.*` | per run: `.log` (helper timeline, uptime-stamped), `.txt` (harness output up to the kill), `-fd.txt` (harness fds just before the kill), `-stack.txt` (state, `wchan`, kernel stack, fds, `sw_sync` info and kbase contexts of the killed harness 200 ms after the kill), `-state.txt` (DRM debugfs plane-state polls, each stamped at start and end), `-before-kill-sync.txt` / `-after-sync.txt` (`sw_sync` info and kbase contexts in the hold and after the run), `-second.txt` (second commit after the run) |
| `kill3-second-during.txt`, `kill5-second-during.txt` | second commit from a fresh process started 10 ms after the kill |
| `kill5-stacks-during.txt` | kernel stack and fds of that second process 2.7 s after the kill |
| `guard-kill1.txt` … `guard-kill5.txt` | display-guard output of each run |
| `dmesg-session.txt` | all new kernel lines from the baseline to the end of the session, including the two clock markers (below) |
| `board-tmp-before.txt`, `board-tmp-after.txt`, `end-state.txt` | `/tmp` listings, the end-state check |
| `kvm/` | eight KVM stills (see "KVM stills") |

## Build and board

- Commit built: `1ad556f12061` (tip of `main` when this item started). Built with
  `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task
  machine: static `aarch64-unknown-linux-musl`, sha256
  `4f7bafc06b7fbf6d52ed5aded8eaf3bb15e41e3745e8b0dfd5ae967f4cdcd409`, and the same sha256 on the
  board after the `scp`. `tools/drm-harness` was not changed.
- Board: Forlinx OK3572-C, factory Buildroot, kernel `6.12.58`, no systemd. Weston is started by
  `/etc/init.d/S49weston`. User root over ssh. The board had booted about 3.5 minutes before the
  session (uptime 207 s at the first look); this session did not reboot it.
- kbase debugfs, read only (`cat`, nothing written), at the start and at the end:
  `fence_signal_timeout_ms` = `10000`, `fence_signal_timeout_enable` = `1`. The harness's
  `KBASE-SOURCE` line read `signal_timeout_ms=10000` and `fence_source ... hold_limit_ms=9000`.
- Card `/dev/dri/card0`, driver `rockchip`, `master=yes`. Output connector `HDMI-A-1`, CRTC 94,
  1920x1080 at 60 Hz. Frames A and B used planes 59 (primary) and 149 (overlay). Every plane
  listed `IN_FENCE_FD yes`.
- Before the session, weston, `weston-keyboard` and `weston-desktop-shell` were running, with one
  kbase context (weston's). `sw_sync` debugfs showed no timeline and no fence. Connectors
  `DSI-1`, `HDMI-A-1` and `Writeback-1` were `connected`.

## Preflight (0)

| Question | Answer | Tag |
| --- | --- | --- |
| What keeps the fence unsignalled? | The KCPU queue holds `FENCE_WAIT` (on a point of the harness's own `sw_sync` timeline, the gate) followed by `FENCE_SIGNAL` (the fence handed to the plane). The harness signals the gate with `SW_SYNC_IOC_INC`; until then `FENCE_SIGNAL` stays pending. The kbase dump in `dmesg-session.txt` shows exactly that: `cmd:FENCE_WAIT ... timeline_name:drm-harness` with `exec:S`, and `cmd:FENCE_SIGNAL ... timeline_name:0-<pid>_<n>-<m>-kcpu` with `exec:P` | read from source ([`kbase-kcpu-fence-design.md`](kbase-kcpu-fence-design.md) §0, §6); observed 2026-12-24 |
| Does kbase end or signal it when the process dies? | Read from source, two paths. (a) Closing the `sw_sync` timeline file signals its pending points (with an error). Closing `/dev/mali0` terminates the context's KCPU queues, and the queue delete signals a pending `FENCE_SIGNAL` (design §6, steps 2 and 3). (b) kbase's fence-signal timeout force-signals a `FENCE_SIGNAL` still pending after `fence_signal_timeout_ms`. On this board (a) **did not happen** on SIGKILL, because the dying process blocks in its card file first (see "Why the kill does not end the fence"). (b) happened in every run | (a) and (b) read from source; outcome observed 2026-12-24 |
| Timeout the kernel applies | `fence_signal_timeout_ms` = 10000, enabled (debugfs, read only). The harness caps `--hold-ms` at 9000 for this source (`hold_limit_ms=9000`) | observed 2026-12-24 |
| Can the harness hold a commit and be killed mid-hold? | Yes. `fence-hold` prints `step label=fence-hold-start` right after the fenced commit and then waits `--hold-ms` (8000 used, within the 9000 limit). The scenario does not print its pid; the helper started it in the background and used `$!`. SIGKILL cannot be caught, so the harness's own cleanup (`FenceGuard`) never runs | read from source; observed 2026-12-24 |
| Short run | `fence-hold-baseline.txt` gave `VERDICT fence-hold PASS no latch for 3000 ms, frame A kept on its planes`, `fence_cleanup signalled_to=1 result=ok`, display-guard exit 0, weston restored. It produced no Mali kernel line | observed 2026-12-24 |

Decision: **the case applies.** A kill-during-hold can be run cleanly with the unchanged harness,
and it leaves a stuck window. So this is not BLOCKED and not HARNESS-CHANGE-NEEDED. The
release-by-id step does not apply to kbase-kcpu: nothing is left orphaned once the kbase timeout
fires, and kbase has no by-id release from another process.

## Procedure (1)

Each run wrapped the whole helper in one display-guard call, so that weston stayed stopped from
before the fenced commit to after the second commits:

```
./display-guard.sh run --drm-master <dir>/guard-killN.state -- sh <dir>/kill-run.sh <dir> killN 8000 <K>
```

The helper does the following:

1. Starts `drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic
   --fence-source kbase-kcpu --hold-ms 8000 fence-hold` in the background.
2. Waits for `label=fence-hold-start`. Then it waits `K` ms (by `/proc/uptime`), saves the fd
   list, and sends `kill -9` to the harness pid.
3. 200 ms after the kill, saves the killed process's state, `wchan`, kernel stack, `sw_sync`
   info and kbase contexts.
4. Polls the debugfs plane state 300 times, and polls every 10 ms whether the harness is still
   alive.
5. With `SECOND_DURING=1`, starts a second commit right after the kill: a fresh process, `timeout
   30 drm-harness ... two-planes --seconds 1`, not wrapped in display-guard (weston is already
   stopped).
6. After all that, runs one more such second commit.

| Run | Kill after the fenced commit | Second commit during the stuck window |
| --- | --- | --- |
| `kill1` | **no kill landed** (see below) | no |
| `kill2` | 1.06 s | no |
| `kill3` | 1.06 s | yes, started 10 ms after the kill |
| `kill4` | 3.05 s | no |
| `kill5` | 1.05 s | yes, started 10 ms after the kill, plus a stack capture of it 2.7 s after the kill |

`kill1` missed. Its helper counted 10 ms `sleep` ticks, but busybox `sleep 0.01` took about 15
ms per tick. The 6000 ms wait therefore took 8.97 s, and the 8000 ms hold ended normally first
(`VERDICT fence-hold PASS no latch for 8000 ms`, wait status 0). The `kill -9` then went to a pid
that had already exited. The helper was changed to time the wait by `/proc/uptime` (the
`kill-run.sh` in the evidence is the changed one). `kill1` stays in the evidence as a normal
8000 ms hold: it also shows that the second commit right after a normal end passes.

The hold was 8000 ms in every run, within the 9000 ms limit.

## Results

Times are board uptime in seconds (`/proc/uptime`, from the `.log` files). The fenced commit is
the harness's `fence-hold-start` `t_ns` (CLOCK_MONOTONIC). On this board it agreed with
`/proc/uptime` to about 10 ms (the helper saw the label 0.01 s after its `t_ns`). The kernel lines'
printk times run **1.79 s ahead** of `/proc/uptime`: two `/dev/kmsg` markers carried their uptime
(`kr-q7-clock-marker uptime=381.43` printed at 383.220, and `kr-q7-clock-marker2 uptime=569.05`
at 570.843). The kbase columns below are printk time minus 1.79 s. All observed 2026-12-24.

| Run | Fenced commit | `kill -9` | kbase timeout callback | force-signal | Killed harness gone | Commit to recovery | Kill to recovery |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `kill2` | 323.426 | 324.49 | 333.53 (commit + 10.10) | 336.60 | 336.66 | 13.23 s | 12.17 s |
| `kill3` | 382.661 | 383.72 | 392.67 (commit + 10.00) | 395.74 | 395.80 | 13.14 s | 12.08 s |
| `kill4` | 450.404 | 453.45 | 460.51 (commit + 10.10) | 463.58 | 463.63 | 13.23 s | 10.18 s |
| `kill5` | 518.110 | 519.16 | 528.35 (commit + 10.24) | 531.42 | 531.48 | 13.37 s | 12.32 s |

Recovery follows the **fenced commit**, not the kill: `kill4` was killed 2 s later than the others
and recovered at the same commit-relative time. The timeout timer covers the whole time the
`FENCE_SIGNAL` command is pending, so it runs from when the harness queued it, just before the
commit (inferred). The extra 3.07 s between the callback and the force-signal is the same in every
run. In it, the timeout worker waits for a queue dump that ends with `Failed to wait for completion
of dump request` / `Dump error! (timed_out = 1)` (observed). Why the dump request times out was not
read through.

### Is the CRTC stuck? (observed 2026-12-24)

| Check | Result |
| --- | --- |
| Killed harness | Stays alive in state `D`, `wchan=__flush_work`, stack `drm_fb_release` → `drm_file_free` → `drm_release` → `__fput` → `task_work_run` → `do_exit` (`kill2-stack.txt` to `kill5-stack.txt`), until the recovery time above. `/proc/<pid>/fd` is already empty at 200 ms |
| Second commit, fresh process, started 10 ms after the kill | **Blocks, does not fail.** `kill3`: started 383.73, exit 0 at 396.85 (13.12 s in all, of which its own `--seconds 1` hold took 1 s; `wall_ms=1027` covers only its own run after setup), `commit_us=16141`, `VERDICT two-planes PASS`. `kill5`: the same (519.17 to 532.53, `commit_us=14580`, PASS) |
| Where the second commit blocks (`kill5-stacks-during.txt`, 2.7 s after the kill) | In state `D`, `wchan=drm_modeset_lock`, stack `drm_mode_getconnector` → `drm_modeset_lock`, with only `card0` open. That is its connector probe at session start, before it has made any commit. Which lock the dying harness holds there was not read through (inferred: the modeset locks of the framebuffer removal commit that waits behind the fenced commit) |
| Debugfs `state` reads | Block too. The first poll after the kill returned only at the recovery: 12.14, 12.05, 10.15 and 12.29 s in `kill2` to `kill5` (for example `statepoll start=324.50 end=336.64` in `kill2-state.txt`); the next one returned in 20 ms |
| Software plane state right after the kill | Planes 59 and 149 already `fb=0` in the first post-kill read, which returned only at the recovery time. So the dying process's framebuffer removal had updated the software state, and its commit was what waited |
| `sw_sync` and kbase after the kill (`killN-stack.txt`) | `sw_sync` info still lists the harness's timeline `drm-harness: 1`, `fence active: 2 / 1` (point 2 pending, value 1). The kbase context `<pid>_<n>` of the killed harness is still listed. Both are gone after the recovery (`killN-after-sync.txt`: no timeline, no kbase context; weston was still stopped then) |
| KVM | Frame A (red over green) after the kill; see "KVM stills" for the limits |
| display-guard | The guard waits for the helper, so it could not restore weston earlier. After each run it printed `DISPLAY-GUARD restored init.d/S49weston active`. Whether a restore started inside the stuck window would block was not measured (inferred: it would, like the second commit, since weston opens the card the same way) |

### Does it recover, and how? (observed 2026-12-24)

- Yes, by itself, in all four killed runs. No reboot, module reload, debugfs write or second process
  releasing anything was needed, and nobody intervened.
- Order of events in every run: kbase timeout callback, then the queue dump times out, then
  `force signaled` on the `FENCE_SIGNAL` fence, then the killed harness is gone 0.05 to 0.06 s
  later. Then debugfs reads and the blocked second commit go on at once.
- After the recovery the HDMI planes are empty (`fb=0` on 59 and 149, nothing else on CRTC 94)
  until the next client commits. The second commits after each run passed at once
  (`VERDICT two-planes PASS`, `commit_us` 1542 to 1968 in `kill3-second.txt` to `kill5-second.txt`).
  Display-guard then restored weston, and debugfs showed weston's framebuffer on plane 59 of
  HDMI-A-1 at the end.
- Not measured: whether frame B was scanned out between the force-signal and the plane removal.
  Debugfs was blocked over that instant, and the KVM cannot resolve it.
- Not measured: the error status the force-signalled fence carried.

### Why the kill does not end the fence

Observed 2026-12-24: the killed harness's fds just before the kill were `3 -> /dev/mali0`,
`4 -> /sys/kernel/debug/sync/sw_sync` and `5 -> /dev/dri/card0`, plus four `sync_file` fds
(`killN-fd.txt`). 200 ms after the kill, the process was blocked in the **card** file's
`drm_fb_release`. That function waits (`flush_work`) for the framebuffer removal commit, which waits
behind the fenced commit, which waits on the KCPU fence. The `sw_sync` timeline was still alive with
its point pending, and the kbase context was still listed, so neither the `sw_sync` release (which
would signal the gate) nor the `/dev/mali0` release (which would delete the queue and signal the
fence) had run. Only kbase's timeout breaks this wait cycle.

The card file (the highest fd, opened last) was released first. That the deferred file releases at
exit run in the reverse of the close order is a kernel detail not read here (inferred). It matches
the NanoPC-T6 item's panthor observation and the planner's source reading (item
`kr-source-kernel-fences`, which predicted the timer path, the D state and the blank planes;
confirmed here). A harness that opened its card before its fence source might end the fence at
close instead (inferred, not measured). That would be a harness change, and none was made here.

## KVM stills (screen observation)

The time in each name is the host's arrival time of the still (UTC, host clock). Its offset from the
board clock was not measured; the board's `date -u` and the host clock agreed to within a second
whenever both were read close together (inferred).

| Still | Arrived | Board state at that time | Shows | Tag |
| --- | --- | --- | --- | --- |
| [`kvm/0-071142-before-weston.jpg`](kill-recovery-ok3572-c-2026-12-24/kvm/0-071142-before-weston.jpg) | 07:11:42 | before the session, weston | weston's grey patterned desktop | observed 2026-12-24 |
| [`kvm/1-071249-kill2-hold-still-weston.jpg`](kill-recovery-ok3572-c-2026-12-24/kvm/1-071249-kill2-hold-still-weston.jpg) | 07:12:49 | `kill2`, after the kill (frame A on the planes) | **weston** (stale) | observed 2026-12-24 |
| [`kvm/2-071347-kill3-after-kill-frame-a.jpg`](kill-recovery-ok3572-c-2026-12-24/kvm/2-071347-kill3-after-kill-frame-a.jpg) | 07:13:47 | `kill3`, about 1 s after the kill | **frame A**, red over green | observed 2026-12-24 |
| [`kvm/3-071406-kill3-frame-a.jpg`](kill-recovery-ok3572-c-2026-12-24/kvm/3-071406-kill3-frame-a.jpg) | 07:14:06 | `kill3` recovered, planes empty, waiting for the second commit | frame A (stale) | observed 2026-12-24 |
| [`kvm/4-071423-frame-a.jpg`](kill-recovery-ok3572-c-2026-12-24/kvm/4-071423-frame-a.jpg) | 07:14:23 | weston restored (debugfs, 07:14:30) | frame A (stale) | observed 2026-12-24 |
| [`kvm/5-071433-black.jpg`](kill-recovery-ok3572-c-2026-12-24/kvm/5-071433-black.jpg) | 07:14:33 | weston | dark screen (the empty-plane period after the recovery) | observed 2026-12-24 |
| [`kvm/6-071440-weston.jpg`](kill-recovery-ok3572-c-2026-12-24/kvm/6-071440-weston.jpg) | 07:14:40 | weston | weston's desktop again | observed 2026-12-24 |
| [`kvm/7-071655-end-weston.jpg`](kill-recovery-ok3572-c-2026-12-24/kvm/7-071655-end-weston.jpg) | 07:16:55 | end of the session | weston's desktop | observed 2026-12-24 |

Limits of these stills (observed 2026-12-24 unless tagged):

- **The KVM picture lagged the board by a varying amount, from about 20 s to about a minute.** The
  stills came in the right order (weston → frame A → dark → weston), but a still at 07:12:49
  showed weston while frame A had been on the planes since 07:12:45. Stills at 07:14:06 and
  07:14:23 showed frame A while debugfs showed empty planes and then weston. Whether the lag is
  in the KVM's capture or its picture tool was not measured. So the stills are not used to time
  anything; the helper's logs and debugfs are.
- The stills therefore show only the order: frame A was the picture between the hold and the
  recovery, then a dark screen (empty planes), then weston. Frame B and the 1 s `two-planes`
  picture of the second commits were never caught.
- The KVM was used only for pictures (no keys, no mouse). JPEG metadata was removed with
  `scripts/strip-photo-meta.py`, and `--check` reports `CLEAN` for all eight.

## dmesg (read only)

`dmesg-session.txt` holds every new kernel line of the session. The baseline produced none. Each
killed run produced the same sequence; here are the kbase lines of `kill2`, verbatim (the WARNING's
register dump and call trace are in the file):

```
[  328.407193] mali 2d000000.gpu: fence has not yet signalled in 3000ms
[  328.407246] mali 2d000000.gpu: ctx:4000_5 kcpu queue:0 still waiting for fence[000000005ecd1e9e] context#seqno:39#2
[  335.319227] mali 2d000000.gpu: kbase KCPU fence signal timeout callback triggered
[  338.391320] WARNING: CPU: 0 PID: 9 at drivers/gpu/arm/valhall/csf/mali_kbase_csf_cpu_queue.c:113 kbasep_csf_cpu_queue_dump_print+0xf0/0x178
[  338.391392] Workqueue: mali_kcpu_wq_4000_5 kcpu_queue_timeout_worker
[  338.391682] mali 2d000000.gpu: KCPU Fence signal timeout detected for ctx:4000_5
[  338.391698] mali 2d000000.gpu: Kcpu queue:0 still waiting for fence[00000000392765ac] context#seqno:41#1
[  338.391759] mali 2d000000.gpu: queue:KCPU-5-0 exec:S cmd:FENCE_WAIT obj:0x000000005ecd1e9e live_value:0x00000000 | timeline_name:drm-harness timeline_context:0x0000000000000027 fence_seqno:0x0000000000000002
[  338.391769] mali 2d000000.gpu: queue:KCPU-5-0 exec:P cmd:FENCE_SIGNAL obj:0x00000000392765ac live_value:0x00000000 | timeline_name:0-4000_5-41-kcpu timeline_context:0x0000000000000029 fence_seqno:0x0000000000000001
[  338.391785] mali 2d000000.gpu: Failed to wait for completion of dump request
[  338.391793] mali 2d000000.gpu: Dump error! (timed_out = 1)
[  338.391830] mali 2d000000.gpu: kbase KCPU[00000000f2bafe16] cmd2 fence[00000000392765ac] force signaled
[  338.391866] mali 2d000000.gpu: ctx:4000_5 kcpu queue[00000000f2bafe16]:0 signal fence[00000000392765ac] context#seqno:41#1
[  338.391881] mali 2d000000.gpu: kbase KCPU [00000000f2bafe16] delete fence signal timeout timer ret: 0
```

- `kill3`, `kill4` and `kill5` gave the same lines, with the timeout callback at printk 394.455,
  462.296 and 530.136, and the force-signal at 397.528, 465.368 and 533.209.
- **Four kernel `WARNING`s**, one per killed run, all at `mali_kbase_csf_cpu_queue.c:113` in
  `kbasep_csf_cpu_queue_dump_print`, called from `kcpu_queue_timeout_worker`. The first one's
  header read `Not tainted`. After it, `/proc/sys/kernel/tainted` read `512` (`W`) and `lsmod`'s
  header read `Tainted: G`, and they stay so until the next boot. No Oops, BUG, GPU fault or GPU
  reset appeared. The 2026-12-23 page saw no WARNING because its holds were signalled before the
  timeout.
- The `fence has not yet signalled in 3000ms` lines come from `CONFIG_MALI_VALHALL_FENCE_DEBUG`, as
  on 2026-12-21 and 2026-12-23. They are not a failure.
- The other new lines are the VOP2/HDMI/DSI mode-set lines of each weston stop and restore, and the
  two clock markers this session wrote to `/dev/kmsg` (the only lines it wrote).

## Verdict lines

```
KILL-RECOVERY recovered reboot=no (by itself, kbase fence_signal_timeout_ms=10000 force-signal, 13.14-13.37 s after the fenced commit; no release step; kernel tainted W) observed 2026-12-24
KILL-RECOVERY ok3572-c source=kbase-kcpu applies=yes (stuck window bounded by kbase's KCPU fence-signal timeout; no orphan, release-by-id step not applicable) observed 2026-12-24
KILL-RECOVERY ok3572-c stuck=yes (frame A kept, second commit from a fresh process blocked in drm_modeset_lock, killed harness in D in drm_fb_release) observed 2026-12-24
KILL-RECOVERY ok3572-c recovered=yes (by itself, kbase fence_signal_timeout_ms=10000 force-signal; no release step) observed 2026-12-24
KILL-RECOVERY ok3572-c time_to_recovery=13.14-13.37 s after the fenced commit, 10.18-12.32 s after the kill (4 runs) observed 2026-12-24
KILL-RECOVERY ok3572-c reboot_needed=no; kernel tainted W by a kbase WARNING per timeout observed 2026-12-24
```

These lines belong to this page; they are not harness output. The harness has no kill-recovery
scenario. The only harness verdicts of the session are `VERDICT fence-hold PASS` (baseline and the
missed `kill1`) and `VERDICT two-planes PASS` (every second commit).

## Tags used

- **observed 2026-12-24**: read on that day from board output, the helper's logs, debugfs,
  `/proc`, `dmesg` or a KVM still.
- **screen observation**: what the KVM showed, a subset of observed (see its limits).
- **read from source** / **inferred**: marked where used.
- **not measured**: listed below.

## Not measured

- Whether frame B was scanned out between the force-signal and the plane removal.
- The error status of the force-signalled fence.
- Why kbase's queue dump times out (the 3.07 s between the callback and the force-signal).
- Which modeset lock the second process waits for, read from source.
- A display-guard restore started inside the stuck window.
- A holder that keeps its card file open while its fence source dies (for example a compositor
  whose producer is killed). That is not part of this item.
- Whether the KVM lag is in the KVM or the board.
- With `fence_signal_timeout_enable` = 0 the stuck state would presumably last until something
  else ended the fence (inferred). This was not tried: the debugfs entry is not written, by the
  project's read-only rule.
- The serial console and power were not leased and not needed.

## Leaving the board as found

All observed 2026-12-24 (`end-state.txt`, 07:16:51Z, and `board-tmp-after.txt`):

- Display-guard stopped and restored `init.d/S49weston` in every run (six state files, each
  holding `init.d/S49weston`; `DISPLAY-GUARD restored init.d/S49weston active` each time). Weston,
  `weston-keyboard` and `weston-desktop-shell` were running at the end. Weston's framebuffer was
  on plane 59 of HDMI-A-1 (`Video Port0: ACTIVE`, 1920x1080p60), and the KVM showed weston's
  desktop.
- No `drm-harness` process was left. `sw_sync` debugfs showed no timeline and no fence. kbase
  listed one context, weston's new one. kbase `fence_signal_timeout_ms` = 10000 and `_enable` = 1,
  unchanged.
- Connectors were `connected` as before, and `lsmod` listed the same five modules.
- The work directory under `/tmp` was removed. `/tmp` then listed the same five entries as before.
- **Not as found:** the kernel is tainted `W` (512) by the four kbase WARNINGs, and the log holds
  this session's lines, including the two clock markers. Both last until the next boot. The board
  was not stuck, so it was not rebooted; nothing had to recover it beyond kbase's own timeout. Not
  power-cycled, not reflashed. No debugfs or sysfs file written apart from the two `/dev/kmsg`
  markers, no module loaded, nothing installed.
