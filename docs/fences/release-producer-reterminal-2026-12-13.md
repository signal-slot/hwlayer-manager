# Release-fence producer run on the reTerminal (CM4, BCM2711, vc4), observed 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

First board run of the external-producer release-fence path (X-10 item (4)) on the Seeed reTerminal (Raspberry Pi Compute Module 4, BCM2711, vc4). With `drm-harness --producers external`, the harness sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`, and the producer waits for it to become readable before it draws into that buffer again. `fence-caps` and `out-fence-timing --frames 120` were run in the same session. Plan #426, item `board-reterminal`. All figures below are observed 2026-12-13 (board `date -u` 01:10Z). This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-reterminal-2026-12-13/`.

**Short result (observed 2026-12-13).** `RELEASE_PRODUCER_VERDICT PASS`. The harness sent 1198 release fences and the producers received all 1198, each already signalled on receipt. 1194 were waited on before the redraw, all signalled. No buffer got two fences or two releases. `out-fence-timing` passed on 120 frames.

## What was run

Built on the host with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`: commit `2be4a91ca5ad` (tip of `main` when the item started), static `aarch64-unknown-linux-musl` binary of 1880776 bytes, sha256 `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93` (observed 2026-12-13). The binary and the two scripts were copied into one `mktemp -d` work directory under `/tmp` on the board and the ordinary lease user ran everything there, without sudo. The vc4 display card is `card0` (`card1` is `v3d`), so every command names `--device /dev/dri/card0`. Observed 2026-12-13:

```sh
./drm-harness fence-caps --device /dev/dri/card0
sh display-guard.sh stop <state>; ./drm-harness out-fence-timing --device /dev/dri/card0 --frames 120; sh display-guard.sh restore <state>
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --device /dev/dri/card0 rotate --frames 600 --buffers 3
```

- Exit codes (observed 2026-12-13): `fence-caps` 0, `out-fence-timing` 0, the wrapper 0, the harness 0 (`exit-status.txt`).
- `python3 -I scripts/release-producer-summary.py run-output.txt > summary.txt` on the host exited 0.
- A first attempt in the same session ran the wrapper before `display-guard.sh` had its execute bit (the copy dropped it): the wrapper printed `Permission denied`, refused to run the harness and exited 1. Nothing was run on the display in that attempt. The work directory was removed and the whole session was repeated with `chmod +x`; only the repeat is kept here.

## Environment

| Item | Value |
| --- | --- |
| Board | Raspberry Pi Compute Module 4 Rev 1.0 in a Seeed reTerminal, observed 2026-12-13 |
| Kernel version | `6.12.47+rpt-rpi-v8`, observed 2026-12-13 |
| DRM driver | `vc4` on `card0` (harness `session ... driver=vc4`); `card1` is `v3d`, observed 2026-12-13 |
| Output | `HDMI-A-1` (id 102, 1920x1080, 60 Hz) was selected by the harness; the DSI panel `DSI-1` (id 90, 720x1280) was listed and not selected, observed 2026-12-13 |
| `fence-caps` | 60 planes, all `IN_FENCE_FD yes`; CRTCs 59, 78, 90, 102, 114, 126 all `OUT_FENCE_PTR yes` (`fence-caps-card0.txt`, exit 0), observed 2026-12-13 |
| Display stack | stopped and restored with `scripts/display-guard.sh`; every guard line was `DISPLAY-GUARD none` (no display unit active), observed 2026-12-13 |

## DISPLAY-GUARD lines

Observed 2026-12-13. Around `out-fence-timing` (`guard-stop.txt`, `guard-restore.txt`): `DISPLAY-GUARD none`, exit 0, then `DISPLAY-GUARD none`, exit 0. Around the release-producer run (`board-run-wrapper.txt`): `DISPLAY-GUARD none` (stop) and `DISPLAY-GUARD none` (restore), wrapper exit 0. No unit was active, so none was stopped and none needed restoring. After the runs, `systemctl is-active` for display-manager, lightdm, gdm, weston and cage printed `inactive` for all five (`units-after.txt`), the same as before, and no `drm-harness` process was left.

## fence-caps and out-fence-timing

`out-fence-timing --frames 120`, observed 2026-12-13 (`out-fence-timing.txt`, `out-fence-timing-summary.txt`):

| Figure | Value | Observed |
| --- | --- | --- |
| frames / flips / fences | 120 / 120 / 120 | observed 2026-12-13 |
| `release_fences` / `release_missing` | 119 / 0 (frame 0 replaced nothing) | observed 2026-12-13 |
| `same_wakeup=yes` / `no` | 119 / 1 (frame 0) | observed 2026-12-13 |
| `fence_at_commit=yes` | 1 (frame 0, the modeset commit) | observed 2026-12-13 |
| `fence_minus_flip_ns` min / median / max (120 frames) | 0 / 0 / 11352 (frame 0) | observed 2026-12-13 |
| `kernel_fence_minus_flip_ns` min / median / max (120 frames) | 1 / 441 / 989 | observed 2026-12-13 |
| summary, frames 1 to 119: `kernel_fence_minus_flip_ns` n / min / median / p99 / max | 119 / 1 / 437 / 979 / 989 | observed 2026-12-13 |

The summary figures are counts and times, reported and not judged. The order inside the kernel of the page-flip event and the out-fence signal is not visible from user space. Verdict line, verbatim from `out-fence-timing.txt` (observed 2026-12-13):

```
VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)
```

## Observed figures (release producer)

Counts from `summary.txt`, observed 2026-12-13.

| Figure | Value | Observed |
| --- | --- | --- |
| Release fences sent (`release_fences_passed_on`) | 1198 | observed 2026-12-13 |
| Release fences received (`fences_received`) | 1198 | observed 2026-12-13 |
| Received already signalled (`received_signalled_on_receipt`) | 1198 | observed 2026-12-13 |
| Waited on before the redraw (`waits`) | 1194 | observed 2026-12-13 |
| Waits signalled (`waits_signalled`) / unsignalled (`waits_unsignalled`) | 1194 / 0 | observed 2026-12-13 |
| Received, buffer not drawn again before the end (`unwaited`) | 4 | observed 2026-12-13 |
| `double_fence`, `double_release` | 0, 0 | observed 2026-12-13 |
| `orphan_waits`, `release_fence_error`, `producer_refused`, `problems` | 0, 0, 0, 0 | observed 2026-12-13 |
| Releases passed on (`releases_passed_on`) | 1204 | observed 2026-12-13 |
| Wait time median / max (`wait_us`) | 11 µs / 65 µs | observed 2026-12-13 |
| Harness scenario verdict | `rotate:PASS` | observed 2026-12-13 |

The 1204 releases are 6 more than the 1198 fences: the harness line `producers ... returned_unshown=6` shows the 6 buffers still on screen or queued at the end were returned without a commit-made fence. Each producer drew 600 times and was released 602 times (`producer_exit`, `status=ok`), observed 2026-12-13. The 4 `unwaited` fences belong to the last releases; their buffers were not drawn again, so no wait was due. The wait times are the cost of polling a fence that was already signalled, not a signal latency.

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=1198 waits=1194 waits_signalled=1194 waits_unsignalled=0 wait_us_max=65 wait_us_median=11 unwaited=4 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1194 waited signalled, 4 unwaited
```

