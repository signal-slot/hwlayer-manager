# Armadillo-X2: why HDMI-A-1 shows no sink, observed 2026-12-13

From 2026-12-08 on, every board run on the Armadillo-X2 (i.MX8M Plus, LCDIFv3,
`imx-drm` on `card1`) stopped on "no connected output". This page records one
diagnosis session on the board, its serial console and the NanoKVM on its HDMI
output. It changes no tool and runs no regression.

**Result in one line:** the HDMI TX has not seen the hot-plug-detect (HPD) line
go high at any time during the current boot, and the syslog shows the same
for every one of the 90 boots it holds. The board-side software stack is
loaded and bound as on 2026-11-28. No sink answers on the HDMI cable, and the
NanoKVM itself captures nothing. The sink cannot be brought up from the
board's software; it needs a person at the NanoKVM / cable (see "Cause").

## Not a milestone result

This page counts toward none of M1, M2 or M3. M1 is the i.MX95 Linux run, M2 the
i.MX95 Zephyr comparison and M3 the AM62P run; the Armadillo-X2 is SoW §5.3
portability evidence only, and nothing here satisfies an acceptance condition
of those milestones. Its findings are non-milestone and say nothing about M1,
M2 or M3.

Tags: **observed 2026-12-13** = printed on the board (board `date -u`), on its
serial console or by the NanoKVM tools in this session; **observed 2026-11-28**
= quoted from [`imx8mp-x2-board.md`](imx8mp-x2-board.md); **read from source** =
the file named; **inferred** = reasoned, not seen; **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Board time | 04:16:05 to 04:20:00 UTC on 2026-12-13 (board `date -u`), cleanup right after | observed 2026-12-13 |
| Board | `Atmark-Techno Armadillo-X2 Board` (`/proc/device-tree/model`), Armadillo Base OS 3.24-at.3, boot loader 2020.4-at.30 (`/etc/sw-versions`) | observed 2026-12-13 |
| Kernel | `6.12.105-0-at`, built 2026-08-24 (`/proc/version`); the same release as on 2026-12-08 and 2026-12-11 | observed 2026-12-13 |
| Uptime at start | 40656 s, so the boot was at about 16:58 UTC on 2026-12-12; the boot id was the same before and after | observed 2026-12-13 |
| Access | root over ssh (no sudo), the serial console read only, the NanoKVM screenshot tool. Destinations come from the lease and are not written here | observed 2026-12-13 |
| Kernel command line | `console=ttymxc1,115200 root=/dev/mmcblk2p2 rootwait ro usbcore.authorized_default=0 video=LVDS-1:d console=tty1 crashkernel=256M@0x60000000` | observed 2026-12-13 |

## State before the session

`scripts/x2-display-state.sh snapshot` was copied into one `mktemp -d`
directory under `/tmp` on the board and run first. `/tmp` before the session
held `.`, `..`, `.ICE-unix`, `.X11-unix` only (observed 2026-12-13; the
`yakogl-kexec` directory named in `scripts/x2-board-cleanup-README.md` was not
present). The record ([`before.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/before.txt)),
observed 2026-12-13:

```
boot e2955098-7b51-4696-9211-5154a6c18159
info uptime-seconds 40656
kernel 6.12.105-0-at
unit systemctl unavailable
```

No `container` line means `podman ps` listed no running container, and no `dri`
line means no process held a `/dev/dri` node (read from source:
`scripts/x2-display-state.sh`). — observed 2026-12-13.

## Connectors (sysfs)

Read from `/sys/class/drm/card1-*`, observed 2026-12-13
([`connectors.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/connectors.txt)):

| Connector | status | enabled | dpms | modes | EDID |
| --- | --- | --- | --- | --- | --- |
| `card1-HDMI-A-1` (connector id 41) | `disconnected` | `disabled` | `On` | none (0 lines) | 0 bytes, hexdump empty |
| `card1-LVDS-1` | `disconnected` | `disabled` | `On` | none (0 lines) | 0 bytes, hexdump empty |

- The quoted lines, observed 2026-12-13: `status: disconnected`,
  `enabled: disabled`, `edid bytes: 0` for both connectors.
