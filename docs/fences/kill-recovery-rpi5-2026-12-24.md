# Q7 kill -9 during a v3d display hold on the Raspberry Pi 5 (BCM2712, V3D 7.1, vc4 display), observed 2026-12-24

One board session on the Raspberry Pi 5 (Raspberry Pi OS, kernel `6.18.50+rpt-rpi-2712`, `v3d` GPU on
`card0`/`renderD128`, `vc4` display on `card1`, HDMI sink captured by its NanoKVM). This is plan #489,
item `kr-rpi5`. It stands in for plan #486's reTerminal item, whose KVM is not answering. It measures
Q7 of [`open-questions.md`](open-questions.md): does the display recover when the harness holding an
acquire fence is killed with SIGKILL during a display run? The procedure follows
[`kill-recovery-stm32mp257f-dk-2026-12-24.md`](kill-recovery-stm32mp257f-dk-2026-12-24.md), and the
page shape for a kernel-timed source follows
[`kill-recovery-nanopc-t6-2026-12-24.md`](kill-recovery-nanopc-t6-2026-12-24.md) and
[`kill-recovery-ok3572-c-2026-12-24.md`](kill-recovery-ok3572-c-2026-12-24.md). The board facts follow
[`readiness-latch-rpi5-2026-12-24.md`](readiness-latch-rpi5-2026-12-24.md) and
[`v3d-followups-rpi5-2026-12-21.md`](v3d-followups-rpi5-2026-12-21.md).

