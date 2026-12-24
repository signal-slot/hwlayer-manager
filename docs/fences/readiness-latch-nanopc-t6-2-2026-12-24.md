# F5 readiness-latch on the NanoPC-T6-2 (RK3588 VOP2, panthor fence), observed 2026-12-24

One board session of `drm-harness readiness-latch` (F5) with `--fence-source panthor` on the
second NanoPC-T6 (Mali-G610, VOP2). This is plan #485, item `rl-nanopc-t6-2`. The expectations
are those of [`readiness-latch-design.md`](readiness-latch-design.md) (§4, §7, §8); the scenario
is `tools/drm-harness/src/readiness_latch.rs`. Every result below was observed 2026-12-24 (board
`date -u`, 03:33:02Z to 03:33:38Z) unless it is tagged otherwise. No KVM, console or power was
leased: the session is log only, over ssh.

This page is portability evidence only. Nothing here is M1, M2 or M3 evidence and it counts
toward none of them. Whether `LatchTimeout` should be suspended while a frame waits on an
acquire fence (open question Q4) stays the owner's decision; this page does not recommend
either way.

**Short result: all three cases BLOCKED, no connected output.** The panthor fence source opened
(`FENCE-SOURCE panthor reason=opened`) and every plane has `IN_FENCE_FD`, but both HDMI
connectors of this board were `disconnected` before, during and after the session, as on every
earlier page of this board (2026-12-12, 2026-12-15). The harness found no output to drive,
committed nothing and created no fence in any case. So none of the note's §4 readings was
tested here: there is no drop reason, no `LatchTimeout` report and no latch to compare with the
first NanoPC-T6.

Evidence directory:
[`readiness-latch-nanopc-t6-2-2026-12-24/`](readiness-latch-nanopc-t6-2-2026-12-24/) (raw outputs,
redacted with `scripts/redact-board-log.sh`; the board's work directory is shown as `<dir>`, the
display-guard state file as `<guard-state>`).

| File | What |
| --- | --- |
| `commands.txt` | the exact commands of the session, in order |
| `environment.txt` | kernel, uptime, DRM nodes and drivers, connector status, `vop2/summary`, display units, `getty@tty1`, `lsmod` hash, panthor `dmesg` before the session |
| `fence-caps.txt` | `drm-harness fence-caps` |
| `usage-error-first-attempt.txt`, `usage-error-exit.txt` | a first try with a wrong command form (`drm-harness run readiness-latch ...`): usage text, exit 2, nothing opened or committed |
| `readiness-latch.txt`, `readiness-latch-trace.txt` | the verdict run: `readiness-latch --fence-source panthor --hold-ms 3000 --latch-timeout-ms 1500 --readiness-timeout-ms 1000,2000,4500 --trace ...`, under `display-guard.sh run --drm-master` |
| `exit-status.txt`, `run-time.txt` | exit status and board `date -u` before and after the verdict run |
| `fence-timeout.txt` | the optional F4 reference run with the same H and L |
| `fence-order.txt` | `check-fence-order.sh` on `readiness-latch.txt` (see "Order check") |
| `dmesg-panthor-session.txt` | panthor `dmesg` lines after the session (read only) |
| `after.txt` | connectors, `vop2/summary`, display units, `getty@tty1`, `lsmod` hash, `drm-harness` processes, job timeout count after the session |

## Build and board

