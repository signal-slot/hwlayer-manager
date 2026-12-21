# In-fence board run on Raspberry Pi 4 (BCM2711, vc4), observed 2026-12-12

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One `drm-harness fences` session (scenarios F1 to F4 of
[`imx95-board-check-design.md`](imx95-board-check-design.md) §4) on the
Raspberry Pi 4 (BCM2711, vc4), plan #413 item `board-rpi4`. All results below
are observed 2026-12-12 (board `date -u` 01:42Z) unless tagged otherwise.
This is portability evidence only: it never counts toward M1, M2 or M3.

**Short result.** No fence was taken. The running kernel has no `sw_sync`
(`# CONFIG_SW_SYNC is not set`; debugfs is mounted but has no `sync/`
directory), so F1, F2, F3a and F4 are BLOCKED `no fence source`, the valid
outcome of the source rule. F3b (bad descriptors), which needs no fence
source, PASSED: vc4 refused a negative, a closed and a non-`sync_file`
`IN_FENCE_FD` with `EINVAL` and frame A stayed. No camera or KVM is attached,
so the screen was not observed and every verdict comes from the log only.

Evidence directory: [`in-fence-rpi4-2026-12-12/`](in-fence-rpi4-2026-12-12/).

| File | What |
| --- | --- |
| `source-facts.txt` | read-only fence-source facts (step 3) |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` output and exit code |
| `harness.log` | the `fences` run (with the display-guard lines) |
| `run-output.txt` | the ssh output of the run: display-guard exit code, the log, on-board `trace-check`, new `dmesg` lines, unit states after |
| `trace.log` | the `--trace` file |
| `check-fence-order.txt` | `scripts/check-fence-order.sh harness.log trace.log` output and exit code |
| `console.txt` | kernel messages during the run (serial console unavailable; `dmesg` over ssh instead) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` on the board before the copy and after removing the work directory |

## Build and board

- Commit: `a9f79a703fd121c76d387b81dfe739af0d6e1920` (tip of `main`), built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (static `aarch64-unknown-linux-musl`, 1743624 bytes).
- Board: Raspberry Pi 4 Model B Rev 1.4 (`/proc/device-tree/model`).
- Kernel: `6.12.62+rpt-rpi-v8`, the same as on 2026-12-08
  (`board-regression-rpi4-2026-12-08.md`).
- Card: `/dev/dri/card1`, driver `vc4` (harness `session ... driver=vc4`);
  `card0` is `v3d`.
- Connectors (sysfs): `HDMI-A-1` connected, `HDMI-A-2` disconnected,
  `Writeback-1` present. Output used: connector `HDMI-A-1`, CRTC 100,
  1080x1080, `refresh_mhz=60069`, `clock_khz=85500`.
- Planes: 60 planes (46 to 708), every one `IN_FENCE_FD yes`; CRTCs 57, 76,
  88, 100, 112, 124, every one `OUT_FENCE_PTR yes` (`fence-caps`, exit 0).
  The run's frames used planes 89 (primary) and 125 (overlay).
- User: the ordinary lease user (member of `video`). The harness ran without
  sudo; `sudo -n` was used only for read-only `ls` of the `sw_sync` path and
  for `dmesg`.
- No display unit was active: display-manager, lightdm, gdm, sddm, greetd and
  weston were all `inactive` before and after; `getty@tty1` stayed `active`.

## Fence source

Read-only facts (`source-facts.txt`): debugfs is already mounted at
`/sys/kernel/debug` (mode `drwxr-x--- root sudo`); `/sys/kernel/debug/sync/`
does not exist, also when listed with sudo; `/proc/config.gz` does not exist
(no `CONFIG_IKCONFIG_PROC`); `/boot/config-6.12.62+rpt-rpi-v8` says
`CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`, `CONFIG_DEBUG_FS=y`.
Nothing was mounted, no module was loaded, nothing in kernel, DRM, udev or
seat configuration was changed. This settles the two points that
[`in-fence-board-sources.md`](in-fence-board-sources.md) Q1 left inferred or
unknown for the Pi OS kernel: `SW_SYNC` is off (as inferred there) and
`DEBUG_FS` is on (unknown there).