Every result below was observed 2026-12-24 (board `date -u` 12:34:17Z to 12:38:05Z; the board clock
agreed with the task machine's UTC clock to within the minute) unless it is tagged otherwise. Times in
the steps are board uptime in seconds (`/proc/uptime`).

This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts toward
none of them.
This is a non-milestone result: it is portability evidence only and says nothing about M1, M2 or M3.

FENCE-SOURCE v3d reason=opened

The fence is a **v3d GPU job fence**: the render-job fence of a `SUBMIT_CL` whose control list walks
a long chain of sub-list calls and holds until the harness's CPU stores release it
([`v3d-source.md`](v3d-source.md), `crates/composition-fd/src/v3d.rs`). It is a producer fence, not a
software timeline or a user signal.

## Short result

```
KILL-RECOVERY recovered (by itself: the v3d hold chain's run-out, about 15.0 s after the fenced commit; no release step, no reboot) observed 2026-12-24
```

| Verdict line | Result | Tag |
| --- | --- | --- |
| source predicts | the kill leaves the fence unsignalled, but only until the hold job's chain runs out, about `runout_ms` = 15000 ms after its submit, with a plain signal; closing the render file does not end a running job; the hang check does not reset a job that makes progress. So: stuck window, then self-recovery about 15 s after the fenced commit, whatever the kill time | read from source |
| CRTC stuck after kill -9 | **yes, for a bounded time**. The killed harness stayed in `D` state, `wchan=__flush_work`, in `drm_release` → `drm_file_free` → `drm_fb_release` → `flush_work`. Debugfs `dri/1/state` reads blocked. A second commit from a fresh process blocked in `drm_modeset_lock` under `drm_mode_getconnector`, with no error | observed 2026-12-24 |
| self-recovery predicted by the source | **confirmed**: in all three runs the CRTC moved on 15.02 to 15.07 s after the fenced commit, for kills 0.5 s and 6.6 s after it, so the recovery follows the commit (the run-out), not the kill | observed 2026-12-24 |
| second commit after recovery | `VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top)`, exit 0, in all three runs, and the one started during the stuck window passed too once it unblocked | observed 2026-12-24 |
| release step (`galcore-release`-like) | does not apply: nothing is orphaned once the chain runs out, and v3d has no release by id from another process | read from source |
| reboot needed | **no**. Same boot id at the start and the end. Not reflashed | observed 2026-12-24 |

**Recovered by:** the v3d hold chain running out by itself (waiting out the run-out, about 15 s after
the fenced commit). No release, no restart, no reboot.

## Evidence

Evidence directory: [`kill-recovery-rpi5-2026-12-24/`](kill-recovery-rpi5-2026-12-24/). Raw outputs were
passed through `scripts/redact-board-log.sh`. The board's work directory is shown as it was
(`/tmp/kr-q7`, removed afterwards). One transformation was made before redaction, to keep the files
small: in the debugfs plane-state lines of `kill*-state.txt` and `kill*.log`, every plane with `fb=0`
was dropped and tabs folded to spaces (the board printed all 56 planes per read; only planes 83 and
107 ever carried a framebuffer). The `<0>` marks in the stacks and `<unset>` in the v3d client lists
are the kernel's own text, not redaction.

| File | What |
| --- | --- |
| `build.txt` | commit, build command, toolchain, size, sha256 on host and board |
| `environment.txt` | date, kernel, uptime, boot id, DRM drivers, connector status, boot target, `getty@tty1`, `lsmod` names hash, v3d/vc4 `dmesg` lines, harness sha256, DRM clients, HVS display list, framebuffers |
| `detect-before.txt` | `display-guard.sh detect` before the runs: empty, no display unit active |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` |
| `fence-source-check.txt` | `drm-harness fence-source-check --fence-source v3d`: refused, exit 2 (see Preflight) |
| `fence-hold-baseline.txt` | preflight `fence-hold --fence-source v3d --hold-ms 3000` under `display-guard.sh run --drm-master`, not killed |
| `kill-run.sh` | the board-side kill helper, adapted from `kill-recovery-ok3572-c-2026-12-24/kill-run.sh` |
| `kill1.*`, `kill2.*`, `kill3.*` | the three kill runs: `.log` (helper timeline, uptime-stamped), `.txt` (harness output up to the kill), `-fd.txt` (harness fds just before the kill), `-stack.txt` (state, `wchan`, kernel stack of every thread 200 ms after the kill, then the v3d client list), `-state.txt` (debugfs plane-state polls, each stamped before and after the read), `-before-kill-v3d.txt` and `-after-v3d.txt` (v3d `clients` and `bo_stats`), `-second.txt` (second commit after the run) |
| `kill2-second-during.txt`, `kill2-during-ps-stack.txt` | the second commit started 10 ms after the kill, and a `ps` plus kernel stacks of both `drm-harness` processes taken about 5 s into the stuck window |
| `kill3.kvm` | uptimes at which the KVM still pairs of run 3 were taken |
| `kill3-after-recovery-hvs.txt` | run 3 after the recovery: helper log, debugfs state summary, HVS display list |
| `dmesg-v3d-vc4-after.txt` | v3d, vc4 and `Resetting GPU` kernel lines at the end (only boot lines) |
| `end-state.txt`, `board-tmp-before.txt`, `board-tmp-after.txt` | end state (runbook §8) and `/tmp` before and after |
| `kvm/` | eleven KVM stills, metadata stripped (`scripts/strip-photo-meta.py --check`: `CLEAN` for all) |

## Build and board

- Commit built: `e670d3536488` (tip of `main` when this item started). Built with
  `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (route `rustup`):
  aarch64 musl, static, 2377288 bytes, sha256
  `74e0104f59ace4cf374839944c05a7f37cd0f8acfd30a374c7539f2542681cf8`, the same on the board. No code
  was changed.
- Kernel `6.18.50+rpt-rpi-2712`, up about 4.8 h at the start. Not rebooted by this session: boot id
  `9fc471d0-...` at the start and the end.
- DRM: `card0` and `renderD128` driver `v3d`, `card1` driver `vc4-drm`. `card1-HDMI-A-1 status=connected
  enabled`. Run as root (`sudo -n`) over ssh.
- Fence caps: planes 48 to 668 `IN_FENCE_FD yes`; CRTCs 59, 78, 94, 106 `OUT_FENCE_PTR yes`. Frames A
  and B use planes 83 (primary) and 107 on CRTC 94.
- Display: no display server. `multi-user.target`, `getty@tty1` active, fbcon on plane 83
  (`fb=680 allocated by [fbcon]`). `display-guard.sh detect` printed nothing, and every guard
  `run` printed `DISPLAY-GUARD none` before and after.

## Preflight (read from source, then observed 2026-12-24)

| Question | Answer | Tag |
| --- | --- | --- |
| Can `fence-hold` run with v3d? | Yes. `--fence-source v3d` opens the render node, calibrates the hold chain and self-tests one job at open (`V3dSource::calibrated` in `tools/drm-harness/src/fence_source.rs`); `fence-hold` commits frame A, makes the fence (`new_fence`, which submits the hold job), commits B with it, prints `step label=fence-hold-start` and waits `--hold-ms` (`hold` in `fences.rs`) | read from source |
| Hold limit | `V3D_HOLD_LIMIT_MS` = `V3D_RUNOUT_MS` 12000 less `V3D_HOLD_MARGIN_MS` 2000 = 10000 ms. The chain is sized for `V3D_RUNOUT_FACTOR` 1.25 × 12000 = 15000 ms. A larger `--hold-ms` makes the scenario BLOCKED; 10000 was used. The limit only caps the harness's own hold, it does not act on a killed harness | read from source |
| Does the kernel's job timeout end it? | Not as a timeout: v3d's hang check (every 500 ms, `V3D_HANG_CHECK_MS`) resets only a job whose control-list addresses do not change between samples; the hold chain changes them at every block call, so it is never reset (module docs of `composition_fd::v3d`, read from `v3d_sched.c`) | read from source |
| Does closing the render node fd end the job? | No: "a job on the hardware also outlives the DRM file; only the chain's run-out ends it then" (`composition_fd::v3d` docs, design §2.2). A SIGKILL also skips the harness's `Drop`, which would release every held gate | read from source |
| So can the kill leave an unsignalled fence? | Yes, but only until the chain runs out, about `runout_ms` after the job's submit, with a plain signal (status 1). **Prediction: stuck window, then self-recovery about 15 s after the fenced commit, independent of the kill time, with no GPU reset line in `dmesg`** | read from source |
| `fence-source-check --fence-source v3d` | refused: `--fence-source: expected pvr-sw or galcore, got 'v3d'`, exit 2 (`fence-source-check.txt`). The subcommand covers the vendor sources only. The FENCE-SOURCE line therefore comes from the harness's own open in every run: `FENCE-SOURCE v3d reason=opened` and `V3D-SOURCE gen=71 block_bytes=4096 segments=1665340..1670314 segment_us=9.0 runout_ms=15000 release_ms=1.081..1.118` | observed 2026-12-24 |
| Short run | `fence-hold-baseline.txt` (hold 3000 ms): `VERDICT fence-hold PASS no latch for 3000 ms, frame A kept on its planes`, `fence_cleanup signalled_to=1 result=ok`, exit 0 | observed 2026-12-24 |

Decision: the case applies, with a predicted self-recovery. No harness change is needed (the pid was
taken with `pidof`, the harness sleeps in its event loop during the hold).

## Procedure

`kill-run.sh /tmp/kr-q7 <name> 10000 <K>`, started detached as root:

1. reads the debugfs plane state, then starts `display-guard.sh run --drm-master <state> --
   drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic --fence-source v3d
   --hold-ms 10000 fence-hold`;
2. waits for `label=fence-hold-start`, saves the v3d client list, then waits for a go-file or `K` ms
   (by `/proc/uptime`), saves the harness's fd list and sends `kill -9` to that pid;
3. 200 ms later saves the killed process's state, `wchan` and kernel stack; polls the debugfs state
   every ~20 ms (1500 reads, each stamped before and after) and whether the harness is alive every
   10 ms;
4. with `SECOND_DURING=1` (run 2) starts a second commit right after the kill: a fresh process,
   `timeout 40 drm-harness ... two-planes --seconds 1`;
5. after all that runs one more such second commit and reads the state again.

| Run | Kill after `fence-hold-start` | Second commit in the stuck window | KVM stills |
| --- | --- | --- | --- |
| `kill1` | 0.51 s (timer) | no | one pair inside the stuck window |
| `kill2` | 0.51 s (timer) | yes, started 10 ms after the kill | none |
| `kill3` | 6.61 s (go-file after a KVM pair) | no | pairs in the hold, after the kill, after the recovery, at the end |

## Results (observed 2026-12-24)

The fenced commit time is the `t_ns` of `step label=fence-hold-start` (CLOCK_MONOTONIC, printed right
after B's commit returned; it matched `/proc/uptime` within the helper's polling here). "Recovered" is
the end stamp of the last blocked debugfs read, the first read showing plane 83 off the killed
harness's framebuffer, and the uptime at which the killed pid was gone.

| Run | Fenced commit | `kill -9` | Last blocked read ends / killed pid gone | Commit to recovery | Kill to recovery | Tag |
| --- | --- | --- | --- | --- | --- | --- |
| `kill1` | 17410.402 | 17410.91 | 17425.42 / 17425.44 | 15.02 to 15.04 s | 14.51 to 14.53 s | observed 2026-12-24 |
| `kill2` | 17486.035 | 17486.54 | 17501.07 / 17501.08 | 15.04 s | 14.53 s | observed 2026-12-24 |
| `kill3` | 17547.252 | 17553.86 | 17562.29 / 17562.32 | 15.04 to 15.07 s | 8.43 to 8.46 s | observed 2026-12-24 |

The recovery came 15.02 to 15.07 s after the fenced commit in all three runs, for kills 0.5 s and
6.6 s after it. The kill time did not move it: it is the chain's run-out (`runout_ms=15000`), as the
source predicts. The hold job is submitted a few ms before B's commit (`new_fence` then
`commit_fenced`), which fits the 20 to 70 ms over 15000 (inferred). No new kernel line at all during
the session (587 lines before and after; no `Resetting GPU`), so the fence ended without a GPU reset,
as the run-out does (observed 2026-12-24; that it ended with a plain signal rather than an error is
inferred: nothing alive could read its status).

