# RK3588 VOP2 downscale ladder, NanoPC-T6 (2026-12-07)

Scale evidence for `profile-tighten` (the design's scaling question: the `Rk3588Vop2` profile in `crates/composition-drm/src/profile.rs` claims 8x downscale for both window classes; the earlier sessions only tried 2x). It is not an answer to the design's section 7 Q1 (formats). It uses the `downscale_probe` example (`crates/composition-drm/examples/downscale_probe.rs`); earlier sessions: [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md), [`rk3588-vop2-session-rotation-2026-11-28.md`](rk3588-vop2-session-rotation-2026-11-28.md).

**Portability evidence.** Never counts toward M1, M2 or M3. Every request was `DRM_MODE_ATOMIC_TEST_ONLY`; nothing was committed.

## Setup

| Item | Value | Tag |
|---|---|---|
| Kernel | `6.18.55-current-rockchip64`, driver `rockchip` 1.0.0 | observed 2026-12-07 13:52Z |
| Device, mode | `/dev/dri/card0`, one active CRTC (id 81), mode 1920x1080@60 | observed 2026-12-07 13:52Z |
| Display manager | `display-manager`, `gdm`, `gdm3`, `lightdm`, `sddm`, `weston`: all `inactive` before the run. `display-guard.sh stop` printed `DISPLAY-GUARD none` (nothing to stop), `restore` printed `DISPLAY-GUARD none`. All six `inactive` afterwards, i.e. as found | observed 2026-12-07 13:52Z |
| Binary | `downscale_probe` cross-built with `scripts/cross-aarch64.sh --locked -p composition-drm --example downscale_probe` (static aarch64 musl) from the `main` tip, copied to the board's `/tmp` with `display-guard.sh`, removed afterwards with the guard state file. `/tmp` held only two systemd private directories afterwards | observed 2026-12-07 13:52Z |
| Planes tested | plane 33 (Primary, Cluster0, inferred from [`rk3588-vop2-session-rotation-2026-11-28.md`](rk3588-vop2-session-rotation-2026-11-28.md)) and plane 57 (Overlay, Esmart0, same source), each with `--plane ID`; source 1920x1080 XR24, destination at 0,0 | observed 2026-12-07 13:52Z |

## Result

Ratio is source / destination. `ok` is `test_only=accepted`, `no` is rejected with errno 34 (ERANGE). The probe's ladder (1, 1.25, 1.5, 2, 3, 4, 6, 8, 12, ...) stops at the first rejection, then a binary search runs; ratios 16 and above were therefore not requested directly.

| Ratio | Cluster (plane 33) h / v / both | Esmart (plane 57) h / v / both | Tag |
|---|---|---|---|
| 1/2 (2.0) | ok / ok / ok | ok / ok / ok | observed 2026-12-07 13:52Z |
| 1/3 (3.0) | ok / ok / ok | ok / ok / ok | observed 2026-12-07 13:52Z |
| 1/4 (4.0) | ok / ok / ok | ok / ok / ok | observed 2026-12-07 13:52Z |
| 1/6 (6.0) | ok / ok / ok | ok / ok / ok | observed 2026-12-07 13:52Z |
| 1/8 (8.0) | ok / ok / ok | ok / ok / ok | observed 2026-12-07 13:52Z |
| 1/8.03 to 1/9 | no (h, v, both) | no (h, v, both) | observed 2026-12-07 13:52Z |
| 1/10 (10.0) | no / no / no | no / no / no | observed 2026-12-07 13:52Z |
| 1/12 (12.0) | no / no / no | no / no / no | observed 2026-12-07 13:52Z |
| 1/16 (16.0) | not requested (ladder stopped at 12) | not requested | observed 2026-12-07 13:52Z |

Maximum accepted, from the `RESULT` lines: both classes `max_ratio_h=8.0156 max_ratio_v=8.0273 max_ratio_both=8.0156`, i.e. exactly 8x with whole-pixel destinations (240x135 accepted, 239 wide or 134 high rejected) (observed 2026-12-07 13:52Z). Cluster and Esmart behave identically on every axis (observed 2026-12-07 13:52Z). The 8x claim of the profile therefore matches the measurement for both classes; the limit is a hard edge at 8x, so a claim above 8x would be refused by this kernel (observed 2026-12-07 13:52Z). Ratio 16 is covered only by inference: 10 and 12 are rejected and the binary search found no accepted ratio above 8 (inferred).

## Raw output

Exit status 0 for both planes. The log is complete, including both planes' `PLANE` listings.

```text
2026-12-07T13:52:41Z
DISPLAY-GUARD none
== plane 33
DATE 2026-12-07T13:52:42Z
KERNEL 6.18.55-current-rockchip64
DEVICE /dev/dri/card0
DRIVER rockchip version 1.0.0 date 0 desc RockChip Soc DRM
MODE 1920x1080@60Hz connector 84 crtc 81
PLANE id 33 Primary possible_on_crtc true formats XR30,XB30,XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,YU08,YU10,YUYV,Y210
PLANE id 39 Primary possible_on_crtc false formats XR30,XB30,XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,YU08,YU10,YUYV,Y210
PLANE id 45 Overlay possible_on_crtc true formats XR30,XB30,XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,YU08,YU10,YUYV,Y210
PLANE id 51 Overlay possible_on_crtc true formats XR30,XB30,XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,YU08,YU10,YUYV,Y210
PLANE id 57 Overlay possible_on_crtc true formats XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,NV12,NV21,NV16,NV61,0x3032564e,NV24,NV42,0x3033564e,NV15,YVYU,VYUY,YUYV,UYVY
PLANE id 63 Overlay possible_on_crtc true formats XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,NV12,NV21,NV16,NV61,0x3032564e,NV24,NV42,0x3033564e,NV15,YVYU,VYUY,YUYV,UYVY
PLANE id 69 Overlay possible_on_crtc true formats XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,NV12,NV21,NV16,NV61,0x3032564e,NV24,NV42,0x3033564e,NV15,YVYU,VYUY,YUYV,UYVY
PLANE id 75 Overlay possible_on_crtc true formats XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,NV12,NV21,NV16,NV61,0x3032564e,NV24,NV42,0x3033564e,NV15,YVYU,VYUY,YUYV,UYVY
SHRINK plane=33 axis=h src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0
SHRINK plane=33 axis=h src=1920x1080 dst=1536x1080 ratio=1.2500 test_only=accepted errno=0
SHRINK plane=33 axis=h src=1920x1080 dst=1280x1080 ratio=1.5000 test_only=accepted errno=0
SHRINK plane=33 axis=h src=1920x1080 dst=960x1080 ratio=2.0000 test_only=accepted errno=0
SHRINK plane=33 axis=h src=1920x1080 dst=640x1080 ratio=3.0000 test_only=accepted errno=0
SHRINK plane=33 axis=h src=1920x1080 dst=480x1080 ratio=4.0000 test_only=accepted errno=0
SHRINK plane=33 axis=h src=1920x1080 dst=320x1080 ratio=6.0000 test_only=accepted errno=0
SHRINK plane=33 axis=h src=1920x1080 dst=240x1080 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=33 axis=h src=1920x1080 dst=160x1080 ratio=12.0000 test_only=rejected errno=34
SHRINK plane=33 axis=h src=1920x1080 dst=192x1080 ratio=10.0000 test_only=rejected errno=34
SHRINK plane=33 axis=h src=1920x1080 dst=213x1080 ratio=9.0141 test_only=rejected errno=34
SHRINK plane=33 axis=h src=1920x1080 dst=226x1080 ratio=8.4956 test_only=rejected errno=34
SHRINK plane=33 axis=h src=1920x1080 dst=233x1080 ratio=8.2403 test_only=rejected errno=34
SHRINK plane=33 axis=h src=1920x1080 dst=236x1080 ratio=8.1356 test_only=rejected errno=34
SHRINK plane=33 axis=h src=1920x1080 dst=238x1080 ratio=8.0672 test_only=rejected errno=34
SHRINK plane=33 axis=h src=1920x1080 dst=239x1080 ratio=8.0335 test_only=rejected errno=34
SHRINK plane=33 axis=h src=1920x1080 dst=240x1080 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=33 axis=h src=1920x1080 dst=239x1080 ratio=8.0335 test_only=rejected errno=34
SHRINK plane=33 axis=h src=1920x1080 dst=239x1080 ratio=8.0335 test_only=rejected errno=34
SHRINK plane=33 axis=v src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0
SHRINK plane=33 axis=v src=1920x1080 dst=1920x864 ratio=1.2500 test_only=accepted errno=0
SHRINK plane=33 axis=v src=1920x1080 dst=1920x720 ratio=1.5000 test_only=accepted errno=0
SHRINK plane=33 axis=v src=1920x1080 dst=1920x540 ratio=2.0000 test_only=accepted errno=0
SHRINK plane=33 axis=v src=1920x1080 dst=1920x360 ratio=3.0000 test_only=accepted errno=0
SHRINK plane=33 axis=v src=1920x1080 dst=1920x270 ratio=4.0000 test_only=accepted errno=0
SHRINK plane=33 axis=v src=1920x1080 dst=1920x180 ratio=6.0000 test_only=accepted errno=0
SHRINK plane=33 axis=v src=1920x1080 dst=1920x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=33 axis=v src=1920x1080 dst=1920x90 ratio=12.0000 test_only=rejected errno=34
SHRINK plane=33 axis=v src=1920x1080 dst=1920x108 ratio=10.0000 test_only=rejected errno=34
SHRINK plane=33 axis=v src=1920x1080 dst=1920x120 ratio=9.0000 test_only=rejected errno=34
SHRINK plane=33 axis=v src=1920x1080 dst=1920x127 ratio=8.5039 test_only=rejected errno=34
SHRINK plane=33 axis=v src=1920x1080 dst=1920x131 ratio=8.2443 test_only=rejected errno=34
SHRINK plane=33 axis=v src=1920x1080 dst=1920x133 ratio=8.1203 test_only=rejected errno=34
SHRINK plane=33 axis=v src=1920x1080 dst=1920x134 ratio=8.0597 test_only=rejected errno=34
SHRINK plane=33 axis=v src=1920x1080 dst=1920x134 ratio=8.0597 test_only=rejected errno=34
SHRINK plane=33 axis=v src=1920x1080 dst=1920x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=33 axis=v src=1920x1080 dst=1920x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=33 axis=v src=1920x1080 dst=1920x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=33 axis=both src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0
SHRINK plane=33 axis=both src=1920x1080 dst=1536x864 ratio=1.2500 test_only=accepted errno=0
SHRINK plane=33 axis=both src=1920x1080 dst=1280x720 ratio=1.5000 test_only=accepted errno=0
SHRINK plane=33 axis=both src=1920x1080 dst=960x540 ratio=2.0000 test_only=accepted errno=0
SHRINK plane=33 axis=both src=1920x1080 dst=640x360 ratio=3.0000 test_only=accepted errno=0
SHRINK plane=33 axis=both src=1920x1080 dst=480x270 ratio=4.0000 test_only=accepted errno=0
SHRINK plane=33 axis=both src=1920x1080 dst=320x180 ratio=6.0000 test_only=accepted errno=0
SHRINK plane=33 axis=both src=1920x1080 dst=240x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=33 axis=both src=1920x1080 dst=160x90 ratio=12.0000 test_only=rejected errno=34
SHRINK plane=33 axis=both src=1920x1080 dst=192x108 ratio=10.0000 test_only=rejected errno=34
SHRINK plane=33 axis=both src=1920x1080 dst=213x120 ratio=9.0141 test_only=rejected errno=34
SHRINK plane=33 axis=both src=1920x1080 dst=226x127 ratio=8.5039 test_only=rejected errno=34
SHRINK plane=33 axis=both src=1920x1080 dst=233x131 ratio=8.2443 test_only=rejected errno=34
SHRINK plane=33 axis=both src=1920x1080 dst=236x133 ratio=8.1356 test_only=rejected errno=34
SHRINK plane=33 axis=both src=1920x1080 dst=238x134 ratio=8.0672 test_only=rejected errno=34
SHRINK plane=33 axis=both src=1920x1080 dst=239x134 ratio=8.0597 test_only=rejected errno=34
SHRINK plane=33 axis=both src=1920x1080 dst=240x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=33 axis=both src=1920x1080 dst=239x135 ratio=8.0335 test_only=rejected errno=34
SHRINK plane=33 axis=both src=1920x1080 dst=239x135 ratio=8.0335 test_only=rejected errno=34
RESULT plane=33 kind=Primary format=XR24 max_ratio_h=8.0156 max_ratio_v=8.0273 max_ratio_both=8.0156
VERDICT downscale_probe: OK 1 plane(s) probed at src 1920x1080, resolution 256/65536
EXIT=0
== plane 57
DATE 2026-12-07T13:52:42Z
KERNEL 6.18.55-current-rockchip64
DEVICE /dev/dri/card0
DRIVER rockchip version 1.0.0 date 0 desc RockChip Soc DRM
MODE 1920x1080@60Hz connector 84 crtc 81
PLANE id 33 Primary possible_on_crtc true formats XR30,XB30,XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,YU08,YU10,YUYV,Y210
PLANE id 39 Primary possible_on_crtc false formats XR30,XB30,XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,YU08,YU10,YUYV,Y210
PLANE id 45 Overlay possible_on_crtc true formats XR30,XB30,XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,YU08,YU10,YUYV,Y210
PLANE id 51 Overlay possible_on_crtc true formats XR30,XB30,XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,YU08,YU10,YUYV,Y210
PLANE id 57 Overlay possible_on_crtc true formats XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,NV12,NV21,NV16,NV61,0x3032564e,NV24,NV42,0x3033564e,NV15,YVYU,VYUY,YUYV,UYVY
PLANE id 63 Overlay possible_on_crtc true formats XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,NV12,NV21,NV16,NV61,0x3032564e,NV24,NV42,0x3033564e,NV15,YVYU,VYUY,YUYV,UYVY
PLANE id 69 Overlay possible_on_crtc true formats XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,NV12,NV21,NV16,NV61,0x3032564e,NV24,NV42,0x3033564e,NV15,YVYU,VYUY,YUYV,UYVY
PLANE id 75 Overlay possible_on_crtc true formats XR24,AR24,XB24,AB24,RG24,BG24,RG16,BG16,NV12,NV21,NV16,NV61,0x3032564e,NV24,NV42,0x3033564e,NV15,YVYU,VYUY,YUYV,UYVY
SHRINK plane=57 axis=h src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0
SHRINK plane=57 axis=h src=1920x1080 dst=1536x1080 ratio=1.2500 test_only=accepted errno=0
SHRINK plane=57 axis=h src=1920x1080 dst=1280x1080 ratio=1.5000 test_only=accepted errno=0
SHRINK plane=57 axis=h src=1920x1080 dst=960x1080 ratio=2.0000 test_only=accepted errno=0
SHRINK plane=57 axis=h src=1920x1080 dst=640x1080 ratio=3.0000 test_only=accepted errno=0
SHRINK plane=57 axis=h src=1920x1080 dst=480x1080 ratio=4.0000 test_only=accepted errno=0
SHRINK plane=57 axis=h src=1920x1080 dst=320x1080 ratio=6.0000 test_only=accepted errno=0
SHRINK plane=57 axis=h src=1920x1080 dst=240x1080 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=57 axis=h src=1920x1080 dst=160x1080 ratio=12.0000 test_only=rejected errno=34
SHRINK plane=57 axis=h src=1920x1080 dst=192x1080 ratio=10.0000 test_only=rejected errno=34
SHRINK plane=57 axis=h src=1920x1080 dst=213x1080 ratio=9.0141 test_only=rejected errno=34
SHRINK plane=57 axis=h src=1920x1080 dst=226x1080 ratio=8.4956 test_only=rejected errno=34
SHRINK plane=57 axis=h src=1920x1080 dst=233x1080 ratio=8.2403 test_only=rejected errno=34
SHRINK plane=57 axis=h src=1920x1080 dst=236x1080 ratio=8.1356 test_only=rejected errno=34
SHRINK plane=57 axis=h src=1920x1080 dst=238x1080 ratio=8.0672 test_only=rejected errno=34
SHRINK plane=57 axis=h src=1920x1080 dst=239x1080 ratio=8.0335 test_only=rejected errno=34
SHRINK plane=57 axis=h src=1920x1080 dst=240x1080 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=57 axis=h src=1920x1080 dst=239x1080 ratio=8.0335 test_only=rejected errno=34
SHRINK plane=57 axis=h src=1920x1080 dst=239x1080 ratio=8.0335 test_only=rejected errno=34
SHRINK plane=57 axis=v src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0
SHRINK plane=57 axis=v src=1920x1080 dst=1920x864 ratio=1.2500 test_only=accepted errno=0
SHRINK plane=57 axis=v src=1920x1080 dst=1920x720 ratio=1.5000 test_only=accepted errno=0
SHRINK plane=57 axis=v src=1920x1080 dst=1920x540 ratio=2.0000 test_only=accepted errno=0
SHRINK plane=57 axis=v src=1920x1080 dst=1920x360 ratio=3.0000 test_only=accepted errno=0
SHRINK plane=57 axis=v src=1920x1080 dst=1920x270 ratio=4.0000 test_only=accepted errno=0
SHRINK plane=57 axis=v src=1920x1080 dst=1920x180 ratio=6.0000 test_only=accepted errno=0
SHRINK plane=57 axis=v src=1920x1080 dst=1920x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=57 axis=v src=1920x1080 dst=1920x90 ratio=12.0000 test_only=rejected errno=34
SHRINK plane=57 axis=v src=1920x1080 dst=1920x108 ratio=10.0000 test_only=rejected errno=34
SHRINK plane=57 axis=v src=1920x1080 dst=1920x120 ratio=9.0000 test_only=rejected errno=34
SHRINK plane=57 axis=v src=1920x1080 dst=1920x127 ratio=8.5039 test_only=rejected errno=34
SHRINK plane=57 axis=v src=1920x1080 dst=1920x131 ratio=8.2443 test_only=rejected errno=34
SHRINK plane=57 axis=v src=1920x1080 dst=1920x133 ratio=8.1203 test_only=rejected errno=34
SHRINK plane=57 axis=v src=1920x1080 dst=1920x134 ratio=8.0597 test_only=rejected errno=34
SHRINK plane=57 axis=v src=1920x1080 dst=1920x134 ratio=8.0597 test_only=rejected errno=34
SHRINK plane=57 axis=v src=1920x1080 dst=1920x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=57 axis=v src=1920x1080 dst=1920x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=57 axis=v src=1920x1080 dst=1920x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=57 axis=both src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0
SHRINK plane=57 axis=both src=1920x1080 dst=1536x864 ratio=1.2500 test_only=accepted errno=0
SHRINK plane=57 axis=both src=1920x1080 dst=1280x720 ratio=1.5000 test_only=accepted errno=0
SHRINK plane=57 axis=both src=1920x1080 dst=960x540 ratio=2.0000 test_only=accepted errno=0
SHRINK plane=57 axis=both src=1920x1080 dst=640x360 ratio=3.0000 test_only=accepted errno=0
SHRINK plane=57 axis=both src=1920x1080 dst=480x270 ratio=4.0000 test_only=accepted errno=0
SHRINK plane=57 axis=both src=1920x1080 dst=320x180 ratio=6.0000 test_only=accepted errno=0
SHRINK plane=57 axis=both src=1920x1080 dst=240x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=57 axis=both src=1920x1080 dst=160x90 ratio=12.0000 test_only=rejected errno=34
SHRINK plane=57 axis=both src=1920x1080 dst=192x108 ratio=10.0000 test_only=rejected errno=34
SHRINK plane=57 axis=both src=1920x1080 dst=213x120 ratio=9.0141 test_only=rejected errno=34
SHRINK plane=57 axis=both src=1920x1080 dst=226x127 ratio=8.5039 test_only=rejected errno=34
SHRINK plane=57 axis=both src=1920x1080 dst=233x131 ratio=8.2443 test_only=rejected errno=34
SHRINK plane=57 axis=both src=1920x1080 dst=236x133 ratio=8.1356 test_only=rejected errno=34
SHRINK plane=57 axis=both src=1920x1080 dst=238x134 ratio=8.0672 test_only=rejected errno=34
SHRINK plane=57 axis=both src=1920x1080 dst=239x134 ratio=8.0597 test_only=rejected errno=34
SHRINK plane=57 axis=both src=1920x1080 dst=240x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=57 axis=both src=1920x1080 dst=239x135 ratio=8.0335 test_only=rejected errno=34
SHRINK plane=57 axis=both src=1920x1080 dst=239x135 ratio=8.0335 test_only=rejected errno=34
RESULT plane=57 kind=Overlay format=XR24 max_ratio_h=8.0156 max_ratio_v=8.0273 max_ratio_both=8.0156
VERDICT downscale_probe: OK 1 plane(s) probed at src 1920x1080, resolution 256/65536
EXIT=0
DISPLAY-GUARD none
display-manager inactive
gdm inactive
gdm3 inactive
lightdm inactive
sddm inactive
weston inactive
systemd-private-74198714ab6044ebb3cabbaf15eff1a9-rsyslog.service-BkvF2h
systemd-private-74198714ab6044ebb3cabbaf15eff1a9-systemd-logind.service-DTtpzn
```
