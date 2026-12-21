# v3d producer fence rerun on the Raspberry Pi 4 (V3D 4.2, vc4 display), observed 2026-12-19

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One board session of `drm-harness v3d-probe` and of the fence and implicit-sync
scenarios with `--fence-source v3d` on the Raspberry Pi 4, rerun after the v3d
source fixes (`v3d source: release returns from every sub-list; strict runout
check`, and the calibration follow-up) landed. This is plan #469, item
`rpi4-v3d-rerun`. The **first run** of this session on this board is
[`v3d-producer-run-rpi4-2026-12-19.md`](v3d-producer-run-rpi4-2026-12-19.md);
that run was BLOCKED because the source never opened
(`FENCE-SOURCE none reason=v3d-calibration-failed-too-fast`). This page is what
the same procedure gives at the fixed tip.

The board has no sw_sync and no vgem
([`in-fence-rpi4-2026-12-14.md`](in-fence-rpi4-2026-12-14.md),
[`v3d-preflight-rpi4-2026-12-19.md`](v3d-preflight-rpi4-2026-12-19.md)), so a v3d
job fence is **the first in-fence this board can actually hold**. The design is
[`v3d-producer-design.md`](v3d-producer-design.md).
Every result below was observed 2026-12-19 (board `date -u` at the start of the
session: `Sat 19 Dec 2026 17:30:33 UTC`; the whole session took well under two
minutes) unless it is tagged otherwise.
This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of them.

**There is no capture device on this board, so the screen was not observed.** Every
display statement below comes from the harness log and from read-only DRM state,
never from a picture.

**Short result: FAIL, and no longer BLOCKED.** The v3d source opened in every one
of the four harness processes of the session
(`FENCE-SOURCE v3d reason=opened`, each with its own `V3D-SOURCE` line), the
probe passed all eight checks in one process, and the vc4 display took a real GPU
producer fence as an `IN_FENCE_FD`: F1 (fence-hold), F3a (fence-error), F3b
(fence-badfd) and F4 (fence-timeout) PASS, implicit-hold and implicit-override
PASS. F2 (fence-signal) is FAIL on the ordering check only: 17 of 20 samples put
the vblank flip after the release observation of frame A, while every sample had
the fence signalled before the flip (`early=false`). The summary is
`V3D_RUN_VERDICT FAIL F2 FAIL 17 of 20 samples out of order ...`. X-10's question
— does the display controller honour a real GPU producer fence — now has an
answer for vc4 on this board from the hold, error, bad-fd, timeout and implicit
scenarios; the F2 ordering question is a separate one (see "Reading").

