# RK3588 NanoPC-T6: read-only preflight for the AFBC and cursor session (2026-12-14)

Read-only facts for the coming AFBC session (`run-nanopc-t6-afbc`), gathered 2026-12-14 with
the repository's `probe` and `props` examples, the same way
[`rk3588-vop2-session-2026-12-14.md`](rk3588-vop2-session-2026-12-14.md) ran them. Nothing was
committed, no framebuffer was created, `afbc_probe` was not run, nothing was written to
`drm.debug`, nothing was mounted, no DRM, udev or seat setting was touched. Raw files:
[`rk3588-afbc-cursor-preflight-2026-12-14/`](rk3588-afbc-cursor-preflight-2026-12-14/).
Portability evidence only: this page makes no M1, M2 or M3 claim.

Tags: **observed (nanopc-t6, 2026-12-14)** = seen on the board in this preflight (board
`date -u` 17:33Z to 17:37Z); **read from source** = a statement of a named file;
**inferred** = reasoning; **not measured**.

## 1. Facts

| Fact | Value | Tag |
|---|---|---|
| Kernel | `uname -r` = `6.18.55-current-rockchip64`, kernel build date Sat Oct 3 2026 ([`probe-raw.txt`](rk3588-afbc-cursor-preflight-2026-12-14/probe-raw.txt), [`dmesg-baseline.txt`](rk3588-afbc-cursor-preflight-2026-12-14/dmesg-baseline.txt)) | observed (nanopc-t6, 2026-12-14) |
| DRM device | `card0`, driver `rockchip` 1.0.0; 2 connectors, 2 CRTCs (81, 82), 2 encoders; one output on CRTC 81, 1920x1080 at 60 Hz | observed (nanopc-t6, 2026-12-14) |
| Planes | 8: 33, 39 Primary; 45, 51, 57, 63, 69, 75 Overlay. Names from DRM state: 33 Cluster0-win0, 39 Cluster1-win0, 45 Cluster2-win0, 51 Cluster3-win0, 57 Esmart0-win0, 63 Esmart1-win0, 69 Esmart2-win0, 75 Esmart3-win0 ([`props-card0.txt`](rk3588-afbc-cursor-preflight-2026-12-14/props-card0.txt), [`drm-state-full.txt`](rk3588-afbc-cursor-preflight-2026-12-14/drm-state-full.txt)) | observed (nanopc-t6, 2026-12-14) |
| Cursor plane | **none**: the `type` enum is `{Overlay=0, Primary=1, Cursor=2}` and no plane has value 2; `probe` prints `cursor=-`. The cursor capability is 64x64 (`DRM_CAP_CURSOR_WIDTH/HEIGHT`), which the legacy cursor ioctl uses and is not a plane | observed (nanopc-t6, 2026-12-14) |
| Plane `type` | 33 and 39 Primary, the other six Overlay | observed (nanopc-t6, 2026-12-14) |
| `possible_crtcs` | 33: `0b01` (CRTC 81 only); 39: `0b10` (CRTC 82 only); 45, 51, 57, 63, 69, 75: `0b11` (81 and 82) | observed (nanopc-t6, 2026-12-14) |
| `zpos` | all eight: range 0..=7, mutable; values as found 33=0, 39=1, 45=2, 51=3, 57=4, 63=5, 69=6, 75=7 | observed (nanopc-t6, 2026-12-14) |
| `rotation` | `rotate-0` as found on the planes read | observed (nanopc-t6, 2026-12-14) |
| `/sys/module/drm/parameters/debug` | `0`, read at the start and at the end, never written | observed (nanopc-t6, 2026-12-14) |
| Plane in use as found | plane 33 (Cluster0-win0) on CRTC 81, framebuffer allocated by `fbcon`, XR24, modifier `0x0`, 1920x1080, pitch 7680, object size 8294400, buffer address printed as 0 in the VOP2 summary; CRTC 82 disabled | observed (nanopc-t6, 2026-12-14) |

