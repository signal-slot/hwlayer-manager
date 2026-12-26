# SL1680 (Synaptics Astra): readiness against SoW §5.4 and the porting checklist, revision 2

Written 2026-12-03, host only. **No board and no KVM was touched by this page.** It re-reads three merged pages and states
nothing that is not on them (the update of 2026-12-26 adds R, a board check made by another item). It revises `3ec4792b:docs/sl1680-sow54-readiness.md` ("r1", not edited).

**Scope.** SL1680 is **not listed in SoW §5.4**. This page counts toward **none of M1, M2 or M3**. It **makes no backend
decision** (section "No backend decision"). It ticks porting-checklist steps only where a dated observed line meets that
step's criterion (§2).

Inputs, with the short names used below:

- **A** = [`docs/platform-capabilities.md` (SL1680 section)](platform-capabilities.md#synaptics-sl1680-luna): ssh session A, observe-only.
- **B** = [`docs/platform-capabilities.md` (SL1680 section)](platform-capabilities.md#synaptics-sl1680-luna): ssh session B, probe, A1-A6, fences.
- **L** = [`sl1680-display-source-limits.md`](sl1680-display-source-limits.md): constants and scaler limits read from the pinned vendor source.
- **DS** = [`sl1680-display-source.md`](sl1680-display-source.md): desk source evaluation. Checklist: [`porting-checklist-non-nxp.md`](porting-checklist-non-nxp.md).
- KVM page: [`docs/platform-capabilities.md` (SL1680 section)](platform-capabilities.md#synaptics-sl1680-luna) (screenshots only).
- **R** = [`observed/sl1680-board-scenarios-2026-12-26.md`](observed/sl1680-board-scenarios-2026-12-26.md): board state after session B, checked over ssh and KVM on 2026-12-26 (added 2026-12-26).

States: **observed (date)** with a link to the observed page that carries the dated line; **read from source** with a link
to L (or DS); **inferred**; **open**. All board facts are the Torizon-based image of 2026-11-30 and 2026-12-01 (kernel 6.12.11), not
a vendor Astra image (A, Q3).

## What changed since r1 (headline)

- Board facts exist now: driver `synaptics`, 2 CRTCs, 3 planes, 2 connectors, formats, zpos and alpha ranges, memory, display client (A, B).
- Source gap 1 is closed (3 planes, 2 CPCBs, 3 z-orders, with a caveat); gap 2 is closed negatively: no ratio or line-buffer limit is in the public source (L §3, §4).
- Two-plane commits work for NV12 under an ARGB UI (121 of 121 latched). A1-A6 are all **BLOCKED**: the harness frames need two RGB layers and the HDMI output has one RGB plane (B).

### Where the board contradicts or refines the desk evaluation

| Desk statement | Board / source result |
|---|---|
| DS §5: four planes implied by the tables (r1 §1) | **Three** planes, no GFX2: observed (2026-12-01, ssh) in [B](platform-capabilities.md#synaptics-sl1680-luna), and read from source in [L §3](sl1680-display-source-limits.md): `MAX_NUM_PLANES` is 3 unless `VPP_ALLOW_ALL_PLANES` is defined. |
| DS §3: CRTC count 1 or 2 depending on `disp-mode` | **Two** CRTCs on the board (observed (2026-11-30, ssh), [A](platform-capabilities.md#synaptics-sl1680-luna) Q4; again 2026-12-01 in B). L §3.2 says the driver caps at 1 outside dual-PIP mode, so the image is in dual-PIP mode or the cap is not applied (inferred). The mode itself is not read. |
| r1 §3 Q9: the vendor docs name Weston | **No Weston.** A Docker container `keyhole` (Qt eglfs_kms application) is DRM master (observed (2026-11-30, ssh), [A](platform-capabilities.md#synaptics-sl1680-luna) Q9). |
| Desk tree is the Astra vendor kernel | The board runs a Torizon 6.12.11 kernel; its relation to the pinned Astra commit is open (observed (2026-11-30, ssh), [A](platform-capabilities.md#synaptics-sl1680-luna) Q3). |
| DS §8: PIP mask unresolved | L §3.2 resolved it for the source (`1<<1` in dual-PIP). Board agrees: PIP plane 37 reaches only CRTC 46, the DSI one (observed (2026-12-01, ssh), [B](platform-capabilities.md#synaptics-sl1680-luna)). |
| zpos / alpha properties (DS §8, L §3.2: zpos 0..2, alpha 13 bit) | **Confirmed**: zpos 0..=2, alpha 0..=8191 on planes 32 and 40, none on 37 (observed (2026-12-01, ssh), [B](platform-capabilities.md#synaptics-sl1680-luna)). A's weak inference "zpos 0 everywhere" (Q6) is superseded: that was only the values then set. |

## 1. SoW §5.4 requirements

[`SoW.md`](../SoW.md) §5.4: display topology, plane/format/scaling/alpha restrictions, framebuffer memory accessibility,
synchronization semantics and a testable board configuration, documented before any backend.

| §5.4 requirement | State | Basis |
|---|---|---|
| Display topology | observed (2026-12-01, ssh), partly | [B](platform-capabilities.md#synaptics-sl1680-luna): 2 connectors (HDMI-A connected, DSI disconnected), 2 encoders, 2 CRTCs, HDMI→CRTC 45 only, DSI→CRTC 46 only; 5 HDMI modes. Same counts observed 2026-11-30 ([A](platform-capabilities.md#synaptics-sl1680-luna) Q4). DSI never driven; the `disp-mode` is open |
| DRM driver identity | observed (2026-12-01, ssh) | [B](platform-capabilities.md#synaptics-sl1680-luna): `synaptics` 1.0.0, atomic and universal planes, dumb buffers, addfb2 modifiers cap 1; also 2026-11-30 ([A](platform-capabilities.md#synaptics-sl1680-luna) Q4: `syna_drm`, GPU on a separate `pvrsrvkm` node). Not upstream: inferred ([DS §2](sl1680-display-source.md)) |
| Plane count and types | observed (2026-12-01, ssh); read from source | 3 planes: 40 Primary, 32 Overlay, 37 Primary; no cursor plane ([B](platform-capabilities.md#synaptics-sl1680-luna)). Source: 3 unless `VPP_ALLOW_ALL_PLANES` ([L §3](sl1680-display-source-limits.md)); the board matches, so the macro is not defined in this image (inferred) |
| Formats and modifiers | observed (2026-12-01, ssh) | [B](platform-capabilities.md#synaptics-sl1680-luna): plane 40 XR24 AR24 XB24 AB24; plane 32 NV12 NV21 UYVY VYUY YUYV YVYU (**no RGB**); plane 37 XR24 AR24 XB24 AB24 NV12 NV21; linear only (0x0). RG16 is refused by the driver |
| Scaling restrictions | open; read from source (negative) | the probe reports "scaling not claimed" on all planes and `combos` refused every scaled case in the planner, so the hardware scaler was **not exercised** ([B](platform-capabilities.md#synaptics-sl1680-luna), observed (2026-12-01, ssh)). Ratio and line-buffer limits are not in the public source ([L §4](sl1680-display-source-limits.md)): firmware or hardware documentation. Per-plane scaler presence open. Window bounds 24x24 to 3840x2160 read from source ([L §4](sl1680-display-source-limits.md)) |
| Alpha restrictions | observed (2026-12-01, ssh), partly | alpha 0..=8191 (13 bit, private property) on planes 32 and 40; none on 37; blend read as premultiplied by the engine, no `pixel blend mode` listed ([B](platform-capabilities.md#synaptics-sl1680-luna)); matches the source range ([L §3.2](sl1680-display-source-limits.md)). Premultiplied versus coverage as seen on screen: open |
| zpos | observed (2026-12-01, ssh) | mutable 0..=2 on all three planes; a commit with Primary (40) at zpos 1 over Overlay (32) at 0 latched ([B](platform-capabilities.md#synaptics-sl1680-luna)). Source agrees ([L §3.2](sl1680-display-source-limits.md)) |
| Framebuffer memory accessibility | observed (2026-11-30, ssh), partly | [A](platform-capabilities.md#synaptics-sl1680-luna) Q8: CMA 512000 kB, `cma=` on the command line, eight root-only `/dev/dma_heap` nodes, scanout fb is an XR24 GEM object; vendor allocator and non-contiguous scanout: open (inferred only) |
| Synchronization semantics | observed (2026-12-01, ssh), partly; open | `IN_FENCE_FD` on all planes and `OUT_FENCE_PTR` on both CRTCs present; flip events latched at the frame period (121 of 121, median 16618 us) ([B](platform-capabilities.md#synaptics-sl1680-luna), Q7). Fence **waiting and signalling not measured**. Source reading (no fence wait in the commit tail, software vblank thread, [DS §9](sl1680-display-source.md)) stays read from source, untested |
| Testable board configuration | observed (2026-12-01, ssh), partly | a DRM probe and harness run on this board with the stop/restore recipe `docker stop keyhole` / `docker start keyhole`, restore confirmed over ssh and KVM ([B](platform-capabilities.md#synaptics-sl1680-luna), [A](platform-capabilities.md#synaptics-sl1680-luna) Q9). Not complete: A1-A6 are blocked (§2 step 15). Plane properties back at their pre-harness values; on 2026-12-26 the owner had stopped `keyhole` and disabled its new boot unit `keyhole-app.service` (observed (2026-12-26, ssh), [R](observed/sl1680-board-scenarios-2026-12-26.md)) |
| Any observed evidence | observed (2026-12-01, ssh) | the two board pages above; the earlier screenshot is on the KVM page (2026-11-29) |

## 2. Porting checklist steps

A step is ticked **only** where the observed result meets its criterion in the checklist.

| Step | Ticked | State | Basis |
|---|---|---|---|
| 0 Ground rules for the board | **yes** | observed (2026-12-01, ssh) | no packages, no boot/U-Boot/display/udev/seat change, no reboot; files only under `/tmp`, removed; the client was stopped and restarted and confirmed (`docker inspect` running, debugfs client list, KVM) ([B](platform-capabilities.md#synaptics-sl1680-luna)). The client is a container, not a systemd unit ([A](platform-capabilities.md#synaptics-sl1680-luna) Q9). Leftover plane property values: see B "Not left as found" |
| 1 Build and run on the board | **yes** | observed (2026-12-01, ssh) | static aarch64 `probe`, `props`, `pending_probe`, `zpos_probe` and `drm-harness` built by `scripts/cross-aarch64.sh` and ran unchanged ([B](platform-capabilities.md#synaptics-sl1680-luna)) |
| 2 Driver, kernel and mode | **yes** | observed (2026-12-01, ssh) | `synaptics`, kernel 6.12.11, HDMI 1920x1080@60 ([B](platform-capabilities.md#synaptics-sl1680-luna); [A](platform-capabilities.md#synaptics-sl1680-luna) Q3, Q4) |
| 3 Display topology | **yes** | observed (2026-12-01, ssh) | connectors, encoders, CRTCs and routes listed in B. Whether `disp-mode` is dual-PIP: open |
| 4 Second output at once | no | open; read from source | DSI is disconnected and never driven; the PIP plane reaches only the DSI CRTC ([B](platform-capabilities.md#synaptics-sl1680-luna)); source mask in [L §3.2](sl1680-display-source-limits.md). Not tested |
| 5 Pin the source, compare with the board kernel | no | read from source (pin, [L §1](sl1680-display-source-limits.md)); open (comparison) | the board runs a Torizon 6.12.11 kernel; whether it builds the pinned Astra tree is unknown ([A](platform-capabilities.md#synaptics-sl1680-luna) Q3). The 3-plane match is consistent with it but is not a comparison (inferred) |
| 6 Planes, formats, modifiers, zpos, alpha, blend, rotation, writeback | **yes** | observed (2026-12-01, ssh) | probe and `props` recorded in B. Rotation: `probe --raw` lists no `rotation` property (observed, 2026-12-01); A's debugfs `rotation=1` is the DRM core's default printout, not a property: conflict resolved, inferred (from source, see [limits page §7](sl1680-display-source-limits.md#7-plane-rotation-property-added-2026-12-07); the image's build from `09447a3` is not shown); writeback: not measured |
| 7 Scaling | no | open | not claimed, not exercised ([B](platform-capabilities.md#synaptics-sl1680-luna)); limits not public ([L §4](sl1680-display-source-limits.md)) |
| 8 Alpha semantics | no | observed (2026-12-01, ssh) (range); open (semantics) | range from B; no picture check of blending |
| 9 zpos and the plan the engine makes | no | observed (2026-12-01, ssh), partly | the engine planned NV12 plane 32 under XRGB plane 40 (`video-ui`, [B](platform-capabilities.md#synaptics-sl1680-luna)); the planner refused every two-RGB-layer plan; `zpos_probe` skipped (one plane it can fill) |
| 10 Transforms | no | observed (2026-12-01, ssh), partly | no `rotation` property in the probe listing ([B](platform-capabilities.md#synaptics-sl1680-luna)); A's debugfs `rotation=1` is the core's default `DRM_MODE_ROTATE_0` printout, so the two are consistent: resolved, inferred (from source, see [limits page §7](sl1680-display-source-limits.md#7-plane-rotation-property-added-2026-12-07)). Caveat: nothing on the board shows the image's DRM/VPP module was built from commit `09447a3`; the explanation holds only if the image matches the public tree. No new board measurement |
| 11 YUV and palette formats | no | observed (2026-12-01, ssh), partly | NV12 latched 121 times on plane 32; colour correctness not checked, no palette formats listed ([B](platform-capabilities.md#synaptics-sl1680-luna)) |
| 12 Underrun under load, recovery paths | no | open | not run. A kernel `drm_atomic_helper_wait_for_vblanks` WARNING predates the session (B, Kernel log; inferred, about 55 minutes before) |
| 13 Profile for the new driver | no | open | no profile exists; driver name is `synaptics`; facts exist in B but no profile claim has an evidence row |
| 14 Pixel check without a camera | no | observed (2026-12-01, KVM), capture only; open (check) | KVM frames of the video-ui hold are described in B; `camera-check` not run; no expectation table |
| 15 Scenarios A1-A6 with `--trace` | no | observed (2026-12-01, ssh): all BLOCKED | the planner refuses the harness's two-RGB-layer frames: one RGB plane (40) per HDMI CRTC, overlay 32 is YUV-only; traces parsed (`failed=0`) ([B](platform-capabilities.md#synaptics-sl1680-luna)). Kernel lease creation twice and a TEST_ONLY modeset to 1920x1080@50 worked |

**Ticked steps: 0, 1, 2, 3, 6.** Of the checklist's done list: "Steps 2, 3 and 6 recorded with probe and topology dump" is met
(observed 2026-12-01); "Restore of the board's normal state confirmed (step 0)" is met (observed 2026-12-01). Not met: output
routes from a pinned tree (step 4, the second-output question), steps 7-11 each with an answer (several partial), profile
evidence (13), KVM or camera rehearsal verdict (14), A1-A6 with counts (15, all BLOCKED). The ticks say the board facts exist;
they do not say SL1680 is a supported target.

## 3. Open questions of r1, status

| Q | Status | Answer or reason |
|---|---|---|
| 1 `MAX_NUM_PLANES`, `MAX_NUM_CPCBS`, `MAX_NUM_CPCB_ZORDERS` | **answered** (read from source) | 3, 2, 3 on the Dolphin branch; `MAX_NUM_PLANES` 3 unless `VPP_ALLOW_ALL_PLANES` (not defined in the public trees). The board shows 3 planes ([L §3](sl1680-display-source-limits.md), [B](platform-capabilities.md#synaptics-sl1680-luna)) |
| 2 Hardware scaler limits | **open** (closed negatively in source) | no ratio or line-buffer number in the public source; firmware or hardware documentation ([L §4](sl1680-display-source-limits.md)). Board: scaling not claimed, not exercised. Needs the SoC reference manual or a scaled commit |
| 3 Kernel and BSP version | **answered** | Linux 6.12.11 Torizon, Torizon OS 7.7.0-devel scarthgap (observed (2026-11-30, ssh), [A](platform-capabilities.md#synaptics-sl1680-luna) Q3). Which DRM port variant builds: open (vendor tree not named on the board) |
| 4 Bound DRM driver, counts | **answered** | `synaptics`; 2 CRTCs, 3 planes, 2 connectors, 2 encoders (observed (2026-11-30, ssh), [A](platform-capabilities.md#synaptics-sl1680-luna) Q4; observed (2026-12-01, ssh), [B](platform-capabilities.md#synaptics-sl1680-luna)). Boot-time driver messages not readable (ring buffer rolled over) |
| 5 Planes and formats (`modetest -p`) | **answered** (equivalent) | `modetest` is absent ([A](platform-capabilities.md#synaptics-sl1680-luna) Q5); the `probe` and `props` examples gave the same data (observed (2026-12-01, ssh), [B](platform-capabilities.md#synaptics-sl1680-luna)) |
| 6 zpos and alpha ranges | **answered** | zpos 0..=2 mutable; alpha 0..=8191 on planes 32 and 40 (observed (2026-12-01, ssh), [B](platform-capabilities.md#synaptics-sl1680-luna)) |
| 7 Fence and atomic behaviour | **partly answered** | atomic and fence properties present, flip events at the frame period (observed (2026-12-01, ssh), [B](platform-capabilities.md#synaptics-sl1680-luna)). **Open:** IN_FENCE_FD wait and OUT_FENCE signal time (no tool attaches a fence on a real commit; `pending_probe` needs an XR24 overlay, which this board lacks); flip-event alignment with real vblank beyond latency; replace-before-flip |
| 8 Framebuffer memory | **answered**, partly | CMA 512000 kB, dma_heap nodes, `/dev/synap`, `/dev/fb0`, scanout fb XR24 (observed (2026-11-30, ssh), [A](platform-capabilities.md#synaptics-sl1680-luna) Q8). Open: whether non-contiguous buffers scan out; the heap nodes are root-only and were not exercised |
| 9 Display client, stop, restore | **answered** | container `keyhole`, `docker stop` / `docker start`, no systemd unit, no Weston; stop and restore exercised and confirmed (observed (2026-11-30, ssh), [A](platform-capabilities.md#synaptics-sl1680-luna) Q9; observed (2026-12-01, ssh and KVM), [B](platform-capabilities.md#synaptics-sl1680-luna)) |
| 10 Engine DRM probe | **answered** | PASS, `KEPT primary=40 overlay=32 cursor=-` (observed (2026-12-01, ssh), [B](platform-capabilities.md#synaptics-sl1680-luna)) |
| 11 A1-A6 | **open** (all BLOCKED) | BLOCKED by the harness frames against one RGB plane per HDMI CRTC; needs harness scenarios with a YUV second layer ([B](platform-capabilities.md#synaptics-sl1680-luna)). One NV12-under-ARGB sequence latched 121 of 121 |

**New open questions from the board pages:** the pre-session kernel WARNING in `syna_atomic_commit_tail`
([B](platform-capabilities.md#synaptics-sl1680-luna)); the 1-or-2-CRTC mode (`disp-mode`).

**Board state after the session (update 2026-12-26, [R](observed/sl1680-board-scenarios-2026-12-26.md)).** Two points B left
open are settled or replaced:

- **Plane 32 and 40 zpos/alpha: closed.** Read again over ssh with `props` (read only): plane 32 zpos 2 / alpha 4095, plane 37
  zpos 1, plane 40 zpos 0 / alpha 8191, equal to the values B read before any harness run; B had left plane 32 zpos 0 / alpha
  8191 and plane 40 zpos 1 (observed (2026-12-26, ssh)). The board had rebooted on 2026-12-25, which reset them (inferred).
  Nothing was restored because nothing differed.
- **The owner's application (`keyhole`): replaced by a new open point.** The look B saw can no longer be checked: the container
  is a new one (created 2026-12-25 by the owner's boot unit `keyhole-app.service`, restart `on-failure`; same image name
  `keyhole-qmg:dev` as A). At 2026-12-26 11:00:54 UTC, minutes before the check, the owner's side ran
  `systemctl disable --now keyhole-app`; the container was `Exited (1)` and the screen black when the check started, and both
  were left so (observed (2026-12-26, ssh and KVM)). **Open, for the owner:** whether keyhole should run on this board; and
  A's stop/restore recipe (`docker stop`/`docker start keyhole`) now has a boot unit beside it that a future session must
  account for.

This update ticks no checklist step and changes no §5.4 row. SL1680 is still not in SoW §5.4 and this page still counts toward
none of M1, M2 or M3.

## Rows other pages need

Listed only; none of these files is edited by this page.

- **`docs/platform-capabilities.md`**: an SL1680 block (not an §5.4 target; M1-M3: none) with rows: driver `synaptics` / kernel 6.12.11 Torizon (observed 2026-12-01); 2 CRTC, 3 planes, no cursor; plane 40 RGB only on HDMI, plane 32 YUV-only, plane 37 RGB+NV12 on DSI CRTC only; zpos 0..2, alpha 0..8191; linear modifiers only; scaling not claimed; fences present, signalling not measured; CMA 512000 kB; display client = container `keyhole`, `docker stop`/`start`; probe PASS; A1-A6 BLOCKED.
- **`docs/open-issues.md`**: A1-A6 blocked on SL1680 (needs YUV-second-layer harness scenarios); Q7 fence signalling needs a tool that attaches an in-fence and reads the out-fence; scaler limits (firmware or hardware documentation); harness leaves zpos/alpha of planes it switches off; `disp-mode` (1 or 2 CRTCs) and the DRM port variant of the Torizon kernel.
- **`docs/sow-traceability.md`**: SL1680 is not in §5.4; a row stating that its pages count toward none of M1, M2 or M3 and the §5.4 documentation is incomplete (scaling, fence signalling, scenarios).
- **`README`**: a link to this page and to the two observed pages as a candidate-board evaluation, marked non-milestone; the existing README link to a missing target, noted in L's report, belongs to the file's owner.
- Also (not in the requested list): `docs/kvm-capture-compare.md` could cite the session-B KVM sets (three screenshots, last used; the first frames were black or stale).

## No backend decision

This page decides nothing about a backend, profile or code for SL1680. SoW §5.4 asks for the documentation first. Remaining
gaps: scaling limits and per-plane scaler, fence waiting and signalling, A1-A6 (blocked by the harness, not by the driver, inferred),
non-contiguous scanout, rotation and writeback, the 1-or-2-CRTC mode. A profile in code waits until the documentation is complete
and a later readiness page says so; that is a separate item.
