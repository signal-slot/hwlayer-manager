# Panthor producer fence run on NanoPC-T6-2, display session, observed 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is the second board session of `drm-harness` with `--fence-source panthor` on
the second NanoPC-T6 (RK3588, Mali-G610, VOP2). It belongs to plan #460, item
`board-t6-2-display`. The aim was to repeat F1 to F4 and the implicit-sync
scenarios on a connected HDMI output, with the NanoKVM as the HDMI sink. The first
session is
[`panthor-producer-run-nanopc-t6-2-2026-12-15.md`](panthor-producer-run-nanopc-t6-2-2026-12-15.md).
That page is unchanged. Today's date equals its date, but a dated section there
would hold a second VERDICT line per scenario, so this is a separate page. Its name
ends in the date so that `scripts/check-fence-board-page.sh` recognises it.
Every result below was observed 2026-12-15 (board `date -u`, about 19:20Z to
19:24Z) unless it is tagged otherwise.
This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of them.

**Short result: BLOCKED, no connected output.** The NanoKVM is not cabled to this
board. Its HDMI frame shows the console of another board, and its USB device is
not attached here (see "KVM frame"). Both HDMI connectors of this board stayed
`disconnected`, before the run, after a `detect` re-probe, and after the run. So
F1, F2, F3a, F3b, F4, implicit-hold and implicit-override each print
`FAIL no connected output`, and the summary verdict is
`PANTHOR_RUN_VERDICT BLOCKED no connected output`. This is the same as in the
first session. The five `PANTHOR-PROBE` checks are all PASS again. cpu-release
was again `signalled=no` (the CPU write alone did not end the wait within
2000 ms; a GPU release ended it).