Evidence directory:
`v3d-producer-run-rpi4-rerun-2026-12-19/`
(raw outputs; every file passed `scripts/redact-board-log.sh` unchanged, and the
directory passes `scripts/check-no-board-secrets.sh`. The board's work directory
is not named in any file.)

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, v3d `dmesg` before (script step 1) |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` |
| `v3d-probe.txt` | `drm-harness v3d-probe --render-node /dev/dri/renderD128 --hold-ms 5000` (all eight checks) |
| `fences.txt`, `fences-trace.txt` | `fences --device /dev/dri/card1 --fence-source v3d --hold-ms 5000 --trace ...` |
| `fences-hold12000.txt` | `fences --fence-source v3d --hold-ms 12000` (the hold-limit BLOCKED) |
| `implicit-sync.txt` | `implicit --fence-source v3d --hold-ms 5000` |
| `dmesg-diff.txt` | v3d and `Resetting GPU for hang` `dmesg` lines new since step 1 |
| `fence-order.txt` | `check-fence-order.sh` on the board (run by the script) |
| `exit-status.txt` | the script's per-step status |
| `summary.txt` | `scripts/v3d-run-summary.py --probe --fences --implicit` on the host |

## Build and board

- Commit built: `f59b241817bae71fefaeaaa55e05de0eaf15f4ef` (tip of `main` when this
  item started; it contains the v3d source fixes, the newest of which is
  `a13b71ca`). Built with `scripts/cross-aarch64.sh --locked -p
  composition-drm-harness --bin drm-harness` (aarch64 musl, static; `file`: ELF
  64-bit LSB executable, ARM aarch64, statically linked). No code was changed to
  run any of this.
- Kernel: `6.12.62+rpt-rpi-v8` (Raspberry Pi OS, 64-bit userland), the same
  version as in the 2026-12-19 preflight and in the first run. Up about 1 h 45 m
  at the start of the session; **not rebooted for it**.
- DRM nodes (`environment.txt`): `card0` and `renderD128` driver `v3d`, `card1`
  driver `vc4-drm`. Probe ident: `gen=42` (V3D 4.2), `csd=1 cpu_queue=1
  multisync=1`, and no reset counter (`reset_counter=na`, as the design expects
  for 6.12).
- Connectors: `card1-HDMI-A-1 status=connected`, `card1-HDMI-A-2
  status=disconnected`, `card1-Writeback-1 status=connected` (`connectors: 3
  total, 2 connected`). Nothing was forced. The harness drove HDMI-A-1 at
  1080x1080 at 60 Hz (the mode it found), with planes 89 (primary) and 125
  (overlay).
- Fence caps: 60 vc4 planes show `IN_FENCE_FD yes`, and the six CRTCs show
  `OUT_FENCE_PTR yes`.
- Boot target `multi-user.target`, a tty console, no display server.
  `display-guard.sh` printed `DISPLAY-GUARD none` for both stop and restore.
- `environment.txt` already held seven `Resetting GPU for hang.` pairs from
  earlier sessions before this run (monotonic 4564 s to 5269 s, the board being
  up since about 3900 s earlier). They are not from this session; the session's
  own resets are in `dmesg-diff.txt`.

## Procedure

1. On the host: the build above. Then `drm-harness`, `v3d-board-run.sh`,
   `display-guard.sh`, `check-fence-order.sh` and `redact-board-log.sh` were
   copied into one scratch directory on the board.
2. On the board, as the login user (in groups `video` and `render`; no root
   needed): `HOLD_MS=5000 DEVICE=/dev/dri/card1 RENDER_NODE=/dev/dri/renderD128
   sh v3d-board-run.sh ./drm-harness <dir>/out`. `HOLD_MS` 5000 is inside the
   script's 1..10000 range, so nothing was refused. Script exit 0. Per-step
   status (`exit-status.txt`): `fence-caps 0`, `v3d-probe 0`, `fences 1`,
   `fences-hold12000 1`, `implicit-sync 0`, `check-fence-order 0`.
3. Fetched everything, removed the scratch directory on the board, and ran
   `scripts/v3d-run-summary.py` and `scripts/check-fence-order.sh` on the host.

No module was loaded, no connector was forced, and no udev or seat setting was
touched.

## Results

### Source lines

All four harness processes of the session opened the v3d source. `fences.txt`,
`fences-hold12000.txt` and `implicit-sync.txt` each printed the same source line:

```
FENCE-SOURCE v3d reason=opened
```

and each also printed its own calibration line, so the segment time, block size,
run-out and release latency of the source are recorded three times over:

```
V3D-SOURCE gen=42 block_bytes=4096 segments=886794 segment_us=16.9 runout_ms=15000 release_ms=0.960
V3D-SOURCE gen=42 block_bytes=4096 segments=881070 segment_us=17.0 runout_ms=15000 release_ms=1.186
V3D-SOURCE gen=42 block_bytes=4096 segments=886611 segment_us=16.9 runout_ms=15000 release_ms=0.967
```

(`fences.txt`, `fences-hold12000.txt`, `implicit-sync.txt`, in that order.) The
block size stayed at 4096 in all three, as in the first run's probe. Four
separate processes calibrated and opened back to back — the probe, then the three
scenario runs inside the same minute — and none of them hit
`v3d-calibration-failed-too-fast`. That is the behaviour the first run did not
have, where only a reset or a reboot cleared the state.

`fences.txt` also records the source's hold limit:
`fence_source source=v3d hold_limit_ms=10000`.

### V3D-PROBE lines

`v3d-probe.txt` (script step 3, hold 5000 ms, all eight checks, exit 0):

```
FENCE-SOURCE v3d reason=opened
V3D-PROBE ident PASS gen=42 csd=1 cpu_queue=1 multisync=1 reset_counter=na
V3D-PROBE calibrate PASS block_bytes=4096 segment_us=16.9 segments=885327 runout_ms_expected=15000
V3D-PROBE hold PASS held_ms=5000 status=0
V3D-PROBE cpu-release PASS signal_ms=1.107 status=1
V3D-PROBE progress PASS held_ms=5000 resets=na
V3D-PROBE runout PASS runout_ms=15242 expected_ms=15000 floor_ms=12000 status=1 resets=na
V3D-PROBE stall-status PASS error_ms=963 status=-125 resets=na
V3D-PROBE after-stall PASS signal_ms=1.249 status=1
```

- **calibrate** gave 16.9 µs per 4096-byte segment and sized a chain of 885327
  segments for a 15000 ms run-out — the same shape as the first run's 889802, so
  the sizing did not change with the fix.
- **hold** stayed pending for the full 5000 ms (`held_ms=5000 status=0`), and
  **progress** held a second job for 5000 ms. In the first run `progress` was
  FAIL with `held_ms=3`: the job ended on its own about 3 ms after submit. Here
  it holds. This is the check that the second-job fix targets.
- **runout** ran 15242 ms against `expected_ms=15000`, above `floor_ms=12000`.
  The first run's runout printed `runout_ms=3` and passed on status alone; the
  strict check added by the fix now has a real number to judge.
- **cpu-release** signalled 1.107 ms after the CPU store, and **after-stall**
  1.249 ms. The first run (measured 2026-12-19) gave 0.039 ms. Both are now in the 1 ms range the
  fix predicted.
- **stall-status** saw `status=-125` (ECANCELED) after `error_ms=963`: the probe
  stalled the job and the driver cancelled it. In the first run this check never
  ran, because the job was already gone at the 50 ms pending check.

### GPU resets

`dmesg-diff.txt` holds three `Resetting GPU for hang.` pairs, each followed by
`V3D_ERR_STAT: 0x00001000`, at monotonic 6350.2 s, 6360.1 s and 6374.8 s. The
design expects one from the probe's `stall-status` check and one from F3a; a
third appears here and this page does not explain it. The reset is not a failure:
the session finished with the display active and the probe's own checks all
PASS. On this kernel the log is the only reset evidence (`resets=na` in every
probe line).

### VERDICT lines, `fences --fence-source v3d --hold-ms 5000`

From `fences.txt` (exit 1). The harness was DRM master on `/dev/dri/card1`
(`vc4`):

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal FAIL 17 of 20 samples out of order (signal <= latched <= presented <= released), first #1
VERDICT fence-error PASS errored fence (errno 125): frame B dropped, frame A kept on its planes
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=4 failed=1 blocked=0
```

