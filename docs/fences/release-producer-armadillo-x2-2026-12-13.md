# Release-fence producer run on armadillo-x2 (i.MX8M Plus, imx-drm LCDIF), observed 2026-12-13

Attempt at the external-producer release-fence path (X-10 item (4)) on the Armadillo X2 (i.MX8M Plus, imx-drm LCDIF), plan #428, item `board-armadillo-x2-release`. With `drm-harness --producers external` the harness would send the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`. All figures below are observed 2026-12-13 (board `date -u` 2026-12-13). This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `3ec4792b:docs/fences/release-producer-armadillo-x2-2026-12-13/` (the run's files were removed from the repository on 2026-12-21; only [`fence-caps.txt`](release-producer-armadillo-x2-2026-12-13/fence-caps.txt) is still here). Addresses, host names and serial numbers are not in it.

**Short result (observed 2026-12-13).** The run did not start: both connectors read `disconnected`, so the harness stopped with `error scenario=rotate message="no connected output"` before any producer was started. No release fence was sent or received. `fence-caps` on `card1` (exit 0) lists `OUT_FENCE_PTR` and `IN_FENCE_FD`. I did not force a mode. The summary script prints `FAIL` because the log has no `producers` line; the harness's own reason is "no connected output", i.e. a missing sink, not a fence fault. Read the result as "no output, nothing measured".

## What was run

Pinned command line from `scripts/release-producer-summary-README.md`, card set to `card1` (`imx-drm`; `card0` is the Vivante `galcore`). One `mktemp -d` work directory under `/tmp` as root (the lease login), observed 2026-12-13:

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --device /dev/dri/card1 rotate --frames 600 --buffers 3
```

- Exit code: 1 (`exit-status.txt`; the wrapper also exited 1, `board-run-wrapper.txt`).
- Commit: `88355a06582ca8ea50030b9564629a9f545ddf31` (tip of `main`), built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`: static `aarch64-unknown-linux-musl` binary of 1880776 bytes.
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt` on the host, exit 1, output in `summary.txt`.
- No boot-chain, mode, kernel command line or display configuration was changed and the board was not rebooted.

## Environment

| Item | Value |
| --- | --- |
| Board | Atmark-Techno Armadillo-X2 (i.MX8M Plus), Armadillo Base OS (OpenRC), observed 2026-12-13 |
| Kernel version | `6.12.105-0-at`, observed 2026-12-13 |
| DRM driver | `imx-drm` on `card1` (harness `session ... driver=imx-drm`); `card0` is `galcore`, observed 2026-12-13 |
| Card and output | `/dev/dri/card1`; `HDMI-A-1` and `LVDS-1` both `disconnected` in sysfs before and after, observed 2026-12-13 |
| `fence-caps` | `fence-caps --device /dev/dri/card1` exit 0: `OUT_FENCE_PTR yes` on CRTCs 34 and 37, `IN_FENCE_FD yes` on planes 32 and 35 (`fence-caps.txt`), observed 2026-12-13 |
| Display stack | `display-guard.sh` printed `DISPLAY-GUARD no-systemd: units not managed` at stop and at restore (OpenRC, no `systemctl`): display state not managed, nothing stopped, nothing to restore, observed 2026-12-13 |
| NanoKVM | three screenshot calls (two before the `out-fence-timing` step, one just before the run) all returned "failed to capture screenshot": no picture, observed 2026-12-13 (`kvm-observation.txt`) |

## Observed figures

Counts from `summary.txt`, observed 2026-12-13. The run stopped before any producer ran, so the counts are zero or unknown.

| Figure | Value | Observed |
| --- | --- | --- |
| Release fences sent (`release_fences_passed_on`) | unknown (no `producers` line) | observed 2026-12-13 |
| Release fences received (`fences_received`) | 0 | observed 2026-12-13 |
| Received already signalled | 0 | observed 2026-12-13 |
| Waits / waits signalled / unsignalled | 0 / 0 / 0 | observed 2026-12-13 |
| `double_fence`, `double_release`, `orphan_waits`, `release_fence_error`, `producer_refused` | 0, 0, 0, 0, 0 | observed 2026-12-13 |
| Harness scenario verdict | `rotate:FAIL` ("no connected output") | observed 2026-12-13 |

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=unknown release_fences_passed_on=unknown fences_received=0 received_signalled_on_receipt=0 waits=0 waits_signalled=0 waits_unsignalled=0 wait_us_max=none wait_us_median=none unwaited=0 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=unknown scenario_verdicts=rotate:FAIL
RELEASE_PRODUCER_VERDICT FAIL no `producers` line (run cut short, or not --producers external)
```

