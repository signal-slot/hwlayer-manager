# F5 readiness-latch on the reTerminal (CM4, BCM2711, V3D 4.2, vc4 display) with `--fence-source v3d`, observed 2026-12-23

A board session of drm-harness F5 `readiness-latch` (the engine's readiness timeout against its
latch timeout on a commit the display holds on a real GPU in-fence). Plan #482, item
`rl-reterminal`. The expectations are those of
[`readiness-latch-design.md`](readiness-latch-design.md); the scenario is
`tools/drm-harness/src/readiness_latch.rs`. The procedure follows
[`v3d-producer-run-reterminal-2026-12-20.md`](v3d-producer-run-reterminal-2026-12-20.md) and
[`v3d-preflight-reterminal-2026-12-20.md`](v3d-preflight-reterminal-2026-12-20.md).

Every result below was observed 2026-12-23 (board `date -u`: session start
`Wed 23 Dec 03:50:17 UTC 2026`, end `03:50:46 UTC`) unless it is tagged otherwise.
This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of
them. Whether `LatchTimeout` should be suspended while a frame waits on an acquire fence (open
question Q4) stays the owner's decision; nothing here decides it or recommends an answer.

**The screen was not observed (log only).** No KVM was leased for this board and nothing captures
the built-in panel or HDMI. Every display statement below comes from the harness log (engine events,
the kernel's page-flip events) and from sysfs, never from a picture; the harness records
`screen=unobserved` for every case.

**Short result: all three cases PASS**, that is, the board did what the design note reads from
source. In both drop cases that reading includes the contract break of the note's S10: the engine
drops B on the readiness timeout, the kernel still flips the held commit after the signal, and the
engine reports `UnexpectedLatch{B}` (engine and screen disagree, from the log). This is recorded as a
finding, not as correct behaviour.

## Verdict lines, as printed

From [`readiness-latch.txt`](readiness-latch-reterminal-2026-12-23/readiness-latch.txt) (harness
exit 0):

```
FENCE-SOURCE v3d reason=opened
V3D-SOURCE gen=42 block_bytes=4096 segments=886199 segment_us=16.9 runout_ms=15000 release_ms=0.979
readiness_latch_params source=v3d hold_ms=5000 latch_timeout_ms=2500 readiness_timeout_ms=1500,4000,7000 above_hold_default=false hold_limit_ms=10000 margin_ms=500 drop_tolerance_ms=100 report_tolerance_ms=100
VERDICT readiness-latch-below-latch PASS H=5000 L=2500 R=1500: Dropped{B} at t_fwp+R+2ms (buffers TimedOut), no LatchTimeout{B}, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +9ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-latch PASS H=5000 L=2500 R=4000: Dropped{B} at t_fwp+R+15ms (buffers TimedOut), one LatchTimeout{B} at t_submit+L+7ms before the drop, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +5ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-hold PASS H=5000 L=2500 R=7000: one LatchTimeout{B} at t_submit+L+5ms while held, no drop up to t_fwp+R+100ms, Presented{B} +2ms after the signal (engine and screen agree)
```

Parameters: `H=5000`, `L=2500`, `R=1500,4000,7000`, the note's §7 proposal for the reTerminal
(`v3d` hold limit 10000 ms, printed as `hold_limit_ms=10000`). `fence_state_before_signal=pending`
in all three cases, so the v3d run-out (about 15000 ms, `runout_ms=15000`) never ended a fence before
the harness signalled it.

## Per-case comparison with the design note

Times are engine ticks (ms) from the `readiness_latch` records; kernel flip times are the
page-flip event time stamps (`flip_timestamp_ns`) minus `signal_ns`. `d = submit_tick - fwp_tick`.

| Case | Note §4 / §8 expects | Observed 2026-12-23 | Match |
|---|---|---|---|
| `below-latch` (R=1500 < L=2500 < H=5000) | B `Dropped` at `t_fwp + R` within 100 ms, buffers `TimedOut`; **no** `LatchTimeout`; no `Presented{B}`; after the signal the kernel flips B and the engine reports `UnexpectedLatch{B}` within 1000 ms | `fwp_tick=57`, `submit_tick=57` (`d=0`); `dropped_tick=1559` (t_fwp+R+2 ms), `drop_reason=replaced`, `readiness_after=TimedOut`; `latch_timeouts=0`; `presented=none`; signal at tick 5058, `unexpected_latch_tick=5067` (+9 ms), kernel flip 10.3 ms after the signal (`flip_sequence=401998`); `readiness_signalled_after=0` | yes |
| `above-latch` (L=2500 < R=4000 < H=5000) | one `LatchTimeout{B}` at `t_submit + L` within 100 ms, **before** the drop; B `Dropped` at `t_fwp + R` within 100 ms, `TimedOut`; no second report; no `Presented{B}`; `UnexpectedLatch{B}` after the signal | `fwp_tick=5144`, `submit_tick=5145` (`d=1`); `latch_timeout_tick=7652` (t_submit+L+7 ms), `latch_timeouts=1`; `dropped_tick=9159` (t_fwp+R+15 ms), 1507 ms after the report (note: about `R - L - d` = 1499 ms), `TimedOut`; `presented=none`; signal at tick 10145, `unexpected_latch_tick=10150` (+5 ms), kernel flip 5.9 ms after the signal (`flip_sequence=402303`) | yes |
| `above-hold` (L=2500 < H=5000 < R=7000) | one `LatchTimeout{B}` at `t_submit + L` before the signal; no drop up to `t_fwp + R + 100`; `Presented{B}` after the signal, within 1000 ms; no `UnexpectedLatch` | `fwp_tick=10231`, `submit_tick=10232` (`d=1`); `latch_timeout_tick=12737` (t_submit+L+5 ms), `latch_timeouts=1`; `dropped=none`, watched until tick 17351 (t_fwp+R+120 ms); signal at tick 15232, `presented_tick=15234` (+2 ms), kernel flip 2.3 ms after the signal (`flip_sequence=402608`); `unexpected_latch=none` | yes |

Further points, observed 2026-12-23 unless tagged:

- **Does the frame latch after the signal?** At the kernel, yes in all three cases (`kernel_flip=true`,
  each with a page-flip sequence and time stamp). At the engine, only in `above-hold`
  (`latched_after_signal=true`); in the two drop cases the engine reports the flip as
  `UnexpectedLatch{B}` and keeps the old A as current (`latched_after_signal=false`). On screen this
  means B is scanned out while the engine says A (inferred from the log; the screen was not
  observed).
- **Is a `LatchTimeout` reported?** Not in `below-latch` (the drop removed the pending submission
  first, note S2); once in `above-latch` and once in `above-hold`, never twice.
- **Drop reason.** In both drop cases the trace records `drop_reason=replaced` and B's buffers read
  `TimedOut`, as the note's S7 says (a readiness drop has no reason of its own in
  `DisplayEvent::Dropped`).
