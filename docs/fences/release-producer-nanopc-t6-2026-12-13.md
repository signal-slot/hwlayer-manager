# Release-fence producer run on nanopc-t6 (RK3588, VOP2), observed 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

First board run of the external-producer release-fence path (X-10 item (4)) on the NanoPC-T6 (RK3588, rockchip VOP2), plan #426, item `board-nanopc-t6`. With `drm-harness --producers external`, the harness sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`, and the producer waits for it to become readable before it draws into that buffer again. All figures below are observed 2026-12-13 (board `date -u` 2026-12-13). This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-nanopc-t6-2026-12-13/`. Addresses, host names and serial numbers are not in it.

**Short result (observed 2026-12-13).** `RELEASE_PRODUCER_VERDICT PASS`. The harness sent 1198 release fences and the producers received all 1198. Each one was already signalled when it arrived. 1194 were waited on before the redraw and all of those were signalled. No buffer got two fences and none was released twice. `fence-caps` and `out-fence-timing` were run alongside and are in their own section below.

## What was run

Pinned command line from `scripts/release-producer-summary-README.md`, card set to `card0` (`rockchip-drm`; `card1` is `panthor`, the GPU). Run in one `mktemp -d` work directory under `/tmp` as root (the lease login), observed 2026-12-13:

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --device /dev/dri/card0 rotate --frames 600 --buffers 3
```

- Exit code: 0 (`exit-status.txt`; the wrapper also exited 0, `board-run-wrapper.txt`).
- Commit: `2be4a91ca5ad62b5acc44de09e6c78c00192ad3e` (tip of `main`), built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`: static `aarch64-unknown-linux-musl` binary of 1880776 bytes.
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt` on the host, exit 0, output in `summary.txt`.
- A first wrapper attempt failed before the harness ran (the copied `display-guard.sh` had no execute bit: `Permission denied`, "display stop failed, not running the harness"). Nothing was stopped. After `chmod +x` the run above was done. Its output is not in the raw directory.

## Environment

| Item | Value |
| --- | --- |
| Board | NanoPC-T6 (RK3588), observed 2026-12-13 |
| Kernel version | `6.18.55-current-rockchip64` (Armbian), observed 2026-12-13 |
| DRM driver | `rockchip-drm` on `card0` (harness `session ... driver=rockchip`); `card1` is `panthor`, observed 2026-12-13 |
| Card and output | `/dev/dri/card0`, `HDMI-A-1` connected, CRTC 81, 1920x1080, `refresh_mhz=60000`, observed 2026-12-13 |
| Planes used | 57 and 63 (one per producer), observed 2026-12-13 |
| `fence-caps` | `OUT_FENCE_PTR yes` on both CRTCs (81, 82), CRTC 81 included; `IN_FENCE_FD yes` on the eight planes (`fence-caps-card0.txt`, exit 0), observed 2026-12-13 |
| Display stack | stopped and restored with `scripts/display-guard.sh`. Both guard lines were `DISPLAY-GUARD none`: no display unit was active, so none was stopped or needed restoring. `getty@tty1` stayed `active`, observed 2026-12-13 |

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

The 1204 releases are 6 more than the fences sent: `returned_unshown=6` (3 per producer) were returned at the end without a commit-made fence. Each producer drew 600 times and was released 602 times (`producer_exit status=ok`), observed 2026-12-13. The 4 `unwaited` fences are the last fenced releases; their buffers were not drawn again.

Wait times, observed 2026-12-13: median 7 µs, max 33 µs. This is the cost of polling a fence that is already signalled, not a latency of the fence signal.

The harness reported `missed_vblanks=3` for the 600 frames (observed 2026-12-13); the scenario still passed.

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=1198 waits=1194 waits_signalled=1194 waits_unsignalled=0 wait_us_max=33 wait_us_median=7 unwaited=4 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1194 waited signalled, 4 unwaited
```

Harness verdict line, verbatim from `run-output.txt` (observed 2026-12-13):

```
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 3 missed vblanks
```

## fence-caps and out-fence-timing

Run in the same session, observed 2026-12-13, with the same binary.

- `drm-harness fence-caps --device /dev/dri/card0`: exit 0, `fence-caps-card0.txt`. The run script's own `fence-caps` step (no `--device`) also opened `card0` here and exited 0 (`fence-caps.txt`).
- `drm-harness out-fence-timing --device /dev/dri/card0 --frames 120`, between `display-guard.sh stop` and `restore`: exit 0, `out-fence-timing.txt`. Guard lines (`oft-guard.txt`): `DISPLAY-GUARD none`, `DISPLAY-GUARD none`, restore exit 0.
- `python3 -I scripts/out-fence-timing-summary.py out-fence-timing.txt` on the host, output in `out-fence-timing-summary.txt`. Observed 2026-12-13: 119 frames after the modeset, `same_wakeup yes=119`, `fence_minus_flip_ns` min 0, median 0, p99 0, max 0 over those frames; `release_missing 0`; kernel timestamp difference `kernel_fence_minus_flip_ns` min 1, median 505, p99 977, max 993 ns over 119 frames. `same_wakeup` is only the resolution limit of the poll method.

Verdict line, verbatim from `out-fence-timing.txt` (observed 2026-12-13):

```
VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)
```

## Verdict

**PASS**, observed 2026-12-13. Every release fence the harness sent reached the producer as `SCM_RIGHTS`, and every fence was signalled before the producer drew into that buffer again. No buffer got two fences or two releases, and the `rotate` scenario passed.

All 1198 fences were already signalled on receipt. By the time the harness passes on Released, VOP2 had already signalled the out-fence of the commit that replaced the buffer (consistent with `same_wakeup=yes` above). So this run shows the fences are delivered and counted correctly. It does not show the producer blocking on a fence that is still pending.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run, one kernel, 600 frames (observed 2026-12-13). Nothing about other boards, kernels or frame counts.
- The producer never waited on a fence that was still pending (0 unsignalled on receipt, observed 2026-12-13), so the blocking branch of the wait was not exercised.
- Not measured: latency under load, the picture on screen (no camera or KVM), any output other than `HDMI-A-1`.
- Not measured: the order inside the kernel of fence signal and page flip.

## Leaving the board as found

- No display unit was active before or after. `getty@tty1` stayed `active`, no `drm-harness` process was left, and the board was not rebooted; no module was loaded or unloaded (observed 2026-12-13).
- `dmesg.txt` is empty: no new kernel line during the run.
- The work directory was removed. `ls /tmp` afterwards showed only the entries from `board-tmp-before.txt` (two `systemd-private-*` and one other pre-existing directory). The work directory's name is dropped from the listings.

## Raw files

Directory `release-producer-nanopc-t6-2026-12-13/`. The work directory's name is replaced by `<work-dir>`.

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM driver names, `fence-caps` exit code of the run script |
| `fence-caps.txt` | the run script's `drm-harness fence-caps` |
| `fence-caps-card0.txt` | `drm-harness fence-caps --device /dev/dri/card0`, exit code last line |
| `run-output.txt` | the harness run's stdout and stderr (producer lines included) |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | wrapper lines not in `run-output.txt` (guard line, wrapper exit) |
| `summary.txt` | `scripts/release-producer-summary.py` output (host) |
| `out-fence-timing.txt` | `out-fence-timing --frames 120` output, exit code last line |
| `out-fence-timing-summary.txt` | `scripts/out-fence-timing-summary.py` output (host) |
| `oft-guard.txt` | display-guard stop and restore lines around out-fence-timing |
| `dmesg.txt` | new kernel messages during the run (none) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the exit trap |
