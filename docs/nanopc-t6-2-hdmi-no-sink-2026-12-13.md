# NanoPC-T6-2: why both HDMI connectors report disconnected, observed 2026-12-13

Read-only diagnosis session on the second NanoPC-T6 LTS (RK3588, `rockchip-drm` on `card0`, Armbian), over ssh only. It follows [`armadillo-x2-hdmi-no-sink-2026-12-13.md`](armadillo-x2-hdmi-no-sink-2026-12-13.md). The symptom comes from [`fences/release-producer-nanopc-t6-2-2026-12-13.md`](fences/release-producer-nanopc-t6-2-2026-12-13.md) (read, not edited). No mode was forced, nothing was written to the board, no module was loaded or unloaded, and the board was not rebooted.

**Verdict: PHYSICAL** (inferred from observed evidence): no sink or cable is presenting hot-plug-detect (HPD) to either HDMI TX port. The board-side stack (device tree, `dw-hdmi-qp`, HDPTX PHY, VOP2) is loaded, bound and healthy. This is for the farm owner to fix: check or plug a cable and a powered sink or the KVM into HDMI0 / HDMI1. One caveat is under "What would decide it".

## Not a milestone result

This page counts toward none of M1, M2 or M3. It is portability / bring-up evidence only.

Tags: **observed 2026-12-13** = printed by the board in this session (board `date -u`); **read from source** = the file or upstream code named; **inferred** = reasoned, not seen; **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Board time | `Sun Dec 13 11:26:13 AM UTC 2026` (`date -u`, one collection run) | observed 2026-12-13 |
| Kernel | `Linux <host> 6.18.65-current-rockchip64 #1 SMP PREEMPT Mon Nov 23 07:36:46 UTC 2026 aarch64` (host name scrubbed) | observed 2026-12-13 |
| Model | `FriendlyElec NanoPC-T6 LTS` (`/proc/device-tree/model`) | observed 2026-12-13 |
| Uptime | 291343 s (about 3.4 days), so the boot covers the earlier 2026-12-12 and 2026-12-13 runs | observed 2026-12-13 |
| Access | root over ssh, read-only commands (`cat`, `grep`, `od`, `dmesg`, `lsmod`, `fuser`) | observed 2026-12-13 |

## Connector status (the lines asked for)

From `/sys/class/drm/card0-*`, observed 2026-12-13 ([`connectors.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/connectors.txt)):

| Connector | status | enabled | dpms | modes | EDID |
| --- | --- | --- | --- | --- | --- |
| `card0-HDMI-A-1` (id 84, DDC `i2c-9` under `fde80000.hdmi`) | `disconnected` | `disabled` | `On` | 0 lines | `edid bytes: 0`, hexdump empty |
| `card0-HDMI-A-2` (id 87, DDC `i2c-10` under `fdea0000.hdmi`) | `disconnected` | `disabled` | `On` | 0 lines | `edid bytes: 0`, hexdump empty |

Quoted lines: `status: disconnected`, `edid bytes: 0` for both connectors (observed 2026-12-13).

- `/dev/dri`: `card0` (`rockchip-drm`) and `card1` (`panthor`, `fb000000.gpu`), `renderD128`. No process holds any `/dev/dri/*` node (`fuser -v` printed nothing). — observed 2026-12-13.
- `modetest` and `drm_info` are not installed; the sysfs listing above is the connector list, and no mode was set ([`modetest.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/modetest.txt)). — observed 2026-12-13.
- DRM debugfs (already mounted, read only; re-read in this session): `dri/0/HDMI-A-1/force` and `HDMI-A-2/force` read `unspecified`, so nothing is forced; `dri/0/state` shows both CRTCs (81, 82) `enable=0 active=0` and both connectors with `crtc=(null)`. — observed 2026-12-13.

## HPD: no event at any time

`/proc/interrupts`, observed 2026-12-13 ([`interrupts.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/interrupts.txt)): on all 8 CPUs the counts are 0 for the HDMI TX interrupts `fde80000.hdmi` (132), `dw-hdmi-qp-hpd` (133, GIC 392), `fdea0000.hdmi` (134) and `dw-hdmi-qp-hpd` (135, GIC 393). `/proc/irq/133/spurious`: `count 0`, `unhandled 0`. The same boot is 3.4 days old.

- Read from source (upstream Linux, `drivers/gpu/drm/bridge/synopsys/dw-hdmi-qp.c` and `drivers/gpu/drm/rockchip/dw_hdmi_qp-rockchip.c`): the TX reports `connected` from its HPD input; the `hpd` interrupt fires on an HPD change and the connector is then re-probed with a DDC EDID read. Not re-read in this session; from knowledge of the driver.
- Inferred: a count of 0 over 3.4 days means HPD never changed after bind. Together with a 0-byte EDID that means HPD has been low on both ports for the whole boot. A sink that was plugged in and later removed would have left at least one event.

HPD pin state, observed 2026-12-13 (`/sys/kernel/debug/pinctrl/*/pinmux-pins`): `gpio1-5` is owned by `fde80000.hdmi` as `function hdmi group hdmim0-tx0-hpd`, and `gpio1-6` by `fdea0000.hdmi` as `hdmim0-tx1-hpd`. DDC, CEC pins: `hdmim0-tx0-scl/sda/cec` (`gpio4-15/16/17`) and `hdmim1-tx1-sda/scl`, `hdmim2-tx1-cec` (`gpio3-20/21/22`), all muxed to the `hdmi` function. The pads are routed to the HDMI TX, so the pin level cannot be read as a GPIO (`/sys/kernel/debug/gpio` lists neither as an input). — observed 2026-12-13. That is why the electrical HPD level is not measured.

## Kernel log

Filtered for hdmi, hdptx, vop2, rockchip-drm, cec, phy, hpd ([`dmesg-filtered.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/dmesg-filtered.txt)), observed 2026-12-13:

