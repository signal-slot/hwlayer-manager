# Verdin AM62P, A53 Linux (`tidss`) on Torizon: does a tidss unbind/bind bring the display back? 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page answers the rows "Whether a tidss re-bind recovers without a reboot" and the SHARE route row of [`platform-capabilities.md`](platform-capabilities.md). Both say this was never tried. The only earlier data point was an I2C1 rebind on 2026-11-30, after which the bridge did not come back and only a reboot restored the display. The expectations come from the source study [`am62p-tidss-rebind-source.md`](am62p-tidss-rebind-source.md) ("the source study" below). The camera method follows [`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) and [`am62p-tidss-overlay-only-2026-12-15.md`](am62p-tidss-overlay-only-2026-12-15.md). The session ran on the leased board on 2026-12-15, board clock 10:24:19Z to 10:46:30Z (UTC), across three boots.

**Nothing on this page counts toward any milestone (no M3 claim).** Only the A53 Linux `tidss` path was used. The R5F stayed `offline` throughout. This is not the R5F display route.

**The answer (observed 2026-12-15): whether a tidss re-bind recovers without a reboot: no.** In detail:

1. A sysfs unbind is impossible. `/sys/bus/platform/drivers/tidss/` has no `unbind` or `bind` file, so writing the device name fails (`tee: ... Permission denied`). This matches the source study's row E1 (`suppress_bind_attrs = true`).
2. The only runtime route is unloading and reloading the module: `rmmod tidss`, then `modprobe tidss` (`CONFIG_DRM_TIDSS=m`). That was done twice. The unload is clean every time. The reload probes and prints `[drm] Initialized tidss ... on minor 0`, `/dev/dri/card0` and `/dev/fb0` come back, and LVDS-1 reads `connected`. About 80 ms later, the fbdev client's first modeset oopses with a NULL pointer dereference in `sn65dsi83_atomic_pre_enable`, as the source study's row B5 predicted.
3. With this image's `kernel.panic_on_oops = 1` and `kernel.panic = 5`, the oops panics the kernel and the board **restarts by itself** (run 1). With `panic_on_oops` set to 0 for one boot only (run 2), the board stays up, but the DRM device is wedged. Opening `/dev/dri/card0` blocks in `drm_master_open` (D state), the `tidss` interrupt count stops moving, the panel stays black, and `slint-fx-demo` hangs in D state.
4. A reboot (`sudo -n systemctl reboot`, still Torizon) restored everything: a quadrant commit showed on the panel (camera-check `VERDICT: PASS`), and `slint-fx-demo` rendered again.

So by the item's definition ("`/dev/dri/card0` back with a connected connector, a commit shows on the panel, and the container renders again"), the first condition is met on paper, and the second and third fail. Two reboots were needed: one automatic (panic) and one by command. Both stayed on the Torizon boot chain, and the last check prints `TORIZON UP` (end of page).

Tags used on this page:
- **observed (2026-12-15)**: seen in this session on the board, with the raw file that holds it.
- **read from source**: from [`am62p-tidss-rebind-source.md`](am62p-tidss-rebind-source.md) (Toradex `toradex_ti-linux-6.6.y` at `81fb03d3794671a801d80fa78adfe4fb108af5a8`). Not re-read for this page.
- **inferred**: a conclusion drawn from the above. Not seen directly.
- **not measured**: not looked at in this session.

The raw files are in `am62p-tidss-rebind-2026-12-15/` (§9). Every text file from the board went through the boot-id substitution and `scripts/redact-board-log.sh`. The boot ids are written `<boot-id-1>` to `<boot-id-3>`, the ssh destination `<board>`, and the `mktemp` directory `/tmp/tidss-rb.XXXXXX`. The serial console (`<console>`) was **not used**: ssh never stayed lost for long enough to need it.

## 1. Versions and tools

