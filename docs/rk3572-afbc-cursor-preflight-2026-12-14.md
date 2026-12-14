# RK3572 (OK3572-C) AFBC and cursor session preflight, read-only (2026-12-14)

Read-only fact-gathering on the Forlinx OK3572-C before the AFBC/cursor board session. Nothing
was committed to the display, no framebuffer was created, weston was not stopped, and
`drm.debug`, debugfs, DRM, udev and seat configuration were not touched. **Portability
evidence only**: no M1, M2 or M3 claim.

Tags: **observed (ok3572-c, 2026-12-14)** = seen on the board in this preflight;
**read from source** = read in the named page; **inferred** = reasoned; **not measured**.
Raw files: [`rk3572-afbc-cursor-preflight-2026-12-14/`](rk3572-afbc-cursor-preflight-2026-12-14/).

Comparison source: [`rk3572-display-source.md`](rk3572-display-source.md). The page
`rk3572-vop2-afbc-cursor-source-2026-12-14.md` is not merged at the time of writing, so there is
no comparison with it (not measured).

## 1. Method

`probe --raw` and `props` (examples of `crates/composition-drm`, built with
`scripts/cross-aarch64.sh --locked -p composition-drm --example probe --example props`) were
copied to a `mktemp -d` directory on the board and run against `/dev/dri/card0` while weston
held it; the directory was removed afterwards. Both listed everything without DRM master
(observed (ok3572-c, 2026-12-14); [`probe-raw.txt`](rk3572-afbc-cursor-preflight-2026-12-14/probe-raw.txt),
[`props.txt`](rk3572-afbc-cursor-preflight-2026-12-14/props.txt)). Other reads were plain `cat`
of sysfs, `/proc` and debugfs files, and `dmesg`. The CPU serial line of the kernel log is
redacted in the stored copy.

## 2. System state

| Fact | Value | Tag |
|---|---|---|
| `uname -r` | `6.12.58` (`#1 SMP Wed Jun 3 17:53:48 CST 2026`) | observed (ok3572-c, 2026-12-14) |
| `pidof weston` at the start | `685` (with `weston-keyboard` and `weston-desktop-shell` children) | observed (ok3572-c, 2026-12-14) |
| `/sys/module/drm/parameters/debug` | `0` (read only) | observed (ok3572-c, 2026-12-14) |
| debugfs | already mounted at `/sys/kernel/debug` (`rw`) before this preflight; not mounted by it | observed (ok3572-c, 2026-12-14) |
| `/sys/kernel/debug/dri/0/summary` | readable as is, 42 lines: VP0 active 1920x1080p60 on HDMI-A-1 with Esmart0-win0 showing a 1024x600 XR24 source at dst `38,0` 1844x1080; VP1 active ([`debugfs-summary.txt`](rk3572-afbc-cursor-preflight-2026-12-14/debugfs-summary.txt)) | observed (ok3572-c, 2026-12-14) |
| `/sys/kernel/debug/dri/0/state` | readable as is, 156 lines; names the planes; `Cursor0` (77) has `crtc=(null) fb=0` ([`debugfs-state.txt`](rk3572-afbc-cursor-preflight-2026-12-14/debugfs-state.txt)) | observed (ok3572-c, 2026-12-14) |
| Listing while weston runs | works; `probe` and `props` open the card read-write, set the universal-planes and atomic client caps and only read | observed (ok3572-c, 2026-12-14) |
| Weston after the preflight | `pidof weston` printed `685` again (same process, [`weston-final.txt`](rk3572-afbc-cursor-preflight-2026-12-14/weston-final.txt)) | observed (ok3572-c, 2026-12-14) |

Start state: [`system-state.txt`](rk3572-afbc-cursor-preflight-2026-12-14/system-state.txt).

## 3. Planes

Driver `rockchip` 4.0.0, CRTC 94 (`video_port0`, HDMI-A-1, 1920x1080@60) and CRTC 141
(`video_port1`, DSI-1, 1024x600). zpos is mutable `0..=9` on every plane (observed
(ok3572-c, 2026-12-14)).

