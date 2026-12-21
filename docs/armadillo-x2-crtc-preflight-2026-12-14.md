# Armadillo-X2: CRTC / sink preflight for a libliftoff run, observed 2026-12-14

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

A read-only ssh preflight of the Armadillo-X2 (i.MX8M Plus, LCDIFv3,
`imx-drm` on `card1`), made to decide whether a plain-mode libliftoff
TEST_ONLY cross-check (`scripts/liftoff-board-run.sh`, method of
[`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md)) can
run on this board. It compares each point with
[`armadillo-x2-hdmi-no-sink-2026-12-13.md`](armadillo-x2-hdmi-no-sink-2026-12-13.md).

**Result in one line:** no connector has a sink and no CRTC is active, exactly
as on 2026-12-13, so **no libliftoff run was made** (see "Why no run").

## Not a milestone result

This page is portability evidence only (SoW §5.3). It makes no M1, M2 or M3
claim and satisfies no acceptance condition of those milestones.

Tags: **observed 2026-12-14** = printed on the board over ssh in this session
(board `date -u` 18:37:28 UTC on 2026-12-14); **observed 2026-12-13** = quoted
from the no-sink page; **read from source** = the file named, at commit
`c460b202`; **inferred** = reasoned, not seen; **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Board time | 18:37:28 UTC on 2026-12-14 (board `date -u`) | observed 2026-12-14 |
| Board | `Atmark-Techno Armadillo-X2 Board` (`/proc/device-tree/model`) | observed 2026-12-14 |
| Kernel | `6.12.105-0-at` (`uname -r`), the same release as on 2026-12-13 | observed 2026-12-14 |
| Uptime | 12323 s, so the boot was at about 15:12 UTC on 2026-12-14; a different boot from the 2026-12-13 session | observed 2026-12-14 (boot time inferred from uptime) |
| Access | root over ssh only; no KVM, no serial console. The destination comes from the lease and is not written here | observed 2026-12-14 |
| Changes made | none: no `detect` write, no forcing, no rebind, no mount, no reboot, no DRM/udev/seat/boot change, no file written on the board | observed 2026-12-14 (the commands of this session) |

## Preflight results, compared with 2026-12-13

| Point | 2026-12-14 (observed 2026-12-14) | 2026-12-13 (observed 2026-12-13) | Same? |
| --- | --- | --- | --- |
| DRM nodes | `/dev/dri/card0`, `/dev/dri/card1`, `/dev/dri/renderD128`, `by-path/` | `card0` = GPU (`vivante`, no connector), `card1` = `imx-drm` | yes |
| `card1-HDMI-A-1` | `status: disconnected`, `enabled: disabled`, `dpms: On`, 0 modes, EDID 0 bytes | `disconnected`, `disabled`, `On`, 0 modes, EDID 0 bytes | yes |
| `card1-LVDS-1` | `status: disconnected`, `enabled: disabled`, `dpms: On`, 0 modes, EDID 0 bytes | `disconnected`, `disabled`, `On`, 0 modes, EDID 0 bytes | yes |
| HDMI TX interrupt 209 (`32fd8000.hdmi, dw-hdmi-cec`) | 0 on all four CPUs after 12323 s | 0 on all CPUs | yes |
| LCDIF CRTC interrupts 18 (`imx-lcdifv3-crtc.0`), 210 (`imx-lcdifv3-crtc.1`) | 0 and 0 on all four CPUs | 0 and 0 | yes |
| `Cannot find any crtc or sizes` lines in dmesg | 3 | 3 per boot | yes |
| fbdev | no `/dev/fb*`, no `/sys/class/graphics/fb*` | no `/dev/fb*`, `/proc/fb` empty | yes |
| debugfs | `/sys/kernel/debug` does not exist; no debugfs mount; `# CONFIG_DEBUG_FS is not set` in `/proc/config.gz` | the same | yes |
| `modetest`, `kmsprint`, `drm_info` | none on `PATH` (`command -v` exit 127) | not recorded | - |
| Display holder | no process has a `/dev/dri` node open (scan of `/proc/*/fd`); `podman ps` lists no container; `rc-status` lists no weston/seatd/display/X11/Wayland service | no `/dev/dri` holder, no container | yes |
| `sudo -n` | `sudo: not found` (exit 127); root login, so not needed | root over ssh, no sudo | yes |
| Free space | `/tmp` tmpfs 719.7M available (0% used); `/var/tmp` 7.5G available (12% used) | not recorded | - |
| `/tmp` entries | `.`, `..`, `.ICE-unix`, `.X11-unix`, `yakogl-kexec` | `.`, `..`, `.ICE-unix`, `.X11-unix` | no: a `yakogl-kexec` directory is present; it is another project's (named in `scripts/x2-board-cleanup-README.md`), was not created by this session and was left untouched |

How "no active CRTC" is established (no debugfs and no `modetest` exist to
read the CRTC state directly):

- Both connectors read `enabled: disabled`; that sysfs file reports whether
  the connector has a CRTC bound in the current atomic state, so neither
  connector is driven by a CRTC (observed 2026-12-14; the meaning of the file
  is from the DRM core sysfs code, inferred, not re-read in this session).
- Both LCDIFv3 CRTC interrupts are at 0 after about 3.4 h of uptime; a CRTC
  scanning out raises a vblank interrupt every frame, so neither CRTC has
  scanned out during this boot (observed 2026-12-14 counts → inferred).
- No fbdev device and no DRM master exist that could have set a mode
  (observed 2026-12-14).

The cause of the missing sink is the one recorded on 2026-12-13 (no HPD from
the HDMI cable / NanoKVM side; inferred there, not re-diagnosed here). Bringing
it up needs a person at the cable or NanoKVM; forcing the connector is out of
scope for this preflight.

## Why no run

A liftoff run would skip every frame as `crtc-inactive`, as on the
STM32MP257F-DK (`liftoff-board-stm32mp257f-dk-2026-12-13.md`,
34 frames `skipped:crtc-inactive`), so none was made. `driver_real` reads the
output's CRTC with `drmModeGetCrtc()` and, when `mode_valid` is 0, prints
`skipped:crtc-inactive` for the frame without asking libliftoff
(read from source: `tools/liftoff-crosscheck/c/real/driver_real.c`, the
`active = crtc && crtc->mode_valid` check, around lines 706-714 at
`c460b202`). With both CRTCs off and no sink to give a mode, every frame
would take that branch (inferred). For the same reason no board frame file
(`tools/liftoff-crosscheck/frames/board/armadillo-x2-imx8mp.xcheck`) was
created and the aarch64 binaries were not built.

What would change this: a connected HDMI sink after a person reseats the
cable or power-cycles the NanoKVM, and a mode left on the CRTC after the
display holder (if any) releases master. Then the plain-mode run of
`scripts/liftoff-board-run.sh` can follow this preflight unchanged (inferred).

## Figures

| Figure | Value | Tag |
| --- | --- | --- |
| Connectors with a sink | 0 of 2 | observed 2026-12-14 |
| Active CRTCs | 0 of 2 | inferred from observed 2026-12-14 sysfs and interrupt counts |
| libliftoff frames run | 0 (no run) | not measured |
| libliftoff timings | none | not measured |
