# MAX_FORMATS: keep, raise, or a format-set x modifier-set representation

Written 2026-11-29 (host UTC) as an input to the owner's `MAX_FORMATS`
decision in `composition-core`. It changes no code and recommends no code
change. No board was used. Tags: **observed** (with the recording's date),
**read from source** (with file and line), **inferred** (arithmetic or
reasoning from the first two). Sizes below are inferred from the type
definitions; none was measured with a compiler on the target.

Background: [rk-hvs-caps-finding.md](rk-hvs-caps-finding.md) lists the
options keep / raise / per-profile. This brief adds a third representation
and costs all three with numbers. The host test
`crates/composition-drm/tests/rk3588_format_cap.rs` pins the finding that
listing every RK3588 Cluster pair needs `MAX_FORMATS >= 126`.

## 1. How formats are represented today

- `MAX_FORMATS = 32`, the number of format/modifier pairs per plane; the
  `MAX_PLANES = 16` and `MAX_FORMATS = 32` constants are in
  `crates/composition-core/src/limits.rs:11,15`. read from source
- `PlaneCaps::formats` is `FixedVec<FormatModifier, MAX_FORMATS>`
  (`crates/composition-core/src/caps.rs:84`). `FormatModifier` is
  `{ format: PixelFormat(u32), modifier: Modifier(u64) }`
  (`caps.rs:24-29`, `types.rs:83,143`). `FixedVec` is `{ len: usize,
  items: [T; N] }` (`fixed.rs:12-15`). read from source
- The planner checks a layer with a linear scan: `plane.formats.iter().any(|f|
  f.format == info.format && f.modifier == info.modifier)`, else
  `RejectReasons::FORMAT` (`planner.rs:605-610`). read from source
- The DRM backend parses `IN_FORMATS` into pairs, stable-sorts them so that
  linear comes first, and keeps `take(MAX_FORMATS)`
  (`crates/composition-drm/src/lib.rs:518-535`). Later code cannot restore
  dropped pairs: the profiles run after the cut
  (`crates/composition-drm/src/profile/rk3588.rs:54-57`). read from source
- The C ABI mirrors the array: `ce_format { modifier: u64, format: u32 }`
  and `formats: [ce_format; MAX_FORMATS]` in `ce_plane_caps`
  (`crates/composition-ffi/src/lib.rs:176-188`, converted at `:471`; header
  `crates/composition-ffi/include/composition_engine.h`). read from source
- `advise.rs` does not read `PlaneCaps::formats`; it only reports the
  planner's `FORMAT` reject reason (`advise.rs:642`). read from source

## 2. What the hardware lists

| Plane class | Formats | Modifiers | Pairs | Tag | Source |
|---|---|---|---|---|---|
| RK3588 Cluster (4 planes) | 14 | 9 AFBC, no linear | 126 (full product) | observed 2026-11-28 | [rk3588-vop2-session-2026-11-28.md](rk3588-vop2-session-2026-11-28.md) Q1; also observed 2026-11-27, [rk3588-vop2-formats-source.md](rk3588-vop2-formats-source.md) |
| RK3588 Esmart (4 planes) | 21 | 1 (linear) | 21 | observed 2026-11-28 | same |
| BCM2712 HVS6 (recorded) | 45 | 5 rows | 59 | observed 2026-11-28 (blob) | [vc4-formats-source.md](vc4-formats-source.md) section 5.2 |
| BCM2711 HVS5 (recorded) | 35 | 5 rows | 49 | observed 2026-11-27 (blob) | [vc4-formats-source.md](vc4-formats-source.md) section 5.1 |
| HVS5 / HVS6, pinned source | 39 / 45 | 5 rows | 53 / 49 | read from source (`rpi-6.18.y` 16ae2649) | [vc4-formats-source.md](vc4-formats-source.md) sections 3.1-3.2 |

What the cap of 32 does to them, from the same docs:

- Cluster: 94 of 126 pairs are cut per plane. Linear-first has nothing to
  sort, so the survivors are the blob prefix: the 14 pairs of the first
  AFBC modifier, the 14 of the second, and 4 of the third. observed
  2026-11-28 (order), inferred (the count 94).
- Esmart: intact (21 <= 32). inferred
- vc4: at least 38 linear pairs exist on every generation, so every
  tiled/SAND pair is cut; the losses are 21 (HVS5 pinned), 17 (HVS6
  pinned), 27 (BCM2712 recorded) and 17 (BCM2711 recorded) pairs per plane.
  inferred, from [vc4-formats-source.md](vc4-formats-source.md) section 4.
- The shape matters: every RK Cluster plane lists the **full product** of
  its formats and modifiers (the doc quotes "every one of the 14 formats is
  listed under every one of the 9 modifiers", observed 2026-11-28). The vc4
  lists are close to a product of a long linear row plus short rows for a
  few formats (inferred from the pair counts: 59 = 44 linear + 15 others).
- The kernel's own blob is already a set structure: modifier entries, each
  with a bit mask over the format list (read from source, described in
  [rk3588-vop2-formats-source.md](rk3588-vop2-formats-source.md) Q1 section
  "How the kernel orders IN_FORMATS"). The backend flattens it to pairs
  (inferred from `parse_in_formats` feeding a `Vec` of pairs).

## 3. Option 1: keep 32 and the order rule

- Core change: none. Memory: unchanged.
- The planner can never place an AFBC buffer whose modifier is one of the
  six cut Cluster modifiers (CBR, YTR|SPARSE and so on), nor any
  tiled/SAND buffer on vc4, and reports `FORMAT` for it. inferred
- Whether a producer ever hands out those modifiers is not measured; the
  session doc says all 108 listed AFBC pairs that could be built passed
  `TEST_ONLY` (observed 2026-11-28), which shows the kernel accepts
  pairs the planner never sees.
- A backend-only variant keeps the cap but chooses survivors better (one
  representative modifier per format instead of the blob prefix). It stays
  inside `composition-drm`, but needs the producer's modifier list, which
  the repository does not have. inferred

## 4. Option 2: raise the cap

Size arithmetic (inferred). `FormatModifier` holds a `u32` and a `u64`, so
it is 16 bytes with 8-byte alignment (padding of 4), assuming `u64`
aligns to 8 on `thumbv7em-none-eabihf` as on the host. `FixedVec` adds a
4-byte `usize` length, padded to 8. So one plane's list costs `8 + 16 x N`
bytes:

| `MAX_FORMATS` | Bytes per plane | x 16 planes (today's `MAX_PLANES`) | Covers |
|---|---|---|---|
| 32 (today) | 520 | 8 320 | none of the cut pairs |
| 59 | 952 | 15 232 | every recorded vc4 list (BCM2712 59) |
| 64 | 1 032 | 16 512 | same, with margin |
| 126 | 2 024 | 32 384 | RK3588 Cluster exactly |
| 128 | 2 056 | 32 896 | Cluster, power of two |

- Going from 32 to 126 adds 1 504 bytes per plane, 24 064 bytes over 16
  planes (inferred). The array is inline in a `Copy` type, and
  `Capabilities` holds `MAX_PLANES` of them, so every `Capabilities` value
  on the stack or in a static grows by that amount (inferred).
- The same growth applies to the FFI mirror (`ce_format` is also 16
  bytes, so the C header's array grows alike) (inferred), and to every
  fixture and test that builds a `PlaneCaps`.
- If `MAX_PLANES` were also raised for the 56-60-plane vc4 SoCs (a
  separate decision, see [rk-hvs-caps-finding.md](rk-hvs-caps-finding.md)
  section 4), the product grows again: 60 planes x 2 024 bytes is 121 440
  bytes against 31 200 bytes at 60 planes x 520 (inferred). That is
  beyond what a small Cortex-M budget would likely accept; the actual
  budget is the owner's to state.
- Code change: one constant, `limits.rs:15`, plus the thumbv7em builds,
  the header check and the pinned tests (`rk3588_format_cap.rs`,
  `format_cut_recorded.rs`, `modifier_vc4.rs`, `profile_rk3588.rs`, which
  assert the numbers 32 and 94). Planner scan cost per layer x plane grows
  linearly with N (inferred from `planner.rs:605`).
- The Linux-only part of the benefit is paid by every target, including
  firmware builds that never see these lists. The per-profile variant in
  [rk-hvs-caps-finding.md](rk-hvs-caps-finding.md) option C (a `cfg` or
  feature) avoids that but gives up one-binary-fits-all.

## 5. Option 3: a format set x modifier set per plane

Idea: store what the kernel blob stores, as two small tables instead of a
flat pair list.

```text
formats:   FixedVec<PixelFormat, MAX_PLANE_FORMATS>        4 bytes each
modifiers: FixedVec<ModifierRow, MAX_PLANE_MODIFIERS>      16 bytes each
ModifierRow { modifier: Modifier(u64), formats: u64 }      bit i = formats[i]
```

A pair (f, m) is accepted when `f` is at index `i` in `formats` and the row
for `m` has bit `i` set. This is exact for any list of at most 64 formats
and at most `MAX_PLANE_MODIFIERS` distinct modifiers; it is not a product
approximation, because each row has its own mask. (inferred)

Numbers (inferred; same alignment assumptions as section 4). With 48
formats and 9 modifier rows: `FixedVec<PixelFormat, 48>` is 4 + 192 = 196
bytes; `FixedVec<ModifierRow, 9>` is 8 + 144 = 152 bytes; one plane is 348
bytes, 5 568 over 16 planes. That is smaller than today's 520 bytes per
plane and holds:

| List | Formats needed | Modifier rows needed | Fits (48 / 9) |
|---|---|---|---|
| RK3588 Cluster | 14 | 9 | yes, all 126 pairs |
| RK3588 Esmart | 21 | 1 | yes |
| BCM2712 recorded | 45 | 5 | yes, all 59 pairs |
| BCM2711 recorded / HVS5 pinned | 35 / 39 | 5 | yes |

Fit with the constraints: `no_std`, no heap and no new dependency are met,
because it is two `FixedVec`s and integer masks; `u64` bit tests need no
runtime support on `thumbv7em` (compiled to register pairs, inferred). The
mask limits one plane to 64 distinct formats; a plane with more would need
a second mask word or would truncate (as today, at a different point).
HVS6 at 45 is within it.

What would change (read from source for the locations; the work itself
inferred):

- `crates/composition-core/src/caps.rs`: the `PlaneCaps::formats` field and
  `Capabilities::EMPTY` (`caps.rs:84`, `:130-135`), plus new helpers
  (build from pairs, `accepts(format, modifier)`, iterate pairs).
  `FormatModifier` can stay as the pair type for helpers.
- `crates/composition-core/src/planner.rs:605-610` (the scan becomes a
  lookup) and its test helper (`planner.rs:838`). `advise.rs` is not
  affected by the type; only if its tests build `PlaneCaps` directly.
- `crates/composition-ffi`: `ce_plane_caps`, `ce_format`, the conversion
  at `lib.rs:471` and `include/composition_engine.h` (an ABI change that
  `scripts/check-ffi-header.sh` guards). The C side could keep a flat pair
  array and convert, which keeps the header stable but then keeps the
  `MAX_FORMATS` cap at the ABI edge (inferred).
- `crates/composition-drm/src/lib.rs:518-535` and `parse_in_formats`: fill
  the tables straight from the blob instead of flatten-sort-cut; the
  "linear first" rule disappears or becomes "linear row first".
  `profile/rk3588.rs:107` and `profile/vc4.rs:112-120` (the HVS6 modifier
  filter becomes "clear a row" instead of a `FixedVec` rebuild);
  `profile.rs:283` and `:418`.
- Tests that pin pair counts: `rk3588_format_cap.rs`,
  `format_cut_recorded.rs`, `modifier_vc4.rs`, `profile_rk3588.rs`, and
  `tests/common/recorded.rs`.
- Every consumer of `PlaneCaps` (`composition-fake`, fixtures) that builds
  lists with `formats.push(FormatModifier::..)` needs the builder helper.

Costs that remain: a bigger change than a constant (a public type change
in `composition-core`, an FFI ABI change and a new overflow rule for
formats and for modifier rows); the vc4 profile claim "HVS6 filter is a
no-op under the cut" would stop being true and need its tests rewritten
(inferred from [vc4-formats-source.md](vc4-formats-source.md) finding 2).
A bitmask-only variant (no format table, a global format list indexed by
bit) would be smaller still but needs a core-wide format registry and is
not a good fit for open-ended FourCC codes (inferred).

## 6. Side by side

| | 1. Keep 32 | 2. Raise to 126-128 | 3. Format x modifier tables |
|---|---|---|---|
| Per plane (bytes) | 520 | 2 024-2 056 | 348 (48 formats, 9 rows) |
| 16 planes (bytes) | 8 320 | 32 384-32 896 | 5 568 |
| Cluster 126 pairs visible | no (32) | yes | yes |
| vc4 59 pairs visible | no (32) | yes if >= 59 | yes |
| Core API change | none | none (constant) | `PlaneCaps`, planner, FFI ABI |
| Backend change | none | none | fill, profiles, tests |
| New dependency / heap | none | none | none |

All numbers in the table are inferred from section 4 and 5.

## 7. Questions the owner must answer

1. Is a hidden AFBC modifier on a Cluster plane or a hidden tiled/SAND pair
   on vc4 a defect or a scope limit? The repository has no producer list
   of modifiers to say whether they are used.
2. What is the RAM budget for `Capabilities` on the Cortex-M and R5F
   targets? Section 4 puts raising to 126 at about 24 KiB more over 16
   planes; section 5 is smaller than today.
3. Is a public type change in `composition-core` (and an FFI ABI change)
   acceptable, or must the C header stay as it is?
4. If a table representation is wanted: how many formats (48?) and
   modifier rows (9?) per plane, and is a 64-format mask enough?
5. Should the cap decision be taken together with `MAX_PLANES`, since the
   vc4 boards reach 56-60 planes and the two products multiply?
6. Is "linear first" still a rule the core wants, or is it only a
   workaround for the cut?

Sources: [rk-hvs-caps-finding.md](rk-hvs-caps-finding.md),
[rk3588-vop2-formats-source.md](rk3588-vop2-formats-source.md),
[rk3588-vop2-session-2026-11-28.md](rk3588-vop2-session-2026-11-28.md),
[vc4-formats-source.md](vc4-formats-source.md),
[vc4-hvs-format-source.md](vc4-hvs-format-source.md).
