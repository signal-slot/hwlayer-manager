# Pending release-fence producer run on nanopc-t6-2 (RK3588, rockchip VOP2): no output, nothing measured, observed 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Run of the external-producer release-fence path with the opt-in `--early-release` on the second NanoPC-T6 (board `date -u` 2026-12-13), per `release-producer-pending-procedure.md`. The harness stopped before any frame: it found no connected output, so no release fence was sent, received or waited on. This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `release-producer-pending-nanopc-t6-2-2026-12-13/`. Addresses, host names and serial numbers are not in it.

**Short result (observed 2026-12-13).** No output, nothing measured. The harness printed `error scenario=rotate message="no connected output"` and `VERDICT rotate FAIL no connected output`; the summary script printed `RELEASE_PRODUCER_VERDICT FAIL` because there is no `producers` line. `received_pending_on_receipt=0` here means no fence was received at all (`fences_received=0`), not that fences arrived signalled. The blocking branch of the producer wait was not exercised. No mode or connector was forced.

## What was run

Card `card0` (`rockchip-drm`; `card1` is `panthor`), in one `mktemp -d` work directory under `/tmp` as the lease login, observed 2026-12-13:

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --early-release --device /dev/dri/card0 rotate --frames 600 --buffers 3
```

- Exit code: harness `1 `(`exit-status.txt`), wrapper exit 1 (observed 2026-12-13; the wrapper's exit code is not in `board-run-wrapper.txt`, it was read from the shell).
- Commit: `08046ea738ad0d13f1932e3940ec4a2aa94e2e02` (tip of `main` of this work), built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`: static `aarch64-unknown-linux-musl` binary of 1895240 bytes, sha256 `c8e9de9dfa567dec476dea5f6e51984ef0eee0113e46caa89b89398d6a96057e`. The tree contains `--early-release` in `tools/drm-harness` and `received_pending_on_receipt` in `scripts/release-producer-summary.py`.
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt` on the host, exit 1, output in `summary.txt`.
- `drm-harness fence-caps --device /dev/dri/card0`: exit 0, `fence-caps-card0.txt`. `--device /dev/dri/card1`: exit 1, "Not supported (os error 95)" (`fence-caps-card1.txt`; `panthor` is the GPU, not a display card).

## Environment

| Item | Value |
| --- | --- |
| Board | NanoPC-T6 LTS (RK3588, rockchip VOP2), observed 2026-12-13 |
| Kernel version | `6.18.65-current-rockchip64` (Armbian), observed 2026-12-13 |
| DRM driver | `rockchip-drm` on `card0` (harness `driver=rockchip`); `card1` is `panthor`, observed 2026-12-13 |
| Connectors | sysfs `card0-HDMI-A-1` and `card0-HDMI-A-2`: both `disconnected`, read before the run, observed 2026-12-13 |
| `fence-caps` | `OUT_FENCE_PTR yes` on both CRTCs (81, 82); `IN_FENCE_FD yes` on the eight planes, observed 2026-12-13 |
| Display stack | stopped and restored by `scripts/display-guard.sh` through the wrapper; both guard lines were `DISPLAY-GUARD none` (no display unit managed), observed 2026-12-13 |

## Observed figures

Observed 2026-12-13. Nothing was measured: the run stopped before the first frame.

| Figure | Value | Observed |
| --- | --- | --- |
| Release fences received (`fences_received`) | 0 | observed 2026-12-13 |
| Received pending on receipt (`received_pending_on_receipt`) | 0 (no fence received) | observed 2026-12-13 |
| Waits (`waits`, `waits_on_pending`) | 0, unknown | observed 2026-12-13 |
| `pending_wait_us_max`, `pending_wait_us_median` | none, none | observed 2026-12-13 |
| `release_fences_passed_on`, `releases_passed_on`, `problems`, `early_release`, `early_releases` | unknown (no `producers` line) | observed 2026-12-13 |
| Harness scenario verdict | `rotate:FAIL` | observed 2026-12-13 |

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=unknown release_fences_passed_on=unknown fences_received=0 received_signalled_on_receipt=0 waits=0 waits_signalled=0 waits_unsignalled=0 wait_us_max=none wait_us_median=none unwaited=0 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=unknown scenario_verdicts=rotate:FAIL received_pending_on_receipt=0 waits_on_pending=unknown pending_wait_us_max=none pending_wait_us_median=none early_release=unknown early_releases=unknown
RELEASE_PRODUCER_VERDICT FAIL no `producers` line (run cut short, or not --producers external)
```

Harness verdict line, verbatim from `run-output.txt` (observed 2026-12-13):

```
VERDICT rotate FAIL no connected output
```

## Verdict

**No output, nothing measured**, observed 2026-12-13. The harness verdict is FAIL for the reason "no connected output", and the summary verdict is FAIL as printed above. This is the absence of a sink, not a defect found in the release-fence path. Whether the producer waits on a pending fence on this board is still open.

## What this does not show

- Portability evidence only. It claims nothing about M1, M2 or M3.
- No fence was received, so nothing about pending fences, wait time or the blocking branch of the wait on this board.
- One board, one attempt, one kernel. No picture was checked. Not measured: any output, `out-fence-timing` (not run).
- To get a measurement a display must be connected to the board, which this session did not and may not arrange; no mode or connector was forced.

## Leaving the board as found

- Not rebooted; no boot chain or display configuration change; nothing installed, loaded or mounted (observed 2026-12-13).
- Guard lines `DISPLAY-GUARD none` before and after (`board-run-wrapper.txt`); no `drm-harness` process was left; the work directory was removed (`ls /tmp` afterwards had the entries of `board-tmp-before.txt`) (observed 2026-12-13).
- `dmesg.txt` is empty: no new kernel line.

## Raw files

Directory `release-producer-pending-nanopc-t6-2-2026-12-13/`. The work directory's name is replaced by `<work-dir>` in the `/tmp` listings.

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM driver names |
| `fence-caps.txt` | the wrapper's `fence-caps` |
| `fence-caps-card0.txt`, `fence-caps-card1.txt` | `fence-caps --device /dev/dri/cardN`, exit code last line |
| `run-output.txt` | stdout and stderr of the run |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | wrapper output (guard lines) |
| `pending-counts.txt` | counts made by the wrapper (all zero) |
| `summary.txt` | summary script output (host) |
| `dmesg.txt` | new kernel messages during the run (none) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the exit trap |
