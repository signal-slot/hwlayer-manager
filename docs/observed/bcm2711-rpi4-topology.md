# BCM2711 (Raspberry Pi 4, HVS5): topology and decoded IN_FORMATS

Second BCM2711 board after the reTerminal CM4, on a newer kernel. This page answers the HVS5
part of [`design/hvs-backend.md`](../design/hvs-backend.md) §11 Q3 (modifier set per
generation) and records the topology. Mode, zpos and two outputs (Q5, Q7) are in
[`bcm2711-rpi4-mode-zpos.md`](bcm2711-rpi4-mode-zpos.md); overlay counts and scaling are in
[`bcm2711-rpi4-sweep-scale.md`](bcm2711-rpi4-sweep-scale.md).

Tags: **observed 2026-11-28** = measured on the board on 2026-11-28 (host UTC); **read from
source** = from the named file; **inferred** = concluded here. These runs are portability
evidence for SoW §5.4 and §10. They never count toward M1, M2 or M3. No picture was checked:
**picture not measured: no camera or KVM**. The page holds no address, host name, user name or
serial.

## Setup, observed 2026-11-28

| Item | Value |
|---|---|
| Board | Raspberry Pi 4 (BCM2711, HVS5), Raspberry Pi OS, 64-bit |
| Kernel (`uname -r`) | `6.12.62+rpt-rpi-v8` (the CM4 runs `6.12.47+rpt-rpi-v8`) |
| Device | `/dev/dri/card1` = `vc4` ("Broadcom VC4 graphics"); `card0` = v3d |
| Commit | `d2738c9` (the integration tip). Built with `scripts/cross-aarch64.sh -p composition-drm --example probe --example props --example mode_test --example zpos_probe --example kms_sweep --example scale_probe --example plane_commit --example pending_probe` (aarch64 musl, static) |
| How run | Binaries copied to a fresh directory under the board's `/tmp`, run as an unprivileged user in the `video` group (no sudo), logs copied back, directory removed. Afterwards `/tmp` held nothing from the run (`ls`: no such directory) |
| Host UTC times | session 10:09:34Z to 10:11:58Z; `props` and `probe --raw` at 10:10:02Z |
| Display owner before and after | `display-manager`, `gdm`, `lightdm`, `sddm`, `weston`: all `inactive`; `fuser` on `/dev/dri/card*`: no holder. Nothing was stopped, so nothing had to be restored |
| Display state | `props` before the first and after the last tool: the two dumps are byte-identical (`diff`: no output). HDMI-A-1 connected and enabled, HDMI-A-2 disconnected, both before and after |
| Raw logs (scrubbed) | [`bcm2711-rpi4-2026-11-28/props-before.log`](bcm2711-rpi4-2026-11-28/props-before.log), [`probe-raw.log`](bcm2711-rpi4-2026-11-28/probe-raw.log), decoder output in [`judges.log`](bcm2711-rpi4-2026-11-28/judges.log) |

`scripts/scrub-kms-dump.py` made 0 replacements on every log (nothing to remove); the logs were
also searched for host, user and network names by hand (observed 2026-11-28).

## Topology, observed 2026-11-28

From `props /dev/dri/card1` and `probe --raw /dev/dri/card1`. CRTC index is the position in
the resource list (`possible_crtcs` bit n).

| Item | Value |
|---|---|
| Resources | 2 connectors, 6 CRTCs, 3 encoders, 60 planes. sysfs also shows a `Writeback-1` connector, which `probe` does not list (inferred: the tool does not set the writeback client cap) |
| CRTCs | 57 (index 0), 76 (1), 88 (2), 100 (3, active, `1080x1080@60`), 112 (4), 124 (5) |
| Connectors | 33 `HDMIA-1`: connected, 1 mode, EDID blob 256 bytes, on CRTC 100 through encoder 32 (`possible_crtcs 0b1000`). 42 `HDMIA-2`: disconnected, 0 modes |
| Driver caps | addfb2 modifiers 1, dumb buffers 1, cursor 64x64, async page flip 1, atomic async page flip 1 |

