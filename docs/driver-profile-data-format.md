# DriverProfile: a data format for offering the capability data

Design note, written 2026-11-29 from the tree at commit `42d8ba8`. It contains no code and decides nothing. It answers the format question that [`wp5-09-profile-options.md`](wp5-09-profile-options.md) (option B, "offer as data", needs "a data format decided by the owner") leaves open. Nothing here says any upstream project wants this data (not established), and no acceptance is promised.

Tags: **read from source** (a file and line in this tree, 2026-11-29, not run), **inferred** (concluded, neither seen nor stated), **not measured**. Every advantage named below is **not measured**.

## 1. What a `DriverProfile` carries today

`DriverProfile` is a plain enum of six variants (read from source, `crates/composition-drm/src/profile.rs:21`): `Generic` (`:24`), `Imx95Dpu` (`:80`), `Stm32Ltdc` (`:134`), `Rk3588Vop2` (`:139`), `Vc4Hvs5` (`:143`), `Vc4Hvs6` (`:148`). It derives `Default` (`Generic`) and `Copy`. It holds no data of its own: the numbers live in the body of `DriverProfile::apply(self, &mut Capabilities)` (`profile.rs:155`) and in `profile/rk3588.rs` and `profile/vc4.rs` (read from source, 2026-11-29). So a profile is a function over a `Capabilities` value, and the "data" is whatever that function writes.

### 1.1 Fields a profile can write

Only these fields of `Capabilities` (`crates/composition-core/src/caps.rs:200`) are written by any `apply` arm (read from source, 2026-11-29):

| Field written | Type, where defined | Written by |
| --- | --- | --- |
| `PlaneCaps::scaling` | `Option<ScaleLimits>`, `caps.rs:107`; `ScaleLimits { max_upscale, max_downscale }` as 16.16 factors, `caps.rs:55-60` | Imx95Dpu (`profile.rs:163`), Stm32Ltdc (`:197`, `:203`), Rk3588 (`rk3588.rs:135`), Vc4 (`vc4.rs:123`) |
| `PlaneCaps::max_source` | `Option<Size>`, `caps.rs:109` | Imx95Dpu (`profile.rs:167`), Rk3588 (`rk3588.rs:136`), Vc4 (`vc4.rs:127`) |
| `PlaneCaps::blend_modes` | `u8` mask, `caps.rs:113` | Stm32Ltdc only (`profile.rs:194`, `BlendMode::Coverage.mask()`) |
| `PlaneCaps::formats` | `FixedVec<FormatModifier, MAX_FORMATS>`, `caps.rs:105` (`MAX_FORMATS` is 32, `limits.rs:15`) | Vc4Hvs6 only: removes T-tiled and SAND64 pairs (`vc4.rs:113-121`) |
| `Capabilities::resource_groups` | `FixedVec<ResourceGroup, MAX_RESOURCE_GROUPS>`, `caps.rs:204` (`MAX_RESOURCE_GROUPS` is 8, `limits.rs:19`) | Imx95Dpu (`profile.rs:170-186`), Rk3588 (`rk3588.rs:141-148`), Vc4 (`vc4.rs:135-148`) |

`ResourceGroup` is `{ consumers: LayerTraits, planes: u32 mask over Capabilities::planes, capacity: u8 }` (`caps.rs:136-146`); `LayerTraits` is a `u8` of `ANY`, `SCALED_H`, `SCALED_V`, `YUV` (`caps.rs:112-121`).

Never written by any profile (read from source, 2026-11-29): `id`, `kind`, `outputs`, `plane_alpha`, `transforms`, `zpos`, `full_output_only`, the outputs list and `replace_pending`. Those come from KMS discovery.

### 1.2 Values per profile

| Profile | Scaling (up / down, per plane) | `max_source` | Groups (consumers: capacity, over all planes) | Other |
| --- | --- | --- | --- | --- |
| `Generic` | none | none | none | nothing added (`profile.rs:157`) |
| `Imx95Dpu` | 2048x / 1x, every non-cursor plane (`:163-166`) | 8192x8192, non-cursor (`:167`) | `ANY`:6, `SCALED`+`YUV`:4, `SCALED_H`:1, `SCALED_V`:1 (`:170-174`) | none |
| `Stm32Ltdc` | 1080x / 1x, primary and first overlay only (`:197-206`) | none | none | `blend_modes` = `Coverage` on non-cursor planes (`:194`) |
| `Rk3588Vop2` | 8x / 8x, every plane (`rk3588.rs:119-122`) | 4096x4320 (`rk3588.rs:123`) | `ANY`:4 (`LAYERS_PER_PORT`, `rk3588.rs:94`) | plane class (Cluster or Esmart) is derived from an ARM-vendor modifier in `formats` (`rk3588.rs:105-114`), though both classes get the same limits (`:125-126`) |
| `Vc4Hvs5` | 32x / 2x, non-cursor | 8191x7680 (`vc4.rs:108`) | `SCALED_V`+`YUV`:8 (`vc4.rs:134`) | none |
| `Vc4Hvs6` | 32x / 2x, non-cursor | 8192x8192 (`vc4.rs:109`) | `SCALED_V`+`YUV`:4, `ANY`:16 (`vc4.rs:135`) | drops T-tiled and SAND64 `(format, modifier)` pairs |

