# Stm32Ltdc profile claims against the other composition-drm profiles

Date of this comparison: 2026-11-29. Written from the repository only
(`crates/composition-drm/src/profile.rs`, `profile/rk3588.rs`, `profile/vc4.rs`
and the documents named below). Nothing was run and no board was touched, so
this file adds no observation of its own. It is portability evidence and does
not count toward M1, M2 or M3.

## Which profiles exist

`DriverProfile` has `Generic`, `Imx95Dpu`, `Stm32Ltdc`, `Rk3588Vop2`,
`Vc4Hvs5` (BCM2711) and `Vc4Hvs6` (BCM2712). **There is no i.MX8M Plus
profile**: that SoC is only a source study
([`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md)), so it has no column.
`Generic` adds nothing to what KMS reports and has no column either.

## Tags

Each STM32 cell ends in one tag:

- **observed 2026-11-27 or 2026-11-28**: seen on the STM32MP257F-DK, through KMS or `TEST_ONLY`, in
  [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (observed
  2026-11-28) or
  [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (observed 2026-11-27).
- **read from source** (notes read 2026-11-29): stated by the ST kernel source, summarised in
  [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) and
  [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md); not run.
- **inferred**: concluded, neither seen nor stated.

The other columns are copied from the profile documentation and the observed
files of the respective SoC, with the same tag the source file gives. They are
not re-verified here. The `TEST_ONLY` and `IN_FORMATS` facts are what the
profile *adds or keeps*, not the full hardware.

## Comparison

"KMS" means the profile leaves the value as KMS reported it.

| Row | Stm32Ltdc (STM32MP257) | Imx95Dpu | Rk3588Vop2 | Vc4Hvs5 / Vc4Hvs6 |
|---|---|---|---|---|
| Plane count | 3 on one CRTC: observed 2026-11-28 ([topology](platform-capabilities.md#stm32mp257-ltdc)); count read from `LTDC_LCR`: read from source | 6 per output (7 planes, 2 CRTCs): observed 2026-11-28 ([platform-capabilities](platform-capabilities.md)) | 8, 7 reach the connected CRTC: observed 2026-11-28 ([topology](platform-capabilities.md#rockchip-rk3588-vop2-nanopc-t6)) | 60 in the kernel, 16 shared overlays plus primary per CRTC; probe shows a cut view of 16: observed 2026-11-28 ([BCM2711](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal)); BCM2712 in [its topology](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5) |
| Plane types | Primary (34), Overlay (42), Overlay (49), no cursor: observed 2026-11-28 | Primary plus overlays, no cursor plane on the board: observed 2026-11-28 | 2 Primary, 6 Overlay (4 Cluster, 4 Esmart windows): observed 2026-11-28 | Primary per CRTC, shared overlays, cursor inferred: observed 2026-11-28 (probe view) |
| Scaling planes | Planes 34 and 42 scale, plane 49 takes only 1.0: observed 2026-11-27 (`TEST_ONLY`). Profile marks primary plus first overlay by order; layers 0 and 1 only from the one board: inferred. That scaling is a per-layer hardware ability: read from source | All non-cursor planes, but through shared scalers (1 H, 1 V): source, not visible in KMS | All 8 windows, own scaler each: observed 2026-11-27 and source | Every non-cursor plane: observed 2026-11-27 |
| Scale limits | Up to 1080x (`1080 << 16`, the largest factor tried), down 1.0 only. Down refused: observed 2026-11-27; "downscaling not supported": read from source. No hardware cap found: inferred | Up to 2048x, no downscale: source | Up 8x and down 8x: source; observed 2026-11-27 up to 8x and down to 0.5 only | Up 32x, down 2x: observed 2026-11-27 up to the tool's ladder ends; source maxima |
| Formats, NV12 | 21 formats on 34 (YUYV, YVYU, UYVY, VYUY, no NV12), 25 on 42 (adds NV12, NV21, YU12, YV12), 17 on 49 (RGB and C8): observed 2026-11-28. Profile keeps KMS: source for the YUV gating in `ltdc_plane_create`. NV12 colours not run, no picture | 13 on every plane, with NV12, NV21, YUYV, UYVY: observed 2026-11-28 | Cluster 14 formats (AFBC, no NV12); Esmart 21 linear with NV12: observed 2026-11-28 | One 32-entry list on every plane with NV12 and planar YUV: observed 2026-11-28 (BCM2711) |
| Blend modes | Property absent; KMS discovery reports premultiplied, the profile replaces it with coverage (straight alpha) on non-cursor planes. Plane 42: observed 2026-11-27 (output CRC, Q2). Planes 34 and 49: inferred, same blend factors in source | None, premultiplied, coverage on every plane: observed 2026-11-28; profile does not touch them | Same three on every plane: observed 2026-11-28; untouched | Same three on every plane: observed 2026-11-28; untouched |
| Plane alpha | `alpha` 0..65535 on all three: observed 2026-11-28 (properties); the effect on plane 42 observed 2026-11-27 (Q2 CRC); `drm_plane_create_alpha_property` on every plane: read from source. Profile keeps KMS | `alpha` 0..65535, value 65535, every plane: observed 2026-11-28 | Present, kept as KMS: observed 2026-11-28 | `alpha` true on every plane: observed 2026-11-28; the profile's LBM size note depends on it: inferred |
| zpos mutability | Mutable range 0..2 on all three, defaults 0, 1, 2 (34 shows 0, 42 shows 1 in the topology table): observed 2026-11-28. Mutable when `dynamic_zorder`: read from source. Effect on a picture (swap-z): not run, no picture | Mutable 0..5 on all seven planes: observed 2026-11-28 | Mutable 0..=7 on all: observed 2026-11-28 | BCM2711: primaries fixed 0, overlays 1..=17: observed 2026-11-28 |
| Transforms | rotate-0, reflect-x, reflect-y on all three; rotate-90/180/270 on plane 34 only: observed 2026-11-28 (property listing). Source: 90/270 only if the CRTC rotator exists (MP255, a `rotation-memory` region): read from source. The profile adds no transform claim and never claims 90/270 (pinned by the host test `stm32_ltdc_adds_no_transform_claims`). What a transform does to a picture: not run | No `rotation` property: observed 2026-11-28 | Property exists, supported bits not read (only rotate-0 seen); source says Cluster rotates, Esmart reflects Y: observed 2026-11-27 (value only) and source | BCM2712: rotate-0, rotate-180, reflect-x, reflect-y, no 90/270: observed 2026-11-28; BCM2711: value only |
| Modifiers | `LINEAR(0x0)` only, every format: observed 2026-11-28 (decoded `IN_FORMATS`). Source: `ltdc_format_modifiers` is a linear list: read from source. Profile keeps KMS | Linear only: observed 2026-11-28 | Cluster: 9 AFBC modifiers and no linear; Esmart linear only: observed 2026-11-27; profile keeps KMS (first 32 pairs) | HVS6 profile removes T-tiled and SAND64 pairs that the kernel rejects: source; BCM2711 keeps the KMS list |

## What the profiles claim beyond KMS, side by side

| Profile | Adds |
|---|---|
| Stm32Ltdc | Per-plane scaling on primary and first overlay; coverage blend on non-cursor planes. No `max_source`, no resource group |
| Imx95Dpu | Scaling and `max_source` 8192 on non-cursor planes; four resource groups (6 fetch units, 4 YUV or scaled, 1 H, 1 V scaler) |
| Rk3588Vop2 | Scaling 8x both ways and `max_source` 4096x4320 by window class; one group of 4 layers per CRTC |
| Vc4Hvs5, Vc4Hvs6 | Scaling 32x up and 2x down; `max_source`; LBM group, plus a UPM group on HVS6 |

LTDC is the only one of the four that overrides the *blend mode* KMS reports,
and the only one whose scaling differs by plane position (not by a window class
read from the formats) and whose downscale is 1.0.

## What is unique to LTDC and worth checking in a new non-NXP port

SoW §10 and `docs/open-issues.md` X-02 ask for scenario evidence on more than
the NXP hardware. Six things on the LTDC were not found on the other SoCs, and
a new port should check each one early:

1. **No `pixel blend mode` property.** KMS discovery fills in premultiplied
   (see the topology note), which is wrong for the LTDC (straight alpha). A
   port whose driver has no blend property must be measured, not taken from
   discovery.
2. **Scaling is not visible in KMS and sits on specific planes.** Only 34 and
   42 scaled in the board test, plane 49 did not, and the downscale limit is
   1.0. A port should probe each plane, not assume one class.
3. **Transforms differ by plane, and 90/270 depends on the SoC variant and a
   reserved memory region.** The listing shows rotate-90/270 on plane 34 only;
   the profile makes no claim, and no picture has confirmed any transform
   (not run). Check the rotator conditions in the driver before offering them.
4. **YUV is split across layers.** Plane 34 has packed YUV only, plane 42 has
   NV12 as well, plane 49 has none; the source also bars scaling of YUV on
   every plane, which the profile does not model (left to `TEST_ONLY`).
5. **Modifiers are linear only**, so no compression path exists to trade
   against bandwidth, unlike RK3588 (AFBC) and vc4 (T-tiled, SAND).
6. **Only one connector and one CRTC on this board**, with three planes shared
   by every app. The i.MX95 and RK3588 profiles use resource groups for
   shared budgets; the LTDC profile has none, so the planner's only limit is
   the plane count.

Not covered here and still open: the picture results (Q1 colours, Q6,
NV12 colours, plane 34 scaling) are "not run, no picture" in
[`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md),
so every cell above that depends on a picture is untested.
