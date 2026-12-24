# i.MX 8M Nano EVK — board facts (OS, kernel, display and GPU drivers, fence options)

**First recorded session** on the NXP i.MX 8M Nano EVK (8MNANOD4-EVK), plan #488, item
`board-facts`. It records only what was read on the board; nothing was run against
a DRM node, no DRM master operation, no `drm-harness`. Model page:
[`../fences/gpu-driver-armadillo-x2-2026-12-21.md`](../fences/gpu-driver-armadillo-x2-2026-12-21.md).

Statement tags (house convention):

- `observed 2026-12-24` — read on the board this date with plain shell reads
  (cat/ls/readlink/grep/dmesg/zcat/find/tr/df/ps/modinfo). Board identifiers
  (host name, addresses, serial numbers, UART path) are not quoted (project rule);
  the UART in the kernel command line is shown as `<uart>`.
- `inferred` — conclusion drawn from tagged statements.
- `not measured` — nothing read on the board settles it.

**Access path:** serial console only (no ssh is registered for the board). The board
was found stuck: after `Preemptible hierarchical RCU implementation.` in the kernel
log the console stayed silent for more than seven minutes and answered no Enter. It
therefore answered neither ssh nor a usable console, so the ePlug power switch was
used: one `power_cycle` (the first call timed out against the plug controller, a
second `power_status` call worked, then `power_cycle` returned "on, after being
off"). After that the board booted normally to the login prompt and the facts below
were read as root on the serial console. Nothing was written on the board
(`stty -echo` on the login tty only). `observed 2026-12-24`.
The cause of the first silent boot is `not measured`.

## 1. OS image

- `/etc/os-release`: `ID=fsl-imx-xwayland`, `NAME="NXP i.MX Distro with Wayland and
  XWayland"`, `VERSION="6.18-wrynose (wrynose)"`, `VERSION_ID=6.18-wrynose`.
  `observed 2026-12-24`
- No `/etc/*buildinfo*` file. `/etc/issue` repeats the distro name; `/etc/version` is
  absent. `observed 2026-12-24`
- Boot chain from the console log: U-Boot SPL and U-Boot `2026.04-lf_v2026.04+g6eeef838dac`
  (built 2026-06-02), TF-A BL31 `v2.14.1 (lf-6.18.20-2.0.0-rc1-…)`, OP-TEE `4.10`.
  Kernel, DTB and root read from the on-board eMMC (29.1 GiB; root = second
  partition, ext4, mounted rw). `observed 2026-12-24`
- Machine model (`/proc/device-tree/model`): `NXP i.MX8MNano EVK board`;
  SoC `i.MX8MN revision 1.0`; 4× Cortex-A53, 2 GiB DRAM (U-Boot). `observed 2026-12-24`
- init: systemd 259.5; `systemctl` is `/bin/systemctl`. `observed 2026-12-24`

## 2. Kernel

- `uname -a`: `Linux <hostname> 6.18.20-2.0.0-gb096ce610e95 #1 SMP PREEMPT Tue Jun  9
  02:25:20 UTC 2026 aarch64 GNU/Linux`. `observed 2026-12-24`
- Naming, as `docs/fences/kernel-versions.md` names board kernels:
  **`6.18.20-2.0.0-gb096ce610e95` (NXP vendor kernel, Yocto build)**; compiler
  `aarch64-poky-linux-gcc 15.2.0`. `observed 2026-12-24`
- That it is NXP's `lf-6.18.20-2.0.0` tree (not mainline, which has no `imx-drm`
  with `imx_sec_dsim_drv` or galcore) is `inferred` from the version suffix, the
  BL31 tag and the drivers in §3–§4.
- Command line: `console=<uart>,115200 root=/dev/mmcblk2p2 rootwait rw`. `observed 2026-12-24`
- Config source: `/proc/config.gz` present; `/boot` holds `Image` and
  `Image-6.18.20-2.0.0-gb096ce610e95` (no `config-*`). `observed 2026-12-24`

## 3. Display (DRM)

- DRM nodes: `/dev/dri/card0`, `card1`, `renderD128`. Driver names read from
  `/sys/kernel/debug/dri/*/name`: `card0` = `vivante` (device `40000000.imx8_gpu_ss`,
  galcore's GEM-only DRM node, also `renderD128`), **`card1` = `imx-drm`** (device
  `display-subsystem`). `readlink card1/device/driver` ends in `drivers/imx-drm`;
  `card0` ends in `drivers/galcore`. `observed 2026-12-24`