## 2. Modifiers each plane lists (`IN_FORMATS`)

Decoded with `python3 -I scripts/decode-modifiers.py`
([`decode-modifiers.txt`](rk3588-afbc-cursor-preflight-2026-12-14/decode-modifiers.txt)).
Each Cluster plane (33, 39, 45, 51) lists **14 formats under 9 modifiers**, the same 14 formats
under every modifier: XR30 XB30 XR24 AR24 XB24 AB24 RG24 BG24 RG16 BG16 YU08 YU10 YUYV Y210. All
four Cluster planes list the identical set. Each Esmart plane (57, 63, 69, 75) lists
**21 formats under 1 modifier, `LINEAR`**: XR24 AR24 XB24 AB24 RG24 BG24 RG16 BG16 NV12 NV21
NV16 NV61 NV20 NV24 NV42 NV30 NV15 YVYU VYUY YUYV UYVY. Every figure in this section: observed
(nanopc-t6, 2026-12-14).

| Modifier | Decoded | Cluster 33, 39, 45, 51 | Esmart 57, 63, 69, 75 |
|---|---|---|---|
| `0x0000000000000000` | LINEAR | not listed | listed |
| `0x0800000000000001` | ARM_AFBC(16x16) | listed | not listed |
| `0x0800000000000011` | ARM_AFBC(16x16\|YTR) | listed | not listed |
| `0x0800000000000041` | ARM_AFBC(16x16\|SPARSE) | listed | not listed |
| `0x0800000000000051` | ARM_AFBC(16x16\|YTR\|SPARSE) | listed | not listed |
| `0x0800000000000071` | ARM_AFBC(16x16\|YTR\|SPLIT\|SPARSE) | listed | not listed |
| `0x0800000000000081` | ARM_AFBC(16x16\|CBR) | listed | not listed |
| `0x0800000000000091` | ARM_AFBC(16x16\|YTR\|CBR) | listed | not listed |
| `0x08000000000000c1` | ARM_AFBC(16x16\|SPARSE\|CBR) | listed | not listed |
| `0x08000000000000d1` | ARM_AFBC(16x16\|YTR\|SPARSE\|CBR) | listed | not listed |

No plane lists AFBC 32x8 (or 64x4, or TILED). Only AFBC 16x16 variants exist on this board.
(observed (nanopc-t6, 2026-12-14)). `probe` without `--raw` prints only the first 32 of the 126
format/modifier pairs of a Cluster plane per line; `props` is the complete listing (observed
(nanopc-t6, 2026-12-14)).

**For `afbc_probe` (inferred from the listing):** use Cluster planes 33, 39, 45, 51 only, with
any of the nine 16x16 modifiers above; `0x0800000000000051` (YTR+SPARSE) is a sensible first
choice for XR24, since the RGB formats mandate YTR in the driver comment. Do not use 32x8 or any
other block size, and do not give an AFBC buffer to an Esmart plane (it lists only LINEAR).
CRTC 81 is reachable by all eight planes except 39; CRTC 82 has no connected output.
A linear buffer on a Cluster plane is not listed by `IN_FORMATS`; the earlier sessions found it
accepted anyway (observed 2026-11-28 and 2026-12-14, `docs/platform-capabilities.md`).

## 3. Debugfs readability (read only, nothing mounted)

