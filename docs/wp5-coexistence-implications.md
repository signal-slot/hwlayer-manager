# WP5-07: what the CM4 coexistence record shows, and what it does not show for the lease route

Date: 2026-11-28. Desk work. No board was touched for this page, nothing was run or measured for it, and the observed record was not edited.

This page reads one record: [`docs/platform-capabilities.md` (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal), with its log [`docs/platform-capabilities.md` (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal). The record's own wording is the evidence. This page only restates it and marks what does not carry over. The lease route is described in [`weston-imx-lease.md`](weston-imx-lease.md), the proposal in [`wp5-proposal.md`](wp5-proposal.md), and the demo in [`wp5-demo.md`](wp5-demo.md).

Tags: **observed 2026-11-28** (from the record, on the Raspberry Pi CM4 only), **read from source** (as the record or the linked page says), **inferred**, **not measured**.

## 1. What the CM4 record observed

| Question | What the record says | Tag |
| --- | --- | --- |
| Which compositor was available | One: the Slint launcher binary on the image, pinned to the DSI connector with `SLINT_DRM_OUTPUT`. No Weston and no other compositor is installed | observed 2026-11-28 |
| Compositor first, then drm-lease-manager | The compositor owned DSI-1 and held DRM master of the card. drm-lease-manager started and created its socket. `drmModeCreateLease` failed with `Permission denied`, and the harness's lease request was refused (`two-planes` FAIL) | observed 2026-11-28 |
| drm-lease-manager first, then a compositor | drm-lease-manager was master. The compositor started and then exited with `Error presenting framebuffer on screen: Permission denied (os error 13)` | observed 2026-11-28 |
| Lease reaching the harness | Yes, when drm-lease-manager is master: a lease on HDMI-A-1 (`modeset` PASS, 2398 of 2398 commits latched at 1920x1080, picture captured through the KVM) and a lease on DSI-1 (`two-planes` PASS, verdict and driver state only, no picture on the panel) | observed 2026-11-28 |
| What stood in for a compositor on the second connector | A second harness instance on the DSI-1 lease. The record says it "is not a compositor" | observed 2026-11-28 |
| Cause of the refusal | Whichever process opens the card first holds DRM master, and a non-master descriptor may not create a lease | inferred (the record: from the EACCES and the drm-lease-manager source) |
| Board state afterwards | Restored, no persistent configuration change | observed 2026-11-28 |

So the outcome for the question of WP5-07 ("a compositor owns one connector while drm-lease-manager leases the other") is, in the record's words: **compositor and lease manager side by side on the same card: no**. Two lease clients on two connectors at once: yes. The case that matters for the lease route, a real compositor next to a lease, did not run. The compositor on that image has no drm-lease-manager client, so it could only be tried as a competitor for DRM master.

## 2. What does not carry over

Everything in section 1 comes from one Raspberry Pi CM4 with the vc4 driver, one non-Weston compositor and a static aarch64 build of drm-lease-manager. The record itself says it "says nothing about the i.MX95, Weston or M1".

| Claim someone might draw | Status | Why |
| --- | --- | --- |
| "A compositor cannot coexist with a lease on any board" | not measured | The failure is that two processes both want DRM master of the same card. It was seen with the Slint launcher, not with Weston. A compositor that takes its descriptor from drm-lease-manager (as AGL's Weston patches do, [`weston-imx-lease.md`](weston-imx-lease.md) rows S7, S8, read from source 2026-11-28) never opens the card itself, so the same conflict need not arise (inferred) |
| "AGL's Weston as lease client plus the harness as a second client works" | not measured | No Weston, no AGL image and no `--drm-lease` run took part. The record names this as what remains |
| "On the Verdin iMX95 the lease route works beside a compositor" | not measured | A different SoC and driver (vc4 on the CM4). The i.MX95 evidence is [`m1-imx95-report.md`](m1-imx95-report.md) Condition 6: leased planes with Weston stopped during every run (observed 2026-11-27, as recorded in the proposal). The Verdin setup has one panel, so a second connector for the harness is not there (recorded in the proposal) |
| "The plane lists of the CM4 can be reused" | not measured | The record lists planes 91, 237, 248 and 79, 127, 138 for vc4. i.MX95 overlays are shared by both CRTCs and need their own list (recorded in the proposal, read from source at drm-lease-manager `68c48758c46d`) |
| "The CM4 Slint launcher offering `wp_drm_lease_device_v1` shows a route" | not measured | The record found the protocol names in the binary's strings only (observed 2026-11-28). Whether it offers leases was not tested and the harness is not a Wayland client |
| "The Weston on the i.MX95 image or on AGL behaves like the CM4 compositor" | inferred only for DRM master; otherwise not measured | The Verdin image reports Weston 12.0.4 (observed 2026-11-27, per the proposal). NXP `weston-imx` has no lease code at the revisions read ([`weston-imx-lease.md`](weston-imx-lease.md) rows S3 to S5, read from source 2026-11-28). AGL's lease patches target Weston 13.0.x and applying them to 12.0.x was not tested (row S11) |
| "The launcher's DRM-master behaviour is the same on other kernels" | not measured | One kernel on one board |
| "The DSI panel showed the harness picture" | not measured | Only HDMI was captured. The DSI result is verdict and driver state |
| "Frame timing, underruns or latency with both leases" | not measured | The record has `hvs_underrun` 0 before and after (observed 2026-11-28), and no timing comparison. Nothing about a compositor's frame pacing |

## 3. Consequence for the lease route (inferred)

- Inferred: for a compositor to coexist with a lease on one card, the compositor must not take DRM master on its own. It must be the lease manager's client, or the lease manager must hand it its fd. This matches the route in [`weston-imx-lease.md`](weston-imx-lease.md) and the proposal's section 5, and the CM4 record is consistent with it, but it does not test it.
- The CM4 record is portability evidence for the harness and the aarch64 drm-lease-manager build on vc4 and adds no evidence about Weston.
- The first execution of the aarch64 drm-lease-manager is recorded for that CM4 only (observed 2026-11-28). It does not close the same item for the i.MX95.

## 4. Open questions for the compositor trial on hardware (roadmap)

None of these is answered by any record. All are **not measured**.

1. Does a real compositor started as a drm-lease-manager client (for Weston, `--drm-lease=<name>` from AGL's patches) run on one lease while the harness runs on another lease from the same manager?
2. Which board is used? The i.MX95 image has one panel. A trial needs two sinks, or two leases on one connector set, and the second sink must be visible to a capture.
3. Which Weston? 12.0.x on the Verdin image has no lease code. AGL's patches target 13.0.x. Does the patch set apply, build and run on the image's Weston, or does the trial need AGL's own image?
4. Does the lease manager need an explicit plane list on that board so the compositor's lease and the harness's lease do not share an overlay? On vc4 the record used disjoint lists.
5. What happens at start-up order, restart and crash: if the compositor exits, does its lease return to the manager, and can the harness lease the same connector afterwards?
6. Does the compositor keep composing correctly while the harness commits on its own leased planes? What would be measured: picture on a capture, commit success counts and underrun counters, as in the CM4 record.
7. For a compositor that offers Wayland leases itself (the Slint launcher's `wp_drm_lease_device_v1`), is a Wayland lease client worth building, or is the drm-lease-manager route the only one pursued?
8. What would make the result "blocked by hardware or image" and be recorded as such, as the CM4 record did for the real-compositor case?

The plan for the trial itself is not written here. This page promises no upstream acceptance and no result of the trial.
