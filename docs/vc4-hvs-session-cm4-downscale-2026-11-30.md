# reTerminal (CM4, BCM2711, HVS5): downscale ladder, session B

Dated 2026-11-30 (host UTC). Answers the rest of HVS5 [`hvs-backend-design.md`](hvs-backend-design.md) §7 Q1 (ScaleLimits): the downscale ratios beyond the 0.5, 0.75 and 0.9 of [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md). The run is portability evidence and never counts toward M1, M2 or M3. There is no camera, so there is no picture claim. Replace-pending (Q6) is not part of this session.

## Setup

| Item | Value | Tag |
| --- | --- | --- |
| Board | Seeed reTerminal, Raspberry Pi CM4 (BCM2711, HVS5) | observed 2026-11-30 (host UTC) |
| Kernel (`uname -r`, tool `KERNEL` line) | `6.12.47+rpt-rpi-v8` | observed 2026-11-30 (host UTC) |
| DRM driver | `vc4` (card0) | observed 2026-11-30 (host UTC) |
| Mode and CRTC | 1920x1080@60Hz, one connected connector, CRTC 102 | observed 2026-11-30 (host UTC) |
| Tools | `downscale_probe` and `downscale_ladder` examples of `composition-drm` at integration tip 52dbfb7, cross-built static aarch64 musl with `scripts/cross-aarch64.sh --locked`; only the binaries and `display-guard.sh` were copied to `/tmp` on the board | observed 2026-11-30 (host UTC) |
| DRM access | master, no lease. Run through `display-guard.sh run --drm-master`; the helper printed `DISPLAY-GUARD none` on every run: no display unit was active, so nothing was stopped | observed 2026-11-30 (host UTC) |
| Requests | `DRM_MODE_ATOMIC_TEST_ONLY \| ALLOW_MODESET` only; nothing was committed | observed 2026-11-30 (host UTC) |
| Planes on CRTC 102 | 1 Primary (id 91), 16 Overlay (ids 127..292), 1 Cursor (id 688). Every plane lists the same 35 formats | observed 2026-11-30 (host UTC) |

## Results

`downscale_probe` keeps the source at the mode size (1920x1080 XR24) and shrinks the destination (per axis and both) up to its upper bound, a destination of one pixel on that axis; it printed no rejection.
`downscale_ladder` keeps a 16x16 destination and grows the source on one axis.

