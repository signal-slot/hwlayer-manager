# F5 readiness-latch on the Raspberry Pi 5 (BCM2712, V3D 7.1, vc4 display) with `--fence-source v3d`, with KVM stills, observed 2026-12-24

One board session of drm-harness F5 `readiness-latch`: the engine's readiness timeout against its
latch timeout, on a commit that the display holds on a real GPU in-fence (a v3d render job held by
CPU stores). Plan #485, item `rl-rpi5`. The expectations are those of
[`readiness-latch-design.md`](readiness-latch-design.md) (§4, §7, §8); the scenario is
`tools/drm-harness/src/readiness_latch.rs`. The procedure follows the reTerminal F5 page
[`readiness-latch-reterminal-2026-12-23.md`](readiness-latch-reterminal-2026-12-23.md) (same
source) and, for the board, [`v3d-producer-run-rpi5-2026-12-20.md`](v3d-producer-run-rpi5-2026-12-20.md).
The KVM method follows [`readiness-latch-nanopc-t6-2026-12-23.md`](readiness-latch-nanopc-t6-2026-12-23.md).

Every result below was observed 2026-12-24 (board `date -u`: verdict session
`Thu 24 Dec 03:12:27 UTC 2026` to `03:12:56 UTC`, KVM runs and after-state up to `03:24:34 UTC`)
unless it is tagged otherwise.

This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of
them. Whether `LatchTimeout` should be suspended while a frame waits on an acquire fence (open
question Q4) stays the owner's decision. Nothing here decides it, and this page recommends
neither answer.

**Short result: all three cases PASS.** That means the board did what the design note reads from
source. It does not mean the behaviour is right. In both drop cases that reading includes the
contract break of the note's S10. The engine drops B on its readiness timeout. The kernel still flips
the held commit after the signal, and the engine then reports `UnexpectedLatch{B}`. In the paused
KVM runs, the screen showed frame B after the signal in all three cases, including the two in which
the engine had dropped B and still took A as current. This is recorded as a finding, not as correct
behaviour.

Evidence directory: [`readiness-latch-rpi5-2026-12-24/`](readiness-latch-rpi5-2026-12-24/) holds the raw outputs, passed through
`scripts/redact-board-log.sh`. The board's scratch directory is shown as `<dir>`. The KVM stills
are under [`readiness-latch-rpi5-2026-12-24/kvm/`](readiness-latch-rpi5-2026-12-24/kvm/).

