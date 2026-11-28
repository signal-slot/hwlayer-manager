# Release notes DRAFT: composition-core, composition-ffi, composition-ffi-staticlib 0.1.0

Date: 2026-11-29. Desk work from the tree at commit `8281901`; nothing was built, run or measured for this page.

**This is a draft. No release has been made.** No tag exists, nothing was published to crates.io or anywhere else, and `publish = false` is still set for every crate (`Cargo.toml` `[workspace.package]`, read from source 2026-11-29). The text is what the notes could say if the owner decides to tag a first release for upstream consumers (SoW §8 WP5). It promises no upstream acceptance. Version `0.1.0` is the workspace's current version (read from source 2026-11-29), not a decision.

Tags: **read from source (date)**, **inferred**, **host only** (run on a development host, not hardware), **not measured**. This page adds no observation.

## 1. What the release would contain

| Crate | What it is | Basis |
| --- | --- | --- |
| `composition-core` | `no_std`, allocation-free data model, plane planner and presentation state machine; contains `advise` | read from source (2026-11-29): `crates/composition-core/Cargo.toml`, `src/lib.rs` (`#![no_std]`) |
| `composition-ffi` | C ABI over the core; an rlib only, with `include/composition_engine.h` | read from source (2026-11-29): `crates/composition-ffi/Cargo.toml` |
| `composition-ffi-staticlib` | `libcomposition_engine.a` for C programs; features `std` (default) and `panic-handler` | read from source (2026-11-29): `crates/composition-ffi-staticlib/Cargo.toml` |

`composition-core` has no Cargo dependencies (read from source 2026-11-29: its `Cargo.toml` has no `[dependencies]`).

## 2. What `advise` and `ce_advise` do

Read from source (2026-11-29): [`advisory-planner-design.md`](advisory-planner-design.md) and the status line at its top.

- `composition_core::advise` (`crates/composition-core/src/advise.rs`) is the stateless advisory form of the planner. Given the caller's `&Capabilities`, a frame, a `BufferLookup` over the caller's own buffer table, and optionally a composition target, it says which layers can sit on hardware planes and which must be composed by the caller. Unlike `plan`, it does not fail when the frame does not fit: it names the layers to compose and the reason (`Blocker`). Related items: `explain_layer`, `Advice`, `Blocker`, `AdviceError`, `AdviseOptions`.
- An optional `accept` closure (Rust) or `check` callback (C) is called for each candidate assignment, so a caller can run its own TEST_ONLY commit. The engine never commits.
- `ce_advise` is the C form (`crates/composition-ffi/src/lib.rs`, `include/composition_engine.h`), with `ce_explain_layer` and `ce_abi_check_advise` (`CE_ABI_CHECK_ADVISE()`), which checks struct sizes at start-up and leaves `ce_abi_check` and `CE_ENGINE_SIZE` unchanged.
- Choices taken by the implementation, which the owner may revisit (design §6): advise only, no software compositor; one contiguous composition buffer; minimal composed-layer count with ties to the lowest stacking run; deterministic advice; whole-call errors for `UnknownBuffer`, `InvalidSource`, `InvalidDestination`, `UnknownOutput` and `TooManyLayers`.
- What it does not do: it does not own composition, does not convert `Advice` into a `Plan`, and has no engine (stateful) form.

## 3. DriverProfile data

- `DriverProfile` is **not** part of the three crates above. It lives in `composition-drm` (`crates/composition-drm/src/profile.rs`), which is not in the release set (read from source 2026-11-29). `composition-core` takes a `Capabilities` value; the profile data is how this project fills extra constraints into it for a driver. Whether the data is offered at all is open (WP5-09, [`wp5-09-profile-options.md`](wp5-09-profile-options.md)).
- Variants in the tree (read from source 2026-11-29): `Generic` (only what KMS reports), `Imx95Dpu`, `Stm32Ltdc`, `Rk3588Vop2`, `Vc4Hvs5`, `Vc4Hvs6`.
- Only `Imx95Dpu`'s doc comment was read for this page: it says it was checked on 2026-11-28 against a Verdin iMX95 and the kernel source, and that its resource groups are not visible through KMS (from driver source, not observed). The evidence for the other variants is in their own docs and is not restated here; a release note would have to carry each variant's evidence tag, which this draft does not do.
- A profile may allow a frame the kernel refuses; TEST_ONLY has the last word (doc comment of `Imx95Dpu`, read from source 2026-11-29).

