# F5 readiness-latch on the Verdin AM62P (tidss, `pvr-sw` fence, Torizon), observed 2026-12-24

One board session of `drm-harness readiness-latch` (F5) with `--fence-source pvr-sw` on the
Toradex Verdin AM62P, on its running Torizon OS (A53 Linux `tidss` on `/dev/dri/card0`, LVDS
panel; not the R5F, not yakogl, not the M3-03 display path). This is plan #484, item
`rl-verdin-am62p`. The expectations are those of
[`readiness-latch-design.md`](readiness-latch-design.md) (§4, §7, §8); the scenario is
`tools/drm-harness/src/readiness_latch.rs`. The shape follows
[`readiness-latch-nanopc-t6-2026-12-23.md`](readiness-latch-nanopc-t6-2026-12-23.md), and the build,
deploy, container handling and Torizon checks follow
[`in-fence-verdin-am62p-2026-12-23.md`](in-fence-verdin-am62p-2026-12-23.md) and §5a and §6 of
[`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md). Every result below was observed
2026-12-24 (board `date -u`, about 04:21Z to 04:25Z) unless it is tagged otherwise.

This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts
toward none of them. Whether `LatchTimeout` should be suspended while a frame waits on an
acquire fence (open question Q4) stays the owner's decision; this page does not recommend
either way.

FENCE-SOURCE pvr-sw

`pvr-sw` is a CPU-advanced software timeline inside `pvrsrvkm` (the PowerVR driver), wrapped as a
`sync_file`. It is **not a producer** and not a GPU job fence: no GPU work takes part, and the
harness itself advances the timeline to signal the fence (read from source,
[`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md) §0). Every result below
is about how the engine and `tidss` handle a held in-fence from a foreign driver, not about GPU
completion. A time "after the signal" is CPU timeline-advance to event, not a GPU time.

**Short result: all three cases PASS**, that is, the board did what the design note reads from
source. That includes the note's predicted contract break, on the engine and kernel sides: in both
drop cases the engine dropped B on its readiness timeout, the kernel still flipped the withdrawn
commit after the signal, and the engine then reported `UnexpectedLatch{B}`. A PASS here means
"matches the reading", not "the behaviour is right". The screen was **not watched** (no KVM or
camera in this item): the words "engine and screen disagree/agree" in the VERDICT reasons are the
harness's fixed wording for what the note expects, not a screen observation.

Evidence directory:
[`readiness-latch-verdin-am62p-2026-12-24/`](readiness-latch-verdin-am62p-2026-12-24/) (raw
outputs, redacted with `scripts/redact-board-log.sh`; the board's work directory is shown as
`<dir>`).

