# WP5: API and ABI stability statement for `advise` and `ce_advise` (draft for the owner)

Date: 2026-11-29. Desk work on the repository at commit `210ce3f`. No board was touched, nothing was built or run for this page, and nothing was posted upstream.

This is a **draft for the owner**. It lists the public surface an upstream consumer would depend on, says what is stable in practice, and offers versioning options. **No stability is promised by this page.** The owner has decided no versioning policy; every "option" below is a proposal. No upstream acceptance is implied either: see [`wp5-proposal.md`](wp5-proposal.md).

Design background: [`advisory-planner-design.md`](advisory-planner-design.md) (§6 items 7 and 12 concern the ABI check and the name).

## Tags

- **read from source (2026-11-29)**: read in the named file of this repository at `210ce3f`.
- **inferred**: a conclusion from tagged rows.
- **host only**: covered by host tests (nothing on a board).
- **not measured**: no document records a figure or a check.

Options and questions carry no tag; they are not facts.

## 1. Where the surface lives

| Item | Fact | Tag |
| --- | --- | --- |
| Rust crate `composition-core` | `no_std`, `#![forbid(unsafe_code)]`; `advise` is `pub mod advise` and its items are re-exported at the crate root ([`lib.rs`](../crates/composition-core/src/lib.rs)) | read from source (2026-11-29) |
| Rust crate `composition-ffi` | `crate-type = ["rlib"]`; the C functions are `#[no_mangle] extern "C"`; the static library for C programs is the separate crate `composition-ffi-staticlib` (`libcomposition_engine.a`) | read from source (2026-11-29) |
| C header | [`crates/composition-ffi/include/composition_engine.h`](../crates/composition-ffi/include/composition_engine.h), "written by hand and must match `crates/composition-ffi/src`" | read from source (2026-11-29) |
| Version | all three crates take `version.workspace = true`, which is `0.1.0`; `publish = false`; `rust-version = "1.83"`; licence `Apache-2.0` ([`Cargo.toml`](../Cargo.toml)) | read from source (2026-11-29) |
| Version constants | the repository has no ABI or API version constant and no `CE_VERSION` macro in the header; the only compatibility check is the size check of §3 | read from source (2026-11-29) |
| Changelog or release tags | none found in the repository checkout (no tags among its refs) | read from source (2026-11-29) |

## 2. Rust surface of `advise`

All items below are public in `composition_core` (re-exported at the root unless noted). Source: [`advise.rs`](../crates/composition-core/src/advise.rs), [`planner.rs`](../crates/composition-core/src/planner.rs), [`types.rs`](../crates/composition-core/src/types.rs), [`caps.rs`](../crates/composition-core/src/caps.rs), [`limits.rs`](../crates/composition-core/src/limits.rs). Tag for the whole section: **read from source (2026-11-29)**.

**Layout facts, for every Rust type in this section:** no `#[repr(...)]` attribute and no `#[non_exhaustive]` attribute exists anywhere in `crates/composition-core/src`. So every Rust type has the default Rust layout (unspecified, may change between compiler versions) and every public enum and struct can be matched or built exhaustively by a consumer. Adding an enum variant or a public field is therefore a source-breaking change for consumers.

### 2.1 Functions

| Item | Signature (as in source) | Notes |
| --- | --- | --- |
| `advise` | `fn advise<L: BufferLookup>(frame: &Frame<'_>, caps: &Capabilities, buffers: &L, options: &AdviseOptions, accept: impl FnMut(&Plan, Option<usize>) -> Verdict) -> Result<Advice, AdviceError>` | generic over the lookup and the callback; stateless; deterministic by its rustdoc |
| `explain_layer` | `fn explain_layer(layer: &Layer, info: &BufferInfo, caps: &Capabilities, output: OutputId, out: &mut [RejectReasons; MAX_PLANES]) -> Result<(), AdviceError>` | `out` length is the constant `MAX_PLANES` |

### 2.2 Types and constants of the advise module