Evidence directory:
`panthor-producer-run-nanopc-t6-2-display-2026-12-15/`
(raw outputs; the board's work directory is shown as `<dir>`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, panthor `dmesg` before (step 1 of the script) |
| `fence-caps.txt` | `drm-harness fence-caps` |
| `panthor-probe.txt` | `drm-harness panthor-probe` (all checks, hold 1000 ms) |
| `fences.txt`, `fences-trace.txt` | `fences --fence-source panthor --hold-ms 3000 --trace ...` |
| `fences-hold5000.txt` | `fences --fence-source panthor --hold-ms 5000` (hold-limit BLOCKED) |
| `implicit-sync.txt` | `implicit --fence-source panthor --hold-ms 3000` (script step 7) |
| `dmesg-panthor.txt` | panthor `dmesg` lines new during the run |
| `fence-order.txt` | `check-fence-order.sh` on the board (by the script) |
| `summary.txt` | `scripts/panthor-run-summary.py --probe --fences --implicit` on the host |
| `exit-status.txt`, `run-output.txt` | the script's per-step status and its own output |

## Connector evidence (before the run)

This follows the checklist in
[`panthor-hdmi-sink-source.md`](panthor-hdmi-sink-source.md) §5. Everything was
read over ssh. Only the `detect` re-probe described below wrote anything.

| Item | Value | Tag |
| --- | --- | --- |
| Kernel | `6.18.65-current-rockchip64`, up 5.7 days (no reboot since the first session) | observed 2026-12-15 |
| DRM nodes | `card0` `rockchip-drm`; `card1` and `renderD128` `panthor` | observed 2026-12-15 |
| `card0-HDMI-A-1` | `status=disconnected enabled=disabled dpms=On`, `modes` empty, `edid` 0 bytes | observed 2026-12-15 |
| `card0-HDMI-A-2` | `status=disconnected enabled=disabled dpms=On`, `modes` empty, `edid` 0 bytes | observed 2026-12-15 |
| debugfs `force` of both connectors | `unspecified` (nothing forced) | observed 2026-12-15 |
| HPD interrupts | two `dw-hdmi-qp-hpd` lines, hwirq 392 and 393, both with count 0 on every CPU, before and after the re-probe | observed 2026-12-15 |
| HDMI-TX devices | `dwhdmiqp-rockchip` bound to two devices (`fde80000.hdmi`, `fdea0000.hdmi`); `rockchip-hdptx-phy` bound to two PHYs; boot `dmesg` shows both bound to `display-subsystem` with no error | observed 2026-12-15 |
| `vop2/summary` | `Video Port0: DISABLED`, `Video Port1: DISABLED` | observed 2026-12-15 |
| Display server / other DRM master | none (`DISPLAY-GUARD none`; no compositor process) | observed 2026-12-15 |
| `modetest`, `drm_info` | not installed on the board, so not captured; the harness acted as DRM master, and the sysfs status was read | observed 2026-12-15 |
| NanoKVM USB device in this board's `dmesg` | none | observed 2026-12-15 |

**What was tried.** I wrote `detect` to the `status` file of each connector
(`write rc=0` for both). This clears a forced state, which was already
`unspecified`, and runs the connector's detect again. It does not force
anything. `udevadm monitor --kernel --subsystem-match=drm` ran for 5 s around
the writes and printed no uevent. Afterwards both connectors still read
`disconnected`, `edid` 0 bytes, `force=unspecified`, and the HPD interrupt counts
were still 0.

No power cycle was done. The power plug and console of this pool belong to the
other NanoPC-T6 (first session's page), so they were not leased for this task. A
power cycle would also not make a sink appear that is not cabled. No status was
forced, and no `video=`, overlay, device tree, udev or seat setting was touched.

Taken with the source reading (detect reads only the HPD level bit,
`panthor-hdmi-sink-source.md` §3), this is consistent with no sink driving HPD
on either HDMI output of this board (inferred).

## KVM frame

One KVM frame was captured before the run (1920x1080). It shows a text console
full of kernel log lines. Their timestamps reach about 49856 s, which is about
13.8 h of uptime. They include `usb 3-1: Product: NanoKVM` and
`hid-generic ... USB HID v1.01 Keyboard [sipeed NanoKVM]` attach lines. This
board had been up about 492648 s (5.7 days), and its own `dmesg` has no NanoKVM
line. So the frame is the console of another board, not of this one: by the
resource description, the other NanoPC-T6 (observed 2026-12-15; which board it
is, is inferred). The frame is not committed because it shows that board's
network and USB identifiers. Since this board has no connected output, no
further frames were taken during the scenarios.

## Build and procedure

- Commit built: `1e461bebc4ec8d29a99c697fd4dfbad17c23b6b1` (tip of `main` when
  this item started; it includes the board-script fixes of the first session).
  Built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (aarch64 musl, static; `file`: ELF 64-bit LSB executable, ARM
  aarch64, statically linked).
- On the board, in one `mktemp -d` directory under `/tmp`, as root, with
  `display-guard.sh` and `check-fence-order.sh` next to the script (made
  executable) and an absolute output directory:
  `HOLD_MS=3000 sh panthor-board-run.sh ./drm-harness <dir>/out`.
- Script exit 0. Per-step status (`exit-status.txt`): `fence-caps 0`,
  `panthor-probe 0`, `fences 1`, `fences-hold5000 1`, `implicit-sync 1`,
  `check-fence-order 1`. Step 7 now runs the harness scenario `implicit` (fixed
  since the first session) and needed no hand step.
- `display-guard.sh` printed `DISPLAY-GUARD none` for stop and restore.
- `environment.txt` says `connectors: 2 total, 0 connected`.

The source line of every harness run:

```
FENCE-SOURCE panthor reason=opened
```

Fence caps (`fence-caps.txt`): planes 33, 39, 45, 51, 57, 63, 69 and 75 show
`IN_FENCE_FD yes`, and CRTCs 81 and 82 show `OUT_FENCE_PTR yes`. This is the same
as in the first session.

## Results

### PANTHOR-PROBE lines

`panthor-probe.txt` (hold 1000 ms, all checks, exit 0):

```
PANTHOR-PROBE hold PASS held_ms=1001.244 status=pending value=0
PANTHOR-PROBE gpu-release PASS signal_ms=0.480 status=1 value=2
PANTHOR-PROBE cpu-release PASS signalled=no within_ms=2000 value=3 then_gpu_signal_ms=2.118 status=1
PANTHOR-PROBE destroy-status PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.283 recreate=ok new_job=signalled
PANTHOR-PROBE timeout-hold PASS held_ms=5053.139 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no
```

- The kernel ended the waiting job with `-110` (`ETIMEDOUT`) after
  **5053.139 ms**. `dmesg-panthor.txt` has exactly one
  `panthor fb000000.gpu: [drm] job timeout: ... comm=drm-harness, seqno=2` line
  for it. There was no fault and no reset line.
- With the first session's four timeouts (5096.681 to 5128.948 ms), five
  measured holds (observed 2026-12-15) now lie between 5053 and 5129 ms. The 4000 ms limit keeps at
  least 1053 ms of margin.
- timeout-hold came right after destroy-status in this run and PASSed. Across
  the two sessions that order has now PASSed 3 times and FAILed 2 times.
- cpu-release gave `signalled=no` again: the value read after the CPU write
  was 3, and a GPU release ended the wait 2.118 ms later. The check passes
  because a GPU release ended it. Across the two sessions, a CPU write was seen
  to end the wait in 4 of 6 runs.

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
`session scenario=fences source=master device=/dev/dri/card0 driver=rockchip master=yes ...`
and then `error scenario=<s> message="no connected output"`. The harness was DRM
master but found no output, so no fence went into an atomic request.

### Hold-limit run, `--hold-ms 5000`

From `fences-hold5000.txt` (exit 1). These lines are quoted as text, because the
page already holds one VERDICT line per scenario:

- fence-hold and fence-timeout: `BLOCKED fence source panthor cannot hold 5000 ms
  (the kernel ends a waiting GPU job with an error (ETIMEDOUT), not a signal,
  after 5000 ms; holds up to 4000 ms)`. This is the hold-limit BLOCKED, as
  designed.
- fence-signal, fence-error and fence-badfd: `FAIL no connected output`.
- `SUMMARY passed=0 failed=3 blocked=2`.

### VERDICT lines, `implicit --fence-source panthor --hold-ms 3000`

From `implicit-sync.txt` (exit 1):

```
VERDICT implicit-hold FAIL no connected output
VERDICT implicit-override FAIL no connected output
SUMMARY passed=0 failed=2 blocked=0
```

### Summary and order check

`scripts/panthor-run-summary.py --probe panthor-probe.txt --fences fences.txt
--implicit implicit-sync.txt` on the host (`summary.txt`, exit 3):

```
PANTHOR_RUN_VERDICT BLOCKED no connected output
```

`check-fence-order.sh` on the board gave
`FENCE-ORDER malformed <dir>/out/fences-trace.txt:0: no FENCE-SIGNAL line` and
`FENCE-ORDER total=0 violations=0`, exit 1. The trace holds only its `hdr` line,
because no signal reached a display commit. This is not an order violation.

The harness prints `FAIL no connected output` for each scenario, while
`environment.txt` says the scenarios "will report BLOCKED". The summary maps the
result to BLOCKED. For the plan, every display scenario of this session counts
as **BLOCKED: no connected output**, with the connector evidence above. None of
the FAIL lines is a result about VOP2 or panthor fences.

## Observed vs expected

The expected lines come from
[`panthor-scenario-expect-source.md`](panthor-scenario-expect-source.md) §3.1.

| Scenario | Expected `VERDICT` (§3.1) | Observed | Cause of the difference |
| --- | --- | --- | --- |
| F1 fence-hold | `PASS no latch for 3000 ms, frame A kept on its planes` | `FAIL no connected output` | no connected output (§3.2 lists it as a non-kernel reason) |
| F2 fence-signal | `PASS presented after signal n=20 ...` | `FAIL no connected output` | the same |
| F3a fence-error | `FAIL frame B shown after an errored fence` | `FAIL no connected output` | the same; this FAIL has a different cause: no frame was shown |
| F3b fence-badfd | `PASS refused before commit, frame A stayed: ... errno 22` ×3 | `FAIL no connected output` | the same |
| F4 fence-timeout | `PASS below L=1500ms ... above L=6000ms ...` | `FAIL no connected output` | the same |
| implicit-hold | `PASS no latch for 3000 ms with an unsignalled implicit write fence ...` | `FAIL no connected output` | the same |
| implicit-override | `PASS frame B latched ... the explicit fence overrides it` | `FAIL no connected output` | the same |
| hold limit | holds over 4000 ms BLOCKED with a reason naming 4000 (§4) | fence-hold and fence-timeout BLOCKED `... holds up to 4000 ms` at `--hold-ms 5000` | none |

All display rows differ for one setup cause: the board has no sink on HDMI.

## Tags used

- **observed**: read from the board output or the KVM frame on 2026-12-15.
- **read from source**: from the source pages linked above, not checked again
  here.
- **inferred**: reasoning from the above, marked where it is used.

## Not measured

- No frame was shown, so F1 to F4 and the implicit scenarios were not tested on
  VOP2. The same gap as in the first session remains.
- `modetest -c` as a separate master probe: not available on the board. The
  harness's own probe as DRM master and the sysfs status agree.
- Interrupt counters around a physical plug: no plug action was possible,
  because no one re-cabled anything.
- No pictures of this board's output: the KVM shows another board.

## Leaving the board as found

- The work directory under `/tmp` was removed after the outputs were fetched.
  The `/tmp` listing afterwards matched the one from before, and so did the
  `/root` listing (`diff` empty).
- No module was loaded or unloaded, no mode was set, and nothing was mounted.
  The only write outside the work directory was the `detect` re-probe described
  above, which forces nothing. `getty@tty1.service` stayed `active`, both
  connectors still read `disconnected`, and no `drm-harness` process was left.
- The board was not rebooted. It stays on its normal boot image and is
  reachable over ssh.

## For the planner (not done here)

- A sink on an HDMI output of this board is still needed: a monitor, a dummy
  plug, or the NanoKVM's HDMI cable moved here from the other NanoPC-T6. Until
  then, every display scenario on this board stays BLOCKED.
- cpu-release `signalled=no` came up again (2 of 6 runs now). The harness's
  source releases by GPU job, which worked every time.
- `environment.txt`'s "will report BLOCKED" note disagrees with the harness's
  `FAIL no connected output`. Only the summary maps it to BLOCKED. This is a
  wording item for the script or harness.