- On 2026-11-28 the same HDMI-A-1 (connector 41) was `connected`, DPMS On,
  15 modes, EDID 256 bytes, the NanoKVM being the sink (observed 2026-11-28,
  [`imx8mp-x2-board.md`](imx8mp-x2-board.md)).
- The HDMI-A-1 `ddc` link resolves to `i2c-6` under `32fd8000.hdmi`, named
  `DesignWare HDMI`: the DDC bus is the HDMI TX's own I2C master, not a SoC
  I2C controller. — observed 2026-12-13.
- `card0` is the GPU (`40000000.mix_gpu_ml`, `vivante`); it has no connector.
  — observed 2026-12-13.
- No `/dev/fb*`, `/proc/fb` empty: the fbdev emulation never got a connected
  connector to start on, which matches the `Cannot find any crtc or sizes`
  lines below. — observed 2026-12-13.
- HPD in sysfs: the kernel exposes no HPD file for this connector beyond
  `status`. `debugfs` is not mounted, `/sys/kernel/debug` does not exist, and
  the kernel is built with `# CONFIG_DEBUG_FS is not set`, so there is no
  `dri/1` state or connector debugfs file to read. Nothing was mounted.
  — observed 2026-12-13.
- No HDMI-specific regulator is listed in `/sys/class/regulator` (19
  regulators: PMIC bucks/LDOs, `usb1_host_vbus`, `VSD_3V3`, `VEXT_3P3V`,
  `M2_3P3V`, `ENET*_LDO_EN`, `1P8V`, `2P8V`, dummy), so the HDMI +5V that a
  sink loops back as HPD is not under a Linux regulator that could be
  switched off. — observed 2026-12-13; that the +5V is fixed on the board is
  inferred, not checked against a schematic.

## The HPD interrupt never fired

`/proc/interrupts`, observed 2026-12-13 at 04:16 and again at 04:20 UTC
([`interrupts.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/interrupts.txt)):

```
 18:          0          0          0          0     GICv3  38 Level     imx-lcdifv3-crtc.0
209:          0          0          0          0  irqsteer   0 Level     32fd8000.hdmi, dw-hdmi-cec
210:          0          0          0          0  irqsteer   8 Level     imx-lcdifv3-crtc.1
```

The HDMI TX interrupt (209) counted 0 on every CPU after about 11 hours of
uptime. — observed 2026-12-13.

What that means, read from source (upstream Linux v6.12,
`drivers/gpu/drm/bridge/synopsys/dw-hdmi.c`, `dw_hdmi_phy_setup_hpd()` and
`dw_hdmi_hardirq()`): at bind the driver sets the PHY interrupt polarity to
"HPD high" (`HDMI_PHY_POL0 = HDMI_PHY_HPD | HDMI_PHY_RX_SENSE`), clears and
unmutes the HPD and RX-sense interrupts; the same interrupt line also carries
the DDC I2C master's done/error interrupts. `dw_hdmi_phy_read_hpd()` reports
`connected` only if `HDMI_PHY_STAT0` has `HDMI_PHY_HPD` set.

Inferred from both: with HPD high at bind, or rising at any time later, the
interrupt would have fired at least once; and because no connector was ever
`connected`, no EDID read was attempted on DDC, so the I2C side never fired
either. A count of 0 therefore means the HPD input of the HDMI TX has been low
for the whole of this boot. The board vendor kernel (Atmark, NXP-based) may
differ from upstream in detail; that difference is not checked (inferred).

## Kernel log (dmesg, current boot)

Filtered for lcdif, imx-drm, hdmi, phy, pvi/pavi, blk-ctrl, power domains,
ldb/lvds, i2c/ddc, crtc and `[drm]`
([`dmesg-filtered.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/dmesg-filtered.txt)),
observed 2026-12-13. The lines that matter:

```
[    2.610158] dwhdmi-imx 32fd8000.hdmi: Detected HDMI TX controller v2.13a with HDCP (samsung_dw_hdmi_phy2)
[    2.621198] dwhdmi-imx 32fd8000.hdmi: registered DesignWare HDMI I2C bus driver
[    2.631391] imx-drm display-subsystem: bound imx-lcdifv3-crtc.0 (ops ...)
[    2.639578] imx-drm display-subsystem: bound imx-lcdifv3-crtc.1 (ops ...)
[    2.647888] [drm] forcing LVDS-1 connector off
[    2.652545] imx-drm display-subsystem: bound ldb-display-controller (ops ...)
[    2.661062] imx-drm display-subsystem: bound 32fd8000.hdmi (ops ...)
[    2.669345] [drm] Initialized imx-drm 1.0.0 for display-subsystem on minor 1
[    2.676509] imx-drm display-subsystem: [drm] Cannot find any crtc or sizes   (x3)
[    3.155040] input: audio-hdmi HDMI Jack as /devices/platform/sound-hdmi/sound/card0/input0
[    3.184588] PM: genpd: Disabling unused power domains
```

- The HDMI TX (`dwhdmi-imx`, v2.13a, Samsung HDMI PHY), both LCDIFv3 CRTCs,
  the LDB and the HDMI component all probed and bound; no error, no deferred
  probe and no power-domain failure is logged for the HDMI block. The only
  deferred probes are `33800000.pcie` and `regulator-disable1`, unrelated to
  HDMI. — observed 2026-12-13.
- The `Fixed dependency cycle(s)` lines between `lcd-controller@32fc6000` and
  `hdmi@32fd8000`, and the `imx8mp-ldb ... Failed to create device link` lines
  for the LVDS path, are fw_devlink notices; the binding that follows succeeds.
  — observed 2026-12-13; their harmlessness is inferred.
- `dmesg` held 425 lines and did not change during the session (425 after the
  detect re-probe). — observed 2026-12-13.

### Boot log on the serial console