Harness lines, verbatim from `run-output.txt` (observed 2026-12-13):

```
session scenario=rotate source=master device=/dev/dri/card1 driver=imx-drm master=yes profile=generic producers=external
error scenario=rotate message="no connected output"
VERDICT rotate FAIL no connected output
```

## fence-caps and out-fence-timing

Same session, observed 2026-12-13, same binary.

- `drm-harness fence-caps --device /dev/dri/card1`: exit 0, `fence-caps.txt`. The run script's own `fence-caps` step has no `--device`, opened `card0` (`galcore`) and printed `drm-harness fence-caps: /dev/dri/card0: Not supported (os error 95)`, exit 1 (`fence-caps-run-script.txt`, `environment.txt`). That is the wrong card for the script's default, not a fault of the board's display; it did not stop the run.
- `display-guard.sh run --drm-master <work-dir>/oft.state -- ./drm-harness out-fence-timing --device /dev/dri/card1 --frames 120`: exit 1, `out-fence-timing.txt`, guard lines in `out-fence-timing-guard.txt` (`no-systemd` twice). The harness printed `drm-harness out-fence-timing: /dev/dri/card1: no output` and no `VERDICT` line of its own.
- `python3 -I scripts/out-fence-timing-summary.py out-fence-timing.txt` on the host: `out-fence-timing.txt: no out_fence_timing records`, exit 1 (`out-fence-timing-summary.txt`).

Verdict, written from the output above (observed 2026-12-13):

```
VERDICT out-fence-timing BLOCKED no connected output (harness exit 1, "no output"; no frame presented)
```

No `fence_minus_flip_ns` or `kernel_fence_minus_flip_ns` figure exists for this board.

## Verdict

**Not run, blocked by the sink**, observed 2026-12-13: both connectors `disconnected`, no connected output, no release fence produced. The `RELEASE_PRODUCER_VERDICT` line above is the script's reading (`FAIL`, no `producers` line) of a log in which the harness refused to start; the cause is the missing sink. A rerun needs a sink that the board detects on `HDMI-A-1` (the KVM on the output gave no picture on 2026-12-12 and again on 2026-12-13).

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- One board, one attempt, one kernel (observed 2026-12-13). Nothing about other boards, kernels or frame counts.
- Not measured: whether the producer waits on a pending fence, any release fence at all, the out-fence timing, the picture on screen (no picture from the KVM), any output.

## Leaving the board as found

- `display-guard.sh` managed nothing (no `systemctl`); there was no display service to restore. `HDMI-A-1` and `LVDS-1` still `disconnected`, no `drm-harness` process left, board not rebooted, no module loaded, no mode forced (observed 2026-12-13).
- `dmesg.txt` is empty: no new kernel line during the run.
- The work directory was removed. `ls -la /tmp` afterwards showed only `.ICE-unix` and `.X11-unix`, as before. The work directory's name is dropped from the listings; `board-tmp-after.txt` also lists the wrapper's own `release-producer-fifo.<pid>` and `release-producer-guard.<pid>` files, taken at the exit trap, which were gone afterwards.

## Raw files

Directory `3ec4792b:docs/fences/release-producer-armadillo-x2-2026-12-13/` (the run's files were removed from the repository on 2026-12-21; only [`fence-caps.txt`](release-producer-armadillo-x2-2026-12-13/fence-caps.txt) is still here). The work directory's name is replaced by `<work-dir>`.

| File | What |
| --- | --- |
| `environment.txt` | board, kernel, DRM driver names, connector status, `fence-caps` exit codes |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1`, exit code last line |
| `fence-caps-run-script.txt` | the run script's `fence-caps` step on `card0`, exit 1 |
| `run-output.txt` | the harness run's stdout and stderr |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | wrapper lines not in `run-output.txt` (guard lines, wrapper exit) |
| `summary.txt` | `scripts/release-producer-summary.py` output (host) |
| `out-fence-timing.txt` | `out-fence-timing --frames 120` output, exit code last line |
| `out-fence-timing-summary.txt` | `scripts/out-fence-timing-summary.py` output (host) |
| `out-fence-timing-guard.txt` | guard lines around out-fence-timing |
| `kvm-observation.txt` | NanoKVM screenshot attempts and result |
| `dmesg.txt` | new kernel messages during the run (none) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the exit trap |
