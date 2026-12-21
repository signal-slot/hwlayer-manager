# Release-fence producer run on rpi4 (BCM2711, vc4), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is the first board run of the external-producer release-fence path (X-10 item (4)). With `drm-harness --producers external`, the harness sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`. The producer then waits for the fence to become readable before it draws into that buffer again. The run used the Raspberry Pi 4 (BCM2711, vc4) and was done for plan #423, item `board-rpi4`. All figures below are observed 2026-12-12 (board `date -u` 17:04Z). This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-rpi4-2026-12-12/`.

**Short result (observed 2026-12-12).** `RELEASE_PRODUCER_VERDICT PASS`. The harness sent 1198 release fences and the producers received all 1198. Each one was already signalled when it arrived. 1194 were waited on before the redraw and all of those were signalled. No buffer was given two fences and no buffer was released twice.

## What was run

The command line is the one pinned in `scripts/release-producer-summary-README.md`, with the card set to `card1`, the vc4 display card (`card0` is `v3d`). It was run on the board in one `mktemp -d` work directory under `/tmp`, as the ordinary lease user (a member of `video`), without sudo. Observed 2026-12-12:

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --device /dev/dri/card1 rotate --frames 600 --buffers 3
```

- Exit code: 0 (`exit-status.txt`; the wrapper also exited 0, see `board-run-wrapper.txt`).
- Commit: `162dfbd6cf926d34e1eb24b387eabb2f81b7e4bd` (tip of `main`). Built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, which gives a static `aarch64-unknown-linux-musl` binary of 1880776 bytes.
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt` on the host. It exited 0 and its output is in `summary.txt`.

## Environment

| Item | Value |
| --- | --- |
| Board | Raspberry Pi 4 Model B Rev 1.4 (`/proc/device-tree/model`), observed 2026-12-12 |
| Kernel version | `6.12.62+rpt-rpi-v8`, observed 2026-12-12 |
| DRM driver | `vc4` on `card1` (harness `session ... driver=vc4`); `card0` is `v3d`, observed 2026-12-12 |
| Card and output | `/dev/dri/card1`, `HDMI-A-1` connected, CRTC 100, 1080x1080, `refresh_mhz=60069`, observed 2026-12-12 |
| Planes used | 89 (primary, layer 0, 1080x1080) and 125 (overlay, layer 1, 540x540), observed 2026-12-12 |
| `fence-caps` | `OUT_FENCE_PTR yes` on all six CRTCs (57, 76, 88, 100, 112, 124), CRTC 100 included (`fence-caps-card1.txt`, exit 0), observed 2026-12-12 |
| Display stack | stopped and restored with `scripts/display-guard.sh`. Both guard lines were `DISPLAY-GUARD none`: no display unit was active, so none was stopped and none needed restoring, observed 2026-12-12 |

The run script's own `fence-caps` step calls the harness without `--device`, so it opened `/dev/dri/card0` (`v3d`) and failed with `Not supported (os error 95)` (`fence-caps.txt`, `fence-caps exit: 1` in `environment.txt`). That failure has no effect on the run. The vc4 card was queried separately right after the run, and that output is in `fence-caps-card1.txt`.

## Observed figures

Counts from `summary.txt`, observed 2026-12-12.

| Figure | Value | Observed |
| --- | --- | --- |
| Release fences sent (`release_fences_passed_on`) | 1198 | observed 2026-12-12 |
| Release fences received (`fences_received`, `release_fence` lines) | 1198 | observed 2026-12-12 |
| Received already signalled (`received_signalled_on_receipt`) | 1198 | observed 2026-12-12 |
| Waited on before the redraw (`waits`, `release_fence_wait` lines) | 1194 | observed 2026-12-12 |
| Waits signalled within the producer's limit (`waits_signalled`) | 1194 | observed 2026-12-12 |
| Waits that ran to the limit unsignalled (`waits_unsignalled`) | 0 | observed 2026-12-12 |
| Received, buffer not drawn again before the end (`unwaited`) | 4 | observed 2026-12-12 |
| Buffers given two fences (`double_fence`) | 0 | observed 2026-12-12 |
| Buffers released twice (`double_release`) | 0 | observed 2026-12-12 |
| `orphan_waits`, `release_fence_error`, `producer_refused`, `problems` | 0, 0, 0, 0 | observed 2026-12-12 |
| Releases passed on (`releases_passed_on`) | 1204 | observed 2026-12-12 |
| Harness scenario verdict | `rotate:PASS` | observed 2026-12-12 |