### Is the CRTC stuck? (observed 2026-12-24)

| Check | Result |
| --- | --- |
| Killed harness, 200 ms after the kill | state `D`, `wchan=__flush_work`, stack `drm_fb_release` → `drm_file_free` → `drm_release` → `__fput` → `task_work_run` → `do_exit` (`kill1-stack.txt`, `kill2-stack.txt`, `kill3-stack.txt`), the same chain as the NanoPC-T6 and STM32 pages. Its fd table was already empty, but the v3d client list still showed it on the render node (`dev 128`): the render file had not been released yet (`kill*-stack.txt`, end) |
| Harness fds just before the kill | `3 -> /dev/dri/renderD128`, `4 -> /dev/dri/card1`, four `sync_file`s (`kill*-fd.txt`) |
| Debugfs plane-state reads | the first read after the kill blocked until the recovery (`statepoll start=17410.91 end=17425.42` in `kill1-state.txt`; likewise in `kill2`, `kill3`). Plane 83 still showed the killed harness's framebuffer (`fb=685 allocated by = drm-harness`) in that read; plane 107 was already `fb=0` |
| Second commit, fresh process, started 10 ms after the kill (`kill2`) | **blocked, did not fail**: about 5 s in, it was in `D` state in `drm_modeset_lock` under `drm_mode_getconnector` (`kill2-during-ps-stack.txt`). It went ahead at the recovery: `commit ... commit_us=5630`, `VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top)`, exit 0 at 17502.14 (`kill2-second-during.txt`, `kill2.log`) |
| `display-guard` | nothing to stop or restore (`DISPLAY-GUARD none`); the guard returned 137 once the killed harness was gone |

