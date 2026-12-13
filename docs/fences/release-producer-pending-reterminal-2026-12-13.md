# Pending release-fence producer run on the reTerminal (CM4, BCM2711, vc4), observed 2026-12-13

Run of the external-producer release-fence path (X-10 item (4)) on one board: `drm-harness --producers external` sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`, and the producer waits for it to become readable before it draws into that buffer again. All figures below are observed 2026-12-13. This is portability evidence only: it claims nothing about M1, M2 or M3.

Plan #430, item `board-reterminal`. Matches the plain run of `release-producer-reterminal-2026-12-13`, which saw 1198 of 1198 fences already signalled on receipt. Here the same command is run with `--early-release`, and a plain run of the same binary is kept as a baseline.

Evidence directory: [`release-producer-pending-reterminal-2026-12-13/`](release-producer-pending-reterminal-2026-12-13/).

## What was run

Built on the host with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at commit `a6d64663c406` (tip of `main`), static aarch64 binary, sha256 `e873496dbe22b78bc6ae97740188a4175567e63d0c1bfc4a9f84dd63a4062359`. The binary and the two scripts were copied into one `mktemp -d` work directory under `/tmp` on the board (`<work-dir>`), made executable, and run there by the lease user without sudo. Observed 2026-12-13 (board `date -u` 08:04Z to 08:05Z):

```sh
./drm-harness fence-caps --device /dev/dri/card0
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --early-release --device /dev/dri/card0 rotate --frames 600 --buffers 3
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out-baseline -- \
  --producers external --device /dev/dri/card0 rotate --frames 600 --buffers 3
```


`--early-release` sends `Released` with its release fence right after the replacing commit returns, before the latch, so the producer may have to wait on a fence that has not signalled yet.

- Exit codes, observed 2026-12-13: `fence-caps` 0; the early-release wrapper 0 and its harness 0 (`out/exit-status.txt`); the baseline wrapper 0 and its harness 0 (`out-baseline/exit-status.txt`). `release-producer-summary.py` on the host exited 0 for both runs.
- Binary size 1892232 bytes, observed 2026-12-13.
- The work directory was removed afterwards and no `drm-harness` process was left, observed 2026-12-13.

## Environment

| Item | Value |
| --- | --- |
| Board | Raspberry Pi Compute Module 4 in a Seeed reTerminal (BCM2711, vc4), observed 2026-12-13 |
| Kernel version | `6.12.47+rpt-rpi-v8`, observed 2026-12-13 |
| DRM driver | `vc4` on `card0` (`card1` is `v3d`), observed 2026-12-13 |
| Card and output | `card0`, `HDMI-A-1` (id 102, 1920x1080, 60 Hz) selected by the harness; the DSI panel `DSI-1` was listed and not selected, observed 2026-12-13 |
| `fence-caps` | `OUT_FENCE_PTR yes` on all six CRTCs including 102 (`fence-caps-card0.txt`, exit 0), observed 2026-12-13 |
| Display stack | stopped and restored with `scripts/display-guard.sh`; both wrapper runs printed `DISPLAY-GUARD none` at stop and at restore (no display unit active, so none was stopped); `systemctl is-active` for display-manager, lightdm, gdm, weston and cage was `inactive` for all five before and after (`units-after.txt`), observed 2026-12-13 |

## Observed figures

Counts from the run summary, observed 2026-12-13.

| Figure | Value | Observed |
| --- | --- | --- |
| `releases_passed_on` | `1204` | observed 2026-12-13 |
| `release_fences_passed_on` | `1198` | observed 2026-12-13 |
| `fences_received` | `1198` | observed 2026-12-13 |
| `received_signalled_on_receipt` | `0` | observed 2026-12-13 |
| `waits` | `1198` | observed 2026-12-13 |
| `waits_signalled` | `1198` | observed 2026-12-13 |
| `waits_unsignalled` | `0` | observed 2026-12-13 |
| `wait_us_max` | `14343` | observed 2026-12-13 |
| `wait_us_median` | `12273` | observed 2026-12-13 |
| `unwaited` | `0` | observed 2026-12-13 |
| `orphan_waits` | `0` | observed 2026-12-13 |
| `release_fence_error` | `0` | observed 2026-12-13 |
| `double_fence` | `0` | observed 2026-12-13 |
| `double_release` | `0` | observed 2026-12-13 |
| `producer_refused` | `0` | observed 2026-12-13 |
| `problems` | `0` | observed 2026-12-13 |
| `scenario_verdicts` | `rotate:PASS` | observed 2026-12-13 |
| `received_pending_on_receipt` | `1198` | observed 2026-12-13 |
| `waits_on_pending` | `1198` | observed 2026-12-13 |
| `pending_wait_us_max` | `14343` | observed 2026-12-13 |
| `pending_wait_us_median` | `12273` | observed 2026-12-13 |
| `early_release` | `on` | observed 2026-12-13 |
| `early_releases` | `1198` | observed 2026-12-13 |

Producer lines (observed 2026-12-13): 1198 `release_fence` records, all `signalled_on_receipt=no` (`signalled_on_receipt_no=1198`), and 1198 `release_fence_wait` records, all `signalled=yes was_pending=yes` (`out/pending-counts.txt`). No wait ran to its limit. The harness line `producers ... early_releases=1198 early_release=on returned_unshown=6` shows every release was early; the 6 returned at the end carry no fence. `wait_us` is about one refresh period (median 12273 µs, max 14343 µs at 60 Hz, observed 2026-12-13). `rotate` passed in both runs: `600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks`, `latch_timeouts=0`.

Baseline without `--early-release` (`out-baseline/`, `summary-baseline.txt`, observed 2026-12-13): `received_signalled_on_receipt=1198`, `received_pending_on_receipt=0`, `waits=1194`, `unwaited=4`, `wait_us_median=6`, `wait_us_max=31`, `early_releases=0`, verdict `PASS 1198 fences sent and received, 1194 waited signalled, 4 unwaited`. This repeats the 2026-12-13 observation that without the option the fence is already signalled when it arrives.

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=0 waits=1198 waits_signalled=1198 waits_unsignalled=0 wait_us_max=14343 wait_us_median=12273 unwaited=0 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS received_pending_on_receipt=1198 waits_on_pending=1198 pending_wait_us_max=14343 pending_wait_us_median=12273 early_release=on early_releases=1198
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1198 waited signalled, 0 unwaited
```

