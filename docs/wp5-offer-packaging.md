# WP5: how the offered code could be packaged for upstream consumers

Date: 2026-11-30. Desk work on the repository at commit `1adca5d`. No board was touched, nothing was built or run for this page, and nothing was sent upstream.

This page belongs to SoW §8 WP5 and supports [`wp5-proposal.md`](wp5-proposal.md) (form of an offer) and [`wp5-licence-options.md`](wp5-licence-options.md). It lists the packaging forms an upstream consumer could take, what each costs, and what each still needs that does not exist. **The owner decides. This page recommends nothing as settled.** **No upstream acceptance is promised or implied**; no maintainer has seen any form below.

## Tags

- **read from source (2026-11-30)**: read in the named file of this repository at `1adca5d`.
- **read from source (2026-11-29)** or **observed 2026-11-29 (host)**: restated from the named repository record, which carries its own date and commit.
- **inferred**: a conclusion from the tagged rows; a non-expert reading.
- **not measured**: no document records a figure or a trial.

Proposals and open questions carry no tag. They are not facts.

Related records this page builds on, without repeating them: [`wp5-api-stability.md`](wp5-api-stability.md) (versioning options), [`wp5-cargo-package-dryrun.md`](wp5-cargo-package-dryrun.md) (`cargo package` run), [`wp5-msrv-offered.md`](wp5-msrv-offered.md) (toolchain floor), [`wp5-yocto-recipe-sketch.md`](wp5-yocto-recipe-sketch.md) (a distribution recipe, not tested) and [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md) (concept mapping onto libliftoff's API).

## 1. What exists today

| Fact | Tag |
| --- | --- |
| `composition-core` is `#![no_std]`, and its `Cargo.toml` has no `[dependencies]` section | read from source (2026-11-30): `crates/composition-core/src/lib.rs`, `crates/composition-core/Cargo.toml` |
| `composition_core::advise` is generic over a `BufferLookup` (`pub fn advise<L: BufferLookup>`) | read from source (2026-11-30): `crates/composition-core/src/advise.rs` |
| `composition-ffi` has `crate-type = ["rlib"]` only, one dependency (`composition-core`, path plus `version = "0.1.0"`), a `std` feature on by default, and `#![allow(unsafe_code)]` because it dereferences C pointers. It carries the C functions | read from source (2026-11-30): `crates/composition-ffi/Cargo.toml`, `src/lib.rs` |
| `composition-ffi-staticlib` builds `libcomposition_engine.a` (`name = "composition_engine"`, `crate-type = ["staticlib"]`), has features `std` (default) and `panic-handler` (a halting handler for bare-metal C programs), depends on `composition-ffi` (path plus `version = "0.1.0"`, default features off) and forbids `unsafe` itself | read from source (2026-11-30): its `Cargo.toml` and `src/lib.rs` |
| The header is hand-written and sits at `crates/composition-ffi/include/composition_engine.h`. It declares `ce_advise`, `ce_abi_check_advise` and the `CE_ABI_CHECK_ADVISE()` macro (with `ce_abi_check` and `CE_ABI_CHECK()` for the older structures). These compare structure sizes at start-up; the header has no ABI or library version constant | read from source (2026-11-30): the header; the missing version constant is also recorded in [`wp5-api-stability.md`](wp5-api-stability.md) (read from source, 2026-11-29) |
| All crates inherit `version = "0.1.0"`, `publish = false`, `license = "Apache-2.0"`, `rust-version = "1.83"` from `[workspace.package]` | read from source (2026-11-30): root `Cargo.toml` |
| The repository tracks no `meson.build`, no `*.wrap` file and no `*.pc` or `*.pc.in` file, and has no git tags | read from source (2026-11-30): `git ls-files`, `git tag` |
| C tests (`smoke.c`, `advise.c` and others under `tests/c/`) compile against the header and the host staticlib | read from source (2026-11-30): `crates/composition-ffi-staticlib/tests/c_api.rs`, `tests/c/` |
| Scripts check the header against the Rust source: `scripts/check-ffi-header.sh`, `scripts/check-ffi-header-sync.sh` | read from source (2026-11-30): `git ls-files`. Their coverage was not re-read for this page (not measured) |
| The offered crates build and test on rustc 1.83.0 and 1.99.0, including the `thumbv7em-none-eabihf` builds | observed 2026-11-29 (host), recorded in [`wp5-msrv-offered.md`](wp5-msrv-offered.md) |
| libliftoff is MIT, at `c4226a7` (2026-08-24) | read from source (2026-11-28), recorded in [`wp5-licence-options.md`](wp5-licence-options.md). Its build system was not re-read for this page (not measured) |
| `DriverProfile` data lives in `crates/composition-drm/src/profile.rs`, a different crate from the offered ones | read from source (2026-11-30): file present; packaging options for it are in [`wp5-09-profile-options.md`](wp5-09-profile-options.md) |

## 2. Form A: a Rust crate

What it is: `composition-core` (and, for the C ABI, `composition-ffi`) used as a Cargo dependency, by path, git URL or registry.

Trade-offs:

- A Rust consumer gets `advise` with no allocator and no dependencies, because the core is `no_std` and dependency-free (read from source, 2026-11-30, §1). A C compositor, which includes Weston and libliftoff, cannot use it without Form B (inferred).
- `advise` is generic over `BufferLookup`, which a C caller cannot instantiate; the C route is `ce_advise` and its buffer table (inferred from the signatures).
- Weston and libliftoff are C projects. Whether either would accept a Rust build dependency was not asked (not measured). A Rust toolchain in a C project's build is a cost for that project (inferred).
- A git dependency works today without publication (inferred); a registry dependency does not, since `publish = false` (read from source, 2026-11-30).

What does not exist yet:

- Publication: every crate has `publish = false` and no release or tag exists (read from source, 2026-11-30). `cargo publish --dry-run` was not tried (not measured, per [`wp5-cargo-package-dryrun.md`](wp5-cargo-package-dryrun.md)).
- Package metadata: no `readme`, no `license-file`, no per-crate `LICENSE` or `README.md`, no `homepage`/`keywords`/`categories` (read from source, 2026-11-29, in the dry-run record). That record also found path dependencies without a version; at `1adca5d` both path dependencies carry `version = "0.1.0"` (read from source, 2026-11-30); `cargo package --list -p composition-ffi` ran on 2026-11-30 (host) and the manifest error is gone, see [`wp5-cargo-package-dryrun.md`](wp5-cargo-package-dryrun.md) finding 1 (observed 2026-11-30 (host)).
- A decision on a crate name and registry, if any. Name availability was not checked (not measured).
- A licence decision (Apache-2.0, MIT or both): the `license` field of an offered crate would change.
- A versioning policy: [`wp5-api-stability.md`](wp5-api-stability.md) lists options and none is chosen.
- `DriverProfile` data sits in `composition-drm`, which is not a data-only crate; a consumer who wants only the data has no crate for it (inferred).

## 3. Form B: a C static library plus header

What it is: `libcomposition_engine.a` from `composition-ffi-staticlib`, with `composition_engine.h`.

Trade-offs:

- It is the only form that exists in the repository as a build product with C tests (read from source, 2026-11-30, §1).
- The consumer needs a Rust toolchain at build time, or a prebuilt archive per target. Prebuilt archives bring a per-target release process and a toolchain-pinning question (inferred).
- The `std` feature is on by default. A `no_std` build has no panic handler unless the final program supplies one or enables `panic-handler` (read from source, 2026-11-30: the staticlib `Cargo.toml`).
- A program that already links a Rust library should depend on `composition-ffi` instead, to avoid a second copy of `core` and a second panic handler (read from source, 2026-11-30: comment in `crates/composition-ffi/Cargo.toml`).
- `ce_advise` is stateless per call and uses the caller's own tables (read from source, 2026-11-30: the header). That may suit a C consumer that owns its buffer data (inferred). Fit with libliftoff's object model was not tested (not measured); the concept mapping is in [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md).
- The header is hand-written, so it can drift from the Rust source unless a check runs (inferred); the header check scripts exist (§1).
- Archive size, link size on a target and run time on a board: not measured.

What does not exist yet:

- An install step: the header is under `crates/composition-ffi/include/` and the archive in Cargo's target directory; no build file installs them together (read from source, 2026-11-30: no install rule found in tracked files). The header is not in the `composition-ffi-staticlib` package either (observed 2026-11-29 (host), in the dry-run record).
- A stable-ABI statement and a symbol policy. `ce_` is the only prefix; clashes with other libraries were not checked (not measured).
- A release artefact: a tarball with header, archive and licence text, per target.
- A documented build recipe for consumers. The repository builds the archive for its own tests and cross builds; [`wp5-yocto-recipe-sketch.md`](wp5-yocto-recipe-sketch.md) is a sketch only, not tested.

## 4. Form C: a meson subproject or wrap for libliftoff

What it is: a way for a libliftoff checkout to build the offered code. Two variants, both proposals:

1. **A wrap file** (`subprojects/<name>.wrap`) in libliftoff that fetches this repository, plus a `meson.build` here (or a patch directory) that builds the staticlib and exposes a dependency object.
2. **Code copied into libliftoff** as C under MIT. That is a port, not a packaging form, and it needs a C implementation that does not exist (see [`wp5-licence-options.md`](wp5-licence-options.md)).

Trade-offs of variant 1:

- libliftoff would gain a build dependency on Cargo and rustc, and on network access or vendored sources for the wrap (inferred). Whether its maintainers accept that was not asked (not measured).
- Meson's Cargo and `custom_target` support differs by meson version; the version libliftoff's CI uses was not read (not measured).
- The wrap fetches an Apache-2.0 repository into an MIT tree's `subprojects/` directory: a separate licensed work, not a copy (inferred, not legal advice).
- libliftoff's own API stays untouched, which matches a separate-library offer (inferred from [`wp5-proposal.md`](wp5-proposal.md)).

What does not exist yet:

- Any `meson.build` or `*.wrap` file here (read from source, 2026-11-30, §1).
- A pinned release or tag for the wrap's `revision`, and a checksum for a tarball wrap; no tag exists (read from source, 2026-11-30).
- A test that the meson route builds, on host and on aarch64.
- A libliftoff entry point that would call `ce_advise`: none exists and none is drafted (inferred from [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md)).
- The owner's decision whether to approach libliftoff at all.

## 5. Form D: a pkg-config file

What it is: a `composition-engine.pc` that tells a C build where the header and archive are, so meson's `dependency()`, autotools or CMake can find them.

Trade-offs:

- It is small, works with Form B and with meson, and does not decide how the library is built (inferred).
- A `.pc` file describes an installed layout. A Rust staticlib with `std` also needs the system libraries that `rustc --print native-static-libs` reports; those would go in `Libs.private` (inferred; the list for this crate was not generated, not measured).
- With `no_std` and `panic-handler` the private libraries might be empty (inferred, not measured).

What does not exist yet:

- The `.pc.in` template, an install step that fills `prefix`, `libdir` and `includedir`, and a single source for the version string (all crates are `0.1.0`, read from source, 2026-11-30).
- An installed header path (§3).
- A decision on the public name: the archive is `libcomposition_engine.a`, the header `composition_engine.h` (read from source, 2026-11-30).

## 6. Comparison

| Form | Exists here | Consumer language | Rust at consumer build | Main missing piece |
| --- | --- | --- | --- | --- |
| A: Rust crate | crates exist, not published | Rust | yes | publication, package metadata, licence field, versioning policy |
| B: staticlib plus header | yes, with C tests | C, C++ | yes, or a prebuilt archive | install layout, release artefact, ABI statement |
| C: meson wrap | no | libliftoff (C, meson) | yes | `meson.build`, pinned release, maintainer interest |
| D: pkg-config | no | any C build system | no, once the archive is installed | `.pc.in`, install step |

Source of every cell: read from source (2026-11-30), §1 to §5; the "Rust at consumer build" column is inferred.

The forms combine: D describes B; C can use B and D; A is independent. The weight of each for an upstream consumer (build time, binary size, review effort) is not measured.

## 7. Questions only the owner can answer

1. Which form, if any, is worth preparing before an upstream maintainer has said it would look at it. Every form is work with no promised return.
2. The licence of the offered files ([`wp5-licence-options.md`](wp5-licence-options.md)): a crate, a tarball and a wrap each carry a licence statement.
3. Whether a Rust build dependency may be asked of a C upstream, or only a C port is worth offering.
4. Who owns releases and support of a published artefact, and which versioning option of [`wp5-api-stability.md`](wp5-api-stability.md) applies.
5. Whether `DriverProfile` data is packaged with the engine, separately, or not offered ([`wp5-09-profile-options.md`](wp5-09-profile-options.md)).

## 8. What this page does not claim

- That any form is wanted by libliftoff, Weston or AGL.
- That any form builds in an upstream build system: none was tried.
- Any build size, link size, run-time or power figure.
- Any legal conclusion.

No code, build file or header was changed for this page.
