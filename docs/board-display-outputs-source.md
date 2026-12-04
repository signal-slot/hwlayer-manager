# Display outputs and default modes of the four metrics boards, read from source

Date of reading: 2026-11-29. Plan 475 takes `m2scene` figures on four boards. This page says which display outputs
each board's device tree and driver sources lead one to expect, and which output a session should pick.

**Scope.** This page says nothing about M1, M2 or M3. It is part of the non-milestone board figures of SoW §10
(open issue X-04).

**Nothing here is observed.** No device was used, no mode was read from a board, and no KVM picture was taken.
Statements about what the boards actually expose belong to the session pages under `docs/platform-capabilities.md`.

## Tags

- **read from source**: stated by a file of a public tree at the commit pinned below, or by a file of this repository at
  the commit pinned below.
- **inferred**: a conclusion drawn from source rows, or a DRM-core behaviour that was not read in this task. It is
  not stated by any file read here.

## How it was read

A local clone was refused by the permission layer, so the files were read through web-fetch agents. They returned
text but no line numbers, so references are file and symbol names. Some files were only partly returned; each gap is
listed under "Not read" below. The CRTC and plane arithmetic for the Raspberry Pi boards was read earlier and is cited
from [`bcm2712-dt-source.md`](bcm2712-dt-source.md) (same Raspberry Pi pin, read from source there); it is not repeated
in full.

## Source pins

| Item | Value | Tag |
|---|---|---|
| Raspberry Pi kernel, branch `rpi-6.18.y` | commit `16ae2649dcfadf9d81445b1177a3191efa3cb82e`, https://github.com/raspberrypi/linux/commit/16ae2649dcfadf9d81445b1177a3191efa3cb82e | read from source |
| Files read at that commit | `arch/arm64/boot/dts/broadcom/bcm2712-rpi-5-b.dts`, `arch/arm/boot/dts/broadcom/bcm2711-rpi-4-b.dts`, `bcm2711-rpi-cm4.dts`, `arch/arm/boot/dts/overlays/vc4-kms-v3d-pi5-overlay.dts`, `vc4-kms-v3d-pi4-overlay.dts` | read from source |
| Seeed overlays, `Seeed-Studio/seeed-linux-dtoverlays` | master tip `b020dd87b8a61c861a0afd0c42d2dd2cf03201c4` (merge dated 2026-11-25), file `overlays/rpi/reTerminal-overlay.dts`, https://github.com/Seeed-Studio/seeed-linux-dtoverlays/commit/b020dd87b8a61c861a0afd0c42d2dd2cf03201c4 | read from source |
| Seeed file at the pinned SHA | first read through `master`, then re-fetched at `b020dd87`: the `&dsi1` target, the `i2c_dsi,ili9881x` node and the "reTerminal V1.9" string are the same | read from source |
| ST kernel, branch `v6.18-stm32mp` | commit `3056405e0479330b0889c2a971452bfd10014b70`, https://github.com/STMicroelectronics/linux/commit/3056405e0479330b0889c2a971452bfd10014b70 | read from source |
| Files read at that commit | `arch/arm64/boot/dts/st/stm32mp257f-dk.dts` (whole), `stm32mp255.dtsi` (whole), `stm32mp251.dtsi` and `drivers/gpu/drm/stm/ltdc.c` (first part verbatim, the rest as an extract) | read from source |
| This repository | commit `b536b1edd290c3094b2c30697a72802d34905566`, files `crates/composition-drm/src/lib.rs` (`discover`) and `crates/composition-drm/examples/m2scene.rs` | read from source |

The Raspberry Pi tree has no `reTerminal-overlay.dts` at the pin (the raw fetch returned 404), so the reTerminal
overlay comes from Seeed's repository. (read from source.)

## How m2scene chooses the output (read from source)