## pending-counts.txt

`out/pending-counts.txt`, observed 2026-12-13:

```
release_fences_received=1198
signalled_on_receipt_no=1198
waits=1198
waits_was_pending_yes=1198
pending_wait_us_max=14343
```

## Verdict

**PASS**, observed 2026-12-13 (the `RELEASE_PRODUCER_VERDICT` line is quoted above). All 1198 release fences reached the producers still unsignalled, and every producer waited on each before redrawing; no wait was left unsignalled, no buffer got two fences or two releases. Without `--early-release` the same binary saw 0 pending on receipt (baseline above).

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run, one kernel; nothing about other boards, other kernels or other frame counts.
- Not measured: latency under load, picture on screen (no camera or KVM), any output other than the one used.
- - The producer did block on a fence that was still pending on receipt: 1198 of 1198, observed 2026-12-13. That exercises the producer's blocking wait; it says nothing about how soon the fence would signal under any other timing.
- With `--early-release` the producer is told of the release before the flip. If a commit were dropped after an early release, the producer would have been told early; this run dropped none (`dropped=0`). Not observed.
- Not measured: the order inside the kernel of fence signal and page flip.

## Raw files

Directory [`release-producer-pending-reterminal-2026-12-13/`](release-producer-pending-reterminal-2026-12-13/):

| File | What |
| --- | --- |
| `fence-caps-card0.txt` | `drm-harness fence-caps --device /dev/dri/card0`, exit code last line |
| `board-run-wrapper.txt`, `board-run-wrapper-baseline.txt` | the wrapper's own lines (`DISPLAY-GUARD`) and exit code, early-release run and baseline |
| `out/run-output.txt`, `out/exit-status.txt`, `out/pending-counts.txt` | the early-release run's harness output, exit status and pending counts |
| `out/environment.txt`, `out/fence-caps.txt`, `out/dmesg.txt` (empty), `out/board-tmp-before.txt`, `out/board-tmp-after.txt` | environment, wrapper `fence-caps`, new kernel messages (none), `/tmp` listings |
| `out-baseline/` | the same files for the baseline run without `--early-release` |
| `summary.txt`, `summary-baseline.txt` | `scripts/release-producer-summary.py` output (host) for the two runs |
| `units-after.txt`, `date.txt` | display unit states after the runs; board `date -u` |