| Plane ids | Count | Type | `possible_crtcs` | zpos |
|---|---|---|---|---|
| 46, 65, 77, 89, 101, 113 | 6 | Primary | one each, `0b1` to `0b100000` | `0..=0` immutable |
| 125 to 290, step 11 | 16 | Overlay | `0b111110` (CRTC indices 1 to 5) | `1..=17` mutable |
| 301 to 642, step 11 | 32 | Overlay | `0b1` (CRTC index 0 only) | `1..=17` mutable |
| 653, 664, 675, 686, 697, 708 | 6 | Cursor | one each, `0b1` to `0b100000` | `1..=17` mutable, value 17 |

6 + 16 + 32 + 6 = 60. CRTC 100 (index 3) is reached by primary 89, the 16 shared overlays and
cursor 686: 18 planes (observed 2026-11-28).

- Every plane has the same 22 properties: `CHROMA_SITING_H/V`, `COLOR_ENCODING`,
  `COLOR_RANGE`, `CRTC_*`, `FB_ID`, `IN_FENCE_FD`, `IN_FORMATS`, `SCALING_FILTER`
  {Default, Nearest Neighbor}, `SRC_*`, `alpha` 0..=65535, `pixel blend mode`
  {None, Pre-multiplied, Coverage}, `rotation`, `type`, `zpos` (observed 2026-11-28).
- `rotation` is a bitmask with value 1 (rotate-0) on all 60 planes. `props` cannot print the
  supported bits (read from source, `crates/composition-drm/examples/props.rs` header), so
  the rotations the planes accept are not measured.
- `probe` keeps 16 planes for output 0: primary 89, overlays 125 to 268 (14) and cursor 686,
  and prints `dropped_reachable=279,290` (observed 2026-11-28). This is the `MAX_PLANES` = 16
  cut, the same line as the post-fix run in [`../vc4-plane-reach.md`](../vc4-plane-reach.md).

## Q3: raw IN_FORMATS per plane, observed 2026-11-28

`probe --raw` prints the blob as format:modifier pairs; `props` prints it grouped by
modifier. Both show **one blob, the same on all 60 planes**: 60 identical `IN_FORMATS (49)`
lines in `probe-raw.log`, and one distinct grouped block in `props-before.log`. The blob is
288 bytes, 35 formats, 5 modifiers, 49 format/modifier pairs.

Decoded with `python3 -I scripts/decode-modifiers.py < props-before.log` (each modifier
appears 60 times, once per plane):

```
     60 MODIFIER 0x0000000000000000 LINEAR
     60 MODIFIER 0x0700000000000001 BROADCOM_VC4_T_TILED
     60 MODIFIER 0x0700000000000003 BROADCOM_SAND64
     60 MODIFIER 0x0700000000000004 BROADCOM_SAND128
     60 MODIFIER 0x0700000000000005 BROADCOM_SAND256
```

Format-by-modifier table. It is the same for the primary, overlay and cursor types:

| Modifier | Decoded name | Formats | Pairs |
|---|---|---|---|
| `0x0700000000000001` | `BROADCOM_VC4_T_TILED` | XR24 AR24 AB24 XB24 RG16 BG16 AR15 XR15 | 8 |
| `0x0700000000000004` | `BROADCOM_SAND128` | NV12 NV21 P030 | 3 |
| `0x0700000000000003` | `BROADCOM_SAND64` | NV12 NV21 | 2 |
| `0x0700000000000005` | `BROADCOM_SAND256` | NV12 NV21 | 2 |
| `0x0000000000000000` | `LINEAR` | XR24 AR24 AB24 XB24 RG16 BG16 AR15 XR15 RG24 BG24 YU16 YV16 YU24 YV24 YU12 YV12 NV12 NV21 NV16 NV61 XR30 AR30 AB30 XB30 RGB8 BGR8 XR12 AR12 XB12 AB12 BX12 BA12 RX12 RA12 | 34 |

