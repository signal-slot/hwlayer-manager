# WP5 compositor trial: summary of the board records

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One page over the WP5 compositor trial records on this tip, from [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md). **Differences between Weston and `advise` are reported, not graded, and nothing here counts toward M1, M2 or M3.** Portability evidence only. Every number below is copied from the record it links, with that record's date; nothing was re-derived, re-run or added, and no board was touched for this page. Where a record gives a cause, the page says so; otherwise it gives none.

## 1. Per board

| Board | Record (date) | Weston version | Scenes | Weston and advise agree | Advised planes under `TEST_ONLY` |
| --- | --- | --- | --- | --- | --- |
| NanoPC-T6 (RK3588, VOP2) | [`wp5-trial-nanopc-t6-2026-12-19.md`](wp5-trial-nanopc-t6-2026-12-19.md) (observed 2026-12-19; `fullscreen-afbc` observed 2026-12-20) | blocked by image: no compositor installed (observed 2026-12-19) | 7 | `n/a` for every view (no Weston) | accepted in 7 of 7 scenes, none refused |
| Raspberry Pi 5 (BCM2712, vc4/HVS6) | [`wp5-trial-rpi5-2026-12-19.md`](wp5-trial-rpi5-2026-12-19.md) (observed 2026-12-19, look); [`wp5-trial-rpi5-testonly-2026-12-20.md`](wp5-trial-rpi5-testonly-2026-12-20.md) (observed 2026-12-20, `TEST_ONLY`) | blocked by image: no compositor installed | 6 | `n/a` for every view (no Weston) | accepted in 6 of 6 scenes, none refused |
| Armadillo-X2 (i.MX 8M Plus, imx-drm LCDIFv3) | [`wp5-trial-x2-2026-12-20.md`](wp5-trial-x2-2026-12-20.md) (observed 2026-12-20) | blocked by image (no owner decision on a temporary container); the image archive holds Weston 14.0.2+imx-3, `weston --version` not run | 6 | `n/a` for every view (Weston not run) | accepted in 6 of 6 scenes, none refused |
| OK3572-C (RK3572, VOP2) | [`wp5-trial-ok3572-2026-12-20.md`](wp5-trial-ok3572-2026-12-20.md) (observed 2026-12-20) | Weston 14.0.2 (`weston --version`; vendor build, legacy KMS and mirror mode) | 4 scenes, 5 views | 0 of 5 views (`same?` no for all 5) | accepted in 4 of 4 scenes, none refused |

Per-board notes, as the records give them:

- **NanoPC-T6:** the units `weston`, `seatd-weston` and `weston-graphical-session` are `LoadState=not-found`, so the earlier "installed but inactive" reading was wrong ([record §2](wp5-trial-nanopc-t6-2026-12-19.md)). The farm-owner request is `wp5-nanopc-t6-compositor-request.md`. Unit and debugfs state before and after are identical ([record §5](wp5-trial-nanopc-t6-2026-12-19.md)).
- **Raspberry Pi 5:** no compositor, no unit, nothing installed; the farm-owner request is `wp5-rpi5-compositor-request.md`. The `TEST_ONLY` record covers six `bcm2712-rpi5-*` scenes; the advice equals `trial_advise` plane for plane, and unit, `/dev/dri` and debugfs state before and after are identical ([record §1 and §5](wp5-trial-rpi5-testonly-2026-12-20.md), observed 2026-12-20). The record leaves open whether HVS6 takes the scaled NV12 video on a plane of its own, because the advice composes it (`scaling=none` in the xcheck); libliftoff's leg was not run ([record §7](wp5-trial-rpi5-testonly-2026-12-20.md)).
- **Armadillo-X2:** only fullscreen scene B gets a plane (35); the other five scenes compose onto plane 35 ([record §4.7](wp5-trial-x2-2026-12-20.md)). No state dumps were taken (debugfs not mounted). Containers and services before and after are the same (`SAME`).
- **OK3572-C:** the record reports each view's Weston placement from two agreeing state dumps per scene ([record §1](wp5-trial-ok3572-2026-12-20.md)). Weston's debug output was not reachable without an image change ([record §7](wp5-trial-ok3572-2026-12-20.md)).

## 2. Kernel refusals of an advised plane: findings for the capability data

**None.** No record lists an advised plane that the kernel refused:

- NanoPC-T6: "no advised plane was refused", 7 of 7 accepted ([record §1 and §6.8](wp5-trial-nanopc-t6-2026-12-19.md), 2026-12-19 and 2026-12-20).
- Armadillo-X2: "No finding for the engine's capability data", 6 of 6 accepted ([record §1](wp5-trial-x2-2026-12-20.md), 2026-12-20).
- OK3572-C: "no advised plane was refused", 4 of 4 accepted ([record §1](wp5-trial-ok3572-2026-12-20.md), 2026-12-20).
- Raspberry Pi 5: "no advised plane was refused", 6 of 6 accepted; no finding for `bcm2712-rpi5.xcheck` ([record §1 and §6.7](wp5-trial-rpi5-testonly-2026-12-20.md), 2026-12-20).

One refusal of a candidate that is not the advice is in the X2 record: in scenes A and C the first candidate, a window on plane 35, was refused with `EINVAL` and `advise` then composed, which the kernel accepted. The record puts the cause in the tool (`liftoff-crosscheck real` does not carry `full_output=1`), not in the capability data, and says the refusal confirms the xcheck ([record §1](wp5-trial-x2-2026-12-20.md) and §7, 2026-12-20). The record carries a dated addendum (§10, host only, 2026-12-20): commit `2c87df0a` ("liftoff-crosscheck real: carry full_output from xcheck plane lines") has since landed, and the addendum expects a re-run with the fixed harness not to reproduce this refusal while leaving the advice and its verdict unchanged — inferred from source, not observed. The board verdicts were **not re-measured**; the record's tables stand as observed, and the summary's counts above are untouched.

## 3. Differences between Weston and advise

Only the OK3572-C has a Weston placement to compare; the NanoPC-T6, Raspberry Pi 5 and Armadillo-X2 records have none (blocked by image).

| Cause given by the record | Board | Difference (observed 2026-12-20) |
| --- | --- | --- |
| Weston on this image runs with `WESTON_DISABLE_ATOMIC=1` and `WESTON_DRM_MIRROR=1`; the cause of renderer-only placement is **inferred** by the record (legacy KMS branch not read) | OK3572-C | Weston put every client view of all four scenes on the renderer; advise gives plane 59 for the first view of every scene and plane 149 for the second view of `terminal-glmark`. `same?` is no for all 5 views ([record §1 and §6.5](wp5-trial-ok3572-2026-12-20.md)) |
| None needed: no Weston placement exists | NanoPC-T6, Raspberry Pi 5, Armadillo-X2 | `same?` is `n/a`; no difference can be stated |

The record's own limit applies: because Weston never offered a view to a plane, the OK3572-C trial does not test where an atomic Weston's and the engine's plane choices differ (not measured, [record §6.5](wp5-trial-ok3572-2026-12-20.md)).

## 4. Not covered by the records

- Weston plane assignment on the NanoPC-T6, Raspberry Pi 5 and Armadillo-X2, and an atomic Weston anywhere (not measured in the records above).
- Scenes above 3 planes on the NanoPC-T6 (not exercised, [record §4](wp5-trial-nanopc-t6-2026-12-19.md)).
- Boards without a record on this tip are not listed here.
