# RK3588 VOP2 board questions: session summary (2026-12-08)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-08 (host UTC) on the host, from docs already merged in the repository. No board was used and nothing was run. This page makes no new claim: every line repeats a merged doc, with the date and tag of the original. It updates `rk3588-vop2-session-summary-2026-11-29.md`, which was written before the sweep, rotation, commit and downscale sessions existed, and answers Q1, Q2, Q3, Q4, Q6, Q8 and Q9 of [`rk3588-backend-design.md`](rk3588-backend-design.md) section 7. The index of evidence per question is [`rk-hvs-evidence-index.md`](rk-hvs-evidence-index.md).

**Portability evidence.** The runs summarised here never count toward M1, M2 or M3. Every board request was `TEST_ONLY` except the commit session of 2026-11-30, which committed one overlay on the NanoPC-T6.

Tags: **observed (YYYY-MM-DD, host UTC)** is a board fact, dated with the original session. **read from source** is a statement of a source file at a named tag in the linked doc. **inferred** is a conclusion the linked doc draws. Kernel on every board run: `6.18.55-current-rockchip64`.

Sessions behind this summary:

- Topology, observed 2026-11-28: [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) (and [`rk3588-vop2-session-2026-11-28b.md`](rk3588-vop2-session-2026-11-28b.md), a session that could not reach the board).
- `zpos_probe`, observed 2026-11-28: [`rk3588-vop2-zpos-session-2026-11-28.md`](rk3588-vop2-zpos-session-2026-11-28.md).
- `TEST_ONLY` sweep, observed 2026-11-28: [`rk3588-vop2-session-sweep-2026-11-28.md`](rk3588-vop2-session-sweep-2026-11-28.md).
- Rotation, observed 2026-11-28: [`rk3588-vop2-session-rotation-2026-11-28.md`](rk3588-vop2-session-rotation-2026-11-28.md).
- Overlay commit with pictures, observed 2026-11-30: [`rk3588-vop2-session-commit-2026-11-30.md`](rk3588-vop2-session-commit-2026-11-30.md).
- Downscale ladder, observed 2026-12-07 (scale evidence, not a §7 question): [`rk3588-vop2-session-downscale-2026-12-07.md`](rk3588-vop2-session-downscale-2026-12-07.md).

## Q1. Does MAX_FORMATS=32 hide AFBC pairs on Cluster planes? Is linear first?

**Answer: yes, the cap hides most AFBC pairs; linear is not listed on Cluster planes at all, so it is not first.**

- A Cluster plane lists 14 formats under 9 AFBC modifiers, 126 pairs, and no linear pair. The list is ordered modifier-major, so the cap of 32 keeps AFBC pairs only and 94 of 126 fall beyond it (observed 2026-11-27 and 2026-11-28; the 94 is inferred arithmetic from that order).
- `TEST_ONLY` still accepted a linear buffer on a Cluster plane for ten formats; on an Esmart plane the list is enforced (observed 2026-11-28).
- An Esmart plane lists 21 formats, linear only, 21 pairs, under the cap (observed 2026-11-27 and 2026-11-28).
- The mainline format and modifier tables agree (read from source, `v6.18`).
- Finding only: raising `MAX_FORMATS` (or using a format-set representation) is a composition-core decision. Not changed here; see [`rk3588-format-cap-finding.md`](rk3588-format-cap-finding.md) and [`rk-hvs-caps-finding.md`](rk-hvs-caps-finding.md).

Support: [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) Q1, [`rk3588-vop2-formats-source.md`](rk3588-vop2-formats-source.md), [`rk3588-format-cap-finding.md`](rk3588-format-cap-finding.md).

## Q2. Which kernel does the target run?

**Answer: a mainline-based Armbian `6.18.55-current-rockchip64`, not the vendor 6.1 kernel.**

