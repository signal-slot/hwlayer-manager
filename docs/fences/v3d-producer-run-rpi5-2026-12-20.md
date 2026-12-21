# v3d producer fence run on Raspberry Pi 5 (BCM2712, V3D 7.1, vc4 display) with the fixed F2 judge, with KVM frames, observed 2026-12-20

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

A third board session of `drm-harness v3d-probe` and of the fence and
implicit-sync scenarios with `--fence-source v3d` on the Raspberry Pi 5, run
with a harness that contains commit `2048e55a` ("drm-harness: F2 order judge
compares like with like and names the broken pair"). This is plan #476, item
`rpi5-v3d-fixed-f2`. It repeats the steps of the 2026-12-19 rerun,
[`v3d-producer-run-rpi5-rerun-2026-12-19.md`](v3d-producer-run-rpi5-rerun-2026-12-19.md),
whose only failing row was F2 (20 of 20 samples out of order under the old
judge), and of the first run,
[`v3d-producer-run-rpi5-2026-12-19.md`](v3d-producer-run-rpi5-2026-12-19.md).
Both earlier pages and their directories are unchanged. The design is
[`v3d-producer-design.md`](v3d-producer-design.md); the kernel facts are in
[`v3d-preflight-rpi5-2026-12-19.md`](v3d-preflight-rpi5-2026-12-19.md). The
board's NanoKVM captures HDMI-A-1. Every result below was observed 2026-12-20
(board uptime counter about 24040 s to 24170 s) unless it is tagged otherwise.
This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of them.

**Short result: `V3D_RUN_VERDICT PASS`. F2 now PASSes on the board, as the
2026-12-19 re-judgement expected.** All 15 rows (8 probe checks, F1, F2, F3a,
F3b, F4, implicit-hold, implicit-override) are PASS (observed 2026-12-20).

- **F2 (`fence-signal`).** `VERDICT fence-signal PASS presented after signal
  n=20 median_ms=10.0 max_ms=10.1 violations=0`. Every one of the 20 samples
  has `early=false` and `order=ok`, so the fixed judge names no broken pair
  (observed 2026-12-20). The same check in the 12000 ms run also passed with
  `n=20 ... max_ms=10.3 violations=0` (observed 2026-12-20).
- **Did vc4 hold the commit on a real v3d job fence? Yes, again.** F1 held
  5000 ms, a 10000 ms `fence-hold` run for the KVM held 10000 ms, and
  implicit-hold held 5000 ms (observed 2026-12-20). The fenced commit of frame
  B is a page flip with `DRM_MODE_ATOMIC_NONBLOCK | PAGE_FLIP_EVENT` (read from
  source: `crates/composition-drm/src/lib.rs`, the non-modeset branch of the
  commit; only an output's first, mode-setting commit blocks).
- **Board not rebooted by this session; it had been rebooted since the
  2026-12-19 pages** (uptime about 6.7 hours at the start, `reset_counter=0` in
  the probe). Kernel unchanged.

Evidence directory:
`v3d-producer-run-rpi5-2026-12-20/`
(raw outputs, redacted with `scripts/redact-board-log.sh`; the board's work
directory is shown as `<dir>`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, `dmesg` lines matching v3d before the run (script step 1) |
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

- Commit built: `f2f5f4c5c3ced270335a3656c875bb904fade739` (tip of `main` when this item started;
  it contains `2048e55a`). Built with `scripts/cross-aarch64.sh --locked -p
  composition-drm-harness --bin drm-harness` (aarch64 musl, static), sha256
  `7bd7fd3cd85d5e75f386ec145652881414867c46c9e71fbb8a35bc1d5bd4ff45`, the same on the board after
  the copy (observed 2026-12-20).
- Kernel `6.18.50+rpt-rpi-2712` (`environment.txt`), the same kernel as on the 2026-12-19 pages.
  `card0` and `renderD128` are `v3d`, `card1` is `vc4-drm` (the display). `card1-HDMI-A-1` was
  `connected`; nothing was forced. Output: `HDMI-A-1`, 1920x1080, `refresh_mhz=60000`; frames A and
  B use planes 83 (primary) and 107 (overlay). `fence-caps.txt`: `IN_FENCE_FD yes` on all planes,
  `OUT_FENCE_PTR yes` on all CRTCs (observed 2026-12-20).
- `display-guard.sh` printed `DISPLAY-GUARD none` for every stop and restore (no display server,
  no other DRM master); `getty@tty1` stayed `active`. The harness ran as root through `sudo -n`,
  from a `mktemp -d` directory under `/tmp` (observed 2026-12-20).

Source lines (`fences.txt`; the other runs differ only in `segments` and `release_ms`):

```
FENCE-SOURCE v3d reason=opened
V3D-SOURCE gen=71 block_bytes=4096 segments=1671176 segment_us=9.0 runout_ms=15000 release_ms=1.121
```

- **Calibration.** 9.0 us per 4096-byte block on every run, run-out 15000 ms. `segments` was
  1668715 (probe), 1671176 (fences), 1666764 (implicit), 1668172 (12000 run) and 1670880 (KVM
  run), all below the 4096 block's limit of 1672998 and none refused (observed 2026-12-20).
- **Release time.** `release_ms` 1.12 to 1.16 ms, `cpu-release` / `after-stall` `signal_ms`
  1.153 / 1.154 ms, the same range as the 2026-12-19 rerun (observed 2026-12-20).

## Procedure

1. Build and copy as above: `drm-harness`, `v3d-board-run.sh`, `display-guard.sh` and
   `check-fence-order.sh` into one directory on the board.
2. Scripted run, on the board as root: `HOLD_MS=5000 DEVICE=/dev/dri/card1
   RENDER_NODE=/dev/dri/renderD128 sh v3d-board-run.sh ./drm-harness <dir>/out` (exit 0).
   Per-step status (`exit-status.txt`): `fence-caps 0`, `v3d-probe 0`, `fences 0`,
   `fences-hold12000 3`, `implicit-sync 0`, `check-fence-order 0`. A harness status is data, not a
   script failure; `fences-hold12000` exits 3 because two of its scenarios are BLOCKED by design
   (the 2026-12-19 rerun had 1 there, because F2 failed in it too).
3. KVM run: `sh ./display-guard.sh run --drm-master <dir>/out/kvm/<state> -- ./drm-harness
   fence-hold --device /dev/dri/card1 --fence-source v3d --hold-ms 10000
   --hold-after-signal-ms 30000` (exit 0, `kvm/fence-hold-kvm1.txt`); screenshots were taken
   through the NanoKVM during it. Two earlier starts of this step did not run the harness at all
   (`display-guard.sh` not executable after the copy, then a relative state-file path, which
   `display-guard.sh` refuses); neither opened the display.
4. Fetched the output, removed the work directory on the board, ran `scripts/v3d-run-summary.py`
   on the host.

No code was changed. No module was loaded and no connector, udev or seat setting was touched.

## Results

### Probe

`v3d-probe.txt` (hold 5000 ms, all checks, exit 0):

```
V3D-PROBE ident PASS gen=71 csd=1 cpu_queue=1 multisync=1 reset_counter=0
V3D-PROBE calibrate PASS block_bytes=4096 segment_us=9.0 segments=1668715 runout_ms_expected=15000
V3D-PROBE hold PASS held_ms=5000 status=0
V3D-PROBE cpu-release PASS signal_ms=1.153 status=1
V3D-PROBE progress PASS held_ms=5000 resets=0
V3D-PROBE runout PASS runout_ms=14976 expected_ms=15000 floor_ms=12000 status=1 resets=0
V3D-PROBE stall-status PASS error_ms=967 status=-125 resets=1
V3D-PROBE after-stall PASS signal_ms=1.154 status=1
```

- `runout_ms=14976`, 24 ms below the expected 15000 (2026-12-19 rerun: 14965).
- `reset_counter=0` at the start: the board had been rebooted since the 2026-12-19 session; the
  probe's own `stall-status` caused the first reset of this boot (observed 2026-12-20).

### VERDICT lines, `fences --fence-source v3d --hold-ms 5000`

From `fences.txt` (exit 0). The harness was DRM master on `/dev/dri/card1` (`vc4`):

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal PASS presented after signal n=20 median_ms=10.0 max_ms=10.1 violations=0
VERDICT fence-error PASS errored fence (errno 125): frame B dropped, frame A kept on its planes
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=5 failed=0 blocked=0
```

- **F1.** `fence_hold hold_ms=5000 b_latched_in_hold=false a_released_in_hold=false b_dropped=false
  b_presented_after_signal=true` (observed 2026-12-20).
- **F2.** 20 repetitions, each `early=false`, `flip_from=vblank`, `order=ok`;
  `signal_to_presented_ms` 9.052 to 10.145 (first 9.052, last 10.145). The fixed judge names no
  broken pair: there is none. 23 `FENCE-ORDER ... ok` lines (`fence-order.txt`, `violations=0`)
  (observed 2026-12-20). The latencies match the 2026-12-19 rerun (9.000 to 10.267 ms), so the
  change from FAIL to PASS is the judge, not the display (inferred, consistent with the
  re-judgement section of the 2026-12-19 rerun page).
- **F3a.** `errno=125 refused=false b_presented=false b_dropped=true a_released=false`: one GPU
  reset (the second in `dmesg-diff.txt`).
- **F3b.** The three bad fds are refused with EINVAL.
- **F4.** Both holds were 5000 ms: with L=2500 ms `timeout_reported=true stayed_pending=true
  b_latched_in_hold=false latched_after_signal=true`; with L=10000 ms no timeout was reported and
  B latched after the signal; no second timeout in either (observed 2026-12-20).

### Hold limit

`fences-hold12000.txt` (`--hold-ms 12000`, exit 3): the source refuses a hold above its 10000 ms
limit. F1 and F4 are BLOCKED with the reason `fence source v3d cannot hold 12000 ms (the hold
chain of a v3d job runs out and the job ends by itself (a signal, not an error) after 12000 ms;
holds up to 10000 ms)`; F2 (`n=20 median_ms=10.0 max_ms=10.3 violations=0`), F3a and F3b PASS,
`SUMMARY passed=3 failed=0 blocked=2` (observed 2026-12-20). The hold limit stays 10000 ms; this
session held at most 10000 ms (the KVM run).

### Implicit sync

`implicit-sync.txt` (exit 0, `SUMMARY passed=2 failed=0 blocked=0`), with the v3d fence as an
implicit write fence on B's buffers:

```
VERDICT implicit-hold PASS no latch for 5000 ms with an unsignalled implicit write fence, frame A kept on its planes; B latched 9.220 ms after the signal
VERDICT implicit-override PASS frame B latched 17.073 ms after the commit with a signalled IN_FENCE_FD while the implicit write fence was unsignalled: the explicit fence overrides it
```

- implicit-override latched 17.073 ms after the commit (2026-12-19 rerun: 0.923 ms). One sample
  each; a difference of about one frame period (16.7 ms at 60 Hz) fits a commit that missed one
  vblank (inferred, not investigated). The verdict is the same.

### Run verdict

`summary.txt` (`scripts/v3d-run-summary.py`):

```
V3D_RUN_VERDICT PASS v3d source, 8 probe checks and 7 scenarios PASS
```

### Kernel log

`dmesg-diff.txt` shows three v3d resets, each a `Resetting GPU for hang.` line followed by
`V3D_ERR_STAT: 0x00001000`: the probe's `stall-status` (board uptime counter 24068 s), F3a in the
5000 ms run (24077 s) and F3a in the 12000 ms run (24091 s) (observed 2026-12-20). Unlike the
2026-12-19 rerun, the first `Resetting GPU for hang.` line is in the diff this time; the script's
line-count comparison (step 9) did not lose it here. The KVM run caused no reset: its job was
released normally (`fence_cleanup signalled_to=1 result=ok`).

### KVM frames

`kvm/fence-hold-kvm1.txt`: `VERDICT fence-hold PASS no latch for 10000 ms, frame A kept on its
planes`, exit 0, `fence_hold hold_ms=10000 b_latched_in_hold=false a_released_in_hold=false
b_dropped=false b_presented_after_signal=true`. Frame A was committed at board time 24121.565 s,
the hold started at 24121.579 s, B's fence was released at 24131.579 s and B was shown 8.6 ms
later (24131.588 s) (observed 2026-12-20).

- `kvm/f1-held-frame-a.jpg`: frame A, red rectangle over green, 1920x1080 (observed 2026-12-20).
  The screenshot was taken between two ssh reads of the board's uptime, 24126.6 s and 24130.9 s,
  so before the release at 24131.6 s. The screenshot before it, at about 24126 s, still showed
  the text console. Because the frame is A, not the console, it shows the screen after A's commit
  and before the release, whatever the capture lag (inferred from the order of the calls). This is
  a tighter statement than the 2026-12-19 rerun could make.
- `kvm/f1-released-frame-b.jpg`: frame B, blue rectangle over yellow, taken between board
  uptime 24142.6 s and 24147.4 s, 11 to 16 s after the release (observed 2026-12-20).
- **Capture lag.** The screenshot taken just before frame B's, at board time 24142.6 s or later,
  still showed frame A, more than 11 s after B was shown on the board; after the harness ended
  (24161.6 s) the KVM still showed frame B for a while before the console came back. The
  NanoKVM lags the display by about 10 s or more in this session (observed 2026-12-20). The
  harness log, not the picture, is the evidence of when B latched.
- No screenshot of the text console is kept here: it shows the board's network address.

## Comparison with the 2026-12-19 pages

| | First run 2026-12-19 | Rerun 2026-12-19 | This page 2026-12-20 |
| --- | --- | --- | --- |
| harness | before `a13b71ca` | `0263ecd7` (has `a13b71ca`) | `f2f5f4c5` (has `a13b71ca` and `2048e55a`) |
| `V3D_RUN_VERDICT` | FAIL | FAIL (F2 only) | PASS |
| `progress` | FAIL `held_ms=3` | PASS `held_ms=5000` | PASS `held_ms=5000` |
| `runout` | PASS with `runout_ms=3` | PASS `runout_ms=14965` | PASS `runout_ms=14976` |
| `stall-status`, `after-stall` | FAIL | PASS (`error_ms=989`) | PASS (`error_ms=967`) |
| F2 | FAIL "already signalled" | FAIL "20 of 20 samples out of order" (old judge) | PASS `n=20 median_ms=10.0 max_ms=10.1 violations=0` |
| F2 `signal_to_presented_ms` | not comparable (early end) | 9.000 to 10.267 | 9.052 to 10.145 |
| F1, F3a, F3b, F4 | F1 PASS | PASS | PASS |
| implicit-hold / implicit-override | see that page | PASS / PASS (override 0.923 ms) | PASS / PASS (override 17.073 ms) |
| KVM frame A | shown | shown, timing not provable from the picture | shown, taken before the release (inferred from the call order) |
| kernel | `6.18.50+rpt-rpi-2712` | `6.18.50+rpt-rpi-2712` | `6.18.50+rpt-rpi-2712` |

## What this says about Q2 and Q4 (for the docs item, not edited here)

- **Q2, are `NONBLOCK` in-fences honoured on vc4?** Yes on this board with a real GPU producer:
  the fenced commit of frame B is nonblocking (read from source) and vc4 did not latch it for 5000
  ms (F1), 10000 ms (KVM run) or under an implicit write fence (implicit-hold), and latched it
  after the signal (observed 2026-12-20, as on 2026-12-19).
- **Q2, flip-event time against the fence signal.** The flip came 9.05 to 10.15 ms after the v3d
  fence signalled (median 10.0 ms, n=20), never before it, with `flip_from=vblank` (observed
  2026-12-20); about 0.5 to 0.6 of a 16.7 ms frame. What sets the 9 to 10 ms (vblank phase, vc4
  commit work) is not measured.
- **Q4, hold time against a latch timeout.** A latch timeout shorter than the hold (L=2500 ms,
  hold 5000 ms) was reported as a timeout while vc4 was correctly holding the commit on its
  in-fence, and the commit still latched after the signal; a longer one (L=10000 ms) was not
  (observed 2026-12-20, F4). So on vc4 a `LatchTimeout` can fire for a frame that only waits on
  its acquire fence (inferred from F4; the harness timeout is the engine's latch timeout). The
  readiness timeout (`set_readiness_timeout`) was not exercised: how it compares with the hold is
  not measured. Whether to suspend the latch timeout is a policy question this run does not decide.

## For the planner

- No harness or script bug was found that needs a code change. The `display-guard.sh run` state
  file must be an absolute path under `/tmp` (its documented rule; the procedure of the earlier
  page did not show the path).
- Still not done on this board: a back-to-back repeat of the probe, the `--ignored`
  composition-fd test, and a readiness-timeout run.
- No M1 to M3 claim.

## End state (ssh check, 2026-12-20)

This check was taken by a **later session** on 2026-12-20 (board `date -u`:
`Sun 20 Dec 22:34:30 UTC 2026`), after the run above and after its cleanup; it is not the run's
own closing check. The session was read-only: no reboot, no package, no boot-config or display
change, and the `display-guard.sh` copy used for it was removed from the board's `/tmp` again.

Over ssh (observed 2026-12-20), verbatim:

```
$ uname -r
6.18.50+rpt-rpi-2712
$ uptime
 07:34:10 up  9:45,  1 user,  load average: 0.05, 0.02, 0.00
$ cat /proc/sys/kernel/random/boot_id
c8112521-c672-4b39-801d-0ddce62afe21
$ systemctl is-system-running
running
```

- **Kernel.** `6.18.50+rpt-rpi-2712`, the same kernel as recorded on this page and on the
  2026-12-19 pages (observed 2026-12-20).
- **No reboot since the run (inferred from the two uptime readings).** This check found the board
  up 9:45, against about 6.7 hours (uptime counter 24040 to 24170 s) during the run: the counter
  has only grown between the run and this check. The boot id above belongs to this boot.
- **System state.** `systemctl is-system-running` is `running`; default target
  `multi-user.target`, `getty@tty1.service` `active`, and no display-manager, compositor or kiosk
  unit enabled (observed 2026-12-20), as before the run.
- **No DRM master held.** `fuser` on `/dev/dri/card0`, `/dev/dri/card1` and
  `/dev/dri/renderD128` found no process holding any of them, and `pgrep` found no `drm-harness`
  process (observed 2026-12-20).
- **Display-guard verdict.** This repository's `scripts/display-guard.sh`, copied to the board's
  `/tmp` for the check, printed nothing for `detect` and exited 0: no active display unit. This is
  the same state the run's stop and restore steps reported as `DISPLAY-GUARD none` (observed
  2026-12-20). The board is left as found.
