# SL1680 (Luna): board state after session B, checked over ssh, 2026-12-26

**Scope.** SL1680 (Synaptics) is **not listed in SoW §5.4**. This page counts toward **none of M1, M2 or M3**. It ticks no item of
the porting checklist, runs no scenario and makes no backend decision.

This page continues the session-B record `4a09e0d0:docs/observed/sl1680-board-scenarios-2026-12-01.md` (removed from the tree in
the docs pruning; its facts are in [`../platform-capabilities.md`](../platform-capabilities.md#synaptics-sl1680-luna), which this
page does not edit). Session A is `27bbf300:docs/observed/sl1680-board-first-contact-2026-11-30.md`. Plan #395, item
`luna-restore-check`. Readiness page: [`../sl1680-sow54-readiness-r2.md`](../sl1680-sow54-readiness-r2.md).

Tags: **observed (2026-12-26, ssh)** = read on the board this date over ssh; **observed (2026-12-26, KVM)** = HDMI capture,
three screenshots, last one used ([`../kvm-capture-compare.md`](../kvm-capture-compare.md)); **inferred** = drawn from tagged lines.
Host names, addresses, user names and container IDs are left out.

## Board state after the session

### Reference values

Session A (2026-11-30) read only debugfs, which prints `normalized-zpos` (0 on all three planes) and no `alpha` line; it recorded
no property values. The first property values on record were read by session B with `props` **before any harness run**
(2026-12-01 16:40:26 UTC): plane 32 zpos 2 / alpha 4095, plane 37 zpos 1, plane 40 zpos 0 / alpha 8191. These are the target
values here. After session B's runs (2026-12-01 16:43 UTC) they were plane 32 zpos 0 / alpha 8191, plane 37 zpos 1, plane 40
zpos 1 / alpha 8191 (observed (2026-12-01, ssh), session B).

### What was read on 2026-12-26

| Item | Value | Tag |
| --- | --- | --- |
| Board up since | 2026-12-25 04:18:41 UTC (`uptime -s`); kernel 6.12.11; i.e. the board has rebooted since session B | observed (2026-12-26, ssh) |
| Plane 32 (`PLANE_MAIN`, Overlay) | `zpos` range 0..=2 **= 2**; `alpha` range 0..=8191 **= 4095**; `mute` = 0; no CRTC, no fb | observed (2026-12-26, ssh), `props` at 11:05:46 UTC and again at 11:06:59 UTC, same values |
| Plane 37 (`PLANE_PIP`, Primary, DSI CRTC) | `zpos` range 0..=2 **= 1**; no `alpha` property; no CRTC, no fb | observed (2026-12-26, ssh) |
| Plane 40 (`PLANE_GFX1`, Primary) | `zpos` range 0..=2 **= 0**; `alpha` range 0..=8191 **= 8191**; `mute` = 0; CRTC 45, fb 51 | observed (2026-12-26, ssh) |
| debugfs `state` | plane 40 on crtc-0 with fb 51 `allocated by = [fbcon]`, XR24 1920x1080 linear; planes 32 and 37 `crtc=(null)`; `normalized-zpos=0` and `rotation=1` on all three; crtc-0 1920x1080@60, crtc-1 off; HDMI-A-1 on crtc-0, DSI-1 none | observed (2026-12-26, ssh) |
| debugfs `clients` | header only: no DRM client, no master | observed (2026-12-26, ssh) |
| `modetest` | not installed (as in session A); `props` (cross-built static aarch64 from this commit's tree, copied to `/tmp`, removed afterwards) was used instead. It only reads: no master, no property set, no commit | observed (2026-12-26, ssh) |

Each value above was read twice, at 11:05:46 ("before") and 11:06:59 UTC ("after"), with no DRM client in between
(observed (2026-12-26, ssh)).

**Comparison:** all five values equal the pre-harness values of session B. The values session B left (plane 32 zpos 0 / alpha
8191, plane 40 zpos 1) are gone. The reboot of 2026-12-25 reset them (inferred, as session B predicted; nothing between session B
and this check is on record that set them). **Nothing was restored, because nothing differed.** No property was set, no DRM
master was taken, no harness binary was run.

### The display client `keyhole`

| Item | Session A (2026-11-30) | Now (2026-12-26) | Tag |
| --- | --- | --- | --- |
| Image | `keyhole-qmg:dev` | `keyhole-qmg:dev`, image id `sha256:5f95c300…`, image created 2026-11-29 07:43 UTC (before session A) | observed (2026-12-26, ssh) |
| Container | started 2026-11-30 06:59 UTC by the owner's own start script, restart policy `no` | **a different container**: created and started 2026-12-25 04:42 UTC, restart policy `on-failure` | observed (2026-12-26, ssh) |
| How started | by hand with the owner's start script, no systemd unit | a systemd unit of the owner's project, `keyhole-app.service` (oneshot, runs the same start script at boot), present now, absent in session A's unit list | observed (2026-12-26, ssh) |
| State at the start of this check | running | **`Exited (1)`** at 2026-12-26 11:00:55 UTC, about 3 minutes **before** this check's first ssh (11:04:18 UTC) | observed (2026-12-26, ssh) |

Why it was stopped (observed (2026-12-26, ssh), from the journal): at 11:00:54 UTC an ssh session ran
`sudo systemctl disable --now keyhole-app`; the container exited at 11:00:55 and dockerd logged that it will not be restarted. The
unit is now `disabled` and `inactive`. That command did not come from this check (its first command ran at 11:04:18). The
journal before it shows the owner's project working on its map data that night (fetch and merge jobs, a storage
remount). The stop is therefore a deliberate act of the owner's other work, not a leftover of session B (inferred).

The difference in image/container against session A is reported and **not fixed** (the item forbids rebuilding, recreating or
reconfiguring the container). The look of the application after session B can no longer be checked: the container session B
restarted is gone, replaced by the one of 2026-12-25.

**keyhole was not started by this check.** Session A's restore recipe (`docker start keyhole`) applies to a container this
project stopped. This one was stopped and its unit disabled by the owner's side minutes before; starting it would undo that. The
board is left as this check found it. Whether keyhole should run is for the owner; see the open point in the readiness page.

### Screen

Before (around 11:05 UTC) and after (around 11:07 UTC) on 2026-12-26 (three screenshots, last used, 1920x1080): **black**, all three frames
(observed (2026-12-26, KVM)). This matches the debugfs state: plane 40 scans out the kernel console's framebuffer and no
application is drawing (inferred). No key or mouse input was sent.

### Files and configuration

`/tmp/hwl-restore/props` was copied to the board twice (one read each) and removed after each read; `/tmp` holds nothing from this check at the end
(observed (2026-12-26, ssh)). No package, no boot, U-Boot, udev, seat or display configuration change, no reboot. `tailscale` and
the other containers were not touched.

### Summary lines

```
STATE plane=32 zpos before=2 after=2 target=2 alpha before=4095 after=4095 target=4095 restored=no (equal)
STATE plane=37 zpos before=1 after=1 target=1 restored=no (equal)
STATE plane=40 zpos before=0 after=0 target=0 alpha before=8191 after=8191 target=8191 restored=no (equal)
STATE keyhole found=Exited(1) at 2026-12-26 11:00:55 UTC (stopped by the owner's unit disable) left=Exited, not started
STATE keyhole container differs from session A (created 2026-12-25, restart on-failure, unit keyhole-app); not fixed
```
