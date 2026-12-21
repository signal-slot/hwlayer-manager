# WP5 compositor scout: the second NanoPC-T6 (RK3588, VOP2), 2026-12-20

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Read-only look at the farm's **second** RK3588 board (FriendlyElec NanoPC-T6 LTS,
ssh only) for an installed Weston, as the possible fallback for the WP5
compositor trial ([`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md)).
The primary NanoPC-T6's image has no compositor
([`wp5-trial-nanopc-t6-look-2026-12-19.md`](wp5-trial-nanopc-t6-look-2026-12-19.md)),
so the question here was whether this one can give the real
Weston-against-`advise` comparison on RK3588 that the primary board cannot.
Shape and commands follow that look and the two 2026-12-19 scouts
([`wp5-compositor-scout-x2-2026-12-19.md`](wp5-compositor-scout-x2-2026-12-19.md),
[`wp5-compositor-scout-ok3572-2026-12-19.md`](wp5-compositor-scout-ok3572-2026-12-19.md)).

Raw output (redacted with `scripts/redact-session-logs.sh`):
`wp5-compositor-scout-nanopc-t6-2-2026-12-20.txt`.
Nothing was started, stopped, installed or edited; no DRM commit, no module
loaded or unloaded, no reboot, no file written on the board. Portability
evidence only; nothing here counts toward M1-M3.

**Verdict: blocked by image.** No compositor of any kind, no Wayland or GL
userspace, and no HDMI sink: this board cannot host the RK3588 trial.

## Observed 2026-12-20

Board `date -u` at the first probe `Sun Dec 20 07:16:26 AM UTC 2026`, at the
end-of-look recheck `07:17:49`, at the last confirmation probe `07:19:28`. Six
read-only probe runs between `07:16:26` and `07:19:29`.

| Fact | Value | Tag |
|---|---|---|
| Board | FriendlyElec NanoPC-T6 LTS (`/proc/device-tree/model`), the second RK3588; reached over ssh only, no console, no KVM | observed 2026-12-20 |
| Kernel | `6.18.65-current-rockchip64 #1 SMP PREEMPT Mon Nov 23 07:36:46 UTC 2026 aarch64` | observed 2026-12-20 |
| OS | Armbian 26.11.3 trixie, Debian GNU/Linux 13.8 (trixie), 311 packages | observed 2026-12-20 |
| Boot | `uptime` at the first probe: up 10 days, 4:45; `boot_id` read once, at `07:17:49`, prefix `c09922c8`. Inferred: one boot covers the whole look, since the uptime already spans it at the start | observed 2026-12-20 |
| `weston --version` | `sh: 14: weston: not found`, exit 127 | observed 2026-12-20 |
| Weston on disk | none: `find /` over every filesystem for `weston*` and for `libweston*` returns nothing; `dpkg -S weston` reports `no path found matching pattern *weston*` | observed 2026-12-20 |
| Weston version | none exists on this board to report | observed 2026-12-20 |
| Units | systemd 257.13-1~deb13u1. `systemctl list-unit-files` matches nothing for `weston`, `seatd` or `graphical-session`. `is-active` = `inactive` and `is-enabled` = `not-found` for `weston`, `weston.service`, `seatd`, `seatd.service`, `weston-graphical-session`, `seatd-weston`, `seatd-weston.service` and `graphical-session.target`. `systemctl cat weston` prints `No files found for weston.service.`; no unit file in `/etc/systemd/system/` or `/lib/systemd/system/` | observed 2026-12-20 |
| SysV fallback | none: `/etc/init.d/` holds ten entries (alsa-utils, console-setup.sh, cron, dbus, fake-hwclock, keyboard-setup.sh, procps, rsync, ssh, sudo), none matching weston, seatd or wayland; no `/etc/rc*.d/` link either | observed 2026-12-20 |
| Session state | `get-default` = `graphical.target`, `graphical.target` `active`, `getty@tty1` `active`; `loginctl` lists two sessions, both UID 0, classes `manager-early` and `user`, both with no seat and no tty | observed 2026-12-20 |
| Other compositors | none: `cage`, `cog`, `sway`, `wayfire`, `labwc`, `mutter`, `kwin_wayland`, `Xorg` all absent; no `podman`, `docker`, `snap` or `flatpak`, so no compositor hides in a container or a sandbox | observed 2026-12-20 |
| Wayland / GL userspace | none: no `libwayland-*`, `libEGL*`, `libGLES*`, `libgbm*` or `libdrm` package (`dpkg-query -W` grep), no matching `.so` in `/usr/lib/aarch64-linux-gnu/` (339 entries), and the ld cache (179 entries) holds no EGL/GLES/wayland/gbm/drm library. The `panthor` kernel driver is loaded but has no userspace | observed 2026-12-20 |
| `/dev/dri` holders | `card0` = `rockchip-drm` (`display-subsystem`, connectors HDMI-A-1 and HDMI-A-2), `card1` = `panthor`, `renderD128` = `fb000000.gpu`. No holder: `fuser -v /dev/dri/*` exits 1 and a `/proc/*/fd` scan of all 480 open fds across every process finds no `/dev/dri` link. `loginctl seat-status seat0` prints `[MASTER] drm:card0` while `systemd-logind` holds no `/dev/dri` fd (it holds `/dev/tty0/active`, `/dev/tty6`, `/dev/input/event1`) — inferred: the display is free, so a compositor could take master | observed 2026-12-20 |
| debugfs / tracefs | both mounted; running as uid 0 and `sudo -n` works; `/sys/kernel/debug/dri/0/state` readable, and `clients`, `internal_clients`, `framebuffer`, `name`, `vop2/` present | observed 2026-12-20 |
| DRM client name | `rockchip dev=display-subsystem unique=display-subsystem`; `clients` shows its header and no row; `internal_clients` is `fbdev`; `framebuffer` is empty, so no framebuffer is allocated here (the primary board's 2026-12-19 look had fbcon holding plane 33 on an active output) | observed 2026-12-20 |
| DRM tools | `modetest`, `drm_info`, `drmdevice`, `weston-info`, `wayland-info` all absent, so `modetest -p` was **not measured**; the plane and connector data below come from debugfs `state`, sysfs and `vop2/summary` | observed 2026-12-20 |
| Weston test clients | none installed: `weston-simple-egl`, `weston-simple-shm`, `weston-simple-touch`, `weston-terminal`, `weston-calibrator`, `weston-screenshooter`, `weston-debug`, `glmark2-es2-wayland`, `gears`, `gears_shading`, `gears_live` — all absent | observed 2026-12-20 |
| `weston.ini` | no candidate: `/etc/xdg/weston/`, `/usr/share/weston/`, `/root/.weston.ini`, `/root/.config/weston.ini` do not exist | observed 2026-12-20 |
| Connectors | `HDMI-A-1` (id 84): `status: disconnected`, `enabled: disabled`, `dpms: On`, 0 modes, `edid` 0 bytes. `HDMI-A-2` (id 87): the same. `vop2/summary`: `Video Port0: DISABLED`, `Video Port1: DISABLED`. `force` reads `unspecified` on both, so nothing is forced | observed 2026-12-20 |
| dmesg line count | 1490 | observed 2026-12-20 |
| Install history | not readable: `/var/log` is on volatile zram and `/var/log/apt/history.log` is 0 bytes; the 38.2 MB journal holds no `weston` or `seatd` line | observed 2026-12-20 |
| End-of-look recheck | at `07:17:49` to `07:19:29`: `weston` still not on PATH, no `weston*`/`libweston*`/`seatd*` file anywhere, still no weston or seatd unit file, still no process holding `/dev/dri` | observed 2026-12-20 |

## Plane list from `/sys/kernel/debug/dri/0/state`

Eight planes on VOP2. **All eight are unassigned**: `crtc=(null)`, `fb=0`,
`crtc-pos=0x0+0+0`, `src-pos` all zero. Both CRTCs are off (`enable=0`,
`active=0`, `plane_mask=0`, no mode), which is what an idle board with no sink
looks like. — observed 2026-12-20

| Plane id | Name | normalized-zpos | crtc | fb |
|---|---|---|---|---|
| 33 | Cluster0-win0 | 0 | (null) | 0 |
| 39 | Cluster1-win0 | 1 | (null) | 0 |
| 45 | Cluster2-win0 | 2 | (null) | 0 |
| 51 | Cluster3-win0 | 3 | (null) | 0 |
| 57 | Esmart0-win0 | 4 | (null) | 0 |
| 63 | Esmart1-win0 | 5 | (null) | 0 |
| 69 | Esmart2-win0 | 6 | (null) | 0 |
| 75 | Esmart3-win0 | 7 | (null) | 0 |

CRTCs: `crtc[81] video_port0` and `crtc[82] video_port1`, both disabled with no
mode. Connectors: `connector[84] HDMI-A-1`, `connector[87] HDMI-A-2`, both
`crtc=(null)`. — observed 2026-12-20

## Plane ids against the RK3588 capability xcheck

The trial's RK3588 capability file is
`crates/composition-fake/tests/data/trial-scenes/rk3588-nanopc-t6.xcheck`,
probed on the **primary** board at kernel `6.18.55-current-rockchip64`.

| xcheck fact | This board, observed 2026-12-20 | Match |
|---|---|---|
| plane ids 33, 39, 45, 51, 57, 63, 69, 75 | the same eight ids, in the same order, named Cluster0-3 then Esmart0-3 | **match** |
| `zpos_now` 0..7 in id order | `normalized-zpos` 0, 1, 2, 3, 4, 5, 6, 7 in id order | **match** (both are the reset order, not a compositor's live state) |
| `output 81 1920 1080 60000` | `crtc[81] video_port0` exists, disabled and with no mode (no sink, so no mode to read) | id **match**; the mode is not measurable here |
| plane 39 `outputs=0x0`, reaching CRTC 82 only | `crtc[82] video_port1` exists | **consistent** with the xcheck's own note |
| connector ids | `HDMI-A-1` = 84, `HDMI-A-2` = 87, the same ids the 2026-12-13 record of this board reports | **match** |

So the RK3588 plane numbering, the VOP2 plane count and the CRTC ids are the
same on both RK3588 boards across kernels `6.18.55` and `6.18.65`; the xcheck's
topology lines describe this board too. What the xcheck does **not** cover is
the image: this board has no Wayland or GL userspace at all, so its capability
data was measured with the DRM harness, not with a compositor. — observed
2026-12-20 for the board side, read from the xcheck header for the primary side.

## Notes for the planner

- **This board is not a fallback for the RK3588 trial.** The trial needs three
  things and this image has none: a compositor (plan §7 forbids installing one,
  so none was installed), a Wayland/GL userspace to run any client or renderer
  (no `libwayland`, no Mesa, no `libEGL`/`libGLES`), and an HDMI sink. Even with
  a weston package, the drm-backend would find no connected output. — inferred
  from the rows above
- **The sink problem is unchanged.** [`nanopc-t6-2-hdmi-no-sink-2026-12-13.md`](nanopc-t6-2-hdmi-no-sink-2026-12-13.md)
  diagnosed both HDMI ports as having no hot-plug-detect and asked the farm
  owner to plug a cable and a powered sink or the KVM into HDMI0/HDMI1. Seven
  days later both connectors still read `disconnected` with a 0-byte EDID. —
  observed 2026-12-20, read from the 2026-12-13 record
- **Different image from the primary board.** Armbian 26.11.3 / Debian 13.8 /
  kernel 6.18.65 here against Armbian 26.8.10 / kernel 6.18.55 there, and no
  fbcon on this board (empty `framebuffer`, both outputs disconnected). Any
  statement of the form "the RK3588 image" has to say which of the two it means. —
  observed 2026-12-20, read from
  [`wp5-trial-nanopc-t6-look-2026-12-19.md`](wp5-trial-nanopc-t6-look-2026-12-19.md)
- The same premise correction as the primary board applies: `systemctl
  is-active` prints `inactive` for a unit that does not exist, so the `inactive`
  lines in older records never showed these units installed. Here
  `is-enabled` is `not-found` for all of them and `list-unit-files` matches
  nothing. — observed 2026-12-20
- For a future trial on this board the restore check would use
  `scripts/weston-units-snapshot.sh` (systemd is present, unlike the OK3572-C),
  but there is nothing to snapshot today. — inferred

## Not measured

Weston's or any compositor's plane assignment on RK3588/VOP2; the
advice-versus-compositor comparison; any Weston debug output; the kernel
`TEST_ONLY` verdict on advice for trial scenes (no harness was run here, and the
existing harness runs of the 2026-12-13 to 2026-12-18 records are separate
evidence); `modetest -p` (not installed); the output mode of `crtc[81]` (no
sink, so no mode); any picture (the KVM was not used).

## What was not done

No unit, service or session was started, stopped or edited; nothing was
installed or removed; no `weston.ini`, udev, seat or boot configuration was
created; no DRM commit of any kind, `TEST_ONLY` or not; no module loaded or
unloaded; the board was not rebooted; no file was written on the board (each
probe was piped to `sh -s`). The end-of-look recheck shows the board as found.

## Redaction of the raw output

`scripts/redact-session-logs.sh --host <the board's host name> --user <the
operator's login>` was run on the raw text; the substitutions it made, all four
of them: the host name in the `uname -a` line became `<host>`; a `serial-getty`
unit name and `/dev/tty6` became `<uart>`; one package version was read as an
address and became `<ip>`. The board's login is the shared system account and
its name was left in place: redacting it would have replaced the owner column of
89 listing lines with `<user>` without hiding any identifier (`scripts/check-no-farm-ids.sh`
does not flag it, and the sibling records keep such lines). NUL bytes from
`/proc/device-tree/model` were stripped before redaction, which the script
rejects as binary.