| Step | What the code does | Tag |
|---|---|---|
| Which connectors | `DrmBackend::discover` walks `resource_handles().connectors()` in the order the kernel returns them and keeps only connectors in state `Connected`, up to `MAX_OUTPUTS` (4). Each kept connector is one output, numbered in that order | read from source: `lib.rs:discover` |
| Which CRTC | The CRTC the connector's current encoder already uses; otherwise the first CRTC an encoder of the connector can route to and that no earlier output took | read from source: `lib.rs:discover` |
| Which mode | The mode already set on that CRTC (`crtc_info.mode()`); if the CRTC has none, the first entry of the connector's mode list | read from source: `lib.rs:discover` |
| Which output the scene uses | `m2scene` takes output index 0 unless `--output N` is given; the scene is sized to that output's mode (`W` x `H`) | read from source: `m2scene.rs` (`options.output`, doc comment on `W` x `H`) |
| Connector order is the kernel's object-id order | | inferred (the kernel's handle order was not read) |
| The first entry of the mode list is the preferred mode | DRM core sorts the probed list with preferred modes first | inferred (`drm_mode_sort` and the probe helper were not read) |

So with one connected connector and an idle display stack, the scene runs on the mode the kernel's console already set
on that CRTC, or on the first listed mode. (inferred.)

## What decides the default mode on an HDMI connector

| Board family | Source reading | Tag |
|---|---|---|
| vc4 (BCM2711, BCM2712) | The connector's mode list comes from the sink's EDID through the DDC node (`ddc0`, `ddc1` are enabled by the Pi 4 and Pi 5 overlays and by the CM4 and Pi 4 board files) | read from source: the overlay and board `.dts` files |
| vc4 | Modes the HDMI block cannot drive are dropped: `bcm2711_hdmi0_variant` and both BCM2712 variants have `max_pixel_clock` 600 MHz, `bcm2711_hdmi1_variant` has 340 MHz, and the mode check is `vc4_hdmi_connector_clock_valid` | read from source, via [`bcm2712-hdmi-limits-source.md`](bcm2712-hdmi-limits-source.md) (same Raspberry Pi pin) |
| vc4 | The preferred mode is the one the EDID marks, normally the first detailed timing block; with no EDID the DRM core falls back to its default modes (640x480). The vc4 files read here do not set a mode of their own | inferred (EDID parsing and the no-EDID fallback are DRM core, not read; `vc4_hdmi.c` was not read for a mode override) |
| vc4 | Linux can start on the mode the firmware or the console chose: if the CRTC already has a mode, `m2scene` keeps it (see above) | read from source for `m2scene`; the firmware side inferred |
| STM32MP257F-DK HDMI | The ADV7535 bridge sits on `i2c2` with an `edid` register bank (`reg-names = "main", "edid", "cec", "packet"`), so the sink's EDID is read through the bridge | read from source: `stm32mp257f-dk.dts` (`adv7535`) |
| STM32MP257F-DK HDMI | The mode list is the EDID list filtered by the ADV7535 and DSI link limits (`adi,dsi-lanes = <4>`, one pixel clock from LTDC); the preferred mode is the EDID's | inferred (the `adv7511` driver and `dw-mipi-dsi-stm` were not read) |

## Board 1: Raspberry Pi 5 (BCM2712, vc4)

