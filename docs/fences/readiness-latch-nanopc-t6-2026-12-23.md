# F5 readiness-latch on the NanoPC-T6 (RK3588 VOP2, panthor fence), observed 2026-12-23

One board session of `drm-harness readiness-latch` (F5) with `--fence-source panthor` on the
first NanoPC-T6 (Mali-G610, VOP2, HDMI sink captured by its NanoKVM). This is plan #482, item
`rl-nanopc-t6`. The expectations are those of
[`readiness-latch-design.md`](readiness-latch-design.md) (§4, §7, §8); the scenario is
`tools/drm-harness/src/readiness_latch.rs`. Every result below was observed 2026-12-23 (board
`date -u`, about 03:41Z to 04:02Z) unless it is tagged otherwise.

This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts
toward none of them. Whether `LatchTimeout` should be suspended while a frame waits on an
acquire fence (open question Q4) stays the owner's decision; this page does not recommend
either way.

**Short result: all three cases PASS**, that is, the board did what the design note reads from
source. That includes the note's predicted contract break: in both drop cases the engine dropped
B on its readiness timeout, the kernel still flipped the withdrawn commit after the GPU signal,
and the engine then reported `UnexpectedLatch{B}` while the screen showed frame B. A PASS here
means "matches the reading", not "the behaviour is right".

