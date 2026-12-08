# STM32MP257F-DK: evidence ledger for the `DriverProfile::Stm32Ltdc` claims

One row per claim made by the `Stm32Ltdc` arm of `DriverProfile::apply` and
its doc comment in `crates/composition-drm/src/profile.rs`, plus the things
the profile says it does **not** model. Each row gives the evidence, its tag
and the test that pins it. A later item uses this table to change the profile
only where a session C picture supports it.

This is **portability evidence only**. It counts toward neither M1, M2 nor M3.
This file records no new observation: every date below is the date of the
cited document, which this file only points at.

## Tags and sources

- **observed** with a date (2026-11-27 or 2026-11-28): seen on the board (`TEST_ONLY`, CRC, debugfs or
  `modetest`) and recorded in the cited document. Dates are host UTC dates.
  Kernel `6.6.129`.
- **read from source**: stated by ST's kernel tree, as read in
  [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md),
  [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md),
  [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md)
  and [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md).
- **inferred**: concluded, neither seen nor stated.
- **not yet supported**: the profile makes no claim and nothing was seen on a
  picture. The planner then follows what KMS reports.
- Tests are in `crates/composition-drm/tests/profile.rs` (`ltdc_*`), except
  those marked `src`, which are in `crates/composition-drm/src/profile.rs`.
  The claims are also pinned in the `stm32_ltdc_*` test files, named with
  their file in the "Pinning tests" column of the table below.
