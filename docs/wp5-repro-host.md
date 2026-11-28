# WP5-08: host-only reproducibility of the Rust aarch64 cross-build

Scope: whether the Rust binaries of the M1 demo (`probe` example and `drm-harness`) cross-build to the same bytes twice on one development host. The record is host only. It shows nothing about the board.

## Result

**Not run.** observed 2026-11-29 (host only): the agent session that was to run the two builds could not execute any build command. Every attempt to start the build (a wrapper script and a plain `cargo build` with a fresh `CARGO_TARGET_DIR`) was refused by the session's permission layer with `This command requires approval`, and nobody was available to grant it. No cargo process ran, so there is no sha256 comparison and no statement, positive or negative, about reproducibility. This is not a build failure and not a toolchain failure.

Reproducibility of the binaries: not measured.

## Environment (observed 2026-11-29, host only)

| Item | Value |
|---|---|
| Commit | `a1bba94f7f4ad248b3800914ff7b992d77798283` |
| rustc | 1.99.0 (b940084d7 2026-09-28), LLVM 23.1.1, host x86_64-unknown-linux-gnu |
| cargo | 1.99.0 (5f94df478 2026-08-27) |
| Installed target | `aarch64-unknown-linux-musl` is in `rustup target list --installed` (also `aarch64-unknown-linux-gnu`) |
| Linker | `rust-lld` of the active toolchain, which `scripts/cross-aarch64.sh` selects for the musl target; its version was not queried (not measured) |
| CPU | Intel(R) Core(TM) Ultra 7 155H, 22 logical CPUs |

## Binaries in the M1 demo (read from source 2026-11-29)

`scripts/cross-aarch64.sh` with no arguments builds two executables, as `docs/wp5-demo.md` also states:

- `target/aarch64-unknown-linux-musl/release/examples/probe` (`-p composition-drm --example probe`)
- `target/aarch64-unknown-linux-musl/release/drm-harness` (`-p composition-drm-harness --bin drm-harness`)

The drm-lease-manager daemon and libdlmclient are C and are out of scope here (`docs/dlm-aarch64.md`).

## Procedure for the owner to run (not run)

`scripts/cross-aarch64.sh` exports `CARGO_TARGET_DIR=<workspace>/target`, so it cannot be pointed at two target directories as it is. The script was not changed. The same two cargo invocations, with the script's musl environment, can be run with two fresh directories:

```sh
for n in 1 2; do
  t="$TMPDIR/repro-$n"            # not /tmp
  lld="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/rust-lld"
  CARGO_TARGET_DIR="$t" \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="$lld" \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-C linker-flavor=ld.lld -C link-self-contained=yes -C target-feature=+crt-static -C relocation-model=static" \
  sh -c 'cargo build --release --locked --target aarch64-unknown-linux-musl -p composition-drm --example probe &&
         cargo build --release --locked --target aarch64-unknown-linux-musl -p composition-drm-harness --bin drm-harness'
  sha256sum "$t"/aarch64-unknown-linux-musl/release/examples/probe "$t"/aarch64-unknown-linux-musl/release/drm-harness
done
```

Table to fill in after a run:

| Binary | sha256 build 1 | sha256 build 2 | Same |
|---|---|---|---|
| `probe` | not run | not run | not run |
| `drm-harness` | not run | not run | not run |

inferred: both builds use the same checkout path and the same toolchain, so the usual causes of differing bytes (embedded absolute paths, different toolchains) are held constant; whether the output is identical is not known until the run.