### Does it recover, and how? (observed 2026-12-24)

- Yes, by itself, in all three runs, without a release, a restart, a module reload or a reboot.
- After the recovery fbcon is back on plane 83 (`fb=680 allocated by [fbcon]`) and the HVS display
  list scans out fbcon's buffer (`kill3-after-recovery-hvs.txt`, `dlist: 99: 0x7fc00000`, the low bits
  of fbcon's `dma_addr` in `environment.txt`).
- v3d had no client and no buffer left afterwards (`allocated bos: 0`, `kill*-after-v3d.txt`).
- The later second commit of each run passed at once: `VERDICT two-planes PASS 2 buffers on planes
  83,107 (bottom,top)`, exit 0, `commit_us` 1464 / 14801 / 15894 (`kill*-second.txt`).

Second commit VERDICT lines, as printed:

```
VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top)
```

(the same line in `kill1-second.txt`, `kill2-second-during.txt`, `kill2-second.txt` and
`kill3-second.txt`).

## KVM stills (screen observation)

Each row is a pair taken back to back; both stills of a pair show the same picture. The console stills
had their top-left text block (the issue banner with the host name and the network addresses, the
login prompt and two boot lines) blacked out before they were committed; the rest of the screen is
unchanged and the console is still recognisable by its background and cursor.

