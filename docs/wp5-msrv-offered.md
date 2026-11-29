# WP5 MSRV of the offered crates

Date: 2026-11-29. Commit: `9d0a6a8c06f37c622662ad44d482fb62f19fec66`
(tip of `main` at the time). Declared `rust-version` in `Cargo.toml`: 1.83.

Purpose: upstream consumers of `composition_core::advise` and `ce_advise`
need the toolchain floor of only the offered crates (`composition-core`,
`composition-ffi`, `composition-ffi-staticlib`) on the current tip.
`docs/msrv.md` measured the whole workspace at an older commit and is not
replaced by this record.

## Method

- Toolchains: rustc 1.83.0 (90b35a623 2024-11-26) and stable, rustc 1.99.0
  (b940084d7 2026-09-28).
- Every command ran with `--locked`, each toolchain with its own
  `CARGO_TARGET_DIR` under `$TMPDIR`.
- Host: x86_64-unknown-linux-gnu. Cross target: `thumbv7em-none-eabihf`.

## Results (observed (host), 2026-11-29)

| Command | 1.83.0 | stable (1.99.0) |
| --- | --- | --- |
| `cargo build --locked -p composition-core` | pass | pass |
| `cargo build --locked -p composition-ffi` | pass | pass |
| `cargo build --locked -p composition-ffi-staticlib` | pass | pass |
| `cargo test --locked -p composition-core` | pass | pass |
| `cargo test --locked -p composition-ffi` | pass | pass |
| `cargo test --locked -p composition-ffi-staticlib` | pass | pass |
| `cargo build --locked -p composition-core --target thumbv7em-none-eabihf` | pass | pass |
| `cargo build --locked -p composition-ffi-staticlib --no-default-features --features panic-handler --target thumbv7em-none-eabihf --release` | pass | pass |

First error of any failure: none; all sixteen runs passed.

## Finding

The declared `rust-version = "1.83"` holds for the offered crates on this
commit: all eight commands pass on 1.83.0. Whether a lower toolchain also
works is not measured; this record tests only 1.83.0 and stable. Test results
show pass/fail of the command only; test counts were not recorded. Nothing
here is a hardware claim.
