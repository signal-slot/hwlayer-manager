# WP5 compositor trial on the NanoPC-T6: read-only look, observed 2026-12-19

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Step 2 of [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md) (§5.B.1
adapted to the NanoPC-T6, RK3588/VOP2). Raw output:
`wp5-trial-nanopc-t6-look-2026-12-19.txt`,
taken over ssh under the board lease at repository commit `48b25535`. Nothing was
changed: no unit started, stopped or edited, nothing installed, no DRM commit.

**Result: the image has no compositor.** There is no `weston` binary, package or
unit file anywhere on the board, and no other compositor either, so there is no
Weston assignment to compare with `composition_core::advise` and no unit to start
for a trial session. Plan §7 forbids installing one, so none was installed. As on
the Raspberry Pi 5 ([`wp5-trial-rpi5-2026-12-19.md`](wp5-trial-rpi5-2026-12-19.md)),
the trial is blocked by image on this board; the decision for the planner is
whether to keep the NanoPC-T6 as the trial board at all. Portability evidence
only; nothing here counts toward M1-M3.

**Premise correction.** The plan says the units `weston`, `seatd-weston` and
`weston-graphical-session` are "installed but inactive", citing
`conditions-before.txt`
and [`board-regression-nanopc-t6-2026-12-15.md`](board-regression-nanopc-t6-2026-12-15.md).
Those records only contain `systemctl is-active` output ("unit weston inactive"),
and `is-active` prints `inactive` for a unit that does not exist, so they never
showed the units installed. This look finds all three (and `seatd`) `not-found`,
with nothing matching weston or seatd in `systemctl list-unit-files`. — observed 2026-12-19

## Observed 2026-12-19 (board `date -u`: Sat Dec 19 15:47:39 UTC 2026)

| Fact | Value | Tag |
|---|---|---|
| Board, OS, kernel | FriendlyElec NanoPC-T6, Armbian 26.8.10 trixie (Debian 13.7), kernel `6.18.55-current-rockchip64`; same image as the 2026-12-13/14/15 records | observed 2026-12-19 |
| `weston --version` | `command not found` (exit 127); no weston binary on any filesystem; `dpkg -s weston`: not installed; no `libweston-*` packages | observed 2026-12-19 |
| Weston version (upstream + distribution revision) | none exists on this board to report | observed 2026-12-19 |
| Units | `weston`, `seatd-weston`, `weston-graphical-session`, `seatd`: all `inactive` / `not-found`; `list-unit-files` matches nothing for weston or seatd; no unit file to `systemctl cat` | observed 2026-12-19 |
| `weston.ini` | no candidate exists (`/etc/xdg/weston/`, `/root/.weston.ini`, `/root/.config/`, `/usr/share/weston/`) | observed 2026-12-19 |
| `weston --help` `--debug` | not checkable: no weston binary | observed 2026-12-19 |
| `/dev/dri` holders | card0 (`display-subsystem`, rockchip-drm), card1 + renderD128 (Panthor GPU); `fuser` and a `/proc/*/fd` scan show no holder on any node; no display process; debugfs `clients` header only, `internal_clients`: fbdev | observed 2026-12-19 |
| DRM tools | `drm_info`, `modetest`, `weston-info`, `wayland-info` not installed; connector/plane data read from debugfs `state`, sysfs and the vop2 debugfs summary | observed 2026-12-19 |
| debugfs / tracefs | both mounted; `sudo -n` works (exit 0); `/sys/kernel/debug/dri/0/state` readable as root (full dump in the .txt) | observed 2026-12-19 |
| Planes (IDs, normalized zpos) | 33 Cluster0-win0 (zpos 0, on crtc 81 `video_port0`, fb 90 "allocated by [fbcon]", XR24 1920x1080, modifier 0x0); 39 Cluster1-win0 (1); 45 Cluster2-win0 (2); 51 Cluster3-win0 (3); 57 Esmart0-win0 (0); 63 Esmart1-win0 (1); 69 Esmart2-win0 (6); 75 Esmart3-win0 (7); all others unassigned (crtc null, fb 0) | observed 2026-12-19 |
| Connectors | HDMI-A-1 (84) connected and enabled on crtc 81, mode 1920x1080p60 (148.5 MHz); HDMI-A-2 (87) disconnected, no crtc | observed 2026-12-19 |
| Installed Wayland clients | none of the `weston-*` clients; only the three gears demos of `mesa-utils-bin`; `libwayland-client0/-egl1/-server0` 1.23.1-3 libraries only; no other compositor (`cage`, `cog`, `sway`, `wayfire`, `labwc`, `mutter`, `kwin_wayland` absent) | observed 2026-12-19 |
| dmesg line count | 1049 | observed 2026-12-19 |
| Package history | `/var/log` is on volatile zram and empty after this boot (about 07:04 UTC), so no install/removal history for weston or seatd is readable on the board | observed 2026-12-19 |

## Not measured

Weston (or any compositor) plane assignment on RK3588/VOP2; the
advice-versus-compositor comparison; any Weston debug output; the
kernel TEST_ONLY verdict on advice for trial scenes in this look (the existing
harness runs of the 2026-12-13 to 2026-12-18 records are separate evidence);
any picture (the KVM was not used).

## What was not done

No unit was started, stopped or edited; nothing was installed; no DRM commit was
made; no file was written on the board; the directory this look used off-board
was removed.

Whether a weston package ever existed on this image is unknown from the board —
the volatile `/var/log` was empty at the look — and the repository records only
`is-active` output for these units. — inferred from the two facts above