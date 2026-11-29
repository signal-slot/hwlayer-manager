# SL1680 (Synaptics Astra): readiness against SoW §5.4 and the porting checklist

Written 2026-11-30, host only. **No board and no KVM was touched.** Nothing here is a hardware claim.

**Scope.** SL1680 is a candidate that SoW §5.4 does **not** list. This page counts toward **none of M1, M2 or M3**
(M1 and M3 are named so a reader can check). **No backend decision is made here** (see the last section).

Inputs: [`sl1680-display-source.md`](sl1680-display-source.md) (desk source evaluation, "DS" below, cited by section)
and [`observed/sl1680-kvm-first-contact-2026-11-29.md`](observed/sl1680-kvm-first-contact-2026-11-29.md) ("KVM page" below: screenshots only, no console).

States used: **read from source** (DS section cited; vendor 6.12 tree, not mainline), **inferred**, **observed**
and **open**. The only observed facts for this board are the screenshots on the KVM page, dated 2026-11-29: a
full-screen application at a capture size of 1920x1080. No console was reached, so no kernel, driver, plane or format
fact is observed.

## 1. SoW §5.4 requirements

[`SoW.md`](../SoW.md) §5.4: document the SoC's display topology, plane/format/scaling/alpha restrictions,
framebuffer memory accessibility, synchronization semantics and a testable board configuration before any backend.

| §5.4 requirement | State | Basis |
|---|---|---|
| Display topology | read from source (partly) | DS §3: AVIO/VPP block, HDMI plus MIPI-DSI by vendor properties, CRTC count 1 or 2 depending on `disp-mode`. Which mode the image uses: open |
| DRM driver identity | read from source | DS §4: vendor-only `synaptics` driver, atomic, GEM, no render node. Upstream status: DS §2 (inferred: not upstream) |
| Plane count and types | read from source (partly) | DS §5: four planes implied by the tables (MAIN, PIP, GFX1, GFX2), no cursor. Numeric `MAX_NUM_PLANES`: open |
| Formats and modifiers | read from source | DS §6: per-plane format lists; no modifiers |
| Scaling restrictions | read from source (partly) | DS §7: window minimum and maximum sizes, scaler on/off gate. Hardware ratio and line-buffer limits: open |
| Alpha restrictions | read from source (partly), inferred | DS §8: private `alpha` property, not the core encoding; no blend-mode property. Premultiplied or coverage: open |
| zpos | read from source | DS §8: private mutable `zpos` property, upper bound by an unread constant |
| Framebuffer memory accessibility | read from source, inferred | DS §10: vendor allocator, contiguous scanout import inferred, MMU path unread |
| Synchronization semantics | read from source, inferred | DS §9: no fence wait in the commit tail, software vblank thread, event sent from that thread. Real behaviour: open |
| Testable board configuration | open | HDMI picture capture works through the KVM (observed 2026-11-29, KVM page); no shell was reachable and no ssh or serial session has run. DS §3 describes the documented display setup only |
| Any observed evidence | observed (2026-11-29), minimal | KVM page: live 1920x1080 capture of a full-screen application. Nothing about the driver, planes or formats is observed; every row above is source reading or inference |

## 2. Porting checklist steps

Steps of [`porting-checklist-non-nxp.md`](porting-checklist-non-nxp.md), mapped to what exists for SL1680.

| Step | State | Basis |
|---|---|---|
| 0 Ground rules for the board | open | the board's normal state and how to restore it are not known; no ssh session yet |
| 1 Build and run on the board | open | needs ssh or serial; the aarch64 static build is untried here |
| 2 Driver, kernel and mode | read from source (driver name, kernel version pinned in the layer); inferred (1920x1080 link from capture size, KVM page) | DS §2, §4. Kernel, driver and mode on the board: open |
| 3 Display topology | read from source (partly) | DS §3; board dump open |
| 4 Second output at once | read from source (partly) | DS §3: HDMI plus DSI documented; mirroring unsupported per the vendor docs; CRTC count open |
| 5 Pin the source, compare with the board kernel | read from source (pinned), open (comparison) | DS §1 pins; the board's kernel branch is unknown |
| 6 Planes, formats, modifiers, zpos, alpha, blend, rotation, writeback | read from source (partly) | DS §5, §6, §8; no rotation property; writeback not read; board dump open |
| 7 Scaling | read from source (partly), open | DS §7; ratio limits unread |
| 8 Alpha semantics | read from source (partly), open | DS §8 |
| 9 zpos and the plan the engine makes | read from source (zpos), open (the plan) | DS §8; the engine has not run |
| 10 Transforms | read from source | DS §6: no DRM rotation property |
| 11 YUV and palette formats | read from source | DS §6: NV12/NV21 on MAIN and PIP, packed YUV422 on MAIN; no palette formats listed |
| 12 Underrun under load, recovery paths | open | not read; not run |
| 13 Profile for the new driver | open | driver name `synaptics` is generic (DS §4); no profile claim has an observed row |
| 14 Pixel check without a camera (KVM or camera) | observed (2026-11-29, capture only), open (check) | the KVM captured a frame; `scripts/camera-check.py` was not run on it (no flat-colour area, per the KVM page); no expectation table exists |
| 15 Scenarios A1-A6 with `--trace` | open | not run |

Done list of that checklist: none of its items is ticked for SL1680.

## 3. Open questions

**Source (a later desk session can answer):**

1. The numeric values of `MAX_NUM_PLANES`, `MAX_NUM_CPCBS` and `MAX_NUM_CPCB_ZORDERS` in `vpp_defines.h`.
2. The hardware scaler limits: ratio and line-buffer limits, and which planes scale (DS §7, §11).

**Board (a later session with ssh or serial access; the farm lists an ssh resource for this board):**

3. Kernel and BSP version the image runs, and which DRM port variant builds.
4. The DRM driver actually bound, and the CRTC, plane and connector counts.
5. Planes and formats from `modetest -p`.
6. The `zpos` and `alpha` property ranges as exposed.
7. Fence and atomic behaviour: does IN_FENCE_FD wait, does OUT_FENCE signal at scanout, is the flip event aligned with real vblank.
8. Framebuffer memory: vendor allocator, CMA or heaps, whether non-contiguous buffers scan out.
9. The display client in use (the vendor docs name Weston) and how to stop and restore it.
10. The engine's DRM probe (`probe` example) on the board.
11. The A1-A6 scenarios of [`board-scenarios.md`](board-scenarios.md).

**Incomplete: KVM first contact.** The KVM page (2026-11-29) reached the KVM and took screenshots, but no console or
terminal was reachable without disturbing the running application, so the read-only items (`uname -a`, os-release, the
DRM driver, `modetest -p`) were not run. They stay open until a session has ssh or serial access, or a KVM session
with a terminal. The application on screen, how it starts and how it drives the display are also open (KVM page, open
questions 2-3).

## 4. No backend decision

This page decides nothing about a backend, a profile or code for SL1680. SoW §5.4 asks for the documentation first;
the rows above show it is not complete (source gaps 1-2, every board question open, observed evidence limited to a screenshot). Any
decision waits for a later session and is a separate item.
