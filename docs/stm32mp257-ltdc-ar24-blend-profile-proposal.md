# STM32MP257 LTDC: does the kernel's AR24 blending match the coverage-only profile? Proposal

Date of reading: 2026-12-21. Host-only source study; **no board was used, nothing was measured, no crate or test was changed.** Every row is tagged **read from source** (stated by the code read), **observed** (with its date, taken from an existing page, not repeated here) or **inferred** (a conclusion). Context pages (read-only): [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md), [`stm32mp257-profile-evidence.md`](stm32mp257-profile-evidence.md), [`stm32mp257-ltdc-formats-source.md`](stm32mp257-ltdc-formats-source.md), and the WP5 trial page of 2026-12-20.

**Status: a proposal. The changes in section 5 are to be made after plan #475's stm-board work lands**, so that they do not collide with that plan's edits to the profile, its tests and the trial pages.

## 1. Verdict

**Match.** The kernel's AR24 blending is straight (non-premultiplied) alpha, which is what `BlendMode::Coverage` in `DriverProfile::Stm32mp257Ltdc` / `Stm32Ltdc` claims. Premultiplied cannot be claimed, and "both" cannot be claimed, because the driver programs one fixed factor pair for every alpha format and offers no property to change it. The refusal that `advise` gives for AR24 scenes is therefore a correct refusal of **premultiplied** AR24 layers; AR24 layers marked `coverage` are accepted. The scenes that were refused were written as `blend=premul` (inferred; see section 4).

## 2. Evidence from `ltdc.c`

