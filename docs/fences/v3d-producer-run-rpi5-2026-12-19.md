# v3d producer fence run on Raspberry Pi 5 (BCM2712, V3D 7.1, vc4 display) with KVM frames, observed 2026-12-19

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One board session of `drm-harness v3d-probe` and of the fence and implicit-sync
scenarios with `--fence-source v3d` on the Raspberry Pi 5. The board's NanoKVM
captures HDMI-A-1. This is plan #469, item `rpi5-v3d-run`. The design is
[`v3d-producer-design.md`](v3d-producer-design.md). The kernel facts were
recorded the same day in [`v3d-preflight-rpi5-2026-12-19.md`](v3d-preflight-rpi5-2026-12-19.md),
and vc4's wait was read from source in
[`vc4-infence-board-kernels.md`](vc4-infence-board-kernels.md). The run follows
[`panthor-producer-run-nanopc-t6-2-2026-12-15.md`](panthor-producer-run-nanopc-t6-2-2026-12-15.md)
and [`panthor-producer-run-nanopc-t6-2026-12-19.md`](panthor-producer-run-nanopc-t6-2026-12-19.md).
Every result below was observed 2026-12-19 (board `date -u` about 10:14Z to
10:18Z) unless it is tagged otherwise.
This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of them.

**Short result: FAIL (`V3D_RUN_VERDICT FAIL`). But vc4 does honour a real
GPU producer fence on this board.**

- **What vc4 did.** Frame B's `IN_FENCE_FD` was a v3d GPU job fence on the
  V3D 7.1, not a sw_sync timeline. vc4 kept frame A on screen for the whole hold:
  5000 ms in F1 and 10000 ms in the KVM run. It latched B about 10 ms (one
  60 Hz frame) after the GPU job signalled. Implicit-hold behaved the same way
  with the v3d fence as an implicit write fence on B's buffers, and an explicit
  signalled fence overrode it. The KVM showed the console, then frame A (red
  over green) while B's fence was held, then frame B (blue over yellow), then
  the console again.
- **What failed.** The v3d source failed, not vc4. In one process, the second
  hold job often ends by itself about 3 ms after it is submitted instead of
  holding. As a result, probe `progress`, `stall-status` and `after-stall` are
  FAIL, and F2 is FAIL: the harness found the fence of point 3 already
  signalled before its release and said so. Each probe check that the
  scripted run failed passes when it runs alone after `calibrate`
  (`probe-extra/`). This is a harness/source bug to fix. This page reports it
  and does not work around it.
- **Before this run.** On 2026-12-14
  ([`in-fence-rpi5-2026-12-14.md`](in-fence-rpi5-2026-12-14.md)) every
  fence-holding scenario on this board was BLOCKED, because the kernel has
  neither vgem nor sw_sync. This session is the first in which a fence was
  held in front of vc4 on this board.

