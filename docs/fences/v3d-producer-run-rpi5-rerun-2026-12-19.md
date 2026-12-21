# v3d producer fence rerun on Raspberry Pi 5 (BCM2712, V3D 7.1, vc4 display) after the second-job and calibration fixes, with KVM frames, observed 2026-12-19

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

A second board session of `drm-harness v3d-probe` and of the fence and
implicit-sync scenarios with `--fence-source v3d` on the Raspberry Pi 5, run
after the item `v3d-second-job-fix` (commit `a13b71ca`, "release returns from
every sub-list; strict runout check") and `v3d-calibration-fix` (which added no
code) landed. This is plan #469, item `rpi5-v3d-rerun`. It repeats the first
run, [`v3d-producer-run-rpi5-2026-12-19.md`](v3d-producer-run-rpi5-2026-12-19.md)
(earlier page, not changed), which ended with the second hold job of a process
ending by itself after about 3 ms. The design is
[`v3d-producer-design.md`](v3d-producer-design.md); the kernel facts are in
[`v3d-preflight-rpi5-2026-12-19.md`](v3d-preflight-rpi5-2026-12-19.md). The board's
NanoKVM captures HDMI-A-1. Every result below was observed 2026-12-19 (board
uptime counter about 297530 s to 297615 s) unless it is tagged otherwise.
This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of them.

**Short result: `V3D_RUN_VERDICT FAIL`, because F2 FAILs. The v3d source itself
now works.** The probe passes all 8 checks in one process, and vc4 again
honoured a real GPU producer fence.

- **Fixed since the earlier page.** Every probe check passes in a single process.
  `progress` held 5000 ms (earlier page: 3 ms). `runout` is `runout_ms=14965`
  against `expected_ms=15000` (earlier page: 3). `stall-status` returned -125
  after 989 ms with one reset, and `after-stall` passed. F2 is no longer
  "already signalled": the harness no longer says the fence ended early, and
  every F2 sample has `early=false`. A second and third hold job in the same
  process (F2's 20 repetitions, F3a, F4's two holds) all held; none ended after
  about 3 ms.
- **Still failing: F2 (`fence-signal`).** `VERDICT fence-signal FAIL 20 of 20
  samples out of order (signal <= latched <= presented <= released), first #1`.
  The signal came first every time (`early=false`) and the flip followed it by
  9.0 to 10.3 ms (`flip_from=vblank`). The verdict line does not say which pair
  of the four timestamps is out of order. The Pi 4 rerun reports the same F2
  FAIL on a source that signals correctly (see "For the planner"). This page does
  not isolate it, and does not work around it. The earlier page had F2 FAIL for a
  different reason (the early end).
- **Did vc4 hold the commit on a real v3d job fence? Yes, on this board.**
  First seen 2026-12-19 on the earlier page (F1 5000 ms and a 10000 ms KVM
  run). Seen again 2026-12-19 on this page: F1 held 5000 ms, a 10000 ms
  `fence-hold` run for the KVM, and implicit-hold 5000 ms. Before 2026-12-19 no
  fence could be held in front of vc4 on this board: on 2026-12-14
  ([`in-fence-rpi5-2026-12-14.md`](in-fence-rpi5-2026-12-14.md)) every
  fence-holding scenario was BLOCKED, because the kernel has neither vgem nor
  sw_sync.

