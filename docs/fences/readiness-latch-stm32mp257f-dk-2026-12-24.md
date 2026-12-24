# F5 readiness-latch on the STM32MP257F-DK (LTDC, `stm` DRM, galcore fence), observed 2026-12-24

One board session of `drm-harness readiness-latch` (F5) with `--fence-source galcore` on the
STM32MP257F-DK (Vivante `galcore`, ABI `st-6.4.21`; LTDC under `stm` DRM, HDMI sink captured by its
NanoKVM). This is plan #484, item `rl-stm32mp257f-dk`. The expectations are those of
[`readiness-latch-design.md`](readiness-latch-design.md) (§4, §7, §8); the scenario is
`tools/drm-harness/src/readiness_latch.rs`. The shape follows
[`readiness-latch-nanopc-t6-2026-12-23.md`](readiness-latch-nanopc-t6-2026-12-23.md). Every result
below was observed 2026-12-24 (UTC day of the task machine, about 01:34Z to 01:38Z) unless it is
tagged otherwise. The board's own clock is not synchronised and read 2026-12-23 12:22Z to 12:26Z
during the session, as on the 2026-12-23 in-fence page; the page is dated by the real UTC day.

This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts
toward none of them. Whether `LatchTimeout` should be suspended while a frame waits on an
acquire fence (open question Q4) stays the owner's decision; this page does not recommend
either way.

FENCE-SOURCE galcore

