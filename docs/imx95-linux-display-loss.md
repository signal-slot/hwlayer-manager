# i.MX95: what Linux imx-drm and Weston do if the display is taken away

Date: 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3). Source study. **No board was
accessed and nothing was built or run.** Every finding is tagged **read from
source** (text fetched at the pin in §1 and seen) or **inferred** (reasoning
from it). **No hardware claim is made.** How the display could be handed over
is in [imx95-display-handover.md](imx95-display-handover.md) and is not
repeated here; the wider question (M7 owns the DPU/LDB route alongside or
instead of Linux) is in [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md).
Weston itself, its lease support and its plane assignment are in
[weston-imx-lease.md](weston-imx-lease.md) and
[weston-release-read.md](weston-release-read.md); the image's Weston recipe
is in [toradex-weston-recipe-source.md](toradex-weston-recipe-source.md).

**Result in one line:** with the DPU node or its power domain unavailable,
Linux has no `imx95-dpu` DRM card, and the Weston of the NXP BSP exits with
failure ("no drm device found" or a launcher error) and does not fall back to
another backend. With only the LDB/panel side unavailable, the DPU can
register a card with CRTCs and no connector, and that card is itself rejected
by Weston. Both rest on source reading (and on a few steps marked inferred).
Nothing here says how this board's image behaves.

## 1. Sources and pins

Files were read as raw text through a fetch tool that gives no line numbers.
**Line numbers for linux-imx below were hand-counted from that text: exact for
`dpu95-drv.c`, about ±2 for the others.** For Weston no line numbers are
given; functions and quoted strings are named instead.

| Id | Source | Pin | Notes |
|---|---|---|---|
| LX | NXP linux-imx, <https://github.com/nxp-imx/linux-imx> | tag `lf-6.6.52-2.2.2`, commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (resolved with `git ls-remote` on 2026-11-29; the tag object is `f9a8e33f5cde3e96a57569e9dfa70481fe688943`) | Nearest NXP tag for the board's kernel `6.6.157-7.8.0` that earlier notes use (see [imx95-display-handover.md](imx95-display-handover.md) §1). Toradex's 6.6.157 tree was **not** read. Paths below are relative to this commit. |
| WI | NXP weston-imx, <https://github.com/nxp-imx/weston-imx> | branch `weston-imx-12.0.5`, commit `a29bbd0f65e68b9beda47a94144bd9b2801c42cb` (as recorded in [weston-imx-lease.md](weston-imx-lease.md) S3) | Version `12.0.5` per its `meson.build`. This is the Weston recipe `docs/toradex-weston-recipe-source.md` §3 names for the i.MX BSP; whether the 7.8.0 image uses it is **inferred** there, not observed. |
| WU | Upstream Weston, <https://gitlab.freedesktop.org/wayland/weston> | tags `16.0.2` (`530ae6c769d2fd55ea5157542654810be81a3193`) and `12.0.5` (`3d2cd9978c68c6338e902e9369266dbe8c4766c3`), commits as in [weston-release-read.md](weston-release-read.md) | **Not read.** The host answered the 2026-11-29 fetches with a bot-protection page (GitLab raw and API URLs), and no mirror carrying those tags was found. No claim below is about upstream 16.0.2. |

## 2. Linux: the display stack that is at stake (read from source, 2026-11-29)

- The DPU driver is a plain platform driver, `.compatible = "nxp,imx95-dpu"`
  (`drivers/gpu/drm/imx/dpu95/dpu95-drv.c:220-221`). It has no component
  master, no `component_match`, no `of_platform_populate`. read from source
  (LX).
- The LVDS bridge is a separate platform driver, `.compatible =
  "fsl,imx95-ldb"` (`drivers/gpu/drm/bridge/imx/imx95-ldb.c:523`). The only
  runtime link between the two is the DPU looking the bridge up with
  `of_drm_find_bridge()` (`dpu95-kms.c:535-541`). read from source (LX).
- The display CSR and display-master CSR are clock/blk-ctrl drivers
  (`drivers/clk/imx/imx95-blk-ctrl.c`, compatibles `fsl,imx95-display-master-csr`
  and `fsl,imx95-dispmix-lvds-csr`, lines 436-445). read from source (LX).
