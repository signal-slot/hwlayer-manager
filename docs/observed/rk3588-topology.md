# RK3588 (Rockchip VOP2) DRM topology, NanoPC-T6

Tag convention as in `docs/platform-capabilities.md`: every row here is
**observed 2026-11-28** on the board unless it says otherwise. This is a topology
session only: no frame was submitted, nothing was committed to the display.
The two-plane harness run (2026-11-27) is in [`rk3588.md`](rk3588.md).

## System

| Item | Value | Tag |
|---|---|---|
| Kernel | `6.18.55-current-rockchip64 #1 SMP PREEMPT` (Armbian), aarch64 | observed 2026-11-28 |
| Primary DRM device | `/dev/dri/card0`, driver `rockchip-drm` (DRM driver name `rockchip`, device `display-subsystem`) | observed 2026-11-28 |
| Other DRM device | `card1` = `panthor` (GPU only, render node `renderD128`, no connectors) | observed 2026-11-28 |
| Connectors | `HDMI-A-1` connected, `HDMI-A-2` disconnected | observed 2026-11-28 |
| Active mode | 1920x1080, 60 Hz, pixel clock 148500 kHz, htotal 2200, vtotal 1125 (CEA 1080p60) | observed 2026-11-28 |
| Output format | RGB, 8 bpc, limited range, tmds char rate 148.5 MHz | observed 2026-11-28 |
| Display client | kernel fbcon only (fb 90, XR24, 1920x1080, modifier 0, on `Cluster0-win0`). No compositor, no DRM master holder (`clients` lists none; no weston/Xorg/gdm/sway/etc. running). Nothing had to be stopped. | observed 2026-11-28 |

## CRTCs

| CRTC id | Name | State | possible planes (kernel plane_mask) | Tag |
|---|---|---|---|---|
| 81 | `video_port0` | active, HDMI-A-1, 1920x1080@60 | Cluster0-win0 in use (plane_mask=1) | observed 2026-11-28 |
| 82 | `video_port1` | disabled, no connector bound | none in use | observed 2026-11-28 |

Only two video ports are registered; the board wires HDMI0/HDMI1 only.
The probe lists outputs per connected connector, so only `video_port0` appears as output 0.

## Planes

Eight planes, all one window each. Ids and debugfs names from `/sys/kernel/debug/dri/0/state`.

| Plane id | Debugfs name | DRM type | probe `outputs` mask | zpos range | alpha | blend modes | Formats | Tag |
|---|---|---|---|---|---|---|---|---|
| 33 | Cluster0-win0 | Primary | 0b1 | 0..=7 | yes | none, premultiplied, coverage | 32 shown (see below), AFBC modifiers | observed 2026-11-28 |
| 39 | Cluster1-win0 | Primary | **0b0** | 0..=7 | yes | same | as 33 | observed 2026-11-28 |
| 45 | Cluster2-win0 | Overlay | 0b1 | 0..=7 | yes | same | as 33 | observed 2026-11-28 |
| 51 | Cluster3-win0 | Overlay | 0b1 | 0..=7 | yes | same | as 33 | observed 2026-11-28 |
| 57 | Esmart0-win0 | Overlay | 0b1 | 0..=7 | yes | same | 21, linear only | observed 2026-11-28 |
| 63 | Esmart1-win0 | Overlay | 0b1 | 0..=7 | yes | same | as 57 | observed 2026-11-28 |
| 69 | Esmart2-win0 | Overlay | 0b1 | 0..=7 | yes | same | as 57 | observed 2026-11-28 |
| 75 | Esmart3-win0 | Overlay | 0b1 | 0..=7 | yes | same | as 57 | observed 2026-11-28 |

- Cluster planes: RGB formats with AFBC modifiers (`0x800000000000001`, `...041`, `...011` are Arm AFBC variants, vendor 0x08 = Arm; the exact AFBC flags are inferred from the modifier encoding, not read from source), plus YU08/YU10/YUYV/Y210. Esmart planes: linear only, RGB plus NV12/NV16/NV24/NV15/NV30 and packed YUV.
- Reset-state zpos (`normalized-zpos` in debugfs) is the plane index 0..7: Cluster0 0, Cluster1 1, ..., Esmart3 7. The probe reports the zpos *range* 0..=7 for every plane. All rotation values read `rotation=1` (reflect/rotate none) in the state dump; the rotation property bitmask itself was not read (no raw property dump available, see findings).
- Active scanout: `Cluster0-win0` at zpos 0, XR24, src 1920x1080, dst 1920x1080+0+0, glb_alpha 0xff, no mirror or rotation (`vop2/summary`).
- Plane 39 `possible_crtcs` has no bit for the connected output in the probe's view. Whether it can reach `video_port1` is **inferred** (mask bit 1 would be outside the single-output view), not read: the probe only prints bits for connected outputs.

## Raw probe output

Built from this repo (`cargo build --release -p composition-drm --example probe`, target `aarch64-unknown-linux-gnu`) and run as `probe /dev/dri/card0`. The format lines are the probe's own truncation: it prints at most 32 formats per plane, so the Cluster planes' list stops in the AFBC `...011` group and the remaining modifier groups are not visible.

