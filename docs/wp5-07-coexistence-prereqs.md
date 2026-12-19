# WP5-07 coexistence: what the test needs from the farm owner

Written 2026-12-19. Desk work from the repository only. No board was touched, nothing was run or measured, and no record was edited. It promises no result and no upstream acceptance.

Tags: **observed** (a dated record, named), **read from source** (a repository file, named), **inferred**, **not measured**.

## 1. What the test compares

Open issue WP5-07 (`docs/open-issues.md`) asks: a compositor owns one connector while the engine holds a lease on another. Does that work, and does the compositor keep composing while the harness commits on its leased planes?

- SoW §4.2 ("Weston coexistence", read from source 2026-12-19) names two modes. The first priority is the standalone leased output, which needs no Weston change. The second, a Weston-owned output, "is later investigation", and DRM lease does not by itself let the engine modify planes on a CRTC Weston still owns. WP5-07 sits on the line between them: both run on one card, on two connectors.
- What the test would compare, from the open questions in [`wp5-coexistence-implications.md`](wp5-coexistence-implications.md) §4 (read from source 2026-12-19): the compositor's output picture on a capture, with and without the harness leasing the other connector; commit success counts and underrun counters on both sides, as in the CM4 record; start order, restart and crash (does the lease return to the manager, can the harness lease again).
- Nothing is a number yet: every figure is **not measured**. Any run counts toward no milestone (inferred from [`wp5-evidence-index.md`](wp5-evidence-index.md) row WP5-07).

What is already on record:

| Record | What it shows | Tag |
| --- | --- | --- |
| [`observed/bcm2711-cm4-coexistence-2026-12-08.md`](observed/bcm2711-cm4-coexistence-2026-12-08.md), and the BCM2711 section of [`platform-capabilities.md`](platform-capabilities.md) | A compositor and drm-lease-manager cannot both be DRM master of one card; two lease clients on two connectors worked. The compositor on that image is not a lease client, so the real case did not run | observed 2026-11-28 and 2026-12-08 |
| [`stm32mp257-wp5-07-precheck.md`](stm32mp257-wp5-07-precheck.md) | One connector, one CRTC: no second route, no board time needed | inferred |
| [`wp5-lease-route-sequence.md`](wp5-lease-route-sequence.md) §1 | The coexisting arrangement is: the lessor holds master, everyone else (a compositor too) is a lessee | read from source 2026-11-29; inferred |

## 2. Boards on record with two display outputs

"Two outputs" here means two physical connectors that could carry a sink, not Writeback connectors (virtual, not counted; [`wp5-coexistence-survey.md`](wp5-coexistence-survey.md)).