Evidence directory:
[`readiness-latch-nanopc-t6-2026-12-23/`](readiness-latch-nanopc-t6-2026-12-23/) (raw outputs,
redacted with `scripts/redact-board-log.sh`; the board's work directory is shown as `<dir>`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, `getty@tty1`, `lsmod` hash, panthor `dmesg` before the session |
| `fence-caps.txt` | `drm-harness fence-caps` |
| `readiness-latch.txt`, `readiness-latch-trace.txt` | the verdict run: `readiness-latch --fence-source panthor --hold-ms 3000 --latch-timeout-ms 1500 --trace ...`, under `display-guard.sh run --drm-master` |
| `exit-status.txt` | exit status of the verdict run |
| `fence-timeout.txt` | the optional F4 reference run with the same H and L |
| `fence-order.txt` | `check-fence-order.sh` on `readiness-latch.txt` (see "Order check") |
| `dmesg-panthor-session.txt` | panthor `dmesg` lines after the session (read only) |
| `after.txt` | display state, `getty@tty1`, `lsmod` hash, `drm-harness` processes after the session |
| `kvm/` | the KVM runs (`kvm1` to `kvm3`), their pause logs, the helper `kvm-run.sh`, and three KVM stills |

## Build and board

- Commit built: `28a6ad92d4ec` (tip of `main` when this item started, with the F5 harness and the
  page check merged). Built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness
  --bin drm-harness` on the task machine: aarch64 musl, static (`file`: ELF 64-bit LSB
  executable, ARM aarch64, statically linked). The image had the target and the linker.
- Kernel `6.18.55-current-rockchip64` (Armbian), the same as the 2026-12-19 session. Up about
  6.9 h at the start; not rebooted by this session.
- DRM: `card0` driver `rockchip-drm`, `card1` and `renderD128` driver `panthor`.
  `card0-HDMI-A-1 status=connected enabled`, `card0-HDMI-A-2 disconnected`. Before the session
  `vop2/summary` showed `Video Port0: ACTIVE`, HDMI-A-1, `1920x1080p60`, one XR24 plane (fbcon).
- Fence caps: planes 33, 39, 45, 51, 57, 63, 69, 75 `IN_FENCE_FD yes`; CRTCs 81, 82
  `OUT_FENCE_PTR yes`. A and B use planes 57 and 63 (1920x1080 and 960x540 at 480,270).
- No display server: every `display-guard.sh` stop and restore printed `DISPLAY-GUARD none`
  (nothing was active, nothing was stopped). `getty@tty1.service` was `active` before and after.
  No other GL client ran during the session.

Parameters, as the harness printed them (`readiness-latch.txt`):

```
readiness_latch_params source=panthor hold_ms=3000 latch_timeout_ms=1500 readiness_timeout_ms=1000,2000,4500 above_hold_default=true hold_limit_ms=4000 margin_ms=500 drop_tolerance_ms=100 report_tolerance_ms=100
```

H = 3000 ms, L = 1500 ms in all three cases, R = 1000 / 2000 / 4500 ms. These R are the note's
§7 proposals for panthor. The note's table lists L = 2000 for `below-latch` and L = 1000 for
`above-latch`; the harness takes one L for all cases (the first `--latch-timeout-ms` value), and
this item fixes L = 1500. Every §7 margin still holds: `R + 500 <= L` (1500 <= 1500),
`L + 500 <= H`, `L + 500 <= R` (2000 <= 2000), `R + 500 <= H`, and `R >= H + 1000` (4500 >=
4000). R = 4500 also stays at the note's recommended bound for panthor (below the job end of about
5000 ms).

## Verdict run

```
FENCE-SOURCE panthor reason=opened
VERDICT readiness-latch-below-latch PASS H=3000 L=1500 R=1000: Dropped{B} at t_fwp+R+0ms (buffers TimedOut), no LatchTimeout{B}, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +15ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-latch PASS H=3000 L=1500 R=2000: Dropped{B} at t_fwp+R+11ms (buffers TimedOut), one LatchTimeout{B} at t_submit+L+6ms before the drop, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +15ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-hold PASS H=3000 L=1500 R=4500: one LatchTimeout{B} at t_submit+L+6ms while held, no drop up to t_fwp+R+100ms, Presented{B} +16ms after the signal (engine and screen agree)
```

Exit status 0 (`exit-status.txt`). The `fence_cleanup` record reads `signalled_to=3 result=ok`.
In each case `fence_state_before_signal=pending`, so panthor's own limit did not fire before the
signal (note §8 BLOCKED rule 5 did not apply).

Times from the `readiness_latch` records (engine ticks in ms, monotonic ns converted to ms;
observed 2026-12-23):

| Case | `fwp_tick` / `submit_tick` | `LatchTimeout{B}` | `Dropped{B}` | signal to `UnexpectedLatch{B}` / `Presented{B}` | signal to kernel flip timestamp | `flip_sequence` |
| --- | --- | --- | --- | --- | --- | --- |
| below-latch | 47 / 47 | none (`latch_timeouts=0`) | tick 1047 = `t_fwp+R+0`; 1000.504 ms after `finish_write_pending` | `UnexpectedLatch{B}` 15.823 ms | 15.629 ms | 1490120 |
| above-latch | 3114 / 3114 | tick 4620 = `t_submit+L+6` (`latch_timeouts=1`) | tick 5125 = `t_fwp+R+11`, 505 ticks after the report | `UnexpectedLatch{B}` 15.362 ms | 15.171 ms | 1490304 |
| above-hold | 6180 / 6181 | tick 7687 = `t_submit+L+6` (`latch_timeouts=1`) | none, watched to tick 10801 (`t_fwp+R+100` = 10780) | `Presented{B}` 15.469 ms | 15.202 ms | 1490488 |

The trace (`readiness-latch-trace.txt`) agrees: `dropped ... sub=2 reason=replaced` at 1047 and
`released buf=3`, `buf=4`; `latch_timeout sub=4` at 4620, then `dropped sub=4 reason=replaced`
at 5125; `latch_timeout sub=6` at 7687, then `latched sub=6` at 9197. There is no `latched` for
sub 2 or sub 4: the engine never presented a dropped B.

`backend_latch_timeout_logged=true` in all three cases: the DRM backend's own 1 s latch timer
(`DrmFailure::LatchTimeout`, note S15) fired during each 3000 ms hold, including the two cases
whose submission the engine had already dropped. That is a backend log line, not the engine's
`DisplayEvent::LatchTimeout`, and it is what the note reads (S15, inferred there).

## Observed against the design note, per case

The "Expected" column is the note's §4 reading (read from source for the engine rows, inferred
for the kernel and screen rows). "Kernel side" is the harness's `kernel_flip` (the backend saw the
page-flip event of B's commit) and the flip time stamp. "Screen" is a KVM observation from the
separate `kvm2` run (see "KVM stills"), tagged as such.

### below-latch (R=1000 < L=1500 < H=3000)

| Point | Expected (note §4.1) | Observed 2026-12-23 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R`, trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+0`, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | no | no (`latch_timeouts=0`) | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` | `presented_tick=none`; `UnexpectedLatch{B}` 15.8 ms after the signal; `latched_after_signal=false` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip 15.6 ms after the signal | yes |
| Screen | B shown while the engine says A | frame B (blue over yellow) on the KVM with the harness paused right after the signal (screen observation, `kvm2`) | yes |

### above-latch (L=1500 < R=2000 < H=3000)

| Point | Expected (note §4.2) | Observed 2026-12-23 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R`, after the report; trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+11`, 505 ms after the report, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | once, at `t_submit+L`, before the drop | once (`latch_timeouts=1`), `t_submit+L+6` | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` | `presented_tick=none`; `UnexpectedLatch{B}` 15.4 ms after the signal | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip 15.2 ms after the signal | yes |
| Screen | B shown while the engine says A | frame B on the KVM with the harness paused right after the signal (screen observation, `kvm2`) | yes |

### above-hold (L=1500 < H=3000 < R=4500)

| Point | Expected (note §4.3) | Observed 2026-12-23 | Match |
| --- | --- | --- | --- |
| Drop reason | none | none (`dropped=false`, `readiness_after=none`), watched to `t_fwp+R+121` ticks | yes |
| `LatchTimeout` reported | once, at `t_submit+L`, before the signal | once, `t_submit+L+6`, while held | yes |
| Latched after signal, engine | `Presented{B}`; `readiness_signalled` then 0 | `Presented{B}` 15.5 ms after the signal; `readiness_signalled_after=0` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip 15.2 ms after the signal | yes |
| Screen | B shown, engine and screen agree | frame B on the KVM with the harness paused right after the signal (screen observation, `kvm2`) | yes |

## Reference: F4 `fence-timeout`, same H and L

`fence-timeout --fence-source panthor --hold-ms 3000 --latch-timeout-ms 1500` (`fence-timeout.txt`,
exit 0). Quoted inline so that the page keeps only the three F5 verdict lines:
`fence-timeout PASS below L=1500ms: timeout_reported=yes latched_after_signal=yes
second_timeout=no; above L=6000ms: timeout_reported=no latched_after_signal=yes
second_timeout=no`. It repeats the 2026-12-19 result: with no readiness timeout the engine
reports the false `LatchTimeout`, B stays pending and latches after the signal. F5's
`above-hold` is the same run with R = 4500 added, and R did not change that outcome.

## KVM stills (screen observation)

A KVM screenshot from here takes seconds, longer than the about 60 ms that frame B stays on screen
after the signal in the drop cases (the next case presents a new frame A). So the stills come
from separate runs of the same command, `kvm/kvm-run.sh`: it runs the harness under
`display-guard.sh run --drm-master`, waits for a step label in the output, sends `SIGSTOP` to
`drm-harness` at once, and sends `SIGCONT` when told to. The kernel flips B by itself after the
signal, so the pause keeps on screen what the kernel shows. The pauses break the harness's
timing, so **every verdict of the KVM runs is a FAIL by construction** (for example
`UnexpectedLatch{B} 21219 ms after the signal, over 1000 ms`) and none of them is a result. Those
lines stay in `kvm/kvm*.txt`.

| Run | Pause at | What the KVM showed | Kernel state read during the pause | File | Tag |
| --- | --- | --- | --- | --- | --- |
| `kvm1` | each `-signalled` step | not usable: the one screenshot returned the console, and it is not known whether it fell inside a pause (no uptime bracket; each pause of this first helper version ended after 120 s) | none | not committed (console text) | observed 2026-12-23 |
| `kvm2` | `readiness-latch-below-latch-signalled` | 1st screenshot: the console (stale, see below); 2nd: **frame B, blue over yellow** | planes 57 and 63 on video_port0 with framebuffers 95 and 96 "allocated by drm-harness"; harness state `T` | [`kvm/below-latch-after-signal.jpg`](readiness-latch-nanopc-t6-2026-12-23/kvm/below-latch-after-signal.jpg) | observed 2026-12-23 |
| `kvm2` | `readiness-latch-above-latch-signalled` | **frame B** (both screenshots) | framebuffers 98 and 99; harness state `T` | [`kvm/above-latch-after-signal.jpg`](readiness-latch-nanopc-t6-2026-12-23/kvm/above-latch-after-signal.jpg) | observed 2026-12-23 |
| `kvm2` | `readiness-latch-above-hold-signalled` | **frame B** (both screenshots) | framebuffers 102 and 103; harness state `T` | [`kvm/above-hold-after-signal.jpg`](readiness-latch-nanopc-t6-2026-12-23/kvm/above-hold-after-signal.jpg) | observed 2026-12-23 |
| after the session | none | the board's text console, with the new `job timeout` line at uptime 25950.725 at the bottom | `vop2/summary`: one XR24 plane (fbcon) | not committed (console text) | observed 2026-12-23 |

What the screen shows, per case (screen observation, observed 2026-12-23): after the GPU
signal, **frame B appeared in all three cases**, including `below-latch` and `above-latch`, where
the engine had dropped B and still considered frame A current. So in the two drop cases the
engine and the screen disagreed, as the note reads (§4.1, §4.2 "Agreement").

Limits of these stills:

- The KVM's first screenshot after a change can return an older picture: in the first `kvm2`
  pause it returned the console while debugfs showed the harness's framebuffers on planes 57 and
  63. The next screenshot showed B. The final console picture carried a `dmesg` line written
  during the session, so the capture was live by then.
- Frame A was not captured in this session (the hold phases are too short for a screenshot from
  here and are not paused). That A stays on screen during a panthor hold is the 2026-12-19 page's
  F1 still, not repeated here.
- The three pictures look the same, because B is the same picture in each case. Each case uses
  new buffers, and the debugfs framebuffer ids changed between pauses (95/96, 98/99, 102/103),
  so each still comes from a new flip (inferred from the ids). The ids are not mapped to A or B
  by the harness log; that B is shown comes from the picture.
- The stills carry no text and nothing that identifies the board. Their JPEG metadata was removed
  with `scripts/strip-photo-meta.py`; `--check` reports `CLEAN`.

### Unplanned observation in `kvm3`: panthor's own end during a paused hold

`kvm3` was meant to pause on frame A first (label `readiness-latch-below-latch-a`), to show the
KVM change from A to B. The helper saw the label only after B's fenced commit (the `-a` and
`-start` steps are 4 ms apart), so the harness was paused **inside** the `below-latch` hold with
the panthor fence unsignalled. Observed 2026-12-23:

- The kernel ended the waiting job: `job timeout: pid=672429, comm=drm-harness, seqno=1` at uptime
  25950.725, about 6.1 s after the paused commit (`-start` at 25944.625).
- While the harness was still paused, the KVM showed frame B and debugfs showed framebuffers 95
  and 96 on planes 57 and 63. So VOP2 flipped the commit once the fence ended with an error; no
  signal had been sent. This matches the note's §5 row "the source's own end, panthor" for the
  kernel (inferred there from S16); here it is a screen observation and a debugfs read of one
  accidental case, not a scenario result.
- After `SIGCONT` the harness's signal failed with `EINVAL` and every later case failed with
  `create a fence: Invalid argument (os error 22)` (`kvm/kvm3.txt`). The panthor group could not
  be used again after its job timed out. These FAIL lines are caused by the pause, not results.

## dmesg panthor lines (read only)

`dmesg-panthor-session.txt`, after the session, boot lines left out:

```
[21327.176049] panthor fb000000.gpu: [drm] job timeout: pid=544780, comm=drm-harness, seqno=2
[25950.725060] panthor fb000000.gpu: [drm] job timeout: pid=672429, comm=drm-harness, seqno=1
```

- The first line was already there before this session (`environment.txt`; uptime 21327 s is
  before this session started at about 24828 s). It is from an earlier task.
- The second is the `kvm3` pause above. The verdict run, `kvm1`, `kvm2` and the F4 reference run
  wrote no panthor line: no job timed out in them, and there was no fault or reset line.

## Order check

`check-fence-order.sh` on `readiness-latch.txt` printed `FENCE-ORDER total=3 violations=3`,
with `no latched record` for each case (exit 1, `fence-order.txt`). The script pairs each
`FENCE-SIGNAL` with a `latched` record in the harness output; F5 polls the engine in its own loop
and prints no such record, so the script cannot judge F5 output. This is a tool gap, not a flip
before a signal. From the `readiness_latch` records, the kernel's flip time stamp came 15.629,
15.171 and 15.202 ms **after** `signal_ns` in the three cases (observed 2026-12-23). No code was
changed here; the gap is listed for the planner.

## Tags used

- **observed 2026-12-23**: read from the board output, the harness log, debugfs or a KVM still on
  that day.
- **screen observation**: what the KVM showed, a subset of observed.
- **read from source** / **inferred**: as in the design note, marked where used.

## Not measured

- Whether a commit on the same CRTC between the drop and the flip returns `-EBUSY` (note S17,
  the optional `ebusy_before_flip` probe): the harness does not implement it.
- Frame A on screen during the F5 holds (see "KVM stills").
- The screen in the verdict run itself: its record says `screen=unobserved`; the stills come from
  the paused `kvm2` run of the same command.
- Console and power were not leased and not needed.

## Leaving the board as found

- `display-guard.sh` stopped nothing (`DISPLAY-GUARD none` on every stop and restore, five runs),
  so there was nothing to restore. `getty@tty1.service` was `active` after every run and at the
  end (`after.txt`).
- After the session: `card0-HDMI-A-1` `connected` `enabled`; `vop2/summary` `Video Port0:
  ACTIVE`, HDMI-A-1, `1920x1080p60`, one XR24 plane (fbcon); the KVM showed the text console.
- `lsmod` hash and line count (101) identical before and after; no module was loaded or unloaded.
  No tunable, udev, seat or DRM configuration was written; no package was installed; the board was
  not rebooted.
- No `drm-harness` process left. The work directory under `/tmp` and the display-guard state files
  were removed; the `/tmp` listing afterwards had the same three entries as before, and the `/root`
  listing hash matched the one from before.