| Check | Result | Tag |
|---|---|---|
| debugfs mounted | already mounted at `/sys/kernel/debug` (`rw,nosuid,nodev,noexec,relatime`); the preflight ran as uid 0 ([`debugfs-readability.txt`](rk3588-afbc-cursor-preflight-2026-12-14/debugfs-readability.txt)) | observed (nanopc-t6, 2026-12-14) |
| `/sys/kernel/debug/dri/*/summary` | **does not exist** at that path: `head` says "No such file or directory" ([`debugfs-read.txt`](rk3588-afbc-cursor-preflight-2026-12-14/debugfs-read.txt)) | observed (nanopc-t6, 2026-12-14) |
| VOP2 summary | exists at `/sys/kernel/debug/dri/display-subsystem/vop2/summary` (also `regs`, `active_regs`) and reads: Video Port0 ACTIVE, HDMI-A-1, 1920x1080p60, Cluster0-win0 ACTIVE XR24, zpos 0, src and dst 1920x1080, pitch 7680; Video Port1 DISABLED ([`vop2-summary.txt`](rk3588-afbc-cursor-preflight-2026-12-14/vop2-summary.txt)) | observed (nanopc-t6, 2026-12-14) |
| `/sys/kernel/debug/dri/*/state` | reads, through `dri/0/state` and `dri/display-subsystem/state` (the same node): all eight planes with fb, format, modifier, size, pitch, zpos ([`drm-state-full.txt`](rk3588-afbc-cursor-preflight-2026-12-14/drm-state-full.txt), [`debugfs-read.txt`](rk3588-afbc-cursor-preflight-2026-12-14/debugfs-read.txt)) | observed (nanopc-t6, 2026-12-14) |
| Other nodes under `dri/display-subsystem/` | `clients`, `crtc-0`, `crtc-1`, `encoder-0/1`, `framebuffer`, `gem_names`, `HDMI-A-1/2`, `internal_clients`, `name`, `state`, `vop2` | observed (nanopc-t6, 2026-12-14) |
| Consequence | `run-nanopc-t6-afbc` can read the plane state (`[AFBC]` and modifier) from `dri/display-subsystem/vop2/summary` and `state`; the glob `dri/*/summary` used in the plan finds nothing here | inferred |

## 4. Baseline dmesg

`dmesg | grep -iE "rockchip|vop2|drm|afbc|cursor"` gave 97 lines from a 1000-line ring that
starts at boot time 0.000 ([`dmesg-baseline.txt`](rk3588-afbc-cursor-preflight-2026-12-14/dmesg-baseline.txt)):
the first line is the kernel banner, the last matching boot-time lines are `rockchip-drm
display-subsystem: bound fdd90000.vop`. No line contains `afbc` or `cursor`, no refusal, flip
timeout or underrun (observed (nanopc-t6, 2026-12-14)).
`python3 -I scripts/drm-dmesg-scan.py dmesg-baseline.txt --soc rk3588` printed
`DMESG-SCAN: rk3588 clean` ([`dmesg-scan.txt`](rk3588-afbc-cursor-preflight-2026-12-14/dmesg-scan.txt))
(observed (nanopc-t6, 2026-12-14)). The scanner as of this commit does not yet know the Cluster
AFBC quirk string (that is the running item `dmesg-scan-afbc`); the baseline has no such string
either way (observed (nanopc-t6, 2026-12-14)).

## 5. KVM still as found, with its verdict

[`kvm-as-found.png`](rk3588-afbc-cursor-preflight-2026-12-14/kvm-as-found.png) is a 1920x1080
still of the screen as found, taken through the KVM's screenshot tool (observed (nanopc-t6,
2026-12-14)). It shows the **fbcon text console** (kernel messages from the KVM's own USB
gadget), no graphical client, consistent with plane 33 holding an `fbcon` framebuffer in
section 1 (observed (nanopc-t6, 2026-12-14)). `scripts/kvm-snapshot.sh` was not used: it needs the
KVM web address and login in the environment, which this session does not have; the picture
came from the MCP screenshot tool instead.

Redaction: the still contained a network hardware address, a USB serial string and a journal
identifier in about ten text lines; those rows were blacked out (left 1100 pixels of each row)
and the file written as PNG. The unredacted JPEG is not kept. The judged regions are the blank
right side of the screen, away from the redactions.

`python3 scripts/camera-check.py kvm-as-found.png expect-console.json`
([`expect-console.json`](rk3588-afbc-cursor-preflight-2026-12-14/expect-console.json),
[`camera-check.txt`](rk3588-afbc-cursor-preflight-2026-12-14/camera-check.txt)), exit 0:

```
PASS  right-blank-top  measured (  0.0,  0.0,  0.0) expected (  0.0,  0.0,  0.0) distance    0.0 tol  40.0
PASS  right-blank-bottom measured (  0.0,  0.0,  0.0) expected (  0.0,  0.0,  0.0) distance    0.0 tol  40.0
VERDICT: PASS
```

The verdict says only that the screen shows a text console with black on the right: a baseline
for "screen as found" (observed (nanopc-t6, 2026-12-14)). The expectation file is a preflight
baseline and no test of AFBC.

## 6. Comparison with the read-from-source predictions

Against [`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md). Only
the predictions this read-only preflight can check are marked; the P rows of its section 6 are
commit and TEST_ONLY predictions and stay **not measured**.

| Prediction (source page) | Preflight | Mark |
|---|---|---|
| §2: Cluster planes list 14 formats XR30 XB30 XR24 AR24 XB24 AB24 RG24 BG24 RG16 BG16, YUV420 8 bit and 10 bit, YUYV, Y210 (read from source `REG:58-73`) | 14 formats, the same names (`YU08`, `YU10` are the fourccs of YUV420 8 and 10 bit) (observed (nanopc-t6, 2026-12-14)) | matching |
| §2: nine Arm AFBC modifiers, all 16x16: plain, SPARSE, YTR, CBR, YTR+SPARSE, CBR+SPARSE, YTR+CBR, YTR+CBR+SPARSE, YTR+SPARSE+SPLIT | the nine are exactly these (section 2) (observed (nanopc-t6, 2026-12-14)) | matching |
| §2: no `LINEAR` and no 32x8 on a Cluster list | `LINEAR` not listed, no 32x8 (observed (nanopc-t6, 2026-12-14)) | matching |
| §2: the 32x8 table is wired to no RK3588 window | no plane lists 32x8 (observed (nanopc-t6, 2026-12-14)) | matching |
| §2: Esmart windows list linear only | one modifier, `LINEAR`, 21 formats (observed (nanopc-t6, 2026-12-14)) | matching |
| §2: eight windows, Cluster0-3 and Esmart0-3 | eight planes with those names (observed (nanopc-t6, 2026-12-14)) | matching |
| §1 and §5: two CRTCs, `nlayers` = 8 / 2 = 4 | two CRTCs observed; the layer budget itself is not readable here | CRTCs matching; `nlayers` not measured |
| §4.4: Cluster windows have rotation properties (`supported_rotations`) | `rotation` property present on the planes read, value `rotate-0`; the supported bit set was not decoded | not measured |
| §6 P1 to P3c (TEST_ONLY and commit outcomes), §8 recording list | not run: this preflight commits nothing | not measured |
| §8: the plane debugfs summary shows `[AFBC]` | the summary exists at `dri/display-subsystem/vop2/summary` and reads, but its text for a linear XR24 window has no `[AFBC]` tag; whether an AFBC window prints one is not seen | not measured |

No prediction differs. One planning point differs from the plan's wording, not from the source
page: the debugfs path is `dri/display-subsystem/vop2/summary`, not `dri/*/summary` (section 3).
The source page's "no cursor" expectation is the topic of the item `src-rk3588-cursor` (not read
here); the observed fact is section 1: no cursor plane.

## 7. Not measured

- Any AFBC framebuffer, TEST_ONLY or commit; two Clusters with AFBC; a five-plane request: not measured.
- Whether `rotation` on a Cluster lists ROTATE_90/270 and reflect bits: not measured.
- Anything on CRTC 82: its connector is disconnected, so it is not exercised.

## 8. Hygiene

Tools: `probe` and `props` cross-built with `scripts/cross-aarch64.sh --locked -p composition-drm
--example probe --example props`, copied into a fresh temporary directory on the board and
removed afterwards (observed (nanopc-t6, 2026-12-14)). The board was left as found: no reboot, no
module load, no service stop, `drm.debug` still `0` (observed (nanopc-t6, 2026-12-14)). The
temporary directory name and the host name were replaced by placeholders in the raw files.
