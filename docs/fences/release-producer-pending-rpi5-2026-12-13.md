# Pending release-fence producer run on rpi5 (BCM2712, vc4), observed 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Run of the external-producer release-fence path (X-10 item (4)) on the Raspberry Pi 5 with `--early-release`: the harness sends `Released` with its release fence right after the replacing commit returns, before the latch, so the producer has to wait on a fence that has not signalled yet. The 2026-12-13 run without that option reported 1198 of 1198 already signalled on receipt. All figures below are observed 2026-12-13 (board `date -u` 2026-12-13). This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-pending-rpi5-2026-12-13/`.

**Short result (observed 2026-12-13).** `RELEASE_PRODUCER_VERDICT PASS`: 1198 fences sent and received, all 1198 pending on receipt, 1198 waits on a pending fence, all signalled; the median wait was 15986 µs and the maximum 16181 µs, about one 60 Hz refresh period (16666 µs).

## What was run

The pinned line from `scripts/release-producer-summary-README.md`, card `card1` (the vc4 display card; `card0` is `v3d`), in one `mktemp -d` work directory under `/tmp` as the ordinary lease user, without sudo, observed 2026-12-13:

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --early-release --device /dev/dri/card1 rotate --frames 600 --buffers 3
```

- Exit code: 0 (`exit-status.txt`; wrapper exit 0, last line of `board-run-wrapper.txt`), observed 2026-12-13.
- Commit: `30b1a46817789efaacb6e9b9bc8ca91fd2457ec8` (tip of `main`), built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`: static `aarch64-unknown-linux-musl` binary of 1892232 bytes.
- `chmod +x` was applied to `drm-harness`, `release-producer-board-run.sh` and `display-guard.sh` before the run.
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt > summary.txt` on the host.
- Comparison run, same command without `--early-release`, into `./out-baseline` (raw files in `baseline/`), exit 0, wrapper exit 0, observed 2026-12-13.

## Environment

| Item | Value |
| --- | --- |
| Board | Raspberry Pi 5 (BCM2712), observed 2026-12-13 |
| Kernel version | `6.18.50+rpt-rpi-2712`, observed 2026-12-13 |
| DRM driver | `vc4` on `card1` (harness `session ... driver=vc4`); `card0` is `v3d`, observed 2026-12-13 |
| Card and output | `/dev/dri/card1`, `HDMI-A-1` connected, output id 94, 1920x1080, `refresh_mhz=60000`, observed 2026-12-13 |
| `fence-caps` | `OUT_FENCE_PTR yes` on the CRTCs listed, including CRTC 94 used (`fence-caps-card1.txt`, exit 0), observed 2026-12-13 |
| Display stack | stopped and restored with `scripts/display-guard.sh`; both guard lines were `DISPLAY-GUARD none` (no display unit active, nothing stopped or restored); the five display units were `inactive` afterwards, observed 2026-12-13 |

The wrapper's own `fence-caps` step calls the harness without `--device`, opens `card0` (`v3d`) and fails (`fence-caps.txt`, `fence-caps exit: 1` in `environment.txt`), as on the 2026-12-13 pages; it has no effect on the run.

## Observed figures

Counts from `summary.txt`, observed 2026-12-13. The middle column is the baseline run without `--early-release` (`baseline/summary.txt`), observed 2026-12-13.

| Figure | `--early-release` | Baseline | Observed |
| --- | --- | --- | --- |
| Fences sent (`release_fences_passed_on`) | 1198 | 1198 | observed 2026-12-13 |
| Fences received (`fences_received`) | 1198 | 1198 | observed 2026-12-13 |
| `received_pending_on_receipt` | 1198 | 0 | observed 2026-12-13 |
| `received_signalled_on_receipt` | 0 | 1198 | observed 2026-12-13 |
| `waits` | 1198 | 1194 | observed 2026-12-13 |
| `waits_on_pending` | 1198 | 0 | observed 2026-12-13 |
| `waits_signalled` / `waits_unsignalled` | 1198 / 0 | 1194 / 0 | observed 2026-12-13 |
| `pending_wait_us_max` | 16181 | none | observed 2026-12-13 |
| `pending_wait_us_median` | 15986 | none | observed 2026-12-13 |
| `wait_us_max` / `wait_us_median` | 16181 / 15986 | 9 / 2 | observed 2026-12-13 |
| `early_release` / `early_releases` | on / 1198 | off / 0 | observed 2026-12-13 |
| `unwaited` | 0 | 4 | observed 2026-12-13 |
| `double_fence`, `double_release` | 0, 0 | 0, 0 | observed 2026-12-13 |
| `orphan_waits`, `release_fence_error`, `producer_refused`, `problems` | 0, 0, 0, 0 | 0, 0, 0, 0 | observed 2026-12-13 |
| `releases_passed_on` | 1204 | 1204 | observed 2026-12-13 |
| `scenario_verdicts` | `rotate:PASS` | `rotate:PASS` | observed 2026-12-13 |

`pending-counts.txt` (wrapper count from `run-output.txt`, observed 2026-12-13): `release_fences_received=1198`, `signalled_on_receipt_no=1198`, `waits=1198`, `waits_was_pending_yes=1198`, `pending_wait_us_max=16181`.

Observed 2026-12-13: the 1198 early releases equal 2 × (600 − 1), as expected for two layers. With `--early-release` every fence was pending when the producer got it and every wait started on a pending fence; no wait ran to its limit. Every fence was waited on (`unwaited=0`), because the early release lets the producer redraw straight away.

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=0 waits=1198 waits_signalled=1198 waits_unsignalled=0 wait_us_max=16181 wait_us_median=15986 unwaited=0 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS received_pending_on_receipt=1198 waits_on_pending=1198 pending_wait_us_max=16181 pending_wait_us_median=15986 early_release=on early_releases=1198
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1198 waited signalled, 0 unwaited
```

