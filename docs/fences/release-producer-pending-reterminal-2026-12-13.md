# Pending release-fence producer run on the reTerminal (CM4, BCM2711, vc4), observed 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Run of the external-producer release-fence path (X-10 item (4)) on one board: `drm-harness --producers external` sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`, and the producer waits for it to become readable before it draws into that buffer again. All figures below are observed 2026-12-13. This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-pending-reterminal-2026-12-13/`.

## What was run

Command on the board, observed 2026-12-13 (`<work-dir>` is the board's `mktemp -d` directory under /tmp, removed afterwards):

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --early-release --device /dev/dri/card0 rotate --frames 600 --buffers 3
```

The same line without `--early-release` was run afterwards into `./out-baseline` (summary `summary-baseline.txt`).

`--early-release` sends `Released` with its release fence right after the replacing commit returns, before the latch, so the producer may have to wait on a fence that has not signalled yet.

- Exit code: 0 for both runs (wrapper and `out/exit-status.txt`), observed 2026-12-13
- Commit: 77becf3b, built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (1892232 bytes), observed 2026-12-13

## Environment

| Item | Value |
| --- | --- |
| Board | Seeed reTerminal (Raspberry Pi CM4, BCM2711, vc4) |
| Kernel version | 6.12.47+rpt-rpi-v8, observed 2026-12-13 |
| DRM driver | vc4, observed 2026-12-13 |
| Card and output | `/dev/dri/card0`, `HDMI-A-1` (id 102, 1920x1080, 60 Hz) selected by the harness; DSI-1 listed, not selected, observed 2026-12-13 |
| `fence-caps` | `OUT_FENCE_PTR` yes on the CRTC used, observed 2026-12-13 |
| Display stack | stopped and restored with `scripts/display-guard.sh`; both guard lines were `DISPLAY-GUARD none` (no display unit active), observed 2026-12-13 |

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
| `wait_us_max` | `14101` | observed 2026-12-13 |
| `wait_us_median` | `12195` | observed 2026-12-13 |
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
| `pending_wait_us_max` | `14101` | observed 2026-12-13 |
| `pending_wait_us_median` | `12195` | observed 2026-12-13 |
| `early_release` | `on` | observed 2026-12-13 |
| `early_releases` | `1198` | observed 2026-12-13 |

Producer lines: 1198 `release_fence` and 1198 `release_fence_wait` in `out/run-output.txt`; every fence was unsignalled on receipt (`signalled_on_receipt_no=1198`, `waits_was_pending_yes=1198`) and every wait ended signalled, none ran to a limit, observed 2026-12-13. `received_pending_on_receipt` was 1198 of 1198, so here the producer did wait on pending fences.

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=0 waits=1198 waits_signalled=1198 waits_unsignalled=0 wait_us_max=14101 wait_us_median=12195 unwaited=0 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS received_pending_on_receipt=1198 waits_on_pending=1198 pending_wait_us_max=14101 pending_wait_us_median=12195 early_release=on early_releases=1198
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1198 waited signalled, 0 unwaited
```

## Verdict

From the summary, observed 2026-12-13:

The verdict line in the block above is PASS: 1198 fences sent and received, 1198 waited signalled, 0 unwaited.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run, one kernel; nothing about other boards, other kernels or other frame counts.
- Not measured: latency under load, picture on screen (no camera or KVM), any output other than the one used.
- Not measured: the order inside the kernel of fence signal and page flip.
- Not measured: the picture on screen (nothing captures the panel), the DSI panel as the driven output.

## Baseline (without `--early-release`)

Same session, same line without `--early-release`, observed 2026-12-13 (`summary-baseline.txt`, exit 0): `fences_received=1198`, `received_signalled_on_receipt=1198`, `received_pending_on_receipt=0`, `waits=1194`, `waits_on_pending=0`, `pending_wait_us_max=none` (not measured, no pending wait), `wait_us_max=51`, `unwaited=4`, `double_fence=0`, `double_release=0`, `early_release=off`, `early_releases=0`.

Its verdict line is in `summary-baseline.txt`: PASS, 1198 fences sent and received, 1194 waited signalled, 4 unwaited.

Without the option every fence was already signalled when received, as in the 2026-12-13 release-producer runs; with it every fence was pending.

## Display and cleanup

- Both wrapper runs printed `DISPLAY-GUARD none` at stop and at restore; no display unit was active before or after (`units-after.txt`: `inactive` for all five units checked), observed 2026-12-13.
- The work directory was removed; `<work-dir>` stands for its name in the raw files. The board was not rebooted and no boot, kernel, device-tree or display configuration was changed.

## Raw files

Directory `release-producer-pending-reterminal-2026-12-13/`:

| File | What |
| --- | --- |
| `fence-caps.txt` | `drm-harness fence-caps` output, exit code last line |
| `run-output.txt` | the run's output, summary and exit code last line |
| `dmesg.txt` | new kernel messages during the run |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` before and after the run |
| `pending-counts.txt`, `exit-status.txt`, `environment.txt` | pending counts, exit code, kernel and driver |
| `../summary.txt`, `../summary-baseline.txt` | summary output of the two runs |
| `../out-baseline/` | the same files for the run without `--early-release` |
| `../board-run-wrapper.txt`, `../board-run-wrapper-baseline.txt` | wrapper output, `DISPLAY-GUARD` lines first and last |
| `../fence-caps-card0.txt`, `../units-after.txt`, `../date.txt` | `fence-caps` on card0, display units after, board `date -u` |