- Clocks and power domains reach Linux through SCMI:
  `drivers/clk/clk-scmi.c` for clocks, `drivers/firmware/arm_scmi/scmi_pm_domain.c`
  for domains. read from source (LX).

## 3. Case A: display nodes disabled in the device tree

| # | Finding | Tag | Where (LX unless noted) |
|---|---|---|---|
| A1 | `of_platform_populate` creates no device for a node whose `status` is not `okay`/`ok`/absent; `of_platform_device_create_pdata()` returns NULL for it and its subtree is not populated | read from source | `drivers/of/platform.c:208-210`; `drivers/of/base.c:426-444` |
| A2 | So with the `imx95-dpu` node disabled, `dpu95_probe` never runs: no `drm_dev_register`, no `/dev/dri/card*` from this driver. Linux prints nothing about it | inferred (A1 plus the driver having no other entry) | A1; `dpu95-drv.c:68-106` |
| A3 | fw_devlink creates no dependency on a disabled supplier: `of_link_to_phandle()` returns without `fwnode_link_add()` when the supplier or an ancestor is unavailable. Consumers of that node are therefore not held waiting for it | read from source | `drivers/of/property.c`, function `of_link_to_phandle` (no line count taken) |
| A4 | With only the LDB node disabled: `dpu95_kms_init_encoder_per_crtc` does `of_device_is_available(remote)` and on false jumps to `out` with `ret` still 0. No encoder, bridge or connector is created for that CRTC, and `dpu95_kms_prepare` returns 0 | read from source | `dpu95-kms.c:531-533`, init of `ret` at `:522` |
| A5 | Consequently `drm_dev_register()` is reached with CRTCs and planes but **no connector**. No file read checks for at least one connector | read from source (the four DPU/LDB files; the rest of `dpu95-core.c` and DRM core not read) | `dpu95-drv.c:93`; `dpu95-kms.c:581-635` |
| A6 | A CRTC port **without any endpoint child** is different: `-ENODEV`, "failed to find CRTC(%pOF) port's endpoint", and DPU probe fails. A missing port gives `-ENODEV` as well ("failed to get port for stream%d") | read from source | `dpu95-kms.c:524-529`; `dpu95-crtc.c:632-636` |
| A7 | An LDB node that is enabled but has no channel enabled returns 0 from probe after `dev_dbg("no available channel")`, registering no bridge. Then the DPU finds an enabled remote with no bridge: `of_drm_find_bridge()` NULL, `-EPROBE_DEFER`, logged only through `drm_dbg_kms` | read from source (`imx95-ldb.c:438-441`, `dpu95-kms.c:535-541`); the combined effect is inferred | `imx95-ldb.c:438-441`; `dpu95-kms.c:535-541` |
| A8 | Probe deferral is silent at default log levels (`call_driver_probe` uses `dev_dbg` for `-EPROBE_DEFER`). After the deferred-probe timeout (default 10 s with modules enabled, 0 without) pending devices are listed with `dev_info("deferred probe pending")`. In case A7 the DPU stays deferred indefinitely | read from source (`drivers/base/dd.c:251-255`, `:296-312`, `:584-587`); "indefinitely" inferred |

## 4. Case B: power or clock denied at probe

How a denial reaches a driver, read from source (LX):

| # | Finding | Where |
|---|---|---|
| B1 | SCMI status `SCMI_ERR_ACCESS` (-3, "permission denied") maps to `-EACCES`; `SCMI_ERR_ENTRY` (-4, not found) to `-ENOENT`; unknown status to `-EIO` | `drivers/firmware/arm_scmi/common.h:34-70` |
| B2 | Power domain: `scmi_pd_power()` returns the errno of `state_set()` unchanged from `genpd.power_on`/`power_off`. No retry, no "assume on" fallback | `scmi_pm_domain.c:25-53` |
| B3 | A domain whose `state_get()` fails at probe is skipped with `dev_warn("failed to get state for domain %d")`; the genpd provider is still registered. The driver does not query whether `state_set` is permitted, so a denial of switching shows up at the first `power_on`, not at registration | `scmi_pm_domain.c:87-121` |
| B4 | Clock rate: when the SM advertises permissions and `CLOCK_RATE_CONTROL_ALLOWED` is clear, `scmi_clock_rate_set()` returns `-EACCES` locally; otherwise the SM's errno is returned | `arm_scmi/clock.c:536-538`; `clk-scmi.c:74-80` |
| B5 | Clock enable/disable: with permissions advertised and `CLOCK_STATE_CONTROL_ALLOWED` clear, `scmi_clock_enable()`/`disable()` return **0 without sending anything**. Without the permission attribute the SM's errno is returned through `.prepare` | `arm_scmi/clock.c:714-716`, `:728-730`; `clk-scmi.c:119-124`, `:188-198` |
| B6 | A clock whose attributes query fails has no name; `info_get` returns NULL and the clock is not registered (`hws[idx]` stays NULL). A consumer's `clk_get` for it then fails | `clock.c:855-856`; `clk-scmi.c:292-297` |
| B7 | `clk-scmi.c` `determine_rate` always returns 0, so the SM, not Linux, decides rates | `clk-scmi.c:110-117` |

