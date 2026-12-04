# RK3588 VOP2 board questions: session summary (2026-11-29)

Written 2026-11-29 (host UTC) on the host, from docs already merged in the repository. No board was used and nothing was run. This page makes no hardware claim of its own: every measured line repeats a merged session doc, with the date of that original session. It summarises Q1, Q2, Q3, Q4, Q6, Q8 and Q9 of [`rk3588-backend-design.md`](rk3588-backend-design.md) section 7.

**Portability evidence.** The runs summarised here never count toward M1, M2 or M3. Every board request in them was `TEST_ONLY | ALLOW_MODESET`; nothing was committed.

Tags: **observed (YYYY-MM-DD, host UTC)** is a board fact, dated with the original session. **read from source** is a statement of a source file at a named tag in the linked doc. **inferred** is a conclusion the linked doc draws and no run has confirmed. Where the answer is not measured, the section says "not measured yet" and names the session it waits for.

Sessions behind this summary:

- NanoPC-T6 topology session, observed 2026-11-28 (host UTC): [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md).
- NanoPC-T6 `zpos_probe` session, observed 2026-11-28 (host UTC): [`rk3588-vop2-zpos-session-2026-11-28.md`](rk3588-vop2-zpos-session-2026-11-28.md).
- No other `rk3588-vop2-session-*.md` was on the tree when this was written. The `TEST_ONLY` sweep up to 8 windows, the overlay flip/latch session with `pending_probe` and the rotation session are not on it.

Kernel on every board run above: `6.18.55-current-rockchip64` (see Q2).

## Q1. Does MAX_FORMATS=32 hide AFBC pairs on Cluster planes? Is linear listed first?

**Answer: yes, the cap hides most of them; linear is not listed at all, so it is not first.**

- Each Cluster plane lists 14 formats under 9 AFBC modifiers, 126 pairs. The cap of 32 keeps the first 32 pairs, which are the 14 of `AFBC(16x16)`, the 14 of `AFBC(16x16|SPARSE)` and 4 of `AFBC(16x16|YTR)`. 94 pairs fall beyond the cap. The blob is ordered modifier-major.
- No Cluster plane lists the linear modifier. A linear buffer was nevertheless accepted by `TEST_ONLY` on a Cluster plane for ten formats. On an Esmart plane the list is enforced: unlisted AFBC pairs were refused.
- Each Esmart plane lists 21 formats with linear only, 21 pairs, under the cap.
- The decision on `MAX_FORMATS` or a format-set representation belongs to composition-core and is not made here.

Evidence tag: observed (2026-11-28, host UTC) for the lists, the order and the `TEST_ONLY` results; the count of 94 hidden pairs is inferred arithmetic from that order; the absence of a linear entry in the Cluster table is read from source.

Support: [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) (section Q1), [`rk3588-vop2-formats-source.md`](rk3588-vop2-formats-source.md).

## Q2. Which kernel does the target run?

**Answer: a mainline-based 6.18.55 Armbian kernel, not the vendor 6.1 kernel. The Armbian patch set is not compared.**

- `uname -r` is `6.18.55-current-rockchip64`, driver `rockchip` 1.0.0. The plane properties match the mainline driver: no vendor property, eight planes with one window each.
- Source rows were compared between mainline `v6.18` and `v6.18.55`. The plane-limit rows (window list, formats, modifiers, zpos range, scale check, rotation, layer budget) are the same at both tags. Two rows changed in the stable release: the layer-select and mixer ordering across ports, and the output-format helper. The first matters for multi-output ordering and flip timing; the second has no effect on RK3588 plane limits (inferred).
- Still open: whether the Armbian patches touch `drivers/gpu/drm/rockchip/`. The vendor `develop-6.1` column rests on earlier docs, not on a fresh read.

Evidence tag: observed (2026-11-28, host UTC) for the kernel string and driver; read from source for the `v6.18` against `v6.18.55` comparison; inferred for "mainline v6.18.55 plus Armbian patches".

Support: [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) (section Q2), [`rk3588-kernel-compare.md`](rk3588-kernel-compare.md).