| Item | Kind and shape | Public fields or variants |
| --- | --- | --- |
| `Advice` | struct, `Clone, Copy, Debug, PartialEq, Eq`; private fields | accessors `output`, `layers`, `compose`, `compose_run`, `promoted`, `is_direct`, `candidates`, `backend_checks` |
| `LayerAdvice` | struct, `Default` too | `placement: Placement`, `blocker: Blocker`, `reasons: RejectReasons` |
| `Placement` | enum, default `Hidden` | `Plane(Assignment)`, `Compose`, `Hidden` |
| `Blocker` | enum, default `None` | `None`, `Static`, `Combination`, `Backend`, `Clip`, `Budget` |
| `AdviceError` | enum | `UnknownOutput(OutputId)`, `TooManyLayers{count}`, `UnknownBuffer{layer, buffer}`, `InvalidSource{layer}`, `InvalidDestination{layer}`, `NoComposePlane{reasons}`, `LimitExceeded`, `Aborted` |
| `AdviseOptions` | struct, `Default` | `limits: SearchLimits`, `max_candidates: u32`, `compose: Option<ComposeTarget>` |
| `ComposeTarget` | struct | `format: PixelFormat`, `modifier: Modifier`, `blend: BlendMode` |
| `MAX_CANDIDATES` | `pub const u32`, `1 + MAX_LAYERS*(MAX_LAYERS+1)/2` | derived from `MAX_LAYERS` |
| `COMPOSE_LAYER` | `pub const usize = usize::MAX` | the `layer` of the composition assignment |

### 2.3 Types from other modules that `advise` depends on

| Item | Kind and shape | Source |
| --- | --- | --- |
| `Frame<'a>`, `Layer`, `Rect`, `Size`, `BufferInfo`, `BufferId`, `OutputId`, `PlaneId`, `PixelFormat`, `Modifier`, `Transform`, `BlendMode`, `ALPHA_OPAQUE` | scene model; public fields; newtypes over `u32`/`u64` for ids, format (fourcc) and modifier | `types.rs` |
| `Capabilities`, `PlaneCaps`, `OutputCaps`, `ResourceGroup`, `FormatModifier`, `ScaleLimits`, `Zpos`, `PlaneKind`, `LayerTraits` | capability model, fixed-capacity tables; public fields | `caps.rs` |
| `Plan`, `Assignment`, `Verdict`, `SearchLimits`, `RejectReasons`, `PlanError`, `BufferLookup` | `Assignment` has public fields (`layer`, `plane`, `plane_index`, `zpos`, `source`, `destination`); `Verdict` is `Accept`/`TryNext`/`GiveUp`; `SearchLimits` defaults are `steps = 20_000`, `backend_checks = 32`; `RejectReasons` is a `u32` bit set with 11 named bits, `bits()` exposes the raw value; `BufferLookup` is a one-method trait | `planner.rs` |
| `MAX_OUTPUTS` 4, `MAX_PLANES` 16, `MAX_LAYERS` 16, `MAX_FORMATS` 32, `MAX_BUFFERS` 64, `MAX_RESOURCE_GROUPS` 8 | `pub const usize` in `composition_core::limits` | `limits.rs` |

**Inferred:** the surface is wider than the advise module: a consumer that calls `advise` must build `Capabilities`, `Frame`, `Layer` and `BufferLookup`, so changes to those types are changes to the advise API. The array sizes (`MAX_*`) appear in the types of `explain_layer` and in the C structs (§3), so changing a limit changes both APIs.

## 3. C surface of `ce_advise`

Source: [`composition_engine.h`](../crates/composition-ffi/include/composition_engine.h) and [`lib.rs`](../crates/composition-ffi/src/lib.rs). Tag: **read from source (2026-11-29)**.

### 3.1 Functions

