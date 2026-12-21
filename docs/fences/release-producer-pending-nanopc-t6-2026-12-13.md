# Pending release-fence producer run on nanopc-t6 (RK3588, VOP2), observed 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Run of the external-producer release-fence path (X-10 item (4)) on the NanoPC-T6 (RK3588, rockchip VOP2), plan #430, item `board-nanopc-t6`, with the opt-in `--early-release`: the harness sends `Released` with its `OUT_FENCE_PTR` release fence right after the replacing commit returns, before the latch, so the producer has to wait on a fence that may not have signalled yet. All figures below are observed 2026-12-13 (board `date -u` 2026-12-13). This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-pending-nanopc-t6-2026-12-13/`. Addresses, host names and serial numbers are not in it.

**Short result (observed 2026-12-13).** `RELEASE_PRODUCER_VERDICT PASS`. The harness sent 1198 release fences, the producers received 1198, and all 1198 were still pending when they arrived (`received_pending_on_receipt=1198`). All 1198 were waited on before the redraw and every wait ended signalled, with a median wait of 11550 µs and a maximum of 14351 µs. The baseline run without `--early-release` on the same board in the same session gave 0 pending on receipt (observed 2026-12-13).

## What was run

Pinned command line from `scripts/release-producer-summary-README.md`, card `card0` (`rockchip-drm`; `card1` is `panthor`, the GPU), in one `mktemp -d` work directory under `/tmp` as root (the lease login), observed 2026-12-13:

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --early-release --device /dev/dri/card0 rotate --frames 600 --buffers 3
```

- Exit code: 0 (`exit-status.txt`; the wrapper also exited 0, `board-run-wrapper.txt`).
- Baseline, same session and binary, without `--early-release` (`baseline/`): exit code 0, wrapper exit 0.
- Commit: `dc3c3abd9b0ae9419736f5a051489bb83e397827` (tip of `main`), built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`: static `aarch64-unknown-linux-musl` binary of 1892232 bytes.
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt` on the host, exit 0, output in `summary.txt` (baseline: `baseline/summary.txt`, exit 0).
- `drm-harness fence-caps --device /dev/dri/card0`: exit 0, `fence-caps-card0.txt`.

## Environment

| Item | Value |
| --- | --- |
| Board | NanoPC-T6 (RK3588, VOP2), observed 2026-12-13 |
| Kernel version | `6.18.55-current-rockchip64` (Armbian), observed 2026-12-13 |
| DRM driver | `rockchip-drm` on `card0` (harness `driver=rockchip`); `card1` is `panthor`, observed 2026-12-13 |
| Card and output | `/dev/dri/card0`, `HDMI-A-1` connected, CRTC 81, 1920x1080, `refresh_mhz=60000`, observed 2026-12-13 |
| Planes used | 57 and 63 (one per producer), observed 2026-12-13 |
| `fence-caps` | `OUT_FENCE_PTR yes` on both CRTCs (81, 82); `IN_FENCE_FD yes` on the eight planes, observed 2026-12-13 |
| Display stack | stopped and restored with `scripts/display-guard.sh`; both guard lines were `DISPLAY-GUARD none` in both runs (no display unit was active, so none was stopped or needed restoring). `getty@tty1` was `active` afterwards, observed 2026-12-13 |

## Observed figures

Counts from `summary.txt`, observed 2026-12-13.

| Figure | Value | Observed |
| --- | --- | --- |
| Release fences sent (`release_fences_passed_on`) | 1198 | observed 2026-12-13 |
| Release fences received (`fences_received`) | 1198 | observed 2026-12-13 |
| Received already signalled (`received_signalled_on_receipt`) | 0 | observed 2026-12-13 |
| Received still pending (`received_pending_on_receipt`) | 1198 | observed 2026-12-13 |
| Waited on before the redraw (`waits`) | 1198 | observed 2026-12-13 |
| Waits that began on a pending fence (`waits_on_pending`) | 1198 | observed 2026-12-13 |
| Waits signalled (`waits_signalled`) | 1198 | observed 2026-12-13 |
| Waits that ran to the limit unsignalled (`waits_unsignalled`) | 0 | observed 2026-12-13 |
| `pending_wait_us_max` | 14351 µs | observed 2026-12-13 |
| `pending_wait_us_median` | 11550 µs | observed 2026-12-13 |
| `wait_us_max` / `wait_us_median` | 14351 / 11550 µs | observed 2026-12-13 |
| Early releases (`early_releases`, `early_release=on`) | 1198 | observed 2026-12-13 |
| Received, buffer not drawn again (`unwaited`) | 0 | observed 2026-12-13 |
| Buffers given two fences (`double_fence`) | 0 | observed 2026-12-13 |
| Buffers released twice (`double_release`) | 0 | observed 2026-12-13 |
| `orphan_waits`, `release_fence_error`, `producer_refused`, `problems` | 0, 0, 0, 0 | observed 2026-12-13 |
| Releases passed on (`releases_passed_on`) | 1204 | observed 2026-12-13 |
| Harness scenario verdict | `rotate:PASS` | observed 2026-12-13 |
| `missed_vblanks`, `latch_timeouts` | 0, 0 | observed 2026-12-13 |

Producer lines (observed 2026-12-13): 1198 `release_fence` lines with `signalled_on_receipt=no` and 1198 `release_fence_wait` lines with `was_pending=yes` and `signalled=yes`; no wait ran to its limit. The smallest wait was 458 µs. `pending-counts.txt` has the same counts from the board run wrapper.

Baseline (no `--early-release`, observed 2026-12-13): `received_signalled_on_receipt=1198`, `received_pending_on_receipt=0`, `waits=1194`, `waits_on_pending=0`, `early_releases=0`, `wait_us_max=46`, `wait_us_median=3`, `unwaited=4`, verdict PASS (`baseline/summary.txt`).

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=0 waits=1198 waits_signalled=1198 waits_unsignalled=0 wait_us_max=14351 wait_us_median=11550 unwaited=0 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS received_pending_on_receipt=1198 waits_on_pending=1198 pending_wait_us_max=14351 pending_wait_us_median=11550 early_release=on early_releases=1198
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1198 waited signalled, 0 unwaited
```

