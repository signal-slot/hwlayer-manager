# RK3588 VOP2 rotation session, NanoPC-T6 (2026-11-28)

Answers part of Q3 of [`rk3588-backend-design.md`](rk3588-backend-design.md) section 7 (how a profile identifies a window class), measured as the rotation and reflect values each plane accepts. It uses the `rotation_probe` example (`crates/composition-drm/examples/rotation_probe.rs`). Predictions come from [`rk3588-vop2-scale-transform-source.md`](rk3588-vop2-scale-transform-source.md) and [`rk3588-window-class-source.md`](rk3588-window-class-source.md); the earlier topology session is [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md).

**Portability evidence.** Never counts toward M1, M2 or M3. Every request was `DRM_MODE_ATOMIC_TEST_ONLY`; nothing was committed.

## Setup

| Item | Value | Tag |
|---|---|---|
| Kernel | `6.18.55-current-rockchip64`, driver `rockchip` 1.0.0 | observed 2026-11-28 22:14Z |
| Device | `/dev/dri/card0`, one active CRTC (id 81) | observed 2026-11-28 22:14Z |
| Display manager | `display-manager`, `gdm`, `lightdm`, `sddm`, `weston`: `inactive` before the run. `display-guard.sh stop` printed `DISPLAY-GUARD none` (nothing to stop) and `restore` printed `DISPLAY-GUARD none`. All four still `inactive` afterwards, i.e. as found | observed 2026-11-28 22:14Z |
| Binary | `rotation_probe` cross-built with `scripts/cross-aarch64.sh --locked -p composition-drm --example rotation_probe` (static aarch64 musl), copied to the board's `/tmp`, removed afterwards with its log and the guard script. `/tmp` held only systemd private directories afterwards | observed 2026-11-28 22:14Z |
| Judging | `scripts/rotation-probe-expect.py` is on the tip but could not read this log: it expects `result=errno=<n>`, while the example prints `errno=22(EINVAL)`. It exited with `bad ROT result`. The table below was judged by hand. The mismatch is reported to the planner; the script and the example were not changed | observed 2026-11-28 |

## Raw log (full output, exit status 0)