| File | What |
| --- | --- |
| `environment.txt` | date, kernel, uptime, DRM drivers, connector status, boot target, `getty@tty1`, `lsmod` hash, kernel log line counts, harness hash |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` |
| `detect-before.txt` | `display-guard.sh detect` before the runs (empty: no display unit active) |
| `readiness-latch.txt`, `readiness-latch-trace.txt` | the verdict run and its trace |
| `exit-status.txt` | per-step exit status of the verdict session |
| `fence-timeout.txt` | the F4 reference run with the same H and L |
| `fence-order.txt` | `check-fence-order.sh` on `readiness-latch.txt` (see "Order check") |
| `dmesg-before.txt`, `dmesg-after.txt`, `dmesg-diff.txt` | v3d and `Resetting GPU` kernel lines before and after the verdict session; the diff is empty |
| `after.txt` | the state after all runs: connectors, `getty@tty1`, `lsmod` hash, kernel log lines, `drm-harness` processes, the HVS display list and framebuffers |
| `session.sh` | the board-side script of the verdict session |
| `kvm/` | the three KVM runs (`kvm1` to `kvm3`: harness output, pause log), the HVS reads of `kvm3` (`kvm3.hvs`), the helper `kvm-run.sh` and eight KVM stills |

## Verdict lines, as printed

From [`readiness-latch.txt`](readiness-latch-rpi5-2026-12-24/readiness-latch.txt) (harness exit 0,
`readiness-latch 0` in `exit-status.txt`):

```
FENCE-SOURCE v3d reason=opened
V3D-SOURCE gen=71 block_bytes=16384 segments=418274 segment_us=35.9 runout_ms=15000 release_ms=0.573
readiness_latch_params source=v3d hold_ms=5000 latch_timeout_ms=2500 readiness_timeout_ms=1500,4000,7000 above_hold_default=false hold_limit_ms=10000 margin_ms=500 drop_tolerance_ms=100 report_tolerance_ms=100
```

VERDICT readiness-latch-below-latch PASS H=5000 L=2500 R=1500: Dropped{B} at t_fwp+R+2ms (buffers TimedOut), no LatchTimeout{B}, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +15ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-latch PASS H=5000 L=2500 R=4000: Dropped{B} at t_fwp+R+9ms (buffers TimedOut), one LatchTimeout{B} at t_submit+L+5ms before the drop, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +15ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-hold PASS H=5000 L=2500 R=7000: one LatchTimeout{B} at t_submit+L+4ms while held, no drop up to t_fwp+R+100ms, Presented{B} +14ms after the signal (engine and screen agree)

The three lines are quoted at line start, exactly as the harness printed them. The words "engine and
screen disagree/agree" in them are the harness's own reading of its log. The verdict run's record
says `screen=unobserved`; the pictures come from the separate KVM runs below.

Parameters: `H=5000`, `L=2500`, `R=1500,4000,7000`. These are the note's §7 proposal for v3d (the
reTerminal row), and this page takes them unchanged. The v3d job timeout did not force anything
else. The harness's v3d hold limit is 10000 ms (`hold_limit_ms=10000`), the hold chain is sized to
run out after about 15000 ms (`runout_ms=15000`), and H = 5000 is well below both. Every §7 margin
holds: `R + 500 <= L` (2000 <= 2500) and `L + 500 <= H` for `below-latch`; `L + 500 <= R` (3000 <=
4000) and `R + 500 <= H` (4500 <= 5000) for `above-latch`; `L + 500 <= H` and `R >= H + 1000` (7000
>= 6000) for `above-hold`. R = 7000 also stays below the note's recommended bound of 10000 ms for
v3d. `fence_state_before_signal=pending` in all three cases, so the v3d run-out never ended a fence
before the harness signalled it (BLOCKED rule 5 of §8 did not apply). The `fence_cleanup` record
reads `signalled_to=3 result=ok`.

## Per-case comparison with the design note

Times are engine ticks (ms) from the `readiness_latch` records. Signal-relative times are from the
monotonic ns fields: `presented_ns` / `unexpected_latch_ns` and the page-flip event time stamp
(`flip_timestamp_ns`), each minus `signal_ns`. `d = submit_tick - fwp_tick`. All values were
observed 2026-12-24.

| Case | `fwp_tick` / `submit_tick` (`d`) | `LatchTimeout{B}` | `Dropped{B}` | signal to `UnexpectedLatch{B}` / `Presented{B}` | signal to kernel flip time stamp | `flip_sequence` |
| --- | --- | --- | --- | --- | --- | --- |
| below-latch | 14 / 14 (0) | none (`latch_timeouts=0`) | tick 1516 = `t_fwp+R+2` | `UnexpectedLatch{B}` 14.890 ms | 15.539 ms | 878136 |
| above-latch | 5048 / 5048 (0) | tick 7553 = `t_submit+L+5` (`latch_timeouts=1`) | tick 9057 = `t_fwp+R+9`, 1504 ticks after the report (note: about `R - L - d` = 1500) | `UnexpectedLatch{B}` 14.381 ms | 15.023 ms | 878438 |
| above-hold | 10082 / 10082 (0) | tick 12586 = `t_submit+L+4` (`latch_timeouts=1`) | none, watched to tick 17202 (`t_fwp+R+100` = 17182) | `Presented{B}` 14.163 ms | 14.792 ms | 878740 |

The trace ([`readiness-latch-trace.txt`](readiness-latch-rpi5-2026-12-24/readiness-latch-trace.txt),
37 lines, `failed=0`) agrees with the table. It has `dropped sub=2 reason=replaced` at 1516,
`latch_timeout sub=4` at 7553 and then `dropped sub=4 reason=replaced` at 9057, and
`latch_timeout sub=6` at 12586 and then `latched sub=6` at 15096. There is no `latched` for sub 2 or
sub 4: the engine never presented a dropped B.

### below-latch (R=1500 < L=2500 < H=5000)

| Point | Expected (note §4.1) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R` within 100 ms, trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+2`, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | no | no (`latch_timeouts=0`, `latch_timeout_reported=false`) | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` within 1000 ms | `presented_tick=none`; `UnexpectedLatch{B}` 14.9 ms after the signal; `latched_after_signal=false`; `readiness_signalled_after=0` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 15.5 ms after the signal | yes |
| Latched after signal, screen | B shown while the engine says A | frame B on the KVM after A, both in paused runs (`kvm2` and `kvm3`; screen observation). During the `kvm3` pause after the signal, the HVS display list scanned out B's framebuffers (`kvm3.hvs`) | yes |