| Plane | Name (debugfs) | Type | possible_crtcs | Formats | Modifiers | Tag |
|---|---|---|---|---|---|---|
| 59 | Esmart0-win0 | Primary | `0b01` (94) | 30 | linear only | observed (ok3572-c, 2026-12-14) |
| 106 | Esmart1-win0 | Primary | `0b10` (141) | 30 | linear only | observed (ok3572-c, 2026-12-14) |
| 149 | Cluster0-win0 | Overlay | `0b11` (94, 141) | 27 | 20 | observed (ok3572-c, 2026-12-14) |
| 167 | Cluster1-win0 | Overlay | `0b11` (94, 141) | 27 | 20 | observed (ok3572-c, 2026-12-14) |
| 184 | Msmart0-win0 | Overlay | `0b01` (94) | 25 | linear only | observed (ok3572-c, 2026-12-14) |
| 203 | Msmart1-win0 | Overlay | `0b10` (141) | 25 | linear only | observed (ok3572-c, 2026-12-14) |
| 77 | Cursor0 | Cursor | `0b01` (94) | 14 | linear only | observed (ok3572-c, 2026-12-14) |
| 124 | Cursor1 | Cursor | `0b10` (141) | 14 | linear only | observed (ok3572-c, 2026-12-14) |

Compared with `rk3572-display-source.md` (Q1, read from source): the source table has ten
windows; the two Cluster sub-windows are missing here, and the baseline kernel log says so
(section 5). The eight planes seen match the source's Esmart, Cluster, Msmart and Cursor
classes, the Cluster-only AFBC and the Cursor list of 14 formats (read from source; observed
(ok3572-c, 2026-12-14)).

CRTC 94 reaches four non-cursor planes (59, 149, 167, 184) and Cursor0 (77), five in all.
A 5-plane request of five non-cursor planes on one CRTC is therefore not possible on this
kernel; five planes on CRTC 94 means four plus the cursor (inferred from the listing).

### Cluster modifiers (planes 149 and 167)

Both list the same 20 modifiers, decoded with `python3 -I scripts/decode-modifiers.py`
([`modifiers-decoded.txt`](rk3572-afbc-cursor-preflight-2026-12-14/modifiers-decoded.txt)):

- linear `0x0`;
- 16 Arm AFBC 32x8 variants `0x0800000000000002` + `0x10*k` (k = 0..15): the base block with
  every combination of YTR (`0x10`), SPLIT (`0x20`), SPARSE (`0x40`) and CBR (`0x80`);
- three Rockchip vendor modifiers `0x0b00000000000002`, `0x0b00000000000003`,
  `0x0b10000000000001`. The decoder of this repository names them `MTK 0x...` (it does not
  know them as Rockchip yet); the name is not evidence, the value is. Their meaning is not
  decoded here (not measured).

All observed (ok3572-c, 2026-12-14). AFBC 16x16 (`0x0800000000000001`) is not listed. Plain
32x8 (`0x0800000000000002`) and the SPARSE variants (`...42`, `...52`, `...62`, `...72`) are
listed. Not every format carries all 20: the pairing is in the IN_FORMATS lines of
`probe-raw.txt`. Esmart, Msmart and Cursor list linear only, so AFBC is Cluster-only on this
kernel, as the source says (read from source, observed (ok3572-c, 2026-12-14)). The Clusters'
`SCALE_RATE` is `4..=8` (observed (ok3572-c, 2026-12-14)).

## 4. Cursor plane (Cursor0, plane 77)

| Property or fact | Value | Tag |
|---|---|---|
| type, possible_crtcs | Cursor, `0b01` (CRTC 94) | observed (ok3572-c, 2026-12-14) |
| IN_FORMATS | 14 formats, linear only: XR30 AR30 XB30 AB30 XR24 AR24 XB24 AB24 RG16 BG16 AR15 AB15 XR15 XB15 | observed (ok3572-c, 2026-12-14) |
| `INPUT_WIDTH`/`INPUT_HEIGHT`/`OUTPUT_WIDTH`/`OUTPUT_HEIGHT` | immutable, range `0..=256` | observed (ok3572-c, 2026-12-14) |
| `SCALE_RATE` | immutable, range `1..=1` (no scaling) | observed (ok3572-c, 2026-12-14) |
| DRM caps `CURSOR_WIDTH`/`CURSOR_HEIGHT` | 64 and 64 (legacy cursor ioctl hint) | observed (ok3572-c, 2026-12-14) |
| zpos | mutable `0..=9`, current 9 (debugfs `normalized-zpos=6`) | observed (ok3572-c, 2026-12-14) |
| `rotation` | mutable, value 1 | observed (ok3572-c, 2026-12-14) |
| other properties | `alpha`, `pixel blend mode` (None, Pre-multiplied, Coverage), `ASYNC_COMMIT`, `SHARE_ID` 77, `BACKGROUND`, `colorkey`, `alpha_map`, `COLOR_ENCODING`, `COLOR_RANGE`, `EOTF`, `NAME` 64 | observed (ok3572-c, 2026-12-14) |
| Current state | no CRTC, `fb=0`, no position | observed (ok3572-c, 2026-12-14) |