| Function | Role |
| --- | --- |
| `ce_advise(caps, buffers, buffer_count, frame, options, check, ctx, advice, info)` | stateless advice; `check` is an optional callback with the type of `ce_backend_ops.check`; returns `ce_status` |
| `ce_explain_layer(caps, output, layer, buffer, reasons[CE_MAX_PLANES], info)` | per-plane static reasons |
| `ce_abi_check_advise(compose_target, advise_options, layer_advice, advice, buffer_entry)` and macro `CE_ABI_CHECK_ADVISE()` | compares five structure sizes |
| `ce_abi_check(capabilities, layer, frame, event, backend_ops, assignment, engine_size)` and `CE_ABI_CHECK()` | the older size check; it does not cover the advise structures, and its argument list is unchanged by the advise work (advisory-planner-design §6 item 7) |

The rest of the header (`ce_engine_init` and the other `ce_*` engine functions) is not part of what is offered for `advise` and is not listed here.

### 3.2 Structures

The Rust mirror of each is `#[repr(C)]` in `lib.rs`; the header declares the same fields in the same order (compared by reading, not by a tool).

| C type | Fields in order | Tag |
| --- | --- | --- |
| `ce_compose_target` | `uint64_t modifier; uint32_t format; uint8_t blend; uint8_t enabled` | read from source |
| `ce_advise_options` | `uint32_t max_steps; uint32_t max_backend_checks; uint32_t max_candidates; ce_compose_target compose` (a field of 0 selects the default) | read from source |
| `ce_layer_advice` | `ce_assignment assignment; uint32_t reasons; uint8_t placement; uint8_t blocker` | read from source |
| `ce_advice` | `ce_layer_advice layers[CE_MAX_LAYERS]; ce_assignment compose; uint32_t layer_count; uint32_t compose_low; uint32_t compose_high; uint8_t has_compose` | read from source |
| `ce_buffer_entry` | `uint32_t buffer; ce_buffer_info info` | read from source |
| Shared with the engine API: `ce_rect`, `ce_buffer_info`, `ce_layer`, `ce_frame`, `ce_assignment`, `ce_format`, `ce_plane_caps`, `ce_output_caps`, `ce_resource_group`, `ce_capabilities`, `ce_error_info` | as in the header; all are `#[repr(C)]` mirrors in `lib.rs` | read from source |

### 3.3 Constants and enumerations a consumer reads

| Group | Values | Tag |
| --- | --- | --- |
| `ce_status` (`int32_t`) | `CE_OK` 0, `CE_ERR_INVALID_ARGUMENT` -1, the advise-related `CE_ERR_UNKNOWN_OUTPUT` -10 to `CE_ERR_CANNOT_CLIP` -18 and `CE_ERR_NO_COMPOSE_PLANE` -19; engine codes -30 to -39 and -50 to -53 | read from source |
| `placement` (`uint8_t` field, anonymous `enum`) | `CE_PLACE_PLANE` 0, `CE_PLACE_COMPOSE` 1, `CE_PLACE_HIDDEN` 2 | read from source |
| `blocker` (`uint8_t` field, anonymous `enum`) | `CE_BLOCKER_NONE` 0 to `CE_BLOCKER_BUDGET` 5 | read from source |
| `reasons` | `CE_REJECT_*` bits `1u<<0` to `1u<<10`, equal to the bits of Rust `RejectReasons` | read from source |
| Limits | `CE_MAX_OUTPUTS` 4, `CE_MAX_PLANES` 16, `CE_MAX_LAYERS` 16, `CE_MAX_FORMATS` 32, `CE_MAX_BUFFERS` 64, `CE_MAX_RESOURCE_GROUPS` 8; `CE_COMPOSE_LAYER` `0xFFFFFFFFu` | read from source |

Two representation differences between the Rust and the C form, **read from source:** (a) the Rust `COMPOSE_LAYER` is `usize::MAX`, the C `CE_COMPOSE_LAYER` is `u32::MAX`; (b) C enumerations are plain `enum` constants stored in `uint8_t` fields, so an unknown value is representable on the C side and nothing in the header says how a consumer should treat one.