| Item | Value |
| --- | --- |
| Board | Toradex Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker, kernel `6.6.138-7.6.1`, the same ostree deployment on all three boots (`torizon-check.txt`, observed 2026-12-15) |
| Display chain | `30220000.dss` (tidss) to `30500000.dsi` (`cdns-dsi`) to SN65DSI83 on I2C (`sn65dsi83 2-002c`) to panel `panel-rvt70hslnwca0`, LVDS-1 1024x600. Seen in the boot log's dependency lines (`dmesg-boot1-display.txt`, observed 2026-12-15). This settles the source study's "inferred" chain |
| Kernel config | `CONFIG_DRM_TIDSS=m`, `CONFIG_DRM_TI_SN65DSI83=m`, `CONFIG_DRM_CDNS_DSI=m`, `CONFIG_FB_SIMPLE=y`, `CONFIG_SYSFB_SIMPLEFB` not set, `CONFIG_FRAMEBUFFER_CONSOLE=y` (`/proc/config.gz`, observed 2026-12-15) |
| Panic settings | `kernel.panic_on_oops = 1`, `kernel.panic = 5`, `kernel.sysrq = 16`. The systemd hardware watchdog (`K3 RTI Watchdog`) runs with `RuntimeWatchdogUSec=30s` and `RebootWatchdogUSec=1min` (observed 2026-12-15) |
| Console | Kernel command line has `fbcon=map:3`. The only vtconsole is `vtcon0` `(S) dummy device`, `bind=1`. So no fbcon/vtcon unbind was needed or done (`state-*.txt`, observed 2026-12-15) |
| Repository commit | `b62f1405429b` (main tip at the start), no local changes when the tools were built |
| Build | `scripts/cross-aarch64.sh -p composition-drm --example plane_commit --example props`: `aarch64-unknown-linux-musl`, ELF 64-bit ARM aarch64, statically linked |
| On the board | `plane_commit` and `props` in a fresh `mktemp -d /tmp/tidss-rb.XXXXXX`. Copied again on each boot because `/tmp` does not survive a reboot. Run as the lease user (group `video`). `rmmod`, `modprobe`, `sysctl`, `dmesg`, `systemctl reboot` and the `/proc/*/fd` scan ran with `sudo -n`. All removed at the end (`ls -d /tmp/tidss-rb.*`: `No such file or directory`, `torizon-check.txt`) |
| Camera | The leased camera's server. Every picture is its own perspective-corrected output (`take_screenshot` with fixed `manual_corners`, 1024x600, the camera's lens correction applied), so it is clean (no drawn outlines). Focus, exposure and white balance were **locked** on the first quadrant commit (`calibrate_camera`: lens 4.26 dpt, shutter 30.0 ms, gain 1.24) and returned to automatic at the end. One lock and one set of corners served every picture |

## 2. Before the unbind (observed 2026-12-15)