- **F1 fence-hold PASS.** A v3d job fence held frame B unsignalled for 5000 ms
  and vc4 latched nothing: the display waited on the GPU fence. This is the
  scenario the first run could not reach.
- **F3a fence-error PASS.** An errored fence (`errno=125`,
  `sync_file_status=-125`) made vc4 drop frame B (`b_dropped=true`) and keep
  frame A (`a_released=false`).
- **F3b fence-badfd PASS.** vc4, through the atomic core, refused a negative fd,
  a closed fd and a fd that is not a sync_file with `EINVAL` before the commit,
  and frame A stayed (`a_stayed=true b_usable=yes`). This repeats what the first
  run and earlier pages recorded on this board; it needs no fence source.
- **F4 fence-timeout PASS.** With a 2500 ms latch timeout the timeout was
  reported and frame B latched after the signal; with a 10000 ms latch timeout
  it was not reported, and frame B still latched after the signal. Neither rep
  saw a second timeout.

`fence-order.txt`: `FENCE-ORDER total=23 violations=0`, with `rep=1 ok` for
every reported fence signal. The trace holds no ordering violation.

### F2 detail

Every one of the 20 samples has `early=false` and `flip_from=vblank`: the fence
was signalled before the flip in all of them, by 5.253 ms to 21.610 ms
(`signal_to_presented_ms`). The FAIL is therefore not about the fence arriving
late. It is about where the flip lands against the release of frame A: see
"Reading" for the numbers taken from `fences-trace.txt`.

### Hold-limit run, `--hold-ms 12000`

`fences-hold12000.txt` (exit 1) reached the hold-limit check this time, because
the source opened. Its `fence-hold` and `fence-timeout` are BLOCKED with the
reason `fence source v3d cannot hold 12000 ms (the hold chain of a v3d job runs
out and the job ends by itself (a signal, not an error) after 12000 ms; holds up
to 10000 ms)` — the design's BLOCKED naming the 10000 ms v3d hold limit, which
the first run never reached. Its `fence-signal` is FAIL on the same ordering
check as above (20 of 20 samples), and `fence-error` and `fence-badfd` PASS as
in the 5000 ms run. `SUMMARY passed=2 failed=1 blocked=2`.

### VERDICT lines, `implicit --fence-source v3d --hold-ms 5000`

From `implicit-sync.txt` (exit 0):

```
VERDICT implicit-hold PASS no latch for 5000 ms with an unsignalled implicit write fence, frame A kept on its planes; B latched 7.162 ms after the signal
VERDICT implicit-override PASS frame B latched 13.748 ms after the commit with a signalled IN_FENCE_FD while the implicit write fence was unsignalled: the explicit fence overrides it
SUMMARY passed=2 failed=0 blocked=0
```

Neither implicit scenario was reachable in the first run, where the source never
opened.

### Summary

`summary.txt` (`scripts/v3d-run-summary.py`, exit 1) ends with:

```
V3D_RUN_VERDICT FAIL F2 FAIL 17 of 20 samples out of order (signal <= latched <= presented <= released), first #1
```

Its table gives all eight probe checks as PASS and F1, F3a, F3b, F4,
implicit-hold and implicit-override as PASS, with F2 the only FAIL.

## Reading

This section is inferred, from the log above, from `fences-trace.txt` and from
the source at the built commit. It is not a finding.