- `uname -r` and driver `rockchip` 1.0.0 (observed 2026-11-28); plane properties match the mainline driver.
- Mainline `v6.18` against `v6.18.55`: five differing hunks in `rockchip_drm_vop2.c` and `rockchip_vop2_reg.c` (layer-select and mixer ordering across ports, and the output-format helper); everything else byte-identical. The plane-limit rows are the same at both tags (read from source, [`rk3588-kernel-compare.md`](rk3588-kernel-compare.md) rows 1 to 12). The output-format change has no effect on RK3588 plane limits (inferred).
- Armbian `rockchip64-6.18` patch directory at `armbian/build` `main` `95e9c374`, read 2026-11-30: no patch changes `rockchip_drm_vop2.c`, `rockchip_vop2_reg.c` or `rockchip_drm_vop2.h`, so the compared rows stand for the Armbian kernel (read from source; inferred for the board's build). Not covered: patches from other Armbian directories and the exact commit the board was built from.

Support: [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) Q2, [`rk3588-kernel-compare.md`](rk3588-kernel-compare.md), [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md), [`rk3588-armbian-vop2-patches.md`](rk3588-armbian-vop2-patches.md).

## Q3. How does a profile identify a window class?

**Answer: from the `IN_FORMATS` modifier vendor, and independently from the `TEST_ONLY` rotation set. Plane 39 is unmeasured.**

- No property or plane name tells Cluster from Esmart; `SCALE_RATE` does not exist on this kernel (observed 2026-11-28).
- A plane listing an Arm AFBC modifier (vendor byte 0x08) is Cluster, else Esmart. This holds on all eight planes (observed 2026-11-28); it is the rule in `crates/composition-drm/src/profile/rk3588.rs` (read from source).
- Rotation (observed 2026-11-28 22:14Z): Cluster planes 33, 45 and 51 accepted rotate-0, rotate-90, rotate-270, reflect-x, reflect-y, rotate-90+reflect-x and reflect-x+reflect-y and refused rotate-180 with `EINVAL`; Esmart planes 57, 63, 69 and 75 accepted only rotate-0 and reflect-y. Plane 39 was skipped (no active CRTC reachable); its set is inferred from its Cluster siblings.
- Mapping plane ids to Cluster0..3 and Esmart0..3 is a weak hint (inferred). The `rotation` property shows only the current value.
- Not measured: the visible effect of a rotation (no real commit).

Support: [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) Q3, [`rk3588-vop2-session-rotation-2026-11-28.md`](rk3588-vop2-session-rotation-2026-11-28.md), [`rk3588-window-class-source.md`](rk3588-window-class-source.md), [`rk3588-vop2-scale-transform-source.md`](rk3588-vop2-scale-transform-source.md).

## Q4. Are eight simultaneous windows possible?

**Answer: no, on this board and device tree. The cause of the refusal at five is still open.**

- On connector 84 / CRTC 81, `COMBO_MAX accepted_k` was 1, 2, 3, 4, 4, 4, 4, 4 for counts 1 to 8 (observed 2026-11-28). Only seven planes can scan out on that CRTC (33, 45, 51, 57, 63, 69, 75; plane 39 is a Primary of the other CRTC), so eight windows cannot be built. Every sampled set of five or more, up to all seven, returned `EINVAL`. The sets are a sample, not all subsets (inferred). Spreading windows over the second CRTC was not covered (single-CRTC tool; second output disconnected).
- The source row `nlayers = 8 / active ports = 4` matches the ceiling of 4, and the one count check in `vop2_crtc_atomic_check` returns `-EINVAL` above it (read from source, `v6.18`; [`rk3588-vop2-window-assign-source.md`](rk3588-vop2-window-assign-source.md), [`rk3588-vop2-window-limits-source.md`](rk3588-vop2-window-limits-source.md)). No other window-count, bandwidth or AFBC rule refuses eight windows in the files read (read from source, inferred). That the board counts two ports with one output connected was not read from its device tree. A one-port device tree would allow eight (untested).
- Finding only: seven usable planes per CRTC and eight in total are below `MAX_PLANES = 16`; nothing changes ([`rk-hvs-caps-finding.md`](rk-hvs-caps-finding.md)).

Support: [`rk3588-vop2-session-sweep-2026-11-28.md`](rk3588-vop2-session-sweep-2026-11-28.md), [`rk3588-vop2-window-assign-source.md`](rk3588-vop2-window-assign-source.md), [`rk3588-vop2-window-limits-source.md`](rk3588-vop2-window-limits-source.md).

## Q6. Is zpos global or per CRTC? What happens on equal zpos?

**Answer: equal zpos is answered; global versus per CRTC is still open on the board (second display needed). The source read says the ordering is per CRTC.**

- Range: `zpos` is mutable with range 0..7 on all eight planes, the same on both CRTCs (observed 2026-11-28 12:30Z).
- Equal zpos on one CRTC, planes 33 and 45, values 0,0: `TEST_ONLY` accepted, as it did for 0,1 (observed 2026-11-28 12:30Z). On a real commit, primary 33 and overlay 57 both at zpos 0 were accepted and the overlay showed above the primary, the order the plane ids give (observed 2026-11-30 01:17Z; that the picture follows the id rule is inferred, one pair only).
- Source: the core normalises zpos per CRTC over the planes of that CRTC, breaking ties by plane object id with the lowest at the bottom; the property looks global, the ordering is per CRTC (read from source, `v6.18`; inferred from the rows) ([`rk3588-vop2-zpos-source.md`](rk3588-vop2-zpos-source.md) sections 1 and 2).
- Cross-CRTC equal zpos (`cross_equal`): not testable, HDMI-A-2 disconnected (observed 2026-11-28 12:30Z; again 2026-11-30). Still open on hardware.

Support: [`rk3588-vop2-zpos-session-2026-11-28.md`](rk3588-vop2-zpos-session-2026-11-28.md), [`rk3588-vop2-session-commit-2026-11-30.md`](rk3588-vop2-session-commit-2026-11-30.md) section 4.2, [`rk3588-vop2-zpos-source.md`](rk3588-vop2-zpos-source.md).

## Q8. Do Cluster win1 and Esmart multi-area become planes?

**Answer: no, on this kernel. Eight planes, one window each.**

- Four Cluster and four Esmart planes; debugfs names all end in `-win0` (observed 2026-11-27 and 2026-11-28). Mainline `v6.18` has one window entry per Cluster and Esmart and builds eight (read from source).
- The vendor 6.1 tree registers extra planes only with device-tree `support-multi-area`, up to 24 windows, an upper bound (read from source, vendor `develop-6.1` @ `77168c8d`; inferred). The board does not run it; not tested.

Support: [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) Q8, [`rk3588-vop2-multiarea-source.md`](rk3588-vop2-multiarea-source.md), [`rk3588-window-class-source.md`](rk3588-window-class-source.md).

## Q9. Overlay flip and Latched semantics

**Answer: answered for one overlay on one active CRTC (observed 2026-11-30).**

- `pending_probe --flips 60` on overlay plane 57: 60 commits accepted, 60 flip events, 0 missed; the judge printed `PENDING commits=60 flips=60 latched=60 missed=0`. One event per commit, so one `Latched` per accepted commit in the backend's mapping (observed 2026-11-30 01:14Z; mapping read from source, [`composition-drm-latch-path.md`](composition-drm-latch-path.md) section 3).
- The event came one frame after the commit (16.5 to 16.7 ms); on six flips, about every 200 ms, two frames, and the nonblocking ioctl itself blocked one frame on those. Cause open (fbcon cursor blink suspected, inferred) (observed 2026-11-30 01:14Z).
- Replace before the flip event: a second nonblocking commit got `EBUSY` in about 20 µs, three of three samples; the first commit kept its event and framebuffer. This supports `replace_pending = false` for `Rk3588`. A `TEST_ONLY` of the same second commit was accepted while the first was pending, and a blocking second commit was accepted after a two-frame wait (observed 2026-11-30 01:15Z).
- No Cursor plane exists, so the cursor-while-pending case was not runnable (observed 2026-11-30 01:15Z).
- Source expectation, matched: flip event at the first frame start after config-done clears; no driver handling of a second commit, `-EBUSY` from the generic helper (read from source; inferred) ([`rk3588-vop2-flip-source.md`](rk3588-vop2-flip-source.md), [`rk3588-vop2-layer-wait-source.md`](rk3588-vop2-layer-wait-source.md)).
- Still open: behaviour with the second CRTC active; the cause of the periodic block.

Support: [`rk3588-vop2-session-commit-2026-11-30.md`](rk3588-vop2-session-commit-2026-11-30.md) sections 2, 3 and 5, [`rk3588-vop2-flip-source.md`](rk3588-vop2-flip-source.md), `rk3588-commit-session-predictions.md`.

## Status

| Question | Status | Tag |
|---|---|---|
| Q1 | answered: 126 pairs per Cluster plane, 94 beyond the cap, no linear pair | observed (2026-11-28, host UTC) |
| Q2 | answered: mainline-based 6.18.55; Armbian directory read, no VOP2 patch | observed (2026-11-28, host UTC), read from source |
| Q3 | answered by modifier vendor and rotation set; plane 39 unmeasured | observed (2026-11-28, host UTC) |
| Q4 | answered: no; at most 4 accepted, 7 usable planes; cause of the ceiling open | observed (2026-11-28, host UTC) |
| Q6 | equal zpos answered; global versus per CRTC still open on hardware | observed (2026-11-30, host UTC), read from source |
| Q8 | answered: eight planes, no win1, no multi-area | observed (2026-11-28, host UTC) |
| Q9 | answered for one overlay; `EBUSY` on replace; second CRTC open | observed (2026-11-30, host UTC) |

## Finding for the owner (not changed here)

`MAX_PLANES` (16) and `MAX_FORMATS` (32) stay as they are. The RK3588 board stays under `MAX_PLANES` with eight planes; `MAX_FORMATS` cuts 94 of 126 pairs on each Cluster plane. The decision belongs to composition-core: [`rk-hvs-owner-decisions.md`](rk-hvs-owner-decisions.md).
