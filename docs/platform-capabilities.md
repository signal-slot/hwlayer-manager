# Platform capabilities

Status of what is known about each target, and how it was learned. Board records exist for the i.MX95 (section "i.MX95, Linux, observed on the Verdin iMX95", captured 2026-11-28), the Raspberry Pi 5 and CM4 (BCM2712, BCM2711), the STM32MP257F-DK, the Armadillo-X2 (i.MX8M Plus) and the NanoPC-T6 (RK3588), each in its own section with its dates. The TI AM62P has no board record: its section is desk research only. vkms is a software model. Rows are tagged:

- **observed**: read from a real board with the repository's `probe` (date and kernel given per section). This is the KMS view the kernel exposes; it says nothing about what a commit accepts.
- **vkms**: observed by running the backend against the kernel's virtual driver.
- **source**: read from driver or tool source. Not run.
- **inferred**: a conclusion drawn from the source, not stated by it.
- **not measured**: a value or behaviour that no merged record measured. It is stated so that a gap is not read as a finding; the cell may say what the sources predict, with its own tag.

Desk research was done on 2026-11-19 by reading the sources listed at the end. Key points of the i.MX95 driver (CRTC count, overlay `possible_crtcs`, zpos/alpha/blend properties, upscale-only, linear modifier) were spot-checked against the fetched files; the rest is as reported by that reading and has not been re-checked line by line. For the i.MX95 topology, the observed section below now takes precedence over the source rows; the source rows that a probe cannot see (fetch units, scalers, limits checked in `atomic_check`) are still unmeasured.

## i.MX95, Linux, observed on the Verdin iMX95

Captured 2026-11-28 with `probe --raw /dev/dri/card0` (cross-built with `scripts/cross-aarch64.sh -p composition-drm --example probe`, run from `/tmp`, removed afterwards). Raw output: [`imx95-probe-2026-11-28.txt`](imx95-probe-2026-11-28.txt).

- Board: Toradex Verdin iMX95 (`/proc/device-tree/model`: "Toradex Verdin iMX95 WB on Verdin Development Board"; the carrier in use is a Mallow), SoC i.MX95 revision 2.0 (`/sys/devices/soc0`). Panel: Toradex Capacitive Touch Display 10.1" LVDS on X12.
- BSP: Toradex Reference Multimedia Image 7.8.0 (`/etc/os-release`: "TDX Wayland with XWayland", `7.8.0+build.17 (scarthgap)`). Kernel: `6.6.157-7.8.0`. Driver: `imx95-dpu` 1.0.0 (20230213).
- Display client: Weston (`weston.service`) was running and holding `/dev/dri/card0` during the capture. It was not stopped (the probe needs no DRM master) and was still active with the same PID afterwards. Property values marked "Weston state" are what Weston had programmed, not driver defaults.

| Item | Finding | Basis |
| --- | --- | --- |
| Device | `/dev/dri/card0` (+ `renderD128`), one DRM device, driver `imx95-dpu` | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Client caps | Universal planes and atomic accepted | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Driver caps | `ADDFB2_MODIFIERS` 1, `DUMB_BUFFER` 1, `DUMB_PREFER_SHADOW` 0, cursor 64x64, `ASYNC_PAGE_FLIP` 0; `ATOMIC_ASYNC_PAGE_FLIP` not known to this kernel (`EINVAL`) | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Resources | 2 CRTCs (39, 50), 1 encoder (40), 1 connector (41) | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Connector | 41, type LVDS (`card0-LVDS-1`), connected, encoder 40 → CRTC 39 only. Properties: EDID, DPMS, link-status, non-desktop, TILE, CRTC_ID | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Mode | One mode, 1280x800 @ 59.993 Hz; CRTC 39 active with it (Weston state). CRTC 50 inactive, no connector can reach it on this board | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| CRTC properties | ACTIVE, MODE_ID, OUT_FENCE_PTR, VRR_ENABLED. No GAMMA_LUT, CTM or DEGAMMA_LUT | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Planes | 7: primary 31 (CRTC 39 only), primary 42 (CRTC 50 only), overlays 51, 59, 67, 75, 83 (both CRTCs, `possible_crtcs` 0b11). No cursor plane, although the cursor-size cap reports 64x64 | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Usable on the LVDS output | Primary 31 + 5 overlays = 6 planes on CRTC 39 | observed 2026-11-28, kernel 6.6.157-7.8.0 (that all six can be active at once is source, not tested) |
| Weston's use | Only primary 31 attached (FB 97, full screen 1280x800). All overlays unattached | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Formats / IN_FORMATS | Every plane: AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 YUYV UYVY NV12 NV21 (13), each with modifier 0x0 (linear) only. IN_FORMATS blob 104 bytes per plane | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| zpos | Mutable range 0..5 on every plane (not immutable). Values: overlays 1, primary 42 0 (match the source defaults); primary 31 is 5 (Weston state) | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Plane alpha | `alpha` mutable 0..65535 on every plane, value 65535 | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Blend modes | `pixel blend mode` enum None=2, Pre-multiplied=0, Coverage=1 on every plane, value Pre-multiplied | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Rotation | No `rotation` property on any plane | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Scaling-related | `SCALING_FILTER` enum Default, Nearest Neighbor on every plane. No property states scaling limits; the probe reports "scaling not claimed" | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Color properties | `COLOR_ENCODING` BT.601 / BT.709 (value BT.709), `COLOR_RANGE` limited / full (value limited) on every plane | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Fences | `IN_FENCE_FD` on every plane, `OUT_FENCE_PTR` on both CRTCs | observed 2026-11-28, kernel 6.6.157-7.8.0 |
| Upscale only, one shared HScaler/VScaler, 2048 scaled source limit, fetch-unit pool, off-screen reject, BT.709 full-range reject | Not visible as properties | source (see below and `imx95-dpu-source-6.6.md`); to be tested by `TEST_ONLY` |
| Vertical scaling on this SoC | Revision 2.0 is not rev 1.x, so by the 6.6 reading the driver uses VScaler4 (`use_vs4 = true`) | inferred from the observed revision and the source reading |

Compared with the source rows below: CRTC count, plane count and types, `possible_crtcs`, formats, linear-only modifiers, zpos range and defaults, alpha, the three blend modes and the absence of rotation all match. New against the 6.18 reading: the `COLOR_ENCODING`/`COLOR_RANGE` and `SCALING_FILTER` properties (the 6.6 reading lists them). Board-specific: one LVDS connector, wired to CRTC 39 only; the second CRTC and primary 42 are unusable here, but the overlays are still shared with CRTC 50, so a default drm-lease-manager lease of the LVDS connector would contain primary 31 only (inferred from the lease-manager rows below).

## i.MX95, Linux (NXP vendor kernel), read from source

Tree: `nxp-imx/linux-imx`, branch `lf-6.18.y`, commit `6e694eda40aa`. Driver: `drivers/gpu/drm/imx/dpu95/` (`imx95-dpu`). Other branches were not read.

| Item | Finding | Basis |
| --- | --- | --- |
| CRTCs | 2 (display stream 0 and 1), one encoder and bridge connector each | source |
| Planes | 7: 2 primary (one per CRTC), 5 overlay, no cursor | source |
| Plane → CRTC | Primary: its own CRTC only. Overlays: both CRTCs | source (primary mask is inferred from DRM core behaviour) |
| Hardware behind planes | 6 fetch units (2 FetchLayer, 4 FetchYUV) and 6 LayerBlends, allocated per commit. At most 6 planes active across both CRTCs | source |
| Formats | Same list on every plane: ARGB/XRGB/ABGR/XBGR/RGBA/RGBX/BGRA/BGRX8888, RGB565, YUYV, UYVY, NV12, NV21 | source |
| Modifiers | Linear only | source |
| YUV | Needs a FetchYUV unit (4 exist). BT.709 full range is rejected | source |
| Scaling | Upscale only. One horizontal and one vertical scaler shared by all planes on both CRTCs. A scaled plane needs a FetchYUV unit | source |
| Source size | Up to 8192 unscaled, 2048 scaled | source |
| Plane alpha | Yes | source |
| Blend modes | None, Pre-multiplied, Coverage. The bottom plane (normalized zpos 0) is forced opaque | source |
| zpos | Mutable, 0..5 | source |
| Rotation | No property | source |
| Off-screen destination | Rejected, no clipping | source |
| Active CRTC with no plane | Rejected. The primary need not be full-screen | source |
| Cross-CRTC migration | A fetch unit, scaler or LayerBlend freed on one CRTC cannot be taken by the other in the same commit | source |
| Bandwidth check | None found | source |
| Clocks and power | From SCMI (System Manager) | source |

### Consequences for this project

- **M1 must use the vendor kernel.** The i.MX95 DPU is not in mainline (checked at v7.4-rc3). The upstream series extends the `dc` driver, was still unmerged with an open structural disagreement in June 2026, and mainline `dc` planes are XRGB8888, primary only. An upstream-based BSP would expose no overlays. (The last point is inferred; not all patches of the series were read.)
- **Two hardware planes on one output look achievable**: a primary plus up to 5 overlays, with mutable zpos, plane alpha and all three blend modes. The backend already handles a mutable `zpos` range.
- **The fetch-unit pool and the shared scalers are modelled** as resource groups keyed on layer traits (YUV, scaled per axis), in `DriverProfile::Imx95Dpu` of `composition-drm`. The profile is opt-in. It was checked on 2026-11-28 (`profile-check`) against the board capture above and against the 6.6.157-7.8.0 driver source (`imx95-dpu-source-6.6.md`, kernel commit `64f85d65c112`). Result: the topology it assumes (six planes per output, mutable zpos, alpha, three blend modes, linear only, no rotation, no cursor plane on this board) is **observed**; the resource groups (6 fetch units, 4 of them FetchYUV for YCbCr/scaled, one HScaler, one VScaler, upscale only up to 2048x) are **source** for 6.6 as for 6.18 and are still **not measured**, because KMS does not show them. The vertical scaler being present is **inferred** (revision 2.0 is not 1.x). Do not use the profile unchanged on a revision 1.x part, where vertical scaling is refused.
- **Differences found and what was done:** (1) `max_source` 8192 is the limit of an unscaled layer only; scaled layers are limited to 2048 per axis in the 6.6 source (as in the 6.18 reading). One `max_source` cannot express both, so the profile keeps 8192 and the 2048 scaled limit is **not modelled** (the doc comment now says so; `TEST_ONLY` refuses it). (2) The doc comment cited only 6.18 and "unmeasured"; it now tags every constraint observed / source (commit) / inferred. (3) No profile value changed otherwise: the other constants match both sources.
- **Not modelled:** the 2048-pixel source limit for scaled planes, the even-coordinate rule for subsampled formats, the bottom plane being forced opaque (alpha and blend mode ignored at normalized zpos 0, source), BT.709 full range on YCbCr, and units taken by the other display stream (none is usable on this board, which has one connector). `TEST_ONLY` covers these.
- **Two engines on the two CRTCs are not independent.** They draw from the same fetch units and scalers, so one lessee can make the other's commit fail (inferred).
- **The driver rejects partly off-screen destinations, so clipping has to happen before it.** The planner does that and hands the backend rectangles that lie on the output.

## i.MX95, Zephyr

See [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md): ownership model, how the M7 is loaded, the display path and the blockers.

## AGL drm-lease-manager

Tree: AGL gerrit `src/drm-lease-manager`, `master` at `68c48758c46d`.

| Item | Finding | Basis |
| --- | --- | --- |
| Default lease | One per connector: the connector, one CRTC, and every plane usable only with that CRTC. No filtering by plane type | source |
| Planes shared between CRTCs | Left out unless listed in the configuration | source |
| Configuration | TOML, default `/etc/drm-lease-manager.toml`: per connector `planes = [id, ...]`. Present from the marlin release | source |
| Universal planes | Since June 2024 (ricefish onward) the manager only enumerates overlays unless started with `-u`; primary and cursor are then added by the kernel implicitly | source; the implicit add is inferred |
| Bad configuration | A parse error silently falls back to the default leases | source (configuration guide) |
| Option parsing | On ricefish and later `-c` appears to take no argument and `-u` to require one; use `--config <path>` | inferred from `main.c`, not tested |
| Client API | `dlm_get_lease(name)`, `dlm_lease_fd()`, `dlm_release_lease()` | source |
| Revocation | On client release or disconnect, and with `-t` when another client asks for the same lease. Calls then fail with `ENOENT` | source (README) |

### Consequences for this project

- On i.MX95 the overlays are shared between both CRTCs, so **a default lease would contain the primary only**. The overlays must be listed by plane ID in the TOML file. Plane IDs are board- and driver-specific.
- Because a broken configuration falls back silently, check the lease at runtime. `DrmBackend` reports exactly the planes the lease fd exposes, so the `probe` example run on a lease fd shows it.
- `ENOENT` after revocation is what the backend already maps to `DeviceLost`.

## vkms (kernel 7.2, virtual)

Observed with `probe` and the tests in `crates/composition-drm/tests/vkms.rs`.

| Item | Finding |
| --- | --- |
| Topology | 1 CRTC, 1024x768. 1 primary, 8 overlays, 1 cursor (with `enable_overlay=1 enable_cursor=1`) |
| Properties | No `zpos`, `alpha` or `pixel blend mode` property. Stacking follows plane order; blending is premultiplied |
| Formats | More than 32 per plane; the report is truncated at `MAX_FORMATS` |
| Lease | A lease with the primary and one overlay composes two planes; planes outside the lease are invisible; revocation is reported |

vkms is a software model. It validates the backend's use of the KMS API and the lifecycle, and says nothing about any SoC.

## TI AM62P (DSS, Toradex Verdin AM62P)

Written 2026-11-30 from the merged AM62P studies of 2026-11-28; rechecked 2026-12-03 against the studies merged since, and a row that takes a later study (`LIMITS`, `TRACE`, `RELOAD`) names it. **No AM62P board run is merged: nothing in this section was measured.** Every row says what a file says (`read from source`) or what the author concludes from it (`inferred`). A value or behaviour that only a board run would show says `not measured`; its cell gives what the sources predict, with its own tag. The existing implementation in `signal-slot/slint-zephyr-yakogl-mixed-criticality-ui` is the reference for the firmware side. Nothing here counts as progress on M1, M2 or M3: these are portability rows (see `docs/sow-traceability.md`).

Tags in this section: **read from source** (driver, device-tree, binding or vendor page, at the commit or page the study pins; not run), **inferred**, **not measured**. The tags `observed` and `vkms` are not used: nothing was run.

Source studies (all in this repository): `DSS` = [am62p-dss-source.md](am62p-dss-source.md), `GO` = [am62p-dss-gobit-source.md](am62p-dss-gobit-source.md), `SHARE` = [am62p-dss-sharing-source.md](am62p-dss-sharing-source.md), `DT` = [am62p-dt-source.md](am62p-dt-source.md), `RPROC` = [am62p-r5f-remoteproc-source.md](am62p-r5f-remoteproc-source.md), `ZEPH` = [am62p-zephyr-upstream-source.md](am62p-zephyr-upstream-source.md), `TORIZON` = [am62p-torizon-boot-source.md](am62p-torizon-boot-source.md), `TP` = [twoplane-backend.md](twoplane-backend.md), `PLAN` = [m3-am62p-test-plan.md](m3-am62p-test-plan.md). Later studies: `LIMITS` = [am62p-dss-limits-source.md](am62p-dss-limits-source.md) (recheck of 2026-11-30), `IRQ` = [am62p-dss-irq-source.md](am62p-dss-irq-source.md) (2026-11-29), `TRACE` = [am62p-r5f-trace-buffer-source.md](am62p-r5f-trace-buffer-source.md) (2026-11-29), `RELOAD` = [am62p-r5f-reload-source.md](am62p-r5f-reload-source.md) (2026-12-03).

Caveats that apply to the rows:

1. The kernel read is not necessarily the kernel on the board. `DSS` and `DT` read the Toradex tree; which kernel the board runs was not available (that it is the recipe state named below is inferred).
2. The studies read different trees. `DSS` and `DT` read Toradex `toradex_ti-linux-6.6.y` at `9764efd3fe8e` (commit of 2026-11-23, read 2026-11-28). `RPROC` read TI `ti-linux-6.6.y` at `a7758da1` and **not** the Toradex tree; `RELOAD` read the Toradex remoteproc driver later, at the branch tip `8915e8e087dd` (2026-12-03), which is not the commit `DSS` and `DT` pin. `SHARE` read TI `ti-linux-6.12.y` (branch name only, no commit SHA was shown) and the SDK 9.1 binding, not the Toradex tree. `GO` read mainline Linux `v6.12` `tidss` and TI pages. A row names its study, so it says which tree it rests on.
3. The AM62P TRM was not reached by `GO`; its register statements rest on the TI AM67 TRM (a sibling device, via search snippets), on Linux and on the AM62P errata. Rows from `GO` say so.
4. [am62p-imx95-matrix.md](am62p-imx95-matrix.md) was first written before these studies. A pass of 2026-11-29 filled most of its AM62P Linux-side cells from `DSS`, but its display-controller cell still says the Linux DRM driver is "not recorded" and quotes this file's former placeholder paragraph, and its plane-count, format-list and blend-mode cells still say "not recorded". Those four cells are stale. It is not edited here.

### TI AM62P, Linux (Toradex BSP kernel), read from source

Tree: `git://git.toradex.com/linux-toradex.git`, branch `toradex_ti-linux-6.6.y`, commit `9764efd3fe8e5f3fa04045919296c102acd7517e` (`Merge tag 'v6.6.163'`, 2026-11-23; read 2026-11-28), `drivers/gpu/drm/tidss/`, compared with mainline `v6.12` (`adc218676eef25575469234709c2d87185ca223a`), which has no AM62P support in tidss. That the board's BSP is this recipe state (`meta-toradex-ti` `fe6bdf3e93d7`) is inferred; `uname -r` on the board against `6.6.163` is not measured.