The console buffer held nothing at lease start (`serial_read` from offset 0
was empty): the boot happened about 11 hours before this lease and no boot log
was kept for it. The board was not rebooted to get one. To show the console
path works, the board wrote a marker line to its own console device and the
console printed `hdmi-diag marker 041828`. Nothing was typed into the console.
— observed 2026-12-13
([`kvm-observation.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/kvm-observation.txt)).

### Earlier boots, from the syslog

`/var/log/messages` and `/var/log/messages.0` (on the eMMC, read only) hold
kernel lines from 90 boots, the first at 2026-12-12 18:04 and the last at
2026-12-13 01:58 board local time, which is UTC+9 (the board's `ls` times read
13:16 when `date -u` read 04:16), so 09:04 to 16:58 UTC on 2026-12-12. In
those files: 90 `Booting Linux` lines, 91 `Detected HDMI TX controller` lines
(one from a boot whose start is cut off at the top of `messages.0`) and 272
`Cannot find any crtc or sizes` lines, that is three per boot. No other HDMI,
EDID or HPD line appears. — observed 2026-12-13. So every boot in the log came
up with no connected HDMI sink (inferred). The log does not reach back to
2026-11-28 or 2026-12-08, so the day the sink was lost is not dated here (not
measured); the rapid reboots of 2026-12-12 are other projects' kexec runs on
this board (inferred from the resource description, not checked).

## Device tree in use

Read from `/proc/device-tree`, observed 2026-12-13:

| Node | compatible | status | Notes |
| --- | --- | --- | --- |
| `soc@0/bus@32c00000/hdmi@32fd8000` | `fsl,imx8mp-hdmi` | `okay` | `port/endpoint` remote = phandle 0x5f (the LCDIF3 endpoint); no `phys`, no `pinctrl-names`, no `hpd-gpios`, no `ddc-i2c-bus` property |
| `soc@0/bus@32c00000/lcd-controller@32fc6000` (LCDIF3) | `fsl,imx8mp-lcdif1` | `okay` | `port/endpoint` remote = phandle 0x5e (the HDMI endpoint) |
| `soc@0/bus@32c00000/lcd-controller@32e90000` (LCDIF2) | `fsl,imx8mp-lcdif2` | `okay` | feeds the LDB / LVDS |
| `soc@0/bus@32c00000/lcd-controller@32e80000` (LCDIF1) | `fsl,imx8mp-lcdif1` | `disabled` | |
| `soc@0/bus@32c00000/hdmiphy@32fdff00` | `fsl,imx8mp-hdmi-phy` | `okay` | runtime PM `suspended` (no output running) |
| `soc@0/bus@32c00000/hdmi-pai-pvi@32fc4000` | `fsl,imx8mp-hdmi-pavi` | `okay` | driver `imx-hdmi-pavi` |
| `soc@0/bus@32c00000/blk-ctrl@32fc0000` | `fsl,imx8mp-hdmi-blk-ctrl`, `syscon` | (no status property) | driver `imx8mp-blk-ctrl` |

- The HDMI pads are muxed by the IOMUXC hog group `hoggrp` (the pin
  controller's `pinctrl-0` names `hoggrp`, `expansion_interfacehoggrp`,
  `customizegrp`). `hoggrp` has four entries with mux registers 0x240, 0x244,
  0x24c and 0x248, mux mode 0, config 0x40000034 each. — observed 2026-12-13.
- In upstream `arch/arm64/boot/dts/freescale/imx8mp-pinfunc.h` (Linux v6.12)
  those registers with mode 0 are `HDMI_DDC_SCL__HDMIMIX_HDMI_SCL` (0x240),
  `HDMI_DDC_SDA__HDMIMIX_HDMI_SDA` (0x244), `HDMI_CEC__HDMIMIX_HDMI_CEC`
  (0x248) and `HDMI_HPD__HDMIMIX_HDMI_HPD` (0x24c). — read from source.
  So DDC, CEC and HPD are routed to the HDMI TX by the device tree (inferred;
  the live IOMUXC registers were not read, as the board has no `devmem`).
- Drivers bound: `32fd8000.hdmi` → `dwhdmi-imx`, `32fdff00.hdmiphy` →
  `fsl-samsung-hdmi-phy`, `32fc4000.hdmi-pai-pvi` → `imx-hdmi-pavi`,
  `32fc0000.blk-ctrl` → `imx8mp-blk-ctrl`, `32fc6000.lcd-controller` →
  `imx-lcdifv3`, `32fc2000.interrupt-controller` → `imx-irqsteer` (runtime PM
  `active`). — observed 2026-12-13.
- `/boot/armadillo.dtb` is a link (dated 2026-09-09) to `armadillo_iotg_g4.dtb`,
  and `/boot/Image` is dated 2026-08-24, both older than 2026-11-28, when HDMI
  worked. — observed 2026-12-13. That the device tree and kernel did not
  change between 2026-11-28 and now is inferred from those dates and the
  unchanged kernel release.

## Kernel config and modules

From `/proc/config.gz`, observed 2026-12-13
([`config.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/config.txt)):
`CONFIG_DRM_IMX=y`, `CONFIG_DRM_IMX_LCDIFV3=y`, `CONFIG_DRM_IMX_HDMI=y`,
`CONFIG_DRM_DW_HDMI=y`, `CONFIG_DRM_DW_HDMI_CEC=y`,
`CONFIG_DRM_DW_HDMI_GP_AUDIO=y`, `CONFIG_PHY_FSL_SAMSUNG_HDMI_PHY=y`,
`CONFIG_IMX8MP_HDMI_PAVI=y`, `CONFIG_DRM_IMX8MP_LDB=y`; the upstream-style
`CONFIG_DRM_IMX8MP_DW_HDMI_BRIDGE` and `CONFIG_DRM_IMX8MP_HDMI_PVI` are not
set (the vendor `dwhdmi-imx` / `imx-hdmi-pavi` drivers are used instead);
`# CONFIG_DEBUG_FS is not set`. The whole display path is built in.

`lsmod` lists two modules only, `xt_connmark` and `fsl_jr_uio`
([`lsmod.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/lsmod.txt)); no display
module is loaded or loadable as a module. — observed 2026-12-13.

## KVM side

The NanoKVM MCP server offers `cube_screenshot`, keyboard and mouse tools only;
none reports the HDMI input state, the input timing or the EDID the NanoKVM
presents. Two screenshot calls (15 s and 30 s timeouts, before and after the
re-probe) both returned `failed to capture screenshot`. — observed 2026-12-13
([`kvm-observation.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/kvm-observation.txt)).
The NanoKVM's own web UI and credentials are not reachable from this session
(not measured). The NanoKVM's USB is not connected to the board (resource
description), so the board sees nothing of it but the HDMI cable (inferred).

