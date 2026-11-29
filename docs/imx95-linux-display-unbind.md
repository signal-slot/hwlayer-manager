# i.MX95: can Linux release the display at runtime by sysfs driver unbind? (source read)

Date: 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3), the Linux side of "who owns
the DPU". **Host-only source reading. No board was accessed for this note.
Everything about the board is "not observed".** It is not a result for M1 or M3.

Question: can the running Linux on the A55 let go of the DPU, the LDB/LVDS
route, the panel and the display CSR blocks **without a devicetree change and
without a reboot**, by writing the device name to
`/sys/bus/platform/drivers/<driver>/unbind`?

Tags: **read from source** (text seen in the pinned tree, pins in §1) and
**inferred** (my deduction from it, or from kernel behaviour I did not read).
The devicetree route is [imx95-m7-linux-dt-release.md](imx95-m7-linux-dt-release.md).
How imx-drm and Weston react to losing the display is the subject of a separate
note (`docs/imx95-linux-display-loss.md`, in progress when this was written, so
not linked). The power-domain state per device is in
[imx95-display-power.md](imx95-display-power.md) §6-§7; this note re-uses its
recorded facts and says so where it does.

## 1. Pins and limits of the read

| Id | Source | Pin |
|---|---|---|
| LX | NXP linux-imx, <https://github.com/nxp-imx/linux-imx> | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (the pin of [imx95-source-pins.md](imx95-source-pins.md)). Raw files: `https://raw.githubusercontent.com/nxp-imx/linux-imx/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/<path>` |
| TX | Toradex linux-toradex, <https://git.toradex.com/linux-toradex.git>, branch `toradex_6.6-2.2.x-imx` | commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` (BSP 7.8.0 `SRCREV_machine`, 6.6.157; pin of [imx95-source-pins.md](imx95-source-pins.md)). **Not read here**: on 2026-11-29 the host refused automated fetches of the four driver files (an anti-bot "Access Denied" page instead of source) |

Limits, stated once:

- **Line numbers.** `git clone` was refused in this run, so the files were
  fetched over HTTPS at the LX commit and the line numbers were counted from the
  fetched text by the fetching helper, not by `grep -n` on a checkout. Treat each
  `file:line` as "within a few lines". Re-check with `grep -n` on a checkout of
  the LX commit before relying on one. Where the helper could give no count (the
  three power-domain core files in §4) I cite by function name only.
- **Toradex kernel.** The running kernel is the Toradex 6.6.157 tree (TX), the
  files below are NXP's 6.6.52 tree (LX). Whether the six display drivers are
  identical in TX is **inferred** (the Toradex tree follows NXP's `lf-6.6.y`
  line, and [imx95-source-pins.md](imx95-source-pins.md) records that its
  Verdin DT and `imx_rproc.c` do not differ). It was not checked for these
  drivers. A difference in a `remove` path would change §3.
- **Not read.** `dpu95-framegen.c` (where the pixel and LDB clocks of a CRTC are
  switched), `irq-imx-irqsteer.c`, the DRM core's client/fbdev unregister
  code, `drivers/pmdomain`/`scmi_pm_domain.c` (cited from
  [imx95-display-power.md](imx95-display-power.md) §6), and the Linux clock and
  runtime-PM core. Statements that rest on them are **inferred**.

## 2. What exists: drivers, compatibles, bind attributes

`suppress_bind_attrs` decides whether the `bind`/`unbind` files exist: the bus
code creates them only `if (!drv->suppress_bind_attrs)` (LX `drivers/base/bus.c`
`bus_add_driver`, line 696; `add_bind_files` 585-596; `unbind_store` 233-249
checks `dev->driver == drv` and calls `device_driver_detach`; `bind_store`
256-275) — **read from source**.

None of the seven display-path drivers sets it (no `.suppress_bind_attrs` in any
of their `platform_driver` definitions, lines in the table) — **read from
source**. So **all seven drivers have `bind` and `unbind` files**. Whether they
are built in or modules does not change that (**inferred**; not observed).

