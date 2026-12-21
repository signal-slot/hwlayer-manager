# Release-fence producer run on ok3572-c (RK3572, VOP2), observed 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

First board run of the external-producer release-fence path (X-10 item (4)) on the Forlinx OK3572-C (RK3572, VOP2, vendor kernel 6.12.58), plan #426, item `board-ok3572-c`. With `drm-harness --producers external`, the harness sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`; the producer waits for it to become readable before it draws into that buffer again. A `fence-caps` probe and a 120-frame `out-fence-timing` run were made in the same session. All figures below are observed 2026-12-13 (board `date -u`, 01:11Z). This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-ok3572-c-2026-12-13/`.

**Short result (observed 2026-12-13).** `RELEASE_PRODUCER_VERDICT PASS`. The harness sent 1198 release fences and the producers received all 1198, each already signalled on receipt. 1194 were waited on before the redraw and all were signalled. No buffer got two fences or two releases. `out-fence-timing` also PASSed.

## What was run

Observed 2026-12-13, in one `mktemp -d` work directory under `/tmp` as root over ssh. The card is `card0` (the only card, driver `rockchip`):

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --device /dev/dri/card0 rotate --frames 600 --buffers 3
```

- Exit code: 0 (`exit-status.txt`; wrapper exit 0, `board-run-wrapper.txt`).
- Commit: `2be4a91ca5ad62b5acc44de09e6c78c00192ad3e` (tip of `main`), built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (static aarch64 musl, 1880776 bytes).
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt` on the host, exit 0 (`summary.txt`).
- A first attempt of the wrapper failed before the harness ran: `scp` had dropped the execute bit of `display-guard.sh` (`Permission denied`, wrapper exit 1, no DRM use). After `chmod +x` the wrapper was run again and that run is the one stored here.

## Environment

| Item | Value |
| --- | --- |
| Board | Forlinx OK3572-C (`/proc/device-tree/model`), observed 2026-12-13 |
| Kernel version | `6.12.58` (Forlinx vendor kernel; no systemd), observed 2026-12-13 |
| DRM driver | `rockchip-drm` (harness `session ... driver=rockchip`), observed 2026-12-13 |
| Card and output | `/dev/dri/card0`, `HDMI-A-1` selected, CRTC 94, 1920x1080, `refresh_mhz=60000`; `DSI-1` (CRTC 141) not selected, observed 2026-12-13 |
| `fence-caps` | `OUT_FENCE_PTR yes` on CRTC 94 and 141; `IN_FENCE_FD yes` on all 8 planes (`fence-caps-card0.txt`, exit 0), observed 2026-12-13 |
| Display stack | The board has no `systemctl`, so `display-guard.sh` printed `DISPLAY-GUARD no-systemd: units not managed` for both stop and restore (exit 0): it managed nothing. Weston was not running before the session (`pidof weston` empty) and was not started or stopped by hand, observed 2026-12-13 |

## Observed figures

Counts from `summary.txt`, observed 2026-12-13.

| Figure | Value | Observed |
| --- | --- | --- |
| Release fences sent (`release_fences_passed_on`) | 1198 | observed 2026-12-13 |
| Release fences received (`fences_received`) | 1198 | observed 2026-12-13 |
| Received already signalled (`received_signalled_on_receipt`) | 1198 | observed 2026-12-13 |
| Waited on before the redraw (`waits`) | 1194 | observed 2026-12-13 |
| Waits signalled (`waits_signalled`) | 1194 | observed 2026-12-13 |
| Waits that ran to the limit unsignalled (`waits_unsignalled`) | 0 | observed 2026-12-13 |
| Received, buffer not drawn again before the end (`unwaited`) | 4 | observed 2026-12-13 |
| Buffers given two fences (`double_fence`) | 0 | observed 2026-12-13 |
| Buffers released twice (`double_release`) | 0 | observed 2026-12-13 |
| `orphan_waits`, `release_fence_error`, `producer_refused`, `problems` | 0, 0, 0, 0 | observed 2026-12-13 |
| Releases passed on (`releases_passed_on`) | 1204 | observed 2026-12-13 |
| Harness scenario verdict | `rotate:PASS` | observed 2026-12-13 |