- Connectors: only `card1-HDMI-A-1`, `status` = `connected`, `enabled` = `enabled`,
  first modes `1920x1080` (three entries). The HDMI sink is reached through the
  MIPI-DSI → HDMI adapter board. `card0` has no connector. `observed 2026-12-24`
- Pipeline (device tree compatibles): LCDIF `lcd-controller@32e00000` =
  `fsl,imx8mn-lcdif`; DSI `dsi_controller@32e10000` = `fsl,imx8mn-mipi-dsim`;
  bridge `adv7535@3d` on I²C = `adi,adv7535`, `status=okay`; DRM master node
  `display-subsystem` = `fsl,imx-display-subsystem`. `observed 2026-12-24`
- Bound drivers: the LCDIF device `32e00000.lcd-controller` is bound to the platform
  driver **`imx8mm-lcdif`** (`CONFIG_DRM_IMX8MM_LCDIF=y`), which registers the CRTC
  `imx-lcdif-crtc`; the DSI to `imx_sec_dsim_drv` (`CONFIG_DRM_IMX_SEC_DSIM=y`,
  version number `0x1060200`); the bridge to the `adv7511` driver
  (`CONFIG_DRM_I2C_ADV7511=y`; the log says `adv7511 1-003d`). `observed 2026-12-24`
- dmesg: `imx-drm display-subsystem: bound imx-lcdif-crtc.0 (ops lcdif_crtc_ops)`,
  `imx-drm display-subsystem: bound 32e10000.dsi_controller (ops imx_sec_dsim_ops)`,
  `[drm] Initialized imx-drm 1.0.0 for display-subsystem on minor 1`,
  `imx-drm display-subsystem: [drm] fb0: imx-drmdrmfb frame buffer device`. The first
  probe attempt failed with `Failed to attach bridge` / `-517` (deferred, as the
  adv7535 was not yet probed) and succeeded about one second later. `observed 2026-12-24`
- **Vendor, not mainline:** `CONFIG_DRM_MXSFB=y` is compiled in and a `mxsfb`
  platform driver is registered, but the LCDIF is bound to `imx8mm-lcdif`, and
  `CONFIG_DRM_IMX_LCDIF` is not set. Other i.MX display drivers built in but unused
  on this SoC: `imx-lcdifv3`, `imx-lcdif-mux-display`, DCSS, DCNANO, DPU.
  `observed 2026-12-24`
- debugfs `dri/1` has `HDMI-A-1`, `clients`, `crtc-0`, `encoder-0`, `framebuffer`,
  `gem_names`, `internal_clients`, `name`, `state`; one CRTC and one encoder.
  Planes, formats, modifiers, zpos, alpha, IN_FENCE_FD, OUT_FENCE_PTR:
  `not measured` here (the harness session reads them).

## 4. GPU

- **galcore** (NXP/Vivante out-of-tree driver, built in, `CONFIG_MXC_GPU_VIV=y`):
  `Galcore version 6.4.11.p4.1190909`. `/dev/galcore` exists (char 199:0, mode 0666).
  Upstream **etnaviv is not built** (`# CONFIG_DRM_ETNAVIV is not set`).
  `observed 2026-12-24`
- galcore registers a DRM node: `[drm] Initialized vivante 1.0.0 for
  40000000.imx8_gpu_ss on minor 0` (`card0` + `renderD128`). `observed 2026-12-24`
- Device tree has a `gpu@38000000` node with compatible `vivante,gc`.
  `observed 2026-12-24`. The GPU model (GC7000 Nano Ultra per the SoC) is
  `inferred` and `not measured` on the board.
- A galcore `sync_file` export path like the one recorded on the Armadillo-X2 page
  is `inferred` to exist (same galcore generation) but was not read from source
  here: `not measured`.

## 5. dma-buf / sync_file options