- 10:24:19Z: `TORIZON UP`, `BOOT_ID <boot-id-1>`, `PROC_UPTIME 1286.72` (`torizon-check.txt`). `slint-fx-demo` was running. Picture `slint-before-rectified.jpg` shows the slint shader demo (a room light then made a bright reflection at the upper left).
- State with the demo running (`state-0-running.txt`): `/sys/bus/platform/drivers/tidss/` holds `30220000.dss`, `module`, `uevent`, and **no `bind` or `unbind`**. `tidss` refcount 4. `card0-LVDS-1 status=connected enabled=enabled dpms=On modes=1024x600`. The `/proc/*/fd` scan shows the demo's process `shader-effects` holding `/dev/dri/card0` once and `renderD128` 11 times. (`fuser` printed nothing on this image even for a held node, so the scan replaced it.)
- `docker stop slint-fx-demo` at 10:28:28Z, exit 0 (`stop.txt`). With the demo stopped (`state-1-stopped.txt`): `tidss` refcount **0**, no holder of `/dev/dri/*` or `/dev/fb0`, `devices_deferred` empty, connector unchanged.
- `scripts/am62p-dss-regdump.sh`, as the lease user and with `sudo -n`: `REGDUMP SKIP: neither devmem nor devmem2 found` (`regdump.txt`).
- `props` (`props-before.txt`): CRTC 38 1024x600@59 active, connector 40 LVDS-1 Connected, plane 31 on CRTC 38 with fb 48.
- Reference commit at 10:29:00Z (`commit-before.txt`): `plane_commit --layer plane=31,format=XR24,src=1024x600,dst=0,0,1024x600,pattern=quadrants --hold-ms 60000` printed `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=31 fb=52`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok`, `exit=0`. Picture `quadrants-before-rectified.jpg`: red, green, blue and white quadrants. The panel between commits was black (`idle-before-rectified.jpg`).

> Later measurement (2026-12-16): only the idle baseline of the DSS registers was measured (observed 2026-12-16). The state after an unbind or rebind stays not measured, since the rebind was not repeated. See [`am62p-dss-regdump-2026-12-16.md`](am62p-dss-regdump-2026-12-16.md) §10 and §11.

## 3. The sysfs unbind (observed 2026-12-15)

`unbind-sysfs.txt`, 10:31:21Z, verbatim apart from the date line:

```
ls: cannot access '/sys/bus/platform/drivers/tidss/unbind': No such file or directory
ls: cannot access '/sys/bus/platform/drivers/tidss/bind': No such file or directory
30220000.dss
tee exit 1
tee: /sys/bus/platform/drivers/tidss/unbind: Permission denied
30220000.dss
module
uevent
```

(`30220000.dss` printed by `echo ... | tee` is `tee`'s own echo of its input.) Nothing was unbound. The driver file is absent because tidss sets `.suppress_bind_attrs = true` (read from source, row E1 of the source study). **So "unbind/bind via sysfs" cannot be done on this kernel.** The rest of this page uses the one runtime route that runs `tidss_remove` and a fresh `tidss_probe`: unloading and reloading the `tidss` module (source study rows E2 and E3). Only `tidss` was unloaded. `ti_sn65dsi83`, `cdns_dsi`, `cdns_dphy`, `display_connector`, I2C1 and the bridge were not touched (`lsmod` lines in `state-*.txt`).

## 4. Run 1: `rmmod tidss` / `modprobe tidss` with the image's own panic settings (observed 2026-12-15)

- **Unload**, 10:31:29Z: `sudo -n timeout 30 rmmod tidss` returned `rmmod exit 0` at once (`run1-rmmod.txt`). **No dmesg line** was logged by the unload (`dmesg-run1.txt`: 0 new lines). Afterwards (`state-2-unloaded.txt`): `/sys/bus/platform/drivers/tidss/` gone, `/dev/dri` holds only `card1` and `renderD128` (the GPU), `/dev/fb0` gone, `/sys/class/graphics` holds only `fbcon`, `card0-LVDS-1` gone, and the `tidss` line has left `/proc/interrupts`. The panel stayed black: `camera-check-unloaded-vs-idle-before-same.txt` compares it with the idle panel before the unload, `VERDICT: PASS` (four regions, distances 3.2 to 10.9 against threshold 30). Picture `unloaded-rectified.jpg`. `regdump.txt`: `REGDUMP SKIP` again.
- **Reload**, 10:32:00Z: `sudo -n timeout 60 modprobe tidss` returned `modprobe exit 0` (`run1-modprobe.txt`). A few seconds later dmesg was **shorter** than before the reload. At 10:33:02Z the board had a new boot id (`<boot-id-2>`) with `/proc/uptime` 52.99 s, so the kernel had started again at about 10:32:09Z. `journalctl --list-boots` listed only the new boot (the journal is volatile), and `/sys/fs/pstore` was empty. **The first boot's probe log is lost** (`dmesg-run1.txt`, `command-log.txt` step 19a).
- **Inferred:** the reload hit the oops that run 2 recorded (§5), and `panic_on_oops = 1` with `panic = 5` turned it into a panic and a reset about 5 s later. The timing fits: reload at 10:32:00Z, new kernel at about 10:32:09Z. No `systemctl reboot` and no serial console were involved.
- 10:33:55Z: `sh scripts/am62p-torizon-check.sh --boot-id-before <boot-id-1> <board>` printed `BOOT_ID <boot-id-2>`, `PROC_UPTIME 106.15`, `SYSTEMD running`, **`TORIZON UP`** (`torizon-check.txt`). The panel was black (`after-auto-reboot-rectified.jpg`; the room light was switched off at about this time, so the reflection is gone from here on). `slint-fx-demo` stayed stopped: its restart policy is `unless-stopped`, and it had been stopped.

## 5. Run 2: the same with `panic_on_oops = 0`, to read the oops (observed 2026-12-15)

To get the dmesg evidence that run 1 lost, `sudo -n sysctl -w kernel.panic_on_oops=0` was set at 10:34:10Z (`run2-sysctl.txt`). This is a runtime value for that boot only, and the next boot showed `1` again. It was chosen because the systemd hardware watchdog (1 min on reboot) and `/proc/sysrq-trigger` were there as fallbacks if the kernel hung. Neither was needed.

- **Unload**, 10:34:18Z: `rmmod exit 0`, `/dev/dri` with `card1` and `renderD128` only, no new dmesg line (`run2-rmmod.txt`).
- **Reload**, 10:34:22Z: `modprobe exit 0` at once. Then dmesg (`run2-modprobe-dmesg.txt`), key lines verbatim:

```
[  132.698698] OF: graph: no port node found in /bus@f0000/dss@30220000/oldi-txes/oldi@1/ports
[  132.708440] [drm] Initialized tidss 1.0.0 20180215 for 30220000.dss on minor 0
[  132.717019] tidss 30220000.dss: [drm] fb0: tidssdrmfb frame buffer device
[  132.794665] Unable to handle kernel NULL pointer dereference at virtual address 0000000000000320
[  132.860616] Internal error: Oops: 0000000096000005 [#1] PREEMPT SMP
[  132.959988] CPU: 3 PID: 562 Comm: kworker/3:3 Tainted: G           O       6.6.138-7.6.1 #1-Torizon
[  132.975617] Workqueue: events output_poll_execute
[  132.987282] pc : sn65dsi83_atomic_pre_enable+0x15c/0x598 [ti_sn65dsi83]
[  133.077502]  sn65dsi83_atomic_pre_enable+0x15c/0x598 [ti_sn65dsi83]
[  133.083766]  drm_atomic_bridge_call_pre_enable+0x48/0x80
[  133.089073]  drm_atomic_bridge_chain_pre_enable+0xe0/0x134
[  133.094551]  drm_atomic_helper_commit_modeset_enables+0x20c/0x320
[  133.100639]  tidss_atomic_commit_tail+0x4c/0xa8 [tidss]
[  133.117980]  drm_client_modeset_commit_atomic+0x214/0x280
[  133.133281]  __drm_fb_helper_restore_fbdev_mode_unlocked+0xa0/0xe0
[  133.139452]  drm_fb_helper_hotplug_event+0xe8/0xf8
[  133.144232]  drm_fbdev_dma_client_hotplug+0x28/0xcc
[  133.153538]  output_poll_execute+0x220/0x244
[  133.178428] ---[ end trace 0000000000000000 ]---
```

  The full trace, registers and module list are in the file. The `oldi@1` line is not new: the boot log prints it three times at 1.69 to 1.79 s (`dmesg-boot1-display.txt`). **None of these appeared:** `-EPROBE_DEFER`, `bridge attach failed: -16`, `failed to attach DSI host`, `Bad HW state`, `SYNC LOST`, `underflow`, `WARNING`. `devices_deferred` stayed empty.
- **What it shows.** The probe itself succeeded (`modprobe` exit 0, `Initialized tidss`, `fb0`). The bridge was found again and attached without `-16` (source study row B1, observed now). The **first modeset** through the SN65DSI83 then dereferenced a NULL pointer. That modeset is the fbdev client's, run from the connector poll worker about 80 ms after the probe. The fault is at a small offset (0x320), which fits the source study's row B5: `sn65dsi83_detach` sets `ctx->dsi = NULL` when the old DRM device goes away, the I2C bridge is not re-probed, and `sn65dsi83_atomic_pre_enable` then reads `ctx->dsi->...`. That this exact field is the NULL is **inferred**: the trace names the function, not the field. The source study's row F2 put the first modeset inside `tidss_probe`. It actually ran from `output_poll_execute` after `modprobe` had returned (observed). The effect is the same.
- **State after the oops** (`state-5-run2-after-oops.txt`, 10:34:50Z): the tidss device is bound again, refcount 0, `/dev/dri/card0` and `/dev/fb0` present, `card0-LVDS-1 status=connected enabled=enabled dpms=On`. On paper, the card is back. But:
  - `tidss` interrupts were 598 at 10:34:50Z, 598 at 10:36:28Z and 598 at 10:37:43Z (`state-5-run2-after-oops.txt`, `run2-hang.txt`, `run2-container-start.txt`). No vblank or any other DSS interrupt was taken.
  - `props` (opens `/dev/dri/card0`) **hung**. `timeout 30` could not stop it, and the host killed the ssh session after 60 s (`props-run2-after-oops.txt`). `run2-hang.txt` at 10:36:28Z: `props` in state `D` in `drm_master_open`, with stack `drm_master_open` ← `drm_open_helper` ← `drm_open` ← `chrdev_open` ← `openat`. **Inferred:** the oopsed kworker died holding a DRM lock that `drm_master_open` needs. So `plane_commit` (which opens the same node and becomes master) could not be run. It was **not** tried, since it would have hung the same way.
  - The panel stayed black: `run2-after-oops-rectified.jpg`. `camera-check-run2-after-oops-nominal.txt`, verbatim result: every quadrant region measured `(1.0, 1.0, 1.0)`, `VERDICT: FAIL`.
  - `docker start slint-fx-demo` at 10:36:41Z: `docker start exit 0`, `running=true`, but at 10:37:43Z its process `shader-effects` was in state `Ds`, the container log had no `Rendering at` line, and the panel was still black about 75 s after the start (`run2-container-start.txt`, `run2-container-start-rectified.jpg`, `camera-check-run2-container-start-nominal.txt` `VERDICT: FAIL`).
- `scripts/am62p-dss-regdump.sh` was not run again in run 2: on this image it can only print `REGDUMP SKIP` (§2). **The DSS IRQ status registers were not measured.** The frozen `/proc/interrupts` count is the only interrupt evidence.

## 6. Reboot and recovery (observed 2026-12-15)

- 10:38:02Z: `sudo -n systemctl reboot`, `reboot exit 0` (`reboot.txt`).
- `sh scripts/am62p-torizon-check.sh --boot-id-before <boot-id-2> <board>`, run every 10 s: `TORIZON NOT-UP ssh failed` from 10:38:23Z to 10:41:44Z, then **`TORIZON UP`** at 10:41:57Z with `BOOT_ID <boot-id-3>` and `PROC_UPTIME 48.23` (`torizon-check.txt`). So the new kernel started at about 10:41:09Z. **The shutdown took about 3 minutes** (command to new kernel), and command to `TORIZON UP` took about 4 minutes. The 2026-12-12 session's reboots took about 1 minute from command to `TORIZON UP` ([`am62p-r5f-unbind-run-report-2026-12-12.md`](am62p-r5f-unbind-run-report-2026-12-12.md)). **Inferred:** the two D-state tasks (`props`, `shader-effects`) and the wedged DRM device made systemd wait out its stop timeouts, or made the kernel's device shutdown wait until the 1-minute reboot watchdog reset the SoC. All five `K3 RTI Watchdog` devices read `bootstatus=0` afterwards, which does not tell the two apart (not measured further; the previous boot's log is gone, volatile journal).
- The serial console was not needed: the board came back on its own each time.
- `slint-fx-demo` started with the boot (it was running when the reboot was ordered; `StartedAt` 10:41:44Z). The panel was still black at about 10:42:15Z (`after-reboot-early-rectified.jpg`). The `tidss` interrupt count then rose (895 at 10:42:28Z, 2751 at 10:43:07Z), and at about 10:43:15Z the camera showed the shader demo (`slint-after-reboot-rectified.jpg`). That is a 30 to 60 s start delay, as on the overlay-only page.
- Commit check after the reboot: `docker stop slint-fx-demo` at 10:43:32Z (`stop.txt`). `props-after-reboot.txt` is **identical** to `props-before.txt` (`diff`: no output: the same object ids, fb 48 on plane 31). The same quadrant commit at 10:43:49Z (`commit-after-reboot.txt`) printed `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=31 fb=52 zpos=0 alpha=65535`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok`, `exit=0`. Picture `quadrants-after-reboot-rectified.jpg`.

Camera checks of the post-reboot commit (A/B as the files say), verbatim:

`camera-check-run2-after-oops-vs-quadrants-after-reboot-changed.txt` (A = panel after the oops, B = commit after the reboot):

```
PASS  compare 31-tl-red        want changed distance  222.7 threshold  30.0  A (  1.0,  1.0,  1.0) B (222.4, 25.2,  1.4)
PASS  compare 31-tr-green      want changed distance  271.0 threshold  30.0  A (  1.0,  1.0,  1.0) B (111.9,247.8, 16.1)
PASS  compare 31-bl-blue       want changed distance  196.0 threshold  30.0  A (  1.0,  1.0,  1.0) B (  0.5, 24.7,195.5)
PASS  compare 31-br-white      want changed distance  368.0 threshold  30.0  A (  1.0,  1.0,  1.0) B (194.5,220.0,224.6)
VERDICT: PASS
```

`camera-check-quadrants-after-reboot-nominal.txt`: all four regions `PASS` against pure sRGB colours at tolerance 120 (green 113.3, the closest), `VERDICT: PASS`. The same file on the pre-unbind picture (`camera-check-quadrants-before-nominal.txt`) fails on green only (121.5). That is this camera's known red-tinted green (overlay-only page §3.3), plus the room light that was still on then.

`camera-check-quadrants-before-vs-after-reboot-same.txt` (A = before the unbind, B = after the reboot, `same` at 30): green 18.2, blue 24.1, white 3.1 `PASS`, red **59.1 `FAIL`**, so `VERDICT: FAIL`. The red region's green and blue channels dropped from (62.9, 46.9) to (25.2, 1.4) while red stayed at about 223. That is the room light that was on in A and off in B, adding a grey veil to the red quadrant near the reflection (inferred: the reflection's halo reached x 400 in A). It is not a change of the panel signal. The regions were fixed before the first judgement and were not moved.

