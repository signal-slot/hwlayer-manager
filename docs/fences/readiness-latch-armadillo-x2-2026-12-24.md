# F5 readiness-latch on the Armadillo-X2 (i.MX 8M Plus, LCDIF under `imx-drm`, galcore fence, one layer), observed 2026-12-24

One board session of `drm-harness readiness-latch` (F5) with `--fence-source galcore --frame-layers 1`
on the Armadillo-X2 (Vivante `galcore`, ABI `nxp-6.4.11`; LCDIF under `imx-drm`, HDMI sink captured
by its NanoKVM). This is plan #484, item `rl-armadillo-x2`. The expectations are those of
[`readiness-latch-design.md`](readiness-latch-design.md) (§4, §7, §8); the scenario is
`tools/drm-harness/src/readiness_latch.rs`; the procedure is §5a of
[`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md). The shape follows
[`readiness-latch-nanopc-t6-2026-12-23.md`](readiness-latch-nanopc-t6-2026-12-23.md) and the
galcore page of the same day, [`readiness-latch-stm32mp257f-dk-2026-12-24.md`](readiness-latch-stm32mp257f-dk-2026-12-24.md).
Every result below was observed 2026-12-24 (board `date -u` 04:04:00Z to 04:07:17Z; the board's
clock and the task machine agreed on the day) unless it is tagged otherwise.

This page is portability evidence only, outside the milestones. Nothing here is M1, M2 or M3
evidence and it counts toward none of them. Whether `LatchTimeout` should be suspended while a frame waits on an
acquire fence (open question Q4) stays the owner's decision; this page does not recommend
either way.

FENCE-SOURCE galcore

`galcore` here is a Vivante user signal wrapped as a native fence, **not a producer** and not a GPU
job fence: the harness creates the fence and sets the signal itself from the CPU (read from source,
[`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md) §0 and §5). Every result
below is about how the engine and LCDIF handle a held in-fence, not about GPU completion. A time
"after the signal" runs from the CPU's signal set to the event, not from a GPU completion.

**One layer, and why.** `imx-drm` gives each CRTC one plane (planes 32 and 35, both `kind=primary`,
only 35 on the HDMI CRTC). A two-layer frame cannot be planned there: F1, F2 and F4 failed in planning
on 2026-12-22 ([`in-fence-armadillo-x2-2026-12-22.md`](in-fence-armadillo-x2-2026-12-22.md)), and F1–F4
passed with `--frame-layers 1` on 2026-12-23
([`in-fence-armadillo-x2-2026-12-23.md`](in-fence-armadillo-x2-2026-12-23.md)). So frames A and B here
are each one full-screen 1920x1080 buffer on primary plane 35 (the same picture as the two-layer
frames, red over green and blue over yellow, drawn into one buffer), and B's buffer carries the
`IN_FENCE_FD`. The results come from a different frame shape (one plane) than the two-layer F5 pages
and are kept apart from them (inferred).

**Short result: all three cases PASS**, that is, the board did what the design note predicts from
reading the source. That includes the contract break the note predicts. In both drop cases the
engine dropped B on its readiness timeout, the kernel still flipped the withdrawn commit after the
signal, and the engine then reported `UnexpectedLatch{B}` while the screen showed frame B. A PASS
here means "matches the reading", not "the behaviour is right". The outcome is the same as on the
STM32MP257F-DK (two layers, galcore `st-6.4.21`) the same day.