| Driver (`.driver.name`) | Compatible | `suppress_bind_attrs` | `.remove` | Source `file:line` (LX) |
|---|---|---|---|---|
| `imx95-dpu` | `nxp,imx95-dpu` | not set | `dpu95_remove` | `drivers/gpu/drm/imx/dpu95/dpu95-drv.c:220-234` (compatible :221, driver :226-234, remove :108-119) |
| `imx95-pixel-link` | `nxp,imx95-dc-pixel-link` | not set | `imx95_pl_remove` | `drivers/gpu/drm/bridge/imx/imx95-pixel-link.c:248-261` (remove :239-246) |
| `imx95-pixel-interleaver` | `nxp,imx95-pixel-interleaver` | not set | `imx95_pinter_remove` | `drivers/gpu/drm/bridge/imx/imx95-pixel-interleaver.c:367-380` (remove :348-365) |
| `imx95-ldb` | `fsl,imx95-ldb` | not set | `imx95_ldb_remove` | `drivers/gpu/drm/bridge/imx/imx95-ldb.c:522-536` (remove :489-499) |
| `imx8mp-lvds-phy` | `fsl,imx95-lvds0-phy`, `fsl,imx95-lvds1-phy` (also `fsl,imx8mp-lvds-phy`, `fsl,imx93-lvds-phy`) | not set | `imx8mp_lvds_phy_remove` | `drivers/phy/freescale/phy-fsl-imx8mp-lvds.c:294-314` (remove :287-292) |
| `panel-lvds` | `panel-lvds` | not set | `panel_lvds_remove` (`.remove_new`) | `drivers/gpu/drm/panel/panel-lvds.c:240-254` (remove :231-238) |
| `imx95-dispmix-blk-ctrl` (display CSR) | `fsl,imx95-dispmix-csr`, `fsl,imx95-dispmix-lvds-csr`, also `fsl,imx95-display-master-csr` (no clock data) and the VPU, camera, HSIO, NETC compatibles | not set | **none** | `drivers/clk/imx/imx95-blk-ctrl.c:436-455` (compatibles :437-443, driver :448-455, no `.remove` field) |

Notes on the table (all **read from source** unless marked):

- The compatibles of the DT nodes that these drivers bind, from the LX
  `imx95.dtsi` (helper read, no line numbers; for line ranges see
  [imx95-m7-linux-dt-release.md](imx95-m7-linux-dt-release.md) §2, which cites
  `imx95.dtsi:2393-2407`, `:2469-2488`, `:2490-2509`, `:2647-2768`):
  `dpu` = `nxp,imx95-dpu`; `display_pixel_link` = `nxp,imx95-dc-pixel-link`;
  `pixel_interleaver` = `nxp,imx95-pixel-interleaver`; `ldb` = `fsl,imx95-ldb`;
  `ldb0_phy` = `fsl,imx95-lvds0-phy`; `lvds_csr` = `fsl,imx95-dispmix-lvds-csr`;
  `dispmix_csr` = `fsl,imx95-dispmix-csr`; `display_master_csr` =
  `fsl,imx95-display-master-csr`; `displaymix_irqsteer` = `fsl,imx-irqsteer`
  (its driver is not part of this table: not read).
- The blk-ctrl driver is **one driver for all CSR compatibles**, named
  `imx95-dispmix-blk-ctrl` even for the VPU, camera and HSIO blocks
  (imx95-blk-ctrl.c:451). Its directory therefore also lists unrelated devices.
- The panel is a plain platform device with compatible `panel-lvds`. Its DT
  node (generic, no part number on the original panel revision) comes from the
  Toradex overlay: [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md).
- The only board device name recorded is `4b400000.display-controller` (the
  DPU; observed 2026-11-27 in the `pm_genpd_summary`, quoted in
  [imx95-display-power.md](imx95-display-power.md) §6). The other device names
  are **not observed**; a board item reads them from
  `/sys/bus/platform/drivers/<driver>/` (symlinks) first. The `unbind`
  argument is that device name, not the driver name.
