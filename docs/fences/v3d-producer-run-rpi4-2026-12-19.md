# v3d producer fence run on the Raspberry Pi 4 (V3D 4.2, vc4 display), observed 2026-12-19

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One board session of `drm-harness v3d-probe` and of the fence and implicit-sync
scenarios with `--fence-source v3d` on the Raspberry Pi 4. This is plan #469, item
`rpi4-v3d-run`. The board has no sw_sync and no vgem
([`in-fence-rpi4-2026-12-14.md`](in-fence-rpi4-2026-12-14.md),
[`v3d-preflight-rpi4-2026-12-19.md`](v3d-preflight-rpi4-2026-12-19.md)). A v3d job fence
would therefore be the first in-fence this board can hold. The design is
[`v3d-producer-design.md`](v3d-producer-design.md).
Every result below was observed 2026-12-19 (board `date -u`, about 10:05Z to 10:13Z)
unless it is tagged otherwise.
This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of them.

**There is no capture device on this board, so the screen was not observed.** Every
display statement below comes from the harness log and from read-only DRM state, never
from a picture.

**Short result: BLOCKED.** The v3d source did not open for any scenario
(`FENCE-SOURCE none reason=v3d-calibration-failed-too-fast`). So F1, F2, F3a, F4,
implicit-hold and implicit-override are BLOCKED with `no fence source`, and only F3b
(bad fd, which needs no source) is PASS. The summary is `V3D_RUN_VERDICT BLOCKED fence
source was none, not v3d`. X-10's question stays open for vc4 on this board.

What the probe did show (observed 2026-12-19): in the probe's first process, one v3d job
held its sync_file unsignalled for 5000 ms. A second job was released by the CPU store
into its GATE word and signalled 0.039 ms later with status 1. These are the first v3d
job fences held and released on this board. They were on the render node only and were
never given to the display. From then on, every new hold job ended on its own about 3 ms
after submit with status 1. That was true in the same process and in every later
process (four more), so the source's calibration found no difference between an empty
job and a 1024-segment chain and refused to open. See "Reading" for what this points to.
It is not explained here.