- **Backend log line (note S15).** `backend_latch_timeout_logged=true` in all three cases: the DRM
  backend's own 1 s timer logged `DrmFailure::LatchTimeout` for each held commit, including the two
  that the engine had already dropped. This is the backend log line, not the engine's
  `DisplayEvent::LatchTimeout`, and it is what the note infers.
- **`-EBUSY` between drop and flip.** Not probed (`ebusy_before_flip` is not implemented in the
  harness): not measured.
- **GPU resets.** None: `dmesg-diff.txt` is empty and the kernel log stayed at 670 lines. This
  session runs no F3a and no probe `stall-status`, which are what reset the GPU on 2026-12-20.

## Reference: F4 `fence-timeout` with the same H and L

From [`fence-timeout.txt`](readiness-latch-reterminal-2026-12-23/fence-timeout.txt) (exit 0), run
right after F5 with `--hold-ms 5000 --latch-timeout-ms 2500` (the second rep's L is the default
`hold*2` = 10000 ms):

```
FENCE-SOURCE v3d reason=opened
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
```

The same as on 2026-12-20 (observed 2026-12-20 on the producer-run page). F4's rep 1 is F5's
`above-hold` without a readiness timeout, and both report the false `LatchTimeout` while B is held
and present B after the signal.

## Build and board

- Commit built: `28a6ad92d4ec7931b482af2ef6162c82bbf4dc9a` (tip of `main` when this item started; it
  contains the F5 scenario). Built with `scripts/cross-aarch64.sh --locked -p
  composition-drm-harness --bin drm-harness` (toolchain route `rustup`, rustc 1.100.1, aarch64 musl,
  static; `file`: ELF 64-bit LSB executable, ARM aarch64, statically linked; 2352792 bytes, sha256
  `59f845762891a87be987af5224564af03e94a013549b50e4924bfd754ea2fdd0`, the same hash on the board
  after the copy). No code was changed.