- **Component / aggregate master: none in this chain.** `dpu95-drv.c` allocates
  the DRM device with `devm_drm_dev_alloc` (:75-76) and registers it with
  `drm_dev_register` (:93) from its own `probe`; its include list (:7-23) has no
  `linux/component.h`, and the files read (`dpu95-drv.c`, `dpu95-kms.c` bridge
  and encoder code, `dpu95-crtc.c` PM code, `dpu95-core.c` init) show no
  `component_*` calls. The DPU is **its own DRM master driver**. The other
  drivers connect to it by `drm_bridge`, found with `of_drm_find_bridge`
  (`dpu95-kms.c:536`; `imx95-pixel-link.c:145`; `imx95-pixel-interleaver.c:316`)
  or `devm_drm_of_get_bridge` (`imx-ldb-helper.c:183`). A missing bridge makes
  the consumer's probe return `-EPROBE_DEFER` (`dpu95-kms.c:537-542`,
  `imx95-pixel-link.c:146-151`, `imx95-pixel-interleaver.c:317-323`). I did not
  grep the remaining `dpu95-*.c` files for `component`: "none" is bounded by
  the files listed (**read from source**, scope limited).

## 3. What each `remove` does

`unbind` runs `__device_release_driver` (LX `drivers/base/dd.c:1241-1286`):
`pm_runtime_get_sync` (:1247), then, while `device_links_busy`,
`device_links_unbind_consumers` (:1249-1252), `pm_runtime_put_sync` (:1270),
`device_remove` (:1272, the driver's `remove`), then `device_unbind_cleanup`
(:1277, which releases the `devm_` resources) — **read from source**. Two
consequences (**inferred** from that code and fw_devlink, which I did not
read): unbinding a *supplier* first unbinds its *consumers* when a managed
device link exists, and the `get_sync` at the start **resumes** a runtime-
suspended device (so the DPU's `runtime_resume`, which re-initialises it,
runs even to remove it).

`platform_remove` always ends with `dev_pm_domain_detach(dev, true)` and
`genpd_dev_pm_detach` removes the device from its power domain and then queues
the domain's power-off work (LX `drivers/base/platform.c`, `platform_remove`;
`drivers/base/power/common.c`, `dev_pm_domain_detach`;
`drivers/base/power/domain.c`, `genpd_dev_pm_detach`, `genpd_remove_device`,
`genpd_queue_power_off_work`; read by a helper, no line numbers) — **read from
source**.

