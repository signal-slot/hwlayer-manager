# Pending release-fence producer run on stm32mp257f-dk (STM32MP257F, LTDC), observed 2026-12-10

Run of the external-producer release-fence path (X-10 item (4)) on one board: `drm-harness --producers external` sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`, and the producer waits for it to become readable before it draws into that buffer again. All figures below are observed 2026-12-10. This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: [`release-producer-pending-stm32mp257f-dk-2026-12-10/`](release-producer-pending-stm32mp257f-dk-2026-12-10/).

## What was run

Command on the board, as root, observed 2026-12-10. `release-producer-board-run.sh` ran `fence-caps`, then `display-guard.sh stop`, then the harness, then `display-guard.sh restore`:

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --early-release --device /dev/dri/card0 rotate --frames 600 --buffers 3
```

The same line without `--early-release` was run afterwards into `./out-baseline` (comparison, below).


`--early-release` sends `Released` with its release fence right after the replacing commit returns, before the latch, so the producer may have to wait on a fence that has not signalled yet.

- Exit code: harness 0 (`out/exit-status.txt`), run script 0; baseline run also 0, observed 2026-12-10.
- Commit: `cd66d46cbb2e8ee9ce195774547ad7f7bf74b186` (tip of `main` when this item started), built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (1892232 bytes, static `aarch64-unknown-linux-musl`), observed 2026-12-10.
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt`, exit 0 (`out/summary.txt`).

## Environment

| Item | Value |
| --- | --- |
| Board | stm32mp257f-dk (STM32MP257F, LTDC); STMicroelectronics STM32MP257F-DK Discovery Board |
| Kernel version | `6.6.129` (ST OpenSTLinux), observed 2026-12-10 |
| DRM driver | `stm32-display` (the harness session line reports `driver=stm`), observed 2026-12-10 |
| Card and output | `/dev/dri/card0` (the only card), CRTC 41, `HDMI-A-1` connected, 1920x1080 at 60 Hz, observed 2026-12-10 |
| `fence-caps` | `crtc 41: OUT_FENCE_PTR yes`; planes 34, 42 and 49 `IN_FENCE_FD yes`; exit 0, observed 2026-12-10 |
| Display stack | stopped and restored with `scripts/display-guard.sh`; `DISPLAY-GUARD restored` for `seatd-weston`, `weston-graphical-session` and `display-manager`, each `active`; `systemctl is-active` gave `active` for all three after both runs, observed 2026-12-10 |

## Observed figures

Counts from the run summary, observed 2026-12-10.

| Figure | Value | Observed |
| --- | --- | --- |
| `releases_passed_on` | `1204` | observed 2026-12-10 |
| `release_fences_passed_on` | `1198` | observed 2026-12-10 |
| `fences_received` | `1198` | observed 2026-12-10 |
| `received_signalled_on_receipt` | `0` | observed 2026-12-10 |
| `waits` | `1198` | observed 2026-12-10 |
| `waits_signalled` | `1198` | observed 2026-12-10 |
| `waits_unsignalled` | `0` | observed 2026-12-10 |
| `wait_us_max` | `15073` | observed 2026-12-10 |
| `wait_us_median` | `12455` | observed 2026-12-10 |
| `unwaited` | `0` | observed 2026-12-10 |
| `orphan_waits` | `0` | observed 2026-12-10 |
| `release_fence_error` | `0` | observed 2026-12-10 |
| `double_fence` | `0` | observed 2026-12-10 |
| `double_release` | `0` | observed 2026-12-10 |
| `producer_refused` | `0` | observed 2026-12-10 |
| `problems` | `0` | observed 2026-12-10 |
| `scenario_verdicts` | `rotate:PASS` | observed 2026-12-10 |
| `received_pending_on_receipt` | `1198` | observed 2026-12-10 |
| `waits_on_pending` | `1198` | observed 2026-12-10 |
| `pending_wait_us_max` | `15073` | observed 2026-12-10 |
| `pending_wait_us_median` | `12455` | observed 2026-12-10 |
| `early_release` | `on` | observed 2026-12-10 |
| `early_releases` | `1198` | observed 2026-12-10 |

Producer lines `release_fence` and `release_fence_wait`: 1198 and 1198 in `run-output.txt`; every `release_fence` says `signalled_on_receipt=no`, every wait `was_pending=yes`, no wait ran to its limit, observed 2026-12-10.

Summary output, verbatim (observed 2026-12-10):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=0 waits=1198 waits_signalled=1198 waits_unsignalled=0 wait_us_max=15073 wait_us_median=12455 unwaited=0 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS received_pending_on_receipt=1198 waits_on_pending=1198 pending_wait_us_max=15073 pending_wait_us_median=12455 early_release=on early_releases=1198
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1198 waited signalled, 0 unwaited
```

Both producers exited `status=ok` with `draws=600`; `VERDICT rotate PASS` with 0 dropped and 0 missed vblanks, observed 2026-12-10.

Result in words: with `--early-release`, 1198 of 1198 fences were **pending on receipt** (observed 2026-12-10), and every producer wait began on a pending fence and ended signalled. The longest wait was 15073 us and the median 12455 us, about one 60 Hz refresh period of 16666 us (observed 2026-12-10). `unwaited` is 0 here because the wait happens right after receipt.

Baseline without `--early-release` (`out-baseline/`, observed 2026-12-10): 1198 sent, 1198 received, `received_pending_on_receipt=0` (1198 already signalled on receipt), 1194 waits, `wait_us_max=60`, `wait_us_median=4`, `unwaited=4`, `early_releases=0`; its verdict was PASS (1198 fences sent and received, 1194 waited signalled, 4 unwaited; `out-baseline/summary.txt`).

Board clock: `date -u` on the board read 2026-12-10, so the page date is the board's day; the host date is later. The board has no synchronised clock. This does not affect the counts.

`pending-counts.txt` (`out/`, observed 2026-12-10): `release_fences_received=1198`, `signalled_on_receipt_no=1198`, `waits=1198`, `waits_was_pending_yes=1198`, `pending_wait_us_max=15073`.

## Verdict
From the summary (the verdict line near the top of this page), observed 2026-12-10:
From the summary, observed 2026-12-10:

> The verdict is the `RELEASE_PRODUCER_VERDICT` line quoted above, PASS: 1198 fences sent and received, 1198 waited signalled, 0 unwaited.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run, one kernel; nothing about other boards, other kernels or other frame counts.
- Not measured: latency under load, picture on screen (no camera or KVM), any output other than the one used.
- With `--early-release` `Released` reaches the producer before the flip; a commit dropped after that would leave the producer told early (not observed; the fence still guards the write).
- Not measured: the order inside the kernel of fence signal and page flip.

## Raw files

Directory [`release-producer-pending-stm32mp257f-dk-2026-12-10/`](release-producer-pending-stm32mp257f-dk-2026-12-10/):

| File | What |
| --- | --- |
| `fence-caps-card0.txt` | `drm-harness fence-caps` output run by hand before the session |
| `out/`, `out-baseline/` | wrapper output of the `--early-release` run and of the run without it; each has `fence-caps.txt`, `run-output.txt`, `summary.txt`, `pending-counts.txt`, `exit-status.txt`, `environment.txt` |
| `dmesg.txt` | new kernel messages during the run (an address in two lines replaced by `<ip-removed>`) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` before and after the run |