## 4. What is stable in practice, and what is not

"Stable in practice" means: unchanged in the history read, or pinned by a test. It is not a promise.

| Statement | Basis | Tag |
| --- | --- | --- |
| The advise API is new: `ce_advise` arrived in one commit (`a1e3d47`, "ffi: stateless ce_advise with the header, ABI check and tests") and the surface has no release behind it | `git log` of the two files; `0.1.0`, `publish = false`, no tags | read from source (2026-11-29) |
| The structure sizes of `ce_layer_advice` (56 bytes) and `ce_advice` (`16*56 + 48 + 16` bytes) are pinned by a host test; the test uses its own `#[repr(C)]` mirrors of the structures and the library's `ce_abi_check_advise` | [`crates/composition-ffi/tests/advise.rs`](../crates/composition-ffi/tests/advise.rs), `abi_check_advise_accepts_the_mirror_sizes` | read from source (2026-11-29); host only |
| Field offsets are not pinned: the size check compares five sizes only, so two layouts with equal sizes and different field order would pass | `ce_abi_check_advise` body in `lib.rs` | read from source (2026-11-29); inferred for the consequence |
| The header and the FFI crate are kept in step by hand, with no tool that compares them | the header's own comment; no script found for it | read from source (2026-11-29) |
| Determinism: the same input gives the same advice, also under renamed buffer ids | rustdoc of `advise`; test named in advisory-planner-design §6 item 8 | read from source (2026-11-29); host only |
| Behaviour that the rustdoc and design note state but that the owner may still revisit: contiguity model, minimal composed-layer count, lowest run first, `compose: None` plans only the frame as it is, `Blocker::Static` as intersection over planes, a refused frame without target is `Ok` | advisory-planner-design §6 (decisions 1, 3, 13 and "further choices") | read from source (2026-11-29); the design note says the owner has settled none |
| The `RejectReasons` bit values are shared between Rust and C | `planner.rs` and the header | read from source (2026-11-29) |
| Rust layout is unspecified and enums are exhaustive (§2) | grep for `repr(` and `non_exhaustive` in `crates/composition-core/src` returned nothing | read from source (2026-11-29) |
| Capacity limits (`MAX_*`) are compile-time constants baked into struct sizes on both sides | `limits.rs`, header | read from source (2026-11-29) |
| Engine-form advice (`Engine::advise`, `ce_engine_advise`) does not exist; a later stateful form is a possible addition | advisory-planner-design §6 item 6 | read from source (2026-11-29) |
| Behaviour of the C functions on another architecture or compiler than the host: no board and no compositor has called `ce_advise` | advisory-planner-design §7 | read from source (2026-11-29); not measured on hardware |
| Binary compatibility across Rust compiler versions, and across the thumbv7em static builds, for the advise structures | no record | not measured |

**Inferred summary:** the C structures are `#[repr(C)]` with a size check, so they are the better candidate to call stable once the owner decides; the Rust types have no layout or non-exhaustiveness commitments, so any Rust-side promise would be about source compatibility under semver, not layout. Nothing is stable by decision today.

## 5. Where a change would break a consumer

Each row is **inferred** from §2 and §3.

| Change | Rust consumer | C consumer |
| --- | --- | --- |
| Add a `Blocker`, `Placement` or `AdviceError` variant | source break (exhaustive match) | new value in a `uint8_t`; old code may not handle it |
| Add a `RejectReasons` bit | none for the type; new bit in a `u32` | new `CE_REJECT_*` bit in `reasons` |
| Add a field to `AdviseOptions`, `ComposeTarget`, `LayerAdvice`, `Assignment` | source break where the struct is built by literal | size change: `ce_abi_check_advise` fails for an old header, which is its purpose |
| Change a `MAX_*` limit | array types change | `ce_advice`, `ce_capabilities` sizes change |
| Change `SearchLimits::default` (20 000 / 32) or the zero-means-default rule | advice may change for the same input | same |
| Change the search model (for example `k` composition targets, design §6 item 1) | the advice for a given input changes | same, plus possibly new fields |
| Make `advise` stateful (`Engine::advise`) | an addition if the stateless function stays | an addition if `ce_advise` stays |
| Change the `accept` callback type | source break | `check` type is shared with the engine's `ce_backend_ops.check` |

