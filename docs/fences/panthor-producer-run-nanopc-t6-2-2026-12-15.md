# Panthor producer fence run on NanoPC-T6-2 (RK3588, Mali-G610, VOP2), observed 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One board session of `drm-harness panthor-probe` and of the fence and implicit-sync
scenarios with `--fence-source panthor` on the second NanoPC-T6. This is plan #460,
item `board-t6-2`. The design is in
[`panthor-producer-nanopc-t6-2026-12-15.md`](panthor-producer-nanopc-t6-2026-12-15.md)
§5 and §6. Every result below was observed 2026-12-15 (board `date -u`, about
17:36Z to 17:39Z) unless it is tagged otherwise.
This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of them.

**Short result.** The panthor source works on this board: the harness opened the
GPU and the probe ran a real GPU wait job. In the final run all five
`PANTHOR-PROBE` checks are PASS:

- **hold:** the wait job held 1000 ms.
- **gpu-release:** a `SYNC_SET64` job ended it in 0.4 ms.
- **cpu-release:** a CPU write ended it in 0.2 ms.
- **destroy-status:** after `GROUP_DESTROY` the fence status was -125
  (`ECANCELED`).
- **timeout-hold:** with no release, the kernel ended the job with -110
  (`ETIMEDOUT`) after 5096.681 ms.

None of the display scenarios could show a frame. Both HDMI connectors of this
board are still disconnected, as they were on 2026-12-12 and 2026-12-13. So F1,
F2, F3a, F3b, F4, implicit-hold and implicit-override each print
`FAIL no connected output`, and the summary verdict is
`PANTHOR_RUN_VERDICT BLOCKED no connected output`. The `--hold-ms 5000` run shows
the hold-limit BLOCKED as designed.

Two probe results changed between runs. This is a finding for the planner:

- **cpu-release:** two runs out of five gave `signalled=no`.
- **timeout-hold:** it FAILed in 2 of the 4 runs where it came right after
  destroy-status in the same process (job signalled after 0.1 ms with no
  release).

See "Observed vs expected" below.

