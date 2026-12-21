# Panthor producer fence run on NanoPC-T6 (RK3588, Mali-G610, VOP2) with an HDMI sink, observed 2026-12-19

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One board session of `drm-harness panthor-probe` and of the fence and implicit-sync
scenarios with `--fence-source panthor` on the first NanoPC-T6. This board has an HDMI sink:
its NanoKVM captures HDMI-A-1. This is plan #469, item `t6-panthor-run`. It repeats the
NanoPC-T6-2 sessions
([`panthor-producer-run-nanopc-t6-2-2026-12-15.md`](panthor-producer-run-nanopc-t6-2-2026-12-15.md),
[`panthor-producer-run-nanopc-t6-2-display-2026-12-15.md`](panthor-producer-run-nanopc-t6-2-display-2026-12-15.md)).
Every display scenario was BLOCKED there because that board has no sink. The design is in
[`panthor-producer-nanopc-t6-2026-12-15.md`](panthor-producer-nanopc-t6-2026-12-15.md).
Every result below was observed 2026-12-19 (board `date -u`, about 05:56Z to 06:11Z)
unless it is tagged otherwise.
This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of them.

**Short result: PASS.** On this board VOP2 honours a real GPU producer fence: a panthor
job fence on the Mali-G610, not a sw_sync timeline. All five `PANTHOR-PROBE` checks,
all five fence scenarios (F1, F2, F3a, F3b, F4) and both implicit-sync scenarios
are PASS. The summary is `PANTHOR_RUN_VERDICT PASS`.

- **While the fence was held**, the KVM showed frame A: a red rectangle over a green
  full screen. Frame B had already been committed with the unsignalled panthor fence as
  its `IN_FENCE_FD`.
- **After the GPU release job signalled the fence**, the KVM showed frame B: a blue
  rectangle over a yellow full screen.
- **After the run**, the KVM showed the board's text console again.

This answers X-10's question for RK3588 VOP2 and panthor, as portability evidence.
The `--hold-ms 5000` run shows the hold-limit BLOCKED as designed.
cpu-release gave `signalled=no` in 13 of 13 full-probe runs on this board. It gave
`signalled=yes` in 3 of 3 runs of that check alone. These are samples for the
cpu-release investigation item; no explanation is attempted here.

