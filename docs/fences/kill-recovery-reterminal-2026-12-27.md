# Q7 kill -9 during a v3d display hold on the reTerminal (CM4, BCM2711, V3D 4.2, vc4 display), observed 2026-12-27

One board session on the Seeed reTerminal (Raspberry Pi Compute Module 4, Raspberry Pi OS, kernel
`6.12.47+rpt-rpi-v8`, `vc4-drm` display on `card0`, `v3d` on `card1`/`renderD128`, HDMI-A-1 captured
by its NanoKVM). This is plan #486, item `kr-reterminal`: the kernel-fence comparison for Q7 of
[`open-questions.md`](open-questions.md): does the display recover when the harness holding an
acquire fence is killed with SIGKILL during a display run? The procedure and the board-side helper
follow [`kill-recovery-rpi5-2026-12-24.md`](kill-recovery-rpi5-2026-12-24.md) and
[`kill-recovery-rpi4-2026-12-24.md`](kill-recovery-rpi4-2026-12-24.md) (the same v3d source; the
Pi 4 has the same SoC). The board facts follow
[`readiness-latch-reterminal-2026-12-23.md`](readiness-latch-reterminal-2026-12-23.md).

Every result below was observed 2026-12-27 (board `date -u` 11:00:33Z to 11:03:43Z; the board clock
agreed with the task machine's UTC clock to within the minute) unless it is tagged otherwise. Times
in the steps are board uptime in seconds (`/proc/uptime`).

This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts toward
none of them.

FENCE-SOURCE v3d reason=opened

The fence is a **v3d GPU job fence**: the render-job fence of a `SUBMIT_CL` whose control list walks
a long chain of sub-list calls and holds until the harness's CPU store releases it, or until the
chain runs out ([`v3d-source.md`](v3d-source.md), `crates/composition-fd/src/v3d.rs`). It is a
producer fence, not a software timeline or a user signal.

## Short result

```
KILL-RECOVERY recovered (by itself: the v3d hold chain's run-out, 15.03-15.17 s after the fenced commit; no release step, no reboot) observed 2026-12-27
```

| Verdict line | Result | Tag |
| --- | --- | --- |
| source predicts | the kill leaves the fence unsignalled only until the hold job's chain runs out, about `runout_ms` = 15000 ms after its submit; closing the render file does not end a job on the hardware; the hang check does not reset a job that makes progress. So: stuck window, then self-recovery about 15 s after the fenced commit, whatever the kill time | read from source |
| CRTC stuck after kill -9 | **yes, for a bounded time**. The killed harness stayed in `D`, `wchan=__flush_work`, in `do_exit` → `drm_release` → `drm_file_free` → `drm_fb_release` → `flush_work`; vc4's commit worker sat in `dma_fence_default_wait` under `drm_atomic_helper_wait_for_fences`; the debugfs `state` read blocked in `drm_modeset_lock` in all three runs | observed 2026-12-27 |
| second commit from a fresh process during the stuck window (`kill2`) | **blocked, did not fail**: in `D` in `drm_modeset_lock` under `drm_mode_getconnector` 5.4 s after the kill; it went ahead at the recovery and passed: `VERDICT two-planes PASS 2 buffers on planes 91,127 (bottom,top)`, exit 0 | observed 2026-12-27 |
| self-recovery predicted by the source | **confirmed**: the CRTC moved on 15.03 to 15.17 s after the fenced commit in all three runs, for kills 0.53 s, 0.53 s and 4.93 s after it, so the recovery follows the commit (the run-out), not the kill | observed 2026-12-27 |
| second commit after recovery | `VERDICT two-planes PASS 2 buffers on planes 91,127 (bottom,top)`, exit 0, in all three runs | observed 2026-12-27 |
| release step (`galcore-release`-like) | does not apply: nothing is orphaned once the chain runs out, and v3d has no release by id from another process | read from source |
| GPU reset | **none**: no new kernel line in the whole session (717 lines before and after, `Resetting GPU` 0) | observed 2026-12-27 |
| reboot needed | **no**. Same boot id at the start and the end. Not reflashed | observed 2026-12-27 |

**Recovered by:** the v3d hold chain running out by itself (waiting out the run-out, about 15 s after
the fenced commit). No release, no restart, no module reload, no reboot.

## Evidence

Evidence directory: [`kill-recovery-reterminal-2026-12-27/`](kill-recovery-reterminal-2026-12-27/).
Every text file was passed through `scripts/redact-board-log.sh` (no file changed). The board's work
directory is shown as it was (`/tmp/kr-q7`, removed afterwards). The `<0>` marks in the stacks are the
kernel's own text, not redaction. The fd listings carry the board's local wall-clock time; every
other time is uptime or UTC.

| File | What |
| --- | --- |
| `build.txt` | commit, build command, toolchain, size, sha256 on host and board |
| `environment.txt` | date, kernel, uptime, boot id prefix, DRM drivers, connector status (after one HDMI re-probe), boot target, `getty@tty1`, the Slint launcher unit, `lsmod` names hash, `dmesg` count and v3d/vc4 lines, harness sha256, DRM clients, framebuffers |
| `detect-before.txt` | `display-guard.sh detect` before the runs: empty, no display unit active |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` |
| `fence-source-check.txt` | `drm-harness fence-source-check --fence-source v3d`: refused, exit 2 (see Preflight) |
| `fence-hold-baseline.txt` | preflight `fence-hold --fence-source v3d --hold-ms 3000` under `display-guard.sh run --drm-master`, not killed |
| `kill-run.sh` | the board-side kill helper, adapted from the Pi 5 and Pi 4 helpers |
| `kill1.*`, `kill2.*`, `kill3.*` | the three kill runs: `.log` (helper timeline, uptime-stamped), `.txt` (harness output up to the kill), `-fd.txt` (harness fds just before the kill), `-stack.txt` (state, `wchan`, kernel stack 200 ms after the kill, every `D` task and its stack, v3d client list), `-state.txt` (debugfs plane-state polls of planes with a CRTC, each stamped before and after), `-before-kill-v3d.txt` and `-after-v3d.txt` (v3d `clients` and `bo_stats`), `-second.txt` (second commit after the run) |
| `kill2-second-during.txt`, `kill2-during-ps-stack.txt` | the second commit started right after the kill, and the `D` tasks plus the kernel stacks of both `drm-harness` processes 5.4 s into the stuck window |
| `kill3-after-recovery-hvs.txt` | after run 3: plane state, HVS display lists, framebuffer list |
| `kvm-times.txt` | uptimes between which each KVM still pair was taken |
| `dmesg-after.txt` | kernel line count, `Resetting GPU` count, `WARNING` headers and v3d lines at the end |
| `end-state.txt`, `board-tmp.txt` | end state (runbook §8) and `/tmp` before and after |
| `kvm/` | eleven KVM stills, metadata stripped (`scripts/strip-photo-meta.py --check`: `CLEAN` for all) |

## Build and board

- Commit built: `971421476bbc` (tip of `main` when this item started). Built with
  `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (route `rustup`,
  rustc 1.100.1): aarch64 musl, static, 2559280 bytes, sha256
  `f18212655eb18b907ac274e4815e5c8652998b6a737937bc1da746c507f67ef8`, the same on the board. No code
  was changed.
- Kernel `6.12.47+rpt-rpi-v8`, up about 7 h at the start. Not rebooted by this session: boot id prefix
  `ee0a9312` at the start and the end.
- DRM: `card0` driver `vc4-drm`, `card1` and `renderD128` driver `v3d`; debugfs `dri/0` is vc4, `dri/1`
  is v3d. `card0-HDMI-A-1` was re-probed once (`echo detect` to its sysfs `status`, as the KVM notes
  ask) and read `connected`, modes from 1920x1080. Run as root (`sudo -n`) over ssh.
- Fence caps: planes 48 to 710 `IN_FENCE_FD yes`; CRTCs 59, 78, 90, 102, 114, 126 `OUT_FENCE_PTR yes`.
  The harness picked HDMI-A-1 (CRTC 102, 1920x1080 at 60 Hz) and left DSI-1 unselected. Frames A and
  B use planes 91 (primary) and 127.
- Display: no display server. `multi-user.target`, `getty@tty1` active, the Slint launcher unit
  `inactive` and `disabled`, fbcon on planes 79 (DSI) and 91 (HDMI) (`fb=723 allocated by [fbcon]`).
  `display-guard.sh detect` printed nothing, and every guard `run` printed `DISPLAY-GUARD none`
  before and after.
- One kernel `WARNING` at uptime 24584.5 (`vc4_hvs.c:1064 __vc4_hvs_stop_channel`, from the vc4 HDMI
  interrupt thread) was already in the log before this session started (uptime 25213); it is not
  from this session, and its cause is not measured.

## Preflight (read from source, then observed 2026-12-27)

| Question | Answer | Tag |
| --- | --- | --- |
| Can `fence-hold` run with v3d? | Yes. `--fence-source v3d` opens the render node, calibrates the hold chain and self-tests one job at open (`V3dSource` in `tools/drm-harness/src/fence_source.rs`); `fence-hold` commits frame A, makes the fence (submits the hold job), commits B with it, prints `step label=fence-hold-start` and waits `--hold-ms` in its event loop (`hold` in `fences.rs`) | read from source |
| What keeps the fence unsignalled? | the hold job on the GPU: its control list spins through the sub-list chain until the CPU store into the gate (`signal_now`) or the chain's end | read from source |
| Hold limit | `V3D_HOLD_LIMIT_MS` = `V3D_RUNOUT_MS` 12000 less `V3D_HOLD_MARGIN_MS` 2000 = 10000 ms (`fence_source.rs` lines 903 to 916). The chain is sized for `V3D_RUNOUT_FACTOR` 1.25 × 12000 = 15000 ms (`runout_ms=15000`). 10000 was used. The limit only caps the harness's own hold; it does not act on a killed harness | read from source |
| Does v3d's job timeout end it? | Not as a timeout: the hang check (every 500 ms) resets only a job whose control-list address does not move between samples; the hold chain moves it at every block call, so it is never reset (module docs of `composition_fd::v3d`, read from `v3d_sched.c` there; [`v3d-producer-design.md`](v3d-producer-design.md) §2.3) | read from source |
| Does closing the files at process death end it? | No: a job on the hardware outlives the DRM file; only the chain's run-out ends it then (design §2.2). A SIGKILL also skips any destructor | read from source |
| Does the harness print its pid, can it be killed mid-hold? | It prints no pid line; the helper takes the pid with `pidof drm-harness` under `display-guard.sh run` (the harness is the guard's child). During the hold the harness sleeps in its event loop and takes SIGKILL at once (state `D` in `do_exit` at the first poll, within 10 ms, `kill*.log`). No harness change needed | observed 2026-12-27 |
| `fence-source-check --fence-source v3d` | refused: `--fence-source: expected pvr-sw or galcore, got 'v3d'`, exit 2. The subcommand covers the vendor sources only; the FENCE-SOURCE line comes from the harness's own open in every run: `FENCE-SOURCE v3d reason=opened`, `V3D-SOURCE gen=42 block_bytes=4096 segments=882286..889329 segment_us=16.9..17.0 runout_ms=15000 release_ms=0.982..1.143` | observed 2026-12-27 |
| Short run | `fence-hold-baseline.txt` (hold 3000 ms): `VERDICT fence-hold PASS no latch for 3000 ms, frame A kept on its planes`, `fence_cleanup signalled_to=1 result=ok`, exit 0 | observed 2026-12-27 |

**Decision: the case applies, with a predicted self-recovery about 15 s after the fenced commit,
independent of the kill time, with no GPU reset line.** Not BLOCKED, no HARNESS-CHANGE-NEEDED.

## Procedure

`kill-run.sh /tmp/kr-q7 <name> 10000 <K>`, started detached as root:

1. reads the debugfs plane state, then starts `display-guard.sh run --drm-master <state> --
   drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic --fence-source v3d
   --hold-ms 10000 fence-hold` (display-guard stop and restore inside `run`);
2. waits for `label=fence-hold-start`, saves the v3d client list, then waits for a go-file or `K` ms
   (by `/proc/uptime`), saves the harness's fd list and sends `kill -9` to its pid;
3. 200 ms later saves the killed process's state, `wchan` and kernel stack, every `D` task with its
   stack, and the v3d client list; polls the plane state every ~50 ms for 30 s (each read under
   `timeout 2`, stamped before and after) and the harness's `/proc` state letter every 10 ms;
4. with `SECOND_DURING=1` (run 2) starts a second commit right after the kill: a fresh process,
   `timeout 40 drm-harness ... two-planes --seconds 1`;
5. after all that runs one more such second commit and reads the state again.

| Run | Kill after `fence-hold-start` | Second commit in the stuck window | KVM stills |
| --- | --- | --- | --- |
| `kill1` | 0.53 s (timer) | no | one pair inside the stuck window |
| `kill2` | 0.53 s (timer) | yes, started at the kill | none |
| `kill3` | 4.93 s (go-file after a KVM pair) | no | pairs in the hold, after the kill, after the recovery; the end pair after the run |

## Results (observed 2026-12-27)

The fenced commit time is the `t_ns` of `step label=fence-hold-start` (CLOCK_MONOTONIC, printed right
after B's commit returned; it matched `/proc/uptime` within the helper's polling). "Recovered" is the
end stamp of the blocked plane-state read, which is also when the killed pid was gone (`Z`/reaped).

| Run | Fenced commit | `kill -9` | Blocked read ends / killed pid gone | Commit to recovery | Kill to recovery | Tag |
| --- | --- | --- | --- | --- | --- | --- |
| `kill1` | 25231.096 | 25231.63 | 25246.24 / 25246.27 | 15.14 to 15.17 s | 14.61 to 14.64 s | observed 2026-12-27 |
| `kill2` | 25275.129 | 25275.66 | 25290.19 / 25290.20 | 15.06 to 15.07 s | 14.53 to 14.54 s | observed 2026-12-27 |
| `kill3` | 25333.695 | 25338.63 | 25348.72 / 25348.74 | 15.03 to 15.05 s | 10.09 to 10.11 s | observed 2026-12-27 |

The recovery came 15.03 to 15.17 s after the fenced commit in all three runs, for kills 0.53 s and
4.93 s after it: it is the chain's run-out (`runout_ms=15000`), as the source predicts, not a time
set by the kill. The guard returned 137 at each recovery. No new kernel line during the session (717
lines before and after; no `Resetting GPU`), so the fence ended without a GPU reset (observed); that
it ended with a plain signal rather than an error is inferred, since nothing alive could read its
status.

### Is the CRTC stuck? (observed 2026-12-27)

| Check | Result |
| --- | --- |
| Killed harness, 200 ms after the kill | state `D`, `wchan=__flush_work`, stack `drm_fb_release` → `drm_file_free` → `drm_release` → `__fput` → `task_work_run` → `do_exit` (`kill1-stack.txt`, `kill2-stack.txt`, `kill3-stack.txt`), the same chain as on the Pi 4 and Pi 5. Its fd table was already empty, but the v3d client list still listed it on the render node (`dev 128`, three buffers, about 4.9 MB) |
| Other `D` tasks then | a `kworker ... events_unbound` in `dma_fence_default_wait` ← `drm_atomic_helper_wait_for_fences` ← `commit_tail` (B's nonblocking commit waiting on the v3d fence), and the helper's `cat` of debugfs `state` in `drm_modeset_lock` ← `__drm_state_dump` |
| Harness fds just before the kill | `3 -> /dev/dri/renderD128`, `4 -> /dev/dri/card0`, four `sync_file`s (`kill*-fd.txt`) |
| Debugfs plane-state reads | the first read after the kill blocked until the recovery (`statepoll start=25231.64 end=25246.24` in `kill1-state.txt`; likewise in `kill2`, `kill3`). The read came back empty: `timeout 2` had sent its SIGTERM while the read was in `D`, so `cat` died as soon as the lock was granted (inferred from the 14.6 s duration and the empty output). The next read, about 60 ms later, showed fbcon back on plane 91 (runs 1 and 3) |
| Second commit, fresh process, started at the kill (`kill2`) | **blocked, did not fail**: 5.4 s after the kill it was in `D` in `drm_modeset_lock` under `drm_mode_getconnector` (`kill2-during-ps-stack.txt`). It went ahead at the recovery: `commit ... commit_us=2638`, `VERDICT two-planes PASS 2 buffers on planes 91,127 (bottom,top)`, exit 0 at 25291.29 (`kill2-second-during.txt`, `kill2.log`); the first read after the recovery showed its framebuffers on planes 91 and 127 |
| `display-guard` | nothing to stop or restore (`DISPLAY-GUARD none`); the guard returned 137 once the killed harness was gone, did not block or fail otherwise |

### Does it recover, and how? (observed 2026-12-27)

- Yes, by itself, in all three runs, without a release, a restart, a module reload or a reboot.
- After the recovery fbcon is back on plane 91 (`fb=723 allocated by [fbcon]`), and the HVS display
  list of the HDMI channel (1920x1080, `0x04380780`) scans out fbcon's buffer: `dlist: 112:
  0xcef00000`, fbcon's `dma_addr=0x00000000cef00000` (`kill3-after-recovery-hvs.txt`).
- v3d had no client and no buffer left afterwards (`allocated bos: 0`, `kill*-after-v3d.txt`).
- The later second commit of each run passed at once: exit 0, `commit_us` 4334 / 12190 / 12909
  (`kill*-second.txt`).

Second commit VERDICT lines, as printed:

```
VERDICT two-planes PASS 2 buffers on planes 91,127 (bottom,top)
```

(the same line in `kill1-second.txt`, `kill2-second-during.txt`, `kill2-second.txt` and
`kill3-second.txt`).

## KVM stills (screen observation)

Each row is a pair taken back to back; uptimes from `kvm-times.txt`. The console stills had their
whole text block (issue banner with the host name and the network addresses, login line, kernel
line, boot lines and prompt, which all carry the host name) blacked out before they were committed;
what is left is the console's dark background.

| When | KVM showed | Files | Tag |
| --- | --- | --- | --- |
| before the runs | the text console | [`kvm/0-before-console-masked.jpg`](kill-recovery-reterminal-2026-12-27/kvm/0-before-console-masked.jpg) (single) | observed 2026-12-27 |
| `kill1`, between 25234.47 and 25237.49, inside the stuck window (kill 25231.63, recovery 25246.24) | **the text console**, not frame A, while debugfs had the harness's framebuffers on planes 91 and 127 | [`kvm/1a-...`](kill-recovery-reterminal-2026-12-27/kvm/1a-kill1-stuck-window-console-masked.jpg), [`kvm/1b-...`](kill-recovery-reterminal-2026-12-27/kvm/1b-kill1-stuck-window-console-masked.jpg) | observed 2026-12-27 |
| `kill3`, in the hold, between 25336.08 and 25338.57 | **frame A**, red over green | [`kvm/2a-...`](kill-recovery-reterminal-2026-12-27/kvm/2a-kill3-hold-frame-a.jpg), [`kvm/2b-...`](kill-recovery-reterminal-2026-12-27/kvm/2b-kill3-hold-frame-a.jpg) | observed 2026-12-27 |
| `kill3`, after the kill (25338.63), by 25341.35 | **frame A** | [`kvm/3a-...`](kill-recovery-reterminal-2026-12-27/kvm/3a-kill3-after-kill-frame-a.jpg), [`kvm/3b-...`](kill-recovery-reterminal-2026-12-27/kvm/3b-kill3-after-kill-frame-a.jpg) | observed 2026-12-27 |
| `kill3`, between 25354.11 and 25356.14, 5.4 to 7.4 s after the recovery (25348.72) | **still frame A**, while debugfs had fbcon back on plane 91 | [`kvm/4a-...`](kill-recovery-reterminal-2026-12-27/kvm/4a-kill3-after-recovery-still-frame-a.jpg), [`kvm/4b-...`](kill-recovery-reterminal-2026-12-27/kvm/4b-kill3-after-recovery-still-frame-a.jpg) | observed 2026-12-27 |
| end, between 25381.86 and 25391.92, with the HVS scanning out fbcon | the text console | [`kvm/5a-...`](kill-recovery-reterminal-2026-12-27/kvm/5a-end-console-masked.jpg), [`kvm/5b-...`](kill-recovery-reterminal-2026-12-27/kvm/5b-end-console-masked.jpg) | observed 2026-12-27 |

Limits of these stills:

- **The KVM picture lags the scan-out by seconds, both ways**, as on the Pi 5 page: in `kill1` it
  showed the console while frame A was on the planes; in `kill3` it showed frame A 5 to 7 s after
  debugfs and the HVS list had fbcon back. So this page times nothing from the KVM: the stuck
  judgement and the recovery come from debugfs, `/proc` and the second commits. Whether the lag is
  in the KVM or in the board's output: not measured.
- Some stills are byte-identical across pairs (`2a` = `3a`, `2b` = `3b`; the masked `0` = `5b` and
  `1a` = `5a`). A cached frame from the KVM cannot be ruled out from the bytes (not measured).
- Frame B (blue over yellow) was never photographed. Whether B was scanned out for a moment between
  the run-out and the removal of the killed harness's planes: not measured.

## What is not separated

- The fence's end status (plain signal from the run-out, or an error): inferred from the absence of a
  reset line and from the source, not read.
- Which lock the blocked second commit and the debugfs reads waited on: read from their stacks
  (`drm_modeset_lock`), not from lockdep. That the framebuffer-removal commit of the dying process
  holds them while it waits behind B's fenced commit is inferred, as on the Pi 4 and Pi 5 pages.
- One session, one board, one kernel, hold 10000 ms, kills at 0.53 s and 4.93 s. A holder that keeps
  its card file open (a compositor whose producer is killed) was not tested (not measured).
- The built-in DSI panel (plane 79, fbcon throughout) was not observed (nothing captures it).

## Verdict lines

```
KILL-RECOVERY recovered (by itself: the v3d hold chain's run-out, 15.03-15.17 s after the fenced commit; no release step, no reboot) observed 2026-12-27
KILL-RECOVERY reterminal source=v3d applies=yes (stuck window bounded by the hold chain's run-out; no orphan, release step not applicable) observed 2026-12-27
KILL-RECOVERY reterminal stuck=yes (killed harness in D in drm_fb_release, debugfs reads and a second commit blocked, none failed) observed 2026-12-27
KILL-RECOVERY reterminal prediction=confirmed (self-recovery 15.03-15.17 s after the fenced commit, 3 runs, kills at 0.53 s and 4.93 s) observed 2026-12-27
KILL-RECOVERY reterminal time_to_recovery=15.03-15.17 s after the fenced commit, 10.09-14.64 s after the kill observed 2026-12-27
KILL-RECOVERY reterminal reboot_needed=no observed 2026-12-27
```

These are lines of this page, not output of a harness verdict; the harness has no kill-recovery
scenario. The first is the verdict line; the others are data lines.

## Tags used

- **observed 2026-12-27**: read from board output, `/proc`, debugfs, a harness log or a KVM still on
  that (real UTC) day.
- **screen observation**: what the KVM showed, a subset of observed (see its limits).
- **read from source** / **inferred** / **not measured**: marked where used.

## End state (observed 2026-12-27, runbook §8)

- **Display stack as found**: no display server before or after (`display-guard.sh detect` empty);
  `getty@tty1` `active` with its `agetty`; `multi-user.target`; the Slint launcher unit `inactive`
  and `disabled` as found; fbcon on planes 79 and 91 and in the HDMI HVS display list;
  `card0-HDMI-A-1` `connected` `enabled`; the KVM shows the text console (`kvm/5a`, `kvm/5b`).
  `Writeback-1` read `connected` afterwards (`unknown` before), as on 2026-12-20 and 2026-12-23; why
  is not measured. `end-state.txt`.
- **No `drm-harness` process**, no task in `D` state, no vc4 or v3d client left, no v3d buffer.
- **What recovered it**: the hold chain's own run-out, in each run. No release, no compositor
  restart (there is none), no reboot (boot id prefix `ee0a9312` at the start and the end), no reflash.
- The work directory `/tmp/kr-q7` and the four display-guard state files were removed; `ls /tmp`
  afterwards equals the listing before (`board-tmp.txt`).
- `lsmod` names hash and line count (100) the same before and after; `dmesg` 717 lines before and
  after. No module, tunable, udev, seat or DRM configuration changed; no package installed. The one
  sysfs write was the HDMI-A-1 re-probe (`detect`), which changes no setting.
