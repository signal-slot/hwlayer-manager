# i.MX95: Linux devicetree changes that would release the display to the M7 (design only)

Date: 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3), the Linux side of "who owns
the DPU". **This is a design. The overlay below is not applied to any board, no
`.dts` or `.dtso` file was added to the repository, and no board was accessed
for this note.** It is not a result for M1 or M3.

Tags: **read from source** (content seen in a pinned tree, pins in §1) and
**inferred** (my deduction from it). "observed 2026-11-27" is a fact from the
read-only snapshots [observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt)
(S1) and [observed-2026-11-28.txt](imx95-zephyr/observed-2026-11-28.txt) (S2),
which this note cites but did not take. Every node fact below is secondhand
from [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) and
[imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md); I did not re-read the
Toradex tree for this note.

Not repeated here, read them instead:
[imx95-display-handover.md](imx95-display-handover.md) (the mechanisms for a
handover and which board rule forbids each) and
[imx95-m7-verdin-bsp.md](imx95-m7-verdin-bsp.md) (the M7's console, memory map
and resource table on this BSP). The SM side is in
[imx95-sm-display-lm.md](imx95-sm-display-lm.md).

## 1. Pins

| Id | Source | Pin |
|---|---|---|
| TK | Toradex kernel, <https://git.toradex.com/linux-toradex.git>, branch `toradex_6.6-2.2.x-imx` | commit `8ad2b7ff6b5666b25b1b43819c83b9ae3930b8df`, the pin of [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) §1 (a branch head on 2026-11-28, not the 7.8.0 SRCREV; **inferred** near the running 6.6.157-7.8.0). Files under `arch/arm64/boot/dts/freescale/` |
| TO | Toradex overlays, <https://git.toradex.com/device-tree-overlays.git>, branch `toradex_6.6-2.2.x-imx` | commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69`, the pin of [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §1; files under `overlays/` |

Not read: the Toradex U-Boot, `meta-toradex-bsp-common`, `meta-toradex-nxp`,
the carrier file at TK for the "Verdin Development Board" model, and any SM
config for the Verdin. The Mallow description of the plan is not what the
board's DT matches (model string observed 2026-11-27, S2, see
[imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §2).

## 2. What Linux claims today

**Base tree (read from source, TK, via the BSP-src note §3.2).** In
`imx95.dtsi` the display nodes are all `status = "disabled"`, and nothing in
the Verdin or Mallow files turns them on:

| Node (label) | Where | What it claims |
|---|---|---|
| `dpu` (`display-controller@4b400000`, `nxp,imx95-dpu`) | `imx95.dtsi:2647-2768` | `IMX95_PD_DISPLAY`, clocks DISP1PIX / DISPAPB / DISPAXI / DISPOCRAM / ldb / ldb_vco, the DPU interrupts through `displaymix_irqsteer` |
| `displaymix_irqsteer` | `:2469-2488` | GIC SPI 214-219 (and two reserved 303) |
| `dispmix_csr` | `:2393-2407` | `assigned-clock-rates` DISPAXI / DISPOCRAM 400 MHz, DISPAPB 133.333 MHz; its own `status` was not recorded (**not read**) (read from source) |
| `display_pixel_link` | `:2409-2412` | pixel-link bridge to the interleavers, DSI and LDB |
| `lvds_csr`, `ldb` (`ldb@4`, `fsl,imx95-ldb`) | `:2490-2509` | LDB channel; PLL rates set through SCMI clocks |
| `mipi_dsi` | `:2183-2203` | `IMX95_PD_CAMERA`; not on the LVDS route |

**The panel overlay turns them on (read from source, TO, panel note §4-§5).**
`verdin-imx95_panel-cap-touch-10inch-lvds_overlay.dts` (native LDB, original
revision) sets `status = "okay"` on `&dpu`, `&display_pixel_link`,
`&displaymix_irqsteer`, `&pixel_interleaver` (and `channel@0`), `&ldb`
(`channel@0`, endpoint to the panel) and `&ldb0_phy`; it defines the node
`panel-lvds-native` and a `pwm-backlight` node on `&tpm5` channel 0, with the
enable GPIO and the touch controller on `&lpi2c3`; it sets
`assigned-clocks` `IMX95_CLK_LDBPLL_VCO` / `IMX95_CLK_LDBPLL` to 2 986 200 000
/ 497 700 000 Hz. The board's live DT matches this original native overlay (read from source)
node for node (observed 2026-11-27, S2; that this exact file is what the boot
applies is **inferred** from the equality).

**Display-related SCMI consumers (inferred).** The SCMI clock and power-domain
providers (`scmi_clk`, `scmi_devpd`) are not display nodes and stay. What
Linux holds through them are *votes made by the consumers above*: `dpu`
(PD_DISPLAY and five-plus clocks), `ldb` and the LDB PLL pair, and the
`assigned-clock*` properties of `dispmix_csr` and of the panel overlay. When
those consumers are not probed, no vote is cast; clocks the SM left on at boot
may still run until the clk core's late cleanup turns off unused ones
(`clk_disable_unused` behaviour, general kernel behaviour, **inferred** for
this tree, not read).