The 1204 releases are 6 more than the 1198 fences: `producers ... returned_unshown=6` shows the 6 buffers still on screen or queued at the end were returned without a fence. Each producer drew 600 times and was released 602 times (`producer_exit`, `status=ok`), observed 2026-12-13. There are 1198 `release_fence` lines and 1194 `release_fence_wait` lines; none ran to its limit. Wait times, observed 2026-12-13: median 10 µs, max 23 µs. This is the cost of polling an already signalled fence, not a signal latency.

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=1198 waits=1194 waits_signalled=1194 waits_unsignalled=0 wait_us_max=23 wait_us_median=10 unwaited=4 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1194 waited signalled, 4 unwaited
```

Harness verdict line, verbatim from `run-output.txt` (observed 2026-12-13):

```
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks
```

## fence-caps and out-fence-timing

Run in the same session, observed 2026-12-13. `drm-harness fence-caps --device /dev/dri/card0` exited 0 (see the table above). `drm-harness out-fence-timing --device /dev/dri/card0 --frames 120` ran between `display-guard.sh stop` and `restore` (both `DISPLAY-GUARD no-systemd: units not managed`, exit 0) and exited 0. The harness took output 94 (`HDMI-A-1`, 1920x1080). Output of `scripts/out-fence-timing-summary.py` (`out-fence-timing-summary.txt`), observed 2026-12-13:

```
frames 119 (excluding frame 0, the modeset)
same_wakeup yes=119
fence_minus_flip_ns n=119 min=0 median=0 p99=0 max=0
release_missing 0
kernel_fence_minus_flip_ns n=119 min=6 median=454 p99=982 max=986
kernel_fence_minus_flip_ns frames_with_value 119
records 120 (all frames, frame 0 included)
out_fence yes=120 no=0
fence_at_commit yes=1
same_wakeup_all yes=119 no=1
release_fence yes=119 no=0 none=1
fence_minus_flip_ns_all n=120 min=0 median=0 p99=0 max=16250
fence_minus_flip_ns_not_at_commit n=119 min=0 median=0 p99=0 max=0
flip_readable_minus_kernel_ns n=120 min=25608 median=38442 p99=61887 max=151991
VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)
```

Of the 119 frames after the modeset, every one had the out-fence and the page-flip event readable in the same poll wakeup, and every replaced buffer got its release fence (observed 2026-12-13). Unlike the earlier OK3572-C out-fence run, this build records the kernel's own fence signal time: `kernel_fence_minus_flip_ns` median 454 ns, max 986 ns over 119 frames, observed 2026-12-13. The order inside the kernel is not judged here.

Verbatim verdict line (observed 2026-12-13):

```
VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)
```

## Verdict

**PASS**, observed 2026-12-13. Every release fence reached the producer as `SCM_RIGHTS`, each was signalled before the producer drew into that buffer again, and no buffer got two fences or two releases. All 1198 fences were already signalled on receipt, so the run shows delivery and counting, not a producer blocking on a still-pending fence.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run, one kernel, 600 frames (observed 2026-12-13); nothing about other boards, kernels or frame counts.
- The blocking branch of the wait was not exercised (0 unsignalled on receipt).
- Not measured: latency under load, the picture on screen (no camera or KVM), any output other than `HDMI-A-1`.
- The display manager was not managed by `display-guard.sh` (no systemd). Weston was already stopped, so this run does not show how the harness behaves next to a running Weston.

## Leaving the board as found

- Weston was not running before and not after (`pidof weston` empty both times); `DSI-1`, `HDMI-A-1` and `Writeback-1` stayed `connected`; no `drm-harness` process was left, observed 2026-12-13.
- `dmesg.txt` is empty. The work directory was removed; `ls /tmp` afterwards showed `dbus`, `fontconfig`, `lighttpd`, `resolv.conf`. The board was not rebooted and its eMMC and boot configuration were not touched.

## Raw files

Directory `release-producer-ok3572-c-2026-12-13/`. The work directory's name is replaced by `<work-dir>`.

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM driver and the run script's `fence-caps` exit code |
| `fence-caps.txt`, `fence-caps-card0.txt` | `drm-harness fence-caps` from the wrapper and with `--device /dev/dri/card0` |
| `run-output.txt` | the release-producer run's stdout and stderr |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | the wrapper's `DISPLAY-GUARD` lines and exit status |
| `summary.txt` | `scripts/release-producer-summary.py` output (host) |
| `out-fence-timing.txt`, `out-fence-timing-summary.txt` | the 120-frame `out-fence-timing` run and its host summary |
| `dmesg.txt` | new kernel messages during the run (none) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the exit trap / after |
