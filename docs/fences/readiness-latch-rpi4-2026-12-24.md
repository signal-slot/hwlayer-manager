# F5 readiness-latch on the Raspberry Pi 4 (BCM2711, V3D 4.2, vc4 display) with `--fence-source v3d`, log only, observed 2026-12-24

One board session of drm-harness F5 `readiness-latch`: the engine's readiness timeout against its
latch timeout, on a commit that the display holds on a real GPU in-fence (a v3d render job held by
CPU stores). Plan #485, item `rl-rpi4`. The expectations are those of
[`readiness-latch-design.md`](readiness-latch-design.md) (§4, §7, §8); the scenario is
`tools/drm-harness/src/readiness_latch.rs`. The page follows the reTerminal F5 page
[`readiness-latch-reterminal-2026-12-23.md`](readiness-latch-reterminal-2026-12-23.md) (same SoC
family, same source, also log only) and, for this board,
[`v3d-producer-run-rpi4-2026-12-21.md`](v3d-producer-run-rpi4-2026-12-21.md).

Every result below was observed 2026-12-24 (board `date -u`: session start
`Thu 24 Dec 08:32:32 UTC 2026`, end `08:33:01 UTC`; after-state read at `08:33:06 UTC`) unless it
is tagged otherwise.

This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of
them. Whether `LatchTimeout` should be suspended while a frame waits on an acquire fence (open
question Q4) stays the owner's decision. Nothing here decides it, and this page recommends neither
answer.

**Screen not watched (no capture device).** This board has no KVM or camera, and none was leased.
Every display statement below comes from the harness log (engine events and the kernel's page-flip
events) and from sysfs, never from a picture; the harness records `screen=unobserved` for every
case. Where a line below says what the screen showed, it is inferred from the kernel's page-flip
event, not measured.

**Short result: all three cases PASS.** That means the board did what the design note reads from
source. It does not mean the behaviour is right. In both drop cases that reading includes the
contract break of the note's S10: the engine drops B on its readiness timeout, the kernel still flips
the held commit after the signal, and the engine then reports `UnexpectedLatch{B}` (engine and
kernel disagree, from the log). This is recorded as a finding, not as correct behaviour.

Evidence directory: [`readiness-latch-rpi4-2026-12-24/`](readiness-latch-rpi4-2026-12-24/) holds
the raw outputs. The board's scratch directory is shown as `<dir>`, and every file was passed
through `scripts/redact-board-log.sh`.