| Driver | Remove path | Clocks | Power domain (runtime PM / SCMI) | Registers |
|---|---|---|---|---|
| **`imx95-dpu`** | `drm_dev_unregister`, `drm_atomic_helper_shutdown`, `dpu95_unload` (blit engine unload, `drm_kms_helper_poll_fini`), `pm_runtime_disable` (`dpu95-drv.c:113-116`; `dpu95_unload` :62-66; `dpu95_kms_unprepare` `dpu95-kms.c:638-641`). Then `devm_dpu95_irq_exit`: takes a runtime-PM reference on the irqsteer, removes the chained IRQ handlers, disposes the IRQ mappings, removes the three IRQ domains (`dpu95-core.c:781-867`, added at :1105) | `drm_atomic_helper_shutdown` runs `dpu95_crtc_disable`: stops the frame generator, `dpu95_fg_disable_clock` (pixel/LDB-side clock gating, **not read**), `drm_crtc_vblank_off`, then `pm_runtime_put` (`dpu95-crtc.c:446-471`; the put is asynchronous, :173). The driver itself never calls `clk_prepare_enable` (`dpu95-core.c` has none; it only has `devm_clk_get` for `axi`, `apb`, `pix`, `ocram`, `ldb`, `ldb_vco`, :1054-1082). `axi`/`apb`/`ocram` are gated only by `dpu95_runtime_suspend` (:134-136). The `devm` release is `clk_put`, which does **not** disable a clock. **Inferred:** if the async put has not run when `pm_runtime_disable` is called, the pending suspend is cancelled and the three clocks stay enabled after the driver is gone, with nobody to disable them | `pm_runtime_enable` in probe with no get (`dpu95-drv.c:87`); `pm_runtime_disable` in remove (:116). After remove the device is detached from the `display` domain and the domain's power-off work is queued (§3 intro). **Inferred:** the domain is powered off if the DPU was its only attached child, which is what the board's `pm_genpd_summary` showed on 2026-11-27 (observed 2026-11-27, quoted in [imx95-display-power.md](imx95-display-power.md) §6); any other attached device that is not runtime-suspended keeps it on (`genpd_power_off` counts devices that are not `pm_runtime_suspended`, :736-764 per that note). The SCMI vote then goes OFF through `scmi_pm_domain` (`scmi_pm_domain.c:94-111` per that note) | `drm_atomic_helper_shutdown` disables the planes and CRTCs, so the frame generator is disabled (`dpu95-crtc.c:454`, :458). The driver writes no "reset" value on remove. If it was runtime-suspended, the `get_sync` in `__device_release_driver` first runs `dpu95_runtime_resume`: clocks on, `dpu95_set_qos` (write to the blk-ctrl `QOS_SETTING`, `dpu95-core.c:902-915`), `dpu95_irq_hw_init` (mask and clear all DPU interrupts, :553-566), `dpu95_submodules_hw_init` (unit init, :869-900) (`dpu95-drv.c:141-188`). So the DPU register state after unbind is "all streams off, interrupts masked and cleared, units initialised" (**inferred**) |
| **`imx95-pixel-link`** | `imx95_pl_remove` -> `drm_bridge_remove` for each stream (`imx95-pixel-link.c:167-179`, :239-246). No other action | none touched; no clock in this driver | none in the driver; the node's power domain is not read | none on remove. Pixel link enable bits are cleared by the bridge `disable` hook during the DPU shutdown (`imx95_pl_bridge_disable`, :62-70: `CTRL` `PL_ENABLE`, `PL_VALID` cleared) — **only if the pipeline was still enabled when the DPU was shut down first** |
| **`imx95-pixel-interleaver`** | `imx95_pinter_remove` -> `drm_bridge_remove` for each channel (`imx95-pixel-interleaver.c:348-365`). The IRQ (`devm_request_threaded_irq`, :255) and regmap are `devm`, released after | `clk_bus` is enabled only inside `sw_reset`, `mode_set` and the IRQ handler and disabled again in the same function (:74-85, :107-132, :188-215): nothing left on | none in the driver | none on remove. The mux register (`PIXEL_INTERLEAVER_CTRL` through the `nxp,blk-ctrl` regmap) is written only in `enable` (:134-151) and is **not** cleared on disable or remove — it keeps its last value (**read from source**: no write in the disable/remove paths) |
| **`imx95-ldb`** | `imx95_ldb_remove` -> `ldb_remove_bridge_helper` (`drm_bridge_remove` per channel, `imx-ldb-helper.c:220-234`), `pm_runtime_disable` (`imx95-ldb.c:489-499`) | `clk_prepare_enable` of `ldb_ch`/`ldb_di` only in `atomic_enable` (:145-146, split link :148-149); `clk_disable_unprepare` in `atomic_disable` (:220-224). So they are off after a **clean DPU shutdown**, and **stay on if the LDB is unbound while its CRTC is still enabled** (nothing in `remove` disables them; `devm_clk_get` release is `clk_put`) | runtime PM is `get` in `mode_set` (:85) and `put` in `atomic_disable` (:226): balanced across an enable/disable pair. `runtime_suspend` does nothing; `runtime_resume` writes 0 to the LDB control register (:501-515). Detach from the domain as above | `atomic_disable` clears the channel-enable bits and writes `ctrl_reg` (`ldb_bridge_disable_helper`, `imx-ldb-helper.c:92-104`), and powers the LVDS PHY off (`imx95-ldb.c:200-217`). `remove` writes nothing. The LDB control register is `ldb->ctrl_reg = 0x4` in the `lvds_csr` regmap (:428) |
| **`imx8mp-lvds-phy`** | `pm_runtime_disable` only (`phy-fsl-imx8mp-lvds.c:287-292`); phys and provider are `devm` | APB clock is enabled and disabled around each `init`/`power_on`/`power_off` (:105-182): nothing left on | `pm_runtime_enable` in probe, no callbacks, no get/put (:231) | `power_off` (called by the LDB `atomic_disable`) clears `BG_EN` and the channel enable and sets `DISABLE_LVDS` (:158-182). `remove` writes nothing |
| **`panel-lvds`** | `drm_panel_remove`, then `drm_panel_disable` (`panel-lvds.c:231-238`) | none (no clocks) | none; supply is a regulator taken with `devm_regulator_get_optional` (:177) | none (not memory-mapped). The enable/reset GPIOs and the supply are `devm` (:177-208): the supply and the enable GPIO are switched by `prepare`/`unprepare` (:50-82), which the bridge chain calls on disable, not `remove`. A regulator or GPIO that was on stays as it was when the handles are released (**inferred**; kernel GPIO/regulator core not read). The backlight reference comes from `drm_panel_of_backlight` (:221) and the backlight driver is a separate device |
| **`imx95-dispmix-blk-ctrl`** (both CSRs) | **no `.remove`** (`imx95-blk-ctrl.c:448-455`). Probe registers its clock gates, dividers and muxes with `clk_hw_register_*` and the provider with `of_clk_add_hw_provider` (:324-346), **none of them `devm_`**; the `clk_hw_data` array they refer to is `devm_kzalloc` (:308). Children are populated with `devm_of_platform_populate` (:348) | probe does `clk_prepare_enable` on the APB clock (:298) and disables it again only `if (pm_runtime_enabled(bc->dev))`, i.e. only when `rpm_enabled` is set, which only the VPU data sets (:96, :313-314, :354-355). For `lvds_csr` and `dispmix_csr` the APB clock is therefore **left enabled for good** — and with no `remove` it is never disabled | runtime PM is not enabled for these two (:313-314); the device counts as "not runtime-suspended" for genpd, if it is attached to the domain at all (not settled by the recorded snapshots, [imx95-display-power.md](imx95-display-power.md) §6) | none written on unbind. The register at offset 0 is saved/restored only by system sleep (:389-428) |