## Changes tried

Each with its exact command and the state before and after.

1. **Connector re-detect.** `echo detect > /sys/class/drm/card1-HDMI-A-1/status`
   (write exit status 0) at 04:17:48 UTC. Before: `disconnected disabled`,
   EDID 0 bytes, interrupt 209 at 0, 425 dmesg lines. After (2 s later):
   `disconnected disabled`, EDID 0 bytes, 0 modes, interrupt 209 at 0, 425
   dmesg lines. — observed 2026-12-13. `detect` sets the connector's force
   state to "unspecified", which is what it was before (no `force` had been
   written), so nothing remains to restore and the value read back is the same
   `disconnected` (read from source: the DRM core `status_store()` behaviour;
   the original value needs no separate restore, inferred).

Not tried, and why:

- **Forcing the connector on or forcing a mode: not done.** With no fbdev
  device present now, a forced `on` would make the DRM fbdev client create
  `/dev/fb0` and light the output with the console; that framebuffer cannot be
  removed again without a reboot, so the board would not be left as found
  (inferred from the fbdev emulation's hotplug behaviour). No result on this
  page is forced.
- **Unbinding / rebinding `dwhdmi-imx`: not done.** The HDMI TX is a component
  of the `imx-drm` master; unbinding it tears down the whole `card1`, and the
  interrupt count already shows that HPD never rose, so a re-probe would add no
  evidence for the risk taken (inferred).
- **No module was loaded** (there is no display module to load), nothing was
  mounted, no package installed.
- No reboot, no boot-chain, U-Boot environment or kernel command-line change;
  `/boot/uboot_env.d` was only read. No DRM, udev or seat configuration was
  changed on the board or on any farm node. Nothing was typed into the serial
  console. — observed 2026-12-13 (the commands of this session).

## State after the session, and cleanup

The after record was taken in the same work directory and compared with the
before record. Verdict, observed 2026-12-13
([`after.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/after.txt),
[`compare.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/compare.txt)):

```
SAME
compare-rc=0
```

The only line that differs, `info uptime-seconds 40886`, is informational and
ignored by `compare` (read from source: `scripts/x2-display-state.sh`). Both
connectors still read `disconnected disabled` with EDID 0 bytes. — observed
2026-12-13.

Cleanup, observed 2026-12-13: the 11 files of the work directory were removed
with `X2_SSH=... scripts/x2-board-cleanup.sh -f MANIFEST`, which printed eleven
`REMOVED` lines and `x2-board-cleanup: removed 11, missing 0` (exit 0); the
empty directory was removed with `rmdir` (exit 0). `ls -a /tmp` afterwards:
`.`, `..`, `.ICE-unix`, `.X11-unix`, the same entries as before the session.
**The board was left as it was found.** — observed 2026-12-13.

## Cause

**Most likely cause (inferred):** no HDMI sink is presenting HPD on the
board's HDMI connector. Either the HDMI cable between the board's HDMI output
and the NanoKVM is unplugged or faulty, or the NanoKVM's HDMI input is not
powered or has hung. The fault is on the physical / KVM side, not in the
board's kernel or device tree, and not in this repository's tools.

Evidence:

- The HDMI TX interrupt stayed at 0 for the whole boot; given the upstream
  dw-hdmi HPD setup, HPD was never high (observed 2026-12-13 + read from
  source → inferred).
- The connector reads `disconnected` with a 0-byte EDID, and a fresh `detect`
  re-probe reads the same (observed 2026-12-13).
- Every boot in the syslog, 90 of them on 2026-12-12 UTC, logged three
  `Cannot find any crtc or sizes` lines, i.e. no connected sink at boot
  (observed 2026-12-13).
- The display stack is built in, probes and binds without error, the HDMI
  pads are muxed to the HDMI TX in the device tree, and kernel and device tree
  files predate 2026-11-28, when the same connector read `connected` with a
  256-byte EDID from the NanoKVM (observed 2026-12-13, observed 2026-11-28).
- The NanoKVM fails to capture on its own side too (observed 2026-12-13).
  Without HPD the board drives no TMDS signal, which alone explains a
  capture failure (inferred), so the screenshot error does not by itself tell
  a dead NanoKVM from a pulled cable.

What this does not rule out (inferred): a hardware fault on the board's HPD or
+5V path. Telling it apart needs a person: reseat the HDMI cable at the board
and at the NanoKVM, power-cycle the NanoKVM, or plug in a monitor.

**Can the sink be brought up from software alone? No.** A forced connector
would make the board output a signal without HPD (not tried here, see above),
but it would not make the connector `connected`, give an EDID, or prove that
anything receives the signal. Nothing reachable over ssh, the serial console
or the NanoKVM tools can raise HPD.

## Re-check, observed 2026-12-13

A second, read-only look at the board, taken for the pending release-fence
producer plan, at `date -u` 16:43:27 UTC on 2026-12-13, kernel `6.12.105-0-at`,
`/proc/device-tree/model` `Atmark-Techno Armadillo-X2 Board`, uptime 10 min (the
board had been rebooted since the session above; not by this session). Raw
reads: [`recheck-2026-12-13.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/recheck-2026-12-13.txt).
Status lines as printed, observed 2026-12-13:

```
/sys/class/drm/card1-HDMI-A-1/status: disconnected
/sys/class/drm/card1-LVDS-1/status: disconnected
```

- Both connectors `enabled` = `disabled`, 0 modes, 0 EDID bytes; interrupt 209
  (`32fd8000.hdmi`) at 0 on every CPU after 10 min of uptime; dmesg holds
  three `Cannot find any crtc or sizes` lines from boot. — observed 2026-12-13.
- Nothing was changed: no `detect`, no forcing, no rebind, no reboot, no
  kernel command line change.
- **No release-fence pending run was made**, because there is no connected
  output (`procedure`: do not run). Fixing it still needs a person at the HDMI
  cable / NanoKVM (inferred, as under "Cause"); the cause is not re-diagnosed
  here. Portability evidence only; nothing about M1, M2 or M3.

## Files

Raw records in
[`armadillo-x2-hdmi-no-sink-2026-12-13/`](armadillo-x2-hdmi-no-sink-2026-12-13/),
each passed through `scripts/redact-board-log.sh` (no line changed) and
checked with `scripts/check-no-board-secrets.sh`:

| File | Content |
| --- | --- |
| [`before.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/before.txt), [`after.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/after.txt), [`compare.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/compare.txt) | `x2-display-state.sh` records and verdict |
| [`connectors.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/connectors.txt) | sysfs status, enabled, dpms, mode count, EDID size and hexdump per `card1` connector |
| [`dmesg-filtered.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/dmesg-filtered.txt) | filtered kernel log of the current boot |
| [`interrupts.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/interrupts.txt) | HDMI and LCDIF interrupt counts |
| [`config.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/config.txt), [`lsmod.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/lsmod.txt), [`cmdline.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/cmdline.txt) | kernel config excerpt, module list, command line |
| [`date.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/date.txt) | board `date -u` at the end of collection |
| [`kvm-observation.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/kvm-observation.txt) | NanoKVM and console observations |

## Recheck, observed 2026-12-14

Read-only ssh session, no change to the board (no `detect`, no forcing, no
rebind, no reboot, no display-configuration or boot-chain change; no KVM and no
serial console). Raw record:
[`recheck-2026-12-14.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/recheck-2026-12-14.txt).

- `card1-HDMI-A-1/status` and `card1-LVDS-1/status` both read `disconnected`;
  both connectors `enabled` = `disabled`, 0 modes, 0 EDID bytes; interrupt 209
  (`32fd8000.hdmi`) at 0 on every CPU; dmesg again holds three
  `Cannot find any crtc or sizes` lines. Kernel `6.12.105-0-at`. — observed
  2026-12-14.
- HDMI-A-1 still reports disconnected, so **no release-fence pending run was
  made** (procedure: do not run without a connected output). Fixing it still
  needs a person to reseat the HDMI cable or power-cycle the NanoKVM (inferred,
  as under "Cause"). Portability evidence only; nothing about M1, M2 or M3.