### above-latch (L=2500 < R=4000 < H=5000)

| Point | Expected (note §4.2) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R` within 100 ms, **after** the report; trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+9`, 1504 ms after the report, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | once, at `t_submit+L` within 100 ms, before the drop; no second report | once (`latch_timeouts=1`), at `t_submit+L+5` | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` | `presented_tick=none`; `UnexpectedLatch{B}` 14.4 ms after the signal; `latched_after_signal=false` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 15.0 ms after the signal | yes |
| Latched after signal, screen | B shown while the engine says A | frame B on the KVM after this case's A (`kvm3`; screen observation); HVS scanned out B's framebuffers during the pause (`kvm3.hvs`) | yes |

### above-hold (L=2500 < H=5000 < R=7000)

| Point | Expected (note §4.3) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | none, up to `t_fwp+R+100` | none (`dropped=false`, `readiness_after=none`), watched to `t_fwp+R+120` ticks | yes |
| `LatchTimeout` reported | once, at `t_submit+L`, before the signal | once (`latch_timeouts=1`), at `t_submit+L+4`, while held | yes |
| Latched after signal, engine | `Presented{B}` after the signal, within 1000 ms; `readiness_signalled` then 0; no `UnexpectedLatch` | `Presented{B}` 14.2 ms after the signal; `latched_after_signal=true`; `readiness_signalled_after=0`; `unexpected_latch=none` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 14.8 ms after the signal | yes |
| Latched after signal, screen | B shown, engine and screen agree | frame B on the KVM after this case's A (`kvm3`; screen observation); HVS scanned out B's framebuffers during the pause (`kvm3.hvs`) | yes |

Further points, observed 2026-12-24 unless tagged:

- **Backend log line (note S15).** `backend_latch_timeout_logged=true` in all three cases. The DRM
  backend's own 1 s latch timer logged `DrmFailure::LatchTimeout` during each 5000 ms hold,
  including the two holds whose submission the engine had already dropped. This is a backend log
  line, not the engine's `DisplayEvent::LatchTimeout`. It is what the note infers.
- **`-EBUSY` between drop and flip** (note S17): not measured. The harness does not implement the
  optional `ebusy_before_flip` probe.
- **GPU resets.** None: `dmesg-diff.txt` is empty, and the kernel log stayed at 719 lines from the
  start of the session to the end of all runs (`environment.txt`, `after.txt`).
- **Same as the reTerminal (observed 2026-12-23 there).** All three verdicts and every qualitative
  point match the reTerminal run with the same H, L and R. Signal-to-flip is about 15 ms here
  against 2 to 10 ms there. Why is not measured.

## Reference: F4 `fence-timeout` with the same H and L

`fence-timeout --device /dev/dri/card1 --fence-source v3d --hold-ms 5000 --latch-timeout-ms 2500`
([`fence-timeout.txt`](readiness-latch-rpi5-2026-12-24/fence-timeout.txt), exit 0). Rep 2's L is the
default `hold*2` = 10000 ms. Quoted inline so that the page keeps only the three F5 verdict lines:
`fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes
second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes
second_timeout=no`. With no readiness timeout, the engine reports the false `LatchTimeout`, B stays
pending and B latches after the signal. F5's `above-hold` is this run's rep 1 with R = 7000 added,
and R did not change that outcome.

## KVM stills (screen observation)

The verdict run itself was not photographed. Its holds are 5 s long, and in the drop cases B stays
on screen for about 20 ms after the signal before the next case shows a new A. A NanoKVM
screenshot takes seconds, and in this session the capture lagged the board by under 9 s to more
than 85 s, growing over the session (see "Limits"). So the stills come from separate runs of the
same command (same device, source, H, L and R), through
[`kvm/kvm-run.sh`](readiness-latch-rpi5-2026-12-24/kvm/kvm-run.sh). The helper runs the harness under
`display-guard.sh run --drm-master`. When a listed step label appears in the output, it sends
`SIGSTOP` to `drm-harness`, and it sends `SIGCONT` when told to. The kernel flips B by itself after
the signal, so a pause right after the signal keeps on screen what the kernel shows. A pause inside
a hold (B committed on an unsignalled v3d fence) ends by itself 12.5 s after the stop, before the v3d
hold chain runs out at about 15 s. The pauses break the harness's timing, so **every verdict of the
KVM runs is a FAIL or an error by construction**, and none of them is a result. Those lines stay in
`kvm/kvm*.txt`.

Which framebuffers are A and which are B: in each case the harness allocates A's two buffers first
and B's two next (buffers 1/2 then 3/4 in the `assign` lines). The HVS display list
(`/sys/kernel/debug/dri/1/hvs_dlists`, read only) was read in each `kvm3` pause and compared with
the `framebuffer` debugfs file (`kvm/kvm3.hvs`). At each `-a` pause it scanned out the newer case's
first pair (for example framebuffers 681/687 at `above-latch-a`). At each `-signalled` pause it
scanned out the second pair (688/689 for `above-latch`, 692/693 for `above-hold`, 685/686 for
`below-latch`). The atomic `state` file does not help here, because it already names B's
framebuffers while B is still held (seen in `kvm1`).

| Run | Pauses at | Still | What the KVM showed | Board side during the pause | Tag |
| --- | --- | --- | --- | --- | --- |
| before the session | none | not committed (the console shows the board's network address) | the text console with the login prompt | no harness running | observed 2026-12-24 |
| `kvm1` | `below-latch-start` (held), then `-signalled` | none | the text console during the whole held pause (two screenshots, capture lag) | planes 83 and 107 named framebuffers 685/686 "allocated by drm-harness" | observed 2026-12-24; not usable |
| `kvm2` | `below-latch-start`, 12.5 s, inside the hold (B committed, v3d fence unsignalled) | [`kvm/kvm2-below-latch-held-frame-a.jpg`](readiness-latch-rpi5-2026-12-24/kvm/kvm2-below-latch-held-frame-a.jpg) | **frame A, red over green**, taken between board uptime 14784.0 and 14791.5 s, inside the pause (14782.53 to 14795.03) | harness state `T` | observed 2026-12-24 |
| `kvm2` | `below-latch-signalled` (after the signal) | [`kvm/kvm2-below-latch-after-signal-frame-b.jpg`](readiness-latch-rpi5-2026-12-24/kvm/kvm2-below-latch-after-signal-frame-b.jpg) | two screenshots still showed A (capture lag), then **frame B, blue over yellow**, taken between uptime 14807.3 and 14822.3 s, inside the pause (14795.06 to 14822.41) | harness state `T` | observed 2026-12-24 |
| `kvm2` | `above-latch-start`, `above-latch-signalled`, `above-hold-start`, `above-hold-signalled` | none committed | B in every screenshot: this case's A was never captured (lag longer than the 12.5 s held pause), so a B picture cannot be told from the previous case's B | not read | observed 2026-12-24; not measured for these cases |
| `kvm3` | `below-latch-a` (A presented, B's fence not yet created), then `-signalled` | [`kvm/kvm3-below-latch-frame-a.jpg`](readiness-latch-rpi5-2026-12-24/kvm/kvm3-below-latch-frame-a.jpg), [`kvm/kvm3-below-latch-after-signal-frame-b.jpg`](readiness-latch-rpi5-2026-12-24/kvm/kvm3-below-latch-after-signal-frame-b.jpg) | **A**, then after the signal A twice more, then **B** | at `-signalled`: HVS scanned out 685/686 (B) | observed 2026-12-24 |
| `kvm3` | `above-latch-a`, then `-signalled` | [`kvm/kvm3-above-latch-frame-a.jpg`](readiness-latch-rpi5-2026-12-24/kvm/kvm3-above-latch-frame-a.jpg), [`kvm/kvm3-above-latch-after-signal-frame-b.jpg`](readiness-latch-rpi5-2026-12-24/kvm/kvm3-above-latch-after-signal-frame-b.jpg) | the old B twice (lag), then **A**; after the signal A twice more, then **B** | at `-a`: 681/687 (A); at `-signalled`: 688/689 (B) | observed 2026-12-24 |
| `kvm3` | `above-hold-a`, then `-signalled` | [`kvm/kvm3-above-hold-frame-a.jpg`](readiness-latch-rpi5-2026-12-24/kvm/kvm3-above-hold-frame-a.jpg), [`kvm/kvm3-above-hold-after-signal-frame-b.jpg`](readiness-latch-rpi5-2026-12-24/kvm/kvm3-above-hold-after-signal-frame-b.jpg) | the old B twice (lag), then **A**; after the signal A twice more, then **B** | at `-a`: 690/691 (A); at `-signalled`: 692/693 (B) | observed 2026-12-24 |
| after the session | none | not committed (console, network address) | B in three screenshots up to a few minutes after the harness ended (lag); then, read at board uptime 15541.0 s (the last run ended at about 15377 s), **the text console with the login prompt, as before the session** | `after.txt`: HVS scans out framebuffer 680 (`[fbcon]`), no harness framebuffer left | observed 2026-12-24 |

In `kvm3` the holds themselves ran unpaused, so B was committed, held and dropped in time (drop
ticks `t_fwp+R` within a few ms, `fence_state_before_signal=pending` in `kvm/kvm3.txt`). Only the
moments before the fence and after the signal were stretched. So the `kvm3` order "A, then B after
the signal" is the order of the verdict run, with longer gaps.

What the screen shows, per case (screen observation, observed 2026-12-24):

- **below-latch and above-latch (drop cases):** frame B appeared on the screen after the signal,
  following this case's A, while the engine had dropped B and still took A as current. The engine
  and the screen disagreed, as the note reads (§4.1, §4.2 "Agreement"). The same frame B is on
  screen per the HVS display list during the pause.
- **above-hold:** frame B appeared after the signal, and the engine presented it. The engine and
  the screen agree (§4.3).
- **Frame A while held:** observed only in `below-latch` (`kvm2`, a held pause with B's commit
  pending on the unsignalled fence). For `above-latch` and `above-hold`, A held during the hold is
  not measured. Their `kvm3` A stills are from before B's fenced commit, and the 12.5 s held pause
  of `kvm2` was shorter than the capture lag.

Limits of these stills:

- **Capture lag.** The KVM showed a changed picture between under 9 s (`kvm2`, first A) and more
  than 85 s (`kvm3`, `above-hold-a`: A was committed at uptime 15155.98 and first seen after
  15242.2) after the board changed. After the last run it showed B for minutes after the board was
  back on fbcon, and showed the console about 160 s or more after the harness ended. The 2026-12-20 page saw about 10 s on this KVM (observed
  2026-12-20). The pictures therefore give the **order** of what was on screen, not its time. That
  B followed this case's A comes from the order of the pictures within one run. That it is B's flip
  of this case also rests on the HVS reads during the same pause. The timing of the flip comes from
  the harness log only.
- The stills of a kind look the same, because A and B are the same pictures in every case. Which
  case a still belongs to comes from the order of the screenshots and the pause log
  (`kvm/kvm*.kvm`), not from the picture.
- The stills carry no text and nothing that identifies the board. Console screenshots are not
  committed, because they show the board's network address. JPEG metadata was removed with
  `scripts/strip-photo-meta.py`; `--check` reports `CLEAN` for all eight.

## Order check

`check-fence-order.sh` on `readiness-latch.txt` printed `FENCE-ORDER total=3 violations=3`, with
`no latched record` for each case (exit 1,
[`fence-order.txt`](readiness-latch-rpi5-2026-12-24/fence-order.txt)). The script pairs each
`FENCE-SIGNAL` with a `latched` record in the harness output. F5 polls the engine in its own loop
and prints no such record, so the script cannot judge F5 output. The same happened on the NanoPC-T6
(observed 2026-12-23 there). This is a tool gap, not a flip before a signal. The `readiness_latch`
records put the kernel's flip time stamp 15.539, 15.023 and 14.792 ms **after** `signal_ns`
(observed 2026-12-24).

## Build and board

- Commit built: `a82c8ee5a28e` (tip of `main` when this item started; it contains the F5 scenario).
  Built on the task machine with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness`: rustc 1.100.1, aarch64 musl, static (`file`: ELF 64-bit LSB executable, ARM
  aarch64, statically linked), 2366408 bytes, sha256
  `4f7bafc06b7fbf6d52ed5aded8eaf3bb15e41e3745e8b0dfd5ae967f4cdcd409`, the same hash on the board
  (`environment.txt`). No code was changed.