| Item | Statement | Tag |
|---|---|---|
| Enabled by | Base device tree leaves `hdmi0`, `hdmi1`, `pixelvalve0`, `pixelvalve1`, `mop`, `moplet`, `disp_intr` `disabled`; `vc4-kms-v3d-pi5-overlay.dts` sets `hdmi0`, `hdmi1`, `hvs`, `mop`, `moplet`, `pixelvalve0`, `pixelvalve1`, `disp_intr` and `vc4` to `okay`, and `vec` to `disabled` | read from source: `bcm2712-rpi-5-b.dts`, `vc4-kms-v3d-pi5-overlay.dts` |
| Expected connectors | Two HDMI connectors (`hdmi0`, `hdmi1`, named `HDMI-A-1` and `HDMI-A-2` by the vc4 driver) and two writeback connectors (`mop`, `moplet`) | inferred (names and the writeback pairing are from the vc4 driver as read earlier, not re-read) |
| DSI, DPI, VEC | `dsi0`, `dsi1`, `dpi`, `vec` are RP1 nodes, not HVS pixelvalves, so they are not vc4 CRTCs | read from source: `bcm2712-rpi-5-b.dts` (RP1 aliases), [`bcm2712-dt-source.md`](bcm2712-dt-source.md) |
| CRTCs | Four: `mop`, `moplet`, `pixelvalve0`, `pixelvalve1`; the HVS has 3 channels shared among them | read from source via [`bcm2712-dt-source.md`](bcm2712-dt-source.md) |
| CRTC behind an HDMI connector | `pixelvalve0` and `pixelvalve1` back the two HDMI ports; CRTC index 2 is `pixelvalve0`. Which pixelvalve backs `hdmi0` was not traced | inferred |
| Planes | 56 in total: 4 primaries, 4 cursors, 16 shared overlays reaching the three non-TXP CRTCs, and 32 overlays reaching the `mop` CRTC only. A pixelvalve CRTC reaches 18 planes | read from source via [`bcm2712-dt-source.md`](bcm2712-dt-source.md) (`vc4_crtc_init`, `vc4_plane_create_additional_planes`), counted as inferred there |
| Panel native mode | None. The Pi 5 has no panel in the device tree | read from source: `bcm2712-rpi-5-b.dts` |
| Default HDMI mode | EDID and the DRM preferred mode; see the HDMI table above | inferred |

## Board 2: reTerminal (CM4, BCM2711, vc4)

| Item | Statement | Tag |
|---|---|---|
| Base | `bcm2711-rpi-cm4.dts` sets `hdmi0`, `hdmi1`, `ddc0`, `ddc1`, `pixelvalve0`, `1`, `2`, `4` and `vc4` to `okay` and `vec` to `disabled`; it contains no DSI or DPI node. The Pi 4 overlay also enables `pixelvalve3`, `hvs`, `txp` and `v3d` | read from source: `bcm2711-rpi-cm4.dts`, `vc4-kms-v3d-pi4-overlay.dts` |
| DSI panel | `reTerminal-overlay.dts` (hardware string "reTerminal V1.9") sets `&dsi1` to `okay` with one port whose endpoint `dsi_out_port` faces `panel_dsi_port`. That endpoint belongs to a node `mipi_dsi@45` on `i2c1` with `compatible = "i2c_dsi,ili9881x"`, `reg = <0x45>`. It uses `dsi1`, not `dsi0` | read from source: Seeed `overlays/rpi/reTerminal-overlay.dts` |
| Panel native mode | **Not stated by the device tree.** The overlay has no `panel-timing`, `display-timings`, `hactive` or `vactive`; the timings are in Seeed's out-of-tree driver for `i2c_dsi,ili9881x`, which was not read. A 720 x 1280 portrait panel is what the overlay's name `ili9881x` suggests; the figure and the refresh rate are therefore | inferred |
| Expected connectors | `HDMI-A-1`, `HDMI-A-2`, `DSI-1` and one writeback connector (`txp`); no composite (`vec` disabled) | inferred (names from the vc4 driver as read earlier) |
| CRTCs | Six when the Pi 4 overlay is loaded (`txp`, `pixelvalve0`, `1`, `2`, `4`, `3`); five with the board file alone, since `pixelvalve3` stays `disabled` by plain merge order | read from source via [`bcm2712-dt-source.md`](bcm2712-dt-source.md) |
| CRTC behind each output | `pixelvalve2` drives encoder HDMI0 and `pixelvalve4` encoder HDMI1; `pixelvalve1` drives DSI1 (and SMI); `pixelvalve0` drives DSI0 and DPI | read from source: `vc4_crtc.c:bcm2711_pv{0,1,2,4}_data` via [`bcm2712-dt-source.md`](bcm2712-dt-source.md) |
| Planes | 60 in total: 6 primaries, 6 cursors, 16 shared overlays reaching CRTC indexes 1 to 5, and 32 overlays reaching `txp` only | read from source via [`bcm2712-dt-source.md`](bcm2712-dt-source.md) |
| Default HDMI mode | EDID and the DRM preferred mode; see the HDMI table above | inferred |
| Default DSI mode | The DSI panel has one fixed mode supplied by its driver; the console would start on it | inferred (driver not read) |