| Item | Finding | Source doc | Tag |
| --- | --- | --- | --- |
| Driver, compatibles | `tidss`; `ti,am62p51-dss` (DSS0) and `ti,am62p52-dss` (DSS1). Mainline `v6.12` has neither | `DSS` | read from source |
| DSS instances | 2 in the SoC dtsi (`dss0` at `0x30200000`, `dss1` at `0x30220000`), both `disabled` there | `DSS`, `DT` | read from source |
| Video ports | 2 per instance (`vp1`, `vp2`). DSS0: vp1 feeds the OLDI TX block, vp2 is parallel DPI. DSS1: both internal. Max pixel clock 165 MHz (DPI), 300 MHz (internal) | `DSS` | read from source; what the DSS1 internal ports connect to is inferred (`DSS` did not read the DSI node's port wiring; `DT` shows DSI overlays on `dss1` VP2) |
| Planes | 2 per instance: `vid` (full VID) and `vidl1` (VIDL, lite). With one connected output the first-created plane is the primary and it is the lite plane (`vid_order = {1, 0}`); the full VID plane is the overlay. With two connected outputs both are primaries and no overlay exists | `DSS` | read from source (order and counts); roles inferred from the DRM core |
| Plane count on the board | The plane list, types, `zpos` ranges and `IN_FORMATS` the running kernel exposes | `DSS` ("to confirm") | not measured; expected 2 per active instance (inferred) |
| CRTCs | One per video port with a panel or bridge on its OF graph port, so 0 to 2 per instance depending on the device tree | `DSS` | read from source |
| Plane to CRTC | Every plane has `possible_crtcs` for all CRTCs, primaries included | `DSS` | read from source |
| Formats | One list on every plane, 29 (`DSS` lists 29 names and states 28; `LIMITS` re-read the table at the pinned commit on 2026-11-30 and settles the count at 29): ARGB/ABGR/RGBA/BGRA/XRGB/XBGR/RGBX/BGRX 8888 variants, 4444 and 1555 variants, 2101010 variants, RGB565, BGR565, RGB888, BGR888, YUYV, UYVY, NV12. Not reduced for the lite plane. Whether the VIDL hardware renders YUV is not stated | `DSS`, `LIMITS` | read from source; lite-plane YUV inferred |
| Modifiers | None advertised (modifiers argument NULL), so linear only | `DSS` | read from source; `IN_FORMATS` content inferred |
| Scaling, which plane | Only the full `vid` plane scales. A lite plane with source size different from destination size gets `-EINVAL` | `DSS` | read from source |
| Scaling limits (`vid`) | Up 16x per axis; down 4x (5-tap) or 2x (3-tap) with horizontal decimation up to `xinc_max` 32, so refused beyond 128x horizontally (5-tap); no such cap was seen for the vertical axis in the code read. 5-tap input width up to 1280 (RGB) or 2560 (YUV), 3-tap up to 2560 or 4096. YUV input counts as scaled on x (NV12 also on y). The AM625 table has the same numbers; mainline has no AM62P table | `DSS` | read from source |
| Scaling, on the board | What `TEST_ONLY` answers for a scaled lite plane (the row above predicts `-EINVAL`). A scaled `vid` plane on the panel is in no study's list | `DSS` ("to confirm") | not measured |
| DRM-level plane check | No DRM scale limit (min 0, max `INT_MAX`); partly off-screen planes are clipped; source x, y and width must be multiples of the chroma subsampling. No pitch or address alignment check in the files read | `DSS` | read from source; clipping meaning inferred |
| Global alpha | `alpha` property, written as 8 bits (`alpha >> 8`) | `DSS` | read from source; default value inferred |
| Blend modes | Pre-multiplied and Coverage only; **`None` is not offered**. Pre-multiplied sets `DISPC_VID_ATTRIBUTES` bit 28, every other mode clears it | `DSS` | read from source; default mode, and XRGB8888 under Coverage, inferred |
| Blend modes, on the board | Which blend the panel shows for the safety plane (ARGB8888) | `DSS`, `TP`, `PLAN` | not measured |
| zpos | Mutable, range 0..1 (two planes); initial value is the creation index, so the lite plane starts at 0. `normalize_zpos` is on; the CRTC walks overlay layers in normalized zpos order | `DSS` | read from source; initial-value rule inferred |
| Plane position | Written to the overlay manager (`DISPC_OVR_ATTRIBUTES(layer)`: x bits 17:6, y bits 30:19), not to the plane | `DSS` | read from source (Toradex tree) |
| Rotation | No rotation property in tidss | `DSS` | read from source (absence by `git grep`, Toradex tree) |
| Colour properties | `COLOR_ENCODING` BT.601 (default) and BT.709, `COLOR_RANGE` full (default) and limited, on every plane; a YUV format needs a matching CSC entry | `DSS` | read from source |
| Primary plane required | tidss has no rule; a CRTC with no visible primary is not refused by the driver. DRM core and userspace conventions were not read | `DSS` | read from source; overlay-only commit inferred, to confirm by `TEST_ONLY` (not measured) |
| Mode limits | `hdisplay`/`vdisplay` at most 4096, interlace refused, odd `hdisplay` refused, pixel clock by bus type; `mode_config` max 8096x8096 | `DSS` | read from source |
| Bandwidth check | Only if the DT node has `max-memory-bandwidth` (4 bytes per pixel assumed). Not seen in the Verdin files; no DSS node is enabled there | `DSS` | read from source |
| Gamma, CTM, background | Per-VP 256-entry gamma, CTM supported; default VP background black | `DSS` | read from source |
| Clocks, power domains | DSS0: clocks `fck` (`k3_clks` 186/6), `vp1` (`dss0_vp1_clk`, a fixed divide-by-7 of `k3_clks` 186/0, the OLDI serial clock) and `vp2` (186/2); power domains 186 (DSS0), 243 and 244 (OLDI0/1). DSS1: `fck` 232/8, `vp1` 232/0 divided by 7, `vp2` 232/4; power domains 232, 244 | `DSS`, `DT` | read from source (Toradex tree, SoC dtsi) |
| Underflow, sync lost | Plane FIFO underflow is logged (Toradex tree only; mainline has no such report); VP sync lost is a ratelimited error | `DSS` | read from source |
| Sync lost on layer disable | Silicon advisory i2097 (AM62P errata SPRZ574B, page text read in full 2026-11-28, its two figures not read): disabling a layer connected to the overlay may cause a sync lost during the next frame, dependent on the timing of the GO-bit write; the frame may be corrupt or blank, and the design recovers from the next frame after the GO bit is set. If the disable and the GO write fall in the same frame, no sync lost occurs. Workaround: move the layer off-screen before disabling | `GO` | read from source (TI errata page); that the backend's `enable_app_plane(dev, false)` meets it is inferred |
| Sync lost on layer disable, on the board | Whether scenes that remove the application plane raise `SYNC_LOST` | `GO`, `IRQ` | not measured |

### TI AM62P, GO bit and latch, read from source

The register facts come from the AM67 TRM (a sibling, via search snippets), from Linux `tidss` at mainline `v6.12` (the Toradex tree has the same code per `DSS`), and from the AM62P errata. The AM62P TRM was not read (`GO`).

| Item | Finding | Source doc | Tag |
| --- | --- | --- | --- |
| GO bit | Bit 5 of `DISPC_VP_CONTROL`, one per video port. Software writes 1 to validate the shadow configuration; hardware clears it when the shadow-to-work copy has happened | `GO`, `DSS` | read from source (AM67 TRM text for the clear; Linux for bit and position) |
| What GO latches | The video-port and overlay registers and the plane (video) registers routed to that port. Plane enable is a plain shadowed register. No per-plane commit bit | `GO`, `DSS` | read from source (`GO`: timing and video registers are shadowed, AM67 TRM snippet; plane enable and no per-plane bit, Linux); that the overlay registers are shadowed (`DSS` tags it inferred) and the full shadowed-register list for the AM62P are inferred |
| When the copy happens | At the vertical front porch, before the vblank interrupt, not at the VSYNC pulse | `GO`, `DSS` | read from source (Linux driver comment) |
| How Linux decides "latched" | The vblank handler returns without sending the page-flip event while GO still reads 1; the event goes out at the first vblank after GO cleared. The driver keeps no count | `GO`, `DSS` | read from source |
| Commit while GO is busy | `tidss_crtc_atomic_flush` warns and returns when GO still reads 1: the update is dropped by that path | `GO`, `DSS` | read from source; "a second commit in one frame can be lost" inferred |
| GO written while already 1 | `dispc_vp_go()` warns and writes the 1 anyway. No source read says what the hardware does. Likely a no-op that merges both commits into one copy | `GO` | read from source (the driver); the hardware behaviour is inferred and no source answers it |
| Plane writes while GO is pending | They land in the shadow set; if the copy comes mid-update the configuration can be torn across two frames. tidss avoids it by never writing planes while GO reads 1 | `GO` | inferred |
| VP interrupts | tidss maps raw VP bits: frame done 0, vsync even 1, vsync odd 2, sync lost 4. The AM67 TRM ties the GO clear to the VSYNC interrupt entry; its bit numbers differ between device families | `GO` | read from source for tidss and the TRM text; the AM62P bit numbering is inferred |
| Backend mapping | `commit_count` = one GO write per commit, `latched_count` = one increment per observed GO 1 to 0, seen by reading GO or in the VSYNC handler | `GO`, `TP` | inferred |
| Latched count against commits | After each scene settles, `commit_count` equals `latched_count`; a difference points to a missed copy or a merged GO | `GO`, `PLAN` | not measured; expectation inferred |
| GO read after the write, in the VSYNC handler | Expected 1 right after the write and 0 in the handler for a lone commit | `GO` | not measured; expectation inferred |
| VSYNC interrupts between a commit and its latch | Expected at most one if GO is set before the VFP, one more after | `GO` | not measured; expectation inferred |
| Two commits under one GO | Whether the latch counter credits both | `GO` | not measured; needs a scene made for it |
| FRAMEDONE against VSYNC | Which one the latch follows on the AM62P | `GO` | not measured |

### TI AM62P, sharing the DSS between Linux and a remote core, read from source

Read in TI's `ti-linux-6.12.y` (branch name only; no commit SHA was shown), the SDK 9.1 binding and the SDK 12.01 pages (`SHARE`), and in the Toradex tree (`DSS`, `DT`). `SHARE` did not read the Toradex tree and calls its shared-mode support unknown; `DSS` and `DT` read it and find the code and the binding there, so those two are taken for the Toradex tree.

| Item | Finding | Source doc | Tag |
| --- | --- | --- | --- |
| Shared mode | Device-tree switch only (no Kconfig or module parameter): `ti,dss-shared-mode` with `-planes`, `-vp`, `-vp-owned`, `-common`, `-plane-zorder`. The driver prunes its feature table to what Linux owns and uses the shared-VP helpers for a VP Linux does not own (no VP, overlay or GO access) | `DSS`, `SHARE` | read from source |
| Where it exists | Toradex 6.6 tree (`DSS`, `DT`) and TI 6.12 (`SHARE`); the SDK 9.1 binding defines it, the `ti-linux-6.12.y` binding file lacks the entries (not checked why). Mainline `tidss_drv.c` has no `shared_mode`; mainline `tidss_dispc.c` was not read | `DSS`, `DT`, `SHARE` | read from source |
| Spelling | `ti,dss-shared-mode-vp-owned` in code and overlay; the SDK page writes `-owned-vp` | `SHARE` | read from source |
| Use in the Verdin files | None. No Verdin `.dts` or `.dtsi` read uses any `ti,dss-shared-mode*` property, and the overlays were read for display wiring only (a grep for shared-mode properties over the Verdin overlays was not run; three `-lvds-v2` overlays are unread). Linux owns the whole DSS unless an unread overlay says otherwise | `DSS`, `DT` | read from source (absence in the files read); the conclusion is inferred |
| TI's layout | Remote core owns VIDL, VP1 and OVR1 and the global `common` bank; Linux owns VID through `common1`; Linux skips global init, `fck` and runtime PM. Framebuffer in a `no-map` reserved region (SK overlay: 128 MiB at `0x93500000`) | `SHARE`, `DSS` | read from source |
| TI's remote core | The Device Manager (wakeup) R5F running FreeRTOS, started by the SBL. No TI page read describes the MCU R5F as display owner | `SHARE` | read from source; MCU R5F suitability inferred |
| Access of the MCU R5F | The TISCI host IDs and `ti,sci-dev-id` values for a remote core's DSS clock and power requests were not found in any page read (the TISCI host-ID tables were not read). TI's example gives the Device Manager R5 its DSS access by a firewall function; that an MCU R5F would need its own host assignment and firewall entry is inferred, not verified | `SHARE` | not found in the sources; the MCU R5F need inferred; not measured |
| Take-over route (what the test uses) | Stop whatever holds `/dev/dri/card*`, unbind fbcon and tidss; the R5F then sets up clocks, power domain, VP and OLDI itself. A re-bind alone is not shown to recover; a reboot is the safe restore | `SHARE` (the route), `DT`, `PLAN` (that the test uses it) | inferred |
| Two writers on one VP | TI protects by partition, not arbitration. Expected failures: clobbered configuration, shared GO latch, runtime-PM gating, interrupt-status races, teardown under a running core | `SHARE` | inferred (TI's partitioning is read from source) |
| Crash isolation | TI's demo says the R5 keeps the panel alive when the A53 kernel crashes, in shared mode only. Without shared mode a Linux crash during an R5F run proves nothing | `SHARE` | read from source (demo page); the caveat is inferred |
| Whether the R5F reaches DSS registers and the buffers | Result of a board run | `SHARE`, `PLAN` | not measured |
| Whether a tidss re-bind recovers without a reboot | Result of a board run | `SHARE` | not measured |

### TI AM62P, Verdin device tree, read from source

Toradex tree `toradex_ti-linux-6.6.y` `9764efd3fe8e` and overlays repository `device-tree-overlays` `c93543ff886b` (branch `toradex_ti-linux-6.6.y`), both read 2026-11-28 (`DT`). Which kernel and overlay the board runs is not known.

| Item | Finding | Source doc | Tag |
| --- | --- | --- | --- |
| Base display wiring | The Verdin dtsi files enable and wire neither `dss0` nor `dss1`; only DSI-named pins and GPIOs appear | `DT`, `DSS` | read from source (absence by grep) |
| LVDS panels | Toradex overlays route `dss0` VP1 through OLDI0 and OLDI1 (single-channel 10 inch, as the overlay names it, 1280x800 at 68.9 / 71.1 / 73.4 MHz; dual-channel 1080p at 138.5 MHz). The `-lvds-v2` variants were not read | `DT` | read from source |
| DSI routes | Every DSI overlay read uses `dss1` VP2 through `dsi0` and a bridge (`lt8912b` to HDMI; `sn65dsi84` or `sn65dsi83` to LVDS panels; 7 inch 1024x600 and 10 inch 1280x800). The `-lvds-v2` variants were not read | `DT` | read from source |
| DPI | No overlay read uses the DPI output | `DT` | read from source (absence) |
| Active overlay on Torizon | Not stated in the repository; the image probably runs with no display overlay until one is selected | `DT` | inferred |
| Active overlay, panel, DSS node status on the board | Taken from the running board | `DT` ("what the run should confirm"), `PLAN` | not measured |
| R5F nodes | MCU R5F `r5f@79000000` (`ti,am62-r5f`, TCM 32 KiB + 32 KiB, `sram` 512 KiB at `0x79100000`, firmware name `am62p-mcu-r5f0_0-fw`); wakeup R5F `r5f@78000000`, firmware name `am62-wkup-r5f0_0-fw`. Both clusters are `disabled` in the SoC dtsi and `okay` in the Verdin dtsi | `DT` | read from source |
| Carve-outs | MCU R5F: DMA pool `0x9b800000` (1 MiB) and memory `0x9b900000` (15 MiB). Wakeup R5F: `0x9c800000` and `0x9c900000`. `tfa@9e780000` and `optee@9e800000` are reserved after them | `DT` | read from source (Verdin dtsi `reserved-memory`) |
| Mailbox | The MCU R5F has `mboxes`; the wakeup R5F override has none | `DT` | read from source |
| Wakeup R5F is the Device Manager | The dts does not say it; the SK overlay's firmware label supports it | `DT` | inferred |
| Carve-out sizes reported by remoteproc | Whether they match 1 MiB and 15 MiB | `DT` | not measured |

### TI AM62P, R5F under remoteproc and Torizon, read from source

Driver `ti_k3_r5_remoteproc.c` in TI `ti-linux-6.6.y` (`a7758da17c28`, branch tip of 2026-11-28); the Toradex kernel's driver was not read by `RPROC`. `RELOAD` read it later (Toradex `toradex_ti-linux-6.6.y`, branch tip `8915e8e087dd`, 2026-12-03) and finds a different stop path; the rows say where that changes them. Torizon layers: `meta-toradex-ti` `fe6bdf3e93d7` (three files) and `meta-toradex-bsp-common` `8f13083c771e` (file list and one file) were partly read; `meta-toradex-torizon` has no public 7.x branch and was not read (`TORIZON`).

| Item | Finding | Source doc | Tag |
| --- | --- | --- | --- |
| Modes | AM62P uses `ti,am62-r5fss`, single-core cluster mode by default. Per core: **IPC-only** (core already running, state `detached`; no `start` or `stop` ops) or **remoteproc mode** (core off). Decided once at probe | `RPROC` | read from source |
| Boot at probe | If a file named like the DT `firmware-name` exists on the firmware path at probe, the core boots without a `start` write | `RPROC` | inferred from the code |
| Who boots which R5F | The wakeup (Device Manager) R5F is booted by the boot chain and cannot be stopped; the MCU R5F's boot is not stated by any source found (default expectation: started from Linux through `state`; U-Boot could start a core only if `m4boot` is set, which was not read) | `TORIZON`, `RPROC` | read from source for the DM R5F (TI AM62x docs, search summary; AM62P by inference); MCU R5F inferred |
| State of each remoteproc node at boot | `state` and `firmware` of each node | `TORIZON`, `RPROC` | not measured |
| Stop | In the TI tree (`RPROC`): `stop` needs state `running` or `attached`; remoteproc mode sends a shutdown mailbox message and waits 5 s. No ack: logs a timeout and halts anyway. Ack but the core not in WFI within 2 ms: `can't stop rproc: -110`, state stays `running` (a display loop is not stopped). Second `stop` on an offline core: `-EINVAL`, silent. In IPC-only mode `stop` can never power the core off. The Toradex tree differs (`RELOAD`): its stop path sends the shutdown message, then frees the mailbox channel (Toradex commit `8ddd6f5dfa96`), then waits up to 5 s and halts the core either way; `stop` is accepted from `running`, `attached` or `crashed` | `RPROC`, `RELOAD` | read from source |
| Why "a second image needs a reboot" | Expected cause on a Toradex kernel with commit `8ddd6f5dfa96` (`RELOAD`): the mailbox channel is freed at the first stop and never requested again, so the second stop fails with `-22` and `state` stays `running`. Other candidates: IPC-only state; a re-probe after unbind (`mismatched mode`); an ack-and-keep-running image (`-110`), on a kernel without that commit only; a second `stop` on an already offline core, which is a silent `-EINVAL` and not a fault. Not decided by source | `RELOAD`, `RPROC` | inferred; not measured |
| Crash handling | `recovery_disabled` is true; a crash message is only logged, the core is not restarted | `RPROC` | read from source |
| Trace buffer | The resource table needs a section `.resource_table`; a trace entry becomes `trace0` in `<debugfs>/remoteproc/remoteprocN/`, mode 0400, created at boot and removed at stop. The read ends at the **first NUL byte**; the address must lie in TCM, `sram` or a static DDR region (not the vring pool). Needs debugfs and root | `RPROC` | read from source |
| Trace buffer format | `RPROC` did not read it. `TRACE`: Zephyr's RAM console wraps in place with nothing marking the wrap, keeps the last byte of the region as a NUL, and does not initialise the buffer (Zephyr `v4.1.0`, not the pinned `v4.5.0`). Whether the region is zeroed at boot, so that a NUL follows the last character, is not shown | `TRACE`, `RPROC` | read from source (`TRACE`); zeroing at boot not read; not measured |
| Firmware path and names | `/lib/firmware` by `firmware-name`. The names are those in the Toradex dtsi (`DT` rows above): `am62p-mcu-r5f0_0-fw` and `am62-wkup-r5f0_0-fw`. `TORIZON` guessed `am62p-wkup-r5f0_0-fw` for the wakeup core by analogy with the AM62 M4F; the device-tree reading replaces that guess. That the files exist in the image, and the `firmware` attribute's value, were not read | `DT`, `TORIZON` | read from source (names); image contents not measured |
| Boot chain | Torizon boot chain, Torizon OS files and what "back on the Torizon boot chain" means: see the study | `TORIZON` | read from source (search summaries, three layer files) and inferred, as the study tags each row |
| Torizon OS, BSP and kernel versions | `uname -r`, `/etc/os-release`, `/proc/device-tree/model` | `TORIZON`, `DSS`, `PLAN` | not measured |

### TI AM62P, Zephyr on the MCU R5F, read from source

Zephyr `v4.5.0` (`41d10b59730406bbab4ca9f1fbbe9e96aafb4966`), the version this repository pins, read 2026-11-28 (`ZEPH`).

| Item | Finding | Source doc | Tag |
| --- | --- | --- | --- |
| SoC and board upstream | No AM62P SoC and no Verdin AM62P board. `verdin_am62` is the AM62 M4F only. Nearest part: J722S with `mcu_r5f0_0` (BeagleY-AI board) | `ZEPH` | read from source |
| Reuse of J722S | Whether the AM62P MCU R5F's peripheral map equals J722S's (VIM base, timers, mailbox IRQs) is open | `ZEPH` | inferred; needs the TRM (not read) |
| Drivers present | R5 architecture, VIM (`ti,vim`), `ns16550` UART, `ti,omap-mailbox`, `ti,am654-timer`, RTI watchdog node, GPIO, pinctrl, OpenAMP resource-table Kconfig. No I2C node in the J722S dtsi files | `ZEPH` | read from source (J722S nodes) |
| Display driver | None for the TI DSS and no TI MIPI-DSI host. Rests on file and binding names, not on a content search | `ZEPH` | read from source (names); contents inferred |
| Console route | `CONFIG_RAM_CONSOLE=y` makes a trace entry in the resource table, pointing at `ram_console_buf` | `ZEPH` | read from source |
| What the board test takes from the showcase | The SoC `am62p54`, the board `verdin_am62p`, the DSS driver (`am62p_dss_*` calls) and the DSI/bridge setup. None exists upstream | `ZEPH` | read from source (absence) |
| Memory | Upstream's carve-outs are BeagleY-AI's; the Verdin plan comes from the BSP device tree. Cache and MPU attributes of the DSS-read buffers are not recorded | `ZEPH`, `DT` | inferred |
| FPU build options | `VFP_SP_D16` in the SoC entry against the test's `CONFIG_FPU` and hard-float setting: fit with the engine library not checked | `ZEPH` | inferred |
| An upstream-only build | Not possible today: needs SoC, board and DSS driver. A link-only check could use `beagley_ai/j722s/mcu_r5f0_0` with a stub driver; it would prove toolchain and ABI, not the AM62P | `ZEPH` | inferred; not tried |

### TI AM62P, the two-plane backend, read from source

| Item | Finding | Source doc | Tag |
| --- | --- | --- | --- |
| Backend | `backends/twoplane` (`ce_twoplane.h`, `ce_twoplane.c`), taken from the MCU firmware of the AM62P demo with the Zephyr calls replaced by a port table. `latched_count` is meant to follow the GO bit. The board test's application is `tests/board/am62p_r5f/` | `TP` | read from source (this repository's code and doc); no board run |
| Host tests | Latch, release and timing cases run on the host against a fake driver (shadow registers, commit and latched counts; the test triggers the frame start). These are host references, not AM62P results | `TP` | read from source (host test code); not measured on a board |
| Compile for Arm | Compiled by hand once, 2026-11-26, with clang 23 for `armv7r-none-eabihf` (Cortex-R5) and `thumbv7em-none-eabihf` (Cortex-M7), without warnings; that hand compile linked nothing. CI has since compiled both and linked each into a freestanding image with the engine's static library (job `arm-backend`); nothing is run, on a device or in an emulator | `TP` | read from source (the doc's statement); not a board result |
| Two-plane composition on the glass | Application plane beneath the safety plane, as the engine composes it | `PLAN`, `TP` | not measured |
| Releases, refused scenes | Buffer releases per scene, and the three scenes the plan expects to be refused with no commit (`CE_ERR_BACKEND_REJECTED`) | `PLAN` | not measured |
| Photographs of the eight scenes and their camera checks | Whether the panel shows what each scene expects | `PLAN` | not measured |

