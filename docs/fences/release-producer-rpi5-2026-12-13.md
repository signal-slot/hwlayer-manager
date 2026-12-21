# Release-fence producer run on rpi5 (BCM2712, vc4), observed 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

First board run of the external-producer release-fence path (X-10 item (4)) on the Raspberry Pi 5 (BCM2712, vc4). With `drm-harness --producers external`, the harness sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`, and the producer waits for it to become readable before it draws into that buffer again. All figures below are observed 2026-12-13 (board `date -u` 2026-12-13, about 01:10Z). This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-rpi5-2026-12-13/`.

**Short result (observed 2026-12-13).** `RELEASE_PRODUCER_VERDICT PASS`: 1198 fences sent and received, 1194 waited signalled, 4 unwaited. The full verdict line is in the summary block below.

VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)

**Short result (observed 2026-12-13).** The harness sent 1198 release fences and the producers received all 1198, each already signalled on arrival. 1194 were waited on before the redraw and all were signalled. No buffer got two fences or two releases.

## What was run

The command line is the one pinned in `scripts/release-producer-summary-README.md`, with the card set to `card1`, the vc4 display card (`card0` is `v3d`, and `card2` also fails `fence-caps`). It was run in one `mktemp -d` work directory under `/tmp` as the ordinary lease user, without sudo. Observed 2026-12-13:

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --device /dev/dri/card1 rotate --frames 600 --buffers 3
```

- Exit code: 0 (`exit-status.txt`; the wrapper also exited 0, see `board-run-wrapper.txt`).
- Commit: `2be4a91ca5ad62b5acc44de09e6c78c00192ad3e` (tip of `main`), built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`: a static `aarch64-unknown-linux-musl` binary of 1880776 bytes.
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt > summary.txt` on the host, exit 0.
- First wrapper attempt, same day: it failed before running the harness. `scp` did not keep the execute bit on `display-guard.sh`, and the wrapper calls the guard directly, so the guard stop returned `Permission denied`; the wrapper reported "display stop failed, not running the harness" and the restore also failed with 126 (nothing had been stopped). Its lines are in `board-run-wrapper-attempt1.txt`; its partial `out/` was not kept. After `chmod +x display-guard.sh` in the work directory, the run above was made. The scripts were not changed. Nothing else was retried.

## Environment

| Item | Value |
| --- | --- |
| Board | Raspberry Pi 5 Model B Rev 1.1 (`/proc/device-tree/model`), observed 2026-12-13 |
| Kernel version | `6.18.50+rpt-rpi-2712`, observed 2026-12-13 |
| DRM driver | `vc4` on `card1` (harness `session ... driver=vc4`); `card0` is `v3d`, observed 2026-12-13 |
| Card and output | `/dev/dri/card1`, `HDMI-A-1` connected, output id 94, 1920x1080, `refresh_mhz=60000`, observed 2026-12-13 |
| `fence-caps` | `OUT_FENCE_PTR yes` on all four CRTCs (59, 78, 94, 106) and `IN_FENCE_FD yes` on 56 planes (`fence-caps-card1.txt`, exit 0), observed 2026-12-13 |
| Display stack | stopped and restored with `scripts/display-guard.sh`. Every guard line was `DISPLAY-GUARD none`: no display unit was active, so none was stopped and none needed restoring, observed 2026-12-13 |

The wrapper's own `fence-caps` step calls the harness without `--device`, so it opened `/dev/dri/card0` (`v3d`) and failed with `Not supported (os error 95)` (`fence-caps.txt`, `fence-caps exit: 1` in `environment.txt`), as on the rpi4 page. It has no effect on the run. The vc4 card was queried separately before the run: `fence-caps-card1.txt`.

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

The 1204 releases are 6 more than the fences sent: the harness line `producers ... returned_unshown=6` shows the 6 buffers still on screen or queued at the end (3 per producer) were returned without a commit-made fence. Each producer drew 600 times and was released 602 times (`producer_exit`, `status=ok`), observed 2026-12-13. The 4 `unwaited` fences are the last fenced releases; their buffers were not drawn again, so no wait was due.

Wait times from `release_fence_wait` lines, observed 2026-12-13: median 2 µs, max 5 µs. This is the cost of polling an already-signalled fence, not a signal latency.

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=1198 waits=1194 waits_signalled=1194 waits_unsignalled=0 wait_us_max=5 wait_us_median=2 unwaited=4 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1194 waited signalled, 4 unwaited
```

Harness verdict line, verbatim from `run-output.txt` (observed 2026-12-13):

