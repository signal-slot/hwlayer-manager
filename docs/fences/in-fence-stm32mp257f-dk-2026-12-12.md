# In-fence board run on STM32MP257F-DK (LTDC, `stm32-display`), observed 2026-12-12

One `drm-harness fences` session (scenarios F1 to F4 of
[`imx95-board-check-design.md`](imx95-board-check-design.md) §4) on the
STM32MP257F-DK (STM32MP257, ST `stm` LTDC), plan #425 item
`board-stm32mp257f-dk`, X-10 item (1). All results below are observed
2026-12-12 (board `date -u` read `Wed Dec 9 13:54 UTC 2026`; the board clock is
not synchronised and is three days behind the host date) unless tagged
otherwise. This is portability evidence only: it never counts toward M1, M2 or
M3.

**Short result.** No fence was taken. The running kernel has no `sw_sync`
(`# CONFIG_SW_SYNC is not set`; debugfs is mounted but has no `sync/`
directory), so F1, F2, F3a and F4 are BLOCKED `no fence source`, the valid
outcome of the source rule. F3b (bad descriptors), which needs no fence source,
PASSED: the driver refused a negative, a closed and a non-`sync_file`
`IN_FENCE_FD` with `EINVAL` and frame A stayed. `fence-caps` shows every plane
listing `IN_FENCE_FD`. The screen was not observed.

Evidence directory: `3ec4792b:docs/fences/in-fence-stm32mp257f-dk-2026-12-12/` (the run's files were removed from the repository on 2026-12-21; only [`fence-caps.txt`](in-fence-stm32mp257f-dk-2026-12-12/fence-caps.txt) is still here).

| File | What |
| --- | --- |
| `source-facts.txt` | read-only fence-source facts |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` output and `exit=0` |
| `harness.log` | the `fences` run, with `exit=3` on its last line (work-directory name replaced by `<dir>`) |
| `trace.log`, `trace-check.txt` | the `--trace` file (13 lines) and on-board `drm-harness trace-check` output |
| `run-output.txt` | the ssh output of the session: display-guard `detect`, `stop`, `restore` lines and exit codes, unit states |
| `dmesg.txt` | kernel messages around the run |
| `console.txt` | note on the serial console |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` on the board before the copy and after removing the work directory |

## Build and board

- Commit: `d57ef408cb99d2feb866513f8222bc5def8893d7` (tip of `main`), built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes, sha256
  `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`, checked
  again on the board after the copy).
- Board: STMicroelectronics STM32MP257F-DK Discovery Board
  (`/proc/device-tree/model`), kernel `6.6.129` (ST OpenSTLinux).
- Card: `/dev/dri/card0`, driver `stm` (harness `session ... driver=stm`), the
  only card. Connector `HDMI-A-1` connected, CRTC 41, 1920x1080,
  `refresh_mhz=60000`, `clock_khz=148500`.
- Planes: 34 (primary), 42 and 49 (overlays), every one `IN_FENCE_FD yes`;
  CRTC 41 `OUT_FENCE_PTR yes` (`fence-caps`, exit 0). The frames used planes 34
  and 42.
- User: root. Work directory: one `mktemp -d` under `/tmp`, removed afterwards.

## Fence source

Read-only facts (`source-facts.txt`): debugfs is mounted at `/sys/kernel/debug`
(mode `drwx------ root`); `/sys/kernel/debug/sync/` does not exist;
`/proc/config.gz` says `CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`,
`CONFIG_DEBUG_FS=y`. Nothing was mounted, no module was loaded, nothing in
kernel, DRM, udev or seat configuration was changed. The harness lines:

```
FENCE-SOURCE none reason=node-missing
FENCE-WRITEBACK absent (not used)
```

Had `sw_sync` existed, a PASS on hold or signal would be from a software
timeline, **not a producer**; here there is no such PASS.

## Command

As root on the board, after `display-guard.sh stop` (observed 2026-12-12):

```
./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace.log fences
```

Exit 3 (none failed, some BLOCKED). Defaults `--hold-ms 5000` and `--repeats
20` were not used since the fenced scenarios were BLOCKED.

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

F3b records, verbatim:

```
fence_badfd case=negative value=-2 path=test-only refused=true result=EINVAL
fence_badfd case=closed value=7 path=test-only refused=true result=EINVAL
fence_badfd_engine error=Backend(Platform(22))
fence_badfd case=not-sync-file value=7 path=engine refused=true result=EINVAL
fence_badfd_result a_stayed=true b_usable=yes
```

A closed descriptor gives `EINVAL`, not `EBADF`, as on the Raspberry Pi 4 page.
The fence-badfd PASS says the commit was refused and frame A stayed; it is not
a statement about waiting on a real fence.

- **F2 latency, F4 fields:** none; both were BLOCKED, no `fence_signal` or
  `fence_timeout` records.
- **Trace:** 13 lines; `drm-harness trace-check` on the board: `hdr 1`,
  `check 3`, `validate 3`, `commit 2`, `commit_ok 2`, `latched 2`,
  `released 2`, every other count 0, exit 0.
- `scripts/check-fence-order.sh` was not run: with no fence source there is no
  `FENCE-SIGNAL` line and so no order to check.

## §7 cause for each FAIL

No scenario FAILED, so no §7 cause applies. Whether LTDC's commit tail waits
on an `IN_FENCE_FD` stays open on this board until a kernel with a fence source
the harness can drive is available (see
[`stm32mp257-ltdc-source.md`](stm32mp257-ltdc-source.md)).

## Screen and console

Screen not observed: the KVM was not used, so there is no picture verdict.
The serial console was not read; kernel messages were taken over ssh
(`dmesg.txt`): the only lines at the tail are unrelated network notices, none
from DRM. ssh held throughout and the reset line was not used.

## Leaving the board as found

- display-guard restore lines (observed 2026-12-12), exit 0:
  `DISPLAY-GUARD restored seatd-weston.service active`,
  `DISPLAY-GUARD restored weston-graphical-session.service active`,
  `DISPLAY-GUARD restored display-manager.service active`. `stop` had stopped
  `display-manager`, `weston-graphical-session` and `seatd-weston` (exit 0);
  all three read `inactive` after stop and `active` after restore.
- `/tmp`: the entries before and after are identical; only the timestamp of
  `demo_launcher.lock` changed (Weston recreated it). Work directory removed;
  no `drm-harness` process left.
- Nothing mounted, no module loaded, the board was not rebooted.

## What would make this board take a fence

For the planner, not done here: a kernel built with `CONFIG_SW_SYNC=y`
(debugfs is already mounted), or another fence source the harness can drive.
