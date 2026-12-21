# Release-fence producer run on ok3572-c (Rockchip RK3572, rockchip-drm), observed 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Run of the external-producer release-fence path (X-10 item (4)) on one board: `drm-harness --producers external` sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`, and the producer waits for it to become readable before it draws into that buffer again. All figures below are observed 2026-12-13. This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-pending-ok3572-c-2026-12-13/`.

## Result first

`received_pending_on_receipt=0`, observed 2026-12-13, because the harness never reached the producer: it exited with `not DRM master (Resource busy (os error 16))` and the summary verdict is `RELEASE_PRODUCER_VERDICT FAIL`. This session did **not** exercise the pending release-fence path. `waits_on_pending=unknown`, `pending_wait_us_max=none`, `pending_wait_us_median=none` (no wait ran). It is a negative result about the procedure on this board, not a fence measurement.

Cause, observed 2026-12-13: Weston (pid present in `pidof weston`) was running during this session, unlike during the 2026-12-13 session on this board where it was already stopped. The board has no systemd, so `display-guard.sh` printed `DISPLAY-GUARD no-systemd: units not managed` and stopped nothing. The procedure allows the display to be stopped only through that script, so the session did not stop Weston by hand and did not repeat the run. To get a pending run here, a person has to either stop Weston before the session or give the guard a way to manage the sysvinit `S49weston` script; both are outside this item.

## What was run

Command on the board, observed 2026-12-13, through `release-producer-board-run.sh` with `DISPLAY_GUARD=<work-dir>/display-guard.sh`:

```sh
./drm-harness --producers external --early-release --device /dev/dri/card0 rotate --frames 600 --buffers 3
```

- Exit code: 1 (`exit-status.txt`), wrapper exit 1, observed 2026-12-13.
- Commit: d28824aae17b5278daadbde0d1e7c42558f39cfb, built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (`aarch64-unknown-linux-musl`, static, 1895240 bytes, sha256 c8e9de9dfa567dec476dea5f6e51984ef0eee0113e46caa89b89398d6a96057e).

## Environment

| Item | Value |
| --- | --- |
| Board | Forlinx OK3572-C (Rockchip RK3572, rockchip-drm), model string from `/proc/device-tree/model` |
| Kernel version | 6.12.58, observed 2026-12-13 |
| DRM driver | `rockchip-drm` per `environment.txt`; `/dev/dri` held `card0` and `renderD128` only, observed 2026-12-13 |
| Card and output | `/dev/dri/card0`; no output was selected (harness stopped at the master check), observed 2026-12-13 |
| `fence-caps` | `OUT_FENCE_PTR yes` on CRTC 94 and 141; `IN_FENCE_FD yes` on all 8 planes (`fence-caps-card0.txt`, exit 0), observed 2026-12-13 |
| Display stack | `DISPLAY-GUARD no-systemd: units not managed`; nothing was stopped, Weston kept DRM master, observed 2026-12-13 |

## Observed figures

Counts from the run summary, observed 2026-12-13.

| Figure | Value | Observed |
| --- | --- | --- |
| `releases_passed_on` | `unknown` | observed 2026-12-13 |
| `release_fences_passed_on` | `unknown` | observed 2026-12-13 |
| `fences_received` | `0` | observed 2026-12-13 |
| `received_signalled_on_receipt` | `0` | observed 2026-12-13 |
| `waits` | `0` | observed 2026-12-13 |
| `waits_signalled` | `0` | observed 2026-12-13 |
| `waits_unsignalled` | `0` | observed 2026-12-13 |
| `wait_us_max` | `none` | observed 2026-12-13 |
| `wait_us_median` | `none` | observed 2026-12-13 |
| `unwaited` | `0` | observed 2026-12-13 |
| `orphan_waits` | `0` | observed 2026-12-13 |
| `release_fence_error` | `0` | observed 2026-12-13 |
| `double_fence` | `0` | observed 2026-12-13 |
| `double_release` | `0` | observed 2026-12-13 |
| `producer_refused` | `0` | observed 2026-12-13 |
| `problems` | `unknown` | observed 2026-12-13 |
| `scenario_verdicts` | `rotate:FAIL` | observed 2026-12-13 |
| `received_pending_on_receipt` | `0` | observed 2026-12-13 |
| `waits_on_pending` | `unknown` | observed 2026-12-13 |
| `pending_wait_us_max` | `none` | observed 2026-12-13 |
| `pending_wait_us_median` | `none` | observed 2026-12-13 |
| `early_release` | `unknown` | observed 2026-12-13 |
| `early_releases` | `unknown` | observed 2026-12-13 |

No `release_fence` or `release_fence_wait` producer line exists in `run-output.txt` (the run stopped at the master check), observed 2026-12-13.

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=unknown release_fences_passed_on=unknown fences_received=0 received_signalled_on_receipt=0 waits=0 waits_signalled=0 waits_unsignalled=0 wait_us_max=none wait_us_median=none unwaited=0 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=unknown scenario_verdicts=rotate:FAIL received_pending_on_receipt=0 waits_on_pending=unknown pending_wait_us_max=none pending_wait_us_median=none early_release=unknown early_releases=unknown
RELEASE_PRODUCER_VERDICT FAIL no `producers` line (run cut short, or not --producers external)
```

## Verdict

From the summary, observed 2026-12-13:

> verdict FAIL: no `producers` line in the output (the run was cut short), see the verbatim summary above

Harness verdict line: `VERDICT rotate FAIL not DRM master (Resource busy (os error 16)); stop the compositor that owns the device, or use another source`.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run, one kernel; nothing about other boards, other kernels or other frame counts.
- Not measured: latency under load, picture on screen (no camera or KVM), any output other than the one used.
- The blocking branch of the release-fence wait was not exercised; no frame was committed and no fence was received.
- Not measured: the order inside the kernel of fence signal and page flip.

## Leaving the board as found

- No reboot, no boot or display configuration change; nothing installed, loaded or mounted. Weston was running before and after (`pidof weston` non-empty both times); `DSI-1`, `HDMI-A-1` and `Writeback-1` still read `connected`; no `drm-harness` process was left; the work directory was removed and `ls /tmp` showed `dbus`, `fontconfig`, `lighttpd`, `resolv.conf`, observed 2026-12-13.

## Raw files

Directory `release-producer-pending-ok3572-c-2026-12-13/`:

| File | What |
| --- | --- |
| `fence-caps-card0.txt` | `fence-caps --device /dev/dri/card0`, exit code last line |
| `board-run-wrapper.txt` | guard line and wrapper exit; reconstructed by hand from the printed tail, as its note says |
| `summary.txt`, `exit-status.txt`, `environment.txt`, `pending-counts.txt` | summary script output, harness exit status, kernel and driver, wrapper counts |
| `fence-caps.txt` | `drm-harness fence-caps` output, exit code last line |
| `run-output.txt` | the run's output, summary and exit code last line |
| `dmesg.txt` | new kernel messages during the run |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` before and after the run |