Sources read, fetched 2026-12-21 from the public trees: ST `linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (2943 lines; "ST" below, the tree the other pages pin), and mainline `v6.6` (2103 lines) and `v6.18` (2113 lines) of `drivers/gpu/drm/stm/ltdc.c`. The ST line numbers are the ones in the existing pages; they were re-checked against the file.

| # | Fact | ST 548f960c | mainline v6.6 | mainline v6.18 | Tag |
| --- | --- | --- | --- | --- | --- |
| 1 | Factor constants: `BF1_PAXCA 0x600` (pixel alpha x constant alpha), `BF1_CA 0x400` (constant alpha), `BF2_1PAXCA 0x007` (1 - pixel alpha x constant alpha), `BF2_1CA 0x005` (1 - constant alpha) | `ltdc.c:260-263` | `233-236` | `238-241` | read from source |
| 2 | Per plane update the driver writes `BF1_PAXCA \| BF2_1PAXCA` by default and `BF1_CA \| BF2_1CA` when `!fb->format->has_alpha`. AR24 (`DRM_FORMAT_ARGB8888`) has an alpha channel, so it gets the pixel-alpha pair | `1825-1828` | `1331-1333` | `1335-1337` | read from source (the code); inferred (that `has_alpha` is true for AR24, from the DRM format table, which was not opened) |
| 3 | The only override is `non_alpha_only_l1` (force `PAXCA` on non-primary planes). It is `true` only for hardware 1.x, `false` for 2.01.01 and 4.x, so it does not touch the MP257 | `1831-1833`, `2494`, `2521`, `2540`, `2561` | `1336-1338`, `1837`, `1857`, `1875` | `1340-1342`, `1825`, `1844`, `1863` | read from source |
| 4 | The constant alpha is the plane `alpha` property shifted to 8 bits (`alpha >> 8`) and written to `LTDC_L1CACR` | `1819-1820` | `1328` | `1332` | read from source |
| 5 | `ltdc_plane_create` creates the `alpha` property (`drm_plane_create_alpha_property`) and nothing for `pixel blend mode`. `grep -n -E 'blend_mode\|pixel_blend\|premul'` finds no match in any of the three files (the `BF*` constants are the only blend text) | `2228` | `1639` | `1642` | read from source |
| 6 | The DRM core text for `pixel blend mode` (`drm_blend.c`, mainline v6.6, lines `142-` and `551-565`) says "Coverage" is the equation that assumes colours not premultiplied and multiplies them by alpha while blending; "Pre-multiplied" assumes they already are. Without the property userspace is to assume premultiplied | `drm_blend.c:142-155`, `551-565` | same | not read | read from source (v6.6 core); inferred for the ST tree |
| 7 | Formula. `BF1` weighs the layer colour by pixel alpha x constant alpha and `BF2` weighs what lies below by one minus that, so `out = Cs x (Ap x CA) + Cd x (1 - Ap x CA)`. That is DRM "Coverage". A premultiplied buffer would be multiplied by alpha a second time (darkened). The driver source has the constant names but no formula; the hardware's reference manual was not read | `260-263`, `1825-1828` | | | inferred |
| 8 | The same hardware reading was measured: the output CRC on plane 42 (AR24) matched colour x pixel alpha x plane alpha over the plane below in all four cases that tell the modes apart | recorded in `stm32mp257-ltdc-session-2026-11-28.md`, Q2, and in the `profile.rs` doc comment | | | observed 2026-11-27 (existing record, not repeated) |
| 9 | The three source files agree on 1-5: ST, mainline 6.6 and mainline 6.18 program the same factors under the same conditions and none creates the property. So the answer does not depend on which of them a board runs | rows 1-5 | | | read from source |
| 10 | Planes 34 and 49 program the factors through the same code at their own register offset; the factor choice has no layer-index condition except the `non_alpha_only_l1` quirk of row 3. That they blend like plane 42 is therefore inferred; only plane 42 was measured | `1825-1842` | | | inferred |

What this means for each claim the profile could make:

| Claim | Supported? | Why | Tag |
| --- | --- | --- | --- |
| `Coverage` on AR24 (alpha formats) | yes | rows 2, 7, 8 | read from source + observed 2026-11-27 (plane 42) |
| `Premultiplied` on AR24 | **no** | factors are fixed straight (row 7); a premultiplied AR24 layer renders too dark. KMS reports it only because the property is absent (row 5, row 6) | inferred; observed 2026-11-27 for the straight reading |
| Both `Coverage` and `Premultiplied` | **no** | no property and one fixed factor pair; the driver cannot switch per commit (rows 2, 5) | read from source |
| `Opaque` ("ignore pixel alpha") on an alpha format such as AR24 | **no** | AR24 always takes `PAXCA` (row 2); the pixel alpha cannot be ignored. The planner already treats `Opaque` as free only on formats that are known opaque (`crates/composition-core/src/planner.rs:642-646`), so `Opaque` + AR24 is refused today and stays refused | read from source (both) |
| `Opaque` / any mode on XR24 (no alpha channel) | free | `CA`/`1-CA` pair, pixel alpha is not used (row 2); the planner's `blend_free` rule at `planner.rs:643-646` already places such a layer without a blend claim (pinned by `opaque_layer_on_alpha_less_format_is_placed`) | read from source |

## 3. What the repository does today

| Item | Where | Tag |
| --- | --- | --- |
| The profile sets `blend_modes = BlendMode::Coverage.mask()` on every non-cursor plane, replacing KMS's `premultiplied` | `crates/composition-drm/src/profile.rs:195-203` (doc comment `:113-123`) | read from source (repository) |
| The claim is pinned: every plane claims coverage only (`every_plane_claims_coverage_only`), a layer whose mode is not claimed is refused with `RejectReasons::BLEND` (`unclaimed_blend_mode_is_refused_with_blend`) | `crates/composition-drm/tests/stm32_ltdc_blend_claims.rs` | read from source (repository) |
| `advise` refuses a Premultiplied layer on these planes, because `plane.blend_modes & layer.blend.mask() == 0` sets `BLEND` | `crates/composition-core/src/planner.rs:644-646` | read from source (repository) |

The profile code, its comment and its tests agree with section 2: no contradiction. The only inconsistency in the repository is in prose: the `stm32_ltdc_blend_claims.rs` header and the "Not claimed" section of the blend-source page speak of a "source contradiction" and of a profile that "expects premultiplied". The page's own 2026-11-30 correction already says the profile claims `Coverage`; it is a documentation leftover, not a behaviour difference (inferred).

## 4. Why AR24 scenes were refused: the scenes, not the profile

The WP5 trial's frame files used `profile generic` with `blend=premul` for the AR24 views (scenes c, d: "the kernel accepted premultiplied AR24 on plane 42"; page lines 111 and 286). Two readings follow, both inferred:

- With `profile generic` the planner uses the KMS value (`premultiplied`), so it accepts. The kernel's `TEST_ONLY` accepted too. That acceptance says nothing about the blend: the kernel has no blend property to check, and the `ltdc_plane_atomic_check` has no blend test (`stm32mp257-ltdc-blend-source.md` section 4, `ltdc.c:1566-1605`). Acceptance by `TEST_ONLY` is not evidence that the blend is premultiplied.
- With `Stm32Ltdc` the same frame is refused with `BLEND`, which is the right answer: a premultiplied AR24 buffer scanned out on LTDC is darkened twice (row 7). The scene should be re-written as `blend=coverage` (a straight-alpha buffer), not the profile changed. This was **not tested** on a board with `Stm32Ltdc`; the WP5 page says so too.

So "advise refuses AR24 scenes" is true only for premultiplied AR24 scenes; whether a client such as Weston hands over straight or premultiplied pixels is a property of the client's buffer (Wayland's `wl_shm` ARGB8888 is premultiplied), so such client buffers are in fact **not** suitable for LTDC direct scanout without conversion (inferred from the Wayland protocol's definition, not read here). A compositor's `advise` correctly leaves them to the renderer.

## 5. Proposed change (to be made after plan #475's stm-board work lands)

Do not edit before that; this page changes nothing.

1. **Profile: keep `BlendMode::Coverage` unchanged on every non-cursor plane** (`profile.rs:195-203`). Do not add `Premultiplied`. Reasons: section 2, rows 2, 7, 9.
2. **Profile doc comment** (`profile.rs:113-123`): replace the "source" pointer by the three-file agreement of row 9, and add one sentence: AR24 and other alpha formats cannot ignore pixel alpha, so `Opaque` on them stays refused; formats without alpha need no claim (`planner.rs:643`). The statement that planes 34 and 49 are inferred stays (row 10).
3. **Tests, in `crates/composition-drm/tests/stm32_ltdc_blend_claims.rs`** (host only, no board):
   - `ar24_coverage_is_placed_on_every_plane`: with `DriverProfile::Stm32Ltdc` applied, an `ARGB8888` layer with `BlendMode::Coverage` is placed (on each plane in turn, by forbidding the others, or by the same helper the file uses).
   - `ar24_premultiplied_is_refused_with_blend`: the same with `Premultiplied`, expecting `NoPlane` with `RejectReasons::BLEND` only.
   - `ar24_opaque_is_refused_with_blend`: `Opaque` on `ARGB8888` is refused (alpha cannot be ignored); `opaque_layer_on_alpha_less_format_is_placed` already covers XR24.
   - Update the header comment of the file: the "source contradiction" paragraph becomes "no contradiction; see `stm32mp257-ltdc-ar24-blend-profile-proposal.md`".
   Check first which of these three already hold (`unclaimed_blend_mode_is_refused_with_blend` may already cover the second); add only what is missing.
4. **Scenes**: re-write the WP5 AR24 frame files (scenes c, d) as `blend=coverage` with a straight-alpha buffer when they are next run with `profile stm32-ltdc`, and report TEST_ONLY and the engine's answer together. This is a board action for the stm-board work, **not measured here**.
5. **Open, board only**: planes 34 and 49 were never measured for blending (row 10). One CRC or KVM pair per plane would turn that claim from inferred into observed.

## Not claimed

- No pixel colour, CRC, property dump or register was observed for this page; rows tagged observed repeat earlier records and name them.
- The hardware reference manual was not read: the blend formula (row 7) comes from constant names and the earlier measurement, not from a stated equation.
- The DRM format table (that AR24 has `has_alpha`) and the v6.18 `drm_blend.c` were not opened.
- Nothing in this page edits `profile.rs`, a test, a `wp5-*` file, or `docs/open-issues.md`.