Evidence directory:
`v3d-producer-run-rpi5-2026-12-19/`
(raw outputs, redacted with `scripts/redact-board-log.sh`; the board's work
directory is shown as `<dir>`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, `dmesg` lines matching v3d before the run (script step 1; mostly an older kernel warning's module list, see "Kernel log") |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` |
| `v3d-probe.txt` | `drm-harness v3d-probe --render-node /dev/dri/renderD128 --hold-ms 5000` (all checks; script step 3) |
| `fences.txt`, `fences-trace.txt` | `fences --device /dev/dri/card1 --fence-source v3d --hold-ms 5000 --trace ...` |
| `fences-hold12000.txt` | `fences ... --fence-source v3d --hold-ms 12000` (hold-limit BLOCKED) |
| `implicit-sync.txt` | `implicit ... --fence-source v3d --hold-ms 5000` |
| `dmesg-diff.txt` | script step 9: v3d lines new since step 1 (it misses the first reset line, see "Kernel log") |
| `dmesg-session.txt` | the last v3d/vc4 `dmesg` lines after the whole session, read by hand |
| `fence-order.txt` | `check-fence-order.sh` on the board (by the script); the same result on the host |
| `summary.txt` | `scripts/v3d-run-summary.py --probe --fences --implicit` on the host |
| `exit-status.txt`, `run-output.txt` | the script's per-step status and its own output |
| `probe-extra/` | 1 more full probe and 8 probe runs on subsets of checks |
| `kvm/` | the two committed KVM frames and the log of the `fence-hold` run made for them |

## Build and board

- Commit built: `45f975746375750252946fb34bd49a26e75d34f8` (tip of `main` when this
  item started). Built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness
  --bin drm-harness` (toolchain route `active`; `file`: ELF 64-bit LSB executable, ARM
  aarch64, statically linked), 2157928 bytes, sha256
  `01cd6ccae51ac28334063883acbc0d77a1a3d95efa05ee1a5a15f7762e212b95`. The sha256 was
  the same on the board after the copy.
- Kernel: `6.18.50+rpt-rpi-2712`, as in the preflight. Up about 3 days; not
  rebooted for this session.
- DRM nodes (`environment.txt`): `card0` and `renderD128` driver `v3d`, `card1` driver
  `vc4-drm` (the display). Connectors: `card1-HDMI-A-1 status=connected`, `HDMI-A-2`
  disconnected, `Writeback-1` and `Writeback-2` `unknown`. Nothing was forced. Output used:
  `HDMI-A-1`, CRTC id 94, 1920x1080, `refresh_mhz=60000`. Frames A and B use planes 83
  (primary) and 107 (overlay).
- Fence caps (`fence-caps.txt`): all 56 planes show `IN_FENCE_FD yes`, and all 4 CRTCs
  show `OUT_FENCE_PTR yes`. This is the same as on 2026-12-14.
- There was no display server and no other DRM master: `display-guard.sh` printed
  `DISPLAY-GUARD none` for every stop and restore. `getty@tty1.service` stayed `active`.
  No other v3d client was running: no desktop, only the tty1 console.

The source line of every harness run, and the information line printed after it
(from `fences.txt`; the other runs differ only in `segments` and `release_ms`):

```
FENCE-SOURCE v3d reason=opened
V3D-SOURCE gen=71 block_bytes=4096 segments=1673705 segment_us=9.0 runout_ms=15000 release_ms=0.011
```

- **Measured segment and run-out (observed 2026-12-19).** The segment time is 9.0 µs per 4096-byte
  block. The run-out is about 15000 ms, which is longer than the design's 12000 ms
  target and well above the 10000 ms hold limit. The self-test release took 0.011
  to 0.015 ms.

## Procedure

1. **Build and copy.** On the host: the build above. Then `drm-harness`,
   `v3d-board-run.sh`, `display-guard.sh` and `check-fence-order.sh` were copied
   into one `mktemp -d` directory under `/tmp` on the board (a tmpfs). `chmod +x`
   was set on the binary and the two helper scripts.
2. **Scripted run.** On the board, through `sudo -n` (root, as on the T6):
   `HOLD_MS=5000 DEVICE=/dev/dri/card1 RENDER_NODE=/dev/dri/renderD128 sh
   v3d-board-run.sh ./drm-harness <dir>/out`. The script exited 0
   (`run-output.txt`). Per-step status (`exit-status.txt`): `fence-caps 0`,
   `v3d-probe 1`, `fences 1`, `fences-hold12000 1`, `implicit-sync 0`,
   `check-fence-order 1`. `DEVICE` is needed because `card0` is v3d, not the
   display.
3. **Extra probes.** These ran as the login user (who is in `render`), each
   with `--render-node /dev/dri/renderD128`:
   - one more full probe (`full-2`);
   - four runs of subsets without `calibrate`;
   - four runs of subsets with `calibrate`.

   See "Probe".
4. **KVM run.** One `fence-hold` run for the KVM frames, as root:
   `./display-guard.sh run --drm-master <dir>/kvm/guard1.state -- ./drm-harness
   fence-hold --device /dev/dri/card1 --fence-source v3d --hold-ms 10000
   --hold-after-signal-ms 30000`. It printed `VERDICT fence-hold PASS no latch
   for 10000 ms, frame A kept on its planes` and exited 0 (`kvm/fence-hold-kvm1.txt`).
5. **Fetch and clean up.** Fetched everything, removed the work directory on the
   board, then ran `scripts/v3d-run-summary.py` and `scripts/check-fence-order.sh`
   on the host.

No code was changed to run any of this.

## Results

### Probe

`v3d-probe.txt` (script step 3, hold 5000 ms, all checks, exit 1):

```
V3D-PROBE ident PASS gen=71 csd=1 cpu_queue=1 multisync=1 reset_counter=0
V3D-PROBE calibrate PASS block_bytes=4096 segment_us=9.0 segments=1673759 runout_ms_expected=15000
V3D-PROBE hold PASS held_ms=5000 status=0
V3D-PROBE cpu-release PASS signal_ms=0.012 status=1
V3D-PROBE progress FAIL held_ms=3 status=1 resets=0
V3D-PROBE runout PASS runout_ms=3 status=1 resets=0
V3D-PROBE stall-status FAIL pending=no ended_ms=3 status=1
V3D-PROBE after-stall FAIL pending=no ended_ms=3 status=1
```

- **The first job of the process works.** It held 5000 ms with status 0. The
  CPU store into the GATE then signalled it in 0.012 ms. So design §8 checks 1,
  2 and 6 hold on V3D 7.1: the hold in the render list runs, the CPU store
  reaches the CLE, and the 7.1 no-op render completes.
- **Every later job in that process ended by itself after about 3 ms,** with
  status 1. `progress` therefore FAILs. `runout` prints PASS with `runout_ms=3`,
  far from the expected 15000. The check accepts that, which is a harness bug
  (see "For the planner"). The `stall-status` job had already ended (`pending=no`)
  when the stall was due, so no GPU reset happened (the session `dmesg` has no
  reset at that time), and `after-stall` saw the same early end.

Repeat and subsets (`probe-extra/`, each file ends with its exit status):

| Run | Checks | Result |
| --- | --- | --- |
| `full-2.txt` | all, `--hold-ms 5000` | identical pattern: hold PASS, cpu-release PASS `signal_ms=0.025`, then progress FAIL `held_ms=3`, runout `runout_ms=3`, stall-status and after-stall FAIL `ended_ms=3`; `reset_counter=2` (the two F3a resets of the scripted run) |
| `progress-alone.txt`, `runout-alone.txt`, `stall-alone.txt`, `hold-cpu-progress.txt` | subsets without `calibrate` | every check BLOCKED `reason=v3d-calibration-failed-too-fast`, exit 3 |
| `cal-progress.txt` | calibrate, progress | progress PASS `held_ms=3000 resets=0` |
| `cal-runout.txt` | calibrate, runout | runout PASS `runout_ms=14982 status=1 resets=0` (expected 15000) |
| `cal-stall.txt` | calibrate, stall-status, after-stall | stall-status PASS `error_ms=975 status=-125 resets=1`; after-stall PASS `signal_ms=0.014 status=1` |
| `cal-hold-progress.txt` | calibrate, hold, progress (`--hold-ms 2000`) | hold PASS `held_ms=2000`; progress FAIL `held_ms=3 status=1` |

Observed 2026-12-19:

- **Each check works when its job is the first hold job of the process.** This
  covers design §8 checks 3, 4 and 5: no reset during a 3000 ms hold, the run-out
  at 14982 ms with status 1, and `-ECANCELED` 975 ms after the stall, with one
  reset and a working job afterwards.
- **A second hold job after a released one ends at about 3 ms.** This happens
  in the probe and in `cal-hold-progress`. After a stall and its GPU reset, the
  next job held and signalled correctly (`after-stall` in `cal-stall`).
- **A subset without `calibrate` is BLOCKED** with `v3d-calibration-failed-too-fast`.
  This differs from the probe help, which lists the checks as independently
  selectable.
- **The cause was not looked into** (no code change in this item). A plausible
  reading is stale state from the released job, such as the released GATE value
  or a cached copy of it, being seen by the next job's chain; a GPU reset clears
  it (inferred, not checked). F4's two consecutive 5000 ms holds after F3a's
  reset (below) show that the early end is not every second job.

### VERDICT lines, `fences --fence-source v3d --hold-ms 5000`

From `fences.txt` (exit 1). The harness was DRM master on `/dev/dri/card1` (`vc4`):

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal FAIL signal the timeline: v3d fence of point 3 had already signalled before its release: its hold chain ran out (about 15000 ms), a limit of the source
VERDICT fence-error PASS errored fence (errno 125): frame B dropped, frame A kept on its planes
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=4 failed=1 blocked=0
```

- **F1.** `fence_hold hold_ms=5000 b_latched_in_hold=false a_released_in_hold=false
  b_dropped=false b_presented_after_signal=true`. In the trace, frame B's
  commit (sub 2) is at 272420.469 s and its latch at 272425.473 s, which is
  4.4 ms after the v3d release (`FENCE-SIGNAL ... t_ns=272425469069201`).
- **F2.** Rep 1: `signal_to_presented_ms=10.130 flip_from=vblank early=false`.
  Rep 2 stopped the scenario. Its fence (point 3) had already ended before the
  release, by the early end described under "Probe". The harness reported this
  as a source limit instead of a vc4 result. Its wording blames the 15000 ms
  run-out, but the job had in fact ended at about 3 ms (inferred from the probe
  pattern).
- **F3a.** The fence was errored by a GPU stall (`fence_error_fence point=4 errno=125
  sync_file_status=-125`). This cost one GPU reset (`Resetting GPU for hang.` at
  272427.98 s). The engine then dropped B through its readiness-failed path
  (`fence_error_readiness_failed submission=8`) and kept A. As on the T6, this run
  does not show whether vc4 by itself would scan out B behind an errored fence.
- **F3b.** All three bad `IN_FENCE_FD` cases were refused with `EINVAL` before the
  commit.
- **F4.** The v3d values of L are 2500 ms and 10000 ms. Below the 5000 ms hold,
  the engine reported a timeout and B still latched after the signal. Above it,
  there was no timeout report. Neither case had a second timeout. Both reps came
  after F3a's reset, and both held 5000 ms (`b_latched_in_hold=false`).

`check-fence-order.sh` (`fence-order.txt`, the same on the host): `FENCE-ORDER
total=5 violations=2`, exit 1. Both violations are F2 rep 2 (`submission=6`): the
latch at 272425.640 s comes before the harness's release at 272425.730 s. The
fence had already signalled by itself before that latch (the F2 FAIL above), so
vc4 latched after a signalled fence. This is not a flip ahead of an unsignalled
fence (inferred from the harness's own check of the fence status). F1 rep 1,
F2 rep 1 and both F4 reps are `ok`.

### Hold-limit run, `--hold-ms 12000`

From `fences-hold12000.txt` (exit 1). These lines are quoted as text, because the
page already holds one VERDICT line per scenario:

- **fence-hold and fence-timeout:** `BLOCKED fence source v3d cannot hold 12000 ms
  (the hold chain of a v3d job runs out and the job ends by itself (a signal, not an
  error) after 12000 ms; holds up to 10000 ms)`. This is the hold-limit BLOCKED,
  as designed, and the reason names the 10000 ms limit.
- **fence-signal:** FAIL with the same source early-end reason as above (point 2).
- **fence-error and fence-badfd:** PASS with the same reasons as above. F3a cost
  the second GPU reset (272439.63 s).
- `SUMMARY passed=2 failed=1 blocked=2`.

### VERDICT lines, `implicit --fence-source v3d --hold-ms 5000`

From `implicit-sync.txt` (exit 0):

```
VERDICT implicit-hold PASS no latch for 5000 ms with an unsignalled implicit write fence, frame A kept on its planes; B latched 10.193 ms after the signal
VERDICT implicit-override PASS frame B latched 3.040 ms after the commit with a signalled IN_FENCE_FD while the implicit write fence was unsignalled: the explicit fence overrides it
SUMMARY passed=2 failed=0 blocked=0
```

- **implicit-hold.** The v3d sync_file was imported as a write fence into both of
  frame B's dumb-buffer dma-bufs (`implicit_fence ... access=write dmabufs=2`), and
  vc4 held B for 5000 ms. This is what
  [`vc4-infence-board-kernels.md`](vc4-infence-board-kernels.md) §2 read from
  source: vc5 planes have no `prepare_fb`, so the core calls
  `drm_gem_plane_helper_prepare_fb`, which waits on `DMA_RESV_USAGE_WRITE` fences
  when there is no explicit fence.
- **implicit-override.** With a signalled explicit fence, vc4 latched B 3.040 ms
  after the commit although the implicit write fence was unsignalled. This is
  also as read from source.

### Summary (host)

`scripts/v3d-run-summary.py --probe v3d-probe.txt --fences fences.txt --implicit
implicit-sync.txt` (`summary.txt`, exit 1):

```
V3D_RUN_VERDICT FAIL probe progress FAIL held_ms=3 status=1 resets=0; probe stall-status FAIL pending=no ended_ms=3 status=1; probe after-stall FAIL pending=no ended_ms=3 status=1; F2 FAIL signal the timeline: v3d fence of point 3 had already signalled before its release: its hold chain ran out (about 15000 ms), a limit of the source
```

### Kernel log

`dmesg-session.txt` holds three v3d resets in this session, each a `Resetting
GPU for hang.` line plus a `V3D_ERR_STAT: 0x00001000` line:

| Time (s) | Cause |
| --- | --- |
| 272427.98 | F3a of `fences.txt` |
| 272439.63 | F3a of `fences-hold12000.txt` |
| 272514.41 | `cal-stall.txt` |

The probe's own `stall-status` caused none, because its job had already ended.

Other observations:

- **`dmesg-diff.txt` misses the first reset's `Resetting` line** (observed). The
  ring buffer is full, so a line count from step 1 does not mark the same place
  afterwards (inferred). The same step on the T6 page gave an empty file.
- **`environment.txt`'s "before" list** is mostly the module list of an older
  kernel warning (uptime 188874 s, about a day before this session, with a
  `vc4_atomic_check` frame). That warning is not from this session.
- **No hang-check reset happened during any hold:** `progress` reported
  `resets=0`, and there is no reset line except the three stalls above.

## KVM frames

The NanoKVM captures HDMI-A-1 at 1920x1080. Board times are monotonic seconds:
the harness's `t_ns`, and `/proc/uptime` read over ssh just before and after
each screenshot call.

**The KVM picture lagged the board** by between 8.5 s and 16.4 s in this
session. A picture of A came back from a call that started after 272550.42 s,
and B was latched at 272541.89 s. A picture of B came back from a call that
ended before 272558.28 s. Because of that lag, the frames are dated by their
content and the harness log, not by the call time (inferred from the
brackets below).

`fence-hold` run with `--hold-ms 10000 --hold-after-signal-ms 30000`
(`kvm/fence-hold-kvm1.txt`):

| Step | Board time (s) |
| --- | --- |
| frame A committed (`fence-hold-a`) | 272531.868 |
| frame B committed with the unsignalled v3d fence (`fence-hold-start`) | 272531.878 |
| v3d release, hold end | 272541.878 |
| fence signalled (`fence-hold-signalled`) | 272541.879 |
| frame B latched (`fence-hold-frame-b-shown`) | 272541.889, 10.3 ms after the signal |
| B kept until | about 272571.9, then the console was restored |

| Call bracket (uptime, s) | What the KVM showed | File | Tag |
| --- | --- | --- | --- |
| 272401.47 to 272403.90 (before the session) | the tty1 console (login banner) | not committed (the banner shows network addresses) | observed 2026-12-19 |
| 272531.89 to 272533.54, 272533.54 to 272536.14 | the tty1 console (the picture still lagging) | not committed | observed 2026-12-19 |
| 272548.21 to 272550.42 | **Frame A: red rectangle over green full screen** | `kvm/f1-held-frame-a.jpg` | observed 2026-12-19 |
| 272550.42 to 272553.96 | Frame A again | not committed (same picture) | observed 2026-12-19 |
| 272553.96 to 272558.28 | **Frame B: blue rectangle over yellow full screen** | `kvm/f1-released-frame-b.jpg` | observed 2026-12-19 |
| from 272604.78 (after the run and restore) | the tty1 console | not committed (addresses) | observed 2026-12-19 |

**Why the frame A picture shows the held fence.**

- Frame A could only be on the screen between 272531.868 s and 272541.889 s.
- Of that window, only 10.8 ms lie before B's fenced commit.
- The rest is the 10000 ms during which B's commit was pending on the
  unsignalled v3d fence.

So the frame A picture shows the display while the v3d fence was held (inferred
from the content and the log). The KVM showed the pictures in the order
console → A → B → console, which matches the log.

**What the screen showed (X-10's question on this board).**

- **While the fence was held.** A V3D 7.1 job fence was unsignalled as frame
  B's `IN_FENCE_FD`, and vc4 kept frame A, red over green, on HDMI. The harness
  log agrees: `b_latched_in_hold=false`, `a_released_in_hold=false`.
- **After the release.** The CPU store released the GPU job. Frame B, blue over
  yellow, was latched within one frame and shown.
- **After the run.** `display-guard.sh` restored the fbcon console.

Both committed frames are flat colour fields from this board's output. They
carry no text and nothing that identifies the board. Their JPEG metadata was
removed with `scripts/strip-photo-meta.py`, and `--check` reports `CLEAN`.

## Comparison with the sw_sync/vgem pages and the T6

| | 2026-12-14 (`in-fence-rpi5-2026-12-14.md`) | 2026-12-19 (this page) |
| --- | --- | --- |
| fence source | `FENCE-SOURCE none reason=vgem-not-loaded`; no sw_sync either | `FENCE-SOURCE v3d reason=opened` (V3D 7.1 job fence) |
| F1, F4, implicit-hold | BLOCKED `no fence source` | PASS; F1 held 5000 ms, 10000 ms in the KVM run |
| F2 | BLOCKED | FAIL from the source's early end (rep 1: 10.130 ms signal to flip) |
| F3a | BLOCKED | PASS through the engine's readiness gate, one GPU reset |
| F3b | PASS | PASS |
| screen during a hold | not measured | frame A on the KVM during the 10000 ms hold, B after the release |

What vc4 did with a real GPU fence: it waited on it, both as an explicit
`IN_FENCE_FD` and as an implicit write fence. It did not flip before a fence
signal, and it flipped at the next vblank (about 10 ms) after it. This is the
same as VOP2 with a panthor fence on the NanoPC-T6 (2026-12-19). It also agrees
with the reading of `vc4-infence-board-kernels.md` that the core's
`commit_tail()` wait runs before vc4's own tail (read from source there;
observed here).

## Observed vs expected

The expected lines come from [`v3d-producer-design.md`](v3d-producer-design.md)
§6, §7 and §8.

| Scenario | Expected | Observed 2026-12-19 | Tag |
| --- | --- | --- | --- |
| Source | `FENCE-SOURCE v3d reason=opened` + `V3D-SOURCE gen=71 ...` | the same, `renderD128` v3d, run-out 15000 ms | observed 2026-12-19 |
| probe | 8 checks PASS | ident, calibrate, hold, cpu-release PASS; progress, stall-status, after-stall FAIL from the second-job early end; runout PASS at 3 ms (the check does not compare); each passes as the first job | observed 2026-12-19 |
| F1 fence-hold | PASS for holds ≤ 10000 | PASS at 5000 ms and at 10000 ms; frame A on the KVM during the hold | observed 2026-12-19 |
| F2 fence-signal | PASS | FAIL at rep 2 (fence ended before its release); rep 1 10.130 ms | observed 2026-12-19 |
| F3a fence-error | `-ECANCELED` within 2500 ms, one reset | PASS, errno 125, one reset per run; B dropped by the engine | observed 2026-12-19 |
| F3b fence-badfd | PASS ×3 `errno 22` | the same | observed 2026-12-19 |
| F4 fence-timeout | PASS for holds ≤ 10000 | PASS (L=2500, L=10000) | observed 2026-12-19 |
| implicit-hold | PASS | PASS, B 10.193 ms after the signal | observed 2026-12-19 |
| implicit-override | PASS | PASS, 3.040 ms | observed 2026-12-19 |
| hold limit | above 10000 ms BLOCKED, reason naming 10000 | fence-hold and fence-timeout BLOCKED at `--hold-ms 12000`, `holds up to 10000 ms` | observed 2026-12-19 |

## Tags used

- **observed** (2026-12-19): read from the board output, the harness log or a KVM
  frame on that day.
- **read from source**: from the source pages linked above, not checked again here.
- **inferred**: reasoning from the above, marked where it is used.

## Not measured

- A full PASS of F2 and of the scripted probe: the source's second-job early end
  stops them.
- F3a: whether vc4 alone scans out B behind an errored fence (the engine dropped B
  first).
- KVM frames of F2, F3a, F3b, F4 and the implicit scenarios; the scripted 5000 ms
  hold was not photographed (the KVM lag is longer than that hold).
- The cause of the early end (harness item, not this one).
- The serial console was not leased and not needed.

## Leaving the board as found

- The work directory under `/tmp` (binary, scripts, outputs) was removed after the
  outputs were fetched. The `/tmp` listing afterwards had the same 2 entries as
  before.
- `lsmod` before and after: identical (same hash, 81 lines). No module was loaded or
  unloaded. No connector was forced, and no udev, seat or DRM configuration was
  touched.
- `pgrep -a drm-harness` after cleanup: no process.
- The display is restored to its normal state:
  - `card1-HDMI-A-1` reads `connected enabled`.
  - The KVM showed the tty1 console.
  - `getty@tty1.service` is `active`.
- `card1-Writeback-1` now reads `connected disabled`, where it read `unknown`
  before. The harness's connector query probed it (it printed `FENCE-WRITEBACK
  present (not used)`). Nothing was enabled on it.
- The board was not rebooted. It stays on its normal boot (kernel
  `6.18.50+rpt-rpi-2712`) and answers ssh.

## For the planner (not done here)

- **v3d source: second hold job ends early.** In one process, after a released
  job, the next hold job ends with status 1 about 3 ms after its submission. A
  GPU reset clears it. This stops the probe's progress, stall-status and
  after-stall, and F2. Raw files are in `probe-extra/`.
- **`v3d-probe` runout check.** It passes `runout_ms=3` against an expected 15000.
  It should compare against `runout_ms_expected`.
- **`v3d-probe --checks` without `calibrate`** BLOCKs every check with
  `v3d-calibration-failed-too-fast`.
- **F2's error wording** blames the 15000 ms run-out for an end after about 3 ms.
- **`v3d-board-run.sh` step 9** (like the panthor script) diffs `dmesg` by line
  count. With a full ring buffer this misses lines.
- **The KVM picture of this board lags** by about 8.5 to 16.4 s. A frame of a
  held fence needs a hold of about 10000 ms, the design's limit.