Evidence basis of each value (seen on a board with a date, read from a driver source, or inferred) is in the doc comments of each variant and in [`wp5-09-profile-options.md`](wp5-09-profile-options.md) section 2; this note does not repeat or re-verify it.

### 1.3 What the Rust form does that plain data does not say (read from source, 2026-11-29)

1. **Selection is by the caller**, through `DrmOptions::profile` (`profile.rs` module doc, line 10); there is no match on driver name.
2. **Plane targeting is by rule, not by id.** Stm32Ltdc picks "the primary and the first overlay in plane order" (`profile.rs:187-206`); Rk3588 classifies a plane by its modifiers (`rk3588.rs:105-114`); non-cursor is a `PlaneKind` test (`profile.rs:161`).
3. **Group membership is "all planes"**, computed as a bit mask from the live plane count (`profile.rs:157`, `rk3588.rs:139`, `vc4.rs:131`), not a fixed mask.
4. **Idempotence**: groups are pushed only if not already present (`profile.rs:179-183`).
5. **Tag text lives in the doc comments**, not in a field: the evidence tag of a value is prose.
6. **Preconditions are prose**: kernel version, SoC revision (for example the i.MX95 vertical scaler exists only on revision 2.0, `profile.rs:48-53` in the doc comment).
7. **Fixed capacity**: `FixedVec` caps (32 formats, 8 groups, 16 planes, `limits.rs:11-19`) so the core stays `no_std` without allocation.

### 1.4 Recorded test data (read from source, 2026-11-29)

`crates/composition-drm/tests/data/` holds `bcm2711/`, `bcm2712/` and `rk3588/` only. There is no i.MX95 or STM32 directory. The files are raw dumps (`props-*.txt`, `probe-raw-*.txt`, `scale-probe-*.txt`, `sweep-*.txt`, `verify-profile-check-*.txt`, debugfs captures) with a comment header and a per-directory `README.md`; tests copy values into test sources with a file and date comment (`bcm2711/README.md`). So the recorded evidence is free text and tool output, not a structured profile; any neutral form would be written by hand from the Rust and the doc comments (inferred).

## 2. Three neutral forms

All three carry the same logical content. Common fields (inferred, from 1.1): a profile name; the conditions it holds under (kernel, SoC revision, driver); per plane-selector `scaling_up`, `scaling_down` (16.16 or decimal), `max_source_w`, `max_source_h`, optional `blend_modes`, optional removed `(format, modifier)` pairs; and a list of groups `{consumers, planes, capacity}`; plus a per-value evidence tag and date.

### Form 1: a plain C struct table

Sketch (prose, no code): a header with one `const` struct per profile and a fixed array of groups, using the same 16.16 and bit-mask conventions as `ce_capabilities` in the existing C header (`crates/composition-ffi/include/composition_engine.h`).

- **Needs:** a C struct definition for the profile (scaling, max source, blend mask, groups, a selector enum such as "non-cursor", "primary", "first overlay", "by modifier vendor"); a rule for how a consumer applies it to its own plane list; a place for the evidence tag (comment only, or a string field); a generator or hand copy from the Rust (inferred; not built). Its struct layout would be the C ABI of this project's engine, which `ce_abi_check` pins (`composition_engine.h`, read from source 2026-11-29 via `docs/advisory-planner-design.md` §6 item 7).
- **Loses against the Rust form:** the apply logic (rules 2 to 4 of 1.3 become consumer code or extra selector fields); the compile-checked link to `PlaneCaps`/`ResourceGroup` types; the unit tests in `profile.rs`; machine-readable tags and dates (comments only unless fields are added); the ability to change a table without recompiling is not gained.
- **Possible advantage, not measured:** no parsing and no runtime dependency for a C consumer; it would match how C code in libliftoff and Weston is usually written (inferred; their conventions were not read for this note).

### Form 2: a JSON or TOML file

Sketch: one file per driver, for example a list of `[[plane_rule]]` entries (selector, scaling, max source, blend mask) and `[[resource_group]]` entries (consumers as names such as `any`, `scaled_h`, `yuv`; planes as `all` or an index list; capacity), with `tag` and `date` strings per value and a `[conditions]` section (kernel, revision).

