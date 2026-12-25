# F5 readiness-latch on the i.MX 8M Nano EVK (LCDIF under `imx-drm`, galcore fence, one layer), observed 2026-12-25

One board session of `drm-harness readiness-latch` (F5) with `--fence-source galcore --frame-layers 1`
on the NXP i.MX 8M Nano EVK (Vivante `galcore`, ABI `nxp-6.4.11`; LCDIF under `imx-drm`, HDMI through
the MIPI-DSI adapter). This is plan #491, item `fences-f1-f5`. The expectations are those of
[`readiness-latch-design.md`](readiness-latch-design.md) (§4, §7, §8); the scenario is
`tools/drm-harness/src/readiness_latch.rs`; the procedure is §5a of
[`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md). The shape follows the Armadillo-X2
page [`readiness-latch-armadillo-x2-2026-12-24.md`](readiness-latch-armadillo-x2-2026-12-24.md) (same
galcore build, same one-plane LCDIF). It ran in the same console session as F1–F4,
[`in-fence-imx8m-nano-evk-2026-12-25.md`](in-fence-imx8m-nano-evk-2026-12-25.md), right after them
and inside the same display-guard stop/restore. Every result below was observed 2026-12-25 (board
`date -u` 00:28:11Z to 00:28:28Z for the run) unless it is tagged otherwise.

This page is portability evidence only, outside the milestones (Portability evidence only, never
M1-M3). Nothing here is M1, M2 or M3 evidence. Whether `LatchTimeout` should be suspended while a
frame waits on an acquire fence (open question Q4) stays the owner's decision; this page does not
recommend either way.

FENCE-SOURCE galcore

`galcore` here is a Vivante user signal wrapped as a native fence, **not a producer** and not a GPU
job fence: the harness creates the fence and sets the signal itself from the CPU (read from source,
[`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md) §0 and §5). Every result
below is about how the engine and LCDIF handle a held in-fence, not about GPU completion.

**Screen: not watched (KVM unavailable).** The board's NanoKVM was not leased to this item; no
picture was taken and none is claimed. The verdict lines' "engine and screen disagree / agree" text is
the harness's reading of the kernel's flip events, not a screen observation. The kernel-side reading
is the imx-drm debugfs state (below), which shows the committed state, not the scanned-out buffer.

**One layer, and why.** The card has one plane in total (primary 33 on CRTC 35, observed 2026-12-24,
[`../observed/imx8mn-probe-2026-12-24.md`](../observed/imx8mn-probe-2026-12-24.md)), so frames A and B
are each one full-screen 1920x1080 buffer on plane 33 and B's buffer carries the `IN_FENCE_FD`. F5 needs
only one layer per frame in this mode, so all three cases can run here. The results come from a
different frame shape than the two-layer F5 pages and are kept apart from them (inferred).

**Short result: all three cases PASS**, that is, the board did what the design note predicts from
reading the source, including the contract break the note predicts: in both drop cases the engine
dropped B on its readiness timeout, the kernel still flipped the withdrawn commit after the signal, and
the engine then reported `UnexpectedLatch{B}`. A PASS here means "matches the reading", not "the
behaviour is right". Same outcome as on the Armadillo-X2 (2026-12-24).

## Build and board

- Commit `2f60b1b4e3e2`, the same static aarch64-musl `drm-harness` as the F1–F4 page (1249096 bytes,
  sha256 `823ca178…4322f27c`, equal on host and board after the console transfer); details in
  [`in-fence-imx8m-nano-evk-2026-12-25/build.txt`](in-fence-imx8m-nano-evk-2026-12-25/build.txt).
- NXP i.MX Distro `6.18-wrynose`, kernel `6.18.20-2.0.0-gb096ce610e95`, systemd; not rebooted (same
  boot id at start and end). `card0` is `galcore`, `card1` is `imx-drm`; `card1-HDMI-A-1` connected,
  1920x1080@60. `/dev/galcore` `crw-rw-rw-`. `CONFIG_SYNC_FILE=y`; `SW_SYNC` and `VGEM` off.