| Plane type | Planes | Blob |
|---|---|---|
| Primary | 6 (46, 65, 77, 89, 101, 113) | the table above |
| Overlay | 48 (16 shared, 32 on CRTC index 0) | the same |
| Cursor | 6 (653 to 708) | the same |

Findings:

- **No per-plane difference.** All plane types and all CRTC groups carry the same blob
  (observed 2026-11-28).
- The tiled modifiers come before linear in the blob, in the order 1, 4, 3, 5 (observed
  2026-11-28, the `props` grouping and the `probe --raw` pair order).
- SAND32 (code 2) and UIF (code 6) are not listed (observed 2026-11-28).
- P030 is listed only with SAND128 (observed 2026-11-28).
- `probe`'s own `formats (32)` line is the linear list cut to 32: it stops before RX12 and
  RA12 and leaves out P030 (observed 2026-11-28). This is the `MAX_FORMATS` cut of
  composition-drm, not a kernel limit (inferred, as on the CM4).
- TEST_ONLY of the listed pairs: see "Modifier sweep" in
  [`bcm2711-rpi4-sweep-scale.md`](bcm2711-rpi4-sweep-scale.md). In short: every listed pair
  the sweep can build passed ADDFB2 and TEST_ONLY on primary 89 and overlay 125, and every
  unlisted vendor pair was refused by ADDFB2 with `EINVAL` (observed 2026-11-28).

Answer to §11 Q3 for HVS5 (inferred from the rows above): on `6.12.62+rpt-rpi-v8` the blob
is T-tiled for the eight 16- and 32-bit RGB formats, SAND64/128/256 for NV12 and NV21, P030
only on SAND128, and linear for 34 formats. It is identical on every plane. It is also
identical to the CM4 blob on `6.12.47` (next section). So the HVS5 modifier set did not change
between these two kernels.

## Differences from the CM4

CM4 values come from [`bcm2711-cm4-topology.md`](bcm2711-cm4-topology.md),
[`bcm2711-cm4.md`](bcm2711-cm4.md) and the CM4 board dumps in
[`crates/composition-drm/tests/data/bcm2711/README.md`](../../crates/composition-drm/tests/data/bcm2711/README.md)
(`props-2026-11-27.txt`, observed 2026-11-27 there).

| Item | RPi4 (6.12.62), observed 2026-11-28 | CM4 (6.12.47), as recorded | Verdict |
|---|---|---|---|
| Kernel | `6.12.62+rpt-rpi-v8` | `6.12.47+rpt-rpi-v8` | differs: newer patch release |
| KMS card | `card1` (`card0` = v3d) | `card0` (`card1` = v3d) | differs: card numbering only |
| Connected output | HDMI-A-1, 1080x1080@60.069 on CRTC 100 (index 3) | DSI-1, 720x1280@60 on CRTC 90 (index 2); in a later trial also HDMI-A-1 on CRTC 102 | differs: other sink and CRTC |
| Connectors listed | 2 (HDMI x2) | 3 (DSI, HDMI x2) | differs: the Pi 4 has no DSI panel, so object ids are 2 lower (CRTCs 57 to 124 against 59 to 126; planes 46 to 708 against 48 to 710) |
| CRTCs | 6 | 6 | same |
| Planes | 60: 6 primary, 16 shared overlays (`0b111110`), 32 overlays on CRTC index 0 (`0b1`), 6 cursors | 60, the same split and masks | same |
| Planes that reach the active CRTC | 18 (1 primary, 16 overlays, 1 cursor) | 18 (README of the CM4 dumps) | same |
| zpos | primary `0..=0` immutable; overlays and cursors `1..=17` mutable, cursor value 17 | the same | same |
| Plane properties | 22 per plane, as listed above | the same set (CM4 dump README) | same |
| Rotation | bitmask, value rotate-0; supported bits not read | the same | same |
| Driver caps | addfb2 modifiers, async page flip, atomic async page flip, cursor 64x64 | the same | same |
| `IN_FORMATS` blob | 35 formats, 5 modifiers, same on all 60 planes | 35 formats, 5 modifiers, same on all 60 planes, the same groups | same |
| Modifier names | decoded with `decode-modifiers.py` | decoded from `drm_fourcc.h` numbering by hand | same names |
| `probe` cut | 16 kept, `dropped_reachable=279,290` | 16 kept, overlays 281 and 292 cut | same (ids shifted by 2) |

