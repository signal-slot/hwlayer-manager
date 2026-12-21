# In-fence board run on NanoPC-T6 (RK3588, VOP2), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One `drm-harness fences` session (scenarios F1 to F4 of
[`imx95-board-check-design.md`](imx95-board-check-design.md) §4) on the
NanoPC-T6 with a connected output (the first board of the pair; the sister
board is [`in-fence-nanopc-t6-2-2026-12-12.md`](in-fence-nanopc-t6-2-2026-12-12.md)),
plan #424 item `board-nanopc-t6`. All results below are observed 2026-12-12
(board `date -u`, run 18:20Z) unless tagged otherwise. This is
portability evidence only: it never counts toward M1, M2 or M3.

**Short result.** No fence was taken. The kernel has no `sw_sync`
(`CONFIG_SW_SYNC` is not set, no `sync/` directory under debugfs), so
fence-hold, fence-signal, fence-error and fence-timeout are BLOCKED
`no fence source`, the valid outcome of the source rule. fence-badfd, which
needs no fence source, PASSED: negative, closed and not-sync_file
`IN_FENCE_FD` values were all refused with errno 22 and frame A stayed. The
board is the one with a connected `HDMI-A-1` (1920x1080 at 60 Hz).

Evidence directory: `in-fence-nanopc-t6-2026-12-12/`.

| File | What |
| --- | --- |
| `source-facts.txt` | read-only fence-source and board facts |
| `run-output.txt` | ssh output of the whole session: display-guard detect/stop/restore with exit codes, `fence-caps`, exit codes of the four harness runs |
| `harness.log` | the `fences` run (scrubbed) |
| `trace.log`, `trace-check.txt` | the `--trace` file (13 lines) and `drm-harness trace-check` on the board |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` on the board before the work directory was made and after it was removed |
| `after.txt` | state after the run |

## Build and board

- Commit: `4dde8034298a58322b34a752120b02d7ef7bd9cb` (tip of `main`), built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes, sha256
  `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`, checked
  again on the board after the copy).
- Board: FriendlyElec NanoPC-T6, Armbian, kernel `6.18.55-current-rockchip64`.
- Card `/dev/dri/card0`, driver `rockchip-drm` (`card1` is `panthor`, the GPU).
  Connectors: `HDMI-A-1` connected, `HDMI-A-2` disconnected (sysfs `status`).
  Output used: `HDMI-A-1`, CRTC 81, 1920x1080, `refresh_mhz=60000`,
  `clock_khz=148500`; `master=yes`.
- `fence-caps` (exit 0): planes 33, 39, 45, 51, 57, 63, 69, 75 all
  `IN_FENCE_FD yes`; CRTCs 81 and 82 `OUT_FENCE_PTR yes`.
- User: root. One `mktemp -d` work directory under `/tmp`.

## Fence source

Read-only facts (`source-facts.txt`): debugfs is mounted at
`/sys/kernel/debug`; `/sys/kernel/debug/sync/sw_sync` is absent (checked as
root, `sudo -n` the same); `/proc/config.gz` and the `/boot/config-*` file
both say `CONFIG_SYNC_FILE=y` and `# CONFIG_SW_SYNC is not set`. Nothing was
mounted, no module loaded, no kernel, DRM, udev or seat setting changed. The
kernel is the same release as the earlier
[`out-fence-nanopc-t6-2026-12-12.md`](out-fence-nanopc-t6-2026-12-12.md) run,
which did not check `sw_sync`; the sister board (`6.18.65`) had the same
config.

```
FENCE-SOURCE none reason=node-missing
FENCE-WRITEBACK absent (not used)
```

## Command

```
sh ./display-guard.sh stop <dir>/guard.state
./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace-fences.log --hold-ms 5000 fences
sh ./display-guard.sh restore <dir>/guard.state
```

Harness exit status 3 (the harness's code for no FAIL but some BLOCKED;
`SUMMARY passed=1 failed=0 blocked=4`).

## Verdicts

Every VERDICT and SUMMARY line, verbatim from `harness.log`:

```
VERDICT fence-hold BLOCKED no fence source
VERDICT fence-signal BLOCKED no fence source
VERDICT fence-error BLOCKED no fence source
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout BLOCKED no fence source
SUMMARY passed=1 failed=0 blocked=4
```

- **fence-badfd detail:** `fence_badfd case=negative value=-2 path=test-only
  refused=true result=EINVAL`; `case=closed value=7 path=test-only
  refused=true result=EINVAL`; `fence_badfd_engine error=Backend(Platform(22))`;
  `case=not-sync-file value=7 path=engine refused=true result=EINVAL`;
  `fence_badfd_result a_stayed=true b_usable=yes`. The PASS is not a
  `sw_sync` result: no fence source took part.
- **F2 latency and F4 fields:** none, both BLOCKED.
- **Trace:** `trace lines=13 failed=0`; `trace-check` on the board: `commit
  2`, `commit_ok 2`, `commit_err 0`, `latched 2`, `released 2`, `dropped 0`,
  `latch_timeout 0`, `device_lost 0`, exit 0.
- No harness bug seen in this run.

## Screen and console

The KVM of this board was looked at once after the runs (observed
2026-12-12): it showed the board's text console, with the kernel log lines
from boot and from a NanoKVM USB re-attach about 3370 s after boot, and no
picture of frame A or B. It was not watched during the runs, so picture
verdicts are not observed; "frame A stayed" means the engine saw no latch of
B and no release of A. The serial console was not used and no `dmesg` line
appeared during the session (line count 916 before and after).

## Leaving the board as found

- `display-guard.sh detect` printed nothing (exit 0); `stop` printed
  `DISPLAY-GUARD none` (exit 0); `restore` printed `DISPLAY-GUARD none`
  (exit 0). No display unit was active, so none was stopped or needed
  restoring. `getty@tty1` was `active` after the run and `HDMI-A-1` still
  `connected`.
- `/tmp` listed before the copy and after removing the work directory: the
  two listings are identical except the mtime of `/tmp` itself.
- Nothing mounted, no module loaded, no reboot, no power control used.

## What this does not show

Not measured: any fence-hold, fence-signal, fence-error or fence-timeout
behaviour of VOP2 on this kernel (no fence source); the screen during the
runs. A kernel with `CONFIG_SW_SYNC=y` would be needed. The mainline
`IN_FENCE_FD` property is present on every plane (observed 2026-12-12).