- Commit built: `a82c8ee5` (tip of `main` when this item started). Built with
  `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task
  machine: aarch64 musl, static (`file`: ELF 64-bit LSB executable, ARM aarch64, statically
  linked). The image had what the script needs.
- Kernel `6.18.65-current-rockchip64` (Armbian trixie), the same as the earlier pages of this
  board. Up about 14 days at the start; not rebooted by this session.
- DRM: `card0` driver `rockchip-drm`, `card1` and `renderD128` driver `panthor`.
  `card0-HDMI-A-1` and `card0-HDMI-A-2` both `status=disconnected disabled`, no modes, EDID 0
  bytes. `vop2/summary`: `Video Port0: DISABLED`, `Video Port1: DISABLED`.
- Fence caps: planes 33, 39, 45, 51, 57, 63, 69, 75 `IN_FENCE_FD yes`; CRTCs 81, 82
  `OUT_FENCE_PTR yes` (exit 0), the same as the first NanoPC-T6.
- No display server: every `display-guard.sh` stop and restore printed `DISPLAY-GUARD none`.
  `getty@tty1.service` was `active` before and after. No other GL client and no `drm-harness`
  process ran during the session (the last `yakogl-run-end` marker in `dmesg` is from before the
  session).

Parameters, as the harness printed them (`readiness-latch.txt`):

```
readiness_latch_params source=panthor hold_ms=3000 latch_timeout_ms=1500 readiness_timeout_ms=1000,2000,4500 above_hold_default=false hold_limit_ms=4000 margin_ms=500 drop_tolerance_ms=100 report_tolerance_ms=100
```

H = 3000 ms, L = 1500 ms in all three cases, R = 1000 / 2000 / 4500 ms (below-latch /
above-latch / above-hold), the values of the first NanoPC-T6 run so the two boards compare
directly. H = 3000 ms is within the 4000 ms panthor hold limit (`hold_limit_ms=4000`, panthor's
5 s job timeout less margin). Every §7 margin holds: `R + 500 <= L` (1500 <= 1500),
`L + 500 <= H`, `L + 500 <= R` (2000 <= 2000), `R + 500 <= H`, and `R >= H + 1000` (4500 >=
4000); R = 4500 is the note's recommended bound for panthor. `above_hold_default=false` here
because R for above-hold was given on the command line; the first NanoPC-T6 run took the
default (also 4500).

## Verdict run

```
FENCE-SOURCE panthor reason=opened
```

VERDICT readiness-latch-below-latch BLOCKED no connected output: both HDMI connectors disconnected, nothing committed, no fence created (harness line FAIL no connected output); observed 2026-12-24
VERDICT readiness-latch-above-latch BLOCKED no connected output: both HDMI connectors disconnected, nothing committed, no fence created (harness line FAIL no connected output); observed 2026-12-24
VERDICT readiness-latch-above-hold BLOCKED no connected output: both HDMI connectors disconnected, nothing committed, no fence created (harness line FAIL no connected output); observed 2026-12-24

What the harness printed per case, quoted inline so that the page keeps only the three verdict
lines above (observed 2026-12-24): `error scenario=readiness-latch-<case> message="no connected
output"` followed by `VERDICT readiness-latch-<case> FAIL no connected output`, for each of
`below-latch`, `above-latch` and `above-hold`. Then `fence_cleanup signalled_to=0 result=ok`
and `trace lines=1 failed=0`. Exit status 1 (`exit-status.txt`); the run took about one second
(`run-time.txt`).

Why the page says BLOCKED where the harness says FAIL: the harness has no BLOCKED rule for a
missing output and reports it as a case error (FAIL). The note's §8 FAIL rows all describe a
board that did something against the reading; here nothing was committed, so no row of §8 was
reached. BLOCKED, in the harness's own exit-status wording, is "it could not run here", which is
what happened. The earlier display page of this board (2026-12-15) handled the same harness
FAIL lines the same way (`PANTHOR_RUN_VERDICT BLOCKED no connected output`). This is a reading
of this page, not a change of the harness; the raw FAIL lines are kept unchanged in
`readiness-latch.txt`.

The trace (`readiness-latch-trace.txt`) holds only its header line: the engine never planned,
committed, latched, dropped or reported anything.

## Observed against the design note, per case

The "Expected" column is the note's §4 reading. Nothing below was measured, because no case
committed frame A or frame B.

| Point | Expected (note §4.1 / §4.2 / §4.3) | Observed 2026-12-24 (all three cases) |
| --- | --- | --- |
| Drop reason | below-latch, above-latch: `Dropped{B}` at `t_fwp+R`, trace `Replaced`, buffers `TimedOut`; above-hold: none | not measured (no submission; `fwp_tick`, `submit_tick` and `Dropped` never existed) |
| `LatchTimeout` reported (engine `DisplayEvent::LatchTimeout`) | below-latch: none; above-latch and above-hold: once at `t_submit+L` | not measured (no commit, nothing pending) |
| Backend's own 1 s latch-timeout log line (`DrmFailure::LatchTimeout`, note S15) | fires during each 3000 ms hold (inferred in the note; observed on the first NanoPC-T6) | did not appear and could not: no commit was pending |
| Latched after signal, engine | drop cases: `UnexpectedLatch{B}`; above-hold: `Presented{B}` | not measured (no signal: `fence_cleanup signalled_to=0`) |
| Latched after signal, kernel | B flips after the signal | not measured (no page-flip event; no CRTC active) |
| Screen | drop cases: B shown while the engine says A; above-hold: B shown | not measured (no sink, no KVM) |

