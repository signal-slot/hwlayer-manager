# WP5: cargo package dry run of the offered crates

Host-only record, observed 2026-11-29 (host). No device was used.
cargo 1.99.0 (5f94df478 2026-08-27), observed 2026-11-29 (host).
Tree: integration tip 828190165333, run with `--allow-dirty`; the target
directory was `target` under the workspace.

**Publishing was not done.** `cargo publish` was not run. Whether to publish
any crate is an owner decision (see `docs/wp5-proposal.md`).
No `Cargo.toml` was changed; the gaps below are findings only.

## Commands

For each crate `<crate>` in `composition-core`, `composition-ffi`,
`composition-ffi-staticlib`:

```sh
cargo package --list -p <crate> --allow-dirty --target-dir target
cargo package -p <crate> --no-verify --allow-dirty --target-dir target
```

## Manifest fields (read from source, 2026-11-29)

The shared fields come from `[workspace.package]` in the root `Cargo.toml`
(`version = "0.1.0"`, `edition = "2021"`, `rust-version = "1.83"`,
`publish = false`, `license = "Apache-2.0"`,
`repository = "https://github.com/signal-slot/hwlayer-manager"`). Each crate
inherits them with `.workspace = true`.

| Field | composition-core | composition-ffi | composition-ffi-staticlib |
|---|---|---|---|
| `description` | present | present | present |
| `license` | present (inherited, Apache-2.0) | present (inherited) | present (inherited) |
| `license-file` | absent | absent | absent |
| `repository` | present (inherited) | present (inherited) | present (inherited) |
| `readme` | absent | absent | absent |
| `publish` | `false` (inherited) | `false` (inherited) | `false` (inherited) |
| version on path dependency | no path dependencies | `composition-core`: none | `composition-ffi`: none |
| `homepage`, `keywords`, `categories` | absent | absent | absent |

No crate directory contains its own `README.md` or `LICENSE`; `LICENSE`,
`NOTICE` and `README.md` exist only at the repository root, so none of them is
in any package file list below.

## composition-core

`cargo package --list` (observed 2026-11-29 (host)), complete output:

```
.cargo_vcs_info.json
Cargo.lock
Cargo.toml
Cargo.toml.orig
examples/advise_profiles.rs
src/advise.rs
src/backend.rs
src/caps.rs
src/engine.rs
src/fixed.rs
src/lib.rs
src/limits.rs
src/planner.rs
src/presentation.rs
src/trace.rs
src/types.rs
tests/advise.rs
tests/advise_props.rs
tests/caps_props.rs
tests/fixed_props.rs
tests/imx8mp_single_plane.rs
tests/m2_scene.rs
tests/mcu_candidates.rs
tests/planner_props.rs
tests/presentation_model.rs
```

`cargo package --no-verify` (observed 2026-11-29 (host)), path trimmed:

```
   Packaging composition-core v0.1.0 (<workspace>/crates/composition-core)
    Packaged 25 files, 398.4KiB (95.4KiB compressed)
```

No warnings were printed. The archive was created even though `publish = false`.
It contains no `LICENSE`, `NOTICE` or README.

## composition-ffi

`cargo package --list` (observed 2026-11-29 (host)), complete output:

```
.cargo_vcs_info.json
Cargo.lock
Cargo.toml
Cargo.toml.orig
include/composition_engine.h
src/lib.rs
tests/advise.rs
tests/malformed.rs
```

`cargo package --no-verify` failed (observed 2026-11-29 (host)), path trimmed:

```
error: failed to verify manifest at `<workspace>/crates/composition-ffi/Cargo.toml`

Caused by:
  all dependencies must have a version requirement specified when packaging.
  dependency `composition-core` does not specify a version
  Note: The packaged dependency will use the version from crates.io,
  the `path` specification will be removed from the dependency declaration.
```

## composition-ffi-staticlib

`cargo package --list` (observed 2026-11-29 (host)), complete output:

```
.cargo_vcs_info.json
Cargo.lock
Cargo.toml
Cargo.toml.orig
src/lib.rs
tests/advise.rs
tests/c/advise.c
tests/c/event_order.c
tests/c/smoke.c
tests/c_api.rs
tests/event_order.rs
```

`cargo package --no-verify` failed (observed 2026-11-29 (host)), path trimmed:

```
error: failed to verify manifest at `<workspace>/crates/composition-ffi-staticlib/Cargo.toml`

Caused by:
  all dependencies must have a version requirement specified when packaging.
  dependency `composition-ffi` does not specify a version
  Note: The packaged dependency will use the version from crates.io,
  the `path` specification will be removed from the dependency declaration.
```

### Re-run on the tip (observed 2026-12-03 (host))

Commit `42850eee`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Linux host, with
`--allow-dirty` (the tree was clean). The path dependency now carries
`version = "0.1.0"`.

