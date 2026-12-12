# In-fence board run on Raspberry Pi 5 (BCM2712, vc4), observed 2026-12-12

One `drm-harness fences` session (scenarios F1 to F4 of
[`imx95-board-check-design.md`](imx95-board-check-design.md) §4) on the
Raspberry Pi 5 (BCM2712, vc4), plan #424 item `board-rpi5`. All results below
are observed 2026-12-12 (board `date -u` 18:12Z) unless tagged otherwise.
This is portability evidence only: it never counts toward M1, M2 or M3.

**Short result.** No fence was taken. The running kernel has no `sw_sync`
(`# CONFIG_SW_SYNC is not set`; debugfs is mounted but has no `sync/`
directory, also with `sudo -n`), so F1, F2, F3a and F4 are BLOCKED
`no fence source`, the valid outcome of the source rule. F3b (bad
descriptors), which needs no fence source, PASSED: vc4 refused a negative, a
closed and a non-`sync_file` `IN_FENCE_FD` with `EINVAL` and frame A stayed.
The screen was not observed, so every verdict comes from the log only.

Evidence directory: [`in-fence-rpi5-2026-12-12/`](in-fence-rpi5-2026-12-12/).

| File | What |
| --- | --- |
| `source-facts.txt` | read-only board and fence-source facts (model, kernel, debugfs, sw_sync, config, cards, connectors, display units) |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` output and `exit=0` |
| `harness.log` | the `fences` run, with `exit=3` on its last line (work-directory name replaced by `<dir>`) |
| `trace.log` | the `--trace` file (13 lines) |
| `trace-check.txt` | `drm-harness trace-check trace.log` on the board |
| `run-output.txt` | the ssh output of the session: display-guard `detect`, `stop`, `restore` lines and exit codes |
| `dmesg.txt` | kernel messages before and after the run (no new line) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` on the board before the copy and after removing the work directory |

The same session also ran `implicit` and `out-fence-timing`; those are on
[`implicit-sync-rpi5-2026-12-12.md`](implicit-sync-rpi5-2026-12-12.md).

## Build and board

- Commit: `ef608a9de401c8362a085df7868574aa97c5db46` (tip of `main`), built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes, sha256
  `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`, checked
  again on the board after the copy).
- Board: Raspberry Pi 5 Model B Rev 1.1 (`/proc/device-tree/model`), Raspberry
  Pi OS, kernel `6.18.50+rpt-rpi-2712`, the same as in
  [`out-fence-rpi5-2026-12-12.md`](out-fence-rpi5-2026-12-12.md).
- Card: `/dev/dri/card1`, driver `vc4` (harness `session ... driver=vc4`,
  sysfs driver `vc4-drm`, `master=yes`); `card0` is `v3d`.
- Connectors (sysfs): `HDMI-A-1` connected, `HDMI-A-2` disconnected,
  `Writeback-1` and `Writeback-2` `unknown`. Output used: connector
  `HDMI-A-1`, id 94, 1920x1080, `refresh_mhz=60000`, `clock_khz=148500`.
  The planned frames used plane 83 (primary) and plane 107 (overlay).
- `fence-caps` (exit 0): 56 planes, every one `IN_FENCE_FD yes`; CRTCs 59, 78,
  94 and 106, every one `OUT_FENCE_PTR yes`.
- User: the ordinary lease user; no sudo for the harness. `sudo -n` was used
  only for a read-only `ls` of the `sw_sync` path and for `dmesg`.
- Work directory: one `mktemp -d` under `/tmp`, removed afterwards.

## Fence source

Read-only facts (`source-facts.txt`): debugfs is already mounted at
`/sys/kernel/debug` (mode `drwxr-x--- root sudo`);
`/sys/kernel/debug/sync/` does not exist, also when listed with `sudo -n`;
`/proc/config.gz` does not exist; `/boot/config-6.18.50+rpt-rpi-2712` says
`CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`, `CONFIG_DEBUG_FS=y`.
Nothing was mounted, no module was loaded, nothing in kernel, DRM, udev or
seat configuration was changed.

The harness lines:

```
FENCE-SOURCE none reason=node-missing
FENCE-WRITEBACK present (not used)
```

The writeback connector is reported and, as decided in plan #413, not used as
a fence source.

## Command

On the board, in one work directory, as the lease user, after
`display-guard.sh stop` (it found no unit to stop):

```
./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace.log fences
```

Exit 3 (none failed, some BLOCKED). Default `--hold-ms 5000` and `--repeats
20`; neither was used since the fenced scenarios were BLOCKED. One run only.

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

A closed descriptor gives `EINVAL`, not `EBADF`, as on the Raspberry Pi 4
([`in-fence-rpi4-2026-12-12.md`](in-fence-rpi4-2026-12-12.md)). That matches
DRM core's `IN_FENCE_FD` handling as read from source in
[`drm-core-atomic-uapi.md`](drm-core-atomic-uapi.md); the match with this
6.18 kernel is inferred.

- **F2 latency:** none. F2 was BLOCKED: no `FENCE-SIGNAL` lines.
- **F4 fields:** none. F4 was BLOCKED.
- **Trace:** 13 lines; `trace-check` on the board: `hdr 1`, `check 3`,
  `validate 3`, `commit 2`, `commit_ok 2`, `latched 2`, `released 2`, every
  other count 0, exit 0. Harness: `trace lines=13 failed=0`.
- **check-fence-order:** not run; with no `FENCE-SIGNAL` line there is no
  order to check.

## §7 cause for each FAIL

No scenario FAILED, so no §7 cause applies. F1 was BLOCKED, not run: whether
vc4 holds a commit on an unsignalled `IN_FENCE_FD` on this kernel stays
unobserved until a fence source the harness can drive is present.

## Screen and console

Screen not observed. The KVM and the serial console of the board were leased
but not used: the verdicts come from the harness log and trace only, and
frame A and B pictures are not observed. Kernel messages were taken over ssh
(`dmesg.txt`): the last kernel line before display-guard started and the last
two lines after the run are the same, so no kernel line appeared during the
run. ssh held throughout.

## Leaving the board as found

- display-guard: `detect` printed nothing (exit 0); `stop` printed
  `DISPLAY-GUARD none` (exit 0, state file empty); `restore` printed
  `DISPLAY-GUARD none` (exit 0). No unit was stopped, so none had to be
  restored. Afterwards (observed 2026-12-12): `getty@tty1` `active`,
  display-manager, lightdm, gdm, sddm, greetd and weston `inactive` (as
  before), `HDMI-A-1` `connected`, no `drm-harness` process left.
- `/tmp`: the entries of `ls -la /tmp` before and after are identical; only
  the mtime of `/tmp` itself differs (the work directory was made and
  removed).
- Nothing mounted, no module loaded, the board was not rebooted.

## What this does not show

Not measured: F1, F2, F3a and F4 on this kernel (no fence source); the
picture on the screen; behaviour with a producer fence. What would make
this board take a fence: a kernel built with `CONFIG_SW_SYNC=y` (debugfs is
already on and mounted) or another fence source the harness can drive.