```text
DATE 2026-11-28T22:14:11Z
KERNEL 6.18.55-current-rockchip64
DEVICE /dev/dri/card0
DRIVER rockchip version 1.0.0
CRTC id 81
PLANE id 33 Primary rotation_current=0x1
PLANE id 39 Primary rotation_current=0x1
PLANE id 45 Overlay rotation_current=0x1
PLANE id 51 Overlay rotation_current=0x1
PLANE id 57 Overlay rotation_current=0x1
PLANE id 63 Overlay rotation_current=0x1
PLANE id 69 Overlay rotation_current=0x1
PLANE id 75 Overlay rotation_current=0x1
ROT plane=33 type=Primary value=rotate-0 bits=0x01 result=ok
ROT plane=33 type=Primary value=rotate-90 bits=0x02 result=ok
ROT plane=33 type=Primary value=rotate-180 bits=0x04 result=errno=22(EINVAL)
ROT plane=33 type=Primary value=rotate-270 bits=0x08 result=ok
ROT plane=33 type=Primary value=reflect-x bits=0x11 result=ok
ROT plane=33 type=Primary value=reflect-y bits=0x21 result=ok
ROT plane=33 type=Primary value=rotate-90+reflect-x bits=0x12 result=ok
ROT plane=33 type=Primary value=reflect-x+reflect-y bits=0x31 result=ok
ROT plane=39 type=Primary result=skipped reason=no active CRTC reachable
ROT plane=45 type=Overlay value=rotate-0 bits=0x01 result=ok
ROT plane=45 type=Overlay value=rotate-90 bits=0x02 result=ok
ROT plane=45 type=Overlay value=rotate-180 bits=0x04 result=errno=22(EINVAL)
ROT plane=45 type=Overlay value=rotate-270 bits=0x08 result=ok
ROT plane=45 type=Overlay value=reflect-x bits=0x11 result=ok
ROT plane=45 type=Overlay value=reflect-y bits=0x21 result=ok
ROT plane=45 type=Overlay value=rotate-90+reflect-x bits=0x12 result=ok
ROT plane=45 type=Overlay value=reflect-x+reflect-y bits=0x31 result=ok
ROT plane=51 type=Overlay value=rotate-0 bits=0x01 result=ok
ROT plane=51 type=Overlay value=rotate-90 bits=0x02 result=ok
ROT plane=51 type=Overlay value=rotate-180 bits=0x04 result=errno=22(EINVAL)
ROT plane=51 type=Overlay value=rotate-270 bits=0x08 result=ok
ROT plane=51 type=Overlay value=reflect-x bits=0x11 result=ok
ROT plane=51 type=Overlay value=reflect-y bits=0x21 result=ok
ROT plane=51 type=Overlay value=rotate-90+reflect-x bits=0x12 result=ok
ROT plane=51 type=Overlay value=reflect-x+reflect-y bits=0x31 result=ok
ROT plane=57 type=Overlay value=rotate-0 bits=0x01 result=ok
ROT plane=57 type=Overlay value=rotate-90 bits=0x02 result=errno=22(EINVAL)
ROT plane=57 type=Overlay value=rotate-180 bits=0x04 result=errno=22(EINVAL)
ROT plane=57 type=Overlay value=rotate-270 bits=0x08 result=errno=22(EINVAL)
ROT plane=57 type=Overlay value=reflect-x bits=0x11 result=errno=22(EINVAL)
ROT plane=57 type=Overlay value=reflect-y bits=0x21 result=ok
ROT plane=57 type=Overlay value=rotate-90+reflect-x bits=0x12 result=errno=22(EINVAL)
ROT plane=57 type=Overlay value=reflect-x+reflect-y bits=0x31 result=errno=22(EINVAL)
ROT plane=63 type=Overlay value=rotate-0 bits=0x01 result=ok
ROT plane=63 type=Overlay value=rotate-90 bits=0x02 result=errno=22(EINVAL)
ROT plane=63 type=Overlay value=rotate-180 bits=0x04 result=errno=22(EINVAL)
ROT plane=63 type=Overlay value=rotate-270 bits=0x08 result=errno=22(EINVAL)
ROT plane=63 type=Overlay value=reflect-x bits=0x11 result=errno=22(EINVAL)
ROT plane=63 type=Overlay value=reflect-y bits=0x21 result=ok
ROT plane=63 type=Overlay value=rotate-90+reflect-x bits=0x12 result=errno=22(EINVAL)
ROT plane=63 type=Overlay value=reflect-x+reflect-y bits=0x31 result=errno=22(EINVAL)
ROT plane=69 type=Overlay value=rotate-0 bits=0x01 result=ok
ROT plane=69 type=Overlay value=rotate-90 bits=0x02 result=errno=22(EINVAL)
ROT plane=69 type=Overlay value=rotate-180 bits=0x04 result=errno=22(EINVAL)
ROT plane=69 type=Overlay value=rotate-270 bits=0x08 result=errno=22(EINVAL)
ROT plane=69 type=Overlay value=reflect-x bits=0x11 result=errno=22(EINVAL)
ROT plane=69 type=Overlay value=reflect-y bits=0x21 result=ok
ROT plane=69 type=Overlay value=rotate-90+reflect-x bits=0x12 result=errno=22(EINVAL)
ROT plane=69 type=Overlay value=reflect-x+reflect-y bits=0x31 result=errno=22(EINVAL)
ROT plane=75 type=Overlay value=rotate-0 bits=0x01 result=ok
ROT plane=75 type=Overlay value=rotate-90 bits=0x02 result=errno=22(EINVAL)
ROT plane=75 type=Overlay value=rotate-180 bits=0x04 result=errno=22(EINVAL)
ROT plane=75 type=Overlay value=rotate-270 bits=0x08 result=errno=22(EINVAL)
ROT plane=75 type=Overlay value=reflect-x bits=0x11 result=errno=22(EINVAL)
ROT plane=75 type=Overlay value=reflect-y bits=0x21 result=ok
ROT plane=75 type=Overlay value=rotate-90+reflect-x bits=0x12 result=errno=22(EINVAL)
ROT plane=75 type=Overlay value=reflect-x+reflect-y bits=0x31 result=errno=22(EINVAL)
SUMMARY rotation_probe: planes=8 tried=56 ok=29 refused=27 skipped=1
VERDICT rotation_probe: DONE
```

## Per-plane table (what each plane accepted in TEST_ONLY)

