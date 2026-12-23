# In-fence board run on Armadillo-X2 (i.MX8M Plus, LCDIF), observed 2026-12-12

One `drm-harness fences` session (scenarios F1 to F4 of
[`imx95-board-check-design.md`](imx95-board-check-design.md) §4) on the
Atmark Techno Armadillo-X2 (i.MX8M Plus, `imx-drm` LCDIF), plan #425 item
`board-armadillo-x2`. All results below are observed 2026-12-12 unless
tagged otherwise. This is portability evidence only: it never counts toward
M1, M2 or M3.

**Short result.** No fence was taken. The kernel has no `sw_sync` (debugfs
is not built: `# CONFIG_DEBUG_FS is not set`), so F1, F2, F3a and F4 are
BLOCKED `no fence source`, the valid outcome of the source rule. F3b
(bad descriptors) is FAIL `no connected output`: both connectors read
`disconnected` and the harness had no output to commit on, so the bad-fd
refusal was not tried. This FAIL is the harness's own line, not a finding
about `imx-drm`. `fence-caps` shows `IN_FENCE_FD` on both planes and
`OUT_FENCE_PTR` on both CRTCs. I did not force a mode.

Evidence directory: `3ec4792b:docs/fences/in-fence-armadillo-x2-2026-12-12/` (the run's files were removed from the repository on 2026-12-21; only [`fence-caps.txt`](in-fence-armadillo-x2-2026-12-12/fence-caps.txt) is still here).
It holds no address, host name, serial path or farm id.

| File | What |
| --- | --- |
| `build.txt` | commit, sizes, sha256 |
| `source-facts.txt` | read-only board and fence-source facts |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` output and exit code |
| `harness.log` | the `fences` run, `exit=1` on the last line |
| `trace.log`, `trace-check.txt` | the `--trace` file (header only) and `trace-check` on the board |
| `run-output.txt` | display-guard lines and exit codes |
| `dmesg.txt` | kernel messages: none new during the run |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` before and after |

## Build and board

- Commit `d57ef408cb99d2feb866513f8222bc5def8893d7` (tip of `main`), built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes, sha256 `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`, checked again on the board after the copy) and `... -p composition-drm --example fence_chain` (814152 bytes, sha256 `c0b7ccdc903540ba0e776130d844eba167872dc18c4a01ed504489b805c2102b`, checked again).
- Board: Atmark-Techno Armadillo-X2 (i.MX8M Plus), Armadillo Base OS (OpenRC), kernel `6.12.105-0-at`; board `date -u` 19:47Z on 2026-12-12. Card `/dev/dri/card1`, driver `imx-drm` (`card0` is the Vivante `galcore`). Connectors `HDMI-A-1` and `LVDS-1`, both `disconnected` in sysfs before and after the run. The NanoKVM on the HDMI output returned no screenshot (twice), so no picture exists either.
- `fence-caps` (exit 0): planes 32 and 35 `IN_FENCE_FD yes`; CRTCs 34 and 37 `OUT_FENCE_PTR yes`.
- User: root over ssh, no sudo. Work directory: one `mktemp -d` under `/tmp`, removed afterwards.

## Fence source

Read-only facts (`source-facts.txt`): the kernel has `CONFIG_SYNC_FILE=y` and `# CONFIG_DEBUG_FS is not set`; `CONFIG_SW_SYNC` has no line in `/proc/config.gz` (it depends on `DEBUG_FS`). debugfs is not mounted and `/sys/kernel/debug` does not exist, so `/sys/kernel/debug/sync/sw_sync` does not exist. Nothing was mounted, no module loaded, no configuration changed. The harness line:

```
FENCE-SOURCE none reason=debugfs-not-mounted
FENCE-WRITEBACK absent (not used)
```

Had `sw_sync` existed, any PASS would be from a software timeline, **not a
producer**; here there is no PASS on F1 or F2.

## Command

```
./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace.log fences
```

Run after `display-guard.sh stop`. Exit 1 (F3b FAIL). Default `--hold-ms`
and `--repeats` were never used, since the fenced scenarios were BLOCKED.

## Verdicts

Every VERDICT and SUMMARY line, verbatim from `harness.log`:

```
VERDICT fence-hold BLOCKED no fence source
VERDICT fence-signal BLOCKED no fence source
VERDICT fence-error BLOCKED no fence source
VERDICT fence-badfd FAIL no connected output matches HDMI-A-1; no connectors are available
VERDICT fence-timeout BLOCKED no fence source
SUMMARY passed=0 failed=1 blocked=4
```

- F2 latency and F4 fields: none (no `fence_signal` or `fence_timeout` records).
- Trace: 1 line (header); `trace-check` on the board: `hdr 1`, every other count 0, exit 0.
- `check-fence-order` was not run: with no fence signalled there is no order to check.

## §7 cause for each FAIL

F3b: no output to commit on. Both connectors are `disconnected` in sysfs
(`imx-drm` logged "Cannot find any crtc or sizes" at boot) and the KVM
captured no picture, so no sink was detected. Not a driver result. A rerun
with a sink attached that the board detects would let F3b run, since it needs no fence source.

## Screen and console

Screen not observed: the NanoKVM screenshot failed on both tries (no HDMI
signal). The serial console was leased and not written to. Kernel messages
were taken over ssh: the full `dmesg` dump before display-guard and after
restore is identical (425 lines, `dmesg.txt`).

## Leaving the board as found

display-guard: the board runs OpenRC and has no `systemctl`. A read-only look (`rc-status`, `/etc/init.d`, `/etc/runlevels`, `ps`) found no display service and no compositor process (default runlevel: abos-web, armadillo-twin-agentd, avahi-daemon, buttond, chronyd, local, podman-atmark, reset_bootcount, sshd, zramswap). `detect` printed nothing (exit 0); `stop` and `restore` each printed `DISPLAY-GUARD no-systemd: units not managed` (exit 0), which means "display state not managed", not "confirmed active"; there was nothing to restore. The `run --drm-master` form printed the same line before and after the command (exit 0). Afterwards: `HDMI-A-1` still `disconnected`, no `drm-harness` process, `ls -la /tmp` identical to before (`board-tmp-before.txt`, `board-tmp-after.txt`; same entries, only the mtime of `/tmp` itself differs), board not rebooted. The `yakogl-kexec` directory does not exist on this boot and was not touched.

## What this does not show

Not measured: F1, F2, F3a, F4 (no fence source; needs a kernel with
`CONFIG_DEBUG_FS` and `CONFIG_SW_SYNC`); F3b (no connected output); any
picture. `fence-caps` is the only fence result on this board.