- Last column: **Q1** pixel colours (twoplane, both `--swap-z` phases,
  `--plane-alpha 32768`); **Q6** transforms on planes 34, 42, 49; **NV12**
  colours on plane 42; **P34** plane-34 scaling. These session C pictures are
  still "not run, no picture" because the KVM capture failed
  ([`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md)).
  "no" means a picture cannot decide the row.

Short names: S = [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md)
(sessions A and B, run 2026-11-27); SC = [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md);
OBS = [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc);
BOARD = [`stm32mp257-ltdc-board.md`](stm32mp257-ltdc-board.md).

## Claims the profile makes

| # | Claim in `profile.rs` | Evidence | Tag | Pinning tests (`crates/composition-drm/tests/`; `src` = `src/profile.rs`) | Source notes | Picture could decide? |
|---|---|---|---|---|---|---|
| 1 | Planes are matched by kind and overlay order, not by KMS object id | Ids 34 < 42 < 49 follow DRM's layer order; the rule is a design choice | inferred (ids observed 2026-11-27, OBS) | `ltdc_cursor_and_later_overlays_are_unclaimed`, `ltdc_zero_and_one_plane`; `stm32_ltdc_profile.rs` `keeps_three_planes_in_order` | — | no |
| 2 | Primary plane (34) scales | `TEST_ONLY` accepted every upscale up to the one-pixel source on plane 34 (S Q3; BOARD "Scaling bounds"). Scaling is a per-layer register bit `LXCR_C1R_SCA` | observed 2026-11-27; register nature read from source; read from source (no downscale, no numeric upscale cap) | `ltdc_limits_on_the_scaling_planes_only`; `stm32_ltdc_profile.rs` `scaling_on_primary_and_first_overlay_only` | [scale-check source](stm32mp257-ltdc-scale-check-source.md); [transform source](stm32mp257-ltdc-transform-source.md) | P34: quality only; acceptance is already seen |
| 3 | First overlay (42) scales | `scale_probe` on plane 42: no upscale rejected (S Q3; BOARD). CRCs of scaled commits were taken (S Q3) | observed 2026-11-27 | `ltdc_limits_on_the_scaling_planes_only`; `stm32_ltdc_profile.rs` `scaling_on_primary_and_first_overlay_only` | [scale-check source](stm32mp257-ltdc-scale-check-source.md) | no |
| 4 | Second and later overlays (49) do not scale (left unclaimed) | Plane 49 accepts only 1.0; every other factor gave EINVAL on h, v and both (S Q3; BOARD) | observed 2026-11-27 | `ltdc_cursor_and_later_overlays_are_unclaimed`; `stm32_ltdc_profile.rs` `scaling_on_primary_and_first_overlay_only` | [scale-check source](stm32mp257-ltdc-scale-check-source.md) | no |
| 5 | Which layers scale is a register fact, not in the source; layers 0 and 1 is concluded from one board | No per-variant table in the source; the driver reads `SCA` per layer at probe (SC Q4) | read from source (no table); inferred (layers 0 and 1) | `ltdc_limits_on_the_scaling_planes_only` | — | no; another STM32MP25 board would be the check |
| 6 | The cursor plane never scales | The board has no cursor plane, so this is a default | inferred; read from source (no cursor plane in the driver as read) | `ltdc_cursor_and_later_overlays_are_unclaimed`; `stm32_ltdc_profile.rs` `cursor_plane_is_left_alone`; `profile.rs` `ltdc_cursor_and_later_overlays_are_unclaimed` | [cursor source](stm32mp257-ltdc-cursor-source.md) | no |
| 7 | `max_downscale` 1.0 (upscale only) | "Downscaling is not supported", `ltdc.c:1585-1600`; 0.5, 0.75 and 0.9 rejected (EINVAL) on all three planes (S Q3) | read from source; observed 2026-11-27 | `ltdc_downscale_is_refused_by_the_planner` | [scale-check source](stm32mp257-ltdc-scale-check-source.md) | no |
| 8 | `max_upscale` 1080.0 (`1080 << 16`) | No upscale rejected up to the mode size (1920 h, 1080 v and both); 1080 is the largest factor seen accepted on every axis. The source has no numeric cap (factor masked to 16 bits, `ltdc.c:1609`) | observed 2026-11-27 (S Q3); read from source (no cap) | `ltdc_upscale_at_the_bound_accepted_and_above_refused` | [scale-check source](stm32mp257-ltdc-scale-check-source.md) | no (larger factors need a sub-pixel source) |
| 9 | Straight alpha: `BlendMode::Coverage` on every non-cursor plane, replacing the reported premultiplied | Output CRC on plane 42 (AR24) matches colour x pixel alpha x plane alpha in all four discriminating cases (S Q2). KMS has no `pixel blend mode` property, so discovery reports premultiplied | observed 2026-11-27 (plane 42); read from source for the hardware factors; profile claim, not measured on planes 34 and 49; no picture of colours | `ltdc_blends_straight_alpha_on_every_non_cursor_plane`, `ltdc_refuses_a_premultiplied_layer_and_takes_a_coverage_one`; `stm32_ltdc_blend_claims.rs` `every_plane_claims_coverage_only`; `stm32_ltdc_profile.rs` `blend_is_coverage_only_on_every_plane` | [blend source](stm32mp257-ltdc-blend-source.md); [cursor source](stm32mp257-ltdc-cursor-source.md) | Q1 can confirm or overturn: the CRC proof is indirect, and the predicted translucent colours (S Q1 table) are untested on a picture |
| 10 | Planes 34 and 49 blend straight like 42 | The same `BF1_PAXCA` blend factors are programmed for every layer (diff row 42). Not measured on 34 or 49 | read from source; inferred (not measured) | `ltdc_blends_straight_alpha_on_every_non_cursor_plane` (synthetic planes); `stm32_ltdc_blend_claims.rs` `every_plane_claims_coverage_only` | [blend source](stm32mp257-ltdc-blend-source.md) | Q1 for the primary only (twoplane's background is plane 34); plane 49 is not in Q1 |
| 11 | Plane alpha is left as KMS reports it | KMS reports `alpha` 0..65535 on all three planes; plane alpha changes the CRC as predicted (S Q2, cases with plane alpha 0x8000) | observed 2026-11-27; the Q1 `--plane-alpha 32768` picture was not run, no picture | `ltdc_blends_straight_alpha_on_every_non_cursor_plane` (checks `plane_alpha` stays set); `stm32_ltdc_blend_claims.rs` `plane_alpha_is_supported_on_every_plane`, `plane_alpha_layer_is_accepted`; `stm32_ltdc_profile.rs` `plane_alpha_and_zpos_stay_as_kms_reported` | [blend source](stm32mp257-ltdc-blend-source.md) | Q1 (`--plane-alpha 32768`) |
| 12 | Transforms are left as KMS reports them; never claim 90/270 | KMS reports rotate 0/90/180/270 plus reflect x and y on plane 34, rotate 0 plus reflect x and y on 42 and 49 (OBS "Plane properties"). Source: reflection and the primary's 180 are programmed; 90/270 are refused or need secured rotation memory (transform source, sections 1 to 3). No transform was committed and viewed | observed 2026-11-27 (reported masks only); read from source (behaviour); picture not yet supported; the Q6 transforms on 34, 42, 49 were not run, no picture | `stm32_ltdc_adds_no_transform_claims` (`src`); `stm32_ltdc_rotation_profile.rs` `profile_keeps_plane_34_mask_as_reported`, `rotations_land_on_plane_34_today`, `reflections_and_normal_are_accepted_today`, `profile_does_not_add_rotations_back`; `stm32_ltdc_profile.rs` `transforms_formats_and_source_size_unchanged` | [transform source](stm32mp257-ltdc-transform-source.md); [rotation defect](stm32mp257-plane34-rotation-defect.md) (plane 34 keeps 90/270, which reach the rotator without rotation memory) | Q6 for each of planes 34, 42, 49 |
| 13 | Formats are left as KMS reports them | `IN_FORMATS`: plane 34 has 21 formats, 42 has 25, 49 has 17, all `LINEAR` (S Q9, probe) | observed 2026-11-27; read from source (per-layer lists: 34 RGB and packed YUV, 42 plus NV12 and planar, 49 RGB only); NV12 colours not observed, no picture | `ltdc_leaves_transforms_and_formats_as_reported`; `stm32_ltdc_format_claims.rs` `format_lists_pass_through_unchanged`, `every_format_stays_linear`, `nv12_stays_on_plane_42_only`, `plane_49_has_no_yuv`, `rgb_and_argb_on_every_plane`, `packed_yuv_on_34_and_42_only`, `nv12_listed_on_scaling_plane_42` | [formats source](stm32mp257-ltdc-formats-source.md); [modifier source](stm32mp257-ltdc-modifier-source.md) | no |
| 14 | Applying the profile twice gives the same result | Design property | inferred | `ltdc_applying_twice_is_idempotent`; `stm32_ltdc_profile.rs` `apply_is_idempotent`; `stm32_ltdc_zpos_claims.rs` `applying_twice_leaves_zpos_alone` | — | no |
| 15 | Three planes on one CRTC: primary, overlay, overlay | `modetest` and debugfs state (OBS 2026-11-27; SC Q8 2026-11-28). The layer count is read from `LTDC_LCR`; a denied `l3` firewall access would drop layer 3 | observed 2026-11-27; read from source (`LTDC_LCR`, firewall); observed also 2026-11-28 (SC Q8); read from source for layer 3 and RIF ownership (the `l3` access controller may hide a layer; the profile does not model it, profile claim, not measured) | `ltdc_limits_on_the_scaling_planes_only` (builds this topology); `stm32_ltdc_profile.rs` `keeps_three_planes_in_order`, `no_resource_groups_and_outputs_unchanged` | [RIF source](stm32mp257-ltdc-rif-source.md) | no |
| 25 | A layer whose blend mode a plane does not claim is refused with `RejectReasons::BLEND` | Follows from row 9: a layer whose blend mode the plane does not claim is not placed there | profile claim, not measured | `ltdc_refuses_a_premultiplied_layer_and_takes_a_coverage_one`; `stm32_ltdc_blend_claims.rs` `unclaimed_blend_mode_is_refused_with_blend`; `stm32_ltdc_plane_select.rs` `premultiplied_layer_is_refused` | [blend source](stm32mp257-ltdc-blend-source.md) | Follows from row 9 |
| 26 | Planner stacking 34 < 42 < 49 at zpos 0, 1, 2; four layers do not fit; the profile never writes zpos (KMS range 0..=2 and values pass through) | Follows from the topology (SC Q8) and the zpos claims of row 20: planner order, no zpos written by the profile | profile claim, not measured on screen: zpos range and defaults observed 2026-11-27 (OBS), CRC order observed 2026-11-27 (S Q5); read from source (`profile.rs`); Q1 `--swap-z` picture not run, no picture | `stm32_ltdc_zpos_claims.rs` `one_layer_takes_plane_34_at_zpos_0`, `three_layers_get_zpos_0_1_2_on_planes_34_42_49`, `four_layers_do_not_fit_zpos_0_to_2`, `profile_keeps_the_zpos_range_on_all_three_planes`, `profile_passes_any_zpos_through_unchanged` | [session C outputs](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) (Q8 topology); [blend source](stm32mp257-ltdc-blend-source.md) (zpos section) | Q1 `--swap-z` phases (see row 20) |
| 27 | Plane selection: NV12 goes to 42; an upscaled ARGB layer goes to a scaling plane; a scaled NV12 layer follows the profile | Follows from rows 2, 3, 13 and 16: NV12 only on 42 (formats), scaling only on 34 and 42, YUV scaling left to `TEST_ONLY` | profile claim, not measured (selection only; no board or picture run); plane-34 scaling picture not run, no picture | `stm32_ltdc_plane_select.rs` `nv12_layer_goes_to_plane_42`, `upscaled_argb_layer_goes_to_a_scaling_plane`, `scaled_nv12_layer_follows_the_profile`, `translucent_argb_layer_is_placed`, `opaque_xrgb_layer_selection` | [scale-check source](stm32mp257-ltdc-scale-check-source.md); [formats source](stm32mp257-ltdc-formats-source.md) | P34 (quality only) |
| 28 | The profile does not refuse 90/270 on plane 34 (disagreement with the source baseline; an ignored test states the baseline-correct behaviour) | Source baseline: 90/270 on plane 34 need secured rotation memory (transform source, sections 1 to 3); the profile keeps them as KMS reports them (row 12) | disagreement with the source baseline; defect not fixed here | `stm32_ltdc_rotation_profile.rs` `baseline_correct_plane_34_refuses_90_and_270` (ignored: recorded as a defect against the source baseline) | [rotation defect](stm32mp257-plane34-rotation-defect.md); [transform source](stm32mp257-ltdc-transform-source.md) | Q6 on plane 34 |

Added 2026-11-30 (pinning tests and source notes merged into the table on 2026-12-08). Tests and notes pin what the profile says today and prove no hardware behaviour. The Tag column keeps the status vocabulary of the cited board documents: **observed** (with date), **read from source**, **profile claim, not measured**. Rows 25 to 28 add claims that had no row of their own; they are listed after row 15 and cite the rows they follow from.

## What the profile says it does not model

| # | Statement | Evidence | Tag | Pinning test | Picture could decide? |
|---|---|---|---|---|---|
| 16 | YUV formats cannot be scaled on any plane; left to `TEST_ONLY` | Source: "Scaling is not supported with yuv pixel format" (diff row 34, `ltdc.c:1585-1600`). A scaled NV12 layer on plane 42 gave EINVAL in `TEST_ONLY` (S Q9) | read from source; observed 2026-11-27 | no test (not modelled) | no |
| 17 | NV12 on plane 42 at 1:1: no claim | `P` plus NV12 on 42 passes `TEST_ONLY`, commits, CRC `0x8d0f` stable, different from the XR24 overlay `0xd38f` (S Q9). **Colours are not answered**: the CRC cannot tell rounding from wrong colours | observed 2026-11-27 (acceptance, CRC); colours not yet supported | no test; `ltdc_leaves_transforms_and_formats_as_reported` covers "as reported" only | NV12; record `COLOR_ENCODING` and `COLOR_RANGE` (both BT.601 limited by default, S Q9) with the picture |
| 18 | NV12 on plane 49 | Not in its format list; `TEST_ONLY` gave EINVAL (S Q9) | observed 2026-11-27 | no test | no |
| 19 | C8 | Offered on all three planes; the CRTC has the 256-entry gamma LUT used as CLUT (diff row 53). Never committed | observed 2026-11-27 (offered); read from source (CLUT); use not yet supported | no test | no (not in session C) |
| 20 | `zpos`: no claim | KMS: `zpos` 0..2 on all three planes, initial values 0, 1, 2 (OBS). Crossed values commit; the plane with the lower value is below: `P` at 2 hid `O` at 0; overlays crossed put `O` over `S` (S Q5) | observed 2026-11-27 | no test (the profile adds no zpos claim) | Q1 `--swap-z` phases show it on screen; the CRCs already give the order |
| 21 | The 2048x2048 limit (`STM_MAX_FB_WIDTH`/`HEIGHT`) is a framebuffer limit; `max_source` is not set | Source (`drv.c`). A 3840x2160 XR24 buffer was refused (EINVAL) at framebuffer creation (S Q3 note) | read from source; observed 2026-11-27 (refusal) | no test | no |
| 22 | Scaling quality and underrun limits at large factors: not measured | `fifo_underrun_warning` rises with a scaled layer and only then; `fifo_underrun_error` and `transfer_error` stayed 0 under load (S Q3, Q7) | observed 2026-11-27 | no test | P34 for quality; not for the counters |
| 23 | Selection by driver name (`stm`) is not done | Design choice | inferred | no test | no |
| 24 | Outputs: no claim | One connector `HDMI-A-1`, one encoder, one CRTC; the LVDS route is disabled (SC Q8) | observed 2026-11-28 | no test | no |


### Not observed: claims that need a picture

These stay **not observed** because the KVM capture failed (session C is "not
run, no picture"): Q1 alpha and z-order colours (twoplane default, both
`--swap-z` phases, `--plane-alpha 32768`); Q6 transforms on planes 34, 42, 49;
NV12 colours on plane 42 (with `COLOR_ENCODING`, `COLOR_RANGE`); plane-34
scaling quality. No row above is upgraded by any of them.

### Finding, not fixed: Cursor branches never run on this board

The `Stm32Ltdc` arm of `DriverProfile::apply` has `PlaneKind::Cursor` branches
(`blend_modes` is skipped for a cursor plane and `scales` is `false`). The
modelled board has three planes (primary, overlay, overlay) and no cursor
plane (read from source in the [cursor source](stm32mp257-ltdc-cursor-source.md);
no cursor plane observed 2026-11-27, SC Q8). These branches therefore never
run on this model; only synthetic fixtures (`cursor_plane_is_left_alone`,
`ltdc_cursor_and_later_overlays_are_unclaimed`) reach them. Reported, not
changed: the profile and the tests are out of this item's scope.

## What a session C picture could change

| Picture item | Rows | Direction |
|---|---|---|
| Q1 pixel colours | 9, 10, 11, 20 | Confirms straight alpha on screen, or overturns row 9 (then `Coverage` would go back to the reported mode). Row 10 for the primary only |
| Q6 transforms on 34, 42, 49 | 12 | Could add a transform claim for a plane whose picture is right. 90/270 cannot be added on 42 and 49: KMS does not offer them |
| NV12 colours on plane 42 | 17 | Could confirm the BT.601 limited conversion; a wrong picture would call for refusing NV12 on plane 42 |
| Plane 34 scaling | 2, 22 | Quality only; acceptance is already observed |

Rows no picture can decide (1, 3 to 8, 13 to 16, 18, 19, 21, 23, 24) need
board `TEST_ONLY` runs, the reference manual (not read, SC Q4) or other
STM32MP25 boards.

## Gaps for the planner

- Rows 16 to 19, 21, 23 and 24 have no test. They are "does not claim" rows,
  so a test is needed only if the profile starts to claim them.
- Row 5 rests on one board; SC Q4 found no per-variant table.
- Row 12's test uses a synthetic topology where every plane reports rotate-0
  only. The real board reports more (plane 34 offers all four rotations), and
  no test builds the real masks.
