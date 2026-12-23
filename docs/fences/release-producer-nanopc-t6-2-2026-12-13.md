# Release-fence producer run on nanopc-t6-2 (RK3588, VOP2), observed 2026-12-13

Attempted board run of the external-producer release-fence path (X-10 item (4)) on the second NanoPC-T6 (RK3588, rockchip VOP2), plan #428, item `board-nanopc-t6-2-release`. The run did not get as far as a frame: both HDMI connectors were disconnected, so `drm-harness` found no output to drive and stopped before it started any producer. All figures below are observed 2026-12-13 (board `date -u` 2026-12-13). This is portability evidence only: it claims nothing about M1, M2 or M3.

Evidence directory: `3ec4792b:docs/fences/release-producer-nanopc-t6-2-2026-12-13/` (the run's files were removed from the repository on 2026-12-21; only [`fence-caps.txt`](release-producer-nanopc-t6-2-2026-12-13/fence-caps.txt) is still here). Addresses, host names and serial numbers are not in it.

**Short result (observed 2026-12-13).** Not run, blocked by the board having no connected output. `scripts/release-producer-summary.py` has no BLOCKED branch for a harness that failed with `no connected output` before the `producers` line, so its output is the line below (`RELEASE_PRODUCER_VERDICT FAIL`, read as "no release-fence run took place"; nothing was sent or received). No mode was forced. `fence-caps` worked; `out-fence-timing` stopped on the same missing output.

```
RELEASE_PRODUCER_VERDICT FAIL no `producers` line (run cut short, or not --producers external)
```

## What was run

Pinned command line from `scripts/release-producer-summary-README.md`, card `card0` (`rockchip-drm`; `card1` is `panthor`, the GPU). One `mktemp -d` work directory under `/tmp` as root (the lease login), observed 2026-12-13:

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --device /dev/dri/card0 rotate --frames 600 --buffers 3
```

- Exit code: 1 (`exit-status.txt`; the wrapper also exited 1, `board-run-wrapper.txt`).
- Commit: `88355a06582c` (tip of `main` at the start of the session), built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`: static `aarch64-unknown-linux-musl` binary.
- Summary: `python3 -I scripts/release-producer-summary.py run-output.txt` on the host, exit 1, output in `summary.txt`.

## Environment

| Item | Value |
| --- | --- |
| Board | NanoPC-T6 (RK3588), second unit, observed 2026-12-13 |
| Kernel version | `6.18.65-current-rockchip64` (Armbian), observed 2026-12-13 |
| DRM driver | `rockchip-drm` on `card0` (harness `session ... driver=rockchip`); `card1` is `panthor`, observed 2026-12-13 |
| Connectors | `card0-HDMI-A-1` and `card0-HDMI-A-2` both `disconnected` (sysfs `status`, read before and after the run), observed 2026-12-13 |
| `fence-caps` | `OUT_FENCE_PTR yes` on both CRTCs (81, 82); `IN_FENCE_FD yes` on the eight planes (`fence-caps-card0.txt`, exit 0), observed 2026-12-13 |
| Display stack | no display unit was active. Both guard lines were `DISPLAY-GUARD none`: nothing was stopped or needed restoring. `getty@tty1` stayed `active`, observed 2026-12-13 |

## Observed figures

Summary counts line, verbatim (observed 2026-12-13; the verdict line is quoted above). All counts are 0 because no producer ran:

```
release_producer_summary releases_passed_on=unknown release_fences_passed_on=unknown fences_received=0 received_signalled_on_receipt=0 waits=0 waits_signalled=0 waits_unsignalled=0 wait_us_max=none wait_us_median=none unwaited=0 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=unknown scenario_verdicts=rotate:FAIL
```

Harness output, verbatim from `run-output.txt` (observed 2026-12-13):

```
error scenario=rotate message="no connected output"
VERDICT rotate FAIL no connected output
```

## fence-caps and out-fence-timing

Same session, observed 2026-12-13, same binary.

- `drm-harness fence-caps --device /dev/dri/card0`: exit 0, `fence-caps-card0.txt`. The run script's own `fence-caps` step also exited 0 (`fence-caps.txt`).
- `drm-harness out-fence-timing --device /dev/dri/card0 --frames 120` inside `display-guard.sh run --drm-master`: exit 1, `out-fence-timing.txt`. It printed `drm-harness out-fence-timing: /dev/dri/card0: no output` and no `VERDICT out-fence-timing` line (no records, so `out-fence-timing-summary.txt` holds only the summary tool's `no out_fence_timing records` message). Guard lines (`oft-guard.txt`): `DISPLAY-GUARD none`, `DISPLAY-GUARD none`, restore exit 0.

## Verdict

**Blocked, no result**, observed 2026-12-13. The tool line is `RELEASE_PRODUCER_VERDICT FAIL` (quoted above), but the cause is the setup, not the fence path: no output was connected, so no frame was committed and no release fence existed. Nothing is said about whether VOP2 on this board would pass. The in-fence page of this board (2026-12-12) found the same connectors disconnected. A rerun needs a display on HDMI-A-1 or HDMI-A-2.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- No release fence, no producer wait and no out-fence timing was observed (observed 2026-12-13). For this board's release-fence results see the other NanoPC-T6 page (`release-producer-nanopc-t6-2026-12-13.md`), a different board.
- Not measured: anything needing a connected output.

## Leaving the board as found

- No display unit was active before or after. `getty@tty1` stayed `active`, no `drm-harness` process was left, the board was not rebooted, no module was loaded or unloaded, and no mode was forced (observed 2026-12-13).
- `dmesg.txt` is empty: no new kernel line during the run.
- The work directory was removed. `ls /tmp` afterwards showed only the entries from `board-tmp-before.txt` (two `systemd-private-*` directories and `ts-install.log`). The work directory's name is dropped from the listings.

## Raw files

Directory `3ec4792b:docs/fences/release-producer-nanopc-t6-2-2026-12-13/` (the run's files were removed from the repository on 2026-12-21; only [`fence-caps.txt`](release-producer-nanopc-t6-2-2026-12-13/fence-caps.txt) is still here). The work directory's name is replaced by `<work-dir>`.

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM driver names, `fence-caps` exit code of the run script |
| `fence-caps.txt` | the run script's `drm-harness fence-caps` |
| `fence-caps-card0.txt` | `drm-harness fence-caps --device /dev/dri/card0`, exit code last line |
| `run-output.txt` | the harness run's stdout and stderr |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | wrapper lines not in `run-output.txt` (guard lines, wrapper exit) |
| `summary.txt` | `scripts/release-producer-summary.py` output (host) |
| `out-fence-timing.txt` | `out-fence-timing --frames 120` output, exit code last line |
| `out-fence-timing-summary.txt` | `scripts/out-fence-timing-summary.py` output (host) |
| `oft-guard.txt` | display-guard stop and restore lines around out-fence-timing |
| `dmesg.txt` | new kernel messages during the run (none) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the exit trap |