| When | KVM showed | Files | Tag |
| --- | --- | --- | --- |
| before the runs | the text console | [`kvm/0-before-console-masked.jpg`](kill-recovery-rpi5-2026-12-24/kvm/0-before-console-masked.jpg) (single) | observed 2026-12-24 |
| `kill1`, after the kill, not uptime-stamped; inside the stuck window that ended at 17425.42 by the order of the calls (inferred) | **the text console**, not frame A, while debugfs had frame A's framebuffer on plane 83 | [`kvm/1a-...`](kill-recovery-rpi5-2026-12-24/kvm/1a-kill1-stuck-window-console-masked.jpg), [`kvm/1b-...`](kill-recovery-rpi5-2026-12-24/kvm/1b-kill1-stuck-window-console-masked.jpg) | observed 2026-12-24 |
| `kill3`, in the hold, before uptime 17553.83 | **frame A**, red over green | [`kvm/2a-...`](kill-recovery-rpi5-2026-12-24/kvm/2a-kill3-hold-frame-a.jpg), [`kvm/2b-...`](kill-recovery-rpi5-2026-12-24/kvm/2b-kill3-hold-frame-a.jpg) | observed 2026-12-24 |
| `kill3`, after the kill (17553.86), by 17558.71 | **frame A** | [`kvm/3a-...`](kill-recovery-rpi5-2026-12-24/kvm/3a-kill3-after-kill-frame-a.jpg), [`kvm/3b-...`](kill-recovery-rpi5-2026-12-24/kvm/3b-kill3-after-kill-frame-a.jpg) | observed 2026-12-24 |
| `kill3`, from 17573.00, 10.7 s after the recovery (17562.3) | **still frame A**, while debugfs had fbcon back on plane 83 | [`kvm/4a-...`](kill-recovery-rpi5-2026-12-24/kvm/4a-kill3-after-recovery-still-frame-a.jpg), [`kvm/4b-...`](kill-recovery-rpi5-2026-12-24/kvm/4b-kill3-after-recovery-still-frame-a.jpg) | observed 2026-12-24 |
| end, about 17610, after run 3's second commit and with the HVS scanning out fbcon | the text console | [`kvm/5a-...`](kill-recovery-rpi5-2026-12-24/kvm/5a-end-console-masked.jpg), [`kvm/5b-...`](kill-recovery-rpi5-2026-12-24/kvm/5b-end-console-masked.jpg) | observed 2026-12-24 |

Limits of these stills:

- **The KVM picture lags the scan-out by seconds, both ways.** In `kill1` it still showed the console
  while frame A was on plane 83; in `kill3` it still showed frame A more than 10 s after debugfs had
  fbcon back. So this page times nothing from the KVM: the recovery and the "stuck" judgement come
  from debugfs, `/proc` and the second commits. This matches the NanoPC-T6 page's finding. Whether the
  lag is in the KVM or in the board not refreshing the output until something new is scanned out was
  not measured.