## 3. What a release would change

All of this is **inferred** from §2. Two shapes give the same Linux result:

1. **Leave the panel overlay out** (cleanest). The base tree already has every
   node disabled, so removing the overlay from the boot configuration means
   Linux never defines the panel or backlight and never enables the display
   nodes. Linux then has no DRM device for the panel (so Weston has no output;
   Weston's own state is the board rule R5 in
   [imx95-board.md](imx95-board.md)).
2. **Replace it with an overlay that disables the nodes explicitly**, for
   the case where other overlays or a base file enable them. §5 shows this form.

What stays with Linux in either form: `&tpm5` (it may still be enabled by
the dev carrier file), `&lpi2c3` and the touch controller, `&mu7` and the
`cm7` remoteproc node. The touch and PWM are not display-controller resources.
Whether the backlight PWM and enable GPIO are then driven by nobody (panel
dark or lit) is a hardware question; here the M7 would need the pin and PWM
grants as well (the M7 logical machine owns `PIN_GPIO_IO14/15` and `LPUART3` in
the EVK config, no PWM; BSP-src §2, read from source, EVK config at imx-sm
`rel_imx_sm_2026q3`, so only a stand-in for the Verdin).

**Disabling in Linux is necessary, not sufficient.** The SM and TRDC grant the
DPU, LDB, the DISPLAYMIX block control and the clocks to the A55 logical
machine in NXP's reference config, and the M7 machine lists none of them (read
from source, BSP-src §2; handover note §2). A Linux-side release stops two
masters fighting; it does not give the M7 any access. That remains the SM
configuration question in [imx95-sm-display-lm.md](imx95-sm-display-lm.md).

## 4. Reserved memory for the M7 framebuffer

Existing reserved regions on the Verdin DT (read from source, TK, BSP-src
§3.1): `m7_reserved` at `0x80000000` size `0x1000000` (16 MiB, `no-map`), the
four vrings of `0x8000` each at `0x88000000`-`0x88018000`, `vdevbuffer` at
`0x88020000` size `0x100000`, `rsc_table` at `0x88220000` size `0x1000`, and
`linux_cma` of `0x3c000000` allocatable in `0x80000000`..`0xFF000000`.