| Board | Connectors on record | Sinks attached when read | Compositor on image | Source | Tag |
| --- | --- | --- | --- | --- | --- |
| NanoPC-T6 (RK3588, VOP2) | HDMI-A-1, HDMI-A-2 | one (HDMI-A-1 at 1920x1080p60); HDMI-A-2 empty | none | [`wp5-trial-nanopc-t6-look-2026-12-19.md`](wp5-trial-nanopc-t6-look-2026-12-19.md) | observed 2026-12-19 |
| Raspberry Pi 5 (vc4, HVS6) | HDMI-A-1, HDMI-A-2 | one; HDMI-A-2 empty | none (trial recorded as blocked by image) | [`wp5-coexistence-survey.md`](wp5-coexistence-survey.md); [`wp5-trial-rpi5-2026-12-19.md`](wp5-trial-rpi5-2026-12-19.md) | observed 2026-11-28 (connectors), observed 2026-12-19 (image) |
| OK3572-C (RK3572, VOP2) | HDMI-A-1, and a 1024x600 output (DSI-1 by name) | both active | Weston 14.0.2, started by an init script | [`wp5-compositor-scout-ok3572-2026-12-19.md`](wp5-compositor-scout-ok3572-2026-12-19.md) | observed 2026-12-19 (the second connector's name inferred) |
| reTerminal CM4 (vc4) | DSI-1 panel, HDMI-A-1, HDMI-A-2 | only the DSI panel | one non-Weston compositor, not a lease client | [`wp5-coexistence-survey.md`](wp5-coexistence-survey.md); CM4 record above | observed 2026-11-28; observed 2026-12-08 |
| Armadillo-X2 (i.MX 8M Plus) | HDMI-A-1, LVDS-1 | HDMI connected, LVDS disconnected | Weston 14.0.2+imx-3 in a container image, not running | [`wp5-compositor-scout-x2-2026-12-19.md`](wp5-compositor-scout-x2-2026-12-19.md) | observed 2026-12-19 |

Boards that do not qualify:

- STM32MP257F-DK: one connector and one CRTC (observed 2026-11-28, [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md)); a second route is blocked by hardware and driver (inferred, [`stm32mp257-wp5-07-precheck.md`](stm32mp257-wp5-07-precheck.md)).
- Verdin iMX95: one panel (recorded in [`m1-imx95-report.md`](m1-imx95-report.md); observed 2026-11-27 per the proposal). It is also the only board with Weston 12.0.x on record and has no lease code in NXP `weston-imx` (read from source 2026-11-28, [`weston-imx-lease.md`](weston-imx-lease.md)).

Reading the table (inferred): the OK3572-C is the only board on record with two outputs live and a running Weston, so it needs no new hardware for the "compositor owns one connector" half. The NanoPC-T6 and Raspberry Pi 5 need a second sink and a compositor; on the survey's own verdict each needs exactly those two things ([`wp5-coexistence-survey.md`](wp5-coexistence-survey.md), "Verdict per board"). Whether the second HDMI connector of either board can drive an independent CRTC alongside the first was not shown: on the NanoPC-T6, `cross_equal` of the zpos probe could not run because HDMI-A-2 was disconnected (observed 2026-11-28, [`rk3588-vop2-zpos-session-2026-11-28.md`](rk3588-vop2-zpos-session-2026-11-28.md)).

## 3. What must be connected (farm-owner action)

Only the farm owner can do the physical part. For a two-HDMI board (NanoPC-T6 or Raspberry Pi 5; inferred from the survey verdict):

1. A second HDMI sink on HDMI-A-2, powered on and with a readable EDID, so the connector reports connected.
2. A picture path for each sink if a picture is wanted: the existing first sink is already captured on those boards, and the second needs its own capture or a visual check. The CM4 record captured only HDMI (observed 2026-11-28), so a DSI or second-sink picture is not covered by any earlier run.
3. A compositor on the image. Neither two-HDMI board has one (observed 2026-12-19, see §2). Plan §7 of [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md) forbids installing one during a trial, so this is also an image decision for the owner.
4. A lease route for the compositor. The compositor must be a lease client or must not take DRM master itself (inferred, [`wp5-coexistence-implications.md`](wp5-coexistence-implications.md) §3). Upstream Weston has no such option; AGL's patches add it for Weston 13.0.x and 15.0.x and applying them to another version was not tested (read from source 2026-11-28, [`weston-imx-lease.md`](weston-imx-lease.md), [`wp5-agl-lease-test-plan.md`](wp5-agl-lease-test-plan.md)). drm-lease-manager must be built and configured for the board, with disjoint plane lists for the two leases (the CM4 run used disjoint lists, observed 2026-11-28).
5. Idle board, with the board's usual recovery path kept (power and console), and the unit state recorded before and put back after.

## 4. Which repository tools would run it

| Need | Tool | Source |
| --- | --- | --- |
| Harness as lessee on one connector | `tools/drm-harness`, `--source dlm --lease <name>` for a lease from drm-lease-manager, or `--source kernel-lease` for a lease the harness makes itself; `--connector`, `--planes` pick the output and planes | read from source 2026-12-19, `tools/drm-harness/src/main.rs` usage |
| Lessor without the daemon | `drm-harness lessor`, which serves the same socket protocol | read from source 2026-12-19, [`dlm-client-api-source.md`](dlm-client-api-source.md) |
| Scenarios for the harness side | `combos`, `two-planes`, `move`, `rotate`, and `revoke` (kernel-lease only) | [`board-scenarios.md`](board-scenarios.md); [`wp5-lease-route-sequence.md`](wp5-lease-route-sequence.md) |
| Compositor side: plane assignment and advice | the trial tool chain of [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md), `composition_core::advise` through `trial_advise` ([`wp5-trial-advise.md`](wp5-trial-advise.md)); its debugfs state dumps show what a compositor gave each view | read from source 2026-12-19 |
| Procedure for the lease route and the AGL image | [`wp5-lease-route-sequence.md`](wp5-lease-route-sequence.md), [`wp5-agl-lease-test-plan.md`](wp5-agl-lease-test-plan.md) | plans; not run |
| Board scenario runs and recorded format | [`board-scenarios.md`](board-scenarios.md), [`wp5-evidence-index.md`](wp5-evidence-index.md) | read from source |

No repository script is written for WP5-07 itself (inferred: none of the above is named for it). A runbook for the combined run would be new work, and is not part of this note.

## 5. What is not claimed

- No board in §2 has run the real case: a compositor on one connector and a lease of another to the harness. The result stays **not measured**.
- Outputs on the OK3572-C are two live, but its init script has no lease client either (inferred: the scout record does not mention leases at all, so this was not looked at); that image does not make it ready without the lease route of §3 item 4.