- Fence caps (`card1`): `plane 33: IN_FENCE_FD yes`, `crtc 35: OUT_FENCE_PTR yes`. The output is CRTC
  35 (`output index=0 id=35`); A and B use plane 33 alone (`layers=1 assigned=1 planes=33` in every case).
- galcore preflight: `FENCE-SOURCE galcore reason=opened`, `GALCORE-SOURCE abi=nxp-6.4.11
  version=6.4.11 build=1190909 hw_type=2 release_ms=0.040` (the verdict run's own self-test
  `release_ms=0.037`; CPU set-to-readable, not GPU time).
- Display server: `weston.service`, stopped by `display-guard.sh stop` at 00:17:05Z before the F1–F4
  run and restored after this run and the orphan check (`DISPLAY-GUARD restored weston.service active`
  at 00:30:57Z, then checked by hand: see `after.txt`). The harness was the only galcore and DRM
  client during the run (no holder of `/dev/galcore` or `/dev/dri/*` after the stop).

### Preflight (observed 2026-12-25)

- `readiness-latch --fence-source galcore --frame-layers 1` was accepted; it printed
  `fence_frame_layers scenario=readiness-latch-<case> layers=1` once per case, and every `assign` line
  is one layer on plane 33, `kind=primary`. No BLOCKED, no exit 2.
- `hold_limit_ms` is absent from `readiness_latch_params`: galcore has no hold limit.

Parameters, as the harness printed them (`readiness-latch.txt`):

```
readiness_latch_params source=galcore hold_ms=5000 latch_timeout_ms=2500 readiness_timeout_ms=1500,4000,7000 above_hold_default=true margin_ms=500 drop_tolerance_ms=100 report_tolerance_ms=100
```

H = 5000 ms, L = 2500 ms, R = 1500 / 4000 / 7000 ms, the X2's values. Every §7 margin holds:
`R + 500 <= L` (2000 <= 2500) for `below-latch`; `L + 500 <= R` (3000 <= 4000) and `R + 500 <= H`
(4500 <= 5000) for `above-latch`; `R >= H + 1000` (7000 >= 6000) for `above-hold`.

## Verdict run

Board `date -u` 00:28:11Z to 00:28:28Z, root on the console, in the work directory `<dir>`, through the
same wrapper as F1–F4 (background run with a debugfs sampler):

```
./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --fence-source galcore --frame-layers 1 --hold-ms 5000 --latch-timeout-ms 2500 \
  --trace <dir>/readiness-latch-trace.txt readiness-latch
```

VERDICT readiness-latch-below-latch PASS H=5000 L=2500 R=1500: Dropped{B} at t_fwp+R+6ms (buffers TimedOut), no LatchTimeout{B}, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +16ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-latch PASS H=5000 L=2500 R=4000: Dropped{B} at t_fwp+R+18ms (buffers TimedOut), one LatchTimeout{B} at t_submit+L+19ms before the drop, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +15ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-hold PASS H=5000 L=2500 R=7000: one LatchTimeout{B} at t_submit+L+11ms while held, no drop up to t_fwp+R+100ms, Presented{B} +17ms after the signal (engine and screen agree)

(The three lines above are as printed, observed 2026-12-25. "screen" in them is the harness's name for
the kernel flip events; the screen itself was not watched.)

| Case | Verdict | Tag |
| --- | --- | --- |
| below-latch (R < L < H) | PASS | observed 2026-12-25 |
| above-latch (L < R < H) | PASS | observed 2026-12-25 |
| above-hold (R > H) | PASS | observed 2026-12-25 |

Exit status 0 (`exit-status.txt`); kernel log 737 lines before and after. `fence_cleanup
signalled_to=3 result=ok`; the three `galcore_fence` records (points 1 to 3, signal ids 1644 to 1646)
were all set by the harness itself. In each case `fence_state_before_signal=pending`. `trace
lines=32 failed=0`; `trace-check` on the board exit 0.

Times from the `readiness_latch` records (engine ticks in ms, monotonic ns converted to ms; observed
2026-12-25):