What the display drivers do with that:

| # | Finding | Tag | Where |
|---|---|---|---|
| B8 | DPU probe: `pm_runtime_enable` (`dpu95-drv.c:87`), then `dpu95_load`. The device is runtime-resumed once in `dpu95_crtc_init` via `pm_runtime_resume_and_get()`; failure prints "failed to get device RPM: %d" and returns the error, so **DPU probe fails** and `drm_dev_register` is not reached. The probe error is returned as is, with no message from `drv.c`; the driver core prints "probe of … failed with error %d" for non-defer errors | read from source | `dpu95-crtc.c:155-167`, `:699-701`; `dpu95-drv.c:89-91`; `dd.c:593-597` |
| B9 | Runtime resume enables `clk_axi`, `clk_apb`, `clk_ocram` with `clk_prepare_enable`. The file does not show the return handling in full | read from source (the clock names and calls); handling of their failure **not read** | `dpu95-drv.c:141-188` |
| B10 | So a denied power-domain switch (B2) or a denied/failed clock enable on the prepare path (B5, no permission attribute) makes the DPU probe fail with an errno such as `-EACCES`; the board has no DRM card from this driver. A clock enable silently reported as success (B5, permission attribute) would **not** fail probe, and the failure would move to the hardware access | inferred (B2, B5, B8) | — |
| B11 | LDB probe: four required clocks `ldb_ch0/1`, `ldb_di0/1` through `devm_clk_get` with `dev_err_probe` (quiet on defer); a missing PHY (`lvds_phy`) likewise. A failure returns the error, no bridge is registered, so the DPU defers as in A7 | read from source | `imx95-ldb.c:407-422`, `:369-390` |
| B12 | LDB **after** probe is lenient: `clk_set_rate` result ignored (`:94`), `clk_prepare_enable` in `atomic_enable` unchecked (`:145-149`), `phy_init`/`phy_power_on` failures only logged (`:89-91`, `:167-180`). A denial at modeset time therefore does not fail the commit by that path | read from source (the unchecked calls); the user-visible effect is inferred | `imx95-ldb.c` |
| B13 | blk-ctrl (display CSR): `clk_prepare_enable(bc->clk_apb)` failure returns an error from probe ("failed to enable apb clock") and no clock provider is registered; its consumers (the DPU/LDB clocks that come from the CSR) then defer or fail | read from source (probe path `imx95-blk-ctrl.c:293-302`); consumer effect inferred | `drivers/clk/imx/imx95-blk-ctrl.c:293-302` |
| B14 | The core does `pm_runtime_get_sync(dev->parent)` before probing a child and ignores the result, so a denied parent domain does not by itself stop the child's probe | read from source | `drivers/base/dd.c:793-794` |
| B15 | A denial that happens **below SCMI**, for example a bus access the processor domain controller (TRDC) blocks on a DPU or CSR register, is not an SCMI errno. What the kernel does then (abort, hang) was **not read** here. [imx95-display-handover.md](imx95-display-handover.md) covers who may touch what | not read | — |

## 5. Case C: the device is removed at runtime