### 3.1 The CSR driver must not be unbound (inferred)

`imx95-blk-ctrl.c` has no `remove`, so `unbind` is allowed (§2) but its
`devm` cleanup frees `clk_hw_data` (:308) and the clock handle while
`of_clk_add_hw_provider` and the `clk_hw_register_*` clocks stay registered
(:324-346). **Inferred from the clock core, which I did not read:** the
provider then points at freed memory, any later `clk_get` through it can crash,
and a re-bind registers the same clock names again and fails. The APB clock
stays enabled either way. Unbinding the CSR driver releases **nothing**
(no register write, no clock disable) and breaks the clock tree that the LDB
(`ldb_ch*`, `ldb_di*` gates, `lvds_csr`) and the DPU pixel path use. Its
consumers would be unbound first through device links (§3 intro, **inferred**),
which is a side effect, not a benefit. **Do not unbind `imx95-dispmix-blk-ctrl`
devices.** The same reasoning is why I do not count them as "released".

### 3.2 Order matters (inferred)

Bridges in 6.6 are not reference counted: `drm_bridge_remove` only takes the
bridge off the global list (`imx-ldb-helper.c:231`, `imx95-pixel-link.c:177`,
`imx95-pixel-interleaver.c:360`), and the bridge structure is embedded in
`devm` memory of the unbound driver (`struct imx95_ldb` is `devm_kzalloc`,
`imx95-ldb.c:403`). If a bridge driver is unbound while the DPU's DRM device,
its encoder and its connector still exist, the next atomic commit, or the final
`drm_encoder_cleanup`, dereferences freed bridge memory. So:

1. close every user of the DRM device (Weston, any `/dev/dri` client);
2. unbind the **DPU first**: `drm_atomic_helper_shutdown` runs the whole bridge
   `disable` chain (pixel link, LDB with PHY power-off and clock gates) while all
   the drivers are still there;
3. only then unbind the bridge drivers, if at all.

Rebind goes the other way, from the panel towards the DPU, because each
consumer's probe looks up the next bridge and defers if it is missing
(`dpu95-kms.c:536-542`, `imx95-pixel-link.c:145-151`,
`imx95-pixel-interleaver.c:316-323`, `imx-ldb-helper.c:183`).

## 4. Do the SCMI clocks and power domains stay on, go off, or get released?

All **inferred** from §3 and from the SCMI facts recorded in
[imx95-display-power.md](imx95-display-power.md) §6-§7 (not re-read here):