- **Restore**: `docker start slint-fx-demo` at 10:45:27Z, `docker start exit 0`, `running=true`, the `tidss` count rising from 10:45:54Z, log `Rendering at 1024x600` (`restore.txt`). The demo was back on the camera at about 10:46:20Z (`after-restore-rectified.jpg`).

## 7. Timeline summary

| UTC (board) | Event | Boot |
| --- | --- | --- |
| 10:24:19 | `TORIZON UP`, demo running | `<boot-id-1>` |
| 10:28:28 | demo stopped, tidss refcount 0 | 1 |
| 10:29:00 | reference quadrant commit, photographed | 1 |
| 10:31:21 | sysfs `unbind`: no such file, nothing done | 1 |
| 10:31:29 | run 1 `rmmod tidss`: ok, card0/fb0/LVDS-1 gone, no dmesg | 1 |
| 10:32:00 | run 1 `modprobe tidss`: exit 0, then the board restarted by itself (about 10:32:09 new kernel) | 1 to 2 |
| 10:33:55 | `TORIZON UP` with `--boot-id-before <boot-id-1>` | `<boot-id-2>` |
| 10:34:10 | `panic_on_oops=0` (this boot only) | 2 |
| 10:34:18 / 10:34:22 | run 2 `rmmod` ok / `modprobe` exit 0, oops in `sn65dsi83_atomic_pre_enable` (kworker) | 2 |
| 10:34:50 to 10:37:43 | card0 present, LVDS-1 `connected`, but IRQs frozen, open of card0 hangs (D), demo hangs (Ds), panel black | 2 |
| 10:38:02 | `sudo -n systemctl reboot` | 2 |
| 10:41:57 | `TORIZON UP` with `--boot-id-before <boot-id-2>` | `<boot-id-3>` |
| 10:43:15 | demo renders again (photo) | 3 |
| 10:43:49 | quadrant commit after reboot: `COMMIT ok`, camera `VERDICT: PASS` | 3 |
| 10:46:30 | final `TORIZON UP`, demo running, `/tmp` tools removed | 3 |

