# WP5 demo on the Verdin iMX95: operator checklist (leave the board as found)

Dated 2026-11-30. **Plan only, nothing run by this item.** This page is a checklist for whoever runs the demo of [wp5-demo.md](wp5-demo.md); it adds no observation. Evidence tag: **read from source** (the four documents below, as of 2026-11-30). The commands and expected values come from them; the figures they quote are their own observations, dated there.

Sources: [wp5-demo.md](wp5-demo.md) (sections 4 to 6), [wp5-demo-troubleshooting.md](wp5-demo-troubleshooting.md) (sections 4 and 5), [dlm-aarch64.md](dlm-aarch64.md), [imx95-board.md](imx95-board.md) (board rules).

Placeholders only: `<board>` is the ssh destination from the farm lease. Keep it in `$IMX95_SSH`, never in a file, commit or report. Write no address, host name, serial, UART path or credential anywhere.

```sh
export IMX95_SSH='<board>'
```

## Before (read-only; save the output as the "before" record)

Run from the host. Nothing here changes the board.

```sh
ssh "$IMX95_SSH" 'uname -r; cat /etc/os-release'                       # kernel and image version
ssh "$IMX95_SSH" 'systemctl is-active weston.service weston.socket wayland-app-launch.service'   # is Weston active
ssh "$IMX95_SSH" 'ps -eo pid,comm,args | grep -E "weston|Xwayland|wayland-app|drm-|qml|qt" | grep -v grep'   # display clients
ssh "$IMX95_SSH" 'ls -la /dev/dri; ls -la /tmp; df -h /tmp'            # DRM nodes, /tmp entries, free space
ssh "$IMX95_SSH" 'pidof drm-lease-manager drm-harness || echo none'    # no leftover daemon or harness
```

Do not start if any of these holds:

- another session is using the display, or a `drm-lease-manager` or `drm-harness` process already exists (not yours);
- `/tmp` has no room for the four binaries (a few MB; read `df` and judge);
- the image or kernel differs from what [wp5-demo.md](wp5-demo.md) section 1 names. That is allowed, but record it and expect other plane ids or figures.

Known entries of `/tmp` on the image, as listed in [wp5-demo.md](wp5-demo.md) section 9 (observed 2026-11-28, not re-observed here): `.ICE-unix`, `.X0-lock`, `.X11-unix`, `.XIM-unix`, `.automount-BOOT-mmcblk0p1`, `.font-unix`, `systemd-private-*`. Your "before" listing is the reference, not this list.

## During

- Write files **only under `/tmp`**: `probe`, `drm-harness`, `drm-lease-manager`, `dlm-client-test`, `dlm.toml`, `lease-dlm/`, `dlm-daemon.log`, and the session records of `scripts/imx95-session.sh`.
- Show the display **only through the lease route** ([wp5-demo.md](wp5-demo.md) section 5: `display-owner stop`, daemon with `DLM_RUNTIME_PATH=/tmp/lease-dlm`, harness with `--source dlm --lease hwlayer`). Do not run the master-descriptor variant (section 7).
- **Not allowed** ([imx95-board.md](imx95-board.md), board rules): no package installs (opkg, dnf, pip, nothing copied to `/usr` or `/etc`); no U-Boot environment change (`fw_setenv`, `saveenv`); no write to `mmcblk0boot0` or `mmcblk0boot1`; no `update_uboot`; no reboot; no change to units, udev or seat configuration.
- Check plane ids with `/tmp/probe --raw` before writing `dlm.toml`; a wrong id makes lease creation fail ([dlm-aarch64.md](dlm-aarch64.md), [troubleshooting 3.3](wp5-demo-troubleshooting.md)).
- Stop the daemon with `kill -TERM` on its pid from `pidof`, not `pkill` (the name exceeds 15 characters).
- If a step fails, do not work around it with a forbidden action; go to "After" at once.

## After (always, also after a failure)

```sh
ssh "$IMX95_SSH" 'p=$(pidof drm-lease-manager) && kill -TERM $p; sleep 1; pidof drm-lease-manager drm-harness || echo none left'
ssh "$IMX95_SSH" 'rm -rf /tmp/lease-dlm /tmp/dlm.toml /tmp/dlm-daemon.log /tmp/drm-lease-manager /tmp/dlm-client-test'
scripts/imx95-session.sh display-owner start      # restarts Weston only if it was active; waits for "active"
scripts/imx95-session.sh cleanup                  # removes /tmp/probe, /tmp/drm-harness and the session records
```

Then confirm and compare with the "before" record:

```sh
ssh "$IMX95_SSH" 'systemctl is-active weston.service weston.socket wayland-app-launch.service'
ssh "$IMX95_SSH" 'pidof drm-lease-manager drm-harness || echo none'
ssh "$IMX95_SSH" 'ls -la /tmp; df -h /tmp; uname -r'
```

- [ ] Weston units show the same states as before (`active` for those that were). If `wayland-app-launch.service` was active and is not: `systemctl start wayland-app-launch.service`.
- [ ] No daemon or harness process remains. The daemon must be gone **before** Weston starts, or the start fails ([troubleshooting 4.1 and 5.1](wp5-demo-troubleshooting.md)); if it failed, `systemctl reset-failed weston.service` and start again.
- [ ] `/tmp` lists the same entries as before; none of the files named above remain.
- [ ] Kernel version unchanged, no reboot happened.
- [ ] The report states the before and after records, and says plainly if Weston could not be restored.