A framebuffer for 1280 x 800 at four bytes per pixel is 4 096 000 bytes; two
buffers are 8 192 000 bytes, less than 8 MiB (arithmetic, from the timings in
[imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §3). Per
[imx95-m7-fb-memory.md](imx95-m7-fb-memory.md) §7-§8 the buffers must sit in a
`no-map` region that neither Linux's mapping nor its CMA hands out.

Check against [imx95-m7-memory-map.md](imx95-m7-memory-map.md) (read
2026-11-29, `:123-131`, `:140-141`, `:173-174`, `:220-222`) and the board
snapshot [observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt)
(`/reserved-memory` section, observed 2026-11-27: `memory@80000000` size
`0x01000000`, `rsc-table@88220000` size `0x1000`, the four vrings, `vdevbuffer`,
`optee_core@8c000000` size `0x2000000`, `optee_shm@8e000000`, `npu-dma`
reusable 128 MiB, `linux,cma`):

- An earlier version of this section proposed a new `no-map` node at
  `0x81000000`, 8 MiB. It overlaps none of the recorded regions, but the
  memory map shows it is not free: `0x80000000-0x8FFFFFFF` outside the vdev
  nodes is not carved out and lies in `linux_cma`'s range (`:141`), and a
  Zephyr `m7/ddr` window of 42 MiB would cover it (`:78`, `:149`). The map
  calls DDR outside `m7_reserved` "do not use" for a scanout buffer (`:174`)
  and recommends `m7_reserved` (`:220-222`). The only region for which "the
  DPU can fetch" is even expected is `m7_reserved` (`:173`).
- Proposal (**inferred**): no new `/reserved-memory` node. Use the upper half
  of the existing `m7_reserved`: `0x80800000-0x80FFFFFF`, 8 MiB. Both frames,
  2 x 4 096 000 = 8 192 000 bytes, fit in 8 388 608 (arithmetic). The base
  is 8 MiB-aligned, so an MPU region of that size needs no rounding
  (`:247`). `0x80000000-0x807FFFFF` stays for an M7 image if one is placed
  in DDR. No overlap with the vrings (`0x88000000-0x8801FFFF`),
  `vdevbuffer` (`0x88020000-0x8811FFFF`), `rsc_table`
  (`0x88220000-0x88220FFF`), `optee_*`, `npu-dma`, `ele_reserved` or
  `vpu_boot`, and it is already `no-map` (`:140`), so Linux's mapping and CMA
  do not hand it out. The M7 app's memory map would have to match it.
  Whether the DPU master and the TRDC let both sides reach it is **not
  examined** (`:249`; see [imx95-m7-trdc.md](imx95-m7-trdc.md) if that note
  exists at your checkout). It is already in the `cm7` node's
  `memory-region` (`:139`), so `imx_rproc` maps it (inferred; the driver
  source was not read here).

One timing caveat (**inferred**), relevant only if a different range outside `m7_reserved` were ever chosen: `/reserved-memory` is consumed in early boot
from the flattened tree. The region therefore takes effect only if the overlay
is merged *before* the kernel starts (a boot-loader overlay). A runtime
overlay could not carve memory out from under an already-booted kernel.

## 5. The overlay, design only

Toradex's overlays are plain `/dts-v1/; /plugin/;` files in TO, and the
panel overlay uses labels of the base tree (read from source, TO). The
mechanism that applies them on this BSP (an `overlays.txt` on the boot
partition, or U-Boot's `fdt_overlays`) is **not settled**; the evidence is
community text only, see [imx95-display-handover.md](imx95-display-handover.md)
§4. The block is **not applied and not a repository file**; the labels are
those the panel overlay uses, the file name is invented.

```dts
/* design only, NOT applied: verdin-imx95_m7-display-release_overlay.dts */
/dts-v1/;
/plugin/;

/* Linux lets go of the display pipeline. */
&dpu                 { status = "disabled"; };
&display_pixel_link  { status = "disabled"; };
&displaymix_irqsteer { status = "disabled"; };
&pixel_interleaver   { status = "disabled"; };
&ldb                 { status = "disabled"; };
&ldb0_phy            { status = "disabled"; };

/* panel-lvds-native and its backlight are defined by the panel overlay;
   with that overlay not applied there is nothing to disable. If it stays
   in the list, order this file after it and disable them by path, e.g.
   &{/panel-lvds-native} { status = "disabled"; }; the backlight likewise.
   The exact node paths are not read here. */

/* No new reserved-memory node (section 4): the two 1280x800 buffers use
   0x80800000-0x80FFFFFF, the upper 8 MiB of the existing m7_reserved
   (inferred). Nothing to add here. */
```

Notes on the block (**inferred**): a `status = "disabled"` set by a later
overlay on a node an earlier overlay enabled wins by application order, so
order matters; `&dispmix_csr` and `&lvds_csr` are left alone because they hold
`assigned-clock-rates` but their `status` was not recorded (not read), so I do
not claim they probe; if they do, they are display-related consumers that
would also be disabled. `&tpm5`, `&lpi2c3` and `&mu7` are deliberately not
touched.

## 6. Why it cannot be applied under this project's board rules

The rules are in [imx95-board.md](imx95-board.md) (R1-R5 summarised in
[imx95-display-handover.md](imx95-display-handover.md) §2): write only under
`/tmp`, no packages, no `fw_setenv` or `saveenv`, never write `mmcblk0boot*`,
keep Weston running. A boot-loader overlay needs a file on the boot partition of
the eMMC (R1) and possibly a U-Boot variable (R3) (inferred from the community
text). Neither the boot partition nor the environment may be written. A runtime
overlay is not available either: the NXP 6.6.52 kernel has `CONFIG_OF_OVERLAY`
but no configfs loader (read from source, handover note §4, whose pin is the
NXP tree, not TK), so the board kernel is **inferred** the same, and the
reserved-memory change of §4 (were one needed) could not take effect at runtime in any case. Disabling the
nodes would also pull the display from Weston (R5), and on this board Weston
must stay up.

So the overlay stays a design. Applying it would only help once the SM grants
the display to the M7 ([imx95-sm-display-lm.md](imx95-sm-display-lm.md)); on
its own it blanks the panel.

## 7. What a board owner would have to approve

Each item is a change the project's rules currently forbid (**inferred**):

1. Writing an overlay file (and the list that enables it) on the boot
   partition, or setting a U-Boot variable, and how to roll that back.
2. Taking Weston and the panel off the display for the duration, and the
   check that Weston is active again afterwards.
3. A Verdin SM configuration (or a matching boot container) that gives the
   M7 the DPU, LDB, clocks and power domain, since §3 is useless without it.
4. The framebuffer range of §4 (inside `m7_reserved`) and its agreement with the M7 memory map.
5. That a board left in this state is put back to the stock boot
   configuration before another project uses it.

## 8. Not done

- No file of TK or TO was re-read for this note; node names and lines are as
  recorded by the cited notes.
- The `dispmix_csr` / `lvds_csr` status, the backlight node's path, the
  Toradex `imx_rproc` and the board's kernel config were not read.
- Nothing was built (`dtc` was not run on the block), nothing applied.