```
device /dev/dri/card0, driver rockchip
output 0: crtc 81 1920x1080 @ 60.000 Hz
plane 33 Primary: outputs 0b1, zpos 0..=7, plane alpha true, blend [none, premultiplied, coverage], scaling not claimed
  formats (32): XR30:0x800000000000001 XB30:0x800000000000001 XR24:0x800000000000001 AR24:0x800000000000001 XB24:0x800000000000001 AB24:0x800000000000001 RG24:0x800000000000001 BG24:0x800000000000001 RG16:0x800000000000001 BG16:0x800000000000001 YU08:0x800000000000001 YU10:0x800000000000001 YUYV:0x800000000000001 Y210:0x800000000000001 XR30:0x800000000000041 XB30:0x800000000000041 XR24:0x800000000000041 AR24:0x800000000000041 XB24:0x800000000000041 AB24:0x800000000000041 RG24:0x800000000000041 BG24:0x800000000000041 RG16:0x800000000000041 BG16:0x800000000000041 YU08:0x800000000000041 YU10:0x800000000000041 YUYV:0x800000000000041 Y210:0x800000000000041 XR30:0x800000000000011 XB30:0x800000000000011 XR24:0x800000000000011 AR24:0x800000000000011
plane 39 Primary: outputs 0b0, zpos 0..=7, plane alpha true, blend [none, premultiplied, coverage], scaling not claimed
  formats (32): (identical to plane 33)
plane 45 Overlay: outputs 0b1, zpos 0..=7, plane alpha true, blend [none, premultiplied, coverage], scaling not claimed
  formats (32): (identical to plane 33)
plane 51 Overlay: outputs 0b1, zpos 0..=7, plane alpha true, blend [none, premultiplied, coverage], scaling not claimed
  formats (32): (identical to plane 33)
plane 57 Overlay: outputs 0b1, zpos 0..=7, plane alpha true, blend [none, premultiplied, coverage], scaling not claimed
  formats (21): XR24 AR24 XB24 AB24 RG24 BG24 RG16 BG16 NV12 NV21 NV16 NV61 NV20 NV24 NV42 NV30 NV15 YVYU VYUY YUYV UYVY
plane 63 Overlay: outputs 0b1, zpos 0..=7, plane alpha true, blend [none, premultiplied, coverage], scaling not claimed
  formats (21): (identical to plane 57)
plane 69 Overlay: outputs 0b1, zpos 0..=7, plane alpha true, blend [none, premultiplied, coverage], scaling not claimed
  formats (21): (identical to plane 57)
plane 75 Overlay: outputs 0b1, zpos 0..=7, plane alpha true, blend [none, premultiplied, coverage], scaling not claimed
  formats (21): (identical to plane 57)
```

(The three "identical" lines were printed in full by the tool; they are folded here only for space.)

## KVM baseline

The NanoKVM HDMI capture **does show a picture**: 1920x1080, the kernel fbcon text console (white text on black, a scrollback of kernel/journal log lines, ending in a `systemd-journald ... relinquish` message). This is the fbcon framebuffer seen in `Cluster0-win0`, consistent with the debugfs state. The screenshot is ~268 KB, over the size limit, so it is not committed. Tag: observed 2026-11-28.

## Findings: probe's derived view vs kernel state

1. **Format truncation.** probe prints at most 32 formats per plane. The Cluster planes have more than 32 (format, modifier) pairs, so the probe output cannot show the complete IN_FORMATS list or whether the Cluster planes also list `DRM_FORMAT_MOD_LINEAR`. The debugfs state shows the fbcon buffer scanning out of `Cluster0-win0` with modifier 0x0, so linear is accepted there. Complete modifier data needs the raw property dump (props example, not landed in this snapshot).
2. **Only connected outputs are modelled.** probe lists one output (`video_port0`), while the kernel exposes two CRTCs. Plane masks are expressed over that single output, so Cluster1 (plane 39) shows `outputs 0b0` although it is a Primary-type plane. Its real `possible_crtcs` was not read. This matters for plane assignment on a dual-output setup.
3. **Plane types.** Cluster0 and Cluster1 are reported Primary (one per video port in VOP2); the remaining six are Overlay. A plane-to-CRTC planner that assumes one primary per output has Cluster1 unusable until HDMI-A-2 or a second connector is active.
4. **zpos.** The probe reports 0..=7 for all eight planes. The kernel's normalized-zpos was 0..7, one per plane, at reset. The kernel property range was not read directly.
5. **Scaling and rotation** are not reported by probe ("scaling not claimed"); the debugfs dump shows `rotation=1` only. Real scaling limits and the rotation bitmask need the props example or the source.
6. **Alpha and blend.** probe claims plane alpha and three blend modes on all planes (derived from `alpha` and `pixel blend mode` properties). Not cross-checked against a raw dump here; `vop2/summary` shows `glb_alpha[0xff]` on the active plane, which agrees that the plane alpha state exists.

## Not done / limits

- `modetest` and `drm_info` are not installed on the board, so no raw property listing exists. The `props` example is not in this snapshot.
- `/sys/kernel/debug/dri/0/{state,vop2/summary}` were read (root, debugfs mounted). `/sys/kernel/debug/dri/0/summary` does not exist on this kernel; the equivalent is `vop2/summary`.
- Nothing was submitted to the display. The board was left as found: probe binary removed from `/tmp`, no service started or stopped, no packages installed.
