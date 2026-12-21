# Out-fence board run on Armadillo-X2 (i.MX8M Plus, LCDIF), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One `drm-harness out-fence-timing` attempt (120 frames) and one
`fence_chain` example run on the Atmark Techno Armadillo-X2, plan #425 item
`board-armadillo-x2`, the board check for X-10 item (4); the mode is in
[`out-fence-request.md`](out-fence-request.md) §7. All results below are
observed 2026-12-12 unless tagged otherwise. This is portability evidence
only: it never counts toward M1, M2 or M3.

**Short result** (portability evidence only). Neither ran. `fence-caps` (exit 0) lists `OUT_FENCE_PTR`
on CRTCs 34 and 37 and `IN_FENCE_FD` on planes 32 and 35, but both
connectors read `disconnected`, so `out-fence-timing` printed
`drm-harness out-fence-timing: /dev/dri/card1: no output` (exit 1, no
records, no VERDICT line of its own) and `fence_chain` printed
`fence_chain: no output` (exit 1). The kernel signal timestamp
(`t_fence_kernel_ns` / `kernel_fence_minus_flip_ns`) was therefore **not measured** (observed 2026-12-12): no record exists. I did not force a mode.

VERDICT out-fence-timing BLOCKED no connected output (harness exit 1, "no output"; no frame presented)

VERDICT fence-chain BLOCKED no connected output (exit 1, "no output")

Evidence directory: `out-fence-armadillo-x2-2026-12-12/`.

| File | What |
| --- | --- |
| `build.txt` | commit, sizes, sha256 |
| `fence-caps.txt` | `fence-caps --device /dev/dri/card1` and exit code |
| `out-fence-timing.txt` | the `out-fence-timing --frames 120` output, `exit=1` |
| `out-fence-timing-summary.txt` | `python3 -I scripts/out-fence-timing-summary.py out-fence-timing.txt` on the host: `no out_fence_timing records`, exit 1 |
| `fence-chain.txt` | `fence_chain /dev/dri/card1`, `exit=1` |
| `source-facts.txt`, `run-output.txt`, `dmesg.txt` | facts, display-guard lines, no new kernel message |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` before and after |

## Build and board

- Commit `d57ef408cb99d2feb866513f8222bc5def8893d7` (tip of `main`), built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes, sha256 `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`, checked again on the board after the copy) and `... -p composition-drm --example fence_chain` (814152 bytes, sha256 `c0b7ccdc903540ba0e776130d844eba167872dc18c4a01ed504489b805c2102b`, checked again).
- Board: Atmark-Techno Armadillo-X2 (i.MX8M Plus), Armadillo Base OS (OpenRC), kernel `6.12.105-0-at`; board `date -u` 19:47Z on 2026-12-12. Card `/dev/dri/card1`, driver `imx-drm` (`card0` is the Vivante `galcore`). Connectors `HDMI-A-1` and `LVDS-1`, both `disconnected` in sysfs before and after the run. The NanoKVM on the HDMI output returned no screenshot (twice), so no picture exists either.
- `fence-caps` (exit 0): planes 32 and 35 `IN_FENCE_FD yes`; CRTCs 34 and 37 `OUT_FENCE_PTR yes`.
- User: root over ssh, no sudo. Work directory: one `mktemp -d` under `/tmp`, removed afterwards.

## Property probe

`fence-caps`, exit 0 (observed 2026-12-12):

```
plane 32: IN_FENCE_FD yes
plane 35: IN_FENCE_FD yes
crtc 34: OUT_FENCE_PTR yes
crtc 37: OUT_FENCE_PTR yes
```

The first recorded probe of these two properties on the i.MX8M Plus LCDIF
(`imx-drm`); the row in [`property-presence.md`](property-presence.md) is left for a later step.

## Command and result

```
./drm-harness out-fence-timing --device /dev/dri/card1 --frames 120
./fence_chain /dev/dri/card1
```

Run after `display-guard.sh stop`. Output, verbatim:

```
drm-harness out-fence-timing: /dev/dri/card1: no output
exit=1
fence_chain: no output
exit=1
```

Summary script output (host), verbatim:

```
out-fence-timing.txt: no out_fence_timing records
exit=1
```

No `kernel_fence_minus_flip_ns` or `fence_minus_flip_ns` figure exists for
this board. A rerun needs a sink that the board detects on `HDMI-A-1` (the
KVM on the output gave no picture and sysfs says `disconnected`).

## Fence source

Read-only facts (`source-facts.txt`): the kernel has `CONFIG_SYNC_FILE=y` and `# CONFIG_DEBUG_FS is not set`; `CONFIG_SW_SYNC` has no line in `/proc/config.gz` (it depends on `DEBUG_FS`). debugfs is not mounted and `/sys/kernel/debug` does not exist, so `/sys/kernel/debug/sync/sw_sync` does not exist. Nothing was mounted, no module loaded, no configuration changed. The harness line:

```
FENCE-SOURCE none reason=debugfs-not-mounted
```

(from the in-fence run of the same session; not needed for out-fence.)

## Leaving the board as found

display-guard: the board runs OpenRC and has no `systemctl`. A read-only look (`rc-status`, `/etc/init.d`, `/etc/runlevels`, `ps`) found no display service and no compositor process (default runlevel: abos-web, armadillo-twin-agentd, avahi-daemon, buttond, chronyd, local, podman-atmark, reset_bootcount, sshd, zramswap). `detect` printed nothing (exit 0); `stop` and `restore` each printed `DISPLAY-GUARD no-systemd: units not managed` (exit 0), which means "display state not managed", not "confirmed active"; there was nothing to restore. The `run --drm-master` form printed the same line before and after the command (exit 0). Afterwards: `HDMI-A-1` still `disconnected`, no `drm-harness` process, `ls -la /tmp` identical to before (`board-tmp-before.txt`, `board-tmp-after.txt`; same entries, only the mtime of `/tmp` itself differs), board not rebooted. The `yakogl-kexec` directory does not exist on this boot and was not touched.

## Not measured

The out-fence and release-fence timing on this board; the kernel signal
timestamp; the order of fence signal and flip event; `fence_chain`; the screen.
