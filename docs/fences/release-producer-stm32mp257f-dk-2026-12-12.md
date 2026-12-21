# Release-fence producer run on stm32mp257f-dk (STM32MP257F, LTDC), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Run of the external-producer release-fence path (X-10 item (4)) on one board: `drm-harness --producers external` sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`, and the producer waits for it to become readable before it draws into that buffer again. All figures below are observed 2026-12-12. This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-stm32mp257f-dk-2026-12-12/`.
Addresses, host names and serial numbers are not in it.

**Short result** (observed 2026-12-12): `RELEASE_PRODUCER_VERDICT PASS`.
The CRTC in use (41, `HDMI-A-1`) lists `OUT_FENCE_PTR`. The harness sent 1198
release fences and the two producers received 1198. Each of the 1194 waits
before a redraw found its fence signalled. No buffer got two fences and none
was released twice. The scenario `VERDICT rotate PASS`.

## What was run

Command on the board, as root, observed 2026-12-12. `release-producer-board-run.sh`
ran `fence-caps` first, then `display-guard.sh stop`, then the harness, then
`display-guard.sh restore`:

```sh
DISPLAY_GUARD=./display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --device /dev/dri/card0 rotate --frames 600 --buffers 3
```

This is the command line pinned in `scripts/release-producer-summary-README.md`.

- Exit code: harness 0 (`exit-status.txt`), run script 0, observed 2026-12-12.
- Commit: `162dfbd6cf926d34e1eb24b387eabb2f81b7e4bd` (tip of `main` when this item
  started). Built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`
  (1880776 bytes, static `aarch64-unknown-linux-musl`).
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt`,
  exit 0 (`summary.txt`).

## Environment

| Item | Value |
| --- | --- |
| Board | stm32mp257f-dk (STM32MP257F, LTDC); `/proc/device-tree/model`: STMicroelectronics STM32MP257F-DK Discovery Board |
| Kernel version | `6.6.129` (ST OpenSTLinux), observed 2026-12-12 |
| DRM driver | `stm32-display` (sysfs driver of card0; the harness session line reports `driver=stm`), observed 2026-12-12 |
| Card and output | `/dev/dri/card0` (the only card), CRTC 41, `HDMI-A-1` connected, 1920x1080 at 60 Hz, observed 2026-12-12 |
| `fence-caps` | `crtc 41: OUT_FENCE_PTR yes`; planes 34, 42 and 49 `IN_FENCE_FD yes`; exit 0, observed 2026-12-12 |
| Display stack | stopped and restored with `scripts/display-guard.sh`; `DISPLAY-GUARD stopped` and then `restored ... active` for `display-manager`, `weston-graphical-session` and `seatd-weston`; `systemctl is-active` gave `active` for all three after the run, observed 2026-12-12 |
| Planes used | 34 (primary, layer 0, 1920x1080) and 42 (overlay, layer 1, 960x540), 3 buffers each, observed 2026-12-12 |

Board clock: `date -u` on the board read Wed Dec 9 2026, three days behind the
host date used for this page and its file names (2026-12-12). The board has no
synchronised clock. This does not affect the counts.

## Observed figures

Counts from the run summary, observed 2026-12-12.

| Figure | Value | Observed |
| --- | --- | --- |
| `fences_sent` (`release_fences_passed_on`) | 1198 | observed 2026-12-12 |
| `fences_received` | 1198 (all 1198 already signalled on receipt) | observed 2026-12-12 |
| releases passed on (`releases_passed_on`) | 1204: 1198 with a fence, 6 `returned_unshown` | observed 2026-12-12 |
| waited on before the redraw (`waits`) | 1194 | observed 2026-12-12 |
| `fences_signalled_before_redraw` (`waits_signalled`) | 1194 of 1194; `waits_unsignalled` 0 | observed 2026-12-12 |
| signalled within the producer's wait limit | 1194 of 1194; longest wait 41 us, median 12 us (observed 2026-12-12) | observed 2026-12-12 |
| `unwaited` (fence received, buffer not drawn again before the end) | 4, counted, not a failure | observed 2026-12-12 |
| `buffers_with_two_fences` (`double_fence`) | 0 | observed 2026-12-12 |
| buffers released twice (`double_release`) | 0 | observed 2026-12-12 |
| `orphan_waits`, `release_fence_error`, `producer_refused`, `problems` | 0, 0, 0, 0 | observed 2026-12-12 |
| frames presented, dropped, missed vblanks | 600, 0, 0 | observed 2026-12-12 |

Producer lines `release_fence` and `release_fence_wait`: 1198 and 1194 in
`run-output.txt`; no wait ran to its limit (no `signalled=no` line), observed
2026-12-12. Both producers exited `status=ok` with `draws=600`.

The 6 releases without a fence are the `returned_unshown` buffers: the harness
reports them apart in the `producers` line, and the summary counts only
fenced releases as sent (observed 2026-12-12).

Summary output, verbatim (observed 2026-12-12):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=1198 waits=1194 waits_signalled=1194 waits_unsignalled=0 wait_us_max=41 wait_us_median=12 unwaited=4 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1194 waited signalled, 4 unwaited
exit: 0
```

## Verdict

PASS: every release fence sent was received, every wait before a redraw found
its fence signalled, and no buffer got two fences or was released twice,
observed 2026-12-12.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one run, one kernel; nothing about other boards, other kernels or other frame counts.
- Every fence was already signalled when the producer received it, so this run
  never saw a producer actually block on an unsignalled release fence.
- Not measured: latency under load, picture on screen (no camera or KVM), any output other than the one used.
- Not measured: the order inside the kernel of fence signal and page flip.
- Not cited yet from `status.md`, `sync-fences.md` or the X-10 row (left to a later step).

## Raw files

Directory `release-producer-stm32mp257f-dk-2026-12-12/`:

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM driver, `fence-caps` exit code |
| `fence-caps.txt` | `drm-harness fence-caps` output (default card0) |
| `run-output.txt` | the harness output, stdout and stderr (records, producer lines, VERDICT) |
| `exit-status.txt` | the harness exit code |
| `wrapper-output.txt` | the run script's own output: `run-output.txt` plus the `DISPLAY-GUARD` stop and restore lines |
| `summary.txt` | `release-producer-summary.py` output and its exit code |
| `dmesg.txt` | new kernel messages during the run: none (empty) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the stop and after the restore. The after list still shows the script's own fifo and guard-state files (removed right after the listing) and lacks `demo_launcher.lock`; a check after the run found `/tmp` the same as before |