`galcore` here is a Vivante user signal wrapped as a native fence, **not a producer** and not a GPU
job fence: the harness creates the fence and sets the signal itself from the CPU (read from source,
[`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md) §0 and §5). Every result
below is about how the engine and LTDC handle a held in-fence, not about GPU completion. A time
"after the signal" is CPU signal-set to event, not a GPU time.

**Short result: all three cases PASS**, that is, the board did what the design note reads from
source. That includes the note's predicted contract break: in both drop cases the engine dropped
B on its readiness timeout, the kernel still flipped the withdrawn commit after the signal, and
the engine then reported `UnexpectedLatch{B}` while the screen showed frame B. A PASS here means
"matches the reading", not "the behaviour is right".

Evidence directory:
[`readiness-latch-stm32mp257f-dk-2026-12-24/`](readiness-latch-stm32mp257f-dk-2026-12-24/) (raw
outputs, redacted with `scripts/redact-board-log.sh`; the board's work directory is shown as
`<dir>`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, boot id, DRM node and driver, connector status, display services, `getty@tty1`, `/dev/galcore` holders, `lsmod` hash, galcore and DRM `dmesg` lines before the session |
| `fence-source-check.txt` | `drm-harness fence-source-check --fence-source galcore` (preflight; no display needed) |
| `fence-caps.txt` | `drm-harness fence-caps` |
| `readiness-latch.txt`, `readiness-latch-trace.txt` | the verdict run: `readiness-latch --fence-source galcore --hold-ms 5000 --latch-timeout-ms 2500 --trace ...`, under `display-guard.sh run --drm-master` |
| `exit-status.txt` | exit status of the verdict run |
| `fence-timeout.txt` | the optional F4 reference run with the same H and L |
| `fence-order.txt` | `check-fence-order.sh` on `readiness-latch.txt` (see "Order check") |
| `after.txt` | display state, services, `/dev/galcore` holders, `drm-harness` processes, `lsmod` hash, `dmesg` after the session |
| `kvm/` | the paused KVM run `kvm1` (`kvm1.txt`, its pause log `kvm1.kvm`, debugfs plane reads `kvm1-state.txt`), the helper `kvm-run.sh`, and six KVM stills |

The redactor turned the galcore version string in the `dmesg` lines of `environment.txt` and
`after.txt` into `<ip>.1058597`, because it looks like an IPv4 address. The version itself is
`6.4.21`, build 1058597 (`fence-source-check.txt`).

## Build and board

- Commit built: `c31bface4480` (tip of `main` when this item started). Built with
  `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task
  machine: aarch64 musl, static (`file`: ELF 64-bit LSB executable, ARM aarch64, statically linked),
  2366288 bytes, sha256 `0b8b9578a4d21f60ea8dcb494b45e25bd4f8f134542396a9f7ac29a8a0c8a07c`, the same on
  the board.
- Kernel `6.6.129` (ST OpenSTLinux), as on the 2026-12-23 in-fence page. Up about 6.1 h at the
  start; not rebooted by this session (same boot id before and after).
- DRM: `card0` driver `stm32-display` (DRM name `stm`), no render node. `card0-HDMI-A-1
  status=connected enabled`. `/dev/galcore` mode `crw-rw-rw-`.
- Fence caps: planes 34, 42, 49 `IN_FENCE_FD yes`; CRTC 41 `OUT_FENCE_PTR yes`. A and B use primary
  plane 34 (1920x1080) and overlay plane 42 (960x540 at 480,270): `layers=2 assigned=2`.
- galcore preflight: `FENCE-SOURCE galcore reason=opened`, `GALCORE-SOURCE abi=st-6.4.21
  version=6.4.21 build=1058597 hw_type=2 release_ms=0.035` (CPU set-to-readable, not GPU time).
- Display server: weston was running. Every `display-guard.sh` run stopped `display-manager`,
  `weston-graphical-session` and `seatd-weston` and restored all three `active`.
  `getty@tty1.service` was `active` before and after.

### Preflight (observed 2026-12-24)

- `readiness-latch --fence-source galcore` was accepted (no code change; `Requested::parse` takes
  `galcore`).
- The parameter checks passed: the run printed its parameters and committed every case, no BLOCKED.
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

```
FENCE-SOURCE galcore reason=opened
```

VERDICT readiness-latch-below-latch PASS H=5000 L=2500 R=1500: Dropped{B} at t_fwp+R+4ms (buffers TimedOut), no LatchTimeout{B}, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +15ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-latch PASS H=5000 L=2500 R=4000: Dropped{B} at t_fwp+R+0ms (buffers TimedOut), one LatchTimeout{B} at t_submit+L+0ms before the drop, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +15ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-hold PASS H=5000 L=2500 R=7000: one LatchTimeout{B} at t_submit+L+0ms while held, no drop up to t_fwp+R+100ms, Presented{B} +14ms after the signal (engine and screen agree)

(The three lines above are as printed, observed 2026-12-24.)

Exit status 0 (`exit-status.txt`). The `fence_cleanup` record reads `signalled_to=3 result=ok`; the
three `galcore_fence` records of the run (points 1 to 3) were all set by the harness itself, so no
`galcore-release` and no `kill -9` were needed. In each case `fence_state_before_signal=pending`
(note §8 BLOCKED rule 5 did not apply; galcore has no own limit that could fire).

Times from the `readiness_latch` records (engine ticks in ms, monotonic ns converted to ms;
observed 2026-12-24):

| Case | `fwp_tick` / `submit_tick` | `LatchTimeout{B}` | `Dropped{B}` | signal to `UnexpectedLatch{B}` / `Presented{B}` | signal to kernel flip timestamp | `flip_sequence` |
| --- | --- | --- | --- | --- | --- | --- |
| below-latch | 92 / 93 | none (`latch_timeouts=0`) | tick 1596 = `t_fwp+R+4`; 1504.469 ms after `finish_write_pending` | `UnexpectedLatch{B}` 14.911 ms | 15.460 ms | 1313230 |
| above-latch | 5142 / 5142 | tick 7642 = `t_submit+L+0` (`latch_timeouts=1`) | tick 9142 = `t_fwp+R+0`, 1500 ticks after the report; 4000.357 ms after `finish_write_pending` | `UnexpectedLatch{B}` 14.987 ms | 15.500 ms | 1313533 |
| above-hold | 10209 / 10210 | tick 12710 = `t_submit+L+0` (`latch_timeouts=1`) | none, watched to tick 17330 (`t_fwp+R+100` = 17309) | `Presented{B}` 14.165 ms | 14.109 ms | 1313837 |

In the two drop cases the kernel's flip time stamp is about 0.5 ms later than the time the engine
reported `UnexpectedLatch{B}` (observed 2026-12-24). The time stamp is the one the kernel puts in the
page-flip event; why it lies after the event's delivery on `stm` was not looked into (not measured).

The trace (`readiness-latch-trace.txt`) agrees: `dropped ... sub=2 reason=replaced` at 1596;
`latch_timeout sub=4` at 7642, then `dropped sub=4 reason=replaced` at 9142; `latch_timeout sub=6` at
12710, then `latched sub=6` at 15225. There is no `latched` for sub 2 or sub 4: the engine never
presented a dropped B.

`backend_latch_timeout_logged=true` in all three cases: the DRM backend's own 1 s latch timer
(`DrmFailure::LatchTimeout`, note S15) fired during each 5000 ms hold, including the two cases whose
submission the engine had already dropped. That is a backend log line, not the engine's
`DisplayEvent::LatchTimeout`, and it is what the note reads (S15, inferred there).

## Observed against the design note, per case

The "Expected" column is the note's §4 reading (read from source for the engine rows, inferred
for the kernel and screen rows). "Kernel side" is the harness's `kernel_flip` (the backend saw the
page-flip event of B's commit) and the flip time stamp. "Screen" is a KVM observation from the
separate paused `kvm1` run (see "KVM stills"), tagged as such.

### below-latch (R=1500 < L=2500 < H=5000)

| Point | Expected (note §4.1) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R`, trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+4`, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | no | no (`latch_timeouts=0`) | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` | `presented_tick=none`; `UnexpectedLatch{B}` 14.9 ms after the signal; `latched_after_signal=false` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 15.5 ms after the signal | yes |
| Screen | A during the hold; B shown after the signal while the engine says A | frame A (red over green) in the hold, frame B (blue over yellow) after the signal (screen observation, `kvm1`) | yes |

### above-latch (L=2500 < R=4000 < H=5000)

| Point | Expected (note §4.2) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R`, after the report; trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+0`, 1500 ms after the report, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | once, at `t_submit+L`, before the drop | once (`latch_timeouts=1`), `t_submit+L+0` | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` | `presented_tick=none`; `UnexpectedLatch{B}` 15.0 ms after the signal | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 15.5 ms after the signal | yes |
| Screen | A during the hold; B shown after the signal while the engine says A | frame A in the hold, frame B after the signal (screen observation, `kvm1`) | yes |

### above-hold (L=2500 < H=5000 < R=7000)

| Point | Expected (note §4.3) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | none | none (`dropped=false`, `readiness_after=none`), watched to `t_fwp+R+121` ticks | yes |
| `LatchTimeout` reported | once, at `t_submit+L`, before the signal | once, `t_submit+L+0`, while held | yes |
| Latched after signal, engine | `Presented{B}`; `readiness_signalled` then 0 | `Presented{B}` 14.2 ms after the signal; `readiness_signalled_after=0` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 14.1 ms after the signal | yes |
| Screen | A during the hold; B shown, engine and screen agree | frame A in the hold, frame B after the signal (screen observation, `kvm1`) | yes |

## Reference: F4 `fence-timeout`, same H and L

`fence-timeout --fence-source galcore --hold-ms 5000 --latch-timeout-ms 2500` (`fence-timeout.txt`,
exit 0, `fence_cleanup signalled_to=2 result=ok`). Quoted inline so that the page keeps only the
three F5 verdict lines: `fence-timeout PASS below L=2500ms: timeout_reported=yes
latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no
latched_after_signal=yes second_timeout=no` (observed 2026-12-24). It repeats the 2026-12-23 F4 result
of [`in-fence-stm32mp257f-dk-2026-12-23.md`](in-fence-stm32mp257f-dk-2026-12-23.md): with no readiness
timeout the engine reports the false `LatchTimeout`, B stays pending and latches after the signal.
F5's `above-hold` is the same run with R = 7000 added, and R did not change that outcome.

## KVM stills (screen observation)

A KVM screenshot from here takes seconds, and the KVM returned the **previous** picture on the first
screenshot after every change in this session (each time the second screenshot showed the new
picture). So the stills come from a separate run of the same command, `kvm/kvm-run.sh`: it runs the
harness under `display-guard.sh run --drm-master`, waits for a step label in the output, sends
`SIGSTOP` to `drm-harness` at once, and sends `SIGCONT` when told to. Each case was paused twice:
at `-start` (B's fenced commit is in, its galcore fence unsignalled) and at `-signalled` (right after
the harness set the signal). galcore has no own limit, so the paused holds did not end the fence on
their own (the pauses lasted 13.6 to 27.9 s; all three fences were still set by the harness at the
end, `fence_cleanup signalled_to=3 result=ok` in `kvm/kvm1.txt`). The pauses break the harness's
timing, so **every verdict of the KVM run is a FAIL by construction** and none of them is a result
(for example `Dropped{B} 17565 ms after t_fwp+R, over the 100 ms tolerance`; the `above-hold` case
dropped B because the paused hold outlasted R). Those lines stay in `kvm/kvm1.txt`.

| Pause at | What the KVM showed (2nd screenshot) | debugfs `state`, planes 34 / 42 | File | Tag |
| --- | --- | --- | --- | --- |
| `readiness-latch-below-latch-start` | **frame A**, red over green | fb 58 / 59 | [`kvm/below-latch-in-hold.jpg`](readiness-latch-stm32mp257f-dk-2026-12-24/kvm/below-latch-in-hold.jpg) | observed 2026-12-24 |
| `readiness-latch-below-latch-signalled` | **frame B**, blue over yellow | fb 58 / 59 | [`kvm/below-latch-after-signal.jpg`](readiness-latch-stm32mp257f-dk-2026-12-24/kvm/below-latch-after-signal.jpg) | observed 2026-12-24 |
| `readiness-latch-above-latch-start` | **frame A** | fb 62 / 63 | [`kvm/above-latch-in-hold.jpg`](readiness-latch-stm32mp257f-dk-2026-12-24/kvm/above-latch-in-hold.jpg) | observed 2026-12-24 |
| `readiness-latch-above-latch-signalled` | **frame B** | fb 62 / 63 | [`kvm/above-latch-after-signal.jpg`](readiness-latch-stm32mp257f-dk-2026-12-24/kvm/above-latch-after-signal.jpg) | observed 2026-12-24 |
| `readiness-latch-above-hold-start` | **frame A** | fb 66 / 67 | [`kvm/above-hold-in-hold.jpg`](readiness-latch-stm32mp257f-dk-2026-12-24/kvm/above-hold-in-hold.jpg) | observed 2026-12-24 |
| `readiness-latch-above-hold-signalled` | **frame B** | fb 66 / 67 | [`kvm/above-hold-after-signal.jpg`](readiness-latch-stm32mp257f-dk-2026-12-24/kvm/above-hold-after-signal.jpg) | observed 2026-12-24 |
| before and after the session | weston's launcher | not read | not committed | observed 2026-12-24 |

What the screen shows, per case (screen observation, observed 2026-12-24): during each hold LTDC kept
**frame A** while B's commit waited on the unsignalled galcore fence, and after the signal **frame B
appeared in all three cases**, including `below-latch` and `above-latch`, where the engine had dropped
B (in the unpaused verdict run) and still considered frame A current. So in the two drop cases the
engine and the screen disagreed, as the note reads (§4.1, §4.2 "Agreement").

Limits of these stills:

- The `-start` pauses came right after B's commit, before R or L could fire, so the in-hold stills
  show the screen before the drop, not after it. That A stays on screen until the signal also after
  a drop is inferred from the verdict run (`kernel_flip` only after the signal) and from F1, not
  photographed.
- debugfs `state` showed B's framebuffers on planes 34 and 42 already during the in-hold pauses,
  while the screen showed A: it reports the committed atomic state, not what LTDC scans out
  (observed 2026-12-24; the reading of why is inferred). The ids are therefore no evidence for A or
  B; the pictures are.
- The three A stills and the three B stills look alike, because A and B are the same pictures in each
  case. Each case uses new buffers (framebuffer ids 58/59, 62/63, 66/67).
- The stills carry no text and nothing that identifies the board. Their JPEG metadata was removed
  with `scripts/strip-photo-meta.py`; `--check` reports `CLEAN`.

## Order check

`check-fence-order.sh` on `readiness-latch.txt` printed `FENCE-ORDER total=3 violations=3`, with `no
latched record` for each case (exit 1, `fence-order.txt`), as on the NanoPC-T6. The script pairs each
`FENCE-SIGNAL` with a `latched` record in the harness output; F5 polls the engine in its own loop and
prints no such record, so the script cannot judge F5 output. This is a tool gap, not a flip before a
signal. From the `readiness_latch` records, the kernel's flip time stamp came 15.460, 15.500 and
14.109 ms **after** `signal_ns` in the three cases (observed 2026-12-24). No code was changed here.

## dmesg (read only)

1260 lines before the session, 1266 after. The six new lines are network-stack `icmp` lines (addresses
withheld, not committed); none is from galcore, LTDC or DRM (observed 2026-12-24).

## Tags used

- **observed 2026-12-24**: read from the board output, the harness log, debugfs or a KVM still on
  that day.
- **screen observation**: what the KVM showed, a subset of observed.
- **read from source** / **inferred** / **not measured**: as in the design note, marked where used.

## Not measured

- A GPU-signalled galcore fence: every fence here was set from the CPU by the harness.
- Whether a commit on the same CRTC between the drop and the flip returns `-EBUSY` (note S17,
  the optional `ebusy_before_flip` probe): the harness does not implement it.
- The screen in the verdict run itself: its record says `screen=unobserved`; the stills come from
  the paused `kvm1` run of the same command.
- Frame A on screen after a drop and before the signal (see "Limits of these stills").
- Console and reset were not leased and not needed.

## Leaving the board as found

- display-guard stopped `display-manager`, `weston-graphical-session` and `seatd-weston` in each of
  the three display runs and restored all three `active`; weston, `weston-keyboard` and
  `weston-desktop-shell` were again the only `/dev/galcore` holders, and the KVM showed weston's
  launcher at the end (`after.txt`). `getty@tty1.service` was `active` before and after.
- `card0-HDMI-A-1` `connected` `enabled` after the session. Same boot id; the board was not
  rebooted and not reflashed.
- `lsmod` hash and line count (122) identical before and after; no module was loaded or unloaded. No
  tunable, udev, seat or DRM configuration was written, no galcore debugfs file was read, no package
  was installed.
- No `drm-harness` process left. The work directory under `/tmp` and the display-guard state files
  were removed; the `/tmp` listing afterwards had the same ten entries as before.