| File | What |
| --- | --- |
| `environment.txt` | date, kernel, uptime, DRM drivers, connector status, boot target, `getty@tty1`, `lsmod` hash, kernel log line counts, harness hash |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` |
| `detect-before.txt` | `display-guard.sh detect` before the runs (empty: no display unit active) |
| `readiness-latch.txt`, `readiness-latch-trace.txt` | the verdict run and its trace |
| `exit-status.txt` | per-step exit status |
| `fence-timeout.txt` | the F4 reference run with the same H and L |
| `fence-order.txt` | `check-fence-order.sh` on `readiness-latch.txt` (see "Order check") |
| `dmesg-before.txt`, `dmesg-after.txt`, `dmesg-diff.txt` | v3d and `Resetting GPU` kernel lines before and after; the diff is empty |
| `after.txt` | connectors, `getty@tty1`, `lsmod` hash and `display-guard.sh detect` after the runs |
| `session.sh` | the board-side script of the session |

## Verdict lines, as printed

From [`readiness-latch.txt`](readiness-latch-rpi4-2026-12-24/readiness-latch.txt) (harness exit 0,
`readiness-latch 0` in `exit-status.txt`):

```
FENCE-SOURCE v3d reason=opened
V3D-SOURCE gen=42 block_bytes=4096 segments=886362 segment_us=16.9 runout_ms=15000 release_ms=0.971
readiness_latch_params source=v3d hold_ms=5000 latch_timeout_ms=2500 readiness_timeout_ms=1500,4000,7000 above_hold_default=false hold_limit_ms=10000 margin_ms=500 drop_tolerance_ms=100 report_tolerance_ms=100
```

VERDICT readiness-latch-below-latch PASS H=5000 L=2500 R=1500: Dropped{B} at t_fwp+R+2ms (buffers TimedOut), no LatchTimeout{B}, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +8ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-latch PASS H=5000 L=2500 R=4000: Dropped{B} at t_fwp+R+10ms (buffers TimedOut), one LatchTimeout{B} at t_submit+L+5ms before the drop, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +20ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-hold PASS H=5000 L=2500 R=7000: one LatchTimeout{B} at t_submit+L+5ms while held, no drop up to t_fwp+R+100ms, Presented{B} +21ms after the signal (engine and screen agree)

The three lines are quoted at line start, exactly as the harness printed them. The words "engine and
screen disagree/agree" in them are the harness's own reading of its log (kernel flip against engine
state); the screen was not watched, so on this page they are inferred, not measured.

Parameters: `H=5000`, `L=2500`, `R=1500,4000,7000`, the note's §7 proposal for v3d (the reTerminal
row, same V3D 4.2 and vc4), taken unchanged. The v3d job timeout did not force anything else: the
harness's v3d hold limit is 10000 ms (`hold_limit_ms=10000`), the hold chain is sized to run out
after about 15000 ms (`runout_ms=15000`), and H = 5000 is well below both. Every §7 margin holds:
`R + 500 <= L` (2000 <= 2500) and `L + 500 <= H` for `below-latch`; `L + 500 <= R` (3000 <= 4000)
and `R + 500 <= H` (4500 <= 5000) for `above-latch`; `L + 500 <= H` and `R >= H + 1000` (7000 >=
6000) for `above-hold`, and R = 7000 stays below the note's bound of 10000 ms for v3d.
`fence_state_before_signal=pending` in all three cases, so the v3d run-out never ended a fence
before the harness signalled it (BLOCKED rule 5 of §8 did not apply). The `fence_cleanup` record
reads `signalled_to=3 result=ok`; the trace has 37 lines, `failed=0`.

## Per-case comparison with the design note

Times are engine ticks (ms) from the `readiness_latch` records. Signal-relative times are from the
monotonic ns fields (`unexpected_latch_ns` / `presented_ns` and the page-flip event time stamp
`flip_timestamp_ns`, each minus `signal_ns`). `d = submit_tick - fwp_tick`. All values observed
2026-12-24.

| Case | `fwp_tick` / `submit_tick` (`d`) | `LatchTimeout{B}` | `Dropped{B}` | signal to `UnexpectedLatch{B}` / `Presented{B}` | signal to kernel flip time stamp | `flip_sequence` |
| --- | --- | --- | --- | --- | --- | --- |
| below-latch | 56 / 57 (1) | none (`latch_timeouts=0`) | tick 1558 = `t_fwp+R+2` | `UnexpectedLatch{B}` 7.557 ms | 7.943 ms | 18178 |
| above-latch | 5154 / 5154 (0) | tick 7659 = `t_submit+L+5` (`latch_timeouts=1`) | tick 9164 = `t_fwp+R+10`, 1505 ticks after the report (note: about `R - L - d` = 1500) | `UnexpectedLatch{B}` 20.956 ms | 21.329 ms | 18485 |
| above-hold | 10264 / 10264 (0) | tick 12769 = `t_submit+L+5` (`latch_timeouts=1`) | none, watched to tick 17384 (`t_fwp+R+100` = 17364) | `Presented{B}` 21.797 ms | 22.113 ms | 18792 |

The trace ([`readiness-latch-trace.txt`](readiness-latch-rpi4-2026-12-24/readiness-latch-trace.txt))
agrees: `dropped sub=2 reason=replaced` at 1558; `latch_timeout sub=4` at 7659, then
`dropped sub=4 reason=replaced` at 9164; `latch_timeout sub=6` at 12769, then `latched sub=6` at
15286. There is no `latched` record for sub 2 or sub 4: the engine never presented a dropped B.

### below-latch (R=1500 < L=2500 < H=5000)

| Point | Expected (note §4.1) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R` within 100 ms, trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+2`, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | no | no (`latch_timeouts=0`, `latch_timeout_reported=false`) | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` within 1000 ms | `presented_tick=none`; `UnexpectedLatch{B}` 7.6 ms after the signal; `latched_after_signal=false`; `readiness_signalled_after=0` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 7.9 ms after the signal | yes |
| Latched after signal, screen | B shown while the engine says A | not measured (no capture device); inferred from the kernel flip: B scanned out while the engine says A | not measured |

### above-latch (L=2500 < R=4000 < H=5000)