### TI AM62P, inferred

Each point is drawn from the rows above and is not asserted by a source.

- The two-plane composition fits the hardware: two planes per DSS instance ordered by an overlay manager, per-plane global alpha, pre-multiplied blending (`DSS`). Under Linux with one output the primary is the lite plane, which cannot scale, so scaled content must go on the overlay (`DSS`).
- A commit is one GO write after the plane writes, and one `latched_count` increment per GO 1 to 0 transition (`GO`). If the hardware merges two commits under one GO, a backend waiting for `latched >= commit` waits for the next commit (`GO`).
- The only safe layouts are TI's partitioned shared mode or Linux fully detached from the DSS during the run; this project's route is the second (`DT`, `PLAN`; the two layouts are from `SHARE`).
- The Verdin image probably runs with no display overlay until one is selected, so the display route has to be read on the board (`DT`).

### What a reader should not conclude from the AM62P section

- Nothing about the AM62P was measured. A row tagged `read from source` is what a file says, not what the board does.
- The kernel read may not be the kernel on the board, and the studies read different trees (caveat 2).
- Single-DSS-instance facts (two planes, zpos 0..1) do not say which instance or video port the Verdin's panel uses.
- None of these rows is M1, M2 or M3 progress.

## Broadcom BCM2712 (HVS, Raspberry Pi 5)

Raspberry Pi 5 Model B Rev 1.1, probed and driven with `probe` and `examples/twoplane.rs` over ssh. Records: `docs/observed/bcm2712-topology.md`, `docs/observed/bcm2712.md`; kernel source reading: `docs/observed/vc4-hvs-source.md`. Dates are the local date of the session (the harness `DATE` line printed 2026-11-27 UTC). Nobody held DRM master (no compositor running), so nothing was stopped. None of this is a claim toward M1 to M3.

### BCM2712, observed