`cargo package -p composition-ffi-staticlib --list --allow-dirty` exited 0 and
listed 38 files (the 2026-11-29 list had 11), complete output:

```
.cargo_vcs_info.json
Cargo.lock
Cargo.toml
Cargo.toml.orig
src/lib.rs
tests/advise.rs
tests/c/advise.c
tests/c/event_order.c
tests/c/fence.c
tests/c/fence_edges.c
tests/c/fence_events.c
tests/c/not_ready.c
tests/c/smoke.c
tests/c/sow3_lifecycle.c
tests/c/sow3_state_queries.c
tests/c/sow_c_abi.c
tests/c_api.rs
tests/event_order.rs
tests/fence.rs
tests/fence_edges.rs
tests/fence_events.rs
tests/not_ready.rs
tests/sow3_c_lifecycle.rs
tests/sow3_c_state_queries.rs
tests/sow6_c_backend_check.rs
tests/sow6_c_constraints.rs
tests/sow6_c_noweaken.rs
tests/sow6_c_plan.rs
tests/sow6_c_reject.rs
tests/sow6_c_unmet.rs
tests/sow7_c_buffer_reuse.rs
tests/sow7_c_buffer_validation.rs
tests/sow7_c_dropped.rs
tests/sow7_c_events.rs
tests/sow7_c_failures.rs
tests/sow7_c_mcu_fixed.rs
tests/sow7_c_readiness.rs
tests/sow_c_abi.rs
```

`cargo package -p composition-ffi-staticlib --no-verify --allow-dirty` exited
101 (path trimmed):

```
   Packaging composition-ffi-staticlib v0.1.0 (<workspace>/crates/composition-ffi-staticlib)
    Updating crates.io index
error: failed to prepare local package for uploading

Caused by:
  no matching package named `composition-ffi` found
  location searched: crates.io index
  required by package `composition-ffi-staticlib v0.1.0 (<workspace>/crates/composition-ffi-staticlib)`
```

The earlier "does not specify a version" manifest error is gone. The remaining
error is the expected one: `composition-ffi` is not published (observed
2026-12-03 (host)). No `.crate` file was produced; the `target/package`
directory was removed afterwards. No `Cargo.toml` was changed. Not measured:
packaging after `composition-core` and `composition-ffi` are published.

## Findings

1. ~~**Path dependencies lack a version** (observed 2026-11-29 (host)).
   `composition-ffi` and `composition-ffi-staticlib` cannot be packaged until
   `composition-core` and `composition-ffi` carry a `version = "..."` next to
   `path`. `composition-core` has no path dependencies and packages.~~
   **Superseded: fixed (read from source, 2026-11-30)** by the
   `path-dep-versions` change. `crates/composition-ffi/Cargo.toml` has
   `composition-core = { path = "../composition-core", version = "0.1.0" }` and
   `crates/composition-ffi-staticlib/Cargo.toml` has
   `composition-ffi = { path = "../composition-ffi", version = "0.1.0",
   default-features = false }`. On 2026-11-30 (host)
   `cargo package --list -p composition-ffi --allow-dirty` ran and listed
   `include/composition_engine.h`, `src/lib.rs` and 38 files under `tests/`
   (the 2026-11-29 list had 2). The manifest error above no longer appears.
   A `cargo package -p composition-ffi --no-verify` run on 2026-11-30 (host)
   now stops with `no matching package named composition-core found` in the
   crates.io index: the dependency is not published, which is expected while
   `publish = false` (observed 2026-11-30 (host)). The staticlib crate was
   not re-run then; it was re-run on 2026-12-03 (observed (host)), see the
   re-run section above.
2. **No `readme` field and no per-crate README** (read from source, 2026-11-29).
3. **No `license-file` field, no per-crate `LICENSE`** (read from source,
   2026-11-29). `license = "Apache-2.0"` is present, but the licence text is not
   in any package. How to ship it (copy into each crate directory, or
   `include`) is an owner decision.
4. **`publish = false`** is set for the workspace (read from source). It did not
   stop `cargo package` here (observed 2026-11-29 (host)); it would stop
   `cargo publish`. Changing it is an owner decision. Not tested:
   `cargo publish --dry-run`.
5. **Optional metadata missing** (`homepage`, `keywords`, `categories`; read
   from source, 2026-11-29).
6. **Packages contain tests, `Cargo.lock` and, for the ffi crate, the C header**
   `include/composition_engine.h`. The `composition-ffi-staticlib` package has
   no header; it lives in `composition-ffi` (observed 2026-11-29 (host)).
7. **Not tested:** package verification (build from the packaged archive),
   because `--no-verify` was requested; crates.io name availability, or whether
   a registry other than crates.io is intended.