| Case | `fwp_tick` / `submit_tick` | `LatchTimeout{B}` | `Dropped{B}` | signal to `UnexpectedLatch{B}` / `Presented{B}` | signal to kernel flip timestamp | `flip_sequence` |
| --- | --- | --- | --- | --- | --- | --- |
| below-latch | 32 / 32 | none (`latch_timeouts=0`) | tick 1538 = `t_fwp+R+6`; 1506.938 ms after `finish_write_pending` | `UnexpectedLatch{B}` 16.121 ms | 16.067 ms | 91543 |
| above-latch | 5082 / 5082 | tick 7601 = `t_submit+L+19` (`latch_timeouts=1`) | tick 9100 = `t_fwp+R+18`; 4018.060 ms after `finish_write_pending` | `UnexpectedLatch{B}` 15.869 ms | 15.772 ms | 91848 |
| above-hold | 10132 / 10132 | tick 12643 = `t_submit+L+11` (`latch_timeouts=1`) | none, watched to tick 17253 (`t_fwp+R+100` = 17232) | `Presented{B}` 16.632 ms | 16.207 ms | 92153 |

The kernel's flip time stamp comes 0.05 to 0.43 ms before the engine reports the event. Signal to flip
is 15.8 to 16.2 ms, about one frame period at 60 Hz, as in F2 of the same session (median 15.5 ms);
that it is the next vblank is inferred, three samples, no latency claim. The drop and latch-timeout
lags (6 to 19 ms after `t_fwp+R` / `t_submit+L`) are inside the 100 ms tolerance; they are larger in
the second case than on the X2 (5 to 9 ms). Why was not looked into (not measured).

The trace agrees: `dropped sub=2 reason=replaced` at 1538; `latch_timeout sub=4` at 7601 and `dropped
sub=4 reason=replaced` at 9100; `latch_timeout sub=6` at 12643 and `latched sub=6` at 15149. There is
no `latched` for sub 2 or sub 4: the engine never presented a dropped B.

## Kernel-side reading: imx-drm debugfs state (observed 2026-12-25)

Plane 33 of `/sys/kernel/debug/dri/1/state`, sampled about every 0.2 s (`plane-state-samples.txt`;
uptime in s), with the case windows from the harness's `t_ns` (CLOCK_MONOTONIC, same scale here):

| Window | plane 33 `fb=` | Tag |
| --- | --- | --- |
| start (17713.66) | `fb=40` `[fbcon]` | observed 2026-12-25 |
| below-latch: A at 17713.734, B committed 17713.746, hold to signal 17718.747 | `fb=44` from 17713.88 to the signal (also the full dump at 17716.16, `plane-state-during-below-latch.txt`) | observed 2026-12-25 |
| above-latch: A at 17718.784, B committed 17718.796, signal 17723.797 | `fb=45` from 17718.83 to 17723.8 | observed 2026-12-25 |
| above-hold: A at 17723.834, B committed 17723.846, signal 17728.847, B flipped 17728.863 | `fb=47` from 17724.00 to the end of sampling (17730.90), **no change at the flip after the signal** | observed 2026-12-25 |
| after exit (17731.12) | `fb=40` `[fbcon]` | observed 2026-12-25 |

- In `above-hold` the kernel flipped B about 16 ms after the signal (`flip_timestamp_ns`, `latched
  sub=6`), yet the sampled id stayed `fb=47` across it. So the debugfs `state` does not show the
  scanned-out buffer: it shows the plane's committed software state, which `drm_atomic_helper_commit`
  swaps in for a nonblocking commit before the worker waits on the in-fence (read from source, Linux
  v6.18, [`drm-core-atomic-helper.md`](drm-core-atomic-helper.md) §2). Each window's id is therefore
  most likely the case's frame B, committed about 12 ms after A and before the first sample (inferred;
  the harness prints no framebuffer ids).