| File | What |
| --- | --- |
| `torizon-check-before.txt` | `scripts/am62p-torizon-check.sh` over ssh before anything else, `rc=` last |
| `environment.txt` | kernel, uptime, boot id, DRM nodes and drivers, connector status, `docker ps`, `card0` holders, `display-guard.sh detect`, `getty@tty1`, `lsmod` hash, `pvrsrvkm`/`tidss` `dmesg` lines before the session |
| `fence-source-check.txt` | `drm-harness fence-source-check --fence-source pvr-sw` (preflight, demo container still running; no display) |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` |
| `readiness-latch.txt`, `readiness-latch-trace.txt` | the verdict run: `readiness-latch --fence-source pvr-sw --hold-ms 5000 --latch-timeout-ms 2500 --trace ...`, under `display-guard.sh run --drm-master` |
| `exit-status.txt` | exit status of the verdict run |
| `fence-timeout.txt` | the optional F4 reference run with the same H and L |
| `fence-order.txt` | `check-fence-order.sh` on `readiness-latch.txt` (see "Order check") |
| `run-output.txt` | the session script's step log with times, `docker stop`/`docker start` results |
| `dmesg-session.txt` | the 32 kernel lines new during the session |
| `after.txt` | container, `card0` holders, connector, `getty@tty1`, `lsmod` hash, `drm-harness` processes, boot id after the session |
| `torizon-check-after.txt` | `scripts/am62p-torizon-check.sh` over ssh at the end, `rc=` last |

The redactor turned the PowerVR BVNC in two `PVR_K` lines of `environment.txt` into `<ip>`, because
it looks like an IPv4 address; the BVNC is the one named in the firmware lines below them
(`rgx.fw.36.53.104.796`).

## Build and board

- Commit built: `219a9a004fad` (tip of `main` when this item started, with the `--frame-layers`
  change of item `rl-frame-layers` merged). Built with `scripts/cross-aarch64.sh --locked -p
  composition-drm-harness --bin drm-harness` (run with `bash`; the script uses `pipefail`) on the
  task machine: aarch64 musl, static (`file`: ELF 64-bit LSB executable, ARM aarch64, statically
  linked), 2366408 bytes, sha256
  `4f7bafc06b7fbf6d52ed5aded8eaf3bb15e41e3745e8b0dfd5ae967f4cdcd409`, the same on the board after the
  copy. No code was changed and no host tests were run for this item.
- Board: Torizon OS 7.6.1+build.38 (scarthgap), kernel `6.6.138-7.6.1` (Toradex vendor kernel),
  systemd `running`, R5F remoteproc `offline`. Up about 11.8 min at the first check (boot id
  `7e84d87b-…`); not rebooted by this session (same boot id before and after).
- DRM: `card0` driver `tidss`, `card1` and `renderD128` driver `pvrsrvkm`; `renderD128` is
  `crw-rw-rw- root render`. `card0-LVDS-1 status=connected enabled`, 1024x600, `refresh_mhz=58843`.
- Fence caps: planes 31 and 41 `IN_FENCE_FD yes`; CRTC 38 `OUT_FENCE_PTR yes`. A and B use primary
  plane 31 (1024x600) and overlay plane 41 (512x300 at 256,150): `layers=2 assigned=2`.
- `pvr-sw` preflight: `FENCE-SOURCE pvr-sw reason=opened`, `PVR-SW-SOURCE first_point=1
  release_ms=0.032` (exit 0); in the verdict run `release_ms=0.035`. These are software-timeline
  self-test times, not GPU time.
- User: the ordinary lease user (groups `video`, `docker`) over ssh; no root for the harness. sudo
  was used only to read which processes held `card0` (`/proc/*/fd`, read only). One `mktemp -d` work
  directory under `/tmp`, removed afterwards.
- Display: the demo container `slint-fx-demo` (process `shader-effects`) held `card0`, and
  `display-guard.sh detect` listed no display unit. So, as on 2026-12-23, the container was stopped
  by hand for the display runs and started again from the session script's `EXIT` trap; every
  display-guard run printed `DISPLAY-GUARD none` (it stopped nothing).

### Preflight (observed 2026-12-24)

- `readiness-latch --fence-source pvr-sw` was accepted (no code change; `Requested::parse` takes
  `pvr-sw`).
- The parameter checks passed: the run printed its parameters and committed every case, no exit 2
  and no BLOCKED.
- `hold_limit_ms` is **absent** from `readiness_latch_params`, and no `fence_source ...
  hold_limit_ms=` line is printed for `pvr-sw`: the source reports no hold limit, so H = 5000 is
  within the source's limit.

Parameters, as the harness printed them (`readiness-latch.txt`):

```
readiness_latch_params source=pvr-sw hold_ms=5000 latch_timeout_ms=2500 readiness_timeout_ms=1500,4000,7000 above_hold_default=true margin_ms=500 drop_tolerance_ms=100 report_tolerance_ms=100
```

H = 5000 ms, L = 2500 ms in all three cases, R = 1500 / 4000 / 7000 ms (the harness defaults for
H 5000 and L 2500; `above_hold_default=true` and no limit lowered it). These are the plan's values;
nothing in the preflight gave a reason to change them. Every §7 margin holds: `R + 500 <= L` (2000 <=
2500) and `L + 500 <= H` for `below-latch`; `L + 500 <= R` (3000 <= 4000) and `R + 500 <= H` (4500 <=
5000) for `above-latch`; `L + 500 <= H` and `R >= H + 1000` (7000 >= 6000) for `above-hold`.
`pvr-sw` has no own end (no timer ends it), so the "R below the source's own end" recommendation
does not constrain R (inferred from the source's missing limit).

## Verdict run

```
FENCE-SOURCE pvr-sw reason=opened
```

VERDICT readiness-latch-below-latch PASS H=5000 L=2500 R=1500: Dropped{B} at t_fwp+R+6ms (buffers TimedOut), no LatchTimeout{B}, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +1ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-latch PASS H=5000 L=2500 R=4000: Dropped{B} at t_fwp+R+9ms (buffers TimedOut), one LatchTimeout{B} at t_submit+L+14ms before the drop, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +15ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-hold PASS H=5000 L=2500 R=7000: one LatchTimeout{B} at t_submit+L+14ms while held, no drop up to t_fwp+R+100ms, Presented{B} +15ms after the signal (engine and screen agree)

(The three lines above are as printed, observed 2026-12-24.)

Exit status 0 (`exit-status.txt`: `display-guard exit: 0`). The `fence_cleanup` record reads
`signalled_to=3 result=ok`. In each case `fence_state_before_signal=pending` (note §8 BLOCKED rule 5
did not apply; `pvr-sw` has no own limit that could fire). The trace has 37 lines, `trace lines=37
failed=0`.

Times from the `readiness_latch` records (engine ticks in ms, monotonic ns converted to ms;
observed 2026-12-24):

| Case | `fwp_tick` / `submit_tick` | `LatchTimeout{B}` | `Dropped{B}` | signal to `UnexpectedLatch{B}` / `Presented{B}` | signal to kernel flip timestamp | `flip_sequence` |
| --- | --- | --- | --- | --- | --- | --- |
| below-latch | 15 / 16 | none (`latch_timeouts=0`) | tick 1521 = `t_fwp+R+6`; 1506.035 ms after `finish_write_pending` | `UnexpectedLatch{B}` 1.096 ms | 0.858 ms | 45807 |
| above-latch | 5070 / 5072 | tick 7586 = `t_submit+L+14` (`latch_timeouts=1`) | tick 9079 = `t_fwp+R+9`, 1493 ticks after the report; 4008.977 ms after `finish_write_pending` | `UnexpectedLatch{B}` 15.106 ms | 14.914 ms | 46106 |
| above-hold | 10142 / 10143 | tick 12657 = `t_submit+L+14` (`latch_timeouts=1`) | none, watched to tick 17262 (`t_fwp+R+100` = 17242) | `Presented{B}` 15.885 ms | 15.509 ms | 46405 |

In `below-latch` the kernel flip came 0.858 ms after the signal, much sooner than one refresh
(about 17.0 ms at 58.843 Hz): the timeline advance happened just before a vblank, and the flip took
that vblank (inferred from the times; the flip is still after `signal_ns`). The two other cases took
about one refresh, as F2 did on 2026-12-23 (13.9 to 16.6 ms).

The trace (`readiness-latch-trace.txt`) agrees: `dropped ... sub=2 reason=replaced` at 1521 and
`released buf=3`, `buf=4`; `latch_timeout sub=4` at 7586, then `dropped sub=4 reason=replaced` at
9079 and `released buf=7`, `buf=8`; `latch_timeout sub=6` at 12657, then `latched sub=6` at 15160.
There is no `latched` for sub 2 or sub 4: the engine never presented a dropped B.

`backend_latch_timeout_logged=true` in all three cases: the DRM backend's own 1 s latch timer
(`DrmFailure::LatchTimeout`, note S15) fired during each 5000 ms hold, including the two cases whose
submission the engine had already dropped. That is a backend log line, not the engine's
`DisplayEvent::LatchTimeout`, and it is what the note reads (S15, inferred there).

## Observed against the design note, per case

The "Expected" column is the note's §4 reading (read from source for the engine rows, inferred
for the kernel and screen rows). "Kernel side" is the harness's `kernel_flip` (the backend saw the
page-flip event of B's commit) and the flip time stamp. The screen was not watched.

### below-latch (R=1500 < L=2500 < H=5000)

| Point | Expected (note §4.1) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R`, trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+6`, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | no | no (`latch_timeouts=0`) | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` | `presented_tick=none`; `UnexpectedLatch{B}` 1.1 ms after the signal; `latched_after_signal=false` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 0.9 ms after the signal | yes |
| Screen | B shown while the engine says A | not watched (`screen=unobserved`) | not measured |

### above-latch (L=2500 < R=4000 < H=5000)

| Point | Expected (note §4.2) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | `Dropped{B}` at `t_fwp+R`, after the report; trace `Replaced`, buffers `TimedOut` | `Dropped{B}` at `t_fwp+R+9`, 1493 ms after the report, `drop_reason=replaced`, `readiness_after=TimedOut` | yes |
| `LatchTimeout` reported | once, at `t_submit+L`, before the drop | once (`latch_timeouts=1`), `t_submit+L+14` | yes |
| Latched after signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})` | `presented_tick=none`; `UnexpectedLatch{B}` 15.1 ms after the signal | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 14.9 ms after the signal | yes |
| Screen | B shown while the engine says A | not watched (`screen=unobserved`) | not measured |

### above-hold (L=2500 < H=5000 < R=7000)

| Point | Expected (note §4.3) | Observed 2026-12-24 | Match |
| --- | --- | --- | --- |
| Drop reason | none | none (`dropped=false`, `readiness_after=none`), watched to `t_fwp+R+120` ticks | yes |
| `LatchTimeout` reported | once, at `t_submit+L`, before the signal | once, `t_submit+L+14`, while held | yes |
| Latched after signal, engine | `Presented{B}`; `readiness_signalled` then 0 | `Presented{B}` 15.9 ms after the signal; `readiness_signalled_after=0` | yes |
| Latched after signal, kernel | B flips after the signal | `kernel_flip=true`, flip time stamp 15.5 ms after the signal | yes |
| Screen | B shown, engine and screen agree | not watched (`screen=unobserved`) | not measured |

## Reference: F4 `fence-timeout`, same H and L

`fence-timeout --fence-source pvr-sw --hold-ms 5000 --latch-timeout-ms 2500` (`fence-timeout.txt`,
`display-guard exit: 0`, `fence_cleanup signalled_to=2 result=ok`). Quoted inline so that the page
keeps only the three F5 verdict lines: `fence-timeout PASS below L=2500ms: timeout_reported=yes
latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no
latched_after_signal=yes second_timeout=no` (observed 2026-12-24). It repeats the 2026-12-23 F4
result of [`in-fence-verdin-am62p-2026-12-23.md`](in-fence-verdin-am62p-2026-12-23.md): with no
readiness timeout the engine reports the false `LatchTimeout`, B stays pending and latches after the
signal. F5's `above-hold` is the same run with R = 7000 added, and R did not change that outcome.

## Order check

`check-fence-order.sh` on `readiness-latch.txt` printed `FENCE-ORDER total=3 violations=3`, with `no
latched record` for each case (exit 1, `fence-order.txt`), as on the NanoPC-T6 and the
STM32MP257F-DK. The script pairs each `FENCE-SIGNAL` with a `latched` record in the harness output;
F5 polls the engine in its own loop and prints no such record, so the script cannot judge F5 output.
This is a tool gap, not a flip before a signal. From the `readiness_latch` records, the kernel's flip
time stamp came 0.858, 14.914 and 15.509 ms **after** `signal_ns` in the three cases (observed
2026-12-24). No code was changed here.

## dmesg (read only)

670 lines before the session, 702 after (`dmesg-session.txt`). The 32 new lines are the demo
container's network going down at `docker stop` and up again at `docker start` (`docker0`/`veth`),
WLAN scan lines and two network-stack `icmp` lines (addresses redacted). None is from `pvrsrvkm`
(`PVR_K`), `tidss`, DSS or remoteproc, and there is no WARNING or BUG (observed 2026-12-24).

## Tags used

- **observed 2026-12-24**: read from the board output, the harness log or the trace on that day.
- **read from source** / **inferred** / **not measured**: as in the design note, marked where used.

## Not measured

- The screen: no KVM or camera in this item; every case's record says `screen=unobserved`. Whether
  the panel showed B after the signal in the two drop cases is not measured here.
- A GPU job fence from `pvrsrvkm`: every fence here was a software-timeline point advanced by the
  harness from the CPU.
- Whether a commit on the same CRTC between the drop and the flip returns `-EBUSY` (note S17,
  the optional `ebusy_before_flip` probe): the harness does not implement it.
- Repeat runs (one session only); any output other than `LVDS-1`; any kernel other than
  `6.6.138-7.6.1`.
- Serial console and camera were not leased and not needed.

## Torizon boot chain and leaving the board as found

The board never left its Torizon boot chain. The session made no U-Boot, ostree, kernel,
device-tree, firmware or remoteproc change, no driver unbind, no package install, no reflash and no
reboot (observed 2026-12-24):

- `scripts/am62p-torizon-check.sh` over ssh before anything else (`DATE 2026-12-24T04:21:07Z`) and
  after the session (`DATE 2026-12-24T04:24:33Z`) both end with `TORIZON UP`, `rc=0`: Torizon OS
  7.6.1+build.38, kernel `6.6.138-7.6.1`, the same booted ostree deployment, `SYSTEMD running`, R5F
  remoteproc `offline`. Both were run in the plain form (no `--boot-id-before`, which is meant to
  prove a reboot).
- Boot id equal before and after: `BOOT_ID 7e84d87b-0a58-4df3-a972-6789d19f96e1` in both files;
  `PROC_UPTIME` 708.48 s before (a first, identical check at 04:21:01Z read 708.48 s too and is not
  kept separately), 919.92 s after.
- Display container: before, `slint-fx-demo Up 12 minutes` and `shader-effects` (pid 1225) held
  `card0`. `docker stop` exit 0 left `card0` held by nobody. `docker start` ran from the script's
  `EXIT` trap, exit 0; 8 s later `slint-fx-demo Up 8 seconds`, `running=true`, and a new
  `shader-effects` process (pid 3319) held `card0` (`after.txt`); at the end `docker ps` showed
  `slint-fx-demo Up 46 seconds`. `tailscale` was not touched; the container configuration was not
  changed.
- `card0-LVDS-1` `connected enabled` after; `getty@tty1.service` `active` before and after;
  `display-guard.sh detect` listed no unit before or after.
- `lsmod` line count 89 before and after, so no module was loaded or unloaded; the `lsmod` hash
  changed. The hash includes the "Used by" counts, which change when the container's GL client and
  its network are restarted (inferred; the full `lsmod` text before was not kept, so which line
  changed is not measured).
- No `drm-harness` process left. The work directory under `/tmp` was removed; the `/tmp` listing
  afterwards had the same five entries as before.

Final verdict line of `scripts/am62p-torizon-check.sh` over ssh, run after the session
(observed 2026-12-24, board `date -u` 2026-12-24T04:24:33Z, same boot id as before):

```
TORIZON UP
```