| # | Finding | Tag | Where |
|---|---|---|---|
| C1 | Unbinding `imx95-dpu` runs `dpu95_remove`: `drm_dev_unregister`, `drm_atomic_helper_shutdown`, `dpu95_unload`, `pm_runtime_disable`. No `drm_dev_unplug`, `drm_dev_enter` or `drm_dev_exit` in the four DPU/LDB files read (other `dpu95-*.c` files not grepped). There is no `.shutdown` callback | read from source | `dpu95-drv.c:108-119`, `:226-234` |
| C2 | `drm_atomic_helper_shutdown` disables all CRTCs, so the panel pipeline is switched off through the normal atomic path while the hardware is still reachable | inferred (helper semantics are DRM core, not read at this pin) | C1 |
| C3 | Unbinding `imx95-ldb` calls `ldb_remove_bridge_helper` and `pm_runtime_disable`. It does not notify the DPU. If the "no available channel" probe path (A7) was taken, `platform_set_drvdata` was never called; the remove path's handling of that was not checked | read from source (`imx95-ldb.c:489-499`, `:438-441`, `:481`); the NULL-drvdata concern is inferred and unverified | — |
| C4 | Removal of a component later tears the master down: `component_del` calls `take_down_aggregate_device`. Not applicable to these two drivers, which do not use the component framework | read from source | `drivers/base/component.c:802-823`, `:278-285` |
| C5 | Power or clock taken away **under** a bound driver: genpd `power_off`/`power_on` and clock calls return the errors of B1-B5. `dpu95_runtime_resume` is the place that would see them; its error handling was not read in full (B9) | inferred | — |

## 6. Weston (weston-imx 12.0.5; read from source, 2026-11-29)

| # | Finding | Tag | Where (WI) |
|---|---|---|---|
| W1 | Device search: `find_primary_gpu()` enumerates udev subsystem `drm`, sysname `card[0-9]*` (render nodes excluded), filters on the seat (`ID_SEAT`, default `seat0`, overridable by `XDG_SEAT` and `--seat`), prefers the PCI `boot_vga` device and otherwise takes the first KMS-capable card | read from source | `libweston/backend-drm/drm.c`, `find_primary_gpu` |
| W2 | A card counts as KMS only if `drmModeGetResources` reports `count_crtcs > 0`, `count_connectors > 0` and `count_encoders > 0`. The count is of connectors that exist, not of connected ones | read from source | `drm.c`, `drm_device_is_kms` |
| W3 | No such device: `weston_log("no drm device found\n")`, `drm_backend_create` unwinds and returns NULL, `weston_backend_init` returns -1 | read from source | `drm.c`, `drm_backend_create`, `weston_backend_init` |
| W4 | `wet_main`: a failed `load_backend` logs `"fatal: failed to create compositor backend"`, `goto out`, exit status `EXIT_FAILURE`. There is **no fallback** to another backend: the backend comes from `-B`, then `[core] backend`, then `weston_choose_default_backend()` (wayland if `WAYLAND_DISPLAY`/`WAYLAND_SOCKET`, x11 if `DISPLAY`, else the native default) | read from source | `compositor/main.c`, `wet_main`, `weston_choose_default_backend` |
| W5 | Launcher: `weston_launcher_connect` NULL logs "fatal: your system should either provide the logind D-Bus API, or use seatd." and backend creation fails the same way. The NXP tree retries `TakeDevice` / `seat_open_device` up to 10 times with `sleep(1)` before giving up | read from source | `drm.c`; `libweston/launcher-logind.c`, `launcher-libseat.c` |
| W6 | A KMS card with connectors, none connected: heads are created and logged "connector %d is disconnected"; `wet_main` has no zero-output check and no `require-outputs` option exists in this tree, so Weston **starts with no outputs**. `[core] require-input` (default true) and `--continue-without-input` concern input, not outputs | read from source | `drm.c`, `drm_backend_discover_connectors`; `main.c`, `drm_heads_changed` |
| W7 | Hotplug: `udev_drm_event` calls `drm_backend_update_connectors` when the `HOTPLUG` property is set for the primary or an additional device; new connectors get heads and, if connected, outputs are enabled. Heads of vanished connectors are destroyed ("head '%s' (connector %d) disappeared") | read from source | `drm.c`, `udev_drm_event`, `drm_backend_update_connectors` |
| W8 | The udev handler never reads the event's action. A `remove` of the card is **not** handled and the DRM fd is not closed by it | read from source | `drm.c`, `udev_drm_event` |
| W9 | Session pause/resume (logind `PauseDevice`/`ResumeDevice`, libseat) sets `session_active` and runs `session_notify` ("deactivating session" / "activating session"). Only the logind path calls `drm_device_changed`, and not for a "gone" pause | read from source | `drm.c`, `session_notify`, `drm_device_changed`; `launcher-logind.c` |
| W10 | Failed commit: `drm_pending_state_apply_atomic` logs "atomic: couldn't commit new state: %s" and returns the error without assigning state. `drm_output_start_repaint_loop` logs "applying repaint-start state failed" and returns the error only for `-EACCES`/`-EBUSY`, otherwise finishes the frame; `drm_repaint_flush` logs "repaint-flush failed" and likewise returns only those two. No retry and no exit in these functions. What `libweston` core does with the returned error was not read | read from source | `drm.c`, `kms.c` |
| W11 | The only exit-on-hang path is `pageflip_timeout`: "Pageflip timeout reached on output %s, your driver is probably buggy!  Exiting." then `weston_compositor_exit_with_code(EXIT_FAILURE)`. The timer exists only if `[core] pageflip-timeout` is non-zero (default 0) and is armed on the legacy path; it was not seen armed on the atomic path | read from source | `drm.c`, `pageflip_timeout`, `drm_output_enable`, `drm_output_apply_state_legacy` |
| W12 | NXP-specific code in the DRM backend (g2d renderer, shell size clamp, a silent `drmSetMaster` before atomic commit if magic auth fails) does not change device selection or the failure paths above | read from source | `drm.c`, `kms.c` |