## Q3. How does a profile identify a window class?

**Answer: from the `IN_FORMATS` modifier vendor. No property or plane name tells Cluster from Esmart. The supported rotation bits are not measured yet.**

- A plane that lists any Arm AFBC modifier (vendor byte 0x08) and no linear is a Cluster window. A plane that lists linear only is an Esmart window. The rule holds on all eight planes.
- The property set is identical on all eight planes and has no name, vendor or scaling property.
- `type` and `possible_crtcs` do not give the class: Cluster0 and Cluster1 are Primary, the other six are Overlay, and plane type is assigned per connected CRTC. Plane object id order (Cluster0..3 then Esmart0..3) is a weak hint only.
- `props` printed only the current `rotation` value (rotate-0 on all eight). The source has Cluster with rotate 90/270 and reflect X/Y, and Esmart with reflect Y only. That is read from source and not measured: not measured yet (waits for the NanoPC-T6 rotation session with `rotation_probe`).

Evidence tag: observed (2026-11-28, host UTC) for the property sets, modifiers and types; read from source for the table; inferred for the profile rule.

Support: [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) (section Q3), [`rk3588-window-class-source.md`](rk3588-window-class-source.md), [`docs/platform-capabilities.md` (RK3588 section)](platform-capabilities.md#rockchip-rk3588-vop2-nanopc-t6).

## Q4. Are eight simultaneous windows possible?

**Answer: not measured yet (waits for the NanoPC-T6 `TEST_ONLY` sweep session up to 8 windows). Partial data exists.**

- What was observed (2026-11-28, host UTC): with one connected output at 1920x1080, `kms_sweep combos` accepted every set of 1 to 4 planes on one CRTC and returned `EINVAL` for every set of 5, 6 and 7 planes. Seven candidates is the most that run could request, so eight windows were never requested. The refusal is not a zpos refusal, because the sets used distinct values. The session doc does not identify its cause.
- What the source predicts (read from source, `v6.18`): the driver counts the planes of a CRTC against `nlayers = 8 / active ports` and returns `-EINVAL` above it. With two active ports that is 4 per CRTC, which fits the refusal at 5. With one active port it would be 8. Whether the board counts two ports while only one output is connected was not read from its device tree. No bandwidth or line-buffer check was found in atomic check, so a `TEST_ONLY` pass says nothing about underflow.
- Reading (inferred): eight windows on one CRTC are probably not possible while two ports are counted. Eight windows spread over two CRTCs need a second active output, which this board did not have.

Evidence tag: observed (2026-11-28, host UTC) for the 1 to 4 accepted and 5 to 7 refused sets; read from source for the layer-count rule; inferred for the combined reading.

Support: [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) (section Q6, the combos log), [`rk3588-vop2-window-assign-source.md`](rk3588-vop2-window-assign-source.md) (rules A11 and R1, and the sweep matrix).

## Q6. Is zpos global or per CRTC? What happens on equal zpos?

**Answer: equal zpos on one CRTC is accepted by `TEST_ONLY`; global versus per CRTC is not measured yet (waits for a second connected output).**

- Every plane has a mutable `zpos` with range 0..7, the same on the plane that reaches only CRTC 0, the one that reaches only CRTC 1 and the shared planes. This fits either reading.
- `zpos_probe`, planes 33 and 45 on one CRTC: distinct values (0, 1) gave `ok`, equal values (0, 0) gave `ok` (observed 2026-11-28, host UTC). The kernel does not reject the request. What stacking order the hardware produces is not measured: no real commit was made. That waits for the commit session.
- Source: the DRM core sorts the planes of a CRTC by zpos, breaks ties by plane object id and numbers them from 0, so equal values are not an error on this path (read from source).
- Same zpos on planes of different CRTCs (`cross_equal`): not testable on that board. Only one CRTC was active, the second output was disconnected, and the tool printed no `cross_equal` line. Not measured yet (waits for a session with a second display attached). The source note that the range is not per CRTC (`0..7` on all planes) is read from source and does not decide it.

Evidence tag: observed (2026-11-28, host UTC) for the range and the equal-zpos `TEST_ONLY` result; read from source for the tie-break by plane id and the range; inferred for the "fits either reading" statement.

Support: [`rk3588-vop2-zpos-session-2026-11-28.md`](rk3588-vop2-zpos-session-2026-11-28.md), [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) (section Q6), [`rk3588-vop2-window-assign-source.md`](rk3588-vop2-window-assign-source.md) (rules A10 and A15).

## Q8. Do Cluster win1 and Esmart multi-area become planes?

**Answer: no, on this kernel. The board exposes eight planes, one window each.**

- Four Cluster and four Esmart planes. No plane for a second Cluster window and none for a second Esmart area: 8 planes, not 12. The debugfs names all end in `-win0`.
- The mainline window table has one `win0` entry per Cluster and per Esmart and no `win1` or multi-area entry, so no extra plane can be registered. `support-multi-area` is a vendor 6.1 device-tree option.
- A vendor 6.1 kernel was not tested. Because `6.18.55` has no extra planes, `MAX_PLANES = 16` is not under pressure from this board (inferred).

Evidence tag: observed (2026-11-28, host UTC) for the eight planes; read from source (`v6.18`) for the window table; inferred for the `MAX_PLANES` remark.

Support: [`rk3588-vop2-session-2026-11-28.md`](rk3588-vop2-session-2026-11-28.md) (section Q8), [`rk3588-window-class-source.md`](rk3588-window-class-source.md), [`docs/platform-capabilities.md` (RK3588 section)](platform-capabilities.md#rockchip-rk3588-vop2-nanopc-t6).

## Q9. Overlay flip and Latched semantics

**Answer: not measured yet (waits for the NanoPC-T6 overlay flip/latch session with `pending_probe` and KVM pictures).** Nothing was ever committed on this board, so no flip event, latch count or second-commit result is observed.

What the source says (read from source, `v6.18`; the board runs `v6.18.55`, which has the same flip path in the files read, and the Armbian patches were not read):

- The driver stores the commit's event after it sets the port's config-done bit. The interrupt handler sends the flip event at the first frame-start interrupt where that bit is clear. So "Latched" can be mapped to "the flip event of this commit was delivered"; no earlier driver-visible latch notice exists (inferred).
- When the hardware clears the bit is not stated in the source and is the thing to measure.
- A second nonblocking commit before the first flip event: the driver has no handling of it. The expected result is `-EBUSY` from the generic atomic helper (inferred; the helper's code was not read in that doc).
- The layer-config wait changed between `v6.18` and `v6.18.55` (kernel-compare row 13). Its effect on flip timing is analysed in the layer-wait source read and is an expectation until the session runs.

Evidence tag: read from source for the flip and event path; inferred for the `-EBUSY` expectation and the Latched mapping. No observed tag applies.

Support: [`rk3588-vop2-flip-source.md`](rk3588-vop2-flip-source.md), [`rk3588-vop2-layer-wait-source.md`](rk3588-vop2-layer-wait-source.md), [`rk3588-kernel-compare.md`](rk3588-kernel-compare.md) (rows 13 and 15).

## Status

| Question | Status | Tag |
|---|---|---|
| Q1 | answered: 126 pairs per Cluster plane, 94 beyond the cap, linear not listed | observed (2026-11-28, host UTC) |
| Q2 | answered for the running kernel; Armbian patch delta open | observed (2026-11-28, host UTC), read from source |
| Q3 | answered by the modifier vendor; rotation bits not measured yet | observed (2026-11-28, host UTC) |
| Q4 | not measured yet for eight windows; 1 to 4 accepted, 5 to 7 refused on one CRTC | observed (2026-11-28, host UTC) |
| Q6 | equal zpos accepted by `TEST_ONLY`; global versus per CRTC not measured yet | observed (2026-11-28, host UTC) |
| Q8 | answered: eight planes, no win1, no multi-area | observed (2026-11-28, host UTC) |
| Q9 | not measured yet | read from source |
