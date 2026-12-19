# AM62P display drivers on the MCU R5F: board runs of 2026-12-15

**Result: not passed.** The first image built with the display drivers of
[`zephyr-drivers/am62p_display`](../zephyr-drivers/am62p_display/README.md)
(copied from yakogl, 32-bit) ran six times on the Verdin AM62P. The panel
never showed the eight scenes. Two problems were found:

1. A Linux container drawing on the panel through `tidss` competes with the
   R5F for the DSS (runs 1–5).
2. With that container stopped, Linux's `tidss` still writes the same
   interrupt-enable register the R5F's driver uses, and clears the R5F's
   VSYNC enable, so the R5F's commits stop latching (run 6). This is a
   design problem of how the driver shares the DSS with Linux. A change of
   the run procedure does not fix it.

Tags as in [platform-capabilities.md](platform-capabilities.md): **observed**
on the board, **source** read from code, **inferred** not checked directly.

## Setup

- Image: `tests/board/am62p_r5f`, `TEST_HOLD_MS=20000`, built in the
  Zephyr-development VM as in the
  [build record](../tests/board/am62p_r5f/README.md#build-record-2026-12-13).
  Every run used the same file (sha256 prefix `8cd34d798d43c65f`).
- Board: Verdin AM62P on Dahlia with the 7" DSI panel (SN65DSI83 bridge),
  Torizon OS 7.6.1, kernel 6.6.138-7.6.1. Loaded with
  [`scripts/am62p-r5f-run.sh`](../scripts/am62p-r5f-run.sh) on
  `remoteproc0` (`79000000.r5f`). One start per boot. After each run:
  `restore`, then a reboot.
- Stop file: `unbind omap_i2c 20010000.i2c` (the R5F drives the bridge over
  I2C1). Run 6 also had `container slint-fx-demo` (first line), which uses
  the `container` line type added for this.
- Camera: the panel was photographed during each scene's hold.

## Linux's display state before the runs (observed 2026-12-15)

- Container `slint-fx-demo` (image `slint-fx-am62p:test`, restart policy
  `unless-stopped`, not compose-managed, `/dev/dri` passed in) starts at
  boot and draws an animated Slint UI on the panel. It was not on the board
  on 2026-11-30 ([m3-am62p-report.md](m3-am62p-report.md): "No display
  container was running").
- `tidss` bound to `30220000.dss`. Kernel command line `fbcon=map:3`. DRM
  `vblankoffdelay` is 5000 ms.

## Runs (2026-12-15)

| Run | Container | Firmware | Panel (camera) | Board |
|---|---|---|---|---|
| 1 | running | `RESULT PASS (8 scenes, vsyncs 9440)` | photographed only after `RESULT`: black, red rectangle on the right, as scenes 5–8 expect | normal |
| 2 | running | scene 1 printed | scene 1 as expected (red over the whole panel) | reset during scene 2 |
| 3 | running | `RESULT PASS (8 scenes, vsyncs 9440)` | not photographed (the session polled a buffered output) | normal |
| 4 | running | nothing | nothing | reset about 50 s after the start |
| 5 | running | `RESULT PASS (8 scenes, vsyncs 9440)`, every line as run 1 | dark in all eight scenes | normal |
| 6 | stopped by the run script | `RESULT FAIL (8 checks failed, vsyncs 223)` | the same uniform blue in all eight scenes | normal |

All results are **observed**.

The resets in runs 2 and 4 have no record. The journal is volatile, and the
serial console bridge of the farm could not be reached (TCP timeout from
every node). The SoC watchdog is armed (systemd `RuntimeWatchdogUSec=30s`,
hardware timeout 60 s). That the resets were watchdog resets after Linux
hung is **inferred** and unverified.

### Runs 1–5: the container and the R5F on the same DSS (2026-12-15)

Run 5's kernel log has
`tidss 30220000.dss: [drm] *ERROR* [CRTC:38:crtc-0] flip_done timed out`,
about 10 s after the R5F started (**observed**). Both cores were programming
the display controller. The firmware still printed `PASS` with the panel
dark, so `RESULT PASS` alone does not show that the panel was right.

### Run 6: the R5F's VSYNC enable is overwritten by Linux (2026-12-15)

With the container stopped, only the first commit latched (scene 1). After
it, `latched` stayed at 1 and the firmware counted 223 vsyncs in about
170 s (**observed**). That is about 3.7 s at the panel's 58.8 Hz.

Read on the board while the R5F was still running (**observed**):

| Item | Value |
|---|---|
| DSS power domains 232 and 244, DSI 231 | `on` (`pm_genpd_summary`) |
| clocks `30220000.dss` `fck` 320 MHz, `vp2` 51.302 MHz | enabled (`clk_summary`) |
| DRM `crtc-0` | `enable=1 active=1`, `plane-0` framebuffer allocated by `fbcon` |
| `tidss` interrupt (GIC 62) count | 136112, unchanged over 2 s |
| `DSS_COMMON_DISPC_IRQENABLE_SET` (0x30220030) | `0x00000032` |
| `DSS_COMMON_VP_IRQENABLE_1` (0x30220074, VP2) | `0x00000011` (FRAMEDONE, SYNCLOST) |
| `DSS_COMMON1` `IRQENABLE_SET` / `VP_IRQENABLE_1` (0x30221030 / 0x30221074) | `0` / `0` |

The registers were read through `/dev/mem` (`mmap`, one 32-bit load each,
no writes). The board's kernel has `CONFIG_STRICT_DEVMEM=y` and
`CONFIG_IO_STRICT_DEVMEM` not set.

What the driver writes (**source**): `ti_dss7::irq_enable` writes
`VP_IRQ_VSYNC | VP_IRQ_SYNCLOST` (`0x12`) to `VP_IRQENABLE_n` of the
`common` region (`reg-names` "common", 0x30220000). This is the same region
Linux's `tidss` uses when it is not in display-sharing mode
([am62p-dss-sharing-source.md](am62p-dss-sharing-source.md)). The register
held `0x11`: VSYNC cleared, FRAMEDONE set. The R5F's driver never writes
FRAMEDONE, so Linux wrote this value after the R5F did.

The order of events is **inferred** and fits the timings:

1. Stopping the container drops the DRM master.
2. fbcon takes the CRTC back with a commit, which uses vblank.
3. 5 s later (`vblankoffdelay`) `tidss` turns vblank off and rewrites
   `VP_IRQENABLE_1` without VSYNC.
4. The R5F had started about 1 s after the container stopped, so it saw
   vsyncs for about 4 s and then none.

With the container running (runs 1–5), Slint kept vblank on, which kept
VSYNC enabled. That is why those runs latched while the panel was wrong.

On 2026-11-30 the image used other drivers (the showcase's), and the Linux
`tidss` interrupt count rose during the run. Why those drivers were not
affected was not examined.

## What this means for the driver

The R5F's driver and Linux's `tidss` share the `common` register region
(interrupt enable and status). Any vblank activity in Linux can therefore
disable or acknowledge the R5F's interrupts. Stopping a container or waiting
out `vblankoffdelay` before the start would hide this, not fix it. The
routes in [am62p-dss-sharing-source.md](am62p-dss-sharing-source.md) are:

- Linux in TI's display-sharing mode (`ti,dss-shared-mode`, Linux on
  `common1`). The board's kernel has the code: see "The board's kernel
  and shared mode" below.
- The R5F on its own common region and interrupt line. Which DSS interrupt
  output reaches the MCU R5F has not been read.
- Linux releasing the DSS (`tidss` unbound). The R5F would then have to
  power and clock the display itself; TISCI is not built for the R5F
  (`CONFIG_HWLAYER_AM62P_DISPLAY_TISCI` off).

None was tried during these runs. On 2026-12-20 the owner chose the first
route, starting with whether the board's kernel accepts it.

## Board state after the session (observed 2026-12-15)

Restore printed `OK rebind: 20010000.i2c`, `OK start container:
slint-fx-demo` and `restored: bindings=1 units=0 containers=1`. After the
reboot: new boot id, `systemctl is-system-running` `running`, `remoteproc0`
`offline`, both containers up, and nothing of the session left in `/tmp`.

## The board's kernel and shared mode (observed 2026-12-19, UTC)

A read-only check on the same board: files and `/proc` were read over ssh,
nothing was written, the R5F was not started, and the board was not
rebooted.

- **observed**: kernel `6.6.138-7.6.1` (Torizon build of 2026-05-08),
  `CONFIG_DRM_TIDSS=m`, `tidss.ko` loaded from the initramfs.
- **observed**: `tidss.ko` contains the strings `ti,dss-shared-mode`,
  `ti,dss-shared-mode-vp`, `-vp-owned`, `-common`, `-planes`,
  `-plane-zorder`, `dispc_update_shared_mode_features` and
  `tidss_am62_common1_regs`. **inferred**: the module has TI's shared-mode
  code. Whether it behaves as the TI 6.12 source read in
  [am62p-dss-sharing-source.md](am62p-dss-sharing-source.md) was not tried.
- **observed**: the running device tree (`k3-am62p5-verdin-wifi-dahlia.dtb`
  with `verdin-am62p_panel-cap-touch-7inch-dsi_overlay.dtbo` applied) has
  `dss@30220000` (`ti,am62p52-dss`) enabled and `dss@30200000` disabled.
  The node has the `common1` region (`0x30221000`, size `0x1000`) in its
  `reg`, a single interrupt (GIC SPI 30; `/proc/interrupts` shows `tidss`
  on GICv3 62), two power domains (232 and 244), clocks `fck`, `vp1`,
  `vp2`, one port (`port@1`, VP2) and no `ti,dss-shared-mode*` property.
- **observed**: none of the seven overlays shipped in the image is about
  display sharing (their names are DSI, LVDS and HDMI panel overlays).

What route 1 still needs, none of it read or tried yet:

- The A53 interrupt of DSS1's `common1` output. TI's overlay for its SK
  board gives DSS0's as GIC SPI 85 (DSS0's `common` is SPI 84); DSS1's has
  not been read. **inferred** from that pair only: not to be used as a
  number.
- Power and clocks. **source** (TI 6.12): with `common1` Linux attaches no
  power domain and does not enable `fck`. **inferred**: nothing on Linux
  then keeps DSS1 powered, so the R5F has to request its power domains and
  clocks through TISCI itself. The runs above were built without it
  (`CONFIG_HWLAYER_AM62P_DISPLAY_TISCI` off).
- Plane split. The R5F's driver programs both pipelines (VID for the
  application frame, VIDL1 for the safety layer). In TI's layout Linux owns
  VID; the driver's VID path would then belong to Linux.
- The DSI host and the bridge. The R5F's drivers program them; Linux's
  device tree enables them too. Who owns them in shared mode, and what
  `tidss` needs as an encoder on a VP it does not own, has not been read.