Baseline `release_producer_summary` line, verbatim (observed 2026-12-13; its verdict line is PASS, in `baseline/summary.txt`):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=1198 waits=1194 waits_signalled=1194 waits_unsignalled=0 wait_us_max=46 wait_us_median=3 unwaited=4 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS received_pending_on_receipt=0 waits_on_pending=0 pending_wait_us_max=none pending_wait_us_median=none early_release=off early_releases=0
```

Harness verdict line, verbatim from `run-output.txt` (observed 2026-12-13):

```
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks
```

## Verdict

**PASS**, observed 2026-12-13. With `--early-release` the producer received every release fence while it was still unsignalled, waited on it, and the wait ended signalled before the redraw in all 1198 cases. No buffer got two fences or two releases, and the `rotate` scenario passed. A wait of about 11.5 ms is below the 16666 µs refresh period (observed 2026-12-13); this is the time to the latch of the replacing commit as seen by the producer's poll, not a measured kernel latency.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run per mode, one kernel, 600 frames (observed 2026-12-13). Nothing about other boards, kernels or frame counts.
- With `--early-release` the producer is told about a release before the flip. If a commit were dropped after an early release, the fence would still guard the write; no dropped commit happened in this run (`dropped=0`, observed 2026-12-13), so that case was not exercised.
- Not measured: latency under load, the picture on screen (no camera or KVM), any output other than `HDMI-A-1`.
- Not measured: the order inside the kernel of fence signal and page flip.
- Not measured: `out-fence-timing` in this session.

## Leaving the board as found

- No display unit was active before or after; the display-guard lines are in `board-run-wrapper.txt`. `getty@tty1` stayed `active`, no `drm-harness` process was left, and the board was not rebooted; no module was loaded or unloaded (observed 2026-12-13).
- `dmesg.txt` is empty in both runs: no new kernel line.
- The work directory was removed; `ls /tmp` afterwards showed only the entries in `board-tmp-before.txt`. The work directory's name is dropped from the listings.

## Raw files

Directory `release-producer-pending-nanopc-t6-2026-12-13/`. The work directory's name is replaced by `<work-dir>`. `baseline/` holds the same files for the run without `--early-release`.

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM driver names |
| `fence-caps.txt` | the run script's `drm-harness fence-caps` |
| `fence-caps-card0.txt` | `drm-harness fence-caps --device /dev/dri/card0`, exit code last line |
| `run-output.txt` | the harness run's stdout and stderr (producer lines included) |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | wrapper lines not in `run-output.txt` (guard lines, wrapper exit) |
| `pending-counts.txt` | pending-on-receipt counts made by the wrapper |
| `summary.txt` | `scripts/release-producer-summary.py` output (host) |
| `dmesg.txt` | new kernel messages during the run (none) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the exit trap |