- Kernel `6.18.50+rpt-rpi-2712`, up 4 h 04 min at the start, not rebooted. No module was loaded or
  unloaded (`lsmod` hash and 81 lines are the same before and after). No tunable was written, no
  package was installed, no connector was forced, and no DRM, udev or seat configuration was touched.
- DRM ([`environment.txt`](readiness-latch-rpi5-2026-12-24/environment.txt)): `card0` and `renderD128`
  driver `v3d`, `card1` driver `vc4-drm` (the display; the harness used `--device /dev/dri/card1`).
  `card1-HDMI-A-1 connected enabled`, `HDMI-A-2 disconnected`, `Writeback-1` and `Writeback-2`
  `unknown`. Output HDMI-A-1, CRTC 94, 1920x1080 at 60 Hz. Frames used planes 83 (primary) and 107
  (overlay).
- Fence caps: every vc4 plane `IN_FENCE_FD yes` and every CRTC `OUT_FENCE_PTR yes`
  ([`fence-caps.txt`](readiness-latch-rpi5-2026-12-24/fence-caps.txt)).
- v3d source: `V3D-SOURCE gen=71 ... runout_ms=15000 release_ms=0.573`.
- Boot target `multi-user.target`, no display server. `display-guard.sh detect` printed nothing
  (`detect-before.txt`). Every `display-guard.sh run --drm-master` printed `DISPLAY-GUARD none`
  before and after its command (five runs: verdict, F4, `kvm1` to `kvm3`), so nothing was stopped
  and nothing needed restoring.

