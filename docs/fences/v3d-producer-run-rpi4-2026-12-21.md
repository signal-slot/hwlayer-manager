# v3d producer fence rerun on the Raspberry Pi 4 with the fixed F2 judge, observed 2026-12-21

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One board session of `drm-harness v3d-probe` and of the fence and implicit-sync
scenarios with `--fence-source v3d` on the Raspberry Pi 4 (V3D 4.2, vc4 display),
built from a tree that contains commit `2048e55a` (`drm-harness: F2 order judge
compares like with like and names the broken pair`). The previous run,
[`v3d-producer-run-rpi4-rerun-2026-12-19.md`](v3d-producer-run-rpi4-rerun-2026-12-19.md),
gave F2 FAIL 17 of 20 under the old judge. The Pi 5 run with the fixed judge is
[`v3d-producer-run-rpi5-2026-12-20.md`](v3d-producer-run-rpi5-2026-12-20.md).
Every result below was observed 2026-12-21 (board `date -u` about 07:36 UTC, the
session took about a minute) unless tagged otherwise.
This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of them.

**There is no capture device on this board: the picture leg is not observed.**
Every display statement comes from the harness log and from read-only sysfs state.

**Short result: PASS.** `V3D_RUN_VERDICT PASS v3d source, 8 probe checks and 7
scenarios PASS` (observed 2026-12-21). F2 is PASS with `violations=0`, against
FAIL 17 of 20 at the 2026-12-19 rerun under the old judge. The extra GPU reset
pair **is observed again** (see "GPU resets").

Evidence directory: `v3d-producer-run-rpi4-2026-12-21/`
(raw outputs, no address, host name, serial, UART path or credential).

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, v3d `dmesg` before |
| `fence-caps.txt` | `fence-caps --device` of the display card |
| `v3d-probe.txt` | `v3d-probe --hold-ms 5000` (all eight checks) |
| `fences.txt`, `fences-trace.txt` | `fences --fence-source v3d --hold-ms 5000 --trace` |
| `fences-hold12000.txt` | `fences --fence-source v3d --hold-ms 12000` (hold-limit BLOCKED) |
| `implicit-sync.txt` | `implicit --fence-source v3d --hold-ms 5000` |
| `dmesg-diff.txt` | v3d and `Resetting GPU for hang` lines new since step 1 |
| `fence-order.txt` | `check-fence-order.sh` on the board |
| `exit-status.txt` | per-step status |
| `summary.txt` | `scripts/v3d-run-summary.py` on the host |

## Build and board

- Built on the host (observed 2026-12-21) from tree `c57a45d6` (contains `2048e55a`)
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness`: `ELF 64-bit LSB executable, ARM aarch64, statically linked`. No code
  was changed.
- Kernel `6.12.62+rpt-rpi-v8` (observed 2026-12-21). The board had been up about
  43 minutes and had **no** earlier `Resetting GPU for hang` line in `dmesg`
  (count 0 before the run, observed), so `dmesg-diff.txt` holds the whole session's resets.
- Nodes: `card0`/`renderD128` v3d, `card1` vc4-drm. HDMI-A-1 connected, HDMI-A-2
  disconnected (`connectors: 3 total, 1 connected`; the writeback connector shows
  `unknown` here, `connected` on 2026-12-19). Nothing was forced. No display
  server: target `multi-user.target`, `display-guard.sh` printed `DISPLAY-GUARD none`
  for stop and restore.

## Procedure

`drm-harness`, `v3d-board-run.sh`, `display-guard.sh` and `check-fence-order.sh`
were copied with scp into one directory under `/tmp` on the board and made
executable (scp drops the execute bit). Run as the login user, no root:
`HOLD_MS=5000 DEVICE=/dev/dri/card1 RENDER_NODE=/dev/dri/renderD128 sh
v3d-board-run.sh ./drm-harness <dir>/out`. The script's display-guard state file
is inside the output directory, an absolute path under `/tmp`. Script exit 0.
Per step (`exit-status.txt`): `fence-caps 0`, `v3d-probe 0`, `fences 0`,
`fences-hold12000 3`, `implicit-sync 0`, `check-fence-order 0`.
The 12000 ms run's status 3 is its two BLOCKED scenarios (data, not a script failure).

## Results (all observed 2026-12-21)

All three scenario processes printed `FENCE-SOURCE v3d reason=opened`, each with a
calibration line (`segment_us` 16.9 to 17.1, `block_bytes=4096`,
`runout_ms=15000`, `release_ms` 0.952 to 1.107).

### Probe, `v3d-probe.txt`

```
FENCE-SOURCE v3d reason=opened
V3D-PROBE ident PASS gen=42 csd=1 cpu_queue=1 multisync=1 reset_counter=na
V3D-PROBE calibrate PASS block_bytes=4096 segment_us=16.9 segments=889643 runout_ms_expected=15000
V3D-PROBE hold PASS held_ms=5000 status=0
V3D-PROBE cpu-release PASS signal_ms=1.048 status=1
V3D-PROBE progress PASS held_ms=5000 resets=na
V3D-PROBE runout PASS runout_ms=15221 expected_ms=15000 floor_ms=12000 status=1 resets=na
V3D-PROBE stall-status PASS error_ms=986 status=-125 resets=na
V3D-PROBE after-stall PASS signal_ms=1.136 status=1
```

### VERDICT lines, `fences --fence-source v3d --hold-ms 5000` (`fences.txt`, exit 0)

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal PASS presented after signal n=20 median_ms=9.5 max_ms=19.5 violations=0
VERDICT fence-error PASS errored fence (errno 125): frame B dropped, frame A kept on its planes
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=5 failed=0 blocked=0
```