## Comparison with the first NanoPC-T6 (2026-12-23)

Same SoC, same panthor fence source, same kernel family (`6.18.55` there, `6.18.65` here), the
same H, L and R, the same planes with `IN_FENCE_FD`, the same CRTCs with `OUT_FENCE_PTR`. The
difference is the sink: the first NanoPC-T6 drives `HDMI-A-1` (`connected`, `1920x1080p60`,
captured by its KVM) and gave all three cases PASS, with `UnexpectedLatch{B}` in both drop cases,
`Presented{B}` in above-hold, the engine's `LatchTimeout{B}` at `t_submit+L+6` in above-latch and
above-hold, and `backend_latch_timeout_logged=true` in all three cases (observed 2026-12-23,
[`readiness-latch-nanopc-t6-2026-12-23.md`](readiness-latch-nanopc-t6-2026-12-23.md)). This board
has no sink, so none of those results is repeated or contradicted here. The only things that
match are those reached before an output is needed: the panthor source opened, its hold limit
reads 4000 ms, and the parameter line is the same but for `above_hold_default`.

## Reference: F4 `fence-timeout`, same H and L

`fence-timeout --fence-source panthor --hold-ms 3000 --latch-timeout-ms 1500`
(`fence-timeout.txt`, exit 1), observed 2026-12-24: `FENCE-SOURCE panthor reason=opened`,
`FENCE-WRITEBACK absent (not used)`, then `error scenario=fence-timeout message="no connected
output"` and the harness line `fence-timeout FAIL no connected output`. Same cause, nothing
committed. It does not repeat the first NanoPC-T6's F4 result.

## dmesg panthor lines (read only)

`dmesg-panthor-session.txt`, after the session (boot lines and the other project's
`yakogl-run` marker lines left out of that file; they are in `environment.txt`): 20
`job timeout ... comm=drm-harness` lines, the newest at uptime 925270.081. All 20 were already
there before the session (`environment.txt`; the session started at uptime 1213352 s); they are
from earlier tasks. The session wrote no panthor line: no job was submitted, no job timed out, no
fault or reset line (`after.txt`: 20 job timeout lines before and after).

## Order check

`check-fence-order.sh` on `readiness-latch.txt` printed `FENCE-ORDER malformed
...readiness-latch.txt:0: no FENCE-SIGNAL line` and `FENCE-ORDER total=0 violations=0` (exit 1,
`fence-order.txt`). There was no signal to order. The tool gap that the first NanoPC-T6 page
lists (the script cannot judge F5 output, which prints no `latched` record) is not tested here.

## Tags used

- **observed 2026-12-24**: read from the board output or the harness log on that day.
- **read from source** / **inferred**: as in the design note, marked where used.
- **not measured**: no observation exists for that point in this session.

## Not measured

- Every F5 point of §4 (drop reason, `LatchTimeout` reports, the backend's 1 s latch-timeout log
  line, latched-after-signal on the engine and kernel side): no output, so nothing committed.
- Whether a commit on the same CRTC between the drop and the flip returns `-EBUSY` (note S17,
  the optional `ebusy_before_flip` probe): not measured; the harness does not implement it, and
  there was no drop.
- The screen: no sink is cabled to this board and no KVM was leased. No screen statement is made,
  observed or inferred.
- Console and power were not leased and not needed.

## Leaving the board as found

- `display-guard.sh` stopped nothing (`DISPLAY-GUARD none` on every stop and restore, three
  runs), so there was nothing to restore. `getty@tty1.service` was `active` at the end
  (`after.txt`).
- After the session: both connectors `disconnected disabled`, both video ports `DISABLED`, as
  before. No connector was re-probed or forced.
- `lsmod` hash and line count (117) identical before and after; no module was loaded or unloaded.
  No tunable, udev, seat or DRM configuration was written; no package was installed; the board was
  not rebooted.
- No `drm-harness` process left. The work directory under `/tmp` and the display-guard state file
  were removed; the `ls -A /tmp` and `ls -A /root` listing hashes afterwards matched those from
  before the session.
