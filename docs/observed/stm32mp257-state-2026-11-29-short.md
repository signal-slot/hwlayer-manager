# STM32MP257F-DK display state, short passive snapshot (2026-11-29)

Tags: `observed 2026-11-29` = read from the live board in this session;
`inferred` = interpretation of observed lines. One ssh session, read-only.
Weston kept running, no DRM master was taken, nothing was written on the board.
Board address, host name, MAC, serial and UART path are omitted. Raw hex blobs
(IN_FORMATS, EDID, the monitor name inside the EDID) are dropped, the decoded
IN_FORMATS stay. The board clock is not NTP-synchronised, so only host UTC
times are given. This snapshot is portability evidence, not an M1-M3 result.

| Item | Value | Tag |
|---|---|---|
| Host UTC start | 2026-11-29T17:40:24Z | observed 2026-11-29 |
| Host UTC end | 2026-11-29T17:40:25Z (the closing `is-active` ran inside the same ssh command) | observed 2026-11-29 |
| Kernel | `6.6.129` | observed 2026-11-29 |
| OS | `ST OpenSTLinux - Weston`, `5.0.17-openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10 (scarthgap)` | observed 2026-11-29 |

## 1. Kernel and OS

```
6.6.129
ID=openstlinux-weston
NAME="ST OpenSTLinux - Weston - (A Yocto Project Based Distro)"
VERSION="5.0.17-openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10 (scarthgap)"
VERSION_ID=5.0.17-openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10
VERSION_CODENAME="scarthgap"
```

observed 2026-11-29.

## 2. Services

`systemctl is-active weston-graphical-session seatd-weston`, at the start and
again at the end of the session:

```
active
active
```

observed 2026-11-29.

## 3. `modetest -M stm -p` (hex blobs dropped, property listing condensed)

```
CRTCs:
id	fb	pos	size
41	54	(0,0)	(1920x1080)
  #0 1920x1080 60.00 1920 2008 2052 2200 1080 1084 1089 1125 148500 flags: phsync, pvsync; type: preferred, driver
  props: 24 VRR_ENABLED (range 0 1) = 0; 28 GAMMA_LUT (blob) empty;
         29 GAMMA_LUT_SIZE (immutable) = 256

Planes:
id	crtc	fb	CRTC x,y	x,y	possible crtcs
34	41	54	0,0		0,0	0x00000001
  formats: AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 BG16 RG24 BG24 AR15 XR15 AR12 XR12 C8 YUYV YVYU UYVY VYUY
  type = Primary(1); IN_FORMATS decoded: every listed format LINEAR(0x0)
  COLOR_ENCODING: BT.601=0 BT.709=1, value 0
  COLOR_RANGE: limited=0 full=1, value 0
  alpha: range 0..65535, value 65535
  zpos: range 0..2, value 0
  rotation: rotate-0 rotate-90 rotate-180 rotate-270 reflect-x reflect-y, value 1
42	0	0	0,0		0,0	0x00000001
  formats: AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 BG16 RG24 BG24 AR15 XR15 AR12 XR12 C8 YUYV YVYU UYVY VYUY NV12 NV21 YU12 YV12
  type = Overlay(0); IN_FORMATS decoded: empty list
  COLOR_ENCODING: BT.601=0 BT.709=1, value 0
  COLOR_RANGE: limited=0 full=1, value 0
  alpha: range 0..65535, value 65535
  zpos: range 0..2, value 1
  rotation: rotate-0 reflect-x reflect-y, value 1
49	0	0	0,0		0,0	0x00000001
  formats: AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 BG16 RG24 BG24 AR15 XR15 AR12 XR12 C8
  type = Overlay(0); IN_FORMATS decoded: empty list
  (no COLOR_ENCODING or COLOR_RANGE property)
  alpha: range 0..65535, value 65535
  zpos: range 0..2, value 2
  rotation: rotate-0 reflect-x reflect-y, value 1
```

- Plane 34 drives CRTC 41 with fb 54; planes 42 and 49 are unused (crtc 0, fb 0). observed 2026-11-29
- Only plane 34 lists rotate-90/180/270; planes 42 and 49 list rotate-0 and the two reflects. observed 2026-11-29
- Only plane 42 lists NV12, NV21, YU12 and YV12; plane 49 has no YUV format and no COLOR_* property. observed 2026-11-29
- The IN_FORMATS blob of planes 42 and 49 decodes to an empty list in modetest, while their `formats:` line is full. Only plane 34's blob decodes to LINEAR entries. observed 2026-11-29
- The modifier for planes 42 and 49 is therefore not shown by this tool. inferred
- The CRTC fb id differs from the earlier snapshot (54, was 58) because Weston re-created its buffers. inferred

## 4. `modetest -M stm -c -e` (EDID bytes dropped)