Evidence directory:
`panthor-producer-run-nanopc-t6-2026-12-19/`
(raw outputs, redacted with `scripts/redact-board-log.sh`; the board's work directory is shown as `<dir>`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, panthor `dmesg` before (step 1 of the script) |
| `fence-caps.txt` | `drm-harness fence-caps` |
| `panthor-probe.txt` | `drm-harness panthor-probe` (all checks, hold 1000 ms) |
| `fences.txt`, `fences-trace.txt` | `fences --fence-source panthor --hold-ms 3000 --trace ...` |
| `fences-hold5000.txt` | `fences --fence-source panthor --hold-ms 5000` (hold-limit BLOCKED) |
| `implicit-sync.txt` | `implicit --fence-source panthor --hold-ms 3000` (script step 7) |
| `dmesg-panthor.txt` | the script's step 9 output: panthor `dmesg` lines new since step 1 (empty, see "Procedure") |
| `dmesg-panthor-session.txt` | the last panthor `dmesg` lines after the whole session, read by hand |
| `fence-order.txt` | `check-fence-order.sh` on the board (by the script) |
| `summary.txt` | `scripts/panthor-run-summary.py --probe --fences --implicit` on the host |
| `exit-status.txt`, `run-output.txt` | the script's per-step status and its own output |
| `kvm/` | the two committed KVM frames and the three `fence-hold` runs made to time them |
| `probe-extra/` | 12 more full `panthor-probe` runs and 3 runs of `--checks cpu-release` alone |

## Build and board

- Commit built: `8747f67796c28a498bf55d80e867b67331aa757d` (tip of `main` when this item
  started). Built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (aarch64 musl, static; `file`: ELF 64-bit LSB executable, ARM aarch64,
  statically linked).
- Kernel: `6.18.55-current-rockchip64` (Armbian). This is the version named in
  `panthor-producer-nanopc-t6-2026-12-15.md`. Up 4 days; not rebooted for this
  session.
- DRM nodes: `card0` driver `rockchip-drm` (the display), `card1` and `renderD128`
  driver `panthor`. Probe: `node=/dev/dri/renderD128 gpu_id=0xa8670005 csf_id=0x40a0412`.
  These are the same GPU IDs as on the NanoPC-T6-2.
- Connectors (`environment.txt`): `card0-HDMI-A-1 status=connected`,
  `card0-HDMI-A-2 status=disconnected`, `connectors: 2 total, 1 connected`. Nothing was
  forced. Before the run, `vop2/summary` showed `Video Port0: ACTIVE`, connector
  HDMI-A-1, `1920x1080p60`, one XR24 plane (the fbcon console).
- Fence caps (`fence-caps.txt`): planes 33, 39, 45, 51, 57, 63, 69 and 75 show
  `IN_FENCE_FD yes`; CRTCs 81 and 82 show `OUT_FENCE_PTR yes`. This is the same as on
  the NanoPC-T6-2.
- No display server and no other DRM master: `display-guard.sh` printed
  `DISPLAY-GUARD none` for every stop and restore. `getty@tty1.service` stayed `active`.
  No other GL client was running.

The source line of every harness run:

```
FENCE-SOURCE panthor reason=opened
```

## Procedure

1. On the host: the build above. Then `drm-harness`, `panthor-board-run.sh`,
   `display-guard.sh` and `check-fence-order.sh` were copied into one `mktemp -d`
   directory under `/tmp` on the board, with `chmod +x` on the binary and the two helper
   scripts.
2. On the board, as root: `HOLD_MS=3000 sh panthor-board-run.sh ./drm-harness <dir>/out`
   (absolute output directory; no `DEVICE=`, the harness found `card0` itself).
   Script exit 0 (`run-output.txt`). Per-step status (`exit-status.txt`):
   `fence-caps 0`, `panthor-probe 0`, `fences 0`, `fences-hold5000 3`,
   `implicit-sync 0`, `check-fence-order 0`. `fences-hold5000 3` is the expected
   result: that run's two BLOCKED verdicts.
3. KVM frames: three extra `fence-hold` runs, each under
   `./display-guard.sh run --drm-master <dir>/kvm/guardN.state -- ./drm-harness fence-hold
   --fence-source panthor --hold-ms H --hold-after-signal-ms N`. They are needed because a
   KVM screenshot takes several seconds to tens of seconds from here, which is longer than
   the 3000 ms hold of the scripted run. See "KVM frames".
4. `./drm-harness panthor-probe` 12 more times (`probe-extra/panthor-probe-01.txt` to
   `-12.txt`), then `./drm-harness panthor-probe --checks cpu-release` 3 times
   (`probe-extra/cpu-release-alone-1.txt` to `-3.txt`). Each run's exit status is on its
   last line.
5. Fetched everything, removed the work directory on the board, and ran
   `scripts/panthor-run-summary.py` on the host. The order check had already run on the
   board.

`dmesg-panthor.txt` (script step 9) is empty. The panthor boot lines had left the
kernel ring buffer, so the step-1 "before" list was empty too. The probe's
`job timeout` line during the run (uptime 360354.67 s) is not in the file, but it is
in `dmesg-panthor-session.txt`. This was observed; why step 9 missed it was not looked
into.

No code was changed to run any of this.

## Results

### PANTHOR-PROBE lines

`panthor-probe.txt` (script step 3, hold 1000 ms, all checks, exit 0):

```
PANTHOR-PROBE hold PASS held_ms=1000.461 status=pending value=0 mapping=cached
PANTHOR-PROBE gpu-release PASS signal_ms=0.571 status=1 value=2 mapping=cached
PANTHOR-PROBE cpu-release PASS signalled=no within_ms=2000 value=3 then_gpu_signal_ms=2.136 status=1 mapping=cached
PANTHOR-PROBE destroy-status PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.221 recreate=ok new_job=signalled mapping=cached
PANTHOR-PROBE timeout-hold PASS held_ms=5093.532 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no point=6 value_before=5 value_after=5 elapsed_ms=5093.532 fence_status=-110 mapping=cached
```

- **timeout-hold.** With no release, the kernel ended the waiting job with -110
  (`ETIMEDOUT`) after **5093.532 ms**. `dmesg-panthor-session.txt` has 13
  `panthor fb000000.gpu: [drm] job timeout: ... comm=drm-harness, seqno=2` lines: one
  for this run and one for each of the 12 extra full probes. There is no fault or reset
  line.
- **timeout-hold after destroy-status.** In all 13 full-probe runs, timeout-hold came
  right after destroy-status, and it PASSed every time. In every run there is exactly
  one `job timeout` line, and every extra run exited 0 (no FAIL line in `probe-extra/`).
  The FAIL seen on the NanoPC-T6-2 (job signalled 0.1 ms after submit, with no release)
  did not occur here.

### cpu-release tally (samples for the cpu-release investigation)

The cpu-release line of every probe run of this session, quoted as text so that the
page has one probe line per check:

| Run | Checks | cpu-release |
| --- | --- | --- |
| script step 3 (`panthor-probe.txt`) | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=2.136` |
| `probe-extra/panthor-probe-01.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=2.162` |
| `probe-extra/panthor-probe-02.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=2.127` |
| `probe-extra/panthor-probe-03.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=1.436` |
| `probe-extra/panthor-probe-04.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=1.831` |
| `probe-extra/panthor-probe-05.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=1.471` |
| `probe-extra/panthor-probe-06.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=1.717` |
| `probe-extra/panthor-probe-07.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=2.127` |
| `probe-extra/panthor-probe-08.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=1.321` |
| `probe-extra/panthor-probe-09.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=2.108` |
| `probe-extra/panthor-probe-10.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=1.988` |
| `probe-extra/panthor-probe-11.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=2.023` |
| `probe-extra/panthor-probe-12.txt` | all | PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=2.107` |
| `probe-extra/cpu-release-alone-1.txt` | `--checks cpu-release` | PASS `signalled=yes signal_ms=0.960 value=1` |
| `probe-extra/cpu-release-alone-2.txt` | `--checks cpu-release` | PASS `signalled=yes signal_ms=0.747 value=1` |
| `probe-extra/cpu-release-alone-3.txt` | `--checks cpu-release` | PASS `signalled=yes signal_ms=0.663 value=1` |

Tally (observed 2026-12-19, all `mapping=cached`):

- In the full probe, where cpu-release runs after hold and gpu-release:
  `signalled=no` **13 of 13**. The value read was always 3, and a GPU release then
  ended the wait in 1.321 to 2.162 ms.
- Alone: `signalled=yes` **3 of 3**, in 0.663 to 0.960 ms, value 1.
- With the NanoPC-T6-2's 2026-12-15 runs, the cached after-GPU-write total is 19 `no`
  in 22 runs across the two boards (T6 13 of 13; T6-2 6 of 9, rerun included). The
  check passes in every run, because a GPU release always ends the wait.
- Correction, 2026-12-19: an earlier version of this page said "15 `no` in 22 probe
  runs". That counted only the first six T6-2 lines (2 `no`). The recount with the
  T6-2 rerun is in
  [panthor-cpu-release-investigation-2026-12-19.md](panthor-cpu-release-investigation-2026-12-19.md).

### VERDICT lines, `fences --fence-source panthor --hold-ms 3000`

From `fences.txt` (exit 0). The harness was DRM master on `/dev/dri/card0`
(`rockchip`); A and B use planes 57 and 63 at 1920x1080:

```
VERDICT fence-hold PASS no latch for 3000 ms, frame A kept on its planes
VERDICT fence-signal PASS presented after signal n=20 median_ms=15.0 max_ms=16.2 violations=0
VERDICT fence-error PASS errored fence (errno 125): frame B dropped, frame A kept on its planes
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout PASS below L=1500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=6000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=5 failed=0 blocked=0
```

- **F1.** The harness log records `fence_hold hold_ms=3000 b_latched_in_hold=false
  a_released_in_hold=false b_dropped=false b_presented_after_signal=true`.
  Between `fence-hold-start` and `fence-hold-end` 3000.3 ms passed. The signal (a GPU
  release job) followed 0.1 ms later.
- **F2.** In 20 repetitions, a panthor signal to a presented flip took a median of
  15.0 ms and at most 16.2 ms, which is about one 60 Hz frame. No flip came before its
  signal.
- **F3a.** The fence was errored before the commit (`fence_error_fence point=22
  errno=125 sync_file_status=-125`). After the commit, the harness log shows
  `fence_error_readiness_failed submission=44`, then `b_presented=false b_dropped=true
  a_released=false`. So B was dropped through the engine's readiness-failed path, and A
  stayed on screen (observed 2026-12-19). This log does not show whether VOP2 by itself would scan
  out B behind an errored fence, which is what
  [`panthor-scenario-expect-source.md`](panthor-scenario-expect-source.md) §3.4 predicted
  from source (inferred from the log order).
- **F3b.** All three bad `IN_FENCE_FD` cases were refused with `EINVAL` before the
  commit.
- **F4.** At a latch timeout of 1500 ms, below the 3000 ms hold, the engine reported a
  timeout and B still latched after the signal. At 6000 ms, above the hold, there was no
  timeout report. Neither case had a second timeout.

`check-fence-order.sh` on the board (`fence-order.txt`): `FENCE-ORDER total=23
violations=0`, exit 0. That covers F1 rep 1, F2 reps 1 to 20, and the two F4 runs. No
flip came before its fence signal.

### Hold-limit run, `--hold-ms 5000`

From `fences-hold5000.txt` (exit 3). These lines are quoted as text, because the page
already holds one VERDICT line per scenario:

- fence-hold and fence-timeout: `BLOCKED fence source panthor cannot hold 5000 ms (the
  kernel ends a waiting GPU job with an error (ETIMEDOUT), not a signal, after 5000 ms;
  holds up to 4000 ms)`. This is the hold-limit BLOCKED, as designed. The reason names
  the 4000 ms limit.
- fence-signal `PASS presented after signal n=20 median_ms=15.8 max_ms=16.2
  violations=0`; fence-error and fence-badfd PASS with the same reasons as above. The
  limit does not apply to these scenarios.
- `SUMMARY passed=3 failed=0 blocked=2`.

### VERDICT lines, `implicit --fence-source panthor --hold-ms 3000`

From `implicit-sync.txt` (exit 0):

```
VERDICT implicit-hold PASS no latch for 3000 ms with an unsignalled implicit write fence, frame A kept on its planes; B latched 15.809 ms after the signal
VERDICT implicit-override PASS frame B latched 16.405 ms after the commit with a signalled IN_FENCE_FD while the implicit write fence was unsignalled: the explicit fence overrides it
SUMMARY passed=2 failed=0 blocked=0
```

### Summary (host)

`scripts/panthor-run-summary.py --probe panthor-probe.txt --fences fences.txt --implicit
implicit-sync.txt` (`summary.txt`, exit 0):

```
PANTHOR_RUN_VERDICT PASS panthor source, 5 probe checks and 7 scenarios PASS
```

## KVM frames

The NanoKVM captures this board's HDMI-A-1 at 1920x1080. The frames below were taken
through its screenshot call. Board times are monotonic seconds: the harness's `t_ns`
for the harness log, and `/proc/uptime` read over ssh for the screenshot brackets. The
board did not suspend, so the two clocks agree to about 10 ms (inferred).

| When | What the KVM showed | File | Tag |
| --- | --- | --- | --- |
| Before the run | The board's own text console: kernel log lines of earlier GPU test runs on this board, and a cursor | not committed (it shows a journal machine ID) | observed 2026-12-19 |
| During the scripted run (F1 hold 3000 ms) | The console again. The screenshot landed after the scripted fence scenarios had ended, so the hold was missed | not committed | observed 2026-12-19 |
| **F1 held** (`fence-hold-kvm1.txt`, `--hold-ms 4000`) | **Frame A: red rectangle over green full screen** | `kvm/f1-held-frame-a.jpg` | observed 2026-12-19 |
| **F1 after the GPU release** (`fence-hold-kvm3.txt`, `--hold-ms 2000 --hold-after-signal-ms 180000`) | **Frame B: blue rectangle over yellow full screen** | `kvm/f1-released-frame-b.jpg` | observed 2026-12-19 |
| After restore (after `fence-hold-kvm1.txt` and again after `-kvm2.txt`) | The board's text console, with the probe's new `panthor ... job timeout ... comm=drm-harness` line at the bottom | not committed (journal machine ID) | observed 2026-12-19 |

**Timing of the held frame (run 1).**

- Frame A was committed at `fence-hold-a` 360452.044 s.
- Frame B was committed with the unsignalled panthor fence at `fence-hold-start`
  360452.052 s.
- The release job signalled at 360456.052 s, and B was on screen
  (`fence-hold-frame-b-shown`) at 360456.068 s.
- B then stayed for 25 s, and after that the console was restored.

Frame A can only be on the screen between 360452.044 and 360456.068 s. Only 7.8 ms of
that window lies before B's fenced commit. So the frame A picture was taken while the
panthor fence was held, with B's commit pending on it. The screenshot was not
bracketed in time. Where it falls follows from the frame's content and the log
(inferred).

**Timing of the released frame (run 3).** B was on screen from 360646.711 s
(`fence-hold-frame-b-shown`, 16.0 ms after the signal) until 360826.71 s. The
screenshot was bracketed by uptime reads of 360649.42 s and 360673.17 s, which lie
inside that window (observed).

Run 2 (`--hold-after-signal-ms 60000`) was a miss: the screenshot came back showing
the console, after B's 60 s had ended. Its log is kept. All three runs printed
`VERDICT fence-hold PASS no latch for N ms, frame A kept on its planes` and exited 0.
Those lines live only in `kvm/`, so that this page keeps one VERDICT line per scenario.

**What the screen showed (the answer to X-10's question on this board).**

- While a Mali-G610 panthor job fence was unsignalled as frame B's `IN_FENCE_FD`, VOP2
  kept frame A, red over green, on HDMI. The harness log agrees:
  `b_latched_in_hold=false`, `a_released_in_hold=false`.
- After a GPU job released the fence, frame B, blue over yellow, was latched within one
  frame (16.0 ms) and shown.
- After the run, `display-guard.sh` restored the fbcon console.

Both committed frames are flat colour fields from this board's output. They carry no
text and nothing that identifies the board. Their JPEG metadata was removed with
`scripts/strip-photo-meta.py`, and `--check` reports `CLEAN`.

## Observed vs expected

The expected lines come from
[`panthor-scenario-expect-source.md`](panthor-scenario-expect-source.md) §3.1, §3.4 and
§4.

| Scenario | Expected | Observed 2026-12-19 | Tag |
| --- | --- | --- | --- |
| Source | `FENCE-SOURCE panthor reason=opened` | the same, `renderD128` panthor | observed 2026-12-19 |
| F1 fence-hold | `PASS no latch for 3000 ms, frame A kept on its planes` | the same; frame A on the KVM during the hold | observed 2026-12-19 |
| F2 fence-signal | `PASS presented after signal n=20 ...` | `median_ms=15.0 max_ms=16.2 violations=0` | observed 2026-12-19 |
| F3a fence-error | design wording `FAIL frame B shown after an errored fence` (kernel scans out B) | `PASS errored fence (errno 125): frame B dropped, frame A kept on its planes`, through the engine's readiness-failed path | observed 2026-12-19; whether VOP2 alone would show B is not separated by this run |
| F3b fence-badfd | `PASS refused before commit ... errno 22` ×3 | the same | observed 2026-12-19 |
| F4 fence-timeout | `PASS below L=1500ms ... above L=6000ms ...` | the same | observed 2026-12-19 |
| implicit-hold | `PASS no latch for 3000 ms with an unsignalled implicit write fence ...` | the same; B latched 15.809 ms after the signal | observed 2026-12-19 |
| implicit-override | `PASS frame B latched ... the explicit fence overrides it` | the same, 16.405 ms | observed 2026-12-19 |
| hold limit | holds over 4000 ms BLOCKED with a reason naming 4000 | fence-hold and fence-timeout BLOCKED `... holds up to 4000 ms` at `--hold-ms 5000` | observed 2026-12-19 |
| timeout-hold | about 5000 ms, -110, no reset | 5093.532 ms, -110, `group_state=0x1`, one `job timeout` line per run and no reset line | observed 2026-12-19 |

## Tags used

- **observed** (2026-12-19): read from the board output, the harness log or a KVM frame
  on that day.
- **read from source**: from the source pages linked above, not checked again here.
- **inferred**: reasoning from the above, marked where it is used.

## Not measured

- F3a: whether VOP2 alone scans out B behind an errored fence. The engine dropped B
  first, through its readiness-failed path.
- The F1 frame during the scripted 3000 ms hold: KVM screenshots take too long to
  return. The held frame comes from a 4000 ms extra run of the same scenario.
- No KVM frames of F2, F3a, F3b, F4 or the implicit scenarios.
- The cause of cpu-release `signalled=no`; it belongs to another item.
- Console and power were not leased and not needed.

## Leaving the board as found

- The work directory under `/tmp` (binary, scripts, outputs) was removed after the
  outputs were fetched. The `/tmp` listing afterwards had the same 6 entries as before.
  The `/root` listing hash matched the one from before the session.
- `lsmod` before and after: identical (same hash, 101 lines). No module was loaded or
  unloaded. No connector was forced, and no udev, seat or DRM configuration was
  touched.
- `ps -C drm-harness` after cleanup: no process.
- The display is restored to its normal state:
  - `card0-HDMI-A-1` reads `connected enabled`.
  - `vop2/summary` shows `Video Port0: ACTIVE`, HDMI-A-1, `1920x1080p60`.
  - The KVM showed the fbcon console.
  - `getty@tty1.service` is `active`.
- The board was not rebooted. It stays on its normal boot (kernel
  `6.18.55-current-rockchip64`) and answers ssh.

## For the planner (not done here)

- cpu-release: 13 of 13 `signalled=no` after gpu-release, and 3 of 3 `signalled=yes`
  alone, on this board. Raw files are in `probe-extra/`.
- F3a now PASSes through the engine's readiness gate. A run that shows whether VOP2
  itself honours an errored fence would need the harness to commit without that gate.
  That is a harness question.
- `panthor-board-run.sh` step 9 gave an empty `dmesg-panthor.txt` although a
  `job timeout` line appeared during the run. The cause is likely the empty "before"
  list (inferred).
