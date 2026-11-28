# Stm32Ltdc plane 34: 90/270 rotation is not stripped (defect note)

Date: 2026-11-29. Host-only: nothing here is a board measurement and nothing makes a hardware claim. Tags: **observed**, **read from source**, **inferred**.

## Claim

| Statement | Where | Tag |
| --- | --- | --- |
| The `Stm32Ltdc` arm of `DriverProfile::apply` sets `blend_modes` and `scaling` only. It never reads or writes `PlaneCaps::transforms`, so every plane keeps the transform mask KMS reported, including ROTATE_90 and ROTATE_270 on plane 34 | `crates/composition-drm/src/profile.rs:189-215` | read from source |
| The profile's own doc comment says the same: "Transforms and formats are left as KMS reported them ... Never claim 90/270", pinned by `stm32_ltdc_adds_no_transform_claims` | `profile.rs:123-128`, `profile.rs:397` | read from source |
| The planner refuses a layer only when the plane's mask lacks the layer's transform, so a 90/270 layer is accepted on plane 34 whenever KMS advertised it | `crates/composition-core/src/planner.rs:644-645` | read from source |
| "Never claim 90/270" holds only for a KMS that omits them. The profile does not strip them if KMS offers them | `profile.rs:189-215` | inferred |

## Baseline it is compared to

Source baseline: `docs/stm32mp257-ltdc-transform-source.md`, section 3 ("90 and 270, and where they are refused"), and section 2 (180).

| Baseline row | Tag |
| --- | --- |
| The primary's property carries 90/180/270 when `crtc_rotation` is true at creation (`ltdc.c:2263-2276`); on this board the property is created before `crtc_rotation` is cleared for a missing `rotation-memory` (`ltdc.c:2774`, `2820-2826`), so the primary still offers 90/270 | read from source |
| The overlays (planes 42, 49) offer only 0, reflect-x, reflect-y (`ltdc.c:2311-2314`) | read from source |
| 90/270 enter the rotator branch (`ltdc.c:1738-1743`); `ldev->rot_mem` is dereferenced at `ltdc.c:1753` with no null check, and is null without `rotation-memory` | read from source |
| A committed 90/270 on this board therefore reaches a null dereference after `GCR_LTDCEN` was cleared; not tried on the board | inferred |
| 180 is reflect-x plus reflect-y (HMEN, last-byte and last-line start, negative pitch) and does not use the rotator (`ltdc.c:1695-1696`, `1738-1784`) | read from source |
| Session B's 90/270 on the primary passed `TEST_ONLY`, as the baseline records it | observed 2026-11-27 (as cited by the baseline) |

The baseline does not say the hardware cannot rotate by 90/270. It says rotation needs the rotation memory, which this board's DT lacks, and that the property still offers it. So the disagreement is: the profile passes 90/270 on plane 34 through, while the baseline says a commit of them is unsafe here (inferred). No picture of any transform exists (session C: not run), so the baseline row is not confirmed on hardware.

## Tests that pin it

`crates/composition-drm/tests/stm32_ltdc_rotation_profile.rs`:

- `profile_keeps_plane_34_mask_as_reported`: the profile changes no mask; plane 34 keeps all six transforms.
- `rotations_land_on_plane_34_today`: a 90, 180 or 270 layer is placed on plane 34 today.
- `reflections_and_normal_are_accepted_today`.
- `profile_does_not_add_rotations_back`: the profile only passes through; a KMS that omits 90/270 gets them refused.
- `baseline_correct_plane_34_refuses_90_and_270`: `#[ignore = "awaits session-c-pictures"]`; states the baseline-correct behaviour (no 90/270 on plane 34, 180 kept). It fails today, which is the defect.

All of these use a fixture built from the baseline's masks (read from source), not a discovery of the board. The `Transform` type has no combined rotate-plus-reflect value, so combinations are not tested.

## Verdict

**Defect confirmed** (inferred, host side only): the profile does not strip 90/270 on plane 34 although the source baseline says a commit of them on this board is unsafe. How serious it is depends on a picture or a deliberate console-attended try that nobody has run, and on whether the board's KMS really advertises them (observed 2026-11-27 per the baseline: `TEST_ONLY` passed).

## Proposed owner

`session-c-pictures`, which holds `profile.rs`. A fix would clear `Rotate90` and `Rotate270` from plane 34's mask in the `Stm32Ltdc` arm, change `stm32_ltdc_adds_no_transform_claims`, and un-ignore the test above. Whether to do that, or to claim 90/270 after a picture, is that item's decision. This item edits no `src` file.