- Kernel `6.12.47+rpt-rpi-v8`, up 1 h 51 min at the start; not rebooted. No module was loaded, no
  tunable written, no package installed, no connector forced.
- DRM ([`environment.txt`](readiness-latch-reterminal-2026-12-23/environment.txt)): `card0` driver
  `vc4-drm`, `card1` and `renderD128` driver `v3d`. Connectors: `DSI-1 connected`,
  `HDMI-A-1 connected`, `HDMI-A-2 disconnected`, `Writeback-1 unknown`. As on 2026-12-20 the harness
  selected HDMI-A-1 (CRTC 102, 1920x1080 at 60 Hz) and left DSI-1 unselected; frames used planes 91
  (primary) and 127 (overlay). What sink is on HDMI-A-1 was not measured.
- Fence caps: every vc4 plane `IN_FENCE_FD yes`, every CRTC `OUT_FENCE_PTR yes`
  ([`fence-caps.txt`](readiness-latch-reterminal-2026-12-23/fence-caps.txt)).
- Boot target `multi-user.target`, no display server; the Slint launcher unit was `inactive` and
  `disabled` before and after.

## Procedure

1. On the host: the build above. `drm-harness`, `scripts/display-guard.sh` and a small session
   script were copied into one scratch directory under the board's `/tmp`.
2. On the board, as the login user (groups `video` and `render`; no root), the session script ran,
   in order: environment capture and the v3d `dmesg` lines; `fence-caps --device /dev/dri/card0`;
   `display-guard.sh detect` and `stop`; `drm-harness readiness-latch --device /dev/dri/card0
   --fence-source v3d --hold-ms 5000 --latch-timeout-ms 2500 --readiness-timeout-ms 1500,4000,7000
   --trace ...`; `drm-harness fence-timeout --device /dev/dri/card0 --fence-source v3d --hold-ms
   5000 --latch-timeout-ms 2500`; `display-guard.sh restore` and `detect`; the `dmesg` lines again.
   Per-step status ([`exit-status.txt`](readiness-latch-reterminal-2026-12-23/exit-status.txt)):
   `fence-caps 0`, `detect 0`, `guard-stop 0`, `readiness-latch 0`, `fence-timeout 0`,
   `guard-restore 0`, `detect-after 0`.
3. Fetched the output, removed the scratch directory on the board, passed every file through
   `scripts/redact-board-log.sh` (no file changed) and `scripts/check-no-board-secrets.sh` (clean),
   and grepped the directory for IPv4 patterns (none).

## Display units stopped and restored

[`display-guard.txt`](readiness-latch-reterminal-2026-12-23/display-guard.txt), complete:

```
DISPLAY-GUARD none
DISPLAY-GUARD none
```

No display unit was active, so `stop` stopped nothing and `restore` had nothing to start (the first
line is `stop`, the second `restore`; both `detect` calls printed nothing). After the session, over
ssh (observed 2026-12-23): no `drm-harness` process, the scratch directory gone, kernel and uptime
unchanged (no reboot), `getty@tty1.service` `active`, the Slint launcher `inactive` and `disabled`
as found. `Writeback-1` read `connected` afterwards (it read `unknown` before), as on 2026-12-20;
why is not measured.

## Evidence

Directory [`readiness-latch-reterminal-2026-12-23/`](readiness-latch-reterminal-2026-12-23/):

| File | What |
| --- | --- |
| `environment.txt` | date, kernel, uptime, DRM drivers, connector status, boot target, launcher unit, kernel log line counts |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` |
| `readiness-latch.txt`, `readiness-latch-trace.txt` | the F5 run and its trace |
| `fence-timeout.txt` | the F4 reference run |
| `display-guard.txt` | display-guard `stop` and `restore` output |
| `dmesg-before.txt`, `dmesg-after.txt`, `dmesg-diff.txt` | v3d and `Resetting GPU for hang` kernel lines before and after; the diff is empty |
| `exit-status.txt` | per-step status |

## What this page does not show

- Anything about the screen: it was not observed, so the disagreement in the two drop cases is read
  from the log (kernel flip of a commit the engine dropped), not seen.
- Whether another commit between the drop and the flip returns `-EBUSY` (not probed).
- Any milestone result: nothing here is M1, M2 or M3, and the `LatchTimeout` policy stays the
  owner's decision.