| Item | State | Tag |
|---|---|---|
| `CONFIG_SYNC_FILE` | `=y` | `observed 2026-12-24` |
| `CONFIG_SW_SYNC` | `# not set`; `/sys/kernel/debug/sync` (so `sw_sync`) absent | `observed 2026-12-24` |
| `CONFIG_DRM_VGEM` | `# not set`; no vgem card | `observed 2026-12-24` |
| `CONFIG_DRM_VKMS` | `# not set` | `observed 2026-12-24` |
| `CONFIG_UDMABUF` | `=y`; `/dev/udmabuf` present (crw-rw---- root:kvm, 10:258); module list shows `udmabuf` | `observed 2026-12-24` |
| `CONFIG_DMABUF_HEAPS` | `=y`; `_SYSTEM=y`, `_CMA=y`, `_CMA_LEGACY=y`, `_DSP=y` | `observed 2026-12-24` |
| dma_heap devices | `system`, `linux,cma`, `linux,cma-uncached`, `default_cma_region`, `default_cma_region-uncached` (`linux,cma*` group `video`, others root-only) | `observed 2026-12-24` |
| `CONFIG_DMA_CMA`, CMA pool | `=y`; 640 MiB pool at 0x58000000 (kernel log) | `observed 2026-12-24` |
| `CONFIG_DEBUG_FS`, `CONFIG_DMABUF_DEBUG` | `=y`, not set; `/sys/kernel/debug/dma_buf/bufinfo` present | `observed 2026-12-24` |
| loadable modules | none: `/lib/modules/` holds only the kernel directory, `modinfo vgem` and `modinfo sw_sync` report "not found" | `observed 2026-12-24` |

Consequence: the only fence sources on this kernel are `sync_file` from
driver-created fences (galcore native fence, `inferred` from the driver generation)
and KMS `OUT_FENCE_PTR`; the `sw_sync` and `vgem` sources used by the other boards'
scenarios are **absent and cannot be loaded**. `inferred`

## 6. Runtime environment

- Display service: **Weston** runs as a systemd system service ("Weston, a Wayland
  compositor, as a system service"; processes `weston`, `weston-keyboard`,
  `weston-desktop-…`); target `Graphical Interface` reached. It holds DRM master on
  `card1`. `observed 2026-12-24`. The demo launcher GoPoint is named in the board
  registration; a GoPoint process was not separately identified. `not measured`
- `systemctl` exists. `observed 2026-12-24`
- `/tmp` is tmpfs, 971 MiB, 1 % used. `observed 2026-12-24`
- libc: glibc `2.43` (`ldd (GNU libc) 2.43`), `/lib/ld-linux-aarch64.so.1`, so
  a dynamic aarch64 glibc binary built against an older glibc, or a static binary,
  runs. `observed 2026-12-24` for the libc; the conclusion is `inferred`.
- Network, ssh daemon, DNS: `not measured` (the board was read over the serial
  console only).

## Next

For the harness session:

- **Card and connector:** use `/dev/dri/card1` (`imx-drm`), connector `HDMI-A-1`
  (connected, 1920x1080). `card0` is galcore's `vivante` GEM node, no connectors;
  do not use it for KMS.
- **ssh:** not tested (none registered); everything here came over the serial
  console as root, no password. Check for an ssh daemon and an address from the
  console first, or copy the harness via the console if there is none.
- **Display service:** Weston holds DRM master on `card1`. Stop `weston` (system
  service) before any DRM master operation, and restart it afterwards so the board
  is left as found.
- **Driver:** NXP vendor kernel `6.18.20-2.0.0-gb096ce610e95`, `imx-drm` with the
  `imx8mm-lcdif` driver (`imx-lcdif-crtc`), `imx_sec_dsim_drv`, `adv7535` through
  the adv7511 driver; **not** mainline `mxsfb`. A drm-harness profile for it is
  new (existing profiles: generic, imx95, imx8mp).
- **Fence sources:** `CONFIG_SW_SYNC` and `CONFIG_DRM_VGEM` are off, no modules;
  `udmabuf` and the dma-buf heaps exist. F1–F5 scenarios that need `sw_sync` or
  vgem cannot run here; only galcore native fences and KMS `OUT_FENCE_PTR`
  remain.
- **Boot reliability:** the first boot of this session hung silently after the RCU
  line and needed a power cycle; see the access path above. The cause is not known;
  budget for another one.
- **Runtime:** aarch64 glibc 2.43 userland, `/tmp` 971 MiB free; no `/etc/*buildinfo*`.