The harness lines:

```
FENCE-SOURCE none reason=node-missing
FENCE-WRITEBACK present (not used)
```

The writeback connector is reported and, as plan #413 decided, not used as a
fence source.

## Command

On the board, in one `mktemp -d` work directory under `/tmp`, as the lease
user:

```
sh ./display-guard.sh run --drm-master <dir>/guard.state -- \
  ./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace.log fences
```

`display-guard.sh` exit 3 (the harness's exit status: none failed, some
BLOCKED). Default `--hold-ms 5000` and `--repeats 20`; neither was used
since the fenced scenarios were BLOCKED.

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

A closed descriptor gives `EINVAL`, not `EBADF`. That matches DRM core's
`IN_FENCE_FD` handling as read from source (v6.18) in
[`drm-core-atomic-uapi.md`](drm-core-atomic-uapi.md): a bad, closed or
non-`sync_file` descriptor all end in `-EINVAL`. The match with this
6.12 kernel is inferred.
After the three refusals, frame B committed unfenced and latched (trace
`sub=2`), and frame A's two buffers were released.

- **F2 latency:** none. F2 was BLOCKED: no `fence_signal` records, no
  `FENCE-SIGNAL` lines.
- **F4 fields:** none. F4 was BLOCKED: no `fence_timeout` records.
- **Trace:** 13 lines; `drm-harness trace-check` on the board: `hdr 1`,
  `check 3`, `validate 3`, `commit 2`, `commit_ok 2`, `latched 2`,
  `released 2`, every other count 0, exit 0. `trace lines=13 failed=0`.
- **check-fence-order** (host): `FENCE-ORDER malformed trace.log:0: no
  FENCE-SIGNAL line`, `FENCE-ORDER total=0 violations=0`, exit 1. With no
  fence source no signal was made, so there is no order to check. That is
  not an order violation.

## §7 cause for each FAIL

No scenario FAILED, so no §7 cause applies. In particular F1 was BLOCKED, not
run: the question raised by [`vc4-source.md`](vc4-source.md) (vc4's own commit
tail does not call `drm_atomic_helper_wait_for_fences`, so an unsignalled
fence may not hold the previous frame) stays open on this board until a
kernel with a fence source the harness can drive is available.

## Screen and console

Screen not observed. No camera or KVM is attached to this board, so no
picture was taken and the verdicts come from the log only. Picture verdicts
for F1 start, F1 end and F2 after signal: not observed (the scenarios were
also BLOCKED).

Serial console: leased but not usable. The serial service reported the
adapter first as closing the connection and then as busy with another client
connected outside the farm, both before and after the run. Nothing was read
from or written to it. Kernel messages were taken over ssh instead
(`console.txt`): `dmesg` printed no new line between just before
display-guard started and just after the harness ended. ssh held throughout,
so no console recovery was needed.

## Leaving the board as found

- display-guard restore line: `DISPLAY-GUARD none` (printed before and after
  the harness; the state file was empty). No unit was stopped, so none had
  to be restored. Afterwards: `getty@tty1` `active`, `HDMI-A-1` connected,
  no `drm-harness` process left.
- `/tmp`: `ls -la /tmp` before the copy and after removing the work directory
  are identical (`board-tmp-before.txt`, `board-tmp-after.txt`).
- No file was left outside `/tmp`, nothing mounted, no module loaded, the
  board was not rebooted.

## What would make this board take a fence

For the planner, not done here: a Pi OS kernel built with `CONFIG_SW_SYNC=y`
(debugfs is already on and mounted, so the harness's `auto` rule would then
find the node when run as a user that can open it), or another fence source
the harness can drive. That is what F1, the case of interest for vc4, needs.