### VERDICT lines, `implicit --fence-source v3d --hold-ms 5000` (`implicit-sync.txt`, exit 0)

```
VERDICT implicit-hold PASS no latch for 5000 ms with an unsignalled implicit write fence, frame A kept on its planes; B latched 7.247 ms after the signal
VERDICT implicit-override PASS frame B latched 10.694 ms after the commit with a signalled IN_FENCE_FD while the implicit write fence was unsignalled: the explicit fence overrides it
```

### Hold-limit run, `--hold-ms 12000` (`fences-hold12000.txt`, exit 3)

`fence-hold` and `fence-timeout` BLOCKED (`fence source v3d cannot hold 12000 ms
... holds up to 10000 ms`), the design's hold-limit naming. `fence-signal` PASS
(`n=20 median_ms=15.8 max_ms=16.0 violations=0`), `fence-error` and `fence-badfd`
PASS. `SUMMARY passed=3 failed=0 blocked=2`.

### Summary line

`summary.txt` (`scripts/v3d-run-summary.py`, exit 0):

```
V3D_RUN_VERDICT PASS v3d source, 8 probe checks and 7 scenarios PASS
```

`fence-order.txt`: `FENCE-ORDER total=23 violations=0`.

## F2 against the old judge

| Run | Judge | F2 |
| --- | --- | --- |
| 2026-12-19 rerun (observed) | old (`presented <= released`) | FAIL 17 of 20 out of order, first #1 |
| 2026-12-21 (observed) | fixed (`2048e55a`) | PASS, 0 violations in 20 samples, median 9.5 ms, max 19.5 ms |

The 2026-12-19 page re-judged its trace to 0 of 20 under the new rule (read from
source and inferred there). This run is the first fresh board run of the fixed
judge on the Pi 4, and it agrees (observed). The two runs are different
sessions; this page does not say which cause of the old FAIL is right beyond
that. Under the fixed judge no sample is out of order on this board.

## GPU resets

**The extra reset pair is observed again, 2026-12-21.** `dmesg-diff.txt` holds
three `Resetting GPU for hang.` lines, each followed by `V3D_ERR_STAT:
0x00001000`, at kernel time 2650.9 s, 2660.9 s and 2675.5 s. The design expects two
(probe `stall-status`, and F3a); the 2026-12-19 rerun also had three. So the third
is repeatable on this board and kernel (observed twice). Which scenario causes it
is **not measured**: the log carries no step marker and the lines were not
correlated with the trace. Not a failure: all checks PASS and the display
connector stayed `connected` and `enabled`. The probe reports `resets=na` on this
kernel, so the log is the only reset evidence.

## Cleanup and end state

Observed 2026-12-21 (board `date -u` 07:37 UTC) over ssh after the run:

- The scratch directory under `/tmp` was removed; `ls /tmp` shows no v3d entry.
- `display-guard.sh` restore ran (`DISPLAY-GUARD none` printed for restore; script
  exit 0, so the restore worked).
- `pgrep drm-harness` finds nothing.
- Default target `multi-user.target`, `getty@tty1.service` active, HDMI-A-1
  `connected` and `enabled`, the same as found at the start (as found:
  `multi-user.target`, no display server). The board was not rebooted.
- The screen was not observed (no capture device).