| Point | Expected (note §4.2) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R` within 100 ms, **after** the report; trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+10`, 1505 ms after the report, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | once, at `t_submit+L` within 100 ms, before the drop; no second report | once (`latch_timeouts=1`), at `t_submit+L+5` | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` | `presented_tick=none`; `UnexpectedLatch{B}` 21.0 ms after the signal; `latched_after_signal=false` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 21.3 ms after the signal | yes |
| Latched after signal, screen | B shown while the engine says A | not measured (no capture device); inferred from the kernel flip | not measured |

### above-hold (L=2500 < H=5000 < R=7000)

| Point | Expected (note §4.3) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | none, up to `t_fwp+R+100` | none (`dropped=false`, `readiness_after=none`), watched to `t_fwp+R+120` ticks | yes |
| `LatchTimeout` reported | once, at `t_submit+L`, before the signal | once (`latch_timeouts=1`), at `t_submit+L+5`, while held | yes |
| Latched after signal, engine | `Presented{B}` after the signal, within 1000 ms; `readiness_signalled` then 0; no `UnexpectedLatch` | `Presented{B}` 21.8 ms after the signal; `latched_after_signal=true`; `readiness_signalled_after=0`; `unexpected_latch=none` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 22.1 ms after the signal | yes |
| Latched after signal, screen | B shown, engine and screen agree | not measured (no capture device); inferred from the kernel flip and `Presented{B}` | not measured |

Further points, observed 2026-12-24 unless tagged:

- **Does the frame latch after the signal?** At the kernel, yes in all three cases (`kernel_flip=true`,
  each with a page-flip sequence and time stamp after `signal_ns`). At the engine, only in
  `above-hold` (`latched_after_signal=true`); in the two drop cases the engine reports the flip as
  `UnexpectedLatch{B}` and keeps the old A as current (`latched_after_signal=false`).
- **LatchTimeout reports.** None in `below-latch` (the drop removed the pending submission first,
  note S2); exactly one in `above-latch` (before the drop) and one in `above-hold` (while held),
  never a second one.
- **Drop reason.** In both drop cases the trace records `reason=replaced` and B's buffers read
  `TimedOut`, as the note's S7 says (a readiness drop has no reason of its own in
  `DisplayEvent::Dropped`).
- **Backend log line (note S15).** `backend_latch_timeout_logged=true` in all three cases: the DRM
  backend's own 1 s latch timer logged `DrmFailure::LatchTimeout` during each 5000 ms hold,
  including the two holds whose submission the engine had already dropped. This is the backend log
  line, not the engine's `DisplayEvent::LatchTimeout`; it is what the note infers.
- **`-EBUSY` between drop and flip** (note S17): not measured. The harness does not implement the
  optional `ebusy_before_flip` probe.
- **GPU resets.** None: `dmesg-diff.txt` is empty, and the kernel log stayed at 511 lines from
  session start to end (`environment.txt`).
- **Signal-to-flip time.** 7.9 ms in `below-latch`, 21 to 22 ms in the other two (the reTerminal:
  2 to 10 ms, observed 2026-12-23 there; the Raspberry Pi 5: about 15 ms, observed 2026-12-24
  there). Why it differs is not measured.
- **Mode.** The harness selected HDMI-A-1 at 1080x1080, 60 Hz (CRTC 100), planes 89 (primary) and
  125 (overlay). Why the harness got a 1080x1080 mode, and what sink is on HDMI-A-1, was not
  measured.

## Reference: F4 `fence-timeout` with the same H and L

`fence-timeout --device /dev/dri/card1 --fence-source v3d --hold-ms 5000 --latch-timeout-ms 2500`
([`fence-timeout.txt`](readiness-latch-rpi4-2026-12-24/fence-timeout.txt), exit 0). Rep 2's L is the
default `hold*2` = 10000 ms. Quoted inline so that the page keeps only the three F5 verdict lines:
`fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes
second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes
second_timeout=no`. With no readiness timeout, the engine reports the false `LatchTimeout`, B stays
pending and latches after the signal. F5's `above-hold` is rep 1 of this run with R = 7000 added,
and R did not change that outcome.

## Order check

`check-fence-order.sh` on `readiness-latch.txt` printed `FENCE-ORDER total=3 violations=3`, with
`no latched record` for each case (exit 1,
[`fence-order.txt`](readiness-latch-rpi4-2026-12-24/fence-order.txt)). The script pairs each
`FENCE-SIGNAL` with a `latched` record in the harness output; F5 polls the engine in its own loop and
prints no such record, so the script cannot judge F5 output. The same happened on the NanoPC-T6
(observed 2026-12-23 there) and the Raspberry Pi 5 (observed 2026-12-24 there). This is a tool gap,
not a flip before a signal: the `readiness_latch` records put the kernel's flip time stamp 7.943,
21.329 and 22.113 ms **after** `signal_ns`.

## Build and board

- Commit built: `c25189347447` (tip of `main` when this item started; it contains the F5 scenario).
  Built on the task machine with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness
  --bin drm-harness` (toolchain route `rustup`, rustc 1.100.1, aarch64 musl; `file`: ELF 64-bit LSB
  executable, ARM aarch64, statically linked), 2372224 bytes, sha256
  `7daac1b79f5a0264e538aae0c0c1ffcc04b5d525fac2dd9b8cb5fbf05d193d8b`, the same hash on the board
  (`environment.txt`). The script needs bash (`sh` of the task machine is dash and stops at
  `set -o pipefail`). No code was changed.