## Board 3: Raspberry Pi 4 (BCM2711, vc4)

| Item | Statement | Tag |
|---|---|---|
| Base | `bcm2711-rpi-4-b.dts` sets `hdmi0`, `hdmi1`, `ddc0`, `ddc1`, `pixelvalve0`, `1`, `2`, `4` and `vc4` to `okay` and `vec` to `disabled`; it has no DSI or DPI node and no panel | read from source: `bcm2711-rpi-4-b.dts` |
| Overlay | `vc4-kms-v3d-pi4-overlay.dts` enables `pixelvalve0` to `pixelvalve4`, `hvs`, `txp`, `v3d`, `vc4`, both HDMI nodes, and disables `vec` unless the `composite` parameter is given | read from source |
| Expected connectors | `HDMI-A-1`, `HDMI-A-2` and one writeback connector; `DSI-1` only if a DSI display is attached and its node enabled, which nothing read here does | inferred |
| CRTCs and planes | Same arithmetic as the CM4 (the SoC is the same): CRTC for HDMI0 is `pixelvalve2`, for HDMI1 `pixelvalve4`; 60 planes with the overlay loaded | read from source via [`bcm2712-dt-source.md`](bcm2712-dt-source.md); the Pi 4 board file shares the CM4's display nodes, so the transfer is inferred |
| HDMI1 clock | `bcm2711_hdmi1_variant` stops at 340 MHz, so a mode above 4k30 at 8 bpc is only available on HDMI0 | read from source via [`bcm2712-hdmi-limits-source.md`](bcm2712-hdmi-limits-source.md) |
| Panel native mode | None | read from source: `bcm2711-rpi-4-b.dts` |
| Default HDMI mode | EDID and the DRM preferred mode; see the HDMI table above | inferred |

## Board 4: STM32MP257F-DK (LTDC)