- **Power domain `display`: goes off, it is not handed over.** The first
  `unbind` of the last attached device (the DPU, in the 2026-11-27 recording)
  queues the genpd power-off, and `scmi_pm_domain` turns Linux's vote OFF. If
  the M7 holds no vote on the domain (the stock `mx95evk` SM config gives it
  none; the Verdin config is covered in the SM notes), the whole DISPLAYMIX
  loses power and the DPU, CSR and irqsteer state is gone. If another attached
  device (a CSR, the PHY, the irqsteer) is not runtime-suspended, genpd keeps
  the domain on and Linux's vote stays. Which of the two happens on the
  board is **not observed**. In neither case does anything pass the vote to
  another agent.
- **Clocks `axi`, `apb`, `ocram` of the DPU: off or leaked.** Off if the DPU
  runtime-suspended before the driver went away; otherwise left enabled with no
  owner (§3, DPU row).
- **Clocks `ldb_ch*`, `ldb_di*` (LDB): off after a clean DPU-first shutdown,**
  left on otherwise.
- **Clocks `pix`, `ldb`, `ldb_vco` (DPU, switched in the frame generator):
  not known**; `dpu95-framegen.c` was not read.
- **CSR APB clock: stays on** (§3, CSR row), whatever is unbound.
- **No release to another agent happens anywhere in Linux's remove paths.**
  The drivers only drop or leak Linux's own references. Which agent may touch
  the SCMI clock or power domain is decided by the System Manager's permissions,
  which a sysfs write does not change
  ([imx95-display-power.md](imx95-display-power.md) §3-§5), and which TRDC
  domain may access the DPU registers is the TRDC configuration
  ([imx95-m7-trdc.md](imx95-m7-trdc.md)). Unbind frees the Linux side only.

## 5. What Weston must do first

Weston holds DRM master on the DPU's card node, and the DPU driver also sets up
fbdev emulation (`drm_fbdev_dma_setup`, `dpu95-drv.c:97`). Weston is the board's
display compositor and its rules are in [imx95-board.md](imx95-board.md)
(Board rules) and [imx95-m7-runbook.md](imx95-m7-runbook.md).

1. **Stop Weston first**, with the helper the repository already has:
   `scripts/display-guard.sh stop <state file under /tmp>` (it stops the active
   display unit, normally `weston.service`, and records it). Stopping it closes
   its DRM file descriptor and drops DRM master. Weston must not be running
   when the DPU is unbound: a client holding the card node past
   `drm_dev_unregister` keeps the `drm_device` alive, and the later
   `drm_encoder_cleanup`/`drm_bridge` detach would touch bridge memory that
   an earlier bridge unbind freed (§3.2, **inferred**).
2. **Expect the console to take the display over.** With Weston gone, the
   in-kernel fbdev client typically reacquires the CRTC and the CRTC stays
   enabled (**inferred**; DRM client code not read). So the DPU is **not**
   runtime-suspended at that point, and the `unbind` of the DPU is what turns
   the scanout off (§3, DPU row).
3. Do **not** write to the DRM device (no `modetest`, no mode change) between
   stopping Weston and the DPU unbind unless the step is part of the test.

## 6. How to rebind afterwards

All **inferred** (the sequence follows from §2-§3; none of it was run).