## 7. What follows for each case (inferred, 2026-11-29)

| Case | Linux (from §3-§5) | Weston 12.0.5 (from §6) | Starts, fails or falls back |
|---|---|---|---|
| DPU node disabled in DT | no `imx95-dpu` card (A2) | `find_primary_gpu` finds no card, "no drm device found" (W3) | **fails**, exit failure, no fallback (W4) |
| LDB (or panel) node disabled, DPU enabled | DPU registers a card with CRTCs and no connector (A4, A5) | the card has `count_connectors == 0`, so `drm_device_is_kms` rejects it (W2); result as above | **fails** (inferred; assumes no other KMS card) |
| LDB enabled, no channel enabled | DPU defers, no card, only a debug message and a later "deferred probe pending" (A7, A8) | as in the first row | **fails** |
| Power domain or clock denied at DPU probe | DPU probe fails with an errno, no card (B8, B10) | as in the first row | **fails** |
| Denied at LDB probe | no bridge, DPU defers (B11) | as in the first row | **fails** |
| Denied only at modeset (LDB, B12) | probe succeeds, card exists | Weston starts; the effect of the missing clock or PHY is unknown without hardware | **starts**; display behaviour **not established** |
| Card present, connector reports disconnected | card with a connector | starts with no output (W6); the output appears on hotplug (W7) | **starts**, empty |
| DPU unbound at runtime | `drm_dev_unregister`, atomic shutdown (C1, C2) | no udev `remove` handling (W8); later commits fail, logged, Weston keeps running unless `pageflip-timeout` is set and armed (W10, W11) | **neither exits nor recovers** by itself (inferred; core's reaction to the returned errors not read) |

Take-away for the "alongside or instead of Linux" question (inferred): with
this driver and this Weston, **Linux does not run in a degraded mode with the
display route taken away**. The route is either present for the DPU driver and
its LDB bridge, or the compositor stops. "Alongside" therefore needs Linux to
be configured not to start a Weston on that route at all (the DT side is the
subject of the handover notes), not a Weston that tolerates losing it. A
second DRM card on the same board, or another backend selected in
`weston.ini`, would be a configuration change, not a fallback the source
provides.

## 8. Not covered

- Upstream Weston 16.0.2 and 12.0.5 (WU): not readable from the worker (§1).
- Toradex's 6.6.157 kernel tree and Toradex's devicetree and `weston.ini`; the image's Weston version was not observed.
- DRM core and `drm_atomic_helper_shutdown` semantics; `dpu95-core.c` (clock getting, IRQ mapping) and `imx-ldb-helper.c`.
- How a bus-level denial (TRDC) appears in the kernel (B15).
- Any hardware behaviour. A run on the board would have to be read-only per [imx95-board.md](imx95-board.md).
