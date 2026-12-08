# Armadillo-X2 A1-A6 session, 2026-12-08

Raw records of the first SoW §10 A1-A6 session on the Atmark Armadillo-X2
(i.MX8M Plus, LCDIFv3). The results and their reading are in
[`../../imx8mp-x2-board-scenarios.md`](../../imx8mp-x2-board-scenarios.md).
SoW §5.3 contrasting-design work: no milestone (M1, M2, M3) is claimed.

## Board and build

- Kernel `6.12.105-0-at` (Armadillo Base OS, Alpine, OpenRC). The session
  changed nothing in the boot chain, U-Boot environment or kernel command
  line; `video=LVDS-1:d` was on the command line.
- `drm-harness` from the repository tip `d4c4a124818d`, built with
  `scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness`
  (aarch64-unknown-linux-musl, static).
- Card: `/dev/dri/card1`, chosen by `scripts/drm-card-select.sh --by-path
  platform-display-subsystem-card`. `--driver imx-lcdifv3` found no card on
  this boot (exit 1), so the by-path link was the selector used.

## What happened

The HDMI connector (HDMI-A-1) read `disconnected` in sysfs before, during and
after the run, with an empty EDID and no modes; LVDS-1 was `disconnected`
(forced off). The kernel log since boot had `[drm] Cannot find any crtc or
sizes` three times (no fbdev console was set up). No HDMI sink answered, so
every harness run stopped before its first commit with `no connected output`
(`--source master`) or `open /dev/dri/card1: no connected connector`
(`--source kernel-lease`). The KVM screenshot tool returned `failed to capture
screenshot` on every call (four calls, three before and one after the run), so no
picture was taken and none is judged. Nothing was forced on: writing the
connector's sysfs `status` or adding `video=HDMI-A-1:e` would be a DRM or
command-line change outside this item.

## Commands (placeholders: `<dir>` is a fresh `mktemp -d /tmp/x2-scen.XXXXXX` on the board)

```
scp x2-display-state.sh drm-card-select.sh board-scenarios.sh drm-harness hook.sh <board>:<dir>/
sh <dir>/x2-display-state.sh snapshot <dir>/before.txt
DEV=$(sh <dir>/drm-card-select.sh --by-path platform-display-subsystem-card)
<dir>/drm-harness --device $DEV --profile imx8mp --source master --seconds 1 two-planes
<dir>/drm-harness --device $DEV --profile imx8mp --source kernel-lease --seconds 1 two-planes
sh <dir>/board-scenarios.sh --out <dir>/results --rows A1,A2,A3,A4,A5,A6 \
   --device $DEV --profile imx8mp --hold 1 --seconds 1 --stop-wait 5 \
   --hook <dir>/hook.sh <dir>/drm-harness
sh <dir>/x2-display-state.sh snapshot <dir>/after.txt
sh <dir>/x2-display-state.sh compare <dir>/before.txt <dir>/after.txt   # printed SAME
X2_SSH='ssh <board> --' scripts/x2-board-cleanup.sh -f <manifest>       # removed 27, missing 0
```

`hook.sh` only appends `ROW PHASE LABEL UTC-time` to `hook.log` (the KVM
capture is an MCP tool on the host, not a board command). `scripts/x2-session.sh`
was not used: the runner's per-row result directories are not files it
deploys, so its cleanup would leave them; its steps were done by hand in the
same order.

## Stopped and restored

Nothing was stopped: no process held `/dev/dri/*`, there is no display
manager, and both podman containers were already `Exited`. The before and
after records differ only in the ignored uptime line; `compare` printed
`SAME`. Same boot id, same 10 OpenRC default-runlevel services started.

## Cleanup

All 27 files under the session directory were removed with
`scripts/x2-board-cleanup.sh` (`removed 27, missing 0`), then the empty
result directories and the session directory with `rmdir`. Afterwards the
board's `/tmp` held only the boot-time `.ICE-unix` and `.X11-unix`
directories.

## Scrub

Every file went through `scripts/scrub-kms-dump.py --hostname
armadillo,armadillo-x2`: 0 replacements in each file, 0 blob bytes. No
`soc_uid` or `soc_id` line is in any file (checked by hand with grep). The
boot id in `before.txt`/`after.txt` is the kernel's random per-boot UUID.
Board-side paths were flattened into the file names (`results/A1/master.log`
is `results-A1-master.log`).

## Files

| File | Content |
| --- | --- |
| `before.txt`, `after.txt` | `x2-display-state.sh` records |
| `probe-two-planes-master.log`, `probe-two-planes-kernel-lease.log` | the two `--seconds 1` probes, with exit status |
| `runner.txt` | `board-scenarios.sh` row lines and exit status (1) |
| `hook.log` | hook calls (no pictures) |
| `results-A<n>-result.txt` | the runner's per-row verdict and evidence |
| `results-A<n>-*.log` | the raw harness records per run |