## 8. What this run did not observe

- The DSS registers (IRQ status, VP enable) at any point: `REGDUMP SKIP` (no `devmem`/`devmem2` on the image, and nothing was installed). **Not measured.**
- Run 1's own dmesg of the reload (lost with the panic). That it was the same oops is **inferred** from run 2 and the timing.
- Whether a reload with the fbdev emulation off, or with `ti_sn65dsi83` also reloaded, would recover. Both are outside this item: the second would unbind the bridge, which this item does not do, and the source study's row B3 predicts `-16` from `cdns-dsi` for it. **Not measured.**
- Whether the 3-minute shutdown ended through the watchdog or through systemd timeouts (§6). **Not measured.**
- `plane_commit` on the reloaded driver: not run, because opening card0 hung (§5).
- The SHARE route (R5F owns the DSS, A53 releases and re-takes it). This page only shows what a tidss remove/probe on the A53 does. **No M3 claim.**

> Later measurement (2026-12-16): only the idle baseline of the DSS registers was measured (observed 2026-12-16). The state after an unbind or rebind stays not measured, since the rebind was not repeated. See [`am62p-dss-regdump-2026-12-16.md`](am62p-dss-regdump-2026-12-16.md) §10 and §11.

## 9. Raw files

In `am62p-tidss-rebind-2026-12-15/`:

| File | What |
| --- | --- |
| `command-log.txt` | every step with the host UTC time and the output file |
| `torizon-check.txt` | `am62p-torizon-check.sh`: before (boot 1), after the automatic restart (`--boot-id-before <boot-id-1>`), after the reboot (`--boot-id-before <boot-id-2>`), final, and the `/tmp` removal |
| `state-0-running.txt` ... `state-5-run2-after-oops.txt` | tidss driver dir, `lsmod`, refcount, `/dev/dri`, `/dev/fb*`, `/sys/class/drm`, connector status, vtconsoles, `/sys/class/graphics`, holders (`/proc/*/fd` scan), `devices_deferred`, container state, `tidss` interrupts |
| `stop.txt`, `restore.txt` | container stop (boot 1 and boot 3) and the final start with the interrupt count |
| `unbind-sysfs.txt` | the sysfs unbind attempt (§3) |
| `run1-rmmod.txt`, `run1-modprobe.txt`, `dmesg-run1.txt` | run 1 (§4) |
| `run2-sysctl.txt`, `run2-rmmod.txt`, `run2-modprobe-dmesg.txt`, `run2-hang.txt`, `run2-container-start.txt` | run 2 (§5), with the full oops |
| `reboot.txt` | the reboot command (§6) |
| `dmesg-boot1-display.txt` | the display lines of boot 1's log (dependency cycles, module loads, `Initialized tidss`). The full log is not committed |
| `props-before.txt`, `props-after-reboot.txt`, `props-run2-after-oops.txt` | `props` before, after the reboot (identical), and the hung run (empty apart from the ssh exit) |
| `commit-before.txt`, `commit-after-reboot.txt` | the two quadrant commits |
| `regdump.txt` | the two `am62p-dss-regdump.sh` results (`REGDUMP SKIP`) |
| `*-rectified.jpg` | the camera server's perspective-corrected pictures, 1024x600: `slint-before`, `quadrants-before`, `idle-before`, `unloaded`, `after-auto-reboot`, `run2-after-oops`, `run2-container-start`, `after-reboot-early`, `slint-after-reboot`, `quadrants-after-reboot`, `after-restore` |
| `expect-quadrants-nominal.json`, `expect-compare-changed.json`, `expect-compare-same.json` | camera-check expectation files. Regions in panel pixels: red x 420..490 y 30..120, green x 540..740 y 30..270, blue x 60..480 y 430..570, white x 540..990 y 330..570, chosen off the reflection and the green's moiré |
| `camera-check-*.txt` | each camera-check run with its command line first and `exit=` last |