1. Reverse order of §3.2: panel (if it was unbound), PHY, LDB, pixel interleaver,
   pixel link, **DPU last**: write each device name to
   `/sys/bus/platform/drivers/<driver>/bind` (`bind_store`, `bus.c:256-275`,
   works only for a device the driver's table matches, :264). A probe that
   returns `-EPROBE_DEFER` is retried by the kernel's deferred-probe machinery
   when another device binds; check `ls /sys/bus/platform/drivers/<driver>/`
   for the device symlink to know whether it bound.
2. The DPU probe re-runs the whole load (`dpu95_load`, `dpu95-drv.c:43-60`):
   it powers the domain on again through `dev_pm_domain_attach` (`platform_probe`),
   re-reads the clocks, and `dpu95_crtc_init` takes a runtime-PM reference to
   request the IRQs (`dpu95-crtc.c:699-705`). If the M7 changed the DPU or LDB
   registers in the meantime, the re-initialisation (`dpu95_irq_hw_init`,
   `dpu95_submodules_hw_init`, `dpu95_set_qos`) overwrites them: the M7 must be
   stopped before the rebind.
3. **Restart Weston and check it**: `scripts/display-guard.sh restore <state
   file>`, then `systemctl is-active weston` must print `active`. This is a
   board rule ([imx95-board.md](imx95-board.md)); if it cannot be restored, say
   so in the report.
4. If any `bind` fails or the kernel logs an oops, **stop** and restore the
   display by other means the rules allow; the only rule-conforming recovery
   without a reboot is a successful rebind in this order. A power cycle is a
   separate decision of the board item, not part of this sequence.

## 7. Verdict

**Verdict: unbind possible, with two limits.** For the **DPU, pixel link,
pixel interleaver, LDB, LVDS PHY and panel** drivers: the `unbind` files exist
(none sets `suppress_bind_attrs`) and each has a `remove` that quiesces the
display when the DPU is unbound first; the clocks the drivers enable
themselves are disabled by that shutdown. **Limit 1:** the display CSR driver
(`imx95-dispmix-blk-ctrl`) has no `remove`, so `unbind` frees memory that its
clock provider still uses (inferred): it must stay bound and it keeps its APB
clock enabled. **Limit 2:** unbind is a Linux-side quiesce, not a handover: it
drops (or leaks) Linux's clock and power votes and does not move the SCMI or
TRDC ownership to the M7 (§4). Everything above is **read from source** at
the LX commit or **inferred**, and **nothing was observed on the board**; the
Toradex tree was not read.

### 7.1 Steps a later board item would run

The item holds `resource:verdin-imx95` through the farm lease, takes no
exclusive capability it does not need, and reads the board details from the
lease. Sysfs and debugfs writes change kernel state, not the root file
system or the boot media; whether the board rule "write only under `/tmp`"
allows them is for the planner to confirm, since they are the point of the
test. No step writes outside `/tmp`, runs `fw_setenv`, or touches
`mmcblk0boot*`.

1. Snapshot first (read-only, `scripts/imx95-observe.sh`): the device names in
   `/sys/bus/platform/drivers/{imx95-dpu,imx95-ldb,imx95-pixel-link,imx95-pixel-interleaver,imx8mp-lvds-phy,panel-lvds}/`,
   `pm_genpd_summary` (which devices are attached to `display`), the
   `clk_summary` lines of the display clocks, and the dmesg tail. Write the
   output under `/tmp`.
2. `scripts/display-guard.sh stop /tmp/<state file>`; confirm no process holds
   the card node (`fuser` on it, if the image has it).
3. `echo <dpu device name> > /sys/bus/platform/drivers/imx95-dpu/unbind`.
   Check dmesg for oops, warnings from `drm_atomic_helper_shutdown`, and
   `pm_genpd_summary` for the state of `display`. This single step answers the
   power-domain question of §4.
4. Optional, only if step 3 was clean: unbind `imx95-pixel-link`,
   `imx95-pixel-interleaver`, `imx95-ldb` in that order. **Never**
   `imx95-dispmix-blk-ctrl`.
5. Snapshot again; diff against step 1 (`scripts/imx95-observe-diff.sh`).
6. Rebind in the order of §6, then
   `scripts/display-guard.sh restore /tmp/<state file>` and
   `systemctl is-active weston` (must print `active`).
7. Record the dated result as "observed <date>" in the board report. Until
   then every statement in this note stays **read from source** or
   **inferred**.

Abort conditions: an oops or a `bind` that fails, a `pm_genpd_summary` that shows
`display` still on after step 3 with other devices attached (this only changes
the §4 power outcome, not safety), or Weston not active at the end (report it).

## 8. Left open (not done here)

- Read the Toradex 6.6.157 copies of the six drivers (access to
  `git.toradex.com` was refused to automated fetches on 2026-11-29; a clone
  from a machine that is allowed, or a GitHub mirror at that commit).
- Read `dpu95-framegen.c` (`dpu95_fg_enable_clock`/`dpu95_fg_disable_clock`),
  `irq-imx-irqsteer.c`, and the DRM client/fbdev unregister path, to turn the
  "inferred" clock and console statements in §3-§5 into read ones.
- Re-check every line number against a `git` checkout of the LX commit
  (`grep -n`); the numbers here were counted from fetched text.
- Whether fw_devlink makes the DPU a consumer of the display CSR devices (so
  that a CSR unbind would cascade, §3.1) is a matter of the generated device
  links in the board's sysfs: **not observed**.