Harness verdict line (observed 2026-12-13):

```
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks
```

## Verdict

The verdict line is in the summary block above (observed 2026-12-13).

PASS, observed 2026-12-13: the producers did block on release fences that had not signalled when received, and each fence signalled (about one refresh period after receipt) with no double fence or double release.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run per mode, one kernel, 600 frames (observed 2026-12-13); nothing about other boards, kernels or frame counts.
- Risk, not observed: if a commit were dropped after an early release, the producer would have been told of the release before the flip; the fence still guards the actual write. No frame was dropped (`0 dropped`, observed 2026-12-13).
- Not measured: latency under load, the picture on screen (no camera or KVM used), any output other than `HDMI-A-1`, the order inside the kernel of fence signal and page flip.
- Not measured: a vkms VM run of this scenario.

## Leaving the board as found

- All guard lines were `DISPLAY-GUARD none`; no display unit was active before or after, observed 2026-12-13.
- `dmesg.txt` is empty: no new kernel line during the run, observed 2026-12-13.
- The work directory was removed; `ls /tmp` then showed only the two `systemd-private-*` entries, and no `drm-harness` process remained. The board was not rebooted and no boot, kernel, device-tree or display configuration was changed.

## Raw files

Directory `release-producer-pending-rpi5-2026-12-13/`. The work directory is `<work-dir>` in the text above.

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM driver names, the wrapper's `fence-caps` exit code |
| `fence-caps.txt` | the wrapper's `fence-caps` (default `card0`, `v3d`): not supported |
| `fence-caps-card1.txt` | `drm-harness fence-caps --device /dev/dri/card1`, exit code last line |
| `run-output.txt` | the run's stdout and stderr |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | the wrapper's stdout and stderr, with the `DISPLAY-GUARD` lines and wrapper exit |
| `pending-counts.txt` | the wrapper's pending counts |
| `summary.txt` | `scripts/release-producer-summary.py` output (host) |
| `dmesg.txt` | new kernel messages during the run (none) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the wrapper exit |
| `baseline/` | the same files for the run without `--early-release` |