```
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks
```

## fence-caps and out-fence-timing

Both run on `/dev/dri/card1`, once each, observed 2026-12-13.

- `drm-harness fence-caps --device /dev/dri/card1`: exit 0; 56 planes `IN_FENCE_FD yes`, 4 CRTCs `OUT_FENCE_PTR yes` (`fence-caps-card1.txt`).
- `drm-harness out-fence-timing --device /dev/dri/card1 --frames 120`, run between a guard stop and a guard restore (both `DISPLAY-GUARD none`, `display-guard-out-fence-timing.txt`), exit 0 (`out-fence-timing.txt`). Its summary from `scripts/out-fence-timing-summary.py` is in `out-fence-timing-summary.txt`.

Figures, observed 2026-12-13:

| Figure | Value | Observed |
| --- | --- | --- |
| Records / frames excluding frame 0 | 120 / 119 | observed 2026-12-13 |
| `out_fence=yes` | 120 | observed 2026-12-13 |
| `release_fence=yes` / `none` / missing | 119 / 1 (frame 0) / 0 | observed 2026-12-13 |
| `same_wakeup=yes` | 119 of 119 | observed 2026-12-13 |
| `fence_at_commit=yes` | 1 (frame 0, the blocking modeset commit) | observed 2026-12-13 |
| `fence_minus_flip_ns` min / median / max, frames 1 to 119 | 0 / 0 / 0 | observed 2026-12-13 |
| `fence_minus_flip_ns` max over all 120 records | 4259 (frame 0) | observed 2026-12-13 |
| `kernel_fence_minus_flip_ns` min / median / p99 / max | 0 / 465 / 985 / 996 ns | observed 2026-12-13 |

`same_wakeup=yes` is the resolution limit of the poll method; the order of the two signals inside the kernel is not visible from user space. Times are reported, not judged.

Verbatim from `out-fence-timing.txt` (observed 2026-12-13):

```
VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)
```

## Verdict

**PASS**, observed 2026-12-13: every release fence the harness sent reached the producers as `SCM_RIGHTS` and was signalled before the producer drew into that buffer again, with no double fence or double release, and the `rotate` scenario passed.

All 1198 fences were already signalled on receipt, so this run shows delivery and counting are correct. It does not show a producer blocking on a still-pending fence.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run, one kernel, 600 frames (observed 2026-12-13); nothing about other boards, kernels or frame counts.
- The producer never waited on a still-pending fence (0 unsignalled on receipt, observed 2026-12-13), so the blocking branch of the wait was not exercised.
- Not measured: latency under load, the picture on screen (no camera or KVM used), any output other than `HDMI-A-1` (`HDMI-A-2` was not used).
- Not measured: the order inside the kernel of fence signal and page flip.

## Leaving the board as found

- No display unit was active before or after (display-manager, lightdm, gdm, sddm, greetd, weston: `inactive`), so the guard stopped nothing and restored nothing; all guard lines were `DISPLAY-GUARD none`. No `drm-harness` process was left, observed 2026-12-13.
- `dmesg.txt` is empty: no new kernel line during the run.
- After the work directory was removed, `ls /tmp` showed only the two `systemd-private-*` entries from `board-tmp-before.txt`. The board was not rebooted; nothing was mounted or loaded.

## Raw files

Directory `release-producer-rpi5-2026-12-13/`. The work directory's name is `<work-dir>` in the text above; the raw files keep the random `mktemp` name, which identifies nothing.

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM driver names and the wrapper's `fence-caps` exit code |
| `fence-caps.txt` | the wrapper's `fence-caps` (default `card0`, `v3d`): `Not supported` |
| `fence-caps-card1.txt` | `drm-harness fence-caps --device /dev/dri/card1`, exit code last line |
| `out-fence-timing.txt` | `drm-harness out-fence-timing --device /dev/dri/card1 --frames 120`, exit code last line |
| `out-fence-timing-summary.txt` | `scripts/out-fence-timing-summary.py` output (host) |
| `display-guard-out-fence-timing.txt` | guard stop and restore lines around the out-fence-timing run |
| `run-output.txt` | the release-producer run's stdout and stderr (producer lines included) |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | wrapper lines outside `run-output.txt` (the two `DISPLAY-GUARD` lines, wrapper exit) |
| `board-run-wrapper-attempt1.txt` | the failed first wrapper attempt (guard not executable) |
| `summary.txt` | `scripts/release-producer-summary.py` output (host) |
| `dmesg.txt` | new kernel messages during the run (none) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the wrapper's exit trap |