Evidence directory:
`v3d-producer-run-rpi4-2026-12-19/`
(raw outputs, redacted with `scripts/redact-board-log.sh`; the board's work directory is
shown as `<dir>`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, v3d `dmesg` before (script step 1) |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` |
| `v3d-probe.txt` | `drm-harness v3d-probe --render-node /dev/dri/renderD128 --hold-ms 5000` (all checks) |
| `fences.txt`, `fences-trace.txt` | `fences --device /dev/dri/card1 --fence-source v3d --hold-ms 5000 --trace ...` |
| `fences-hold12000.txt` | `fences --fence-source v3d --hold-ms 12000` (meant to show the hold-limit BLOCKED) |
| `implicit-sync.txt` | `implicit --fence-source v3d --hold-ms 5000` |
| `dmesg-diff.txt` | v3d and `Resetting GPU for hang` `dmesg` lines new since step 1 (empty) |
| `fence-order.txt` | `check-fence-order.sh` on the board (run by the script) |
| `exit-status.txt` | the script's per-step status |
| `summary.txt` | `scripts/v3d-run-summary.py --probe --fences --implicit` on the host |
| `probe-extra/` | two more full `v3d-probe` runs and one `--checks progress` run, made after the script |

## Build and board

- Commit built: `45f975746375750252946fb34bd49a26e75d34f8` (tip of `main` when this item
  started). Built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (aarch64 musl, static; `file`: ELF 64-bit LSB executable, ARM aarch64,
  statically linked).
- Kernel: `6.12.62+rpt-rpi-v8` (Raspberry Pi OS, 64-bit userland). This is the same
  version as in the 2026-12-19 preflight. Up about 20 minutes at the end of the session;
  not rebooted for it.
- DRM nodes (`environment.txt`): `card0` and `renderD128` driver `v3d`, `card1` driver
  `vc4-drm`. Probe ident: `gen=42` (V3D 4.2), `csd=1 cpu_queue=1 multisync=1`, and no
  reset counter (`reset_counter=na`, as the design expects for 6.12).
- Connectors: `card1-HDMI-A-1 status=connected`, `card1-HDMI-A-2 status=disconnected`,
  `card1-Writeback-1 status=unknown` (`connectors: 3 total, 1 connected`). Nothing was
  forced. The harness drove HDMI-A-1 at 1080x1080 at 60 Hz (the mode it found), with planes
  89 (primary) and 125 (overlay).
- Fence caps: every vc4 plane shows `IN_FENCE_FD yes`, and the six CRTCs show
  `OUT_FENCE_PTR yes`.
- Boot target `multi-user.target`, a tty console, no display server.
  `display-guard.sh` printed `DISPLAY-GUARD none` for both stop and restore. No other v3d
  client was running (design §8 check 7).

## Procedure

1. On the host: the build above. Then `drm-harness`, `v3d-board-run.sh`,
   `display-guard.sh` and `check-fence-order.sh` were copied into one scratch directory
   under `/tmp` on the board.
2. On the board, as the login user (in groups `video` and `render`; no root needed):
   `HOLD_MS=5000 DEVICE=/dev/dri/card1 RENDER_NODE=/dev/dri/renderD128 sh
   v3d-board-run.sh ./drm-harness <dir>/out`. Script exit 0. Per-step status
   (`exit-status.txt`): `fence-caps 0`, `v3d-probe 1`, `fences 3`, `fences-hold12000 3`,
   `implicit-sync 3`, `check-fence-order 1`.
3. Then, in the same directory: `./drm-harness v3d-probe --render-node
   /dev/dri/renderD128 --hold-ms 5000` twice (`probe-extra/v3d-probe-repeat1.txt`,
   `-repeat2.txt`), and once with `--checks progress`
   (`probe-extra/v3d-probe-progress-only.txt`). Each file ends with its exit status.
4. Fetched everything, removed the scratch directory on the board, and ran
   `scripts/v3d-run-summary.py` and `scripts/check-fence-order.sh` on the host. Both gave
   the same result as on the board.

No module was loaded, no connector was forced, and no udev or seat setting was touched.
No code was changed to run any of this.

## Results

### Source lines

The probe opens the render node itself, without the source's calibration and
self-test. Its first line was:

```
FENCE-SOURCE v3d reason=opened
```

`fences.txt`, `fences-hold12000.txt` and `implicit-sync.txt` each printed the same
source line (the source's calibration at open refused):

```
FENCE-SOURCE none reason=v3d-calibration-failed-too-fast
```

No `V3D-SOURCE` line was printed, because the source never opened. So there is no
segment time, block size, run-out or release latency from the source to record.
The probe's own calibration line is below.

### V3D-PROBE lines

`v3d-probe.txt` (script step 3, hold 5000 ms, all checks, exit 1):

```
V3D-PROBE ident PASS gen=42 csd=1 cpu_queue=1 multisync=1 reset_counter=na
V3D-PROBE calibrate PASS block_bytes=4096 segment_us=16.9 segments=889802 runout_ms_expected=15000
V3D-PROBE hold PASS held_ms=5000 status=0
V3D-PROBE cpu-release PASS signal_ms=0.039 status=1
V3D-PROBE progress FAIL held_ms=3 status=1 resets=na
V3D-PROBE runout PASS runout_ms=3 status=1 resets=na
V3D-PROBE stall-status FAIL pending=no ended_ms=3 status=1
V3D-PROBE after-stall FAIL pending=no ended_ms=3 status=1
```

- **calibrate, hold, cpu-release.** The first calibration gave 16.9 µs per
  4096-byte segment and sized a chain of 889802 segments for a 15000 ms run-out. The hold
  job stayed pending for the full 5000 ms (status 0), and the release after it was seen
  at once (no `released=no` note). The cpu-release job was still pending after the 50 ms
  pending check, and it signalled 0.039 ms after the CPU store, with status 1. Design §8
  checks 1 and 2 are met for these two jobs.
- **progress, runout, stall-status, after-stall.** Each of the next four jobs had the
  same sizing. Each signalled with status 1 about 3 ms after submit, with no release. So
  progress is FAIL: the job ended at 3 ms instead of holding for 3000 ms. stall-status
  and after-stall are FAIL because the job was no longer pending at the 50 ms check, so
  no stall was attempted.
- **runout PASS is not a real run-out.** The check passes on status 1 alone, but 3 ms is
  not close to the expected 15000 ms (design §8 check 4 says "close to the expected
  value"). It is listed as a harness finding below.
- **No GPU reset.** `dmesg-diff.txt` is empty: there is no `Resetting GPU for hang.`
  line, and nothing else from v3d. This matches the stall never being reached. On this
  kernel, the log is the only reset evidence (`resets=na`).

The later probe runs (`probe-extra/`, observed 2026-12-19), quoted as text so that the
page holds one probe line per check:

| Run | Checks | Result | Exit |
| --- | --- | --- | --- |
| `v3d-probe-repeat1.txt` | all | ident PASS; `calibrate FAIL reason=v3d-calibration-failed-too-fast`; the other six BLOCKED with that reason | 1 |
| `v3d-probe-repeat2.txt` | all | same as repeat1 | 1 |
| `v3d-probe-progress-only.txt` | `--checks progress` | `progress BLOCKED reason=v3d-calibration-failed-too-fast` | 3 |

### VERDICT lines, `fences --fence-source v3d --hold-ms 5000`

From `fences.txt` (exit 3). The harness was DRM master on `/dev/dri/card1` (`vc4`):

```
VERDICT fence-hold BLOCKED no fence source
VERDICT fence-signal BLOCKED no fence source
VERDICT fence-error BLOCKED no fence source
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout BLOCKED no fence source
SUMMARY passed=1 failed=0 blocked=4
```

F3b needs no source: vc4 (through the atomic core) refused a negative fd, a closed fd
and a fd that is not a sync_file with `EINVAL` before the commit, and frame A stayed.
This repeats what earlier pages recorded on this board. The F3a reset that the
README expects did not happen, because no v3d fence was ever made for F3a.

`fence-order.txt`: `FENCE-ORDER malformed ... no FENCE-SIGNAL line` and
`FENCE-ORDER total=0 violations=0`. No fence was signalled in the trace, so there was
nothing to order. The trace holds only the frame-A commit and the F3b refusals.

### Hold-limit run, `--hold-ms 12000`

`fences-hold12000.txt` (exit 3) did not reach the hold-limit check. The source refused
first, so its three verdicts read `fence-hold BLOCKED no fence source`,
`fence-signal BLOCKED no fence source` and `fence-error BLOCKED no fence source`
(F3b PASS and F4 BLOCKED as above). The design's BLOCKED naming the 10000 ms limit was
therefore not observed on this board.

### VERDICT lines, `implicit --fence-source v3d --hold-ms 5000`

From `implicit-sync.txt` (exit 3):

```
VERDICT implicit-hold BLOCKED no fence source
VERDICT implicit-override BLOCKED no fence source
SUMMARY passed=0 failed=0 blocked=2
```

### Summary

`summary.txt` (`scripts/v3d-run-summary.py`, exit 3) ends with:

```
V3D_RUN_VERDICT BLOCKED fence source was none, not v3d
```

## Reading

This section is inferred, from the log above and the source at the built commit. It is
not a finding.

- Within the first process, the first two sized jobs behaved as designed. Every job
  after the first CPU release ended in about 3 ms. Later processes saw the same: a
  1024-segment chain was no slower than an empty job, so the delta was zero or less and
  `v3d_size` returned `too-fast`. So the state that ends new jobs early outlives the
  process and its BOs.
- This fits the GPU reading a stale `GATE` word that still holds a released job's
  `VA(EXIT)`. V3D has one GPU address space for all clients, so a new program BO can get
  the VA range of a freed one. Then, if the CLE or the GPU cache path still holds the old
  contents, the first `Branch` of the chain goes straight to EXIT (inferred: neither the
  VA reuse nor the cache path was observed). Other explanations were not ruled out, for
  example the job never walking the chain at all. Design §2.4 ("Cache and fetch path of
  the CLE") is the section to re-read.
- On this kernel, the vc4 in-fence wait with a real GPU producer fence was therefore not
  exercised. Read from source, the wait path is in
  [`vc4-infence-board-kernels.md`](vc4-infence-board-kernels.md).

## Harness findings (reported, not fixed here)

1. **The v3d hold job stops holding after the first released job on V3D 4.2 / 6.12.**
   This happens in the same process and in later processes, so the source cannot open on
   the Pi 4. Evidence: `v3d-probe.txt` and `probe-extra/` above.
2. **`V3D-PROBE runout` passes on status 1 alone.** A 3 ms run-out against an expected
   15000 ms is PASS. Design §8 check 4 asks for a time close to the expected one.
3. **The probe's `FENCE-SOURCE v3d reason=opened`** means the render node opened. It
   does not mean the source passed calibration and self-test. A reader can take it for
   the scenarios' source line.

## Cleanup

Observed 2026-12-19 after the session:

- The scratch directory on the board was removed (`ls` on it: no such file or directory).
- `pgrep drm-harness` found no process.
- The display is back on its normal boot: target `multi-user.target`,
  `getty@tty1.service` `active`, and HDMI-A-1 `connected` and `enabled`. In the vc4 DRM
  state (`debugfs`, read only), HDMI-A-1 is bound to CRTC `pixelvalve-2` with `enable=1
  active=1` (the fbcon console). The screen itself was not observed: there is no capture
  device.