Evidence directory:
`v3d-producer-run-rpi5-rerun-2026-12-19/`
(raw outputs, redacted with `scripts/redact-board-log.sh`; the board's work
directory is not shown).

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, `dmesg` lines matching v3d before the run (script step 1; the lines are an older kernel warning's module list) |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` |
| `v3d-probe.txt` | `drm-harness v3d-probe --render-node /dev/dri/renderD128 --hold-ms 5000` (script step 3) |
| `fences.txt`, `fences-trace.txt` | `fences --fence-source v3d --hold-ms 5000 --trace ...` |
| `fences-hold12000.txt` | `fences ... --hold-ms 12000` (the hold-limit run) |
| `implicit-sync.txt` | `implicit ... --fence-source v3d --hold-ms 5000` |
| `dmesg-diff.txt` | script step 9: v3d lines new since step 1 |
| `fence-order.txt` | `check-fence-order.sh` on the board (by the script): 23 lines, all `ok` |
| `summary.txt` | `scripts/v3d-run-summary.py --probe --fences --implicit` on the host |
| `exit-status.txt` | the script's per-step status |
| `kvm/` | the two KVM frames (`f1-held-frame-a.jpg`, `f1-released-frame-b.jpg`) and the log of the `fence-hold` run made for them |

## Build and board

- Commit built: `0263ecd7089e3fb16897fb8d01b87e695c164ed4` (tip of `main` when this item started; it
  contains `a13b71ca`). Built with `scripts/cross-aarch64.sh --locked -p
  composition-drm-harness --bin drm-harness` (aarch64 musl, static), sha256
  `72b32e7aa2685f5e3f755fe2f5c265beb4bddaab2b0d7a3827c4acb3697fffb6`, the same on the board after the copy.
- Kernel `6.18.50+rpt-rpi-2712` (`environment.txt`), up about 3.4 days, not rebooted. `card0`
  and `renderD128` are `v3d`, `card1` is `vc4-drm` (the display). `card1-HDMI-A-1` was
  `connected`; nothing was forced. Output: `HDMI-A-1`, 1920x1080, `refresh_mhz=60000`; frames A and B
  use planes 83 (primary) and 107 (overlay). `fence-caps.txt`: `IN_FENCE_FD yes` on all planes,
  `OUT_FENCE_PTR yes` on all CRTCs.
- `display-guard.sh` printed `DISPLAY-GUARD none` for every stop and restore (no display
  server, no other DRM master); `getty@tty1` stayed `active`. The harness ran as root through
  `sudo -n`, from a `mktemp -d` directory under `/tmp`.

Source lines (`fences.txt`; the other runs differ only in `segments` and `release_ms`):

```
FENCE-SOURCE v3d reason=opened
V3D-SOURCE gen=71 block_bytes=4096 segments=1670994 segment_us=9.0 runout_ms=15000 release_ms=1.138
```

- **Calibration.** 9.0 us per 4096-byte block on every run, run-out 15000 ms. `segments` varied
  between runs (probe 1667474, fences 1670994, implicit 1668900, 12000 run 1665004, KVM run
  1671644), all below the 4096 block's limit of 1672998 and none refused. The block size stayed 4096.
- **New measurement, release time.** `release_ms` is 1.13 to 1.15 ms and `cpu-release` /
  `after-stall` `signal_ms` is 1.153 / 1.156 ms. The earlier page had 0.011 to 0.015 ms.
  This is the effect of the release now reaching every sub-list of the chain.

## Procedure

1. Build and copy as above: `drm-harness`, `v3d-board-run.sh`, `display-guard.sh` and
   `check-fence-order.sh` into one directory on the board.
2. Scripted run, on the board as root: `HOLD_MS=5000 DEVICE=/dev/dri/card1
   RENDER_NODE=/dev/dri/renderD128 sh v3d-board-run.sh ./drm-harness <dir>/out`. Per-step status
   (`exit-status.txt`): `fence-caps 0`, `v3d-probe 0`, `fences 1`, `fences-hold12000 1`,
   `implicit-sync 0`, `check-fence-order 0`. A harness status is data, not a script failure.
3. KVM run: `./display-guard.sh run --drm-master <state> -- ./drm-harness fence-hold --device
   /dev/dri/card1 --fence-source v3d --hold-ms 10000 --hold-after-signal-ms 30000` (exit 0,
   `kvm/fence-hold-kvm1.txt`); screenshots were taken through the NanoKVM during it.
4. Fetched the output, removed the work directory on the board (as root, the files were root's),
   ran `scripts/v3d-run-summary.py` on the host.

No code was changed. No module was loaded and no connector, udev or seat setting was touched.

## Results

### Probe

`v3d-probe.txt` (hold 5000 ms, all checks, exit 0):

```
V3D-PROBE ident PASS gen=71 csd=1 cpu_queue=1 multisync=1 reset_counter=3
V3D-PROBE calibrate PASS block_bytes=4096 segment_us=9.0 segments=1667474 runout_ms_expected=15000
V3D-PROBE hold PASS held_ms=5000 status=0
V3D-PROBE cpu-release PASS signal_ms=1.153 status=1
V3D-PROBE progress PASS held_ms=5000 resets=0
V3D-PROBE runout PASS runout_ms=14965 expected_ms=15000 floor_ms=12000 status=1 resets=0
V3D-PROBE stall-status PASS error_ms=989 status=-125 resets=1
V3D-PROBE after-stall PASS signal_ms=1.156 status=1
```

- `runout_ms=14965` is 35 ms below the expected 15000 and above the 12000 floor.
  The earlier page had `runout_ms=3` passing; the check now rejects that.
- `reset_counter=3` at the start is the count left by the earlier session's resets (the board was
  not rebooted); the probe's own `stall-status` caused one more.
- The probe was run once in the script; no repeat or pause test was made (not needed: no early end
  occurred).

### VERDICT lines, `fences --fence-source v3d --hold-ms 5000`

From `fences.txt` (exit 1). The harness was DRM master on `/dev/dri/card1` (`vc4`):

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal FAIL 20 of 20 samples out of order (signal <= latched <= presented <= released), first #1
VERDICT fence-error PASS errored fence (errno 125): frame B dropped, frame A kept on its planes
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=4 failed=1 blocked=0
```

- **F1.** `fence_hold hold_ms=5000 b_latched_in_hold=false a_released_in_hold=false b_dropped=false
  b_presented_after_signal=true`.
- **F2.** 20 repetitions, each `early=false`, `signal_to_presented_ms` 9.000 to 10.267 (first 9.000,
  last 10.129), `flip_from=vblank`. 23 `FENCE-ORDER ... ok` lines from `check-fence-order.sh`
  (`fence-order.txt`), so the trace order of the fence signal and the commit is correct. The F2
  FAIL is the harness's four-way timestamp rule, whose failing pair is not printed. Not investigated here.
- **F3a.** `errno=125 refused=false b_presented=false b_dropped=true a_released=false`: one GPU
  reset (the second in `dmesg-diff.txt`).
- **F3b.** The three bad fds are refused with EINVAL (the harness's usual test-only and engine paths).
- **F4.** Both holds were 5000 ms: with L=2500 ms the commit timed out and B latched after the
  signal; with L=10000 ms B latched after the signal with no timeout, and no second timeout.

### Hold limit

`fences-hold12000.txt` (`--hold-ms 12000`, exit 1): the source refuses a hold above its 10000 ms
limit. The hold scenarios F1 and F4 are BLOCKED with the reason `fence source v3d cannot hold 12000
ms (the hold chain of a v3d job runs out and the job ends by itself (a signal, not an error) after
12000 ms; holds up to 10000 ms)`; F2, F3a and F3b ran as before (F2 FAIL as above, F3a and F3b
PASS). Same as the earlier page. The hold limit stays 10000 ms; this run held at most 10000 ms
(the KVM run).

### Implicit sync

`implicit-sync.txt` (exit 0, `SUMMARY passed=2 failed=0 blocked=0`), with the v3d fence as an
implicit write fence on B's buffers:

```
VERDICT implicit-hold PASS no latch for 5000 ms with an unsignalled implicit write fence, frame A kept on its planes; B latched 9.038 ms after the signal
VERDICT implicit-override PASS frame B latched 0.923 ms after the commit with a signalled IN_FENCE_FD while the implicit write fence was unsignalled: the explicit fence overrides it
```

### Run verdict

`summary.txt` (`scripts/v3d-run-summary.py`):

```
V3D_RUN_VERDICT FAIL F2 FAIL 20 of 20 samples out of order (signal <= latched <= presented <= released), first #1
```

Of the 15 rows (8 probe checks, F1, F2, F3a, F3b, F4, implicit-hold, implicit-override), 14 are
PASS and F2 is FAIL.

### Kernel log

`dmesg-diff.txt` shows three v3d resets, each with `V3D_ERR_STAT: 0x00001000`: the probe's
`stall-status` (board uptime counter 297537 s), F3a in the 5000 ms run (297546 s) and F3a in the 12000 ms run
(297560 s). The diff does not show the first `Resetting GPU for hang.` line (a known limit of script
step 9, which compares by line count; the `ERR_STAT` line of that reset is there). The KVM run caused no
reset: the job released normally. `environment.txt` carries older kernel-warning lines from before this
session; they are not from it.

### KVM frames

`kvm/fence-hold-kvm1.txt`: `VERDICT fence-hold PASS no latch for 10000 ms, frame A kept on its
planes`, exit 0, `fence_cleanup signalled_to=1 result=ok`. Frame A was committed at board time
297574.228 s, B's fence was released at 297584.241 s, B latched 8.6 ms later (297584.250 s).

- `kvm/f1-held-frame-a.jpg`: frame A, red rectangle over green, 1920x1080. **Caution on timing.**
  The KVM capture lags the display by several seconds: a screenshot taken at the start of the run
  still showed the console, and the frame A screenshots came a few seconds late too. The
  screenshot of frame A was taken after the run had started; I cannot show from the picture alone that
  it was taken before the release at 297584 s. The harness log is the evidence of the hold
  (`b_latched_in_hold=false`, no latch for 10000 ms); the picture shows that A was on screen.
  Three screenshots in a row showed A after the log had already reported B's latch, which is the lag.
- `kvm/f1-released-frame-b.jpg`: frame B, blue rectangle over yellow, taken after the release
  (board time about 297599 s, 15 s after the release).

## Differences from the earlier page

| | Earlier page (first run) | This page |
| --- | --- | --- |
| `progress` | FAIL `held_ms=3` | PASS `held_ms=5000` |
| `runout` | PASS with `runout_ms=3` | PASS `runout_ms=14965 expected_ms=15000 floor_ms=12000` |
| `stall-status`, `after-stall` | FAIL (`ended_ms=3`, no reset) | PASS (`status=-125`, one reset; `signal_ms=1.156`) |
| F2 | FAIL "already signalled" | FAIL "out of order" (signal first, `early=false`) |
| `release_ms`, `cpu-release` `signal_ms` | 0.011 to 0.015 ms | 1.13 to 1.16 ms |
| subsets of probe checks | not run here | not run here |

## For the planner

- **F2 on the Pi 5 now fails on the timestamp order.** The earlier page's F2 failed for another reason (the early end).
  The Pi 4 rerun reports the same F2 text. The suspect is the `presented <= a_released` part of
  `fence_judge.rs`/`fences.rs` against vblank flip time and buffer-release time on vc4. The verdict line
  should print the failing pair. Needs its own item.
- The earlier note stays open: `v3d-board-run.sh` step 9 compares `dmesg` by line count.
- Not done here: a back-to-back repeat of the probe, the `--ignored` composition-fd test on the
  board, and a pause test; none was needed because the early end did not appear.

## F2 re-judged (2026-12-19)

Tag: **read from source** (the judge change in commit `2048e55a`) and **inferred**
(what vc4 stamps). This is a judgement of the committed traces again, not a new
board run. The raw files and the original `V3D_RUN_VERDICT FAIL F2 ...` line above are
unchanged.

- **What the fix changed.** The old judge checked `signal <= latched <= presented <=
  released`, with `latched` and `presented` both the kernel page-flip timestamp and
  `released` the host time when A's Released event was drained. The new
  `order_break()` compares the flip only with the signal, and compares host times
  with host times (`signal <= presented`, `presented <= released`). A flip before
  the signal, B seen before the signal, or A released before B was seen still fail.
  The latency numbers do not change.
- **Cause (read from source, inferred for vc4).** The judge mixed what two times
  mean: a kernel flip timestamp and a host release time. vc4 reports the end of the
  vertical blank, which on 1080p60 is about 0.65 ms (45 of 1125 lines) after the
  event reached the host. That is inferred from the commit's reading of the traces,
  not measured again here.
- **Result under the new rule.** 0 of 20 samples out of order, by the counts in the
  `f2-order-judge` handoff and commit; the old rule reproduces 20 of 20. This page
  did not rerun the fixed harness on the host; the counts are taken from that
  handoff, and the method (signal time plus `signal_to_presented_ms`, then the
  `latched sub=` line and the two `released` lines after it) is the handoff's.
- **Status of the original FAIL.** Superseded: it was a judging error, not display
  behaviour. A board run with the fixed harness is expected to give F2 PASS; none
  was done. The latency and the 14 other PASS rows stand as recorded.
- No M1 to M3 claim.