## 4. Supported targets

Read from source (2026-11-29): `Cargo.toml`, `.github/workflows/ci.yml`.

| Target | What CI builds | Basis |
| --- | --- | --- |
| host (stable Rust) | `cargo clippy --locked --workspace --all-targets -- -D warnings` and the workspace tests | `ci.yml` |
| `thumbv7em-none-eabihf` | `cargo build --locked -p composition-core --target thumbv7em-none-eabihf`; `cargo build --locked -p composition-ffi-staticlib --no-default-features --features panic-handler --target thumbv7em-none-eabihf --release` | `ci.yml` |
| MSRV | `rust-version = "1.83"`; a CI job installs 1.83.0 with the thumbv7em target and builds both of the above | `Cargo.toml`, `ci.yml` |

The workflow also installs `armv7r-none-eabihf` and an aarch64 musl target for other jobs; those are not claims about the offered crates. Whether CI is green on a given commit was not checked for this page (not measured). No board result is claimed for the offered code: its tests are host only.

## 5. Licence

The repository is Apache-2.0 (`LICENSE`; `license = "Apache-2.0"` in `Cargo.toml`, read from source 2026-11-29). Both upstream targets are MIT (libliftoff; Weston), as recorded in [`wp5-licence-options.md`](wp5-licence-options.md) §2.2 from source on 2026-11-28.

**Apache-2.0 versus MIT (or a dual licence) is still an owner decision.** Options and trade-offs are in [`wp5-licence-options.md`](wp5-licence-options.md); this draft recommends none, and the licence line of the notes stays "Apache-2.0 as in the tree" until the owner decides. The copyright-holder wording in `NOTICE` is also unsettled (that note §2.1). This is not legal advice.

## 6. Known limits

From [`advisory-planner-design.md`](advisory-planner-design.md) and [`open-issues.md`](open-issues.md) (WP5-03, WP5-04, WP5-05, WP5-06, WP5-09), read from source 2026-11-29.

- **Fixed capacity.** `MAX_LAYERS` 16, `MAX_PLANES` 16 and `MAX_OUTPUTS` 4 (`crates/composition-core/src/limits.rs`); more layers than the limit is `TooManyLayers`. The search is bounded: at most `1 + n(n+1)/2` candidate runs, steps bounded per candidate; a cut candidate gives `Blocker::Budget` or `LimitExceeded`, not a hang.
- **Not a model of a compositor.** Weston can also underlay or reorder planes, use several renderer passes and apply policy; none of that is modelled (design §7). No claim is made that a real compositor accepts the advice.
- **One composition buffer.** More than one (`k` targets or a subset search) is open.
- **No engine form.** No `Engine::advise` and no `ce_engine_advise`; undecided.
- **No `Advice` to `Plan` conversion.**
- **Profile limits.** For `Imx95Dpu`, the 2048 scaled-source limit and the other items in its doc comment are not modelled and are left to TEST_ONLY.
- **Cross-check against libliftoff.** The existing one is on the host (`liftoff-crosscheck-report.md`); the cross-check on board data (WP5-04) is not done. `advise_scenes` runs models of recorded RK3588 and BCM2711 scenes, which is a host model.
- **Performance.** Timing, memory and power on hardware: not measured. A host timing example exists (`crates/composition-fake/examples/advise_bench.rs`); its figures are host only and are not repeated here. Any advantage over libliftoff: not measured (WP5-06).
- **ABI stability.** No stability promise has been decided; the header is authoritative over the design sketch, and the owner has not settled any §6 choice.
- **Process.** Upstream rules need a human DCO sign-off and restrict AI-authored contributions (WP5-05); a release does not change that.

## 7. What the owner must do before this becomes a real release

1. Decide the licence (§5) and the copyright-holder wording.
2. Decide the §6 items of the design note, and whether the API is to be called stable.
3. Decide whether `DriverProfile` data is part of any release (§3).
4. Remove `publish = false` and check `cargo package` for the three crates (a separate record; not done here).
5. Tag and publish, by a human. Not done and not authorised by this draft.
