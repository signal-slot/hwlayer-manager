# In-fence board run on the reTerminal (CM4, BCM2711, vc4), observed 2026-12-12

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One `drm-harness fences` session (scenarios F1 to F4 of
[`imx95-board-check-design.md`](imx95-board-check-design.md) §4) on the Seeed
reTerminal (Raspberry Pi Compute Module 4, BCM2711, vc4), plan #424 item
`board-reterminal`. All results below are observed 2026-12-12 (board `date -u`
18:22Z to 18:23Z) unless tagged otherwise. This is portability evidence only:
it never counts toward M1, M2 or M3.

**Short result.** No fence was taken. The running kernel has no `sw_sync`
(`# CONFIG_SW_SYNC is not set`; debugfs is mounted but has no `sync/`
directory, also with `sudo -n`), so F1, F2, F3a and F4 are BLOCKED
`no fence source`, the valid outcome of the source rule. F3b (bad
descriptors), which needs no fence source, PASSED: vc4 refused a negative, a
closed and a non-`sync_file` `IN_FENCE_FD` with `EINVAL` and frame A stayed.
The screen was not observed: the KVM's tool server did not connect (see
"Screen and console"), so every verdict comes from the log only.

Evidence directory: [`in-fence-reterminal-2026-12-12/`](in-fence-reterminal-2026-12-12/).

| File | What |
| --- | --- |
| `source-facts.txt` | read-only board and fence-source facts |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` output and exit code |
| `harness-run.txt` | the `fences` run under `display-guard.sh run`, exit code, on-board `trace-check` |
| `trace.log` | the `--trace` file (13 lines) |
| `after-run.txt` | display-guard restore lines and exit codes, work directory content before removal, `/tmp` after, unit and connector states, `dmesg` tail |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` on the board before the copy and after removing the work directory |

## Build and board

- Commit: `4dde8034298a58322b34a752120b02d7ef7bd9cb` (tip of `main`), built with
  `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes, sha256
  `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`).
- Board: Raspberry Pi Compute Module 4 Rev 1.0 (`/proc/device-tree/model`), in
  a Seeed reTerminal.
- Kernel: `6.12.47+rpt-rpi-v8`, the same as on
  `board-regression-reterminal-2026-12-12.md`.
- Cards: `card0` is `vc4-drm` (harness `session ... driver=vc4`), `card1` is
  `v3d`. Connectors (sysfs) before the run: `DSI-1` connected, `HDMI-A-1`
  connected, `HDMI-A-2` disconnected, `Writeback-1` unknown. Output used:
  connector `HDMI-A-1`, CRTC 102, 1920x1080, `refresh_mhz=60000`,
  `clock_khz=148500`; `DSI-1` (720x1280) was connected and not selected. The
  frames used planes 91 (primary) and 127 (overlay).
- Planes: 60 planes (48 to 710), every one `IN_FENCE_FD yes`; CRTCs 59, 78, 90,
  102, 114, 126, every one `OUT_FENCE_PTR yes` (`fence-caps`, exit 0).
- User: the ordinary lease user (member of `video`); the harness ran without
  sudo. `sudo -n` was used only for a read-only `ls` of the debugfs `sync`
  path and for `dmesg`.

## Fence source

Read-only facts (`source-facts.txt`): debugfs is mounted at `/sys/kernel/debug`
(mode `drwxr-x--- root sudo`); `/sys/kernel/debug/sync/sw_sync` does not exist,
and `/sys/kernel/debug/sync/` does not exist either, also listed with
`sudo -n`; `/proc/config.gz` does not exist; `/boot/config-*` says
`CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`, `CONFIG_DEBUG_FS=y`.
Nothing was mounted, no module was loaded, nothing in kernel, DRM, udev or
seat configuration was changed. The harness lines:

```
FENCE-SOURCE none reason=node-missing
FENCE-WRITEBACK present (not used)
```

The writeback connector is reported and not used as a fence source. This is
the same result as on the Raspberry Pi 4 ([`in-fence-rpi4-2026-12-12.md`](in-fence-rpi4-2026-12-12.md));
a different kernel build (`6.12.47` here, `6.12.62` there) with the same
`SW_SYNC` setting.

## Command

On the board, in one `mktemp -d` work directory under `/tmp`, as the lease user:

```
sh ./display-guard.sh run --drm-master <dir>/g2.state -- \
  ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace.log fences
```

Exit 3 (none failed, some BLOCKED). Defaults `--hold-ms 5000` and
`--repeats 20`; neither was used, the fenced scenarios were BLOCKED.

## Verdicts

Every VERDICT and SUMMARY line, verbatim from `harness-run.txt`:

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

A closed descriptor gives `EINVAL`, not `EBADF`, as on the Pi 4 (observed
2026-12-12).

- **F2 latency:** none; F2 was BLOCKED. **F4 fields:** none; F4 was BLOCKED.
- **Trace:** 13 lines; `trace-check` on the board: `hdr 1`, `check 3`,
  `validate 3`, `commit 2`, `commit_ok 2`, `latched 2`, `released 2`, every
  other count 0, exit 0. Harness: `trace lines=13 failed=0`.
- `scripts/check-fence-order.sh` was not run: with no fence source there is no
  `FENCE-SIGNAL` line to order.

## §7 cause for each FAIL

No scenario FAILED, so no §7 cause applies. F1 was BLOCKED, not run: the
question of whether vc4's commit tail waits for an unsignalled in-fence stays
open on this board until a fence source the harness can drive exists.

## Screen and console

Screen not observed. The KVM that captures `HDMI-A-1` was leased, but its MCP
server failed to connect for the whole session (`502`, "Error POSTing to
endpoint ... NanoKVM <kvm-host> request failed ... Connection refused", cut
there by the tool; the host name is written `<kvm-host>`). No screenshot was
taken; picture verdicts for F1 start, F1 end and F2 after signal are not
observed (the scenarios were also BLOCKED). The serial console was leased but
not needed: ssh held throughout and no kernel message was expected. Kernel
messages were taken with `dmesg` over ssh after the run: the last lines of the
log (`after-run.txt`) are boot-time lines (about 10 to 14 s after boot) of the
ethernet and wifi drivers; no WARNING, BUG or error line was at the end of the
log. The line count before the run was not taken, so "no new lines" is
inferred from the tail, not counted.

## Leaving the board as found

- display-guard: `detect`, `stop` before the runs and `restore` after each
  printed `DISPLAY-GUARD none`, exit 0 (`after-run.txt`; `restore` was run on
  the state files of the first and the last guarded run, both empty). No unit
  was active: display-manager, lightdm, gdm, sddm, greetd, weston and
  slint-launcher (the unit the regression page checked by hand) were all
  `inactive` before and after; the getty of tty1 stayed `active`. So nothing
  was stopped and nothing had to be restored; the display stack was confirmed
  active as found.
- Connectors after: `DSI-1` connected, `HDMI-A-1` connected, `HDMI-A-2`
  disconnected, `Writeback-1` **connected** (it read `unknown` before the
  runs; the writeback connector's status changing after the harness opened
  the device was observed, not investigated). No `drm-harness` process left.
- `/tmp`: the listing after removing the work directory differs from the one
  before only in the modification time of `/tmp` itself
  (`board-tmp-before.txt`, `board-tmp-after.txt`).
- Nothing mounted, no module loaded, board not rebooted.

Observed 2026-12-12; not measured: any fence taking effect on vc4 (no source),
the picture, the vc4 behaviour of F1 on this kernel.