## Procedure

1. On the task machine: the build above. `drm-harness`, `scripts/display-guard.sh`,
   `scripts/check-fence-order.sh`, [`session.sh`](readiness-latch-rpi5-2026-12-24/session.sh) and
   later `kvm-run.sh` were copied into one `mktemp -d` scratch directory under the board's `/tmp`.
2. On the board, as root through `sudo -n` (as on 2026-12-20), `session.sh` ran these steps in order:
   environment capture and the v3d `dmesg` lines; `fence-caps`; `display-guard.sh detect`;
   `display-guard.sh run --drm-master <state> -- drm-harness readiness-latch --device /dev/dri/card1
   --fence-source v3d --hold-ms 5000 --latch-timeout-ms 2500 --readiness-timeout-ms 1500,4000,7000
   --trace <dir>/out/readiness-latch-trace.txt`; the same guard around `drm-harness fence-timeout
   --device /dev/dri/card1 --fence-source v3d --hold-ms 5000 --latch-timeout-ms 2500`;
   `check-fence-order.sh`; the `dmesg` lines again. Per-step status (`exit-status.txt`):
   `fence-caps 0`, `detect 0`, `readiness-latch 0`, `fence-timeout 0`.
3. The three KVM runs (`sudo -n sh kvm-run.sh <dir> kvmN <labels...>`), with screenshots through
   the NanoKVM, `go-<label>` files created over ssh to end each pause, and read-only debugfs reads
   during the pauses. `kvm1` lost its first case: the 15.06 s held pause let the v3d chain run out
   (`FAIL ... its hold chain ran out (about 15000 ms)` in `kvm/kvm1.txt`). The helper was then given
   the 12.5 s cap that `kvm2` and `kvm3` used. In `kvm1` the second label never came, so the helper waited
   until the harness exited.