Harness verdict line, verbatim from `run-output.txt` (observed 2026-12-13):

```
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks
```

## Verdict

**PASS**, observed 2026-12-13. Every release fence the harness sent reached the producer as `SCM_RIGHTS`, and each was signalled before the producer drew into that buffer again. No buffer got two fences or two releases, and `rotate` passed. All 1198 fences were already signalled on receipt, so the run shows the fences are delivered and counted correctly; it does not show a producer blocking on a fence that is still pending.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run, one kernel, 600 frames (observed 2026-12-13). Nothing about other boards, kernels or frame counts.
- The producer never waited on a still-pending fence (0 unsignalled on receipt, observed 2026-12-13), so the blocking branch of the wait was not exercised.
- Not measured: the picture on screen (nothing captures the panel), the DSI panel as the driven output (the harness selected `HDMI-A-1`), latency under load.

## Leaving the board as found

- No display unit was active before or after the run (see the guard lines above), and no `drm-harness` process was left, observed 2026-12-13.
- `out/dmesg.txt` is empty: the kernel logged no new line during the run.
- The work directory was removed. `board-tmp-before.txt` lists `/tmp` before the first command and `out/board-tmp-after.txt` is the wrapper's listing at its exit trap (it still shows the wrapper's fifo and guard state file). The board was not rebooted.

## Raw files

Directory `release-producer-reterminal-2026-12-13/`. The work directory's name is replaced by `<work-dir>`.

| File | What |
| --- | --- |
| `fence-caps-card0.txt` | `drm-harness fence-caps --device /dev/dri/card0` (vc4), exit code last line |
| `guard-stop.txt`, `guard-restore.txt`, `guard.state` | display-guard lines and exit codes around `out-fence-timing`; the state file is empty |
| `out-fence-timing.txt` | the `out-fence-timing --frames 120` records, summary, VERDICT, exit code last line |
| `out-fence-timing-summary.txt` | `scripts/out-fence-timing-summary.py` output (host) |
| `board-run-wrapper.txt` | the wrapper's own lines (the two `DISPLAY-GUARD` lines) and its exit code |
| `run-output.txt`, `exit-status.txt` | the harness run's stdout and stderr, and its exit status |
| `out/environment.txt`, `out/fence-caps.txt` | kernel, DRM driver names; the wrapper's `fence-caps` step (default card, vc4) |
| `out/dmesg.txt`, `out/board-tmp-before.txt`, `out/board-tmp-after.txt`, `board-tmp-before.txt` | new kernel messages (none) and `/tmp` listings |
| `units-after.txt`, `date.txt` | display unit states after the runs; board `date -u` |
| `summary.txt` | `scripts/release-producer-summary.py` output (host) |