| Plane type | Plane | Axis | Smallest accepted (largest shrink tried) | First refused ratio | Tag |
| --- | --- | --- | --- | --- | --- |
| Primary | 91 | h | 1920 : 1 (dst 1x1080) | none | observed 2026-11-30 (host UTC) |
| Primary | 91 | v | 1080 : 1 (dst 1920x1) | none | observed 2026-11-30 (host UTC) |
| Primary | 91 | both | 1080 : 1 (dst 2x1; the tool's bound is the vertical one) | none | observed 2026-11-30 (host UTC) |
| Overlay | 127 | h | 1920 : 1 (probe); 128 : 1 (ladder, src 2048x16 to 16x16) | none | observed 2026-11-30 (host UTC) |
| Overlay | 127 | v | 1080 : 1 (probe); 128 : 1 (ladder, src 16x2048 to 16x16) | none | observed 2026-11-30 (host UTC) |
| Overlay | 127 | both | 1080 : 1 | none | observed 2026-11-30 (host UTC) |
| Overlay | 138..292 (15 planes) | h, v, both | same as plane 127 in the 64-ratio run (`max_ratio_*` ended in `+`) | none | observed 2026-11-30 (host UTC) |
| Cursor | 688 | any | not tested: both tools skip cursor planes; `downscale_probe --plane 688` printed `no plane to test` | not tested | observed 2026-11-30 (host UTC) |

"None" means the ladder ended without a rejection. The upper bound was the destination shrinking to one pixel (probe) or the largest source a framebuffer can have (ladder).
The ratios 1/31, 1/32 and 1/33 that bracket the source's 31.99998x boundary were all `accepted` on both axes, as were 1/40, 1/64, 1/96, 1/127 and 1/128.
Two ladder attempts with the default 64x64 destination (ratios up to 129, then up to 127) printed `SKIP plane=127 buffer 8192x64 / 8128x64 XR24 refused (Invalid argument)` and no DOWNSCALE line. The driver refuses a framebuffer that wide (inferred: the mode config width limit, about 2048). With 64x64 the ladder therefore cannot go past 1/32; the 16x16 destination avoids this.

Tabulated by hand. `scripts/scale-probe-expect.py` reads `scale_probe` RESULT lines and stopped on the `downscale_probe` line with "RESULT line lacks max_upscale_h,max_upscale_v,max_upscale_both,min_downscale"; the `downscale_probe` line carries `max_ratio_h/v/both`. No downscale expect script exists in this tree.

## Predicted boundary against the measurement

| Claim | Where | Measured | Tag |
| --- | --- | --- | --- |
| At the 6.18 pin `TEST_ONLY` refuses a TPZ axis above 0x1FFFFF (31.99998x) with -EINVAL | [`vc4-scale-limits-source.md`](vc4-scale-limits-source.md) §2 HVS5 (`vc4_plane.c:686-690` and `1446-1452` at rpi-6.18.y 16ae2649) | not applicable: the board runs 6.12 | read from source |
| At 6.12 there is no such check: `vc4_write_tpz` is `void`, so above 31.99998x the field is truncated and `TEST_ONLY` accepts a wrong scale | same doc, 6.12 column | 1/33 to 1/128 accepted on both axes on `6.12.47+rpt-rpi-v8` | read from source (prediction); observed 2026-11-30 (host UTC) (result) |

The 6.12 prediction holds, and the 6.18 refusal is not visible on this board. Whether the accepted ratios past 32x would display correctly was not checked (`TEST_ONLY` only, no camera). By the source the register value is truncated at 6.12, so "accepted" must not be read as "usable" (inferred).

## Notes for the planner

- On this kernel no downscale refusal exists up to 1/128, so a `ScaleLimits` entry for Vc4Hvs5 that states 1/32 as a hard limit is not backed by a measurement here; keeping 1/32 as a conservative bound for 6.18 kernels is a profile decision, not made here.
- The measured limit is the framebuffer width (about 2048), not a plane check.
- Cursor planes were not exercised.

## Cleanup

- Binaries, `display-guard.sh` and the state file were removed from `/tmp`; `ls /tmp` afterwards listed only systemd private directories (observed 2026-11-30 (host UTC)).
- Display units `display-manager`, `lightdm`, `weston` and `slint-launcher` are `inactive`, as found; none was stopped by the guard (observed 2026-11-30 (host UTC)). `/dev/dri` still lists card0, card1 and renderD128.
- No DRM, udev, seat or boot configuration was changed, no module was loaded, no reboot.

## Raw log

First run, `downscale_probe /dev/dri/card0` (all planes, default `--max-ratio 64`). The PLANE format lists and the SHRINK lines are elided; the other lines are verbatim.

```text
DISPLAY-GUARD none
DATE 2026-11-30T00:39:43Z
KERNEL 6.12.47+rpt-rpi-v8
DEVICE /dev/dri/card0
DRIVER vc4 version 0.0.0 date 0 desc Broadcom VC4 graphics
MODE 1920x1080@60Hz connector 33 crtc 102
RESULT plane=91 kind=Primary format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=127 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=138 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=149 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=160 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=171 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=182 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=193 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=204 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=215 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=226 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=237 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=248 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=259 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=270 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=281 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=292 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
VERDICT downscale_probe: OK 17 plane(s) probed at src 1920x1080, resolution 256/65536
DISPLAY-GUARD none
```

Second run: `--plane 91`, `--plane 127`, `--plane 688`, each with `--max-ratio 2048` (Primary, plane 127 horizontal and all RESULT/VERDICT lines; PLANE lists elided).

```text
DISPLAY-GUARD none
DATE 2026-11-30T00:39:51Z
KERNEL 6.12.47+rpt-rpi-v8
MODE 1920x1080@60Hz connector 33 crtc 102
SHRINK plane=91 axis=h src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=1536x1080 ratio=1.2500 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=1280x1080 ratio=1.5000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=960x1080 ratio=2.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=640x1080 ratio=3.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=480x1080 ratio=4.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=320x1080 ratio=6.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=240x1080 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=160x1080 ratio=12.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=120x1080 ratio=16.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=60x1080 ratio=32.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=30x1080 ratio=64.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=15x1080 ratio=128.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=8x1080 ratio=240.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=4x1080 ratio=480.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=2x1080 ratio=960.0000 test_only=accepted errno=0
SHRINK plane=91 axis=h src=1920x1080 dst=1x1080 ratio=1920.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x864 ratio=1.2500 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x720 ratio=1.5000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x540 ratio=2.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x360 ratio=3.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x270 ratio=4.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x180 ratio=6.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x90 ratio=12.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x68 ratio=15.8824 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x34 ratio=31.7647 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x17 ratio=63.5294 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x8 ratio=135.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x4 ratio=270.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x2 ratio=540.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x1 ratio=1080.0000 test_only=accepted errno=0
SHRINK plane=91 axis=v src=1920x1080 dst=1920x1 ratio=1080.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=1536x864 ratio=1.2500 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=1280x720 ratio=1.5000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=960x540 ratio=2.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=640x360 ratio=3.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=480x270 ratio=4.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=320x180 ratio=6.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=240x135 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=160x90 ratio=12.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=120x68 ratio=16.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=60x34 ratio=32.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=30x17 ratio=64.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=15x8 ratio=135.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=8x4 ratio=270.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=4x2 ratio=540.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=2x1 ratio=1080.0000 test_only=accepted errno=0
SHRINK plane=91 axis=both src=1920x1080 dst=2x1 ratio=1080.0000 test_only=accepted errno=0
RESULT plane=91 kind=Primary format=XR24 max_ratio_h=1920.0000+ max_ratio_v=1080.0000+ max_ratio_both=1080.0000+
VERDICT downscale_probe: OK 1 plane(s) probed at src 1920x1080, resolution 256/65536
DATE 2026-11-30T00:39:51Z
KERNEL 6.12.47+rpt-rpi-v8
MODE 1920x1080@60Hz connector 33 crtc 102
SHRINK plane=127 axis=h src=1920x1080 dst=1920x1080 ratio=1.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=1536x1080 ratio=1.2500 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=1280x1080 ratio=1.5000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=960x1080 ratio=2.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=640x1080 ratio=3.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=480x1080 ratio=4.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=320x1080 ratio=6.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=240x1080 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=160x1080 ratio=12.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=120x1080 ratio=16.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=60x1080 ratio=32.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=30x1080 ratio=64.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=15x1080 ratio=128.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=8x1080 ratio=240.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=4x1080 ratio=480.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=2x1080 ratio=960.0000 test_only=accepted errno=0
SHRINK plane=127 axis=h src=1920x1080 dst=1x1080 ratio=1920.0000 test_only=accepted errno=0
RESULT plane=127 kind=Overlay format=XR24 max_ratio_h=1920.0000+ max_ratio_v=1080.0000+ max_ratio_both=1080.0000+
VERDICT downscale_probe: OK 1 plane(s) probed at src 1920x1080, resolution 256/65536
DATE 2026-11-30T00:39:51Z
KERNEL 6.12.47+rpt-rpi-v8
MODE 1920x1080@60Hz connector 33 crtc 102
VERDICT downscale_probe: FAIL no plane to test
DISPLAY-GUARD none
```

`downscale_ladder /dev/dri/card0 --plane 127 --dst 16x16 --ratios 2,4,8,16,24,31,32,33,40,64,96,127,128` (PLANE lines elided):

```text
DISPLAY-GUARD none
DATE 2026-11-30T00:40:09Z
KERNEL 6.12.47+rpt-rpi-v8
DEVICE /dev/dri/card0
DRIVER vc4 version 0.0.0
MODE 1920x1080@60Hz connector 33 crtc 102
DOWNSCALE plane=127 axis=base ratio=1/1 src=16x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/2 src=32x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/4 src=64x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/8 src=128x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/16 src=256x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/24 src=384x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/31 src=496x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/32 src=512x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/33 src=528x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/40 src=640x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/64 src=1024x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/96 src=1536x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/127 src=2032x16 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=w ratio=1/128 src=2048x16 dst=16x16 test_only=accepted errno=0
RESULT plane=127 axis=w format=XR24 max_accepted=1/128 min_rejected=none
DOWNSCALE plane=127 axis=h ratio=1/2 src=16x32 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/4 src=16x64 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/8 src=16x128 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/16 src=16x256 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/24 src=16x384 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/31 src=16x496 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/32 src=16x512 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/33 src=16x528 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/40 src=16x640 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/64 src=16x1024 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/96 src=16x1536 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/127 src=16x2032 dst=16x16 test_only=accepted errno=0
DOWNSCALE plane=127 axis=h ratio=1/128 src=16x2048 dst=16x16 test_only=accepted errno=0
RESULT plane=127 axis=h format=XR24 max_accepted=1/128 min_rejected=none
VERDICT downscale_ladder: OK 1 plane(s) probed at dst 16x16
DISPLAY-GUARD none
```