Evidence directory:
[`readiness-latch-armadillo-x2-2026-12-24/`](readiness-latch-armadillo-x2-2026-12-24/) (raw outputs,
redacted with `scripts/redact-board-log.sh`; the board's work directory is shown as `<dir>`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, boot id, DRM cards and drivers, connector status, OpenRC display services (none), compositor and `/dev/galcore` or `/dev/dri` holders (none), `lsmod` hash, `CONFIG_SYNC_FILE`, galcore and DRM `dmesg` lines, `/tmp` and `x2-display-state.sh snapshot` before the session |
| `fence-source-check.txt` | `drm-harness fence-source-check --fence-source galcore` (preflight; no display needed) |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` |
| `readiness-latch.txt`, `readiness-latch-trace.txt` | the verdict run: `--fence-source galcore --frame-layers 1 --hold-ms 5000 --latch-timeout-ms 2500 --trace ... readiness-latch`, under `display-guard.sh run --drm-master` |
| `exit-status.txt` | exit status of the verdict run, `date -u` and kernel-log line count around it |
| `fence-timeout.txt` | the optional F4 reference run with the same H, L and one layer |
| `fence-order.txt` | `check-fence-order.sh` on `readiness-latch.txt` (see "Order check") |
| `after.txt` | connectors, `drm-harness` processes, device holders, the release-by-id orphan check, `lsmod` hash, kernel-log line count, `x2-display-state.sh compare`, `/tmp` after cleanup, boot id |
| `kvm/` | the paused KVM run `kvm1` (`kvm1.txt`, its pause log `kvm1.kvm`), the helper `kvm-run.sh`, and six KVM stills |

## Build and board

- Commit built: `a82c8ee5a28e` (tip of `main` when this item started, with item `rl-frame-layers`
  merged). Built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` on the task machine (rustc 1.100.1, `rust-lld`): aarch64 musl, static (`file`: ELF
  64-bit LSB executable, ARM aarch64, statically linked), 2366408 bytes, sha256
  `4f7bafc06b7fbf6d52ed5aded8eaf3bb15e41e3745e8b0dfd5ae967f4cdcd409`, the same on the board after
  the copy.
- Armadillo Base OS (Alpine, OpenRC), kernel `6.12.105-0-at`, up about 50 min at the start; not
  rebooted by this session (same boot id before and after).
- DRM: `card0` is `galcore`, `card1` is `imx-drm`. `card1-HDMI-A-1 status=connected enabled
  1920x1080`, `LVDS-1` disconnected. `/dev/galcore` `crw------- root root` (root needed, as the
  harness help says). `CONFIG_SYNC_FILE=y`.
- Fence caps (`card1`): planes 32 and 35 `IN_FENCE_FD yes`; CRTCs 34 and 37 `OUT_FENCE_PTR yes`. The
  HDMI output is CRTC 37 (`output index=0 id=37`); A and B use primary plane 35 alone:
  `layers=1 assigned=1 planes=35` in every case.
- galcore preflight: `FENCE-SOURCE galcore reason=opened`, `GALCORE-SOURCE abi=nxp-6.4.11
  version=6.4.11 build=1190909 hw_type=2 release_ms=0.030` (the verdict run's own self-test:
  `release_ms=0.026`; CPU set-to-readable, not GPU time).
- Display server: none. No compositor, no GL client, no holder of `/dev/galcore` or `/dev/dri/*`
  before the session; the screen showed the kernel's fbcon console. Every `display-guard.sh` run
  printed `DISPLAY-GUARD no-systemd: units not managed` at start and end (no unit to stop on OpenRC,
  as on 2026-12-23). The harness was the only galcore and DRM client throughout.

### Preflight (observed 2026-12-24)

- `readiness-latch --fence-source galcore --frame-layers 1` was accepted (no code change; item
  `rl-frame-layers` added `--frame-layers` to readiness-latch, and `Requested::parse` takes `galcore`).
- It printed `fence_frame_layers scenario=readiness-latch-<case> layers=1` once per case (three
  lines), and every `assign` line is one layer on plane 35, `kind=primary`. No `BLOCKED one-layer
  frame not on the primary plane` appeared.
- The parameter checks passed: the run printed its parameters and committed every case, no exit 2,
  no BLOCKED.
- `hold_limit_ms` is **absent** from `readiness_latch_params` (and no `fence_source ...
  hold_limit_ms=` line is printed for galcore): galcore has no hold limit, so H = 5000 is within the
  source's limit.

Parameters, as the harness printed them (`readiness-latch.txt`):

```
readiness_latch_params source=galcore hold_ms=5000 latch_timeout_ms=2500 readiness_timeout_ms=1500,4000,7000 above_hold_default=true margin_ms=500 drop_tolerance_ms=100 report_tolerance_ms=100
```

H = 5000 ms, L = 2500 ms in all three cases, R = 1500 / 4000 / 7000 ms (the harness defaults for
H 5000 and L 2500; `above_hold_default=true` and no limit lowered it). These are the plan's values;
nothing in the preflight gave a reason to change them. Every §7 margin holds: `R + 500 <= L` (2000 <=
2500) and `L + 500 <= H` for `below-latch`; `L + 500 <= R` (3000 <= 4000) and `R + 500 <= H` (4500 <=
5000) for `above-latch`; `L + 500 <= H` and `R >= H + 1000` (7000 >= 6000) for `above-hold`.
galcore has no own end, so the "R below the source's own end" recommendation does not constrain R
(inferred from the source's missing limit).

## Verdict run

Board `date -u` 04:04:43Z to 04:05:00Z, root over ssh, in one `mktemp -d` work directory (`<dir>`):

```
sh ./display-guard.sh run --drm-master <dir>/guard-readiness-latch.state -- \
  ./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --fence-source galcore --frame-layers 1 --hold-ms 5000 --latch-timeout-ms 2500 \
  --trace <dir>/out/readiness-latch-trace.txt readiness-latch
```

```
FENCE-SOURCE galcore reason=opened
fence_frame_layers scenario=readiness-latch-below-latch layers=1
```

VERDICT readiness-latch-below-latch PASS H=5000 L=2500 R=1500: Dropped{B} at t_fwp+R+9ms (buffers TimedOut), no LatchTimeout{B}, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +15ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-latch PASS H=5000 L=2500 R=4000: Dropped{B} at t_fwp+R+8ms (buffers TimedOut), one LatchTimeout{B} at t_submit+L+5ms before the drop, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +16ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-hold PASS H=5000 L=2500 R=7000: one LatchTimeout{B} at t_submit+L+8ms while held, no drop up to t_fwp+R+100ms, Presented{B} +17ms after the signal (engine and screen agree)

(The three lines above are as printed, observed 2026-12-24.)

Exit status 0 (`exit-status.txt`); kernel log 424 lines before and after. The `fence_cleanup` record
reads `signalled_to=3 result=ok`; the three `galcore_fence` records of the run (points 1 to 3, signal
ids 97 to 99) were all set by the harness itself, so no `galcore-release` and no `kill -9` were
needed. In each case `fence_state_before_signal=pending` (note §8 BLOCKED rule 5 did not apply;
galcore has no own limit that could fire). `trace lines=32 failed=0`.

Times from the `readiness_latch` records (engine ticks in ms, monotonic ns converted to ms;
observed 2026-12-24):

| Case | `fwp_tick` / `submit_tick` | `LatchTimeout{B}` | `Dropped{B}` | signal to `UnexpectedLatch{B}` / `Presented{B}` | signal to kernel flip timestamp | `flip_sequence` |
| --- | --- | --- | --- | --- | --- | --- |
| below-latch | 32 / 32 | none (`latch_timeouts=0`) | tick 1541 = `t_fwp+R+9`; 1509.154 ms after `finish_write_pending` | `UnexpectedLatch{B}` 15.257 ms | 15.196 ms | 949 |
| above-latch | 5064 / 5064 | tick 7569 = `t_submit+L+5` (`latch_timeouts=1`) | tick 9072 = `t_fwp+R+8`, 1503 ticks after the report; 4008.163 ms after `finish_write_pending` | `UnexpectedLatch{B}` 16.802 ms | 16.461 ms | 1253 |
| above-hold | 10098 / 10098 | tick 12606 = `t_submit+L+8` (`latch_timeouts=1`) | none, watched to tick 17219 (`t_fwp+R+100` = 17198) | `Presented{B}` 16.522 ms | 16.152 ms | 1557 |

Here the kernel's flip time stamp comes 0.06 to 0.37 ms **before** the engine reports the event
(observed 2026-12-24). On the STM32MP257F-DK it came about 0.5 ms after. Signal to flip is 15.2 to
16.5 ms, about one frame period at 60 Hz, as in F2 on 2026-12-23 (median 15.6 ms). That this is the
next vblank is inferred; three samples, no latency claim. The drops came 8 to 9 ms after `t_fwp+R`,
well inside the 100 ms tolerance. The latch timeouts came 5 and 8 ms after `t_submit+L`, also inside
the tolerance. Why these lags are a few ms larger than on the STM32 (0 to 4 ms) was not looked into
(not measured).

The trace (`readiness-latch-trace.txt`) agrees: `dropped sub=2 reason=replaced` at 1541; then
`latch_timeout sub=4` at 7569 and `dropped sub=4 reason=replaced` at 9072; then `latch_timeout sub=6`
at 12606 and `latched sub=6` at 15115. There is no `latched` for sub 2 or sub 4: the engine never
presented a dropped B. The dropped commits' buffers were released at the drop (`released buf=2
sub=2` at 1541, `released buf=4 sub=4` at 9072), while the kernel still had them in the pending
commit and flipped them later (see "Not measured").

`backend_latch_timeout_logged=true` in all three cases: the DRM backend's own 1 s latch timer
(`DrmFailure::LatchTimeout`, note S15) fired during each 5000 ms hold, including the two cases whose
submission the engine had already dropped. That is a backend log line, not the engine's
`DisplayEvent::LatchTimeout`, and it matches the note (S15, inferred there).

## Observed against the design note, per case

The "Expected" column is the note's §4 prediction (read from source for the engine rows, inferred
for the kernel and screen rows). "Kernel side" is the harness's `kernel_flip` (the backend saw the
page-flip event of B's commit) and the flip time stamp. "Screen" is a KVM observation from the
separate paused `kvm1` run (see "KVM stills"), tagged as such.

### below-latch (R=1500 < L=2500 < H=5000)

| Point | Expected (note §4.1) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R`, trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+9`, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | no | no (`latch_timeouts=0`) | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` | `presented_tick=none`; `UnexpectedLatch{B}` 15.3 ms after the signal; `latched_after_signal=false` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 15.2 ms after the signal | yes |
| Screen | A during the hold; B shown after the signal while the engine says A | frame A (red over green) in the hold, frame B (blue over yellow) after the signal (screen observation, `kvm1`) | yes |

### above-latch (L=2500 < R=4000 < H=5000)

| Point | Expected (note §4.2) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R`, after the report; trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+8`, 1503 ms after the report, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | once, at `t_submit+L`, before the drop | once (`latch_timeouts=1`), `t_submit+L+5` | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` | `presented_tick=none`; `UnexpectedLatch{B}` 16.8 ms after the signal | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 16.5 ms after the signal | yes |
| Screen | A during the hold; B shown after the signal while the engine says A | frame A in the hold, frame B after the signal (screen observation, `kvm1`) | yes |

### above-hold (L=2500 < H=5000 < R=7000)

| Point | Expected (note §4.3) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | none | none (`dropped=false`, `readiness_after=none`), watched to `t_fwp+R+121` ticks | yes |
| `LatchTimeout` reported | once, at `t_submit+L`, before the signal | once, `t_submit+L+8`, while held | yes |
| Latched after signal, engine | `Presented{B}`; `readiness_signalled` then 0 | `Presented{B}` 16.5 ms after the signal; `readiness_signalled_after=0` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 16.2 ms after the signal | yes |
| Screen | A during the hold; B shown, engine and screen agree | frame A in the hold, frame B after the signal (screen observation, `kvm1`) | yes |

## Reference: F4 `fence-timeout`, same H and L, one layer

`--fence-source galcore --frame-layers 1 --hold-ms 5000 --latch-timeout-ms 2500 fence-timeout`
(`fence-timeout.txt`, board 04:05:17Z to 04:05:27Z, exit 0, `fence_frame_layers scenario=fence-timeout
layers=1`, `fence_cleanup signalled_to=2 result=ok`). Quoted inline so that the page keeps only the
three F5 verdict lines: `fence-timeout PASS below L=2500ms: timeout_reported=yes
latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no
latched_after_signal=yes second_timeout=no` (observed 2026-12-24). It repeats the 2026-12-23 F4 result
of [`in-fence-armadillo-x2-2026-12-23.md`](in-fence-armadillo-x2-2026-12-23.md). With no readiness
timeout the engine reports the false `LatchTimeout`, B stays pending and latches after the signal.
F5's `above-hold` is the same run with R = 7000 added, and R did not change that outcome.

## KVM stills (screen observation)

The KVM returned the **previous** picture on the first screenshot after every change in this session,
as on the STM32 the same day. Each time, the second screenshot showed the new picture, and that is
the one kept. A screenshot also takes seconds. So the stills come from a separate run of the same
command, `kvm/kvm-run.sh`: the STM32 page's helper with two changes, `/dev/dri/card1` and
`--frame-layers 1`. It runs the harness under `display-guard.sh run --drm-master`, waits for a step
label in the output, sends `SIGSTOP` to `drm-harness` at once, and sends `SIGCONT` when told to.
Each case was paused twice: at `-start` (B's fenced commit is in, its galcore fence unsignalled)
and at `-signalled` (right after the harness set the signal). galcore has no own limit, so the paused
holds did not end the fence on their own. The pauses lasted 10.35 to 16.63 s (`kvm/kvm1.kvm`), and
all three fences (ids 106 to 108) were still set by the harness at the end (`fence_cleanup
signalled_to=3 result=ok` in `kvm/kvm1.txt`). The pauses break the harness's timing, so **every
verdict of the KVM run is a FAIL by construction** and none of them is a result. For example, one
reads `Dropped{B} 10087 ms after t_fwp+R, over the 100 ms tolerance`, and the `above-hold` case
dropped B because the paused hold outlasted R. Those lines stay in `kvm/kvm1.txt` (exit 1).

| Pause at | What the KVM showed (2nd screenshot) | File | Tag |
| --- | --- | --- | --- |
| `readiness-latch-below-latch-start` | **frame A**, red over green | [`kvm/below-latch-in-hold.jpg`](readiness-latch-armadillo-x2-2026-12-24/kvm/below-latch-in-hold.jpg) | observed 2026-12-24 |
| `readiness-latch-below-latch-signalled` | **frame B**, blue over yellow | [`kvm/below-latch-after-signal.jpg`](readiness-latch-armadillo-x2-2026-12-24/kvm/below-latch-after-signal.jpg) | observed 2026-12-24 |
| `readiness-latch-above-latch-start` | **frame A** | [`kvm/above-latch-in-hold.jpg`](readiness-latch-armadillo-x2-2026-12-24/kvm/above-latch-in-hold.jpg) | observed 2026-12-24 |
| `readiness-latch-above-latch-signalled` | **frame B** | [`kvm/above-latch-after-signal.jpg`](readiness-latch-armadillo-x2-2026-12-24/kvm/above-latch-after-signal.jpg) | observed 2026-12-24 |
| `readiness-latch-above-hold-start` | **frame A** | [`kvm/above-hold-in-hold.jpg`](readiness-latch-armadillo-x2-2026-12-24/kvm/above-hold-in-hold.jpg) | observed 2026-12-24 |
| `readiness-latch-above-hold-signalled` | **frame B** | [`kvm/above-hold-after-signal.jpg`](readiness-latch-armadillo-x2-2026-12-24/kvm/above-hold-after-signal.jpg) | observed 2026-12-24 |
| before and after the session | the kernel's fbcon console | not committed (it shows the board's boot log) | observed 2026-12-24 |

What the screen shows, per case (screen observation, observed 2026-12-24): during each hold LCDIF
kept **frame A** while B's commit waited on the unsignalled galcore fence. After the signal, **frame
B appeared in all three cases**. That includes `below-latch` and `above-latch`, where the engine had
dropped B (in the unpaused verdict run) and still considered frame A current. So in the two drop
cases the engine and the screen disagreed, as the note predicts (§4.1, §4.2 "Agreement").

Limits of these stills:

- The `-start` pauses came right after B's commit, before R or L could fire, so the in-hold stills
  show the screen before the drop, not after it. That A stays on screen until the signal also after
  a drop is inferred from the verdict run (`kernel_flip` only after the signal) and from F1, not
  photographed.
- debugfs is not mounted on this board (`/sys/kernel/debug/dri` is absent), so no plane state was
  read; the pictures are the only screen evidence.
- The three A stills and the three B stills look alike, because A and B are the same pictures in
  each case. Each case uses new buffers (buffers 1/2, 3/4, 5/6 in the run's `assign` lines).
- The stills carry no text and nothing that identifies the board. Their JPEG metadata was removed
  with `scripts/strip-photo-meta.py`; `--check` reports `CLEAN`.

## Order check

`check-fence-order.sh` on `readiness-latch.txt` printed `FENCE-ORDER total=3 violations=3`, with `no
latched record` for each case (exit 1, `fence-order.txt`), as on the NanoPC-T6 and the STM32. The
script pairs each `FENCE-SIGNAL` with a `latched` record in the harness output. F5 polls the engine
in its own loop and prints no such record, so the script cannot judge F5 output. This is a tool gap,
not a flip before a signal. The `readiness_latch` records show the kernel's flip time stamp 15.196,
16.461 and 16.152 ms **after** `signal_ns` in the three cases (observed 2026-12-24). No code was
changed here.

## Orphan check and dmesg

The session's eight `galcore_fence` ids (97 to 99 of the verdict run, 102 and 103 of the F4 run, 106
to 108 of the KVM run) were given to `drm-harness galcore-release` at the end (`after.txt`, no
`/dev/galcore` holder at the time). Every id answered `galcore_release signal_id=<id> result=failed
step=signal status=-19`, exit 1. Status `-19` means the id is no longer in the driver's signal table,
as on 2026-12-23, so no galcore fence of the session was left pending (observed 2026-12-24).

Kernel log: 424 lines before the session and 424 after it, so no new line (observed 2026-12-24).

## Tags used

- **observed 2026-12-24**: read from the board output, the harness log or a KVM still on that day.
- **screen observation**: what the KVM showed, a subset of observed.
- **read from source** / **inferred** / **not measured**: as in the design note, marked where used.

## Not measured

- A GPU-signalled galcore fence: every fence here was set from the CPU by the harness.
- Two layers on this board: `imx-drm` has one plane per CRTC, so only the one-layer shape was run.
- Whether a commit on the same CRTC between the drop and the flip returns `-EBUSY` (note S17,
  the optional `ebusy_before_flip` probe): the harness does not implement it.
- Whether scanning out a buffer the engine already released (buffers 2 and 4, released at the drop
  and flipped after the signal) can show a reused buffer's content. Here the buffers were not
  redrawn, so the screen showed B; a producer that reused them could show something else (inferred
  from the trace, not measured).
- The screen in the verdict run itself: its record says `screen=unobserved`; the stills come from
  the paused `kvm1` run of the same command.
- Frame A on screen after a drop and before the signal (see "Limits of these stills").
- Console and reset were not leased and not needed.

## Leaving the board as found

- display-guard printed `no-systemd: units not managed` in each of the three display runs; no
  compositor ran before or after, and the KVM showed the fbcon console again at the end.
  `x2-display-state.sh compare` of the snapshots before and after printed `SAME` (exit 0).
- `card1-HDMI-A-1` `connected` `enabled` 1920x1080 after the session, as before. Same boot id; the
  board was not rebooted and not reflashed. No boot loader, U-Boot environment, kernel, device-tree,
  module, package, tunable or service change; nothing was persisted.
- `lsmod` hash identical before and after. No galcore debugfs file was read.
- No `drm-harness` process and no holder of `/dev/galcore` or `/dev/dri/*` left. The work directory
  under `/tmp` was removed. `/tmp` was empty before the session and empty after it.