The 256 range agrees with the source's 256x256 Cursor window (`rk3572-display-source.md` Q1
table, read from source). Which sizes above 64 an atomic commit accepts is not measured.
Cursor1 (124) matches Cursor0 for CRTC 141 (observed (ok3572-c, 2026-12-14)).

## 5. Baseline kernel log

Filtered `dmesg` for `rockchip|vop2|drm|afbc|cursor` (83 lines of a 1159-line log):
[`dmesg-baseline.txt`](rk3572-afbc-cursor-preflight-2026-12-14/dmesg-baseline.txt).

- `Cursor0 as cursor plane for vp0` and the same for Cursor1.
- `unsupported AFBC format NV12 little-endian (0x3231564e)`, `failed to init overlay plane
  Cluster0-win1`, `failed to init overlay plane Cluster1-win1`.
- `failed to init opp info`, `Unsupported VOP aclk dvfs`, `Initialized rockchip 4.0.0 for
  display-subsystem on minor 0`.
- No Cluster AFBC quirk warning; the only `afbc` line is the NV12 one above.

All observed (ok3572-c, 2026-12-14). The quirk is a commit-time `DRM_WARN` (read from source,
`rk3572-vop2-session-2026-12-14.md`), so its absence here says nothing about a two-Cluster
AFBC commit (not measured).

## 6. KVM still as found

[`kvm-as-found.jpg`](rk3572-afbc-cursor-preflight-2026-12-14/kvm-as-found.jpg): 1920x1080 JPEG
of the HDMI output from the KVM's screenshot tool: the weston desktop background with 38 px
black bars at left and right, matching the Esmart0 destination `38,0` 1844x1080 of the summary
(observed (ok3572-c, 2026-12-14)).

Judged with `python3 -I scripts/camera-check.py kvm-as-found.jpg expect-weston-desktop.json
--panel full --rotation 0` (the expectation file of the 2026-12-14 session, copied beside the
still; [`camera-check.txt`](rk3572-afbc-cursor-preflight-2026-12-14/camera-check.txt)):

```
PASS  desktop-centre   measured (129.9,121.9,119.9) expected (128.0,122.0,122.0) distance    2.8 tol  40.0
PASS  left-bar         measured ( 16.0, 16.0, 16.0) expected ( 16.0, 16.0, 16.0) distance    0.0 tol  40.0
PASS  right-bar        measured ( 16.0, 16.0, 16.0) expected ( 16.0, 16.0, 16.0) distance    0.0 tol  40.0
VERDICT: PASS
```

Observed (ok3572-c, 2026-12-14). `scripts/kvm-snapshot.sh` needs the KVM's web address and login
in the environment, which this task did not have; the still came from the KVM's MCP tool
(observed (ok3572-c, 2026-12-14)). The `kvm-snapshot.sh` path was not run (not measured).

## 7. What the session can use

- Cluster planes 149 and 167 both reach CRTC 94 and list plain AFBC 32x8, its SPARSE variants
  and linear (observed (ok3572-c, 2026-12-14)).
- Cursor0 takes the 14 linear formats with a 256 range and no scaling; position fields are
  mutable (observed (ok3572-c, 2026-12-14)).
- CRTC 94 reaches only four non-cursor planes (inferred from the listing).
- debugfs `summary` and `state` can be read as they are, with weston running, for before and
  after comparison (observed (ok3572-c, 2026-12-14)).
- Taking DRM master needs weston stopped through `/etc/init.d/S49weston` (read from source:
  `rk3572-vop2-session-2026-12-14.md`, which used the display guard).