```
[    2.392817] rockchip-drm display-subsystem: bound fdd90000.vop (ops ...)
[    2.393373] dwhdmiqp-rockchip fde80000.hdmi: registered DesignWare HDMI QP I2C bus driver
[    2.393624] rockchip-drm display-subsystem: bound fde80000.hdmi (ops ...)
[    2.394115] dwhdmiqp-rockchip fdea0000.hdmi: registered DesignWare HDMI QP I2C bus driver
[    2.394339] rockchip-drm display-subsystem: bound fdea0000.hdmi (ops ...)
[    2.395000] rockchip-drm display-subsystem: [drm] Cannot find any crtc or sizes   (x3)
```

- VOP, both HDMI QP TX controllers and both DDC I2C buses (`i2c-9`, `i2c-10`) probed and bound at 2.39 s. No error, no deferred probe (`devices_deferred` empty), no warning or error line for HDMI, VOP, PHY or DRM. The only `err,warn` lines are `panthor` "Firmware protected mode entry not be supported, ignoring" and r8169 link downshift messages, unrelated. — observed 2026-12-13.
- `Cannot find any crtc or sizes` three times right after binding is the fbdev client finding no connected connector. It matches the connector state. — observed 2026-12-13.
- No dmesg line mentions `hdptx` or CEC for the TX: the HDPTX PHY is not initialised until a mode is set, which does not happen without a sink (inferred). `dri/0` debugfs is readable. — observed 2026-12-13.
- Early `rockchip-pm-domain ... Failed to enable supply: -517` lines (1.18 s, 1.48 s) are probe deferrals of a power-domain supply that resolved later: `devices_deferred` is empty and VOP/HDMI bound at 2.39 s. — observed 2026-12-13 (the later resolution is inferred from the empty deferred list).
- The `Fixed dependency cycle(s)` lines between `vop@fdd90000`, `hdmi@fde80000`/`fdea0000` and `hdmi0-con`/`hdmi1-con` are fw_devlink notices; binding succeeded (observed; harmlessness inferred).

## Device tree and modules

