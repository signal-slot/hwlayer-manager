# Implicit-sync board run on Armadillo-X2 (i.MX8M Plus, LCDIF), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One `drm-harness implicit` session (scenarios `implicit-hold` and
`implicit-override`, built from [`implicit-sync.md`](implicit-sync.md)) on
the Atmark Techno Armadillo-X2, plan #425 item `board-armadillo-x2`. All
results below are observed 2026-12-12 unless tagged otherwise. This is
portability evidence only: it never counts toward M1, M2 or M3.

**Short result.** Both scenarios are BLOCKED `no fence source`. The kernel
has no debugfs and so no `sw_sync`; the harness has no way to put an
unsignalled write fence on a dma-buf, so neither the implicit hold nor the
override could be tried. A real result about this kernel image, not a failure
of `imx-drm` or of the harness. The same session's `out-fence-timing` could
not run (no connected output); see
[`out-fence-armadillo-x2-2026-12-12.md`](out-fence-armadillo-x2-2026-12-12.md).
The screen was not observed.

Evidence directory: `implicit-sync-armadillo-x2-2026-12-12/`.

| File | What |
| --- | --- |
| `build.txt` | commit, sizes, sha256 |
| `harness.log` | the `implicit` run, `exit=3` on the last line |
| `trace.log`, `trace-check.txt` | the `--trace` file (header only) and `trace-check` (both runs) |
| `fence-caps.txt` | `fence-caps --device /dev/dri/card1` and exit code |
| `source-facts.txt` | read-only board and fence-source facts |
| `run-output.txt` | display-guard lines and exit codes |
| `dmesg.txt` | no new kernel message |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` before and after |

The in-fence group of the same session is on
[`in-fence-armadillo-x2-2026-12-12.md`](in-fence-armadillo-x2-2026-12-12.md).

## Build and board

- Commit `d57ef408cb99d2feb866513f8222bc5def8893d7` (tip of `main`), built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes, sha256 `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`, checked again on the board after the copy) and `... -p composition-drm --example fence_chain` (814152 bytes, sha256 `c0b7ccdc903540ba0e776130d844eba167872dc18c4a01ed504489b805c2102b`, checked again).
- Board: Atmark-Techno Armadillo-X2 (i.MX8M Plus), Armadillo Base OS (OpenRC), kernel `6.12.105-0-at`; board `date -u` 19:47Z on 2026-12-12. Card `/dev/dri/card1`, driver `imx-drm` (`card0` is the Vivante `galcore`). Connectors `HDMI-A-1` and `LVDS-1`, both `disconnected` in sysfs before and after the run. The NanoKVM on the HDMI output returned no screenshot (twice), so no picture exists either.
- `fence-caps` (exit 0): planes 32 and 35 `IN_FENCE_FD yes`; CRTCs 34 and 37 `OUT_FENCE_PTR yes`.
- User: root over ssh, no sudo. Work directory: one `mktemp -d` under `/tmp`, removed afterwards.

## Fence source

Read-only facts (`source-facts.txt`): the kernel has `CONFIG_SYNC_FILE=y` and `# CONFIG_DEBUG_FS is not set`; `CONFIG_SW_SYNC` has no line in `/proc/config.gz` (it depends on `DEBUG_FS`). debugfs is not mounted and `/sys/kernel/debug` does not exist, so `/sys/kernel/debug/sync/sw_sync` does not exist. Nothing was mounted, no module loaded, no configuration changed. The harness line:

```
FENCE-SOURCE none reason=debugfs-not-mounted
```

Had `sw_sync` existed, any PASS would be from a software timeline, **not a
producer**; here there is no PASS.

## Command

```
./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace-implicit.log implicit
```

Run after `display-guard.sh stop`. Exit 3 (none failed, both BLOCKED). One run only.

## Verdicts

```
VERDICT implicit-hold BLOCKED no fence source
VERDICT implicit-override BLOCKED no fence source
SUMMARY passed=0 failed=0 blocked=2
```

The trace holds only its header (`trace-check`: every count 0, exit 0); no commit was made.
What each scenario would have told, whether `imx-drm`'s commit takes the
dma-buf write fence when no `IN_FENCE_FD` is given (hold) and whether a given
`IN_FENCE_FD` overrides it (override), is not observed on this kernel.

## Screen and console

Screen not observed (NanoKVM screenshot failed, no signal; neither scenario could run). Serial console not written to. `dmesg` before and after identical.

## Leaving the board as found

display-guard: the board runs OpenRC and has no `systemctl`. A read-only look (`rc-status`, `/etc/init.d`, `/etc/runlevels`, `ps`) found no display service and no compositor process (default runlevel: abos-web, armadillo-twin-agentd, avahi-daemon, buttond, chronyd, local, podman-atmark, reset_bootcount, sshd, zramswap). `detect` printed nothing (exit 0); `stop` and `restore` each printed `DISPLAY-GUARD no-systemd: units not managed` (exit 0), which means "display state not managed", not "confirmed active"; there was nothing to restore. The `run --drm-master` form printed the same line before and after the command (exit 0). Afterwards: `HDMI-A-1` still `disconnected`, no `drm-harness` process, `ls -la /tmp` identical to before (`board-tmp-before.txt`, `board-tmp-after.txt`; same entries, only the mtime of `/tmp` itself differs), board not rebooted. The `yakogl-kexec` directory does not exist on this boot and was not touched.

## What this does not show

Both implicit scenarios on `imx-drm` (no fence source); the read-fence case; a
real producer fence; the picture. A kernel with `CONFIG_DEBUG_FS=y` and
`CONFIG_SW_SYNC=y` would be the minimum to run them here.