4. The after-state (`after.txt`). Then the output was fetched and the scratch directory removed. The
   scratch path was replaced by `<dir>`, and every text file was passed through
   `scripts/redact-board-log.sh` (no line changed). `scripts/check-no-board-secrets.sh` on the
   directory reports `clean`.

## Leaving the board as found

- No `drm-harness` process left (`after.txt`: `drm-harness processes: 0`). The scratch directory and
  the display-guard state files were removed. The board's `/tmp` listing afterwards had the same two
  entries as before.
- `getty@tty1.service` `active` before and after; boot target `multi-user.target`. The HVS display
  list scans out the fbcon framebuffer (680) again, and no harness framebuffer is left.
- `card1-HDMI-A-1 connected enabled` as before. `Writeback-1` read `connected` afterwards (it read
  `unknown` before), as on the reTerminal on 2026-12-23 and 2026-12-20; why is not measured.
- Kernel, uptime and `lsmod` unchanged (no reboot, no module change). The kernel log stayed at 719
  lines.
- The KVM showed the text console with the login prompt again (screenshot after board uptime
  15541.0 s, same content as before the session; not committed because it shows the network
  address). The board side was back on fbcon (`after.txt`).

## Tags used

- **observed 2026-12-24**: read from the board's output, the harness log, debugfs or a KVM still on
  that day.
- **screen observation**: what the KVM showed, a subset of observed.
- **read from source** / **inferred**: as in the design note, marked where used.

## Not measured

- Whether a commit on the same CRTC between the drop and the flip returns `-EBUSY` (note S17, the
  optional `ebusy_before_flip` probe): the harness does not implement it.
- Frame A on screen during the hold for `above-latch` and `above-hold` (see "KVM stills").
- The screen in the verdict run itself: its record says `screen=unobserved`, and the stills come
  from the paused runs of the same command.
- The time of any flip from a picture (capture lag); flip times come from the harness log only.
- The serial console was not leased and not needed.

## What this page does not show

- Any milestone result: nothing here is M1, M2 or M3 evidence.
- Which `LatchTimeout` policy is right. Whether it should be suspended while a frame waits on an
  acquire fence (Q4) stays the owner's decision.
- Whether the engine's `UnexpectedLatch{B}` after a readiness drop is acceptable. F5 records it as
  the note's predicted contract break (S10), not as correct behaviour.