- The raw JPEGs of the frame A pairs have equal sizes (the first of each pair 40746 bytes, the second
  42924) but are not byte-identical. A cached frame cannot be ruled out from the bytes.
- Frame B (blue over yellow) was never photographed. Whether B was scanned out for a moment between
  the run-out and the removal of the killed harness's planes: not measured.

## What is not separated

- The fence's end status (plain signal from the run-out, or an error): inferred from the absence of a
  reset line and from the source, not read.
- Which lock the blocked second commit and the debugfs reads waited on: read from their stacks
  (`drm_modeset_lock`), not from lockdep. That the framebuffer-removal commit of the dying process
  holds them while it waits behind B's fenced commit is inferred, as on the NanoPC-T6 page.
- The order in which the dying process releases `card1` and `renderD128`: the card release ran first
  and blocked while the render file was still listed by v3d (observed). Even if the render file were
  closed first, the source says the running job would go on to its run-out (read from source).
- One session, one board, one kernel, hold 10000 ms. A holder that keeps its card file open (a
  compositor whose producer is killed) was not tested.
- The Pi 4 (`R612` kernel, no runtime PM) is its own item (`kr-rpi4`); nothing here covers it.

## Verdict lines

```
KILL-RECOVERY recovered (by itself: the v3d hold chain's run-out, about 15.0 s after the fenced commit; no release step, no reboot) observed 2026-12-24
KILL-RECOVERY rpi5 source=v3d applies=yes (stuck window bounded by the hold chain's run-out; no orphan, release step not applicable) observed 2026-12-24
KILL-RECOVERY rpi5 stuck=yes (killed harness in D in drm_fb_release, debugfs reads and a second commit blocked) observed 2026-12-24
KILL-RECOVERY rpi5 prediction=confirmed (self-recovery 15.02-15.07 s after the fenced commit, 3 runs, kills at 0.5 s and 6.6 s) observed 2026-12-24
KILL-RECOVERY rpi5 time_to_recovery=15.02-15.07 s after the fenced commit, 8.43-14.53 s after the kill observed 2026-12-24
KILL-RECOVERY rpi5 reboot_needed=no observed 2026-12-24
```

These are lines of this page, not output of a harness verdict; the harness has no kill-recovery
scenario. The first is the verdict line; the others are data lines.

## Tags used

- **observed 2026-12-24**: read from board output, `/proc`, debugfs, a harness log or a KVM still on
  that (real UTC) day.
- **screen observation**: what the KVM showed, a subset of observed (see its limits).
- **read from source** / **inferred** / **not measured**: marked where used.

## End state (observed 2026-12-24, runbook §8)

- **Display stack as found**: no display server before or after (`display-guard.sh detect` empty);
  `getty@tty1` `active` with its `agetty` process; `multi-user.target`; fbcon on plane 83 and in the HVS
  display list; `card1-HDMI-A-1` `connected` `enabled`; the KVM shows the text console
  (`kvm/5a`, `kvm/5b`, taken after debugfs showed fbcon back). `end-state.txt`.
- **No `drm-harness` process**, no task in `D` state, no v3d or vc4 client left, no v3d buffer.
- **What recovered it**: the hold chain's own run-out, in each run. No release, no compositor
  restart (there is none), no reboot (boot id `9fc471d0-...` at the start and the end), no reflash.
- The work directory `/tmp/kr-q7` and the four display-guard state files were removed. A hidden helper
  file `/tmp/.kr-tmp-before` written at the start was removed too. `ls /tmp` afterwards equals the
  listing before (`board-tmp-before.txt`, `board-tmp-after.txt`).
- `lsmod` names hash and line count (81) the same before and after; `dmesg` 587 lines before and after.
  No module, tunable, udev, seat or DRM configuration changed; no package installed.