Plane ids and types are from the `PLANE` lines. The window class is inferred (see below). Value bits: `0x01` rotate-0, `0x02` rotate-90, `0x04` rotate-180, `0x08` rotate-270, `0x10` reflect-x, `0x20` reflect-y. In the log, `reflect-x` is bits `0x11` and `reflect-y` is `0x21` because rotate-0 is included; `rotate-90+reflect-x` is `0x12`; `reflect-x+reflect-y` is `0x31`.

| Plane | Type | Class (inferred) | Accepted | Refused (EINVAL) | Tag |
|---|---|---|---|---|---|
| 33 | Primary | Cluster0 | rotate-0, rotate-90, rotate-270, reflect-x, reflect-y, rotate-90+reflect-x, reflect-x+reflect-y | rotate-180 | observed 2026-11-28 22:14Z |
| 39 | Primary | Cluster1 | none tried: skipped, no active CRTC reachable | n/a | observed 2026-11-28 22:14Z |
| 45 | Overlay | Cluster2 | same as plane 33 | rotate-180 | observed 2026-11-28 22:14Z |
| 51 | Overlay | Cluster3 | same as plane 33 | rotate-180 | observed 2026-11-28 22:14Z |
| 57 | Overlay | Esmart0 | rotate-0, reflect-y | rotate-90, rotate-180, rotate-270, reflect-x, rotate-90+reflect-x, reflect-x+reflect-y | observed 2026-11-28 22:14Z |
| 63 | Overlay | Esmart1 | same as plane 57 | same as plane 57 | observed 2026-11-28 22:14Z |
| 69 | Overlay | Esmart2 | same as plane 57 | same as plane 57 | observed 2026-11-28 22:14Z |
| 75 | Overlay | Esmart3 | same as plane 57 | same as plane 57 | observed 2026-11-28 22:14Z |

Summary line: 8 planes, 56 requests tried, 29 ok, 27 refused, 1 plane skipped (observed 2026-11-28 22:14Z).

## Against the source prediction

The source note predicts Cluster: rotate 0/90/270 and reflect X/Y; Esmart: rotate-0 and reflect-Y only (read from source, v6.18: `.supported_rotations`, `rockchip_vop2_reg.c:1131-1132` and `:1207`).

- Esmart: matches on all four planes (observed 2026-11-28 22:14Z).
- Cluster: the accepted set matches. rotate-180 is refused on every Cluster plane tested (33, 45, 51). This is a result, not a failure. The prediction list has no `ROTATE_180`, so the refusal is consistent with the source list (inferred: the generic DRM check refuses a value outside `supported_rotations`). A profile must not assume rotate-180 on RK3588 Cluster. A 180 degree turn as rotate-0 with reflect-x and reflect-y was accepted (`0x31`) (observed 2026-11-28 22:14Z).
- Plane 39 (Cluster1) was not measured because no active CRTC was reachable for it on this board. Its rotation set is inferred from its sibling Cluster planes, which are identical in the earlier topology session (inferred).

## Q3 status

Q3 (how a profile identifies a window class) is **answered for rotation, with plane 39 unmeasured**.

- The rotation set separates the classes: a plane that accepts rotate-90 is Cluster (33, 45, 51), a plane that accepts only rotate-0 and reflect-y is Esmart (57, 63, 69, 75) (observed 2026-11-28 22:14Z). This agrees with the `IN_FORMATS` rule from the topology session (a listed Arm AFBC modifier means Cluster), so two independent signals give the same split (inferred mapping from observed data).
- The mapping of plane ids to Cluster0..3 and Esmart0..3 follows the ascending id order from the debugfs names in the topology recording. It is a weak hint and not an identity (inferred).
- The `rotation` property value shows only the current value (`rotation_current=0x1` on all eight planes). The supported bits show only through a TEST_ONLY probe (observed 2026-11-28 22:14Z).
- Not measured here: the visible effect of a rotation. No real commit was made.

## Findings for the planner (not changed here)

- `scripts/rotation-probe-expect.py` and the `rotation_probe` output disagree on the errno format (`errno=22(EINVAL)` against `errno=<n>`), and the example prints combined values with `+` where the script reads `|`. The script cannot judge a real run until one side changes.
- The Rk3588 profile transform claim for Cluster should be checked against rotate-180 being refused.