The 1204 releases are 6 more than the fences sent. The harness line `producers ... returned_unshown=6` shows why: at the end of the run, the 6 buffers that were still on screen or queued (3 per producer) were returned without a commit-made fence. There are 1198 fenced releases, the same as the scenario's `releases=1198`. Each producer drew 600 times and was released 602 times (`producer_exit`, `status=ok`), observed 2026-12-12.

The 4 `unwaited` fences are the last fenced releases before the end of the run. Their buffers were not drawn again, so no wait was due. The summary counts them, and they are not a failure.

Wait times from the producer's `release_fence_wait` lines, observed 2026-12-12: median 11 µs, max 34 µs. This is the cost of polling a fence that is already signalled. It is not a latency of the fence signal.

Summary output, verbatim (observed 2026-12-12):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=1198 waits=1194 waits_signalled=1194 waits_unsignalled=0 wait_us_max=34 wait_us_median=11 unwaited=4 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1194 waited signalled, 4 unwaited
```

Harness verdict line, verbatim from `run-output.txt` (observed 2026-12-12):

```
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks
```

## Verdict

**PASS**, observed 2026-12-12. Every release fence the harness sent reached the producer as `SCM_RIGHTS`. Every fence was signalled before the producer drew into that buffer again. No buffer got two fences or two releases, and the `rotate` scenario itself passed.

All 1198 fences were already signalled on receipt. On this board, by the time the harness passes on Released, vc4 has already signalled the out-fence for the commit that replaced the buffer. So this run shows that the fences are delivered and counted correctly. It does not show the producer actually blocking on a fence that is still pending.

The expected kernel behaviour, read from source, is in the `release-sources` item of plan #423 (`docs/fences/release-fence-board-sources.md`). That page was still in review on 2026-12-12 and is not linked from here yet.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run, one kernel, 600 frames (observed 2026-12-12). It says nothing about other boards, other kernels or other frame counts.
- The producer never waited on a fence that was still pending (0 unsignalled on receipt, observed 2026-12-12), so the blocking branch of the wait was not exercised.
- Not measured: latency under load, the picture on screen (no camera or KVM is attached), or any output other than `HDMI-A-1`.
- Not measured: the order, inside the kernel, of the fence signal and the page flip.

## Leaving the board as found

- No display unit was active before or after the run (display-manager, lightdm, gdm, sddm, greetd, weston: `inactive`). `getty@tty1` stayed `active`, `HDMI-A-1` stayed connected, and no `drm-harness` process was left, observed 2026-12-12.
- `dmesg.txt` is empty: the kernel logged no new line during the run (`dmesg` was readable without sudo).
- `board-tmp-after.txt` lists the run script's fifo and guard state file. The script's exit trap takes that listing before it removes those two files. After the work directory was removed, `ls /tmp` showed only the four `systemd-private-*` entries from `board-tmp-before.txt`. The board was not rebooted and nothing was mounted or loaded.

## Raw files

Directory `release-producer-rpi4-2026-12-12/`. The work directory's name is replaced by `<work-dir>`.

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM driver names and the run script's `fence-caps` exit code |
| `fence-caps.txt` | the run script's `drm-harness fence-caps` (default `card0`, `v3d`): `Not supported` |
| `fence-caps-card1.txt` | `drm-harness fence-caps --device /dev/dri/card1` (vc4), exit code last line |
| `run-output.txt` | the harness run's stdout and stderr (producer lines included) |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | the wrapper lines not in `run-output.txt` (the two `DISPLAY-GUARD` lines) and the wrapper's exit status |
| `summary.txt` | `scripts/release-producer-summary.py` output (host) |
| `dmesg.txt` | new kernel messages during the run (none) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the exit trap |
