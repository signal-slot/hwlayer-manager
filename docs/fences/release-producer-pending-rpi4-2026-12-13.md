# Pending release-fence producer run on rpi4 (Raspberry Pi 4, BCM2711, vc4), observed 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Run of the external-producer release-fence path (X-10 item (4)) on one board: `drm-harness --producers external` sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`, and the producer waits for it to become readable before it draws into that buffer again. All figures below are observed 2026-12-13. This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-pending-rpi4-2026-12-13/`.

## What was run

Short result (observed 2026-12-13): `RELEASE_PRODUCER_VERDICT PASS`. With `--early-release`, all 1198 release fences were still unsignalled when the producers received them (`received_pending_on_receipt=1198`), and every producer wait began on a pending fence (`waits_on_pending=1198`). The wait took a median of 12787 µs and a maximum of 14851 µs. The same run without `--early-release` (baseline, `baseline/`) had 0 pending on receipt, as in the 2026-12-12 run. The card is `card1`, the vc4 display card (`card0` is `v3d`). The run used one `mktemp -d` work directory under `/tmp` on the board, as the ordinary lease user, without sudo, observed 2026-12-13:

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --early-release --device /dev/dri/card1 rotate --frames 600 --buffers 3
```

The baseline used the same line without `--early-release` (output directory `./out-baseline`, copied to `baseline/`).


`--early-release` sends `Released` with its release fence right after the replacing commit returns, before the latch, so the producer may have to wait on a fence that has not signalled yet.

- Exit code: 0 (`exit-status.txt`); the wrapper also exited 0 (`board-run-wrapper.txt`). The baseline exited 0 and its wrapper 0 too (`baseline/`). Observed 2026-12-13.
- Commit: `c51002396616` (tip of `main`, includes `--early-release`), built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, a static `aarch64-unknown-linux-musl` binary of 1892232 bytes. Observed 2026-12-13.
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt > summary.txt` on the host, exit 0.

## Environment

| Item | Value |
| --- | --- |
| Board | Raspberry Pi 4 (BCM2711, vc4), same device as `release-producer-rpi4-2026-12-12.md`, observed 2026-12-13 |
| Kernel version | `6.12.62+rpt-rpi-v8` (`environment.txt`), observed 2026-12-13 |
| DRM driver | `vc4` on `card1` (harness `session ... driver=vc4`); `card0` is `v3d`, observed 2026-12-13 |
| Card and output | `/dev/dri/card1`, `HDMI-A-1` connected, CRTC 100, 1080x1080, `refresh_mhz=60069`, planes 89 (primary) and 125 (overlay), observed 2026-12-13 |
| `fence-caps` | `OUT_FENCE_PTR yes` on CRTC 100 and the other CRTCs (`fence-caps-card1.txt`, exit 0), observed 2026-12-13 |
| Display stack | stopped and restored with `scripts/display-guard.sh`; both guard lines were `DISPLAY-GUARD none`: no display unit was active, so none was stopped and none needed restoring, observed 2026-12-13 |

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
| `wait_us_max` | `14851` | observed 2026-12-13 |
| `wait_us_median` | `12787` | observed 2026-12-13 |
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
| `pending_wait_us_max` | `14851` | observed 2026-12-13 |
| `pending_wait_us_median` | `12787` | observed 2026-12-13 |
| `early_release` | `on` | observed 2026-12-13 |
| `early_releases` | `1198` | observed 2026-12-13 |

Producer lines, observed 2026-12-13: 1198 `release_fence` lines, all `signalled_on_receipt=no`, and 1198 `release_fence_wait` lines, all `signalled=yes was_pending=yes`. No wait ran to its limit (`waits_unsignalled=0`). The harness line `producers ... early_releases=1198 early_release=on` agrees. The 1204 releases are 6 more than the fences sent: the 6 buffers still on screen or queued at the end were returned without a commit-made fence (`returned_unshown=6`). `unwaited=0` because the early fence pending-wait lets the producer redraw each buffer before the run ends.

The pending wait is about 12.8 ms at the median, which is below one refresh period (60069 mHz, about 16.6 ms) and consistent with the fence signalling at the flip that follows the commit. The wait times are observed 2026-12-13; they say nothing about kernel internals.

Baseline without `--early-release` (`baseline/summary.txt`, observed 2026-12-13): `received_pending_on_receipt=0`, `waits=1194`, `wait_us_max=27`, `wait_us_median=6`, `unwaited=4`, `early_release=off`, `early_releases=0`, and a PASS verdict with 1198 fences sent and received, 1194 waited signalled, 4 unwaited.

`pending-counts.txt` (wrapper output, observed 2026-12-13):

```
release_fences_received=1198
signalled_on_receipt_no=1198
waits=1198
waits_was_pending_yes=1198
pending_wait_us_max=14851
```

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=0 waits=1198 waits_signalled=1198 waits_unsignalled=0 wait_us_max=14851 wait_us_median=12787 unwaited=0 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS received_pending_on_receipt=1198 waits_on_pending=1198 pending_wait_us_max=14851 pending_wait_us_median=12787 early_release=on early_releases=1198
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1198 waited signalled, 0 unwaited
```

## Verdict

**PASS**, observed 2026-12-13. This is the first run in which the producer really blocked on a pending release fence: 1198 of 1198 fences were unsignalled on receipt and every wait ended signalled. No buffer got two fences or two releases. The verdict line is the one in the summary output above.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run, one kernel; nothing about other boards, other kernels or other frame counts.
- Not measured: latency under load, picture on screen (no camera or KVM), any output other than the one used.
- Not measured: the order inside the kernel of fence signal and page flip.
- Not observed: a commit dropped after an early release (then the producer is told about the release before the flip; the fence still guards the write). The `rotate` scenario did not drop any frame (`0 dropped`).
- Early release is an opt-in harness mode. The ordinary path (baseline) sends `Released` after the flip.

## Raw files

Directory `release-producer-pending-rpi4-2026-12-13/`:

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM driver names and the run script's `fence-caps` exit code |
| `fence-caps.txt` | the run script's `fence-caps` (default `card0`, `v3d`): `Not supported`, exit 1, no effect on the run |
| `fence-caps-card1.txt` | `drm-harness fence-caps --device /dev/dri/card1` (vc4), exit code last line |
| `run-output.txt` | the harness run's stdout and stderr (producer lines included) |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | the wrapper's own lines (`DISPLAY-GUARD`, exit status) |
| `pending-counts.txt` | the wrapper's pending counts |
| `summary.txt` | `release-producer-summary.py` output (host) |
| `dmesg.txt` | new kernel messages during the run (none) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the exit trap |
| `baseline/` | the same files for the run without `--early-release` |

The work directory's name is replaced by `<work-dir>`. After the runs the work directory was removed. `ls /tmp` showed only the four `systemd-private-*` entries, `getty@tty1` stayed active, `HDMI-A-1` stayed connected, no `drm-harness` process was left and no display unit had been active. The board was not rebooted and nothing was mounted or loaded (observed 2026-12-13).