Evidence directory:
`panthor-producer-run-nanopc-t6-2-2026-12-15/`
(raw outputs; the board's work directory is shown as `<dir>`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, panthor `dmesg` before (step 1 of the script) |
| `fence-caps.txt` | `drm-harness fence-caps` |
| `panthor-probe.txt` | `drm-harness panthor-probe` (all checks, hold 1000 ms), final run |
| `fences.txt`, `fences-trace.txt` | `fences --fence-source panthor --hold-ms 3000 --trace ...` |
| `fences-hold5000.txt` | `fences --fence-source panthor --hold-ms 5000` (hold-limit BLOCKED) |
| `implicit-sync.txt` | the script's step 7, which failed (`unknown scenario implicit-sync`; the usage text it printed is left out) |
| `implicit.txt` | the same step by hand: `implicit --fence-source panthor --hold-ms 3000` under `display-guard.sh run --drm-master` |
| `dmesg-panthor.txt`, `dmesg-panthor-session.txt` | panthor `dmesg` lines new in the final run, and the last panthor lines after the whole session |
| `fence-order.txt`, `fence-order-host.txt` | `check-fence-order.sh` on the board (by the script) and on the host |
| `summary.txt` | `scripts/panthor-run-summary.py --probe --fences --implicit` on the host |
| `exit-status.txt`, `run-output.txt` | the script's per-step status and its own output |
| `attempt1/`, `attempt2/` | the two earlier script runs that stopped at the display stop (see "Procedure") |
| `probe-extra/` | single-check and two-check probe runs made to locate the timeout-hold FAIL |

## Build and board

- Commit built: `ffb05deaac5a1cacfc427b5e9d637c1cd72d3a81` (tip of `main` when
  this item started, the integration tip with every earlier item of plan #460).
  Built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (aarch64 musl, static; `file`: ELF 64-bit LSB executable, ARM
  aarch64, statically linked).
- Kernel: `6.18.65-current-rockchip64` (Armbian), the same as on 2026-12-12.
- DRM nodes: `card0` driver `rockchip-drm` (the display), `card1` and `renderD128`
  driver `panthor`. Probe: `node=/dev/dri/renderD128 gpu_id=0xa8670005
  csf_id=0x40a0412`. From boot `dmesg`: Mali-G610, panthor 1.5.0, CSF FW
  interface v1.5.0.
- Connectors: `card0-HDMI-A-1 status=disconnected` and `card0-HDMI-A-2
  status=disconnected`, before and after the session. No mode was forced.
- Fence caps (`fence-caps.txt`): planes 33, 39, 45, 51, 57, 63, 69 and 75 show
  `IN_FENCE_FD yes`; CRTCs 81 and 82 show `OUT_FENCE_PTR yes`. This is the same
  as 2026-12-12.
- No display unit was active: `display-guard.sh` printed `DISPLAY-GUARD none`
  before and after each run, and `getty@tty1.service` stayed `active`.

The source line of every harness run:

```
FENCE-SOURCE panthor reason=opened
```

## Procedure

On the board, in one `mktemp -d` directory under `/tmp`, as root:
`HOLD_MS=3000 sh panthor-board-run.sh ./drm-harness <dir>/out`, with
`display-guard.sh` and `check-fence-order.sh` next to it. The script did not
work on the first two tries, and one step had to be done by hand:

1. **Attempt 1** (`attempt1/`): `display-guard.sh` was not executable. Its git
   mode is 100644 and `scp` kept that, so the guard stop failed with
   `Permission denied` and no scenario ran. Steps 1 to 3 had run, and their
   probe output is kept. Fix: `chmod +x` on the copy in the work directory.
2. **Attempt 2** (`attempt2/`): the output directory was given as `./out`.
   `display-guard.sh` refused the state file with
   `STATEFILE must be an absolute path under /tmp`, so again no scenario ran.
   Probe output kept. Fix: pass the output directory as an absolute path.
   The README example `./panthor-out` does not work for this reason.
3. **Final run**: script exit 0 (`run-output.txt`). The per-step status
   (`exit-status.txt`) was `fence-caps 0`, `panthor-probe 0`, `fences 1`,
   `fences-hold5000 1`, `implicit-sync 2` and `check-fence-order 1`.
4. **Step 7 by hand**: the script calls the scenario `implicit-sync`, but the
   harness names it `implicit` (`drm-harness: unknown scenario implicit-sync`,
   exit 2). I ran the same step by hand, with the same `--fence-source panthor
   --hold-ms 3000`:
   `./display-guard.sh run --drm-master <dir>/out/implicit-guard.state --
   ./drm-harness implicit --fence-source panthor --hold-ms 3000` (exit 1).
5. **Extra probe runs** (`probe-extra/`) to find out why timeout-hold FAILed
   in attempt 1: `--checks timeout-hold`, `--checks cpu-release`,
   `--checks destroy-status,timeout-hold` and
   `--checks cpu-release,timeout-hold`.

No code was changed to run any of this. The three script problems are for the
planner (see the end of the page).

## Results

### PANTHOR-PROBE lines

Final run (`panthor-probe.txt`, hold 1000 ms, all checks, exit 0):

```
PANTHOR-PROBE hold PASS held_ms=1000.554 status=pending value=0
PANTHOR-PROBE gpu-release PASS signal_ms=0.397 status=1 value=2
PANTHOR-PROBE cpu-release PASS signalled=yes signal_ms=0.222 status=1 value=3
PANTHOR-PROBE destroy-status PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.247 recreate=ok new_job=signalled
PANTHOR-PROBE timeout-hold PASS held_ms=5096.681 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no
```

The earlier runs (the same binary on the same day) are quoted as plain text, not
as probe lines, so that the page has exactly one line per check:

- `attempt1/panthor-probe.txt` (all checks, exit 1):
  - hold PASS `held_ms=1001.282`
  - gpu-release PASS `signal_ms=0.295`
  - cpu-release PASS `signalled=yes signal_ms=0.025 value=2`
  - destroy-status PASS `status=-125 ended_ms=0.281 recreate=ok new_job=signalled`
  - timeout-hold **FAIL** `held_ms=0.109 status=1 signalled_without_release=yes
    group_state=0x0 timed_out=no`
- `attempt2/panthor-probe.txt` (all checks, exit 0):
  - hold PASS `held_ms=1001.216`
  - gpu-release PASS `signal_ms=0.383`
  - cpu-release PASS `signalled=no within_ms=2000 value=3 then_gpu_signal_ms=2.145`
  - destroy-status PASS `status=-125 ended_ms=0.236`
  - timeout-hold PASS `held_ms=5128.948 status=-110 timed_out=yes`
- `probe-extra/timeout-hold-alone.txt`: timeout-hold PASS
  `held_ms=5103.725 status=-110 group_state=0x1 timed_out=yes`.
- `probe-extra/cpu-release.txt`: cpu-release PASS
  `signalled=yes signal_ms=1.006 value=1`.
- `probe-extra/destroy-status_timeout-hold.txt` (exit 1):
  - destroy-status PASS `status=-125 ended_ms=0.029`
  - timeout-hold **FAIL** `held_ms=0.116 status=1 signalled_without_release=yes
    timed_out=no`
- `probe-extra/cpu-release_timeout-hold.txt` (exit 0):
  - cpu-release PASS `signalled=yes signal_ms=0.164`
  - timeout-hold PASS `held_ms=5125.748 status=-110 timed_out=yes`

**Measured hold (observed 2026-12-15).** With no release, the kernel ended a
waiting job with `-110` after **5096.681 ms** in the final run. The four
timeouts measured were 5096.681, 5103.725, 5125.748 and 5128.948 ms, so about <!-- claims-ok -->
5.1 s each time. `dmesg` shows one `panthor fb000000.gpu: [drm] job timeout:
... comm=drm-harness` line for each of these four runs, and nothing else: no
GPU fault, no reset line and no hang. The 4000 ms hold limit leaves about
1100 ms of margin against what was measured. <!-- claims-ok -->

### VERDICT lines, `fences --fence-source panthor --hold-ms 3000`

From `fences.txt` (exit 1):

```
VERDICT fence-hold FAIL no connected output
VERDICT fence-signal FAIL no connected output
VERDICT fence-error FAIL no connected output
VERDICT fence-badfd FAIL no connected output
VERDICT fence-timeout FAIL no connected output
SUMMARY passed=0 failed=5 blocked=0
```

Before each verdict the harness logs
`session scenario=fences source=master device=/dev/dri/card0 driver=rockchip master=yes`
and then `error scenario=<s> message="no connected output"`. So the harness was
DRM master but found no output to show frame A, and no fence was put into an
atomic request. After the run it logged `fence_cleanup signalled_to=1 result=ok`.

### Hold-limit run, `--hold-ms 5000`

From `fences-hold5000.txt` (exit 1). These lines are quoted as text because the
page already holds one VERDICT line per scenario from the 3000 ms run:

- fence-hold and fence-timeout: `BLOCKED fence source panthor cannot hold 5000 ms
  (the kernel ends a waiting GPU job with an error (ETIMEDOUT), not a signal,
  after 5000 ms; holds up to 4000 ms)`. This is the hold-limit BLOCKED, as
  designed: no fence was held, and the reason names the 4000 ms limit.
- fence-signal, fence-error and fence-badfd: `FAIL no connected output`. These
  scenarios are not held, so the limit does not apply to them.
- `SUMMARY passed=0 failed=3 blocked=2`.

### VERDICT lines, `implicit --fence-source panthor --hold-ms 3000`

From `implicit.txt` (run by hand, see "Procedure"; exit 1):

```
VERDICT implicit-hold FAIL no connected output
VERDICT implicit-override FAIL no connected output
SUMMARY passed=0 failed=2 blocked=0
```

### Summary and order check (host)

`scripts/panthor-run-summary.py --probe panthor-probe.txt --fences fences.txt
--implicit implicit.txt` (`summary.txt`, exit 3):

```
PANTHOR_RUN_VERDICT BLOCKED no connected output
```

`scripts/check-fence-order.sh fences.txt fences-trace.txt`, run both on the board
and on the host: `FENCE-ORDER malformed ...fences-trace.txt:0: no FENCE-SIGNAL
line`, then `FENCE-ORDER total=0 violations=0`, exit 1. The trace holds only the
`hdr` line (`trace lines=1 failed=0`). No signal reached a display commit, so
there is no order to check. This is not an order violation; the 2026-12-12 page
got the same result for the same cause.

## Observed vs expected

The expected lines come from
[`panthor-scenario-expect-source.md`](panthor-scenario-expect-source.md) §3.1 and
§4, and from [`panthor-teardown-source.md`](panthor-teardown-source.md).

| Item | Expected | Observed | Tag |
| --- | --- | --- | --- |
| Source | `FENCE-SOURCE panthor reason=opened` on a Mali-G610 render node | the same; `renderD128`, panthor | observed |
| hold | the wait job stays pending for the hold | 1000.554 ms pending (also 1001.282 and 1001.216 ms) | observed |
| gpu-release | a `SYNC_SET64` job on queue 1 ends the wait | signalled in 0.295 to 0.397 ms | observed |
| cpu-release | the kernel has no hook for a CPU write; release only if the firmware notices it (teardown page §5, inferred) | signalled in 0.025 to 1.006 ms in 4 of 5 runs; in 1 run (attempt 2) not within 2000 ms, then a GPU release ended it in 2.145 ms | observed; that the firmware re-polls is inferred, not seen |
| destroy-status | `-ECANCELED` (-125) for an untouched group (teardown page §2) | -125, ended 0.029 to 0.281 ms after `GROUP_DESTROY`; a new group took a new job that a release ended | observed |
| timeout-hold | about 5000 ms, `-ETIMEDOUT` (-110), group `timedout`, no GPU reset (teardown page §7) | 5096.681 to 5128.948 ms, -110, `group_state=0x1 timed_out=yes fatal=no`, one `job timeout` warning and no reset line; but FAIL (signalled after 0.1 ms, no release) in 2 of the 4 runs where it came right after destroy-status; PASS in the other 2 and in both runs without destroy-status before it | observed; the cause of the FAIL is not known |
| F1 fence-hold | `PASS no latch for 3000 ms, frame A kept on its planes` | `FAIL no connected output` | observed; the expected line is read from source / inferred |
| F2 fence-signal | `PASS presented after signal n=20 ...` | `FAIL no connected output` | observed |
| F3a fence-error | `FAIL frame B shown after an errored fence` (the design's wording; B is scanned out) | `FAIL no connected output` (a FAIL for another reason: no frame was shown) | observed |
| F3b fence-badfd | `PASS refused before commit ... errno 22` ×3 | `FAIL no connected output` | observed |
| F4 fence-timeout | `PASS below L=1500ms ... above L=6000ms ...` | `FAIL no connected output` | observed |
| implicit-hold | `PASS no latch for 3000 ms with an unsignalled implicit write fence ...` | `FAIL no connected output` | observed |
| implicit-override | `PASS frame B latched ... the explicit fence overrides it` | `FAIL no connected output` | observed |
| hold-limit | holds over 4000 ms are BLOCKED with a reason naming 4000 | fence-hold and fence-timeout BLOCKED with `holds up to 4000 ms` at `--hold-ms 5000` | observed |

The display rows differ for one cause only: no connected output, a setup gap of
this board. Nothing here is a finding about VOP2 or panthor fences.

**Two probe results changed between runs (a finding for the planner, not
fixed here).**

1. **timeout-hold after destroy-status.** timeout-hold came right after
   destroy-status in the same process in 4 runs. In 2 of them (attempt 1 and
   `destroy-status,timeout-hold`) its job was pending at submit, then
   signalled (status 1) 0.1 ms later with no release, and the kernel logged no
   `job timeout`.
   - In the other 2 (attempt 2 and the final run) it PASSed.
   - It also PASSed in both runs without destroy-status before it (alone, and
     after cpu-release).
   - So the FAIL has only been seen after GROUP_DESTROY and recreate, and
     even then not every time. A likely place to look is
     `Producer`'s wait-slot and release-slot reuse after `recreate`, or the
     `finish()` cleanup release in `panthor_probe.rs`. This is inferred and
     not verified.
   - The same path (destroy, then recreate, then a new wait job) is the one
     F3a and later scenarios would take with a connected output. Check it
     before a display run trusts it.
2. **cpu-release.** It was `signalled=yes` in 4 runs and `signalled=no` in 1
   (attempt 2). In that run the value read right after the CPU write was 3
   while the point was 2. So the GPU cleanup release of gpu-release (or another
   write) had landed around the same time, and the 0.2 ms "CPU release" results
   might not have been caused by the CPU write alone (inferred). The harness's
   fence source keeps using GPU-job releases, which every run showed to work.

## Tags used

- **observed**: read from the board output in the evidence directory on
  2026-12-15.
- **read from source**: from the two source pages linked above, not checked
  again here.
- **inferred**: reasoning from the above, marked where it is used.

## Not measured

- No frame was shown, so F1 to F4 and the implicit scenarios were not tested
  on VOP2. That covers the latch/hold behaviour, the F2 signal-to-presented
  latency, whether B is shown after an errored fence (F3a), the F3b errnos and
  the F4 latch-timeout reports. The cause is that both HDMI connectors are
  disconnected.
- No pictures were taken. The KVM was not used: on 2026-12-12 it showed the
  other NanoPC-T6, and this board has no connected output anyway.
- `SYNC_IOC_FILE_INFO` status of an errored fence inside a display commit
  (F3a): not reached.
- The cause of the timeout-hold FAIL after destroy-status, and whether a CPU
  write alone ends a waiting job: not settled (see above).
- Coherency of the RK3588 GPU node (`map_wc`): not read.
- Console and power recovery were not needed and not used. The leased console
  and power plug belong to the other NanoPC-T6, not this board.

## Leaving the board as found

- The work directory under `/tmp` (binary, scripts, outputs) was removed after
  the outputs were fetched. The `/tmp` and `/root` listings afterwards matched
  the ones from before the session. One stray file the session made in `/root`
  was moved into the work directory before the run and removed with it.
- `lsmod` before and after: identical (117 lines). No module was loaded or
  unloaded.
- No DRM, udev or seat configuration was touched, no mode was set, and nothing
  was mounted. `getty@tty1.service` was `active` throughout. Both connectors
  were still `disconnected`, and no `drm-harness` process was left running.

## For the planner (not done here)

- `scripts/panthor-board-run.sh` step 7 runs `implicit-sync`; the harness
  scenario is `implicit`. This is a one-word fix, left to a code item.
- The `panthor-board-run-README.md` procedure needs two additions: a `chmod +x
  display-guard.sh` (or calling it with `sh`), and an absolute output
  directory under `/tmp` (`display-guard.sh` refuses a relative state file).
- The timeout-hold-after-destroy and cpu-release results described above.
- A sink on an HDMI connector of this board (monitor or dummy plug) is needed
  before any display scenario can run here.