- **What F2 measures.** In `tools/drm-harness/src/fences.rs` the F2 sample sets
  `latched_ns` and `presented_ns` to the *same* value, `flip` — the kernel's
  vblank flip timestamp for the submission, falling back to the time the harness
  observed the presented event. So of the four comparisons in the check
  (`signal <= latched <= presented <= released`) the middle one can never fail,
  and `early=false` in every sample rules out the first. The whole FAIL is the
  last one, `presented <= a_released`.
- **The margins, from the trace.** Taking `flip` as `t_ns` of the
  `FENCE-SIGNAL` line plus `signal_to_presented_ms`, and `a_released` as the
  latest `ev=released` line of the trace for the submission before it: in 17 of
  the 20 samples the flip is **0.252 ms to 0.388 ms after** the release
  observation, and in the other 3 it is 0.440 ms to 1.171 ms before it. That is
  the same 17 as the verdict counts, which is the cross-check that the mapping
  is right.
- **Why that is plausible.** The two sides are not the same kind of number: one
  is a kernel vblank timestamp, the other is when the harness was woken and read
  a release event for frame A's buffers. A sub-millisecond gap between them is
  inside the jitter of a poll wakeup on this board. On the Pi 5 at the 2026-12-19
  first-run page F2 passed with `violations=0`, so whatever differs is on the vc4
  / Pi 4 side or in the wake-up path, not in the v3d source. Nothing here says
  the display behaved wrongly; it says the check compares two timestamps whose
  sub-millisecond order is not meaningful. This is the ordering-check question
  the calibration item left for a separate item, and it is not fixed or argued
  further on this page.
- **What the run does show.** A real v3d GPU job fence, held for 5000 ms on the
  render node and handed to vc4 as an `IN_FENCE_FD` on `card1`, made the display
  wait: F1 latched nothing while it was unsignalled, F3a dropped frame B when it
  errored, F4 saw the timeout behaviour at two latch limits, and the implicit
  scenarios behaved as designed with and without an explicit fence. On a board
  with no sw_sync and no vgem, that is the first in-fence it can hold.
- The vc4 in-fence wait path itself is read from source in
  [`vc4-infence-board-kernels.md`](vc4-infence-board-kernels.md).

## Harness findings (reported, not fixed here)

1. **The F2 ordering check compares a kernel vblank timestamp with a userspace
   release observation.** On this board 17 of 20 samples fail it by 0.25–0.39 ms
   while every sample has `early=false`. Evidence: `fences.txt`,
   `fences-trace.txt`, and the "Reading" above. The fix belongs in the check, not
   in the v3d source.
2. **A third GPU reset appears in `dmesg-diff.txt`** where the design expects two
   (probe `stall-status`, F3a). It caused no failure. Evidence:
   `dmesg-diff.txt`, `exit-status.txt`.

## Cleanup

Observed 2026-12-19 after the session:

- The scratch directory on the board was removed (`ls` on it: no such file or
  directory).
- `pgrep` found no `drm-harness` process.
- The display is back on its normal boot: target `multi-user.target`,
  `getty@tty1.service` `active`, and HDMI-A-1 `connected` and `enabled`. In the
  vc4 DRM state (`debugfs`, read only), HDMI-A-1 is bound to CRTC
  `pixelvalve-2` with `enable=1 active=1` and the framebuffer is the one
  `fbcon` allocated. The screen itself was not observed: there is no capture
  device.
## F2 re-judged (2026-12-19)

Tag: **read from source** (the judge change in commit `2048e55a`) and **inferred**
(what vc4 stamps). This is a judgement of the committed traces again, not a new
board run. The raw files and the original `V3D_RUN_VERDICT FAIL F2 ...` line above are
unchanged.

- **What the fix changed.** The old judge compared the kernel page-flip timestamp
  with the host time of A's Released event (`presented <= released`). The new
  `order_break()` compares the flip only with the signal and compares host times
  with host times. The verdict now ends with `first #<i>: <a>=<ns> > <b>=<ns>`
  and names the failing pair. The latency numbers do not change.
- **Cause (read from source, inferred for vc4).** vc4 stamps the end of the vertical
  blank, so the flip timestamp lay 0.25 to 0.44 ms after the host release on this
  board. That explains the 17 of 20 above, and the 3 that passed were those with
  the flip before the release. This is inferred from the commit's reading of the
  traces.
- **Result under the new rule.** 0 of 20 samples out of order, by the counts in the
  `f2-order-judge` handoff and commit; the old rule reproduces 17 of 20. The fixed
  harness was not rerun on the host for this page; the counts come from that
  handoff.
- **Status of the original FAIL.** Superseded: a judging error, not display
  behaviour. Harness finding 1 above is resolved in the harness by that commit.
  Nothing was run on the board again; the screen was not observed (no capture).
- No M1 to M3 claim.