| Item | Statement | Tag |
|---|---|---|
| LTDC node | `&ltdc` is `okay` with one `port` and two endpoints: `ltdc_ep0_out` (reg 0) to `dsi_in`, and `ltdc_ep1_out` (reg 1) to `lvds_in` | read from source: `stm32mp257f-dk.dts` |
| DSI route | `&dsi` is `okay`; its `port@1` goes to the ADV7535 (`adi,adv7535`, `i2c2`, 4 DSI lanes), whose `port@1` goes to a `hdmi-connector` of type `a` (label `hdmi`) | read from source: `stm32mp257f-dk.dts` |
| LVDS route | `&lvds` is `okay`; its `port@1` goes to `panel_lvds`, `compatible = "edt,etml0700z9ndha", "panel-lvds"`, 156 x 92 mm, `data-mapping = "vesa-24"` | read from source: `stm32mp257f-dk.dts` |
| Panel timing | `clock-frequency = <54000000>`, `hactive = <1024>`, `vactive = <600>`, `hfront-porch = <150>`, `hback-porch = <150>`, `hsync-len = <21>`, `vfront-porch = <24>`, `vback-porch = <24>`, `vsync-len = <21>` | read from source: `stm32mp257f-dk.dts` (`panel-timing`) |
| Panel refresh | htotal 1345, vtotal 669, 54 MHz / (1345 x 669) is about 60.0 Hz | inferred (arithmetic on the timing above; the repository's refresh derivation page was not used) |
| Expected connectors | One `LVDS-1`-type connector for the panel and one `HDMI-A-1`-type connector for the ADV7535 route; names and which of them reports `Connected` without a sink are not stated by the files | inferred |
| CRTC | `#define NB_CRTC 1`: one CRTC; every plane has `possible_crtcs = CRTC_MASK`. Both endpoints get an encoder, each with `possible_clones = 0`, so at most one of the two routes is active at a time | read from source: `ltdc.c`; the one-active-route conclusion is inferred (DRM core clone check not read), see [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md) |
| Planes | The primary plane is created with `ltdc_plane_create(..., DRM_PLANE_TYPE_PRIMARY, 0)` and overlays for `i = 1` up to `nb_layers`; `nb_layers` is read from the `LTDC_LCR` register and one is dropped when layer 3 is secured, so the count is a hardware value, not in the source | read from source (extract): `ltdc.c` |
| LTDC compatible | `stm32mp255.dtsi` gives `st,stm32mp255-ltdc`; whether the DK's include chain reaches it was not confirmed (`stm32mp257.dtsi` returned HTTP 429) | read from source for the dtsi; the chain inferred |
| LVDS clock | For an LVDS encoder `ltdc_crtc_atomic_enable` makes the LVDS clock the parent of the pixel clock; other encoders use the LTDC clock | read from source (extract): `ltdc.c` |
| Default mode, panel route | The LVDS panel has the one mode of its `panel-timing`: 1024 x 600 | read from source (the timing); that the connector's only mode is this one is inferred (panel-lvds helper not read) |
| Default mode, HDMI route | EDID through the ADV7535, preferred mode of the sink; see the HDMI table | inferred |
| Kernel difference | These files are ST v6.18. Another page of this repository records a different kernel version on this board, so the 6.6 branch could differ (the LTDC compatible name differs there, per [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md)) | inferred, v6.6 not re-read |

## Which output a session should pick (inferred)

The KVM picture must show the same output that `m2scene` drives. `m2scene` takes the first connected connector unless
`--output N` is given (read from source, above), and the KVM captures one physical output. So the safe rule is:
**attach the KVM to the output you intend to measure, make that the only connected output if possible, and run with
`--output` unset; if a second connector is connected, set `--output` to the index of the KVM's connector.** The index
is the connector's position among the connected connectors in kernel order, which a session reads with the
connector listing before the run (that listing is the session's, not this page's).

| Board | Pick | Why | Tag |
|---|---|---|---|
| Raspberry Pi 5 | The HDMI connector the KVM is plugged into (`HDMI-A-1` or `HDMI-A-2`) | Two HDMI ports, no panel; only one carries the KVM | inferred |
| reTerminal | **Decide by what the KVM sees.** If the KVM is an HDMI capture, pick HDMI; if its picture is the integrated DSI panel, pick `DSI-1`. The measured output and the picture must be the same one | Two kinds of output exist. HDMI components bind before DSI in the vc4 driver (`component_drivers` order in `vc4_drv.c`), so a connected HDMI would likely be output 0 and the DSI panel output 1; pass `--output` to select the other one | inferred (bind order read from source, connector order not read) |
| Raspberry Pi 4 | The HDMI connector the KVM is plugged into; prefer `HDMI-A-1` (HDMI0, the 600 MHz variant) | Only HDMI exists; HDMI0 has the larger clock limit | inferred |
| STM32MP257F-DK | The route the KVM sees: the LVDS panel (1024 x 600, about 60 Hz) or the HDMI connector. Only one is active at a time, so never expect both in one picture | One CRTC, two encoders with no cloning | inferred |

When the KVM picture is of a panel with a mode other than the scene's assumed 1280 x 800, `camera-check.py --panel full`
judges the picture against the scene scaled to the mode `m2scene` reports; that is for the session to confirm.

## Not read

- `vc4_hdmi.c` for any mode override, the DRM core EDID and mode-list helpers, `drm_mode_sort`, and the `adv7511` and
  `dw-mipi-dsi-stm` drivers (so the default-mode rows above that depend on them are inferred).
- Seeed's out-of-tree driver for `i2c_dsi,ili9881x`, hence no panel mode for the reTerminal.
- `stm32mp257.dtsi`, `stm32mp25xf.dtsi`, `lvds.c`, and the ST v6.6 branch.
- `bcm2712.dtsi`, `bcm2711.dtsi` and `bcm2711-rpi-ds.dtsi` were not read again here; their content is cited from
  [`bcm2712-dt-source.md`](bcm2712-dt-source.md).
- Connector names and the kernel's connector order: no source file was read for them.

## What a session reports instead

The connector list, the active mode and the refresh of the measured output are for the session page to record
with their own date and tag. Where they differ from this page, the session page wins and this page's row is wrong.