## 10. Hygiene checks (run 2026-12-15 on the host)

- Every board text file went through the boot-id substitution and `scripts/redact-board-log.sh`.
- `python3 -I scripts/strip-photo-meta.py` printed `CLEAN` for each of the 11 JPEGs, and `sh scripts/check-photo-metadata.sh docs/am62p-tidss-rebind-2026-12-15/*.jpg` exited 0.
- `sh scripts/check-no-board-secrets.sh -- docs/am62p-tidss-rebind-2026-12-15/ docs/am62p-tidss-rebind-2026-12-15.md` printed `check-no-board-secrets: clean (files)`.
- `sh scripts/check-am62p-tidss-page.sh rebind docs/am62p-tidss-rebind-2026-12-15.md` printed `PAGE-CHECK OK rebind`.

## Draft rows (not applied)

These blocks are meant for the files named. This page does not edit them, because plans #450 and #451 own `docs/platform-capabilities.md` and `docs/open-issues.md`. Unless tagged otherwise, every row is observed on 2026-12-15 on the Verdin AM62P (Torizon OS 7.6.1, kernel `6.6.138-7.6.1`, Linux `tidss`, A53) and cites this page. None of it is milestone evidence (no M3 claim).

### For `docs/platform-capabilities.md` (TI AM62P section)

Replacement for the "Whether a tidss re-bind recovers without a reboot" row:

| Item | Value | Unit | Tag |
| --- | --- | --- | --- |
| Whether a tidss re-bind recovers without a reboot | **No.** No sysfs `bind`/`unbind` file exists (`suppress_bind_attrs`), so the only runtime route is `rmmod tidss` + `modprobe tidss` (tidss is a module). Unload is clean (card0, fb0, LVDS-1 gone, no dmesg). Reload probes (`Initialized tidss`, card0 and fb0 back, LVDS-1 `connected`, bridge attached without `-16`), then the fbdev client's first modeset oopses: NULL dereference in `sn65dsi83_atomic_pre_enable` from `output_poll_execute`. With the image's `panic_on_oops=1`/`panic=5`, the board restarts by itself. With `panic_on_oops=0`, the device is wedged: `tidss` IRQs frozen, open of card0 blocks in `drm_master_open`, panel black (camera `VERDICT: FAIL`), container hangs in D. Only a reboot restored the display (quadrant commit camera `VERDICT: PASS`, demo renders). The shutdown took about 3 min | `DSS` | observed (2026-12-15), Linux `tidss`, camera, [`am62p-tidss-rebind-2026-12-15.md`](am62p-tidss-rebind-2026-12-15.md); `suppress_bind_attrs` and the `ctx->dsi = NULL` path read from source ([`am62p-tidss-rebind-source.md`](am62p-tidss-rebind-source.md)); the NULL field and the cause of the slow shutdown inferred |