- The same reading for the drop cases: after the engine dropped B (ticks 1538 and 9100) the kernel's
  committed state still held B's commit, which is why the kernel flipped it after the signal. The engine's
  drop cannot withdraw an atomic commit the kernel already accepted, as the note reads (inferred from the
  samples and the `kernel_flip=true` records).
- What stayed on the screen during each hold is therefore not shown by this reading, and no picture is
  claimed. That frame A stayed scanned out until the signal is inferred from the harness's records
  (the kernel flip of B only after `signal_ns` in all three cases) and from F1.

## Order check

`check-fence-order.sh` on `readiness-latch.txt` printed `FENCE-ORDER total=3 violations=3`, `no latched
record` for each case (exit 1, `fence-order.txt`), as on the X2, the NanoPC-T6 and the STM32. The
script pairs each `FENCE-SIGNAL` with a `latched` record in the harness output; F5 prints none, so the
script cannot judge F5 output. A tool gap, not a flip before a signal: the `readiness_latch` records put
the kernel's flip time stamp 16.067, 15.772 and 16.207 ms **after** `signal_ns`. No code was changed.

## Orphan check and dmesg

The run's three ids (1644 to 1646) were given to `drm-harness galcore-release` at the end together with
the F1–F4 run's 24 ids (no `/dev/galcore` holder at the time, weston still stopped). Every id answered
`result=failed step=signal status=-19`, exit 1 (`after.txt`): no galcore fence of the session was left
pending (observed 2026-12-25). Kernel log: 737 lines before and after, no new line.

## Tags used

- **observed 2026-12-25**: read from the board output, the harness log, the trace or the debugfs state on that day.
- **read from source** / **inferred** / **not measured**: as in the design note, marked where used.
- No **screen observation** exists on this page (KVM unavailable).

## Not measured

- The screen, in every case (KVM not leased).
- The scanned-out buffer during the holds: debugfs shows committed state.
- A GPU-signalled galcore fence: every fence here was set from the CPU by the harness.
- Two layers: the card has one plane.
- Whether a commit on the same CRTC between the drop and the flip returns `-EBUSY` (note S17): not
  implemented in the harness.
- Whether scanning out a buffer the engine already released can show a reused buffer's content.
- The optional F4 reference run with the same H and L was not made; F4 of the same session ran with
  H = 5000 and L = 2500 / 10000 on the F1–F4 page.

## Leaving the board as found

- `display-guard.sh restore` printed `DISPLAY-GUARD restored weston.service active` (exit 0) and
  `systemctl is-active weston.service` `active`; 5 s later weston, weston-keyboard and
  weston-desktop-shell ran, weston and seatd held `card1` again, and plane 33 scanned a framebuffer
  allocated by weston (debugfs). No task in D state.
- `card1-HDMI-A-1` connected and enabled; same boot id; no reboot, no power cycle; `lsmod` hash
  unchanged; nothing persisted or changed on the board. The work directory was removed and `/tmp`
  equals its listing from before the session.

## Evidence

Directory [`readiness-latch-imx8m-nano-evk-2026-12-25/`](readiness-latch-imx8m-nano-evk-2026-12-25/)
(redacted with `scripts/redact-board-log.sh`; the work directory is `<dir>`, buffer addresses
`<redacted>`). Shared files of the session (build, board facts, guard stop) are in
[`in-fence-imx8m-nano-evk-2026-12-25/`](in-fence-imx8m-nano-evk-2026-12-25/).

| File | What |
| --- | --- |
| `environment.txt` | kernel, cards and drivers, connector, config, display unit and holders, `lsmod` hash, kernel-log count |
| `fence-source-check.txt` | the galcore preflight (no display needed) |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` |
| `readiness-latch.txt`, `readiness-latch-trace.txt` | the verdict run and its trace |
| `exit-status.txt` | start/end, exit status, kernel-log count, board trace-check |
| `fence-order.txt` | `check-fence-order.sh` on `readiness-latch.txt` |
| `plane-state-samples.txt`, `plane-state-during-below-latch.txt`, `plane-state-after.txt` | imx-drm debugfs state of plane 33 |
| `after.txt` | orphan check of the run's ids, restore and hand check |