## Fold-in proposals

For plan #467. Exact lines to add. This item edits none of these files.

`docs/design/hvs-backend.md` §11, after item 3:

```
   HVS5 answer (observed 2026-11-28, Raspberry Pi 4, kernel 6.12.62+rpt-rpi-v8,
   docs/observed/bcm2711-rpi4-topology.md): the raw IN_FORMATS blob is identical on all
   60 planes (primary, overlay, cursor): T-tiled (0x0700000000000001) on XR24 AR24 AB24
   XB24 RG16 BG16 AR15 XR15; SAND128 (0x...04) on NV12 NV21 P030; SAND64 (0x...03) and
   SAND256 (0x...05) on NV12 NV21; linear on 34 formats. Same as the CM4 blob on 6.12.47.
   Names checked with scripts/decode-modifiers.py against drm_fourcc.h (v6.18).
```

`docs/design/hvs-backend.md` §11, after item 10:

```
   HVS5 on 6.12.62 (Raspberry Pi 4, observed 2026-11-28): planes, masks, zpos ranges and
   the IN_FORMATS blob match the CM4 on 6.12.47 (docs/observed/bcm2711-rpi4-topology.md).
```

`crates/composition-drm/src/profile/vc4.rs`, module doc, replace the last sentence of the
"Modifiers, HVS6" item:

```
//!   risks only a lost choice). HVS5 keeps the KMS list, which matches the
//!   source (source; blob observed 2026-11-27 on the CM4, kernel
//!   `6.12.47+rpt-rpi-v8`, and 2026-11-28 on a Raspberry Pi 4, kernel
//!   `6.12.62+rpt-rpi-v8`: the same 49 pairs on every plane).
```

`docs/vc4-plane-reach.md`, section "RPi4 (BCM2711)", after the "Device" paragraph:

```
Plane split (observed 2026-11-28, docs/observed/bcm2711-rpi4-topology.md): 6 primaries,
16 shared overlays (possible_crtcs 0b111110), 32 overlays on CRTC index 0 only, 6 cursors.
CRTC 100 is reached by primary 89, overlays 125 to 290 and cursor 686 (18 planes).
```

`docs/platform-capabilities.md`, a new section after "Broadcom BCM2711 (VC4 HVS, CM4 /
reTerminal)":

```
## Broadcom BCM2711 (VC4 HVS, Raspberry Pi 4)

Second BCM2711 board, kernel 6.12.62+rpt-rpi-v8, KMS on /dev/dri/card1, one HDMI sink
(1080x1080@60.069). Records: docs/observed/bcm2711-rpi4-topology.md,
docs/observed/bcm2711-rpi4-mode-zpos.md, docs/observed/bcm2711-rpi4-sweep-scale.md.
No camera or KVM: no picture checked. Portability evidence only; not M1 to M3.

| Item | Finding | Basis |
| --- | --- | --- |
| Planes | 60: 6 primary, 16 shared overlays, 32 overlays on CRTC index 0, 6 cursors; 18 reach the HDMI CRTC | observed 2026-11-28 |
| IN_FORMATS | one blob on all 60 planes: T-tiled on 8 RGB formats, SAND64/128/256 on NV12/NV21, P030 on SAND128 only, linear on 34 formats; same as the CM4 | observed 2026-11-28 |
```
