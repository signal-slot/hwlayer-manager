# RK3588 / HVS boards: how each was found and restored in the merged sessions

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-11-29 from merged documents only; no board was touched and nothing was measured for this page. Later sessions (and plan #461's board items) can compare the state they find with the rows below and leave each board as it was found.

Tags: **observed 2026-11-27** or **observed 2026-11-28** is what the linked document records as measured on the board that day (host UTC date of the run). **read from source** is what a linked procedure or script says it does. **inferred** is derived here. Every fact links to the document it comes from. The page holds no address, host name, serial number or credential.

## What the merged sessions did to the display owner

No merged session found a display manager, compositor or other display client active, so none stopped one. `scripts/display-guard.sh` was therefore never run in these sessions, and no `DISPLAY-GUARD restored <unit> active` line exists for any of them (inferred from the rows below). The line each session used to show the display owner unchanged is its after-check of `systemctl is-active`, quoted per board. For a session that does stop a unit, the procedure is: `display-guard.sh stop STATEFILE`, then `restore STATEFILE`, which prints `DISPLAY-GUARD restored <unit> active` per unit and exits 0 only if all are active (read from source: `rk-hvs-session-checklist.md`); the manual equivalent is `systemctl start <unit> && systemctl is-active <unit>`, which must print `active` (read from source: [`rk3588-vc4-board-procedure.md`](rk3588-vc4-board-procedure.md) section 4).

## NanoPC-T6 (RK3588, VOP2)

| Item | Fact | Tag | Source |
|---|---|---|---|
| Kernel | `uname -r` = `6.18.55-current-rockchip64`; `uname -v` = `#1 SMP PREEMPT Sat Oct  3 10:39:03 UTC 2026` | observed 2026-11-28 | [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) |
| Kernel, other runs | the same `6.18.55-current-rockchip64` on the zpos run (12:30Z) and in the recorded data (2026-11-27 and 2026-11-28) | observed 2026-11-28 | [`rk3588-vop2-zpos-session-2026-11-28.md`](rk3588-vop2-zpos-session-2026-11-28.md), [`rk3588/README.md`](../crates/composition-drm/tests/data/rk3588/README.md) |
| Display owner found | `display-manager`, `gdm`, `lightdm`, `sddm`, `weston`: `inactive` five times; `fuser` on `/dev/dri/card*`: no holder. The kernel fbcon was the only display client | observed 2026-11-28 | [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) |
| Display owner found, 2026-11-27 | display-manager, gdm, lightdm, sddm inactive before and after; no process held the device | observed 2026-11-27 | [`rk3588-vc4-board-procedure.md`](rk3588-vc4-board-procedure.md), [`rk3588/README.md`](../crates/composition-drm/tests/data/rk3588/README.md) |
| Stop / start | nothing stopped, so `display-guard.sh` had nothing to guard (topology session) or was not needed (zpos session) | observed 2026-11-28 | [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md), [`rk3588-vop2-zpos-session-2026-11-28.md`](rk3588-vop2-zpos-session-2026-11-28.md) |
| Shown-unchanged line | topology session: the same `systemctl is-active` command afterwards, `inactive` five times; zpos session: `display-manager` `inactive` afterwards (only that unit was re-checked, so the other after-states were not recorded) | observed 2026-11-28 | [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md), [`rk3588-vop2-zpos-session-2026-11-28.md`](rk3588-vop2-zpos-session-2026-11-28.md) |
| Profile check | display manager, gdm, lightdm and sddm inactive before and after | observed 2026-11-28 | [`rk3588/README.md`](../crates/composition-drm/tests/data/rk3588/README.md) |
| DRM source | topology session: `props` and `probe` read only, `kms_sweep` as DRM master. zpos session: `TEST_ONLY` requests, source not named in the doc. Profile check: DRM master. 2026-11-27 scenarios: both master and kernel lease worked (the lease held primary 33 and overlays 45, 51, 57, 63, 69, 75) | observed 2026-11-28 (2026-11-27 for the lease) | [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md), [`rk3588-vop2-zpos-session-2026-11-28.md`](rk3588-vop2-zpos-session-2026-11-28.md), [`rk3588/README.md`](../crates/composition-drm/tests/data/rk3588/README.md), [`rk3588-vc4-board-procedure.md`](rk3588-vc4-board-procedure.md) |
| `/tmp` | binaries ran from a session directory under the board's `/tmp`; it was removed ("No such file" on listing). The zpos session copied `zpos_probe` to `/tmp` and removed it with its output file (no listing quoted) | observed 2026-11-28 | [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md), [`rk3588-vop2-zpos-session-2026-11-28.md`](rk3588-vop2-zpos-session-2026-11-28.md) |
| Display state | HDMIA-1 connected at 1920x1080@60 on CRTC 81; HDMIA-2 disconnected; CRTC 82 inactive. Nothing committed | observed 2026-11-28 | [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) |

## Raspberry Pi 5 (BCM2712, HVS6)

| Item | Fact | Tag | Source |
|---|---|---|---|
| Kernel | `uname -r` = `6.18.50+rpt-rpi-2712` (the scale session doc records no `uname -v`) | observed 2026-11-28 | [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md) |
| Kernel, 2026-11-27 | the same `6.18.50+rpt-rpi-2712` in the recorded dumps and sweeps | observed 2026-11-27 | [`bcm2712/README.md`](../crates/composition-drm/tests/data/bcm2712/README.md) |
| Display owner found | `display-manager`, `gdm`, `lightdm`, `sddm`, `weston`: all `inactive`; no process held the card. The image has no display manager or compositor; only the tty1 and serial getty run | observed 2026-11-28 | [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md), [`bcm2712/README.md`](../crates/composition-drm/tests/data/bcm2712/README.md) |
| Stop / start | nothing stopped, nothing to restore | observed 2026-11-28 | [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md) |
| Shown-unchanged line | "the same five units: all `inactive`" after the run. The 2026-11-27 sweeps and the 2026-11-28 profile check recorded the same inactive state before and after | observed 2026-11-28 | [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md), [`bcm2712/README.md`](../crates/composition-drm/tests/data/bcm2712/README.md) |
| DRM source | DRM master, taken by each example itself, no lease; run as root. `card1` is `vc4`, `card0` is v3d (render only) | observed 2026-11-28 | [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md), [`bcm2712/README.md`](../crates/composition-drm/tests/data/bcm2712/README.md) |
| `/tmp` | `probe`, `props`, `scale_probe`, `kms_sweep` copied to a directory under `/tmp`, removed at the end (`ls` afterwards: no such directory) | observed 2026-11-28 | [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md) |
| Display state | HDMI-A-1 on CRTC 94, 1920x1080 @ 60 Hz; only `TEST_ONLY` requests in the scale session. The 2026-11-27 `replace` sweep and the profile check's `twoplane` made real commits; the recorded data notes the screen was not looked at afterwards | observed 2026-11-28 | [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md), [`bcm2712/README.md`](../crates/composition-drm/tests/data/bcm2712/README.md) |

## reTerminal (CM4, BCM2711, HVS5)

| Item | Fact | Tag | Source |
|---|---|---|---|
| Kernel | `uname -r` = `6.12.47+rpt-rpi-v8` | observed 2026-11-28 | [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md) |
| Kernel, 2026-11-27 | the same `6.12.47+rpt-rpi-v8` in the recorded dumps | observed 2026-11-27 | [`bcm2711/README.md`](../crates/composition-drm/tests/data/bcm2711/README.md) |
| Display owner found | `display-manager`, `gdm`, `lightdm`, `sddm`, `weston`: all `inactive`; `fuser` on `/dev/dri/card*`: no holder. The recorded data adds that the launcher is disabled for this lease | observed 2026-11-28 | [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md), [`bcm2711/README.md`](../crates/composition-drm/tests/data/bcm2711/README.md) |
| Stop / start | nothing stopped, so `display-guard.sh` was not needed | observed 2026-11-28 | [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md) |
| Shown-unchanged line | "same five units `inactive`, no holder" after the run | observed 2026-11-28 | [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md) |
| DRM source | master, no lease; the tool opened the card directly. `card0` is `vc4`, `card1` is `v3d` (render only) | observed 2026-11-28 | [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md) |
| `/tmp` | `probe` and `scale_probe` in a session directory under `/tmp`; removed, `ls` reported it missing. The 2026-11-28 profile-check binaries also ran from `/tmp` and were "removed afterwards" (no listing quoted) | observed 2026-11-28 | [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md), [`bcm2711/README.md`](../crates/composition-drm/tests/data/bcm2711/README.md) |
| Display state | built-in DSI panel 720x1280 @ 60 Hz connected; `TEST_ONLY` only in the scale session. No camera or KVM, so no picture was judged | observed 2026-11-28 | [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md), [`bcm2711/README.md`](../crates/composition-drm/tests/data/bcm2711/README.md) |

## Using this page

- Before a session, run the same `systemctl is-active display-manager gdm lightdm sddm weston` and `fuser -v /dev/dri/card*` check ([`rk3588-vc4-board-procedure.md`](rk3588-vc4-board-procedure.md) section 4) and compare: all five inactive and no holder is the baseline on all three boards (inferred from the rows above; last observed 2026-11-28).
- After a session, `ls /tmp` on the board must not show the session directory, and `uname -r` must equal the kernel above; a different kernel means the board was updated, so the kernel comparison docs need a recheck (inferred).
- Gaps in the merged record: the zpos session re-checked only `display-manager` afterwards; no session quoted a `display-guard.sh restore` line because none stopped a unit; the zpos session did not quote its `/tmp` listing (inferred from the rows above).