Sentence to add to the SHARE / R5F route row (the row stays not measured for the R5F route):

> A53-side release and re-take of the DSS by a tidss remove/probe does not work on Torizon OS 7.6.1. A sysfs unbind is not possible, and a module reload oopses in the SN65DSI83 bridge on the first modeset, so the DSS is only usable again after a reboot (observed (2026-12-15), Linux `tidss`, [`am62p-tidss-rebind-2026-12-15.md`](am62p-tidss-rebind-2026-12-15.md)). A route that hands the DSS from Linux to the R5F and back at runtime cannot rely on re-binding `tidss` with this kernel (inferred). Not measured on the R5F route itself; no M3 claim.

### For `docs/am62p-imx95-matrix.md` (AM62P column; a new "Display driver re-bind" row, or a sentence on the recovery row)

- **Display driver re-bind (A53 Linux):** No recovery without a reboot. No sysfs unbind (`suppress_bind_attrs`). `rmmod`/`modprobe tidss` re-probes, but the first modeset oopses in `sn65dsi83_atomic_pre_enable` (NULL), leaving card0 wedged, or rebooting the board with the image's `panic_on_oops=1`. A reboot restores it (observed (2026-12-15), Linux `tidss`, camera, [`am62p-tidss-rebind-2026-12-15.md`](am62p-tidss-rebind-2026-12-15.md)). The i.MX95 cell stays not measured.

### For `docs/open-issues.md`

> **AM62P: reloading `tidss` oopses in the SN65DSI83 bridge; no display recovery without a reboot** (observed 2026-12-15, Linux `tidss`, Torizon OS 7.6.1, kernel `6.6.138-7.6.1`). `tidss` has no sysfs `bind`/`unbind` (`suppress_bind_attrs`). After `rmmod tidss` + `modprobe tidss`, the probe succeeds, but the fbdev client's first modeset (`output_poll_execute` → `drm_fb_helper_hotplug_event` → `tidss_atomic_commit_tail` → `sn65dsi83_atomic_pre_enable+0x15c`) dereferences NULL (address 0x320). With the image's `panic_on_oops=1`, the board restarts. Otherwise card0 is wedged (open blocks in `drm_master_open`) until a reboot, and the reboot itself took about 3 min ([`am62p-tidss-rebind-2026-12-15.md`](am62p-tidss-rebind-2026-12-15.md)). Read from source ([`am62p-tidss-rebind-source.md`](am62p-tidss-rebind-source.md), row B5): `sn65dsi83_detach` sets `ctx->dsi = NULL`, and only the I2C probe sets it again. Which field was NULL is inferred. Possible ways forward, not tried: a kernel with an `sn65dsi83` that re-attaches its DSI device on bridge attach; reloading the whole chain (expected to hit the `cdns-dsi` `-16` of row B3); or keeping `tidss` loaded and handing over at the plane/CRTC level. Not milestone evidence; the R5F path was not used (no M3 claim).

## End of session: Torizon check

`sh scripts/am62p-torizon-check.sh --boot-id-before <boot-id-2> <board>` at 10:46:30Z, after the container restart and the `/tmp` removal (`torizon-check.txt`), verbatim apart from the boot id placeholder. `<boot-id-3>` differs from `<boot-id-2>` (the boot before the commanded reboot) and from `<boot-id-1>` (the boot at the start). No reboot happened after 10:41:09Z (`PROC_UPTIME` rose from 48.23 to 320.90, matching the 4 min 33 s between the checks):

```
DATE 2026-12-15T10:46:30Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  10:46:30 up 5 min,  1 user,  load average: 1.26, 0.78, 0.37
BOOT_ID <boot-id-3>
PROC_UPTIME 320.90
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```