```
Encoders:
id	crtc	type	possible crtcs	possible clones
31	41	DSI	0x00000001	0x00000001

Connectors:
id	encoder	status		name		size (mm)	modes	encoders
32	31	connected	HDMI-A-1       	480x270		8	31
  #0 1920x1080 60.00 1920 2008 2052 2200 1080 1084 1089 1125 148500 flags: phsync, pvsync; type: preferred, driver
  #1 1920x1080 59.94 ... 148352
  #2 1920x1080 50.00 ... 148500
  #3 1280x720 60.00 ... 74250
  #4 1280x720 59.94 ... 74176
  #5 1280x720 50.00 ... 74250
  #6 800x600 75.00 ... 49500
  #7 720x400 70.08 ... 28320
  props: EDID (immutable blob), DPMS On=0, link-status Good=0,
         non-desktop 0, TILE (empty), dithering Off=0
```

- One connector, named `HDMI-A-1` (id 32), connected, current mode 1920x1080 at 60 Hz. observed 2026-11-29
- The only encoder (31) has type DSI and is bound to CRTC 41. observed 2026-11-29
- The connector name is `HDMI-A-1`, the encoder type is DSI: the HDMI output sits behind a DSI-to-HDMI bridge. inferred
- No LVDS connector and no second connector appear. observed 2026-11-29

## 5. `/sys/kernel/debug/dri/*/state`

Readable as root without a mount. Physical and DMA addresses and the object
start address were trimmed.

```
plane[34]: plane-0
	crtc=crtc-0
	fb=54
		allocated by = weston
		refcount=2
		format=XR24 little-endian (0x34325258)
		modifier=0x0
		size=1920x1080
		layers:
			size[0]=1920x1080
			pitch[0]=7680
			offset[0]=0
			obj[0]: refcount=2 size=8294400 imported=yes
	crtc-pos=1920x1080+0+0
	src-pos=1920.000000x1080.000000+0.000000+0.000000
	rotation=1
	normalized-zpos=0
	color-encoding=ITU-R BT.601 YCbCr
	color-range=YCbCr limited range
	user_updates=0fps
plane[42]: plane-1
	crtc=(null)
	fb=0
	crtc-pos=0x0+0+0
	rotation=1
	normalized-zpos=1
	color-encoding=ITU-R BT.601 YCbCr
	color-range=YCbCr limited range
plane[49]: plane-2
	crtc=(null)
	fb=0
	crtc-pos=0x0+0+0
	rotation=1
	normalized-zpos=2
	color-encoding=ITU-R BT.601 YCbCr
	color-range=YCbCr limited range
crtc[41]: crtc-0
	enable=1
	active=1
	self_refresh_active=0
	plane_mask=1
	connector_mask=1
	encoder_mask=1
	mode: "1920x1080": 60 148500 1920 2008 2052 2200 1080 1084 1089 1125 0x48 0x5
	transfer_error=0
	fifo_underrun_error=0
	fifo_underrun_warning=0
	fifo_underrun_rotation=0
	fifo_underrun_threshold=128
connector[32]: HDMI-A-1
	crtc=crtc-0
	self_refresh_aware=0
	max_requested_bpc=0
	colorspace=Default
```

- The framebuffer on plane 34 was allocated by weston: XRGB8888, modifier 0x0 (linear), 1920x1080, pitch 7680, an imported dma-buf of 8294400 bytes. observed 2026-11-29
- `transfer_error`, `fifo_underrun_error`, `fifo_underrun_warning` and `fifo_underrun_rotation` are all 0, threshold 128. observed 2026-11-29
- Weston drives the CRTC through one plane. inferred
- Planes 42 and 49 show a COLOR_ENCODING line in the state dump, but plane 49 has no such property in modetest; the state dump prints the fields for every plane. inferred

## 6. `dmesg | grep -iE 'ltdc|dsi|adv7535|lvds|drm' | tail -n 60`

```
(no lines)
```

- The filter matched no line. The display driver messages are not in the current ring buffer (rotated out) or the filter does not see them. observed 2026-11-29
- I did not look further; the item covers exactly these six commands. inferred

## What this shows

- Weston and seatd were active before and after; the snapshot changed nothing. observed 2026-11-29
- With Weston running, only plane 34 is in use; planes 42 and 49 are free. observed 2026-11-29
- Plane capabilities match the earlier topology notes: rotation 90/180/270 only on plane 34, NV12 only on plane 42, zpos 0..2 and alpha 0..65535 on all three. observed 2026-11-29
- The connector name is `HDMI-A-1`; code that matches connector names must accept the hyphenated form. inferred
- No FIFO underrun or transfer error was counted while Weston ran. observed 2026-11-29
- Modifiers on planes 42 and 49 are not visible in this output (empty decoded IN_FORMATS). observed 2026-11-29
- Display driver kernel messages could not be captured (section 6). observed 2026-11-29