- Kernel `6.12.62+rpt-rpi-v8` (the same as on 2026-12-21), up 4 min at the start, not rebooted. No
  module was loaded or unloaded (`lsmod` hash and 83 lines the same before and after). No tunable
  was written, no package installed, no connector forced, and no DRM, udev or seat configuration
  touched, on the board or on the task machine.
- DRM ([`environment.txt`](readiness-latch-rpi4-2026-12-24/environment.txt)): `card0` and
  `renderD128` driver `v3d`, `card1` driver `vc4-drm` (the display; the harness used
  `--device /dev/dri/card1`). `card1-HDMI-A-1 connected enabled`, `HDMI-A-2 disconnected`,
  `Writeback-1 unknown`.
- Fence caps: every vc4 plane `IN_FENCE_FD yes`, every CRTC `OUT_FENCE_PTR yes`
  ([`fence-caps.txt`](readiness-latch-rpi4-2026-12-24/fence-caps.txt)).
- v3d source: `V3D-SOURCE gen=42 ... runout_ms=15000 release_ms=0.971`.
- Boot target `multi-user.target`, no display server. `display-guard.sh detect` printed nothing
  before and after; both `display-guard.sh run --drm-master` calls printed `DISPLAY-GUARD none`
  before and after their command, so nothing was stopped and nothing needed restoring.

## Procedure

1. On the task machine: the build above. `drm-harness`, `scripts/display-guard.sh`,
   `scripts/check-fence-order.sh` and [`session.sh`](readiness-latch-rpi4-2026-12-24/session.sh)
   were copied into one `mktemp -d` scratch directory under the board's `/tmp`.
2. On the board, as root through `sudo -n` (as for the Raspberry Pi 5 on 2026-12-24), `session.sh`
   ran in order: environment capture and the v3d `dmesg` lines; `fence-caps`; `display-guard.sh
   detect`; `display-guard.sh run --drm-master <state> -- drm-harness readiness-latch --device
   /dev/dri/card1 --fence-source v3d --hold-ms 5000 --latch-timeout-ms 2500 --readiness-timeout-ms
   1500,4000,7000 --trace <dir>/out/readiness-latch-trace.txt`; the same guard around
   `drm-harness fence-timeout --device /dev/dri/card1 --fence-source v3d --hold-ms 5000
   --latch-timeout-ms 2500`; `check-fence-order.sh`; the `dmesg` lines again; the after-state.
   Per-step status (`exit-status.txt`): `fence-caps 0`, `detect 0`, `readiness-latch 0`,
   `fence-timeout 0`. Session script exit 0.
3. The output was fetched and the scratch directory removed. The scratch path was replaced by
   `<dir>`, and every file was passed through `scripts/redact-board-log.sh` (no line changed).
   `scripts/check-no-board-secrets.sh` on the directory reports `clean`.

## Leaving the board as found

Observed 2026-12-24, over ssh after the session:

- No `drm-harness` process left; the scratch directory and the display-guard state files removed.
  The board's `/tmp` listing has the same four entries as before the session.
- `getty@tty1.service` `active` before and after; boot target `multi-user.target`; no display unit
  active before or after (`detect-before.txt`, `after.txt`).
- `card1-HDMI-A-1 connected enabled` as before. `Writeback-1` read `connected` afterwards (it read
  `unknown` before), as on the reTerminal (2026-12-20, 2026-12-23) and the Raspberry Pi 5
  (2026-12-24); why is not measured.
- Kernel, uptime and `lsmod` unchanged (no reboot, no module change); kernel log at 511 lines.
- What the screen shows afterwards: not measured (no capture device).

## Tags used

- **observed 2026-12-24**: read from the board's output, the harness log or sysfs on that day.
- **inferred**: a screen-side reading drawn from the kernel's page-flip events and the log.
- **not measured**: not looked at in this session.

## Not measured

- Anything on the screen: no capture device, `screen=unobserved` in every record. Every screen-side
  statement above is inferred from the kernel's page-flip events.
- Whether a commit on the same CRTC between the drop and the flip returns `-EBUSY` (note S17, the
  optional `ebusy_before_flip` probe): the harness does not implement it.
- The sink on HDMI-A-1 and why it offers 1080x1080.
- The serial console was not leased and not needed.

## What this page does not show

- Any milestone result: nothing here is M1, M2 or M3 evidence.
- Which `LatchTimeout` policy is right. Whether it should be suspended while a frame waits on an
  acquire fence (Q4) stays the owner's decision.
- Whether the engine's `UnexpectedLatch{B}` after a readiness drop is acceptable. F5 records it as
  the note's predicted contract break (S10), not as correct behaviour.