| Item | Finding | Basis |
| --- | --- | --- |
| Kernel, driver | `6.18.50+rpt-rpi-2712 #1 SMP PREEMPT Debian 1:6.18.50-1+rpt1 (2026-09-11) aarch64`, Debian 13. DRM `card0` = `v3d` (render only), `card1` = `vc4-drm` (compatible `brcm,bcm2712-vc6`). KMS device `/dev/dri/card1`, driver name `vc4`, version 0.0.0 | observed 2026-11-28 |
| Output, mode | HDMI-A-1 connected (HDMI-A-2 disconnected, two writeback connectors), CRTC 94 (index 2 of 4). 1920x1080 @ 60.000 Hz, 148.5 MHz, pinned by `video=HDMI-A-1:1920x1080M@60` on the kernel command line | observed 2026-11-28 |
| CRTCs, encoders | 4 CRTCs (59, 78, 94, 106); only 94 active. 2 TMDS and 2 virtual (writeback) encoders | observed 2026-11-28 |
| Planes in the kernel | 56 | observed 2026-11-28 |
| Plane-to-CRTC masks and types (CRTC indices 0..3) | 56 planes by type and `possible_crtcs`: 4 Primary (48, 67, 83, 95; own CRTC only), 16 Overlay shared by CRTCs 1, 2, 3 (ids 107 to 272, step 11), 32 Overlay for CRTC 0 only (ids 283 to 624), 4 Cursor, one per CRTC (635, 646, 657, 668; own CRTC only) = 56. This types the first count from `kmsprint -l`: its 34 CRTC-0 planes are primary 48, the 32 overlays and cursor 635, and its three extra planes are the cursors 646, 657, 668, so that count also closes at 56 (read as 34 besides the primary it would sum to 57, which the source study rejects). The active output reaches primary 83, the 16 shared overlays and its cursor 657 (18 planes) | observed 2026-11-28 (`docs/vc4-hvs-session-2026-11-28.md` "Q5 again", `docs/vc4-hvs-session-rpi5-scale-2026-11-28.md` Q5); driver arithmetic read from source (`docs/bcm2712-plane-count-source.md`) |
| Type of planes 646, 657, 668 | Cursor, as is 635 on CRTC 0 (the four cursors of the row above); the earlier "presumed cursor" guess for these ids is thereby confirmed. The planes beyond one primary and one cursor per CRTC are the 16 shared and the 32 CRTC-0 overlays | observed 2026-11-28 (types read, same records); read from source (`docs/bcm2712-plane-count-source.md`) |
| HVS channels, writeback | 3 HVS channels for 4 CRTCs; CRTCs 59 ("mop") and 78 ("moplet") feed writeback connectors. The 4096x2160@59.999 figure of the writeback connector is the writeback, not HDMI | read from source (`docs/bcm2712-plane-count-source.md` S11); observed 2026-11-28 (`docs/observed/bcm2712-recheck.md`, writeback CRTCs in `docs/vc4-hvs-session-rpi5-scale-2026-11-28.md`) |
| Formats | 45 formats, 44 linear pairs (P030 has no linear pair): XR24 AR24 AB24 XB24 RX24 RA24 BX24 BA24 RG16 BG16 AR15 XR15 RG24 BG24 YU16 YV16 YU24 YV24 YU12 YV12 NV12 NV21 NV16 NV61 XR30 AR30 AB30 XB30 RGB8 BGR8 XR12 AR12 XB12 AB12 BX12 BA12 RX12 RA12 P010 P012 P016 S010 S012 S016. `IN_FORMATS` identical on the five planes read (48, 83, 107, 239, 382) | observed 2026-11-28 |
| Modifiers | `0x0` linear; `0x0700000000000001` (XR24 AR24 AB24 XB24 RG16 BG16 AR15 XR15); `...03` (NV12 NV21); `...04` (NV12 NV21 P030); `...05` (NV12 NV21). Numeric codes read from the blob | observed 2026-11-28 |
| Names of the Broadcom modifier codes | 1 = VC4 T-tiled, 3 = SAND64, 4 = SAND128, 5 = SAND256 (the earlier reading, code 3 = SAND128, is corrected). On the BCM2711 board the same numbering was matched against the running kernel's own `drm_fourcc.h`; no header was read on this board | read from source (`docs/vc4-formats-source.md` §5.2, `docs/observed/bcm2711-cm4-in-formats-2026-11-28.md`); the numbers themselves observed 2026-11-28 |
| Modifiers against the pinned source | The pin refuses T_TILED and SAND64 on gen 6 (`vc4_plane.c:2767-2771`) and would give 49 pairs; the board lists both (59 pairs, also recorded 2026-11-27). The 6.12 tip, which has no gen-6 rule, would give exactly 59. Whether this kernel accepts a T-tiled layer under `TEST_ONLY` was not tried | observed 2026-11-28 (the blob, 59 pairs when summed, `docs/observed/bcm2712-topology.md`); read from source (the rules at the pin and the 6.12 tip, `docs/vc4-formats-source.md` §5.2); the counts 49 and 59 from those rules are inferred there; `TEST_ONLY` of a T-tiled layer: not measured |
| zpos | Primaries immutable 0. Overlays mutable 1..17 (values at read: plane 107 = 1, 239 = 13, 382 = 10) | observed 2026-11-28 |
| Alpha, blend | `alpha` 0..65535, default 0xffff. `pixel blend mode` None=2, Pre-multiplied=0, Coverage=1, default Pre-multiplied | observed 2026-11-28 |
| Rotation | `rotation`: rotate-0, rotate-180, reflect-x, reflect-y (no 90/270); idle value rotate-0. composition-drm reports `transforms 0x0` and does not program it | observed 2026-11-28 |
| Other plane properties | `COLOR_ENCODING` BT.601 / 709 / 2020 (default 709), `COLOR_RANGE`, `SCALING_FILTER` (Default, Nearest Neighbor), `CHROMA_SITING_H/V` | observed 2026-11-28 |
| Scaling | No KMS scaling property; probe prints "scaling not claimed". `TEST_ONLY` accepted a hand-built 2x upscale and a 1/2 downscale of the overlay (`twoplane --unsupported`, table below) | observed 2026-11-28 |
| Scale limits, `TEST_ONLY` | No upscale ratio was refused on any of the 17 planes that reach HDMI-A-1 (primary 83, overlays 107 to 272) up to the one-pixel source, and up to 256x in a second run. On overlay 107, the one plane `downscale_probe` ran on, no downscale was refused down to a one-pixel destination. Only XR24 was tried. **Accepted is not safe above 31:1:** the same runs wrote kernel `WARNING` lines at `vc4_write_tpz` from ratio 32 (0 warnings at 16 and 31, 2 at 32, 4 at 40 and 64); the 21-bit TPZ field cannot hold 32.0, so the driver programs a truncated scale (cause inferred from the field width and the warning count; the picture was not looked at). The pinned source predicts a `-EINVAL` above 31.99998x horizontally, but that check came after the board kernel's package date, so this kernel most likely lacks it (inferred, `docs/vc4-rk-kernel-compare.md` row R1). YUV, tiled and SAND scaling: not measured | observed 2026-11-28, `TEST_ONLY` (`docs/vc4-hvs-session-rpi5-scale-2026-11-28.md` Q1, `docs/vc4-hvs-session-2026-11-28.md` Q1); read from source (`docs/vc4-scale-limits-source.md`) |
| What probe shows | 16 of the 56 planes (4 primaries, 12 overlays 107..228); 32 of 45 formats per plane and no modifiers. Cause: the limits `MAX_PLANES` (16) and `MAX_FORMATS` (32) in `composition-core`, read from the constants, not traced in code. This is the probe before the plane-truncation fix; after it, the same day, probe kept primary 83, overlays 107 to 250 and cursor 657 (`docs/observed/bcm2712-recheck.md`) | observed 2026-11-28 (counts, both probes); cause inferred |
| Plane assignment of the two-plane harness | Layer 0 (background, XR24 1920x1080) -> primary 83 zpos 0; layer 1 (overlay, AR24 384x540 at 960,270) -> overlay 107 zpos 1; 3 buffers per layer; `PROFILE Generic`. Debugfs `state` during the run: planes 83 and 107 on `crtc-2`, fbs allocated by `twoplane`; `hvs_dlists` channel 0 held a 1920x1080 entry and a 384x540 entry at x=960, y=270 | observed 2026-11-28 |
| Verdict, default `--frames 600` | `VERDICT twoplane: PASS 600 frames on two planes, 600 latched, 1198 released, 0 late, driver vc4 mode 1920x1080@60.000Hz`. 0 dropped, latch interval mean 16.667 ms, max 16.690 ms; `RELEASE after the run: released 1200 of 1200 buffer uses, 0 still on screen` | observed 2026-11-28 |
| Verdict, `--frames 5400` (KVM capture during the run) | `VERDICT twoplane: PASS 5400 frames on two planes, 5400 latched, 10798 released, 0 late, driver vc4 mode 1920x1080@60.000Hz`. 0 dropped, max interval 16.694 ms | observed 2026-11-28 |
| Verdict, `--swap-z --frames 3600` | `VERDICT twoplane: PASS 3600 frames on two planes, 3600 latched, 7198 released, 0 late, driver vc4 mode 1920x1080@60.000Hz`, after `SWAPZ skipped: a plane of the plan has a fixed zpos`: no swap happened, because the planner puts the background on the primary, whose zpos is immutable. Max interval 16.724 ms | observed 2026-11-28 |
| Verdict, `--frames 120 --unsupported` | `VERDICT twoplane: PASS 120 frames on two planes, 120 latched, 238 released, 0 late, driver vc4 mode 1920x1080@60.000Hz`. Max interval 16.680 ms | observed 2026-11-28 |
| Verdict, `--blend coverage --plane-alpha 32768 --frames 2400` (KVM capture) | `VERDICT twoplane: PASS 2400 frames on two planes, 2400 latched, 4798 released, 0 late, driver vc4 mode 1920x1080@60.000Hz`. Max interval 16.716 ms | observed 2026-11-28 |
| Re-run from commit 20df182 | `probe` output byte-identical; default, `--swap-z --frames 600` and `--frames 120 --unsupported` gave the same plans, verdicts, `SWAPZ` and `UNSUPPORTED` lines; 0 dropped, 0 late; latch interval maxima 16.717 / 16.690 / 16.675 ms. The KVM colour check was not repeated | observed 2026-11-28 |
| Errors, dropped frames | No error line, no `TEST_ONLY` rejection of a planned frame, no device loss; 0 dropped and 0 late in every run. `hvs_underrun` debugfs 0 before and after; no DRM, vc4 or HVS kernel messages | observed 2026-11-28 |
| KVM: picture | The HDMI capture unit on HDMI-A-1 returned a 1920x1080 JPEG. Baseline: the tty1 console (fbcon, plane 83 `RG16`); during the runs: the harness pattern. Screenshots are not committed (the console text shows the board's address) | observed 2026-11-28 |
| KVM: captured colours, default run (premultiplied, plane alpha 0xffff) | Expected -> captured: background #202020 -> #2c2c2c; red #ff0000 -> #dd000f; blue #0000ff -> #1201e6; green uncovered #00ff00 -> #1dff15; overlay opaque over green #ffff00 -> #eafa15; opaque over background #ffff00 -> #eafa15; translucent over green #807f80 -> #7d7d7d; translucent over background #901090 -> #85098b | observed 2026-11-28 |
| KVM: captured colours, coverage blend, plane alpha 0x8000 | Opaque over green #80ff00 -> #84fe15; opaque over background #909010 -> #8a9320; translucent over green #40bf40 -> #4dc947; translucent over background #581858 -> #581a5d; the unblended points as in the default run | observed 2026-11-28 |
| KVM: reading | The yellow block hides the green block (z-order), the translucent half blends grey over green and purple over the background, and with plane alpha 0x8000 the blended colours move to the expected half-way values. Unblended points are off by up to 34 per channel in both captures and blended ones by up to 13, so the error is read as the capture chain (JPEG, HDMI range or matrix) rather than the blending: z-order and alpha correct on the output | inferred from the two captures |
| KVM: staleness | The first one or two screenshots after the picture changes came back stale; the record advises taking three and using the last | observed 2026-11-28 |
| Running kernel against the pinned source (design `docs/design/hvs-backend.md` §11 item 10) | Not row for row. Direct comparison of `drivers/gpu/drm/vc4/` at the board's release tag, the 6.12.47 tag and the pin: the files differ (for example 293 changed lines in `vc4_plane.c` against the pin), but the rows read at all three commits (scale-check call, rotation mask, load-tracker enable, HDMI variant clocks) are the same. By commit history, about twenty `vc4_plane.c` commits lie between the board's package date and the pin; the TPZ downscale refusal, line-skip limits and LBM sizing came later, and the board's blob lists T-tiled modifiers that the pin no longer advertises on gen 6. The 293 changed lines were not read hunk by hunk. (The older design §7 calls this question Q7.) | observed 2026-11-28 (kernel string, 59 pairs); read from source (`docs/vc4-hvs-session-2026-11-28.md` Q7, `docs/vc4-rk-kernel-compare.md`); verdicts inferred |
| Simultaneous planes on one CRTC (`TEST_ONLY`) | 1920x1080 XR24 full-screen planes at 1:1, primary 83 always included: 463 requests with k = 1 to 16 accepted (every set tried); the only k = 17 request (all 17 candidates) was refused with `ENOSPC`. Plane size, format and scale change this; smaller planes were not tried | observed 2026-11-28, `TEST_ONLY` (`docs/vc4-hvs-session-rpi5-scale-2026-11-28.md`) |
| Load ladder (HVS Q2) | Five `hvs_load_probe` runs on HDMI-A-1: no underrun threshold was reached. In 108 of 154 steps `TEST_ONLY` passed and the real commit ran; in every one `hvs_underrun` stayed 0 and every page flip arrived. Heaviest accepted states: 16 full-screen 1920x1080 XR24 layers, and 4 layers each downscaling 3840x2160 to 1920x1080. All 46 rejections were `-ENOSPC`. The kernel log kept for run 1 has a line `Failed to allocate LBM entry` or `Failed to allocate UPM entry` for each of that run's rejected steps except one (17 layers of the probe's class A after 16 of class B), which left none. The 17-layer step of the full-stack run failed on `UPM entry`: 17 x 15616 bytes are more than the 262144-byte pool (arithmetic inferred). That the silent rejection is the UPM handle limit (33 against 32) is inferred. Higher modes and CPU or GPU memory load were not tried | observed 2026-11-28 (`docs/observed/bcm2712-load-2026-11-28.md`); both UPM causes inferred |
| `replace_pending`, overlay on HDMI-A-1 | `pending_probe` on overlay 107: commit A nonblocking, `TEST_ONLY` of B `ok`, B before A's event refused with `EBUSY` (errno 16); A's flip completed with exactly one event; the plane kept A's framebuffer. A blocking B was accepted after waiting for A (33277 us, two events). A cursor-plane-only commit before A's event was also refused with `EBUSY`. 20 plain flips: 20 events, 0 missed, mean interval 16666 us. `replace_pending` is false in practice. A `TEST_ONLY` pass does not predict this refusal | observed 2026-11-28 (`docs/vc4-hvs-session-2026-11-28.md` Q6) |
| HDMI modes, `TEST_ONLY` modeset | 20 modes on HDMI-A-1 (the attached sink's EDID, the highest 1920x1080@60 at 148.5 MHz; HDMI-A-2 has none). Every one of the 20 was accepted by `TEST_ONLY` with `ALLOW_MODESET`, including 1080i@50, twice on the day. Every mode comes from the EDID and none is above 148.5 MHz: no 4K mode, no mode outside the EDID and no other output was tried, so where the SoC's HDMI path stops is not measured | observed 2026-11-28 (`docs/vc4-hvs-session-rpi5-modes-2026-11-28.md`) |
| Two outputs | Not measurable with one sink: HDMI-A-2 is disconnected. One-output baseline only: CRTC 94 active, `hvs_dlists` channel 0 only, `hvs_underrun` 0. Overlay sharing, channel pinning (HDMI1 against `moplet`) and the dlist budget with two outputs: not measured | observed 2026-11-28 (`docs/observed/bcm2712-two-outputs-2026-11-28.md`) |
| State afterwards | Plane 83 back on fbcon, plane 107 off, the KVM showed the console, no process held `card1`, scratch files on the board removed | observed 2026-11-28 |

### BCM2712, unsupported combinations

From `twoplane /dev/dri/card1 --frames 120 --unsupported`, 2026-11-28; the re-run gave the same lines. The engine's view has 13 planes on the output (primary 83 and overlays 107..228).

| Combination | Capability detection | Planner | Kernel `TEST_ONLY` | Tag |
| --- | --- | --- | --- | --- |
| Format `HWL0` | refuses (no plane lists it) | `NoPlane{layer:1, OUTPUT\|FORMAT}` | not reached (dumb buffers cannot hold it) | observed 2026-11-28 |
| Modifier `AR24:I915_X_TILED` | refuses | `NoPlane{layer:1, OUTPUT\|FORMAT}` | not reached | observed 2026-11-28 |
| 14 layers on 13 planes | refuses | `NoPlane{layer:13, OUTPUT\|IN_USE}` | not reached | observed 2026-11-28 |
| 14 layers in hardware (18 planes reach the CRTC) | not tested | not tested | not tested in this run; a later `TEST_ONLY` sweep the same day accepted up to 16 full-screen planes (row "Simultaneous planes on one CRTC") | not measured in this run |
| Scale-up 2x | refuses (no plane declares scaling) | `NoPlane{layer:1, OUTPUT\|SCALING}` | **ok**, the HVS accepts it (hand-built plan, scaling up to 16 claimed) | observed 2026-11-28 |
| Scale-down 1/2 | refuses | `NoPlane{layer:1, OUTPUT\|SCALING}` | **ok** | observed 2026-11-28 |
| Rotate-180 | refuses (`transforms 0x0`) | `NoPlane{layer:1, OUTPUT\|TRANSFORM}` | not reached (composition-drm does not program `rotation`; the kernel offers rotate-180) | observed 2026-11-28 |
| Plane alpha, coverage blend, off-screen, odd size or offset | accepts | plan (off-screen clipped by the planner) | ok | observed 2026-11-28 |

Capability detection and the planner agreed on every line; both were stricter than the kernel for scaling and rotation. No combination was refused by `TEST_ONLY` alone.

### BCM2712, read from source

`raspberrypi/linux` branch `rpi-6.18.y`, commit `16ae2649dcfa`, `drivers/gpu/drm/vc4/`, read 2026-11-28 (`docs/observed/vc4-hvs-source.md`). The board runs `6.18.50+rpt`; which branch it was built from is not known. Some rows there were not re-grepped. Not run.

| Item | Finding | Basis |
| --- | --- | --- |
| Generation | HVS6, `VC4_GEN_6_C` / `VC4_GEN_6_D` (D0 detected by `SCALER6_VERSION == 0x54`) | source |
| CRTCs, channels | 2 pixelvalves on the display path (HDMI0 on channel 0, HDMI1 on channel 1), 3 HVS channels. Writeback blocks `mop` (channel 2) and `moplet` (channel 1); HDMI1 and `moplet` cannot be active together | source |
| Planes | 1 primary and 1 cursor per CRTC, 16 overlays shared by the non-TXP CRTCs, 32 overlays for the writeback CRTC | source |
| zpos | Primary immutable 0, overlays 1..17 mutable, cursor 17, TXP overlays 1..33; planes written into the display list in increasing normalized zpos | source |
| Alpha, blend | Plane alpha written as `alpha >> 4`; blend None, Pre-multiplied, Coverage; stepping D0 changes the encoding, not the behaviour towards userspace | source; "same towards userspace" inferred |
| Formats | The BCM2711 list plus P010, P012, P016, S010, S012, S016 (gen 6 only) | source |
| Modifiers | Advertised: linear, T-tiled, SAND64 / 128 / 256. `vc4_format_mod_supported` rejects T-tiled and SAND64 on gen 6, so usable are linear, SAND128, SAND256 | source |
| Scaling | Per axis NONE / PPF / TPZ; no helper limit (min 1, max `INT_MAX`); driver limit on the TPZ ratio via `SCALER_TPZ0_SCALE_MASK` (field 0x1FFFFF); no source-width check as on gen 5. LBM or UPM allocation can fail a plane's atomic check | source |
| Rotation | 0, 180, reflect-X, reflect-Y; no 90/270 | source |
| Overlay replacement | A second nonblocking atomic commit on the same CRTC before the first flip event returns `-EBUSY` at the ioctl; nothing is queued or dropped. A blocking commit waits for the first to latch. The in-place async path is the legacy cursor ioctl only. Predicted `replace_pending` = false (the 6.18 lines are approximate; helper statements for 6.18 are inferred from 6.12). The board measurement agrees (observed rows above) | read from source (`docs/vc4-replace-pending-source.md` §2, §3); inferred (6.18 helper) |
| Memory | LBM 1024 units; UPM 262144 bytes, 32 handles, one per colour plane; the display-list allocator spans 4064 words on every generation, against the `SCALER6_CXM_SIZE` register (a quirk; intent undetermined) | source; "quirk" inferred |
| Bandwidth | The load tracker is enabled for gen 4 only and gen 6 never applies the computed core clock: no software bandwidth check at commit | source |
| Mode size, COB | `mode_config` max 8192 x 8192; COB line width 3840 | source |
| HDMI pixel clock | Both BCM2712 variants carry `max_pixel_clock` = 600 MHz (`HDMI_14_MAX_TMDS_CLK` is 340 MHz); both ports enable SCDC handling. Clocks above 340 MHz and 4096x2160 at 50 Hz or more additionally depend on the firmware's maximum core clock; the value on a Pi 5 is not determined from source. A mode above the limit drops from the list (`MODE_CLOCK_HIGH`); a `TEST_ONLY` commit of it is predicted `-EINVAL` | read from source (`docs/bcm2712-hdmi-limits-source.md` H1 to H6, R1, G1); the dependence on the firmware's core clock, the drop from the mode list and the `-EINVAL` prediction are inferred there (G4, R2, R5) |
| Device tree | Enablement of TXP, DSI, DPI, VEC and HDMI1 on the Pi 5 was not read | not read |

### BCM2712, inferred

- Two hardware planes on one output work, as the harness showed. Whether more (up to 18 reach this CRTC) work together depends on display-list, LBM and UPM space, which only `TEST_ONLY` shows; from the source rows, a load the HVS cannot sustain fails at run time (underrun), not in `TEST_ONLY`. inferred
- `--swap-z` could not swap because the primary's zpos is immutable; two overlays (mutable zpos) could, but the harness always puts the background on the primary. The record proposes a harness change; it is not applied. inferred
- Whether a `DriverProfile` is warranted: `TEST_ONLY` refused no scale ratio up to the one-pixel source, so a profile cap below 32:1 is not evidenced by a refusal. The kernel warns from 32:1 and truncates the scale, a finding recorded in `docs/vc4-hvs-session-2026-11-28.md` and not applied to the profile. inferred
- `MAX_FORMATS` = 32 against a plane: 59 pairs, 32 kept, 27 cut (the six `hvs6_only` formats P010 P012 P016 S010 S012 S016, six 4444 orders XB12 AB12 BX12 BA12 RX12 RA12 and all 15 non-linear pairs), so no tiled or SAND pair reaches the planner; the profile's HVS6 modifier filter has nothing to remove under the cap. inferred (`docs/vc4-formats-source.md` §4, from the recorded counts)
- Findings for composition-core, recorded and not changed: one CRTC reaches 18 planes (primary, 16 shared overlays, cursor), so `MAX_PLANES` = 16 cannot hold one CRTC's set. Both caps are owner decisions. inferred (`docs/bcm2712-plane-count-source.md` §6)

## Broadcom BCM2711 (VC4 HVS, CM4 / reTerminal)

Seeed reTerminal with a Raspberry Pi Compute Module 4 Rev 1.0 (BCM2711, HVS5 / `VC4_GEN_5`), driven over ssh. Records: `docs/observed/bcm2711-cm4-topology.md`, `docs/observed/bcm2711-cm4.md`; source: `docs/observed/vc4-hvs-source.md`. Nobody held DRM master (fbcon only), so nothing was stopped. None of this is a claim toward M1 to M3.

**No KVM exists for this board and nothing captures its DSI panel, so z-order and alpha on the glass are not verified.** (As of 2026-11-28. Since 2026-11-29 a KVM captures the HDMI-A-1 output; see "BCM2711, KVM capture" below. The panel is still not captured.) The evidence is the harness's event accounting, the kernel's `TEST_ONLY` answers, and the driver's atomic state and display list read from debugfs.

### BCM2711, observed

| Item | Finding | Basis |
| --- | --- | --- |
| Kernel, driver | `6.12.47+rpt-rpi-v8 #1 SMP PREEMPT Debian 1:6.12.47-1+rpt1 (2025-09-16) aarch64`, Raspberry Pi OS trixie, 64-bit userland. `/dev/dri/card0`, `vc4 version 0.0.0 date 0 desc Broadcom VC4 graphics`; `card1` is `v3d` (render only) | observed 2026-11-28 |
| Output, mode | `DSI-1` (built-in panel) is the only connected connector in the topology run; HDMI-A-1 and HDMI-A-2 disconnected then (HDMI-A-1 was connected, on CRTC 102, in the later sessions of 2026-11-28 named in the rows below). CRTC 90 = `pixelvalve-1`, HVS channel 0. 720x1280 @ 60.000 Hz (clock 62712 kHz, htotal 780, vtotal 1340), portrait | observed 2026-11-28 |
| CRTCs | 6: `txp` (59), `pixelvalve-0` (78), `pixelvalve-1` (90, active), `pixelvalve-2` (102), `pixelvalve-4` (114), `pixelvalve-3` (126) | observed 2026-11-28 |
| Planes in the kernel's atomic state | 60 (`plane-0`..`plane-59`, ids 48 to 710). By position and `normalized-zpos`: plane-0..5 primaries (zpos 0), plane-6..21 the 16 shared overlays (zpos 1..16), plane-22..53 the 32 writeback overlays, plane-54..59 zpos 17 | observed 2026-11-28 (ids, order, zpos values) |
| Types of plane-54..59 | One per CRTC, matching the source's cursor planes; types not read in the topology run. A later dump the same day lists 6 Cursor planes, ids 655 to 710 | inferred (topology run); observed 2026-11-28 (types, `docs/observed/bcm2711-cm4-in-formats-2026-11-28.md`) |
| Plane-to-CRTC masks | As probe sees them for output 0: primary 79 `0b1`; primaries 48, 67, 91, 103, 115 `0b0` (own, unconnected CRTCs); every reported overlay `0b1`. `0b0` means "not on a connected output", not an empty `possible_crtcs`. The raw `possible_crtcs` was not dumped in this run; a later dump the same day gives one CRTC per primary and per cursor, indices 1 to 5 (`0b111110`) for the 16 shared overlays and index 0 only for the 32 writeback overlays | observed 2026-11-28 (probe view; raw masks in `docs/observed/bcm2711-cm4-in-formats-2026-11-28.md`) |
| What probe shows | 16 of the 60 planes: the 6 primaries and the first 10 overlays (127, 138, ... 226). Usable on output 0 in the engine's view: 11 (primary 79 plus 10 overlays). In the kernel that CRTC has a primary and 16 overlays (and a cursor, see the types row). Cause: `MAX_PLANES` = 16 applied after sorting primaries first. Do not read 16 or 11 as the hardware's plane count | observed 2026-11-28 (counts); cause read from this repository's code |
| Formats | Same 32 on every reported plane: XR24 AR24 AB24 XB24 RG16 BG16 AR15 XR15 RG24 BG24 YU16 YV16 YU24 YV24 YU12 YV12 NV12 NV21 NV16 NV61 XR30 AR30 AB30 XB30 RGB8 BGR8 XR12 AR12 XB12 AB12 BX12 BA12. 32 equals `MAX_FORMATS`, so a longer list would have been cut | observed 2026-11-28 (list); that it was cut is inferred |
| Modifiers, raw `IN_FORMATS` | The raw blob was dumped on all 60 planes and is identical on every one: 35 formats, 5 modifier entries, **49 format/modifier pairs**. In blob order: `BROADCOM_VC4_T_TILED` (8 RGB pairs), `BROADCOM_SAND128` (NV12 NV21 P030), `BROADCOM_SAND64` (NV12 NV21), `BROADCOM_SAND256` (NV12 NV21), `LINEAR` (34 pairs). No AFBC, UIF or SAND32 on any plane. P030 has no linear pair. Linear is the fifth entry, not the first. 49 is above `MAX_FORMATS` = 32, so the capped list keeps 32 linear formats and drops the 15 non-linear pairs plus two linear ones (inferred from the engine's verdict). The numbering (LINEAR 0, T_TILED 1, SAND64 3, SAND128 4, SAND256 5) matches the running kernel's `drm_fourcc.h`; code 3 is SAND64, not SAND128. The blob lacks four formats (RX24 RA24 BX24 BA24) that the 6.18 table adds; that record did not examine the cause, and by commit history they were added to the driver after the board's package date (read from source, `docs/vc4-rk-kernel-compare.md` row C7). Every buffer the harness used was linear (`modifier=0x0` in debugfs). Whether `TEST_ONLY` accepts a T-tiled or SAND buffer, and any real SAND commit: not measured | observed 2026-11-28 (`docs/observed/bcm2711-cm4-in-formats-2026-11-28.md`); header match read from source (that doc, tag `stable_20250916`); cut inferred |
| zpos | Primaries fixed 0; overlays mutable 1..=17 (probe's reading; the later `props` dump in `docs/observed/bcm2711-cm4-in-formats-2026-11-28.md` gives the same range) | observed 2026-11-28 |
| Alpha, blend | Plane alpha true and blend none / premultiplied / coverage on every reported plane | observed 2026-11-28 |
| Rotation | debugfs shows `rotation=1` (rotate-0) on all 60 planes; the supported mask was not read. composition-drm reports `transforms 0x0` | observed 2026-11-28 (current value only) |
| Scaling | probe prints "scaling not claimed" (the engine's assumption, not a read property). `TEST_ONLY` accepted a scale-up and a scale-down (below) | observed 2026-11-28 (`TEST_ONLY`) |
| Scale limits, `TEST_ONLY` | Run on the HDMI CRTC (primary 91 and all 16 overlays 127 to 292): no upscale limit found: all 17 planes accepted every ratio up to 32x, and primary 91 and overlay 127, the two planes run further, up to the one-pixel source (960x horizontal, 540x vertical at a 960x540 destination, a 64x step accepted); downscale 0.5, 0.75 and 0.9 accepted on h, v and both on every plane. A second run (`downscale_probe`, overlay 127) accepted every downscale down to a one-pixel destination and upscale up to 256x. **Accepted is not safe above 31:1:** kernel `WARNING` lines at `vc4_write_tpz` from ratio 32 (0 at 16 and 31, 2 at 32, 6 at 40 and 64), the same truncated 21-bit scale field as on BCM2712 (cause inferred; no picture on this board's HDMI scale runs). Only XR24 and one destination size were tried; cursor planes and YUV: not measured; several scaled planes together are in the load ladder row | observed 2026-11-28, `TEST_ONLY` (`docs/vc4-hvs-session-cm4-scale-2026-11-28.md`, `docs/vc4-hvs-session-2026-11-28.md` Q1) |
| Running kernel against the source (design `docs/design/hvs-backend.md` §11 item 10) | Mostly yes for the scale rows: the six `vc4_plane.c` commits between the board's package date and the 6.12 tip do not concern TPZ scaling. Two differ: the LBM size choice, by commit history only, and the format list, confirmed by the board (the first 32 formats lack RX24 RA24 BX24 BA24). The async path and the Cb/Cr order for YVU also differ. The rows read directly at this board's release tag (`stable_20250916`, 6.12.47), the Pi 5's release tag and the 6.18 pin (scale-check call, rotation mask, load-tracker enable, HDMI variant clocks) are the same. The 6.12 tip is not the board's exact kernel; that the release tag is the commit the package was built from is inferred. (The older design §7 calls this question Q7) | observed 2026-11-28 (the missing formats); read from source (`docs/vc4-rk-kernel-compare.md`, `docs/vc4-hvs-session-2026-11-28.md` Q7); verdicts inferred |
| `replace_pending` | On the DSI overlay 127 (2026-11-29, three runs) and on the HDMI overlay (2026-11-28): commit A nonblocking, `TEST_ONLY` of B `ok`, B before A's event refused with `EBUSY` (errno 16) within about 20 us; A completed with exactly one event; the plane kept A's framebuffer. A blocking B was accepted after waiting for A (33349 us, two events, DSI). A cursor-plane-only commit before A's event was also `EBUSY`. 10 plain flips: 10 events, 0 missed, about 16.7 ms each. A `TEST_ONLY` pass does not predict the refusal | observed 2026-11-29 and 2026-11-28 (`docs/vc4-hvs-session-cm4-pending-2026-11-29.md`, `docs/vc4-hvs-session-cm4-pending-basic-2026-11-28.md`, `docs/vc4-hvs-session-2026-11-28.md` Q6); the "not replaceable" reading is inferred in those records |
| Load ladder (HVS Q2) | 2026-11-28: three `hvs_load_probe` runs, 306 steps (DSI 720x1280@60, HDMI 640x480@75, HDMI 1920x1080@60): `hvs_underrun` never moved. Frames do arrive late while `TEST_ONLY` passes: on HDMI at 1920x1080 clean up to 5 full-screen layers each downscaled 2x, from 6 layers every flip late (120 of 120) up to 10, from 11 layers `TEST_ONLY` refuses with `ENOSPC` (line-buffer memory); on DSI clean up to 7 such layers, from 8 some flips late (10 to 33 of 120) up to 14, and 15 to 17 clean again (not explained); at 640x480@75 no late flip up to 17 layers. Unscaled layers (17 full-screen) and 2x upscaled layers (10) never arrived late. No flip was missing and no real commit was refused after `TEST_ONLY` passed. Nobody looked at a screen. Repeated 2026-11-30 in five runs (three DSI, two HDMI at 1920x1080; 640x480@75 not repeated): `hvs_underrun` again 0 and the same `ENOSPC` steps, but the onset one layer lower on both outputs: on HDMI clean up to 4 such layers, 5 layers 2 or 3 late flips of 120, 6 to 10 every flip late; on DSI clean up to 6, 7 to 14 late (1 to 32 of 120), 15 to 17 clean again in all three runs. The newer record takes the step below the hard onset as marginal and gives 4 layers at 1920x1080@60 and 6 at 720x1280@60 as the safe count over all eight runs (inferred there) | observed 2026-11-28 (`docs/observed/bcm2711-cm4-load-2026-11-28.md`) and 2026-11-30 (`docs/observed/bcm2711-cm4-load-2026-11-30.md`); safe count inferred |
| Two active outputs | Both outputs driven at once through drm-lease-manager, one lease per connector: HDMI-A-1 at 1920x1080@60 on planes 91 + 204 (5399 of 5399 commits latched), DSI-1 at 720x1280@60 on planes 79 + 127. Overlays are offered to both CRTCs (mask `0b11`); one overlay serves one CRTC at a time (the second lessee got `EBUSY`, then the overlay moved after the holder exited); at most 107 of 4064 dlist words allocated; `hvs_underrun` 0 in ten snapshots. The pool reading is inferred. A picture of the HDMI `twoplane` run and any DSI picture: not done | observed 2026-11-28 (`docs/observed/bcm2711-cm4-two-outputs-2026-11-28.md`); pool reading inferred |
| HVS state | Core clock 71428000 Hz, channel 0 in use, channels 1 and 2 idle | observed 2026-11-28 |
| Plane assignment of the two-plane harness | Layer 0 (background, XR24 720x1280) -> primary 79 zpos 0; layer 1 (overlay, AR24 144x640 at 360,320) -> overlay 127 zpos 1; 3 buffers per layer; `PROFILE Generic`. Debugfs `state` during the run: planes 79 and 127 on `pixelvalve-1`, fbs allocated by `twoplane`, `normalized-zpos` 0 and 1, `plane_mask=44` (bits 2 and 6). `hvs_dlists` channel 0: two plane entries (720x1280 at 0,0, then 144x640 at 360,320) and the end word | observed 2026-11-28 |
| Verdict, default run | `VERDICT twoplane: PASS 600 frames on two planes, 600 latched, 1198 released, 0 late, driver vc4 mode 720x1280@60.000Hz`. 0 dropped, latch interval mean 16.734 ms, max 16.820 ms; `RELEASE after the run: released 1200 of 1200 buffer uses, 0 still on screen` | observed 2026-11-28 |
| Verdict, `--swap-z` | `VERDICT twoplane: PASS 600 frames on two planes, 600 latched, 1198 released, 0 late, driver vc4 mode 720x1280@60.000Hz`, after `SWAPZ skipped: a plane of the plan has a fixed zpos`; max interval 18.249 ms | observed 2026-11-28 |
| Verdict, `--frames 300 --buffers 2 --blend coverage --plane-alpha 32768` | `VERDICT twoplane: PASS 300 frames on two planes, 300 latched, 598 released, 0 late, driver vc4 mode 720x1280@60.000Hz`. Max interval 16.791 ms | observed 2026-11-28 |
| Verdict, `--frames 0 --unsupported` | `VERDICT twoplane: PASS no frames requested, nothing presented, driver vc4 mode 720x1280@60.000Hz` | observed 2026-11-28 |
| Re-run from commit 112648f | probe output identical; default run 600/600/1198, 0 dropped, 0 late, max interval 16.806 ms; `--swap-z` max 20.420 ms; coverage run max 16.850 ms; the `UNSUPPORTED` block word for word the same | observed 2026-11-28 |
| Errors, dropped frames | Every frame passed validation and the atomic `TEST_ONLY` and was committed; no error line; no new kernel messages; `hvs_underrun` 0 before, between and after all runs (that says nothing about load beyond two planes on an idle scanout) | observed 2026-11-28 |
| KVM | None exists for this board; nothing captures the panel and nobody looked at it. The `EXPECT` lines were not checked | observed 2026-11-28 (the absence) |
| Z-order as programmed | The overlay is above the background in the display list (planes are written in increasing zpos, per the source rows) | inferred from the observed display list and the source |
| State afterwards | Plane 79 back on fbcon, plane 127 off, card0 held by nobody | observed 2026-11-28 |

### BCM2711, unsupported combinations

From `twoplane /dev/dri/card0 --frames 0 --unsupported`, 2026-11-28 (the re-run on 112648f was identical). The engine's view has 11 planes on the output.

| Combination | Capability detection | Planner | Kernel `TEST_ONLY` | Tag |
| --- | --- | --- | --- | --- |
| Format `HWL0` | refuses | `NoPlane{layer:1, OUTPUT\|FORMAT}` | not reached | observed 2026-11-28 |
| Modifier `AR24:I915_X_TILED` | refuses | `NoPlane{layer:1, OUTPUT\|FORMAT}` | not reached | observed 2026-11-28 |
| 12 layers on 11 planes | refuses | `NoPlane{layer:11, OUTPUT\|IN_USE}` | not reached; 11 is the truncated view, the kernel gives this CRTC a primary and 16 overlays | observed 2026-11-28 |
| Scale-up | refuses (no plane declares scaling) | `NoPlane{layer:1, OUTPUT\|SCALING}` | **ok** (hand-built plan, scaling up to 16 claimed) | observed 2026-11-28 |
| Scale-down | refuses | `NoPlane{layer:1, OUTPUT\|SCALING}` | **ok** | observed 2026-11-28 |
| Rotate-180 | refuses (`transforms 0x0`) | `NoPlane{layer:1, OUTPUT\|TRANSFORM}` | not reached (rotation not programmed; the source says vc4 has 0 / 180 / reflect) | observed 2026-11-28 |
| Plane alpha, coverage blend, off-screen, odd geometry | accepts | plan | ok | observed 2026-11-28 |

Capability detection and the planner agreed on every line; both are stricter than the kernel for scaling and rotation. No combination was refused by `TEST_ONLY` alone.

### BCM2711, KVM capture (observed 2026-11-29)

A NanoKVM (HDMI capture) was attached to the reTerminal's HDMI-A-1 after the runs above. The harness ran on that output, not on the DSI panel, which nothing captures. Same board, kernel and driver: `6.12.47+rpt-rpi-v8 #1 SMP PREEMPT Debian 1:6.12.47-1+rpt1 (2025-09-16) aarch64`, `/dev/dri/card0` driver `vc4`. `twoplane` and `probe` were built from commit 9af2bac for `aarch64-unknown-linux-musl` with `rust-lld` and run from `/tmp`. No desktop or compositor held DRM master (the board's launcher service was already stopped and disabled, and stayed so), so nothing was stopped. No package and no boot setting was changed. None of this is a claim toward M1 to M3.

**How the mode was set.** With nothing else drawing, fbcon drives HDMI-A-1 at 640x480 @ 75 Hz (its framebuffer is the panel's 720x1280, so no 1080p mode fits), and the KVM gives no picture there: a screenshot then returned "failed to capture screenshot". The harness takes the CRTC's current mode, so the mode was set at runtime: the connector was re-probed (`detect` written to its sysfs `status`), `kmstest -c HDMI-A-1 -r 1920x1080@60` (kms++, already on the board) set the mode and was killed with SIGKILL, while a second process held `card0` open so that the last close did not hand the CRTC back to fbcon. The harness then opened the device as the only master and inherited 1920x1080. kmstest's commit also turned off the DSI CRTC (`pixelvalve-1` `active=0`, "mipi_dsi: Disable panel"), so the panel was dark during these runs. Closing the held descriptor at the end gave both CRTCs back to fbcon: DSI 720x1280 active and HDMI 640x480 @ 75 again, with `card0` held by nobody. observed 2026-11-29

**KVM behaviour.** Each screenshot returns the frame captured about two requests earlier, not the current one: the first calls after a change show the previous picture. This is counted in requests, not seconds: 30 s after one run had ended, with another run in between, the first two calls still returned frames of the run before. Every capture below is the third or a later call after its run started, and it was told apart from the run before by its colours or by the frame counter in the overlay, which changed between calls. Colours as captured: background #202020 reads (44,44,44), full red (221,0,15), full blue (18,1,230), full green (29,255,21), so saturated channels read about 10 to 15 % low. observed 2026-11-29

| Item | Finding | Basis |
| --- | --- | --- |
| Output, mode | `MODE 1920x1080@60.000Hz output 0 (crtc 102) of 2`: HDMI-A-1 on `pixelvalve-2`; the DSI CRTC 90 is output 1. Debugfs: CRTC 102 mode `"1920x1080": 60 148500 1920 2008 2052 2200 1080 1084 1089 1125` | observed 2026-11-29 |
| Planes seen on this output | Primary 91, overlays 127 138 149 160 171 182 193 204 215 226 237 248, cursor 688: 14 planes (`layers` refuses 15 layers on 14 planes). probe: `KEPT output=0 crtc=102 primary=91 overlay=127,...,248 cursor=688 dropped_reachable=259,270,281,292`, so with two connected outputs the 16-plane cap still drops four overlays this CRTC could use | observed 2026-11-29 |
| Plane assignment | Layer 0 (background, XR24 1920x1080 at 0,0) -> primary 91, zpos 0; layer 1 (overlay, AR24 384x540 at 960,270) -> overlay 127, `normalized-zpos=1`; `PROFILE Generic`, 3 buffers per layer, linear (`modifier=0x0`), fbs allocated by `twoplane`, CRTC `plane_mask=48` (planes 3 and 6) | observed 2026-11-29 |
| Display list | `hvs_dlists`: channel 1 holds two plane entries, 1920x1080 at 0,0 (`0x04380780`) then 384x540 at 960,270 (`0x010e03c0`, `0x021c0180`), and the end word; channels 0 and 2 disabled. `hvs_underrun` 0 | observed 2026-11-29 |
| Case 1, default (premultiplied, plane alpha 0xffff), 3600 frames | `VERDICT twoplane: PASS 3600 frames on two planes, 3600 latched, 7198 released, 0 late, driver vc4 mode 1920x1080@60.000Hz, swapz=off`. `RESULT ... dropped=0 late=0 ... latch_interval_mean_ms=16.666 latch_interval_max_ms=18.935`; `RELEASE after the run: released 7200 of 7200 buffer uses, 0 still on screen` | observed 2026-11-29 |
| Case 1, KVM | Grey background, red, green and blue blocks, moving white bar; opaque yellow upper half of the overlay hides the right half of the green block (z-order); lower half grey over green and purple over the background (pixel alpha 0x80); frame counter 23, then 51, in two successive captures. `camera-check.py` (`--panel full`, rotation 0, expectations from the run's `EXPECT` lines by `twoplane-expect.py`, tolerance 40): **PASS** 8 of 8; opaque over green (234,250,21) for #ffff00, translucent over green (125,125,125) for #807f80, translucent over background (133,9,139) for #901090 | observed 2026-11-29 |
| Case 2, `--plane-alpha 32768` (premultiplied), 2400 frames | `VERDICT twoplane: PASS 2400 frames on two planes, 2400 latched, 4798 released, 0 late, driver vc4 mode 1920x1080@60.000Hz, swapz=off`; 0 dropped, max interval 17.478 ms; 4800 of 4800 released | observed 2026-11-29 |
| Case 2, KVM | The whole overlay at half strength: green shows through the yellow half (light green), and the background through its right part (olive); the counter's white squares are grey. camera-check **PASS** 8 of 8: opaque over green (132,254,21) for #80ff00, opaque over background (138,147,32) for #909010, translucent over green (77,201,71) for #40bf40, translucent over background (88,26,93) for #581858 | observed 2026-11-29 |
| Case 3, `--blend coverage --plane-alpha 32768`, 2400 frames | `VERDICT twoplane: PASS 2400 frames on two planes, 2400 latched, 4798 released, 0 late, driver vc4 mode 1920x1080@60.000Hz, swapz=off`; 0 dropped, max interval 17.217 ms; 4800 of 4800 released | observed 2026-11-29 |
| Case 3, KVM | Same picture as case 2; the run's `EXPECT` lines are the same as case 2's, so this capture does not tell coverage from premultiplied. Capture taken 10 s or more into the run. camera-check **PASS** 8 of 8 with the same measured values as case 2 | observed 2026-11-29 |
| Case 4, `--swap-z`, 600 frames | `SWAPZ skipped: a plane of the plan has a fixed zpos`, `EXPECT phase=swapped skipped reason=fixed-zpos`; `VERDICT twoplane: PASS 600 frames on two planes, 600 latched, 1198 released, 0 late, driver vc4 mode 1920x1080@60.000Hz, swapz=skipped(fixed-zpos)`. The primary's zpos is immutable, so the planes do not allow a swap; no swapped picture exists to capture | observed 2026-11-29 |
| Case 5, `--blend none` (contrast case), 1800 frames | `VERDICT twoplane: PASS 1800 frames on two planes, 1800 latched, 3598 released, 0 late, driver vc4 mode 1920x1080@60.000Hz, swapz=off`; 0 dropped, max interval 18.860 ms | observed 2026-11-29 |
| Case 5, KVM | The lower half of the overlay becomes solid magenta over both green and background: pixel alpha ignored, as `none` means. camera-check at the default tolerance 40: **FAIL** on the two magenta samples only, measured (222,0,232) for #ff00ff, distance 40.2; at tolerance 48 **PASS** 8 of 8. The 40.2 is the capture's low reading of saturated channels (see red and blue above), not a blend: a frame of case 3 checked against case 5's expectations fails with distances 125 to 326 | observed 2026-11-29 |
| `--frames 0 --unsupported` on HDMI-A-1 | Same answers as on the panel (table above): format, modifier, rotation refused by caps and planner, `TEST_ONLY` not reached; scale-up and scale-down refused by caps and planner, `TEST_ONLY` **ok** on a hand-built plan; plane alpha, coverage, off-screen, odd geometry accepted by all three. Only the layer count differs: `15 layers for 14 planes`, `NoPlane{layer:14,reasons:OUTPUT\|IN_USE}`. `VERDICT twoplane: PASS no frames requested, nothing presented, driver vc4 mode 1920x1080@60.000Hz, swapz=off` | observed 2026-11-29 |
| Other runs | A first default run of 1800 frames (`VERDICT twoplane: PASS 1800 frames on two planes, 1800 latched, 3598 released, 0 late, driver vc4 mode 1920x1080@60.000Hz, swapz=off`, max interval 18.786 ms), whose screenshots, because of the lag, showed only the black screen from before it; and a default run of 600 frames during which the debugfs rows above were read (same verdict line with 600 / 600 / 1198) | observed 2026-11-29 |
| Errors, dropped frames | No error line in any run; 0 dropped and 0 late in all 13 200 presented frames; no vc4 error or underrun in the kernel log; `hvs_underrun` 0 | observed 2026-11-29 |

Against the earlier results: the event accounting agrees with the panel runs of 2026-11-28 (every frame latched, every buffer released once, 0 dropped). The writeback check (`docs/observed/bcm2711-cm4-writeback.md`) gave no pixel result on this board: it ended `FAIL` because no overlay reached the TXP CRTC under the plane cap. So there is no writeback picture to compare with, and the KVM capture is the first check of pixels for BCM2711. It confirms the inferred row above that the overlay is drawn above the background, and it shows plane alpha, premultiplied, coverage and none behaving as the harness expects, on HDMI. On the DSI panel, z-order and alpha remain not seen. observed 2026-11-29

### BCM2711, read from source

Same tree and commit as the BCM2712 source table (`rpi-6.18.y`, `16ae2649dcfa`, read 2026-11-28). The board runs `6.12.47+rpt`, so details such as vertical decimation (new in 6.18) may differ. Not run.

| Item | Finding | Basis |
| --- | --- | --- |
| Generation | HVS5, `VC4_GEN_5`, compatible `brcm,bcm2711-vc5` | source |
| CRTCs, channels | 5 pixelvalves but 3 HVS channels, so at most 3 active CRTCs. pv0: channel 0 only; pv3 (VEC): channel 1 only; pv1, pv2, pv4: any of 0..2; writeback (TXP): channel 2 only. Greedy assignment in `vc4_pv_muxing_atomic_check` | source |
| Planes | 1 primary and 1 cursor per CRTC; 16 overlays shared by all non-TXP CRTCs (one allocation, so a pool, not 16 per CRTC); 32 overlays for the writeback CRTC. The code calls the counts arbitrary; the real limit is display-list space | source; "pool" reading inferred |
| zpos | Primary immutable 0, overlays 1..17 mutable, cursor 17 (on top), TXP overlays 1..33 | source |
| Alpha, blend | Plane alpha as `alpha >> 4`; blend None, Pre-multiplied, Coverage | source |
| Formats | Common list plus P030 and the 10-bit RGB formats (gen 5 and later) | source |
| Modifiers | Advertised: linear, T-tiled, SAND64 / 128 / 256. Per format: the 8 RGB formats XR24 AR24 AB24 XB24 RG16 BG16 AR15 XR15 take linear or T-tiled; NV12 / NV21 linear or SAND; P030 SAND128 only; others linear only | source |
| Scaling | Per axis NONE / PPF / TPZ; downscale up to 1.5 uses PPF, beyond that TPZ; no helper limit; driver limit on the TPZ ratio via `SCALER_TPZ0_SCALE_MASK` (0x1FFFFF); vertical decimation above 3x (6.18 only); source width up to 8191 on gen 5 | source |
| Memory | LBM 60 x 1K words, 64 handles, needed only for planes with vertical scaling; display list 4064 words shared by all channels, freed lazily | source |
| Rotation | 0, 180, reflect-X, reflect-Y; no 90/270 | source |
| Bandwidth | The load tracker is enabled for gen 4 only: on BCM2711 the load feeds the core clock request and no commit is rejected for bandwidth | source |
| Mode size | `mode_config` max 7680 x 7680; more than one connector per CRTC is `-EINVAL` | source |
| Overlay replacement | The same prediction as for BCM2712: `-EBUSY` for a second nonblocking commit before the flip event, predicted `replace_pending` false. The board measurement agrees (observed rows above) | read from source (`docs/vc4-replace-pending-source.md`) |
| Differences between the 6.12 tip and the 6.18 pin | The TPZ overflow check, vertical line skipping and the HVS5 source-width check exist at the pin and not at the tip, so the board's build decides which side applies (the board's runs showed no `-EINVAL` on downscale, only the kernel warning above) | read from source (`docs/vc4-scale-limits-source.md` §3) |
| Device tree | Which pixelvalves, TXP and outputs the CM4 / reTerminal tree enables was not read | not read |

### BCM2711, inferred

- Two real planes on one output exist (primary plus any shared overlay), as the harness showed. A shared-pool resource group like `Imx95Dpu`'s would matter only with two active outputs, which the topology run could not show (HDMI unplugged then; both outputs were driven at once later on 2026-11-28, see the row "Two active outputs"); the limiting resource would be display-list words and LBM, visible only to `TEST_ONLY`. inferred
- A z-swap check on this driver needs two overlays because the primary's zpos is immutable; the harness always skips it. inferred
- Whether the profile's scale claim should change: `TEST_ONLY` refused no scale ratio, so a cap is not evidenced by a refusal, and the kernel warns and truncates from 32:1 (finding recorded in `docs/vc4-hvs-session-2026-11-28.md`, not applied to the profile). inferred
- `MAX_FORMATS` = 32 against a plane: 49 pairs, 32 kept, 17 cut (RX12 and RA12 and all 15 non-linear pairs). inferred (`docs/vc4-formats-source.md` §4)

## STM32MP257 (LTDC)

STM32MP257F-DK (STMicroelectronics LTDC), driven over ssh. Records: `docs/observed/stm32mp257-topology.md` (2026-11-28), `docs/observed/stm32mp257.md` (first session 2026-11-27, re-run 2026-11-28), sessions A and B in `docs/stm32mp257-ltdc-session-2026-11-28.md` (the runs are dated 2026-11-27 inside it), session C in `docs/stm32mp257-ltdc-session-c-2026-11-28.md` (the KVM gate and the picture items, none run) and `docs/stm32mp257-ltdc-session-c-outputs-2026-11-28.md` (Q8 other outputs, observed; Q4 scaler layers, from source), the first scenario run in `docs/stm32mp257-board-scenarios.md` (rows A1 to A5, observed 2026-11-28) and the second run with `--trace`, rows A1 to A6, in `docs/stm32mp257-board-scenarios-2026-11-28-trace.md` (observed 2026-11-28). Source: `docs/observed/stm32mp257-source.md`, `docs/stm32mp257-ltdc-transform-source.md` and `docs/stm32mp257-ltdc-yuv-source.md`. The design with its open questions is `docs/design/stm32mp257-backend.md` (§7). The `Stm32Ltdc` notes in `crates/composition-drm/src/profile.rs` carry the later scaling measurement. The board's clock was not NTP-synchronised, so the `DATE` lines the harness printed on the board do not give the run date. **All of this is portability evidence. None of it counts toward M1, M2 or M3.**

**No picture was captured in any session, including session C and its retry, session D: the KVM could not be used (its MCP endpoint failed with HTTP 404 in every session, last tried 2026-11-30 03:07 UTC, see `docs/stm32mp257-ltdc-session-d-2026-11-30.md`; the NanoKVM's own endpoints, tried without credentials on 2026-11-29, also gave no frame, see `docs/observed/stm32mp257-kvm-alt-capture-2026-11-29.md`), so z-order, alpha and the screen colours are not verified on the physical output.** These items are therefore **not observed**: Q1 pixel colours (default run, both `--swap-z` phases, `--plane-alpha 32768`), Q6 transforms in a picture (planes 34, 42 and 49), NV12 colours on plane 42 (with `COLOR_ENCODING` and `COLOR_RANGE`), and plane-34 scaling. Session C stopped at its gate and ran none of them: no binary was copied and Weston was not stopped. Session D (2026-11-30) failed at the same gate and ran none of them either. Wherever a row below speaks about those items, it is `read from source` or `inferred`, never observed.

### STM32MP257, observed

| Item | Finding | Basis |
| --- | --- | --- |
| Kernel, driver | `6.6.129 #1 SMP PREEMPT Thu Mar 5 15:03:43 UTC 2026 aarch64`, ST OpenSTLinux Weston image `5.0.17-openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10`. `/dev/dri/card0`, the only card (`48010000.display-controller`); driver `stm` version 1.0.0 date 20170330, "STMicroelectronics SoC DRM" | observed 2026-11-27 |
| Output, mode | `HDMI-A-1` connected, the capture unit as sink. 1920x1080 @ 60.000 Hz, 148.5 MHz, htotal 2200, vtotal 1125, +hsync +vsync. Other modes: 1920x1080 59.94 / 50, 1280x720 60 / 59.94 / 50, 800x600 75, 720x400 70.08 | observed 2026-11-27 (also 2026-11-28) |
| Display client | Weston held the CRTC (XR24 1920x1080 linear on plane 34), planes 42 and 49 off. Weston was stopped for the `twoplane` runs and started again afterwards (`weston-graphical-session` and `seatd-weston` `active`, primary framebuffer allocated by weston) | observed 2026-11-27 |
| CRTCs | 1 (id 41). Properties `VRR_ENABLED`, `GAMMA_LUT`, `GAMMA_LUT_SIZE` 256. No `CTM`, `DEGAMMA_LUT` or background colour | observed 2026-11-27 |
| Planes, masks | 3: 34 Primary, 42 Overlay, 49 Overlay; `possible_crtcs` `0x1` on all. No cursor plane, no writeback connector | observed 2026-11-27 |
| Formats | Plane 34: 21 (AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 BG16 RG24 BG24 AR15 XR15 AR12 XR12 C8 YUYV YVYU UYVY VYUY). Plane 42: those plus NV12 NV21 YU12 YV12 (25). Plane 49: RGB only, 17 (up to C8). Probe prints C8 as `C8??` (not mapped by the engine) | observed 2026-11-27 |
| Modifiers | `IN_FORMATS` lists `LINEAR(0x0)` only, for every format on every plane | observed 2026-11-27 |
| zpos | Mutable range 0..2 on all three planes; defaults 0, 1, 2 | observed 2026-11-27 |
| Alpha, blend | `alpha` 0..65535 (default 65535) on all planes. **No `pixel blend mode` property**; composition-drm reports `blend [premultiplied]` as its default when the property is absent | observed 2026-11-27 |
| Whether LTDC blends premultiplied | The report was the engine's default, not read from hardware; the two-plane run was meant to check it on the KVM, which gave no picture. Sessions A and B then measured it through the output CRC: see the Q2 row below (straight alpha). `crates/composition-drm/src/profile.rs` now sets `BlendMode::Coverage` on the non-cursor planes of `Stm32Ltdc` (read from source) | inferred (unverified on a picture); superseded by the Q2 row |
| Rotation | Plane 34: rotate-0 / 90 / 180 / 270, reflect-x, reflect-y. Planes 42, 49: rotate-0, reflect-x, reflect-y. composition-drm reports and programs no transform (`transforms 0x0`) | observed 2026-11-27 |
| Colour properties | `COLOR_ENCODING` (BT.601, BT.709) and `COLOR_RANGE` on planes 34 and 42 only | observed 2026-11-27 |
| Scaling, harness run | No KMS scaling property. At 2x, `TEST_ONLY` accepted upscale and rejected downscale (all 6 candidates). 2x was the only factor in the harness run, and `TEST_ONLY` the only check | observed 2026-11-27 |
| Scaling, later measurement | Per the `Stm32Ltdc` notes in `profile.rs` (commits 3041769, 99d965d, 7966b89, `scale_probe`; the commit bodies are empty, so this follows `profile.rs`, not a raw record): downscale 0.5, 0.75 and 0.9 rejected (EINVAL) on all three planes; no upscale rejected on planes 34 and 42 up to the factor that shrinks the source to one pixel (1920 horizontally, 1080 vertically and on both axes), so 1080 is used as `max_upscale`; plane 49 accepts only 1.0. Quality, bandwidth and underrun at large factors, and factors needing a sub-pixel source, were not tried | observed 2026-11-27 (per `profile.rs`; `TEST_ONLY` only) |
| Which layers scale | Planes 34 and 42 scale, plane 49 does not. That this holds for layers 0 and 1 of the SoC in general is concluded from the one board | observed 2026-11-27 (this board); general reading inferred |
| Non-full-screen primary | The primary accepted a 384x540 window at 960,270 (second half of `--swap-z`) | observed 2026-11-27 |
| What probe shows | All three planes and one output; formats as raw. Probe omits rotation, colour properties and the CRTC properties | observed 2026-11-28 |
| Plane assignment of the two-plane harness | Layer 0 (background, XR24 1920x1080) -> primary 34 zpos 0; layer 1 (overlay, AR24 384x540 at 960,270) -> overlay 42 zpos 1; plane 49 off; `PROFILE Generic`; 3 buffers per layer. Debugfs state 4 s into the run: plane 34 `normalized-zpos` 0 and plane 42 `normalized-zpos` 1, fbs allocated by `twoplane`, 58 fps user updates each, `plane_mask=3` | observed 2026-11-27 |
| Verdict, default run | `VERDICT twoplane: PASS 600 frames on two planes, 600 latched, 1198 released, 0 late, driver stm mode 1920x1080@60.000Hz`. 0 dropped, latch interval mean 16.667 ms, max 17.446 ms; `RELEASE after the run: released 1200 of 1200 buffer uses, 0 still on screen` | observed 2026-11-27 |
| Verdict, `--swap-z` | `VERDICT twoplane: PASS 600 frames on two planes, 600 latched, 1198 released, 0 late, driver stm mode 1920x1080@60.000Hz`, with `SWAPZ at frame 300: overlay now below the background`; max interval 17.421 ms. The planner swapped by moving layers between planes (overlay onto plane 34, background onto plane 42); each plane's zpos stayed 0 and 1 | observed 2026-11-27 |
| Whether the swap reprogrammed `zpos` | It did not: concluded from the plan lines and the `normalized-zpos` values | inferred |
| Verdict, `--plane-alpha 32768 --frames 120` | `VERDICT twoplane: PASS 120 frames on two planes, 120 latched, 238 released, 0 late, driver stm mode 1920x1080@60.000Hz` (commit only, no picture) | observed 2026-11-27 |
| Verdict, `--blend coverage --frames 60` and `--blend none --frames 60` | `ERROR frame 0: validate: Plan(NoPlane { layer: 1, reasons: BLEND })` and `VERDICT twoplane: FAIL frame 0: validate: Plan(NoPlane { layer: 1, reasons: BLEND }) (1 error(s)), driver stm mode 1920x1080@60.000Hz`. The planner refused a blend mode the caps do not offer; not a driver failure | observed 2026-11-27 |
| Verdict, `--frames 0 --unsupported` | `VERDICT twoplane: PASS no frames requested, nothing presented, driver stm mode 1920x1080@60.000Hz` | observed 2026-11-27 |
| Re-run from commit 112648f | `probe`, default, `--swap-z`, `--plane-alpha 32768 --frames 120`, `--blend coverage`, `--unsupported` and `--unsupported --scaling 8,2` gave the same plans, verdicts and `UNSUPPORTED` lines; 0 dropped, 0 late; latch interval maxima 17.970 ms (default) and 17.411 ms (swap); LTDC error and underrun counters stayed 0 | observed 2026-11-28 |
| Errors, dropped frames | 0 dropped and 0 late in the committed runs; `transfer_error`, `fifo_underrun_error` and `fifo_underrun_warning` 0 during and after; no DRM or LTDC kernel message after the boot line `[drm] Initialized stm 1.0.0 20170330 for 48010000.display-controller on minor 0` | observed 2026-11-27 |
| KVM | No screenshot in sessions A and B, and none in session C (gate: HTTP 404 at 01:37 and 01:51 host UTC, 2026-11-28, so Q1, Q6, NV12 colours and plane-34 scaling did not run). Session D, 2026-11-30 03:07 host UTC: HTTP 404 again and no screenshot tool registered, so nothing ran. In the first two sessions: the KVM server failed to connect (HTTP 404 from its relay). Z-order, alpha and colours on screen are unverified. The board saw the capture unit as a 1920x1080 sink (EDID name "NanoKVM"), and Weston scanned out an active 1920x1080 XR24 buffer; what was on screen is not known | observed 2026-11-27, 2026-11-28 and 2026-11-30 (the failure and the sink); picture content unverified |
| Evidence held instead | The kernel's atomic state during the runs, the harness's event accounting, and the `EXPECT` lines for a later capture comparison | observed 2026-11-27 |
| Q2, straight or premultiplied alpha (sessions A and B) | Straight (non-premultiplied) alpha on plane 42 (AR24): `out = Cs*a + Cd*(1-a)`, `a` = pixel alpha x plane alpha, 8-bit with truncated products. Six CRC measurements fit it; the four that can tell the modes apart differ from the premultiplied value by 0x20 to 0x70. Through the output CRC, not a picture. Planes 34 and 49 were not tested | observed 2026-11-27 (CRC); the exact formula and the other planes inferred |
| Q3, scaling quality and underrun | Scaled plane-42 pictures gave a stable CRC that matched none of five nearest-neighbour or bilinear references (the 1:1 case matched all), so the scaler filters with an unknown kernel. `fifo_underrun_warning` grew only while a scaled layer was shown (about 70 to 220 per second at 1.5x to 4x), 0 for 1:1; `fifo_underrun_error` and `transfer_error` stayed 0. The h/v phase question stays open. Each commit with `ALLOW_MODESET` took 746 to 801 ms, cause not determined | observed 2026-11-27 |
| Q5, writing zpos | Crossed zpos on the fixed planes passes `TEST_ONLY` and commits, and the hardware follows it (primary at zpos 2 over an overlay at 0 gives the primary-alone CRC; with two overlays crossed the upper hides the lower). The kernel normalizes over the enabled planes only (2 and 0 became 1 and 0 with plane 49 off) | observed 2026-11-27 (CRC and debugfs) |
| Q6, transforms (CRC and `TEST_ONLY` only) | Overlay 42 accepts rotate-0 with reflect-x, reflect-y or both, and refuses rotate-180/90/270 (EINVAL). Primary 34 commits rotate-180 and the reflections; rotate-90 and rotate-270 pass `TEST_ONLY` and were **not committed** (unsafe, see the inferred list). Primary reflect-x and rotate-180, and overlay reflect-x+reflect-y, gave a CRC that changed from frame to frame; overlay reflect-x alone and every reflect-y run were stable; underrun counters stayed 0. No commit failed after a passing `TEST_ONLY`, so whether such a failure stops the display is not observed. Plane 49 transforms were never tried. **No picture, so what the transforms look like is not observed** | observed 2026-11-27 (CRC, `TEST_ONLY`); picture not observed |
| Q7, underrun under load | With CPU and memory load (load average 3.6 to 7.3) no run raised `fifo_underrun_error` or `transfer_error`, including three planes with a 4x-scaled middle plane and an AR24 top plane. Late frames (3 to 16 per 1800) happened with and without scaling. Buffers are limited by the 128 MiB CMA (`--buffers 16` failed with ENOMEM, 11 per plane worked). `TEST_ONLY` cannot predict the warnings | observed 2026-11-27 |
| Q9, NV12 and C8 | An NV12 overlay on plane 42 at 1:1 over an XR24 primary passes `TEST_ONLY` and commits; its CRC (`0x8d0f`) differs from the primary alone (`0x2fab`), so it is scanned out. NV12 on plane 49 and scaled NV12 on plane 42 are refused (EINVAL). C8 is listed on all three planes and was not tried. **Whether the NV12 colours are right is not observed** (the CRC cannot tell rounding from wrong colours) | observed 2026-11-27 (CRC); colours not observed |
| Q8, other outputs (session C) | One connector `HDMI-A-1` (id 32), one encoder (id 31) with a two-bridge chain (DSI host `dsi@48000000`, then the ADV7535 at `hdmi@3d`), one CRTC (41); no other connector in `/sys/class/drm` or the debugfs state. Device tree: LTDC, DSI and ADV7535 `okay`; `lvds@48060000`, `panel-lvds` and its backlight `disabled`. The LTDC `port` has endpoints for DSI and LVDS, so the LVDS route exists in the tree and is off; it cannot be enabled without a device-tree change. Display modules loaded: `stm_drm`, `dw_mipi_dsi_stm`, `dw_mipi_dsi`, `adv7511`, `drm_dma_helper`, `galcore`; no LVDS or panel module. Read only, Weston left running (`active` twice before and after) | observed 2026-11-28 (host UTC 01:04Z to 01:06Z) |
| Q8, `possible_crtcs` of the encoder | Not shown by sysfs or debugfs; the single CRTC and `encoder_mask=1` imply `0x1`. `modetest -e` was not run | inferred |
| Q4, firewall (RIF) properties | The LTDC node has children `l1l2`, `l3`, `rot` (RIFSC ids 119, 120, 121) and `cmn` (80). Three planes exist, so the `l3` access was granted and the layer count was not reduced | observed 2026-11-28 (properties), observed 2026-11-27 (three planes) |
| Scenario run, A1 to A4 | `scripts/board-scenarios.sh` over `tools/drm-harness` (commit eab4162), hold 30 s: A1 startup PASS (1 commit, 1 latched, planes 34 and 42, also over a kernel lease); A2 steady state PASS (1800 commits, 1800 latched, 0 dropped, 3598 released, 1 missed vblank not judged by the script); A3 stop-restart PASS (SIGTERM gave exit 143 and SIGKILL 137, each restart latched again); A4 lease loss PASS (60 frames, then `DeviceLost` once after 7889 us, buffers released). Log verdicts only | observed 2026-11-28 |
| Scenario run, A5 (first run) | **BLOCKED**: the harness printed `connector=HDMIA-1` (the Rust `Debug` name of the interface) while the kernel's sysfs name is `card0-HDMI-A-1`, so the script found no `modes` file. The sink lists four modes, so the row was blocked for the wrong reason. No modeset was attempted and no PASS is claimed. The bug was reported, not fixed, in that run | observed 2026-11-28 |
| Scenario run, A6 (first run) | There is no A6 row in that run: the runner had none | observed 2026-11-28 |
| Scenario run, pictures | Every KVM picture verdict of A1 to A5 is not observed; the hook only logged | observed 2026-11-28 |
| Scenario run, state after | Weston and seatd started again, `systemctl is-active` printed `active` twice (and again after ten seconds); `/tmp` files removed | observed 2026-11-28 |
| Second scenario run, A1 to A6 with `--trace` | `docs/stm32mp257-board-scenarios-2026-11-28-trace.md`: `scripts/board-scenarios.sh --hold 30 --trace` over the harness built from main tip `e4fc84a`, kernel `6.6.129`. Summary lines: A1 startup PASS, A2 steady-state PASS, A3 stop-restart PASS, A4 lease-loss PASS, A5 modeset PASS, A6 display-recovery FAIL (exit status 1). Counts (commits / latched / released): A1 1 / 1 / 0 (master and kernel lease); A2 1800 / 1800 / 3598, 0 dropped, 1 missed vblank (not judged by the script); A4 60 / 60 / 120 with `device_lost_events=1`; A5 111 / 111 / 218; A6 359 (358 ok, 1 error) / 358 / 712 | observed 2026-11-28 |
| Second run, A5 modeset | Runs and PASSes: `1920x1080@60 -> 1920x1080@50`, 61 commits latched before and 50 after the switch, `1920x1080@60` restored; the switch took 61863 us and the restore 69340 us; 10 modes listed. The first other mode that passed `TEST_ONLY` was the same size at 50 Hz. The sink was not looked at (no picture) | observed 2026-11-28 |
| Second run, connector name | The first-run bug (`HDMIA-1` against the kernel's `HDMI-A-1`) is gone: the harness prints `connector=HDMI-A-1` in the `output` record and the A5 result, and the script found the sysfs `modes` file. Fixed on main for this board | observed 2026-11-28 |
| Second run, A6 display-recovery | **FAIL** in both loss modes (`--loss master`, and an extra A6-only run with `--loss disable`): the loss is made and reported (`reported=true`), but buffers 5 and 6 stay `Scanning` after the loss, and the verdict says the engine did not release them. The run then relatched 177 of 177 commits with the CRTC active at the end (`crtc_active_end=true`). With `--loss master` the first attempt after the loss failed at `validate` (errno 13) and the second at `commit` (errno 22) after the master came back. So the recovery itself worked and only the check that no buffer is held failed | observed 2026-11-28 |
| Second run, A6 owner | Whether this is an engine defect (not releasing on-screen buffers when a commit is refused while the CRTC is off) or a scenario check that is too strict is not decided; `crates/composition-drm` was not read for it. Whether it is specific to LTDC is not known: there is no A6 run on another board in the record. Not fixed | not decided (inferred) |
| Second run, trace-check counts (X-03 on non-NXP hardware) | Every trace parsed strictly (`failed=0`, `trace-check` exit 0) and the script's cross-check against the harness records found no mismatch. TRACE lines / commits (ok / err) / latched / released: A1 5 / 1 (1 / 0) / 1 / 0 (master and kernel lease); A2 10799 / 1800 (1800 / 0) / 1800 / 3598; A3 TERM 5 / 1 (1 / 0) / 1 / 0 and restart 5 / 1 (1 / 0) / 1 / 0; A3 KILL 1 / 0 / 0 / 0 (header only, the killed process had not flushed) and restart 5 / 1 (1 / 0) / 1 / 0; A4 365 / 60 (60 / 0) / 60 / 120 with `device_lost` 1; A5 663 / 111 (111 / 0) / 111 / 218; A6 2150 / 359 (358 / 1) / 358 / 712. `dropped`, `latch_timeout` and `caps_changed` were 0 in every run. The trace layer parses and agrees with the harness on the ST LTDC driver; no comparison with NXP counts is made | observed 2026-11-28 |
| Second run, A3 TERM, `ROW` header | A3 TERM now exits 0 (first run 143). The `ROW` header bug 2 of the first run (header text `ROW name RESULT`, summary lines without the word `ROW`) was not looked at again; the summary lines still print `A1 startup PASS` without `ROW`, so it is still there | observed 2026-11-28 (summary lines only) |
| Second run, state and pictures | Weston and seatd `active` twice after the run, and again 11 s later; the directory under `/tmp` was removed. Every KVM picture verdict is not observed (capture fails); the hook only logged. Not a statement about M1, M2 or M3 | observed 2026-11-28 |

### STM32MP257, unsupported combinations

From `twoplane /dev/dri/card0 --frames 0 --unsupported`, 2026-11-27 (the re-run on 2026-11-28 matched). Three planes on the output.

| Combination | Capability detection | Planner | Kernel `TEST_ONLY` | Tag |
| --- | --- | --- | --- | --- |
| Format `HWL0` | refuses | `NoPlane{layer:1, FORMAT}` | not reached | observed 2026-11-27 |
| Modifier `AR24:I915_X_TILED` | refuses (linear only) | `NoPlane{layer:1, FORMAT}` | not reached | observed 2026-11-27 |
| 4 layers on 3 planes | refuses | `NoPlane{layer:3, IN_USE}` | not reached | observed 2026-11-27 |
| 2x upscale | refuses (no scaling declared); accepts with `--scaling 8,1` or `8,2` | `NoPlane{layer:1, SCALING}` by default; a plan when scaling is claimed | **ok** | observed 2026-11-27 (2x only) |
| 2x downscale | refuses; with `--scaling 8,1` refuses ("declared limits are below a factor of 2"); with `--scaling 8,2` accepts | `NoPlane{layer:1, SCALING}` by default; a plan with `--scaling 8,2` | **rejected** (EINVAL / ERANGE / ENOSPC, 6 candidates) in every case; once the caps claim it, only `TEST_ONLY` catches it | observed 2026-11-27 |
| Rotate-180 | refuses (`transforms 0x0`, though plane 34 lists rotate-180) | `NoPlane{layer:1, TRANSFORM}` | not reached | observed 2026-11-27 |
| Plane alpha 0x8000 | accepts | plan | ok | observed 2026-11-27 |
| Coverage blend | refuses (no blend property) | `NoPlane{layer:1, BLEND}` | not reached | observed 2026-11-27 |
| Off-screen, odd size and offset | accepts | plan (clipped) | ok | observed 2026-11-27 |

### STM32MP257, read from source

`STMicroelectronics/linux` branch `v6.18-stm32mp`, commit `3056405e0479`, `drivers/gpu/drm/stm/ltdc.c` read in full on 2026-11-28 (`docs/observed/stm32mp257-source.md`, which has the line numbers). The board runs `6.6.129`. `ltdc.h`, `drv.c`, the device-tree files, the binding and mainline were not read. Not run.

| Item | Finding | Basis |
| --- | --- | --- |
| Capabilities | Chosen by the hardware version register; the 4.x case (`HWVER_40100` / `40101`) sets `dynamic_zorder`, `plane_rotation`, the scaler probe and the FIFO threshold. That the MP25 reports one of these was not confirmed | source; MP25 mapping inferred |
| CRTC, encoder | 1 CRTC (`NB_CRTC`), one encoder of type `DRM_MODE_ENCODER_DPI` with a bridge | source |
| Layers | Count read from `LTDC_LCR`, clamped to `1..LTDC_MAX_LAYER` (value in `ltdc.h`, not read); a layer behind a denied firewall is not created. Primary is layer 0, the rest are overlays, no cursor plane; `possible_crtcs` 0x1 for all | source |
| Formats | RGB: ARGB8888, XRGB8888, ABGR8888, XBGR8888, RGBA8888, RGBX8888, BGRA8888, BGRX8888, RGB565, BGR565, RGB888, BGR888, ARGB1555, XRGB1555, ARGB4444, XRGB4444, C8. Interleaved YUV where the layer supports it. NV12, NV21, YUV420, YVU420 only on layers with nonzero index on MP251 / MP255 | source |
| Modifiers | `DRM_FORMAT_MOD_LINEAR` only | source |
| zpos | Mutable when `dynamic_zorder`, range `0 .. nb_layers-1`, initial value the layer index | source |
| Alpha, blend | `alpha` on every plane; no call that creates a blend-mode property | source |
| Scaling | Per layer (`LXCR_C1R_SCA`); upscale only ("Downscaling is not supported"); a layer without the scaler rejects any size mismatch; a YUV format with scaling is rejected; the factor has 12 fractional bits masked to 16 bits and no numeric cap in the code. Which layers have the scaler is a register fact, not in the source. The horizontal and vertical phase registers look cross-assigned in `ltdc_plane_update` (unverified, possibly a driver bug) | source; the register reading unverified |
| Rotation | `ROTATE_0`, `REFLECT_X`, `REFLECT_Y` on every layer; 90 / 180 / 270 on the primary only, and only with `crtc_rotation` (needs `GC2R_ROTA` and a `rotation-memory` region in the device tree; rotator registers reachable on MP255 only) | source |
| Rotation constraints | With 90 / 270 no other layer may be used; reserved buffer of at least `hdisplay*vdisplay*2*3` bytes; `vdisplay` above 1366 refused. These refusals sit in `ltdc_plane_update`, after `GCR_LTDCEN` was cleared, so the display stays stopped on that path | source |
| Bandwidth, underrun | No bandwidth accounting at check time; FIFO underrun is found by interrupts and logged ("ltdc fifo underrun: please verify display mode"); `FUT_DFT` 128; burst length from the device tree (`st,burstlen`) | source |
| Pixel clock | `pad_max_freq_hz` from match data (value not read); 5 permille clock tolerance for non-preferred modes | source (limit value open) |
| Which layers scale (Q4, session C) | No file names them: at probe `ltdc_get_caps()` reads `LTDC_L1C1R + i*LAY_OFS` per layer and sets `plane_scaling[i]` from `LXCR_C1R_SCA` (bit 31), the same in `v6.18-stm32mp` and `v6.6-stm32mp`. No per-variant table. MP251 and MP253 share one LTDC node and have no DSI, LVDS or GPU nodes; MP255 and MP257 add them, with the same scaler code. A refused `l3` firewall access removes layer 3 and the CRC but does not change which layers scale. Read from `docs/stm32mp257-ltdc-session-c-outputs-2026-11-28.md`; the fetch was by web agent without line numbers, and that the files are the pinned commits is inferred. The public reference manual was not read | source (`ltdc.c`, device-tree files, binding); identical silicon inferred |
| Both LTDC endpoints at once | The binding says the DSI and LVDS endpoints cannot be active together; on this image only DSI is enabled | source (binding, per `docs/stm32mp257-ltdc-source-full.md`); state observed 2026-11-28 |
| Reflect-x, reflect-y, 180 | All planes use `ltdc_plane_update`. Reflect-x sets `LXCR_HMEN` and starts at the last byte of the first line; reflect-y starts at the last line with a negative pitch; 180 is both and does not use the rotator. Atomic check has no rotation test. Overlays offer only rotate-0, reflect-x and reflect-y (`docs/stm32mp257-ltdc-transform-source.md`, `ltdc.c:1648-2042`, `2311-2314`; 6.6 tip `548f960c`) | source |
| 90 and 270 on the primary | `crtc_rotation` is cleared for a missing `rotation-memory` only after the property was created, so the primary still offers 90/180/270; that explains why session B's 90/270 passed `TEST_ONLY` (`ltdc.c:2263-2276`, `2774`, `2820-2826`). The refusals (buffer too small, `vdisplay` above 1366) are warnings plus a return with the controller off, and `ldev->rot_mem` is used without a null check (`ltdc.c:1738-1784`) | source; the null dereference on this board is inferred |
| Frame-to-frame CRC with reflect-x | The source does not explain it: the driver has no CRC region, programs one reload per commit and treats a reflected layer like any other. The unstable cases all include `HMEN`. A picture or the underrun counters would settle it | source; hypothesis inferred |
| YUV conversion | `LTDC_L1CYR0R` and `CYR1R` per layer, written for every YUV framebuffer from the plane's `color_encoding` and `color_range` (BT.601 and BT.709; limited and full; no BT.2020; defaults BT.601 limited). `LxPCR_YREN` is set exactly for limited range. NV12 uses `YCM_SP`. Scaling with a YUV format is refused. Coefficient words (for example BT.601 limited `0x02040199`, `0x006400D0`) are in `docs/stm32mp257-ltdc-yuv-source.md` (`ltdc.c` 782-800, 932-975, 2215-2224) | source |
| Board kernel against the 6.6 tip | The 6.6 plane path matches the 6.18 rows except compatible strings and minor items (`docs/stm32mp257-ltdc-source-diff-6.6.md`). The board's build date (2026-03-05) precedes the tip commit (2026-06-01), so it is probably not exactly `548f960c` | source (diff), observed 2026-11-27 (board); revision inferred |
| Not read | Mainline `ltdc.c`, the device tree, the `LTDC_MAX_LAYER` value in `ltdc.h`, `drv.c` | not read |

### STM32MP257, inferred

- Two hardware planes on one output exist because all planes share the one CRTC; the harness confirmed it on this board (planes 34 and 42). 90 / 270 rotation would exclude a second plane. inferred
- `TEST_ONLY` covers the scaling rules (in `atomic_check`). The rotation buffer-size and 1366 checks are in `ltdc_plane_update`, past `TEST_ONLY`, so `TEST_ONLY` can pass and the commit then leave the display stopped. Not run on the board. inferred
- Underrun cannot be seen before commit: a combination that passes `TEST_ONLY` can still underrun. inferred
- Predicted transform pictures, from `ltdc.c`: for the eight-bar pattern of `plane_commit`, reflect-x and rotate-180 on the primary and reflect-x on an overlay read black, blue, red, magenta, green, cyan, yellow, white; reflect-y is invisible on vertical bars. These are predictions, not pictures. inferred
- Predicted NV12 colours: with the coefficient model (scale 1/256), BT.601 limited, flat red, green and blue come out near (255,0,0), (0,255,1) and (0,0,255) within about 2 levels. The model and rounding are not in the source, and the current `COLOR_ENCODING` and `COLOR_RANGE` values on plane 42 were never recorded. inferred
- Session C changed no conclusion that depended on a picture. The Q1 prediction from the CRC result (opaque regions pass; translucent regions follow straight alpha, so a premultiplied buffer comes out too dark) is untested on a picture. inferred
- A backend needs one output and no output selection on this image: the encoder is one DSI bridge chain with one connector, and the LVDS route is disabled in the device tree. inferred
- Plane-34 scaling was measured at `TEST_ONLY` only (see the later-measurement row); no scaled picture of it exists. Which layers scale is a register value, so other boards or boot-chain settings are not covered. inferred
- Primary rotate-90 and rotate-270 must not be claimed or committed on this board: they pass `TEST_ONLY`, the refusals sit after the controller is disabled, and a missing `rotation-memory` leaves a null pointer. inferred
- A1 to A4 passing says the harness and the DRM backend behave on the LTDC driver, nothing more: A5 was blocked by a connector-name bug, A6 had no row, and no picture was judged. inferred
- The profile in `profile.rs` (upscale to 1080, no downscale, primary and first overlay) is consistent with the observed rows above; YUV scaling is not modelled and is left to `TEST_ONLY`. inferred

## NXP i.MX8M Plus (LCDIFv3)

SoW §5.3, "a contrasting design". This is §5.3 work, outside M1-M3, and it claims no milestone. The first board results (Atmark Armadillo-X2, 2026-11-28) are in the subsection "i.MX8M Plus, observed" below; they take precedence over the source rows where they overlap. The two source subsections stay desk study: every row in them is `read from source` or `inferred`, and each points at `docs/imx8mp-lcdif-source.md`, which has the file and line references and the trees read (mainline Linux at `f4585067150b`; NXP `linux-imx` `lf-6.6.52-2.2.2`, of which only `lcdifv3-plane.c` was read, so vendor CRTC, DT and GPU code are unread). Nothing in those two source subsections is a measured or timing claim.

### i.MX8M Plus, observed

Atmark Armadillo-X2, read and swept over ssh on 2026-11-28. Record: [`docs/imx8mp-x2-board.md`](imx8mp-x2-board.md); raw dumps in [`docs/observed/imx8mp-x2-2026-11-28/`](observed/imx8mp-x2-2026-11-28/). SoW §5.3 work, outside M1-M3; **no milestone is claimed**. Only results dated 2026-11-28 in the board note appear here.

| Item | Finding | Basis |
| --- | --- | --- |
| Board, kernel | Atmark-Techno Armadillo-X2 (i.MX8M Plus rev 1.1), kernel `6.12.105-0-at`, Armadillo Base OS 3.24-at.3 ([board note](imx8mp-x2-board.md)) | observed 2026-11-28 |
| Driver | `imx-drm` 1.0.0, CRTCs from `imx-lcdifv3` / `imx-lcdifv3-crtc`. The note reads this as Atmark's vendor kernel with NXP's display stack, not mainline `imx-lcdif` (that reading is inferred there) ([board note](imx8mp-x2-board.md)) | observed 2026-11-28 |
| Planes | One primary plane per CRTC (two CRTCs, two planes). No overlay, no cursor ([board note](imx8mp-x2-board.md)) | observed 2026-11-28 |
| zpos | Present, immutable, range `0..=0`, value 0 ([board note](imx8mp-x2-board.md)) | observed 2026-11-28 |
| Formats | Seven: XR24 AR24 RG16 XB24 AB24 AR15 XR15. No `IN_FORMATS` property and `DRM_CAP_ADDFB2_MODIFIERS` = 0, so no modifier is listed ([board note](imx8mp-x2-board.md)) | observed 2026-11-28 |
| Plane alpha, blend | No `alpha` and no `pixel blend mode` property: plane alpha false ([board note](imx8mp-x2-board.md)) | observed 2026-11-28 |
| Scaling | None: a scaled primary is refused by `TEST_ONLY` with `ERANGE` ([board note](imx8mp-x2-board.md)) | observed 2026-11-28 |
| Primary position, size | Accepted only full-screen at (0,0) ([board note](imx8mp-x2-board.md)) | observed 2026-11-28 |

Not measured, pending later board sessions (the board note has no result for any of these):

| Item | Status | Basis |
| --- | --- | --- |
| Framebuffer pitch change, committed with and without `ALLOW_MODESET` | not measured | pending |
| `TEST_ONLY` of RG16, XB24, AB24, AR15 and XR15 without the modifier flag (only XR24 and AR24 were tried that way) | not measured | pending |
| Whether AR24 / AB24 alpha changes the KVM picture | not measured | pending |
| SoW §10 scenarios A1-A6 on this single-plane target | not measured | pending |

The source rows below were written before the board run. They agree with the observed rows on one primary, no overlay, no scaling, immutable zpos 0 and no alpha property. The mainline format row (no alpha-channel format) does not describe this kernel, which lists AR24, AB24 and AR15 as the vendor plane file does.

### i.MX8M Plus, read from source

| Item | Finding | Basis |
| --- | --- | --- |
| Instances, outputs | Three LCDIF nodes in `imx8mp.dtsi`, all disabled in the SoC file: `lcdif1` to MIPI DSI, `lcdif2` to the LDB (LVDS), `lcdif3` to the HDMI block. One endpoint each, so a CRTC drives one fixed output. Mainline binds each node as its own DRM device with one CRTC (`docs/imx8mp-lcdif-source.md` §1) | read from source |
| Planes per CRTC | Mainline registers one primary plane and no cursor or overlay plane; the driver struct has a single `primary` (§2) | read from source |
| Formats | Mainline: RGB565, RGB888, XBGR8888, XRGB1555, XRGB4444, XRGB8888, packed YUYV, YVYU, UYVY, VYUY; no alpha-channel format, no planar YUV. Vendor plane file: adds ARGB8888, ABGR8888, ARGB1555; no YUV (§3, §9) | read from source |
| Modifiers | Linear only, mainline and vendor plane file (§3, §9) | read from source |
| Scaling | Plane check demands no scaling (`DRM_PLANE_NO_SCALING`), mainline and vendor plane file. The vendor plane must also sit at CRTC position (0,0) (§4, §9) | read from source |
| Alpha, blend, zpos | Mainline creates no alpha, blend-mode or zpos property. The vendor plane file creates an immutable zpos of 0 and no alpha property (§4, §9) | read from source |
| Vblank, latch | The new address is written, then `SHADOW_LOAD_EN` is set at flush; the `VS_BLANK` interrupt counts as a vblank only once the hardware has cleared that bit. A DRM vblank event completes the flip. No fence or other frame-done register is used (§5) | read from source |
| Framebuffer memory | GEM DMA helpers, so contiguous buffers; 36-bit DMA mask; 16-bit pitch field; no IOMMU referenced by the LCDIF nodes (§6) | read from source |
| 2D blitter, PXP | The mainline PXP driver matches only i.MX6ULL and i.MX7D, and `imx8mp.dtsi` has no PXP node. The SoC file has a `gpu2d` Vivante node next to `gpu3d`; its blit abilities are not stated there (§7) | read from source |
| Not read | Vendor CRTC code, register layer and DT nodes; `gpu-viv` and g2d; which LCDIFs can run together and share pixel clocks (Open questions) | not read |

### i.MX8M Plus, inferred

- One plane per CRTC with no scaling, alpha or zpos means no overlay assignment is possible. Every layer but one must be composed into the primary buffer. inferred (§2, §4, §8)
- The primary buffer must be contiguous linear memory in one of the listed formats, so whatever composes (CPU, GPU, `gpu2d` or another processor) must write into such memory. inferred (§6, §8)
- Scan-out is latched at the vblank after flush and the old buffer is free only after the flip event; this fits the existing release-on-event model but is read from code, not run. inferred (§5)
- Whether `gpu2d` could blend for composition depends on the vendor tree, which is unread. inferred (open)

### Consequences for this project

With one plane per CRTC and no scaling, alpha or zpos, the planner has nothing to assign to an overlay: all but one layer fall back to composition into the primary frame. Route 3 of SoW §5.3, an M7 software blend into an A53-produced frame before scan-out, is pre-composition. It is not a hardware overlay and not an M1 deliverable. `docs/imx8mp-route3-precomposition.md` is a design note (inferred, not implemented) on the interface and buffer ownership it would need; it makes no timing claim and is not counted as a hardware-overlay row. A host test of the fall-back behaviour, `crates/composition-core/tests/imx8mp_single_plane.rs`, was still in review when this section was written and is not cited as evidence here.

## Rockchip RK3588 (VOP2, NanoPC-T6)

FriendlyElec NanoPC-T6, Linux, driven over ssh with the repository's `probe`, `props`, `scale_probe`, `kms_sweep`, `zpos_probe` and `rotation_probe`. Records: `docs/rk3588-vop2-session-2026-11-28.md` (topology, formats, sweep to 7), `docs/rk3588-vop2-session-sweep-2026-11-28.md` (sweep 1 to 8), `docs/rk3588-vop2-zpos-session-2026-11-28.md`, `docs/rk3588-vop2-session-rotation-2026-11-28.md`, `docs/observed/rk3588-topology.md`, `docs/observed/rk3588-props.md` (properties, scale), the scenario run in `docs/linux-board-scenarios.md` (observed 2026-11-27) and the m2scene runs in `docs/observed/rk3588-metrics-2026-11-29.md` (observed 2026-11-29). Source: `docs/rk3588-vop2-formats-source.md`, `docs/rk3588-vop2-scale-transform-source.md`, `docs/rk3588-vop2-window-assign-source.md`, `docs/rk3588-kernel-compare.md`. Design and open questions: `docs/design/rk3588-backend.md` §5. Dates are host UTC. Nothing held DRM master, so no display manager was stopped. **All of this is portability evidence. None of it counts toward M1, M2 or M3.** Every request in the sessions of 2026-11-28 was `TEST_ONLY`; no frame was committed or shown in them. Frames were committed only in the scenario run of 2026-11-27 and in the m2scene runs of 2026-11-29.

### RK3588, observed

Kernel `6.18.55-current-rockchip64` (Armbian), driver `rockchip` 1.0.0 on `card0`; HDMI-A-1 connected at 1920x1080@60 on CRTC 81, HDMI-A-2 disconnected, CRTC 82 inactive (observed 2026-11-28).

| Item | Finding | Basis |
| --- | --- | --- |
| Device and outputs | `/dev/dri/card0` driver `rockchip`; `card1` is `panthor` (GPU only). 2 CRTCs (81 `video_port0`, 82 `video_port1`), HDMI-A-1 connected, HDMI-A-2 not | observed 2026-11-28 (`docs/observed/rk3588-topology.md`, `docs/rk3588-vop2-session-2026-11-28.md`) |
| Planes | 8: ids 33, 39, 45, 51 (Cluster0-3) and 57, 63, 69, 75 (Esmart0-3), one window each. No plane for a Cluster `win1` or an Esmart second area: 8 planes, not 12. `support-multi-area` is a vendor 6.1 device-tree option and was not tested | observed 2026-11-28 (plane count, `docs/rk3588-vop2-session-2026-11-28.md` Q8); vendor option read from source |
| Plane types | Cluster0 (33) and Cluster1 (39) Primary, the other six Overlay | observed 2026-11-28 (`docs/observed/rk3588-props.md`) |
| `possible_crtcs` | Plane 33 `0b01`, plane 39 `0b10` (CRTC 82 only, so it cannot drive the connected output), the six others `0b11` | observed 2026-11-28 (`docs/observed/rk3588-props.md`) |
| Planes usable on CRTC 81 | 7 (all but plane 39), plane 33 the primary | observed 2026-11-28 (`docs/rk3588-vop2-session-sweep-2026-11-28.md`) |
| How a profile tells Cluster from Esmart | Not by a property or a name: no plane has a name or vendor property. By `IN_FORMATS`: a listed Arm AFBC modifier (vendor byte 0x08) means Cluster, otherwise Esmart. Rotation gives the same split independently: a plane that accepts rotate-90 is Cluster, one that accepts only rotate-0 and reflect-y is Esmart. Plane `type` is not usable. Object id order is a weak hint only | observed 2026-11-28 (property sets, `IN_FORMATS`, rotation results); the rule is inferred (`docs/rk3588-vop2-session-2026-11-28.md` Q3, `docs/rk3588-vop2-session-rotation-2026-11-28.md`) |
| Properties per plane | `CRTC_*`, `SRC_*`, `FB_ID`, `CRTC_ID`, `IN_FENCE_FD`, `IN_FORMATS`, `alpha`, `pixel blend mode`, `rotation`, `type`, `zpos`. No scaling-filter, colour-encoding, colour-range or vendor property | observed 2026-11-28 (`docs/observed/rk3588-props.md`) |
| CRTC properties | `ACTIVE`, `MODE_ID`, `OUT_FENCE_PTR`, `GAMMA_LUT`, `GAMMA_LUT_SIZE` (1024), `VRR_ENABLED` | observed 2026-11-28 (`docs/observed/rk3588-props.md`) |
| Cluster `IN_FORMATS` | 14 formats (XR30 XB30 XR24 AR24 XB24 AB24 RG24 BG24 RG16 BG16 YU08 YU10 YUYV Y210) under each of 9 Arm AFBC 16x16 modifiers = 126 pairs per plane; no linear pair listed; identical on planes 33, 39, 45, 51 | observed 2026-11-28 (`docs/rk3588-vop2-session-2026-11-28.md` Q1); the flag names of the modifier values are inferred from the encoding |
| Esmart `IN_FORMATS` | 21 formats (XR24 AR24 XB24 AB24 RG24 BG24 RG16 BG16 NV12 NV21 NV16 NV61 NV20 NV24 NV42 NV30 NV15 YVYU VYUY YUYV UYVY), linear only = 21 pairs; no 10-bit RGB | observed 2026-11-28 (`docs/rk3588-vop2-session-2026-11-28.md`) |
| Blob order | Modifier-major; the probe's 32 kept Cluster pairs are the first 14 + 14 + 4 of that order | observed 2026-11-28 (`docs/rk3588-vop2-session-2026-11-28.md` Q1) |
| `MAX_FORMATS` = 32 against Cluster planes | The 32 kept are all 14 formats under plain `AFBC(16x16)`, all 14 under `AFBC(16x16\|SPARSE)`, and the first 4 under `YTR`. Esmart (21) loses nothing. The 94 cut pairs are arithmetic from the observed 126 | observed 2026-11-28 (126 pairs, order); 94 inferred (`docs/rk3588-vop2-session-2026-11-28.md` Q1) |
| Linear on a Cluster plane | Not listed, yet accepted: ten formats (XR24 AR24 XB24 AB24 RG24 BG24 RG16 BG16 YUYV Y210) with linear gave `addfb=ok test_only=ok`; XR30 and XB30 with linear gave `EINVAL` at ADDFB. All 108 buildable listed AFBC pairs passed. On an Esmart plane the list is enforced: 9 buildable unlisted AFBC pairs got `test_only=EINVAL`. A client following `IN_FORMATS` strictly cannot place a linear buffer on a Cluster plane | observed 2026-11-28, `TEST_ONLY` (`docs/rk3588-vop2-session-2026-11-28.md` Q1, `docs/observed/rk3588-props.md`) |
| Rotation, what planes accept | `TEST_ONLY` per plane (56 requests, 29 ok, 27 refused). Planes 33, 45, 51: rotate-0, rotate-90, rotate-270, reflect-x, reflect-y, rotate-90+reflect-x, reflect-x+reflect-y accepted; **rotate-180 refused (`EINVAL`)**, a 180 turn as reflect-x + reflect-y accepted. Planes 57, 63, 69, 75: only rotate-0 and reflect-y accepted. Plane 39 not measured (no active CRTC reachable). The `rotation` property itself shows only the current value `rotate-0` on all eight planes. Nothing was committed, so the visible effect of a rotation is not measured | observed 2026-11-28 (`docs/rk3588-vop2-session-rotation-2026-11-28.md`) |
| zpos | `range 0..=7`, mutable, on every plane (also the plane that reaches CRTC 82 only). Live values at dump time, ids 33 39 45 51 57 63 69 75: 0 1 2 3 0 1 6 7 | observed 2026-11-28 (`docs/observed/rk3588-props.md`, `docs/rk3588-vop2-zpos-session-2026-11-28.md`) |
| zpos on equal values, one CRTC | Planes 33 and 45 with zpos 0, 0: `TEST_ONLY` accepted, as it did for 0, 1. The stacking order the hardware produces is not measured (no commit) | observed 2026-11-28 (`docs/rk3588-vop2-zpos-session-2026-11-28.md`) |
| zpos global or per CRTC | Not measured: only one CRTC was active, so the cross-CRTC case printed no line. The single 0..=7 range on every plane neither shows nor excludes per-CRTC normalisation | observed 2026-11-28 (range); global-versus-per-CRTC not measured (`docs/rk3588-vop2-zpos-session-2026-11-28.md`) |
| Plane alpha, blend modes | `alpha` 0..=65535 (65535); `pixel blend mode` {None, Pre-multiplied, Coverage} on every plane. Default is None on Esmart0 and Esmart1, Pre-multiplied elsewhere (state, not identity) | observed 2026-11-28 (`docs/observed/rk3588-props.md`) |
| Upscale limit | 8x exactly on both axes and both together, on Cluster0, Cluster2, Cluster3 and Esmart0-3 (12x rejected, bisection to 8.0039 rejected, errno 34). Cluster1 (39) not tested | observed 2026-11-28, `TEST_ONLY` (`docs/observed/rk3588-props.md`) |
| Downscale limit | 0.9, 0.75 and 0.5 accepted on h, v and both on every tested plane; 0.5 is the smallest the tool tries, so no limit was found. Below 0.5: not measured | observed 2026-11-28, `TEST_ONLY` (`docs/observed/rk3588-props.md`) |
| Simultaneous windows on one CRTC (`TEST_ONLY`) | 1920x1080 linear full-screen planes at 1:1, distinct ascending zpos, primary 33 lowest, candidates 33 45 51 57 63 69 75. A sample of sets per k (`--sets 4`, five sets per k for k = 2 to 4): all sampled sets of k = 1 to 4 accepted; every sampled set of k = 5 and 6 (five per k) and the single k = 7 set refused with `EINVAL`. Eight windows cannot be built on this CRTC (7 candidates). The sets are a sample, not every subset. The cause of the k = 5 refusal is not identified; smaller windows, other formats and a second CRTC are not measured | observed 2026-11-28, `TEST_ONLY` (`docs/rk3588-vop2-session-sweep-2026-11-28.md`, `docs/rk3588-vop2-session-2026-11-28.md` Q6) |
| Scenario run, committed frames | Rows A1 to A4 passed on planes 57 and 63 (A2: 1800 frames, 0 dropped); A5 modeset BLOCKED. Flip event timing was not recorded in this run and `replace_pending` was not measured. The m2scene runs of 2026-11-29 also committed frames on planes 57 and 63: five runs, every commit latched (301 of 301 three times, 1801 of 1801, 6001 of 6001), 0 dropped | observed 2026-11-27 (`docs/linux-board-scenarios.md`, "NanoPC-T6 (RK3588)"); observed 2026-11-29 (`docs/observed/rk3588-metrics-2026-11-29.md`) |
| Display client | Kernel fbcon only (fb 90, XR24, 1920x1080, modifier 0, on `Cluster0-win0`); no compositor, no DRM master holder | observed 2026-11-28 (`docs/observed/rk3588-topology.md`) |
| Board state afterwards | No display manager is installed; the guard stopped nothing and the board was left as found | observed 2026-11-28 (`docs/rk3588-vop2-session-sweep-2026-11-28.md`) |

### RK3588, read from source

Mainline Linux v6.18 (commit `7d0a66e4bb9081d75c82ec4957c50034cb0ea449`); the running-kernel stand-in is tag `v6.18.55` (`docs/rk3588-kernel-compare.md`). The vendor 6.1 tree is not the running kernel. Not run.

| Item | Finding | Basis |
| --- | --- | --- |
| Window table | 4 Cluster and 4 Esmart windows, one `win0` each, no `win1` entry | read from source (`docs/rk3588-vop2-formats-source.md`, `docs/rk3588-kernel-compare.md` row 1) |
| Plane types | The mainline table marks all four Clusters Primary; the driver turns Cluster2 and Cluster3 into overlays when it assigns primaries (the board shows that result) | read from source (`docs/rk3588-vop2-formats-source.md`) |
| Kernel against the source rows | Mainline v6.18 against v6.18.55: the plane-limit rows (windows, plane types, masks, formats, modifiers, zpos, scale check, source size, rotation, layer budget) are identical; only the layer-select ordering across ports and an output-format helper changed | read from source (`docs/rk3588-kernel-compare.md`); the board version string is observed 2026-11-28 |
| Armbian patches under `drivers/gpu/drm/rockchip/` | The `rockchip64-6.18` patch directory of `armbian/build` at `95e9c374c47b` has no patch that changes `rockchip_drm_vop2.c`, `rockchip_vop2_reg.c` or `rockchip_drm_vop2.h`; its only change under that directory is a 64-bit DMA mask in `rockchip_drm_drv.c`. The commit the board's kernel was built from and other patch directories were not read | read from source 2026-11-30 (`docs/rk3588-kernel-compare.md`, `docs/rk3588-armbian-vop2-patches.md`); that the rows above are therefore unaltered is inferred there |
| Linear on Cluster | `rockchip_vop2_mod_supported` returns true for linear on RK3588, 10-bit RGB needs AFBC; blob order is the driver's array order, the kernel does not promise linear first | read from source (`docs/rk3588-vop2-formats-source.md`) |
| Rotation offered | Cluster: ROTATE_90, ROTATE_270, REFLECT_X, REFLECT_Y (no 180). Esmart: REFLECT_Y only. No test of modifier, format, size or scale in `atomic_check`. The board agrees (see observed) | read from source (`docs/rk3588-vop2-scale-transform-source.md` §3) |
| Scale, kernel check | `min_scale` 1/8 and `max_scale` 8 for every window, not dependent on class, format, modifier or rotation. The per-window table fields (Cluster 4, Esmart 8) are read by no line of `rockchip_drm_vop2.c` | read from source (`docs/rk3588-vop2-scale-transform-source.md` §1) |
| Cluster scale beyond 4x | The table says 4, the kernel check accepts 8, and the upscale measurement stopped at 8 (observed 2026-11-28, `TEST_ONLY`, `docs/observed/rk3588-props.md`); picture quality is not judged | read from source; inferred (`docs/rk3588-vop2-scale-transform-source.md` §5) |
| Source size | At most 4096x4320 for every window (mainline); the vendor tree says 4096x7680 | read from source (`docs/rk3588-vop2-formats-source.md`, `docs/rk3588-kernel-compare.md` row 10) |
| Per-CRTC layer budget | `nlayers = 8 / active ports`, `-EINVAL` above (mainline). With two active ports that is 4 per CRTC, which fits the refusal at 5; whether the board counts two ports with one output connected was not read from its device tree. No bandwidth or line-buffer check was found in atomic check, so a `TEST_ONLY` pass says nothing about underflow | read from source (`docs/rk3588-kernel-compare.md` row 12, `docs/rk3588-vop2-window-assign-source.md`); the fit with the refusal at 5 is inferred |
| Equal zpos, tie break | The DRM core sorts the planes of a CRTC by zpos, breaks ties by plane object id and numbers them from 0, so equal values are not an error on this path | read from source (`docs/rk3588-vop2-window-assign-source.md`) |
| Overlay flip and latch | The driver stores the commit's event after it sets the port's config-done bit; the interrupt handler sends the flip event at the first frame-start interrupt where that bit is clear. A second nonblocking commit before the first event has no driver handling; `-EBUSY` from the generic helper (`stall_checks`) is expected. The layer-config wait changed between v6.18 and v6.18.55 | read from source (`docs/rk3588-vop2-flip-source.md`, `docs/rk3588-vop2-layer-wait-source.md`, `docs/drm-pending-commit-source.md` §1.1 for the helper's `-EBUSY`); that the helper's answer applies to VOP2 unchanged, and the "Latched" mapping, are inferred |

### RK3588, inferred

- Eight windows on one CRTC are probably not possible while two ports are counted; eight windows spread over two CRTCs need a second active output, which this board did not have. inferred (`docs/rk3588-vop2-session-summary-2026-11-29.md` Q4)
- A profile must not assume rotate-180 on a Cluster plane (refused 2026-11-28, see observed); the Rk3588 profile's transform claim should be checked against that result. inferred (`docs/rk3588-vop2-session-rotation-2026-11-28.md`)
- Findings for composition-core, recorded and not changed: a Cluster plane needs `MAX_FORMATS` >= 126 to show every pair (126 observed 2026-11-28, the cut arithmetic is inferred), and `MAX_PLANES` = 16 is not reached by 8 planes. Both are owner decisions. inferred

### RK3588, not measured

- `replace_pending` on an overlay (no `pending_probe` run exists) and flip event timing in the `TEST_ONLY` sessions: not measured. Latch counts on overlay planes 57 and 63 are in the scenario run of 2026-11-27 and the m2scene runs of 2026-11-29 (rows above).
- Equal zpos on a real commit, and zpos across two CRTCs: not measured.
- Windows beyond 4 with smaller sizes or other formats, and the cause of the k = 5 refusal: not measured.
- Downscale below 0.5; rotation on plane 39; the visible effect of any rotation: not measured.

## Sources

### External sources

- https://github.com/nxp-imx/linux-imx/tree/6e694eda40aabd6671fca82b5416dbd76beeebb9/drivers/gpu/drm/imx/dpu95
- https://github.com/nxp-imx/linux-imx/blob/6e694eda40aabd6671fca82b5416dbd76beeebb9/arch/arm64/boot/dts/freescale/imx95.dtsi
- https://github.com/torvalds/linux/tree/master/drivers/gpu/drm/imx/dc
- https://www.mail-archive.com/dri-devel@lists.freedesktop.org/msg570400.html
- https://mid.mail-archive.com/dri-devel@lists.freedesktop.org/msg612534.html
- https://github.com/zephyrproject-rtos/zephyr/blob/main/drivers/display/display_socionext_dpu.c
- https://github.com/zephyrproject-rtos/zephyr/blob/main/dts/arm/nxp/imx/nxp_imx95_m7.dtsi
- https://docs.zephyrproject.org/latest/boards/nxp/imx95_evk_15x15/doc/index.html
- https://gerrit.automotivelinux.org/gerrit/projects/src%2Fdrm-lease-manager/branches/
- `drm-lease-manager/lease-manager.c`, `drm-lease-manager/main.c`, `libdlmclient/dlmclient.h`, `README.md`, `doc/configuration-guide.md` on that branch
- https://github.com/torvalds/linux/tree/f4585067150b85e33f60876149a6e742928da75e/drivers/gpu/drm/mxsfb (`lcdif_drv.c`, `lcdif_kms.c`, `lcdif_regs.h`) and `arch/arm64/boot/dts/freescale/imx8mp.dtsi` at that commit
- https://github.com/nxp-imx/linux-imx/blob/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/drivers/gpu/drm/imx/lcdifv3/lcdifv3-plane.c (tag `lf-6.6.52-2.2.2`; the only vendor file read)
- https://git.toradex.com/linux-toradex.git, branch `toradex_ti-linux-6.6.y`, commit `9764efd3fe8e5f3fa04045919296c102acd7517e` (`drivers/gpu/drm/tidss/`, `arch/arm64/boot/dts/ti/`), read for the AM62P rows; mainline Linux tag `v6.12`, commit `adc218676eef25575469234709c2d87185ca223a`, and TI `ti-linux-6.6.y` at `a7758da17c2807e5285d6546b6797aae1d34a7d6`, as the AM62P studies pin them
- https://git.toradex.com/device-tree-overlays.git, branch `toradex_ti-linux-6.6.y`, commit `c93543ff886bd467219464c3cefabe8ed97d9464`; https://git.toradex.com/meta-toradex-ti.git, branch `scarthgap-7.x.y`, commit `fe6bdf3e93d72426650326978852e3c2c7a08762`; Zephyr `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`

### Repository records

Only files that exist in this repository. The records are grouped by platform; each platform's section above names the ones it rests on.

- i.MX95: `docs/imx95-probe-2026-11-28.txt`, `docs/imx95-dpu-source-6.6.md`, `docs/observed/imx95-irq-2026-11-28.md`, `docs/observed/imx95-scenarios-2026-11-28.md`
- i.MX8M Plus: `docs/imx8mp-lcdif-source.md`, `docs/imx8mp-x2-board.md`
- STM32MP257: `docs/observed/stm32mp257-topology.md`, `docs/observed/stm32mp257.md`, `docs/observed/stm32mp257-source.md`, `docs/stm32mp257-ltdc-session-2026-11-28.md`
- TI AM62P (source studies only): `docs/am62p-dss-source.md`, `docs/am62p-dss-gobit-source.md`, `docs/am62p-dss-sharing-source.md`, `docs/am62p-dt-source.md`, `docs/am62p-r5f-remoteproc-source.md`, `docs/am62p-torizon-boot-source.md`, `docs/am62p-zephyr-upstream-source.md`, `docs/twoplane-backend.md`, `docs/m3-am62p-test-plan.md`; later studies taken by single rows: `docs/am62p-dss-limits-source.md`, `docs/am62p-dss-irq-source.md`, `docs/am62p-r5f-trace-buffer-source.md`, `docs/am62p-r5f-reload-source.md`; named as stale in part: `docs/am62p-imx95-matrix.md`
- RK3588: `docs/rk3588-vop2-session-2026-11-28.md`, `docs/rk3588-vop2-session-sweep-2026-11-28.md`, `docs/rk3588-vop2-zpos-session-2026-11-28.md`, `docs/rk3588-vop2-session-rotation-2026-11-28.md`, `docs/rk3588-vop2-session-summary-2026-11-29.md`, `docs/linux-board-scenarios.md`, `docs/observed/rk3588-topology.md`, `docs/observed/rk3588-props.md`, `docs/observed/rk3588-metrics-2026-11-29.md`, `docs/rk3588-vop2-formats-source.md`, `docs/rk3588-vop2-scale-transform-source.md`, `docs/rk3588-vop2-window-assign-source.md`, `docs/rk3588-vop2-flip-source.md`, `docs/rk3588-vop2-layer-wait-source.md`, `docs/drm-pending-commit-source.md`, `docs/rk3588-kernel-compare.md`, `docs/rk3588-armbian-vop2-patches.md`, `docs/design/rk3588-backend.md`
- Raspberry Pi HVS (BCM2712, BCM2711): `docs/observed/bcm2712-topology.md`, `docs/observed/bcm2712.md`, `docs/observed/bcm2711-cm4-topology.md`, `docs/observed/bcm2711-cm4.md`, `docs/observed/bcm2711-cm4-writeback.md`, `docs/observed/vc4-hvs-source.md`, `docs/vc4-hvs-session-2026-11-28.md`, `docs/vc4-hvs-session-rpi5-scale-2026-11-28.md`, `docs/vc4-hvs-session-rpi5-modes-2026-11-28.md`, `docs/vc4-hvs-session-cm4-scale-2026-11-28.md`, `docs/vc4-hvs-session-cm4-pending-basic-2026-11-28.md`, `docs/vc4-hvs-session-cm4-pending-2026-11-29.md`, `docs/observed/bcm2712-load-2026-11-28.md`, `docs/observed/bcm2712-two-outputs-2026-11-28.md`, `docs/observed/bcm2711-cm4-load-2026-11-28.md`, `docs/observed/bcm2711-cm4-load-2026-11-30.md`, `docs/observed/bcm2711-cm4-two-outputs-2026-11-28.md`, `docs/observed/bcm2711-cm4-in-formats-2026-11-28.md`, `docs/observed/bcm2712-recheck.md`, `docs/bcm2712-plane-count-source.md`, `docs/bcm2712-hdmi-limits-source.md`, `docs/vc4-formats-source.md`, `docs/vc4-scale-limits-source.md`, `docs/vc4-replace-pending-source.md`, `docs/vc4-rk-kernel-compare.md`, `docs/design/hvs-backend.md`