Live `/proc/device-tree`, observed 2026-12-13 ([`devicetree-debugfs-pinmux.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/devicetree-debugfs-pinmux.txt)):

| Node | Value |
| --- | --- |
| `hdmi@fde80000` (HDMI0) | compatible `rockchip,rk3588-dw-hdmi-qp`, `status = "okay"`, `phys = <0x75>` (= `phy@fed60000`, HDPTX0, `okay`), interrupts avp, cec, earc, main, hpd, `pinctrl-0` four phandles, ports 0 and 1 |
| `hdmi@fdea0000` (HDMI1) | same compatible, `status = "okay"`, `phys = <0x76>` (= `phy@fed70000`, HDPTX1, `okay`), same interrupt set, `pinctrl-0` four phandles, ports 0 and 1 |
| `hdmi0-con`, `hdmi1-con` | compatible `hdmi-connector`, type `a`, each `port/endpoint` linked to the TX port 1 endpoint (`0x144` / `0x145`) |
| HPD GPIO | no `hpd-gpios` property: HPD is the TX's own pad (`hpd` interrupt), consistent with the pinmux above |

- Both TXs have their VOP port (port 0) linked and are bound to `dwhdmiqp-rockchip`. — observed 2026-12-13.
- Modules: `rockchipdrm`, `dw_hdmi_qp`, `dw_hdmi`, `phy_rockchip_samsung_hdptx` (6 users), `display_connector`, `snd_soc_hdmi_codec`, `cec` loaded ([`lsmod.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/lsmod.txt)); config has `CONFIG_ROCKCHIP_DW_HDMI_QP=y`, `CONFIG_PHY_ROCKCHIP_SAMSUNG_HDPTX=m`, `CONFIG_ROCKCHIP_VOP2=y`, `CONFIG_DEBUG_FS=y` ([`config-cmdline.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/config-cmdline.txt)). — observed 2026-12-13.
- The `hdmi_receiver` (`fdee0000`, HDMI **input**, `synopsys_hdmirx`) is unrelated. Its `rk_hdmirx-5v` GPIO reads `hi`; that is the input port, not either output. — observed 2026-12-13; irrelevant to the TX ports (inferred).

## Comparison with the first NanoPC-T6

The first NanoPC-T6 drove `HDMI-A-1` (connector 84, CRTC 81, 1920x1080@60, 19 modes) through the NanoKVM ([`board-regression-nanopc-t6-2026-12-12.md`](board-regression-nanopc-t6-2026-12-12.md), observed 2026-12-12 on that board); its HDMI-A-2 was disconnected on 2026-11-28 and 2026-11-30 ([`liftoff-board-expect-rk3588-source.md`](liftoff-board-expect-rk3588-source.md)). This board has the same connector ids (84, 87), kernel series (6.18.x rockchip64) and driver. So the software stack is the same as on a board where HDMI works (inferred from the pages; the first board was not touched in this session).

## What was not done

No mode forced, no `force`/`edid_override` written, no `detect` write, no unbind, no module load/unload, no reboot, no DRM, udev or seat change, no package installed. The first NanoPC-T6 was not touched. — observed 2026-12-13 (commands of this session).

## Verdict and evidence

**Physical: no sink or cable presenting HPD. Farm owner action needed.** Evidence:

1. Both connectors `disconnected`, EDID 0 bytes, 0 modes (observed 2026-12-13).
2. All four HDMI TX interrupts, including the two HPD interrupts, count 0 after 3.4 days of uptime (observed 2026-12-13); HPD was never high (inferred with the driver behaviour).
3. DT healthy: both TX nodes `okay`, PHYs `okay`, connector nodes and ports linked, pinctrl routes HPD/DDC/CEC to the HDMI function (observed 2026-12-13).
4. Driver healthy: both TXs and VOP bound, DDC buses registered, no probe error, no deferred devices, modules loaded (observed 2026-12-13).
5. Same software, kernel series and connector layout as the first board, whose HDMI-A-1 connects (inferred from existing pages).
6. Nothing forces the connector (`force` = `unspecified`) and no process holds DRM, so nothing software-side is hiding a sink (observed 2026-12-13).

Against a software cause: a DT, probe or PHY failure would show an error or a missing bind, or a deferred device; none exists.

## What would decide it

- Not measured: the electrical level of the HPD pads (muxed to the HDMI function, not readable over ssh). A hardware fault on the HPD or +5V path or a bad cable cannot be told from "nothing plugged in" by this session; both are physical either way.
- Not measured: whether a cable is attached. The owner can check with a person at the board: plug a known-good display or the KVM into HDMI0 and HDMI1, then `cat /sys/class/drm/card0-HDMI-A-*/status` should read `connected` with a 128/256-byte EDID and the HPD interrupt counts should become nonzero. If a known-good sink on a known-good cable still gives 0 interrupts and `disconnected`, the cause moves to a board hardware fault, and this verdict becomes undetermined for software versus hardware.
- Hot-plugging a sink is a safe confirmation: it needs no change on the board.

## Files

Raw records in [`nanopc-t6-2-hdmi-no-sink-2026-12-13/`](nanopc-t6-2-hdmi-no-sink-2026-12-13/): host name and root/boot partition ids scrubbed (`<host>`, `<id>`); no address or serial collected (the device-tree `serial-number` was not read; the `ubootpart` id was scrubbed too).

| File | Content |
| --- | --- |
| [`session.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/session.txt) | `date -u`, `uname -a`, model |
| [`connectors.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/connectors.txt) | sysfs status, enabled, dpms, modes, EDID size, DRM nodes |
| [`modetest.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/modetest.txt) | modetest not present |
| [`devicetree-debugfs-pinmux.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/devicetree-debugfs-pinmux.txt) | DRM debugfs state, pinmux, gpio debugfs, deferred devices, DT nodes (status, phys, ports) |
| [`dmesg-filtered.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/dmesg-filtered.txt), [`interrupts.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/interrupts.txt), [`lsmod.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/lsmod.txt) | kernel log, HDMI interrupt counts, modules |
| [`config-cmdline.txt`](nanopc-t6-2-hdmi-no-sink-2026-12-13/config-cmdline.txt) | kernel config excerpt, command line (ids scrubbed); /dev/dri holders (none) are in `connectors.txt` |