## 6. Versioning options for the owner

None is chosen. Each states what would have to change; all of these are changes outside this page's deliverable (the contract of this item forbids code or header changes and version constants).

### 6.1 Rust crate

- **R1. Stay at `0.x`, no promise.** Document that `0.1.0` is a snapshot. Changes needed: none to code; a sentence in the README or crate docs. Cost: a consumer cannot rely on anything.
- **R2. Semver for `composition-core`, pre-1.0 (`0.y`: breaking change bumps `y`).** Changes needed: a release process and a changelog; tags; decide whether `publish = false` stays (a registry release would need metadata and the owner's decision on the Apache-2.0 vs MIT question in the [licence note](wp5-proposal.md)); add `#[non_exhaustive]` to `Blocker`, `Placement` and `AdviceError` (and possibly the structs a consumer only reads) so that new variants are not breaking; decide which of the §2.3 types are part of the promise.
- **R3. Semver `1.0`.** Everything in R2, plus: freeze the §6 design items of advisory-planner-design, decide the engine-form question (item 6), and show at least one real consumer. Not recommended before the compositor trial has run, because no compositor has called the API (**inferred**; trial plan is a roadmap item).
- **R4. Offer the Rust API only as source (vendored or Git dependency) with no semver promise.** Changes needed: none to code; packaging notes elsewhere.

### 6.2 C ABI

- **C1. Keep the size check only (today).** Changes needed: none. A change that keeps sizes equal is not caught (§4).
- **C2. Add a version macro and function** (for example `CE_ADVISE_ABI_VERSION` plus a function returning the library's value, checked at start-up beside `CE_ABI_CHECK_ADVISE()`). Changes needed: a constant in the header and in `lib.rs`, a function, a test that they match, a rule on when to bump it.
- **C3. Version in the structures** (a `size`/`version` first field in `ce_advise_options`, as some C APIs do, so that new fields can be appended). Changes needed: a new first field, a changed layout (a breaking change at this point, before any consumer exists), and rules for zero-filled tails. This removes the need to bump for appended options but does nothing for `ce_advice`, which the library writes.
- **C4. Symbol versioning or a new function name per incompatible revision** (`ce_advise2`). Changes needed: a decision on how the static library and the Rust rlib are consumed; a static library has no symbol versioning, so this means naming only.
- **C5. A script that compares the header with the FFI crate.** Not an ABI policy; it supports C1 to C4 by making "the two change together" checkable. A separate plan item covers such a script; this page does not.

Combination worth the owner's consideration (**inferred**, not a recommendation to adopt): R2 with `#[non_exhaustive]` on the enums, plus C2, because C2 is additive and the structures are still unreleased. Whether the crate version and the ABI version move together is a further owner choice.

## 7. Questions for the owner

1. Is any part of the surface to be called stable, and if so which (§2.1 only, or §2.3 as well)?
2. Which of R1 to R4 and C1 to C5?
3. Is `Blocker`, `Placement` and `AdviceError` growth expected? If so, `#[non_exhaustive]` and a C rule for unknown values.
4. Do the advisory-planner-design §6 items stay as taken before any promise?
5. Does an upstream project (libliftoff, Weston) set its own rules, such as C-only interfaces or no Rust dependency? Not read for this page; see [`wp5-proposal.md`](wp5-proposal.md).

## 8. What this page does not claim

- It does not promise stability, a release, or upstream acceptance.
- It adds no version constant, header change or code change.
- It records no measurement: ABI behaviour on a board or in a compositor, and binary compatibility across compiler versions, are **not measured**.