- **Needs:** a schema (names and units, 16.16 versus decimal factors, selector vocabulary); a parser in the consumer (a C consumer would need a JSON/TOML library, or the data would be compiled into a table; neither was assessed); a loader and a validator; a way to select a file (by caller, by driver name, by device tree compatible; the Rust form uses the caller only, 1.3 item 1); a conversion check that the file and the Rust `apply` agree (a test, not written).
- **Loses against the Rust form:** type checking at build time (a typo is a runtime error); the `FixedVec` capacity guarantee (the file can list more than 32 formats or 8 groups unless the loader enforces it); `apply` idempotence unless re-implemented; the "no allocation, `no_std`" property of the core if parsing is added there (so parsing would stay outside `composition-core`, inferred).
- **Possible advantage, not measured:** tags, dates and conditions become fields that a reviewer or tool can read; the data could be updated by someone without a Rust toolchain; the file could be shared by consumers in different languages.

### Form 3: a libliftoff-side quirk table

Sketch: a per-driver table inside libliftoff's own source, keyed by DRM driver name and, where needed, a device property, that the allocator may consult to skip test commits it expects to fail. [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md) and [`libliftoff-crosscheck.md`](libliftoff-crosscheck.md) are the sources for libliftoff's current model (it learns limits only through test commits, read from source 2026-11-28 in the brief); this note did not read libliftoff's source again.

- **Needs:** a libliftoff API or internal hook that takes per-plane scaling limits and shared-unit budgets, which libliftoff does not model today (read from source 2026-11-28 per [`wp5-09-profile-options.md`](wp5-09-profile-options.md) section 4, option C); agreement of libliftoff's maintainers that a per-driver table belongs there (not asked, not known); C patches that fit its style; selection by driver name, which the Rust form avoids because the name does not tell vc4 HVS5 from HVS6 (`wp5-09-profile-options.md` section 2); the data of Form 1 or 2 as its content (so Form 3 includes one of them, inferred).
- **Loses against the Rust form:** the planner itself: libliftoff would hold facts but not the explanation of a refusal, the advisory search or the typed `Blocker` (`composition_core::advise`, `docs/advisory-planner-design.md`); the group semantics (units taken by layer traits) would need new allocator code; tests would be libliftoff's own.
- **Possible advantage, not measured:** fewer failing test commits during allocation on a driver with a table (inferred; no commit-count or timing comparison exists, see [`libliftoff-crosscheck.md`](libliftoff-crosscheck.md)); the data would sit where the consumer already is, with no second file to ship.

## 3. Mapping to the owner decisions of `wp5-09-profile-options.md`

That brief's owner items (its section 5, last paragraph; read from source, 2026-11-29): (a) A alone or A plus B; (b) if B, the data format, the licence and who maintains it; (c) whether to ask libliftoff's maintainers anything about C. Its section 6 adds missing evidence: the `profile_check` run on the i.MX95 is not run, and whether anyone would use the data is not known.

| Owner decision | Form 1 (C table) | Form 2 (JSON/TOML) | Form 3 (libliftoff table) |
| --- | --- | --- | --- |
| (a) A alone, or A plus B | Is a B form. Choosing it means choosing A plus B | Is a B form | Is option C, which includes B's data (`wp5-09-profile-options.md` section 4); not a separate way to stay with A |
| (b) data format | This is the answer "C struct" | This is the answer "file", plus a schema | Format is whatever libliftoff would accept; the owner does not choose it alone |
| (b) licence | The table is derived from this project's Apache-2.0 data (`NOTICE`, line 4); offering it under another licence is the Apache-2.0 vs MIT item, not decided here | Same; a data file may also need its own licence statement | libliftoff's licence applies to the patch (MIT per the brief's `libliftoff-crosscheck.md` reading; the licence read at a pinned tag is a separate item); the owner must decide whether the data may be relicensed |
| (b) maintainer | A person with the board for each driver; the table duplicates the Rust, so both must change together (inferred) | Same, with a conformance test | libliftoff's maintainers would own the table after merge; unknown whether they would |
| (c) ask libliftoff's maintainers | Not needed to publish the table in this project; needed only to put it anywhere else | Same | Required before any work; outward-facing, the owner's to do |
| Missing evidence (sections 6 of the brief) | Values stay tagged read from source until the `profile_check` run on the i.MX95 | Same | Same, and a benefit measurement is also missing |

Cross-form caveat (inferred): none of the forms removes the kernel and revision conditions of 1.3 item 6; they must be carried as data (Form 2), comments (Form 1) or not at all (Form 3).

## 4. What this note does not claim

- It does not say which form is better; every advantage listed is not measured, and no benefit over `TEST_ONLY` alone or over libliftoff's test commits has been measured.
- It does not say any upstream project has a place for, or interest in, this data.
- It did not re-read libliftoff, Weston or the kernel; those statements are carried from the cited docs.
- It does not change any file under `crates/` and does not edit `wp5-09-profile-options.md` or `wp5-proposal.md`.

Owner decides.
