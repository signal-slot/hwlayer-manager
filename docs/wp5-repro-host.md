# WP5-08: host-only reproducibility of the Rust aarch64 cross-build

Scope: whether the Rust binaries of the M1 demo (`probe` example and `drm-harness`) cross-build to the same bytes twice on one development host. The record is host only. It shows nothing about the board, and nothing about the C parts of the demo (drm-lease-manager, libdlmclient), which were not built.

## Result

observed 2026-11-29 (host only): two builds into two fresh target directories gave **identical** sha256 sums for both binaries.

| Binary | sha256 build 1 | sha256 build 2 | Same |
|---|---|---|---|
| `probe` (730880 bytes) | `a1824896baa988a261b808708462589e62d7dd0eb4b56babae9e8a4b85664bec` | `a1824896baa988a261b808708462589e62d7dd0eb4b56babae9e8a4b85664bec` | identical |
| `drm-harness` (1442464 bytes) | `f019dc359384a6c5f55bd21f0c6d0bc0264cfb3c4e7a94dda315e80f2b48b674` | `f019dc359384a6c5f55bd21f0c6d0bc0264cfb3c4e7a94dda315e80f2b48b674` | identical |

`file -b` on `drm-harness` (build 1 and 2): `ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped`.

Limits (observed 2026-11-29, host only):
- Same checkout path, same toolchain, same host, same minute. Reproducibility across checkout paths, hosts, toolchain versions or dates is not measured.
- Build 1 started in its fresh directory with a first attempt that failed at link time (the cargo invocation lacked the musl linker settings below); its dependencies were then reused for the successful build. Build 2 was a single clean run in its own directory. The two outputs are identical regardless.
- The binaries were not run, and the demo was not run anywhere.

## Environment (observed 2026-11-29, host only)

| Item | Value |
|---|---|
| Commit | `a1bba94f7f4ad248b3800914ff7b992d77798283` |
| rustc | 1.99.0 (b940084d7 2026-09-28), LLVM 23.1.1, host x86_64-unknown-linux-gnu |
| cargo | 1.99.0 (5f94df478 2026-08-27) |
| Target | `aarch64-unknown-linux-musl`, already installed (`rustup target list --installed`); nothing was installed |
| Linker | `rust-lld` of the active toolchain: LLD 23.1.1 (compatible with GNU linkers) |
| CPU | Intel(R) Core(TM) Ultra 7 155H, 22 logical CPUs |

## What was built (read from source 2026-11-29)

`scripts/cross-aarch64.sh` with no arguments builds two executables, as `docs/wp5-demo.md` also states: the `probe` example (`-p composition-drm --example probe`) and `drm-harness` (`-p composition-drm-harness --bin drm-harness`). drm-lease-manager and libdlmclient are C and out of scope here (`docs/dlm-aarch64.md`).

## Commands used (observed 2026-11-29, host only)

`scripts/cross-aarch64.sh` exports `CARGO_TARGET_DIR=<workspace>/target`, so it cannot be pointed at two target directories. It was not changed and not run. Its two cargo invocations were run directly with the script's musl settings (linker `rust-lld`, rustflags `-C linker-flavor=ld.lld -C link-self-contained=yes -C target-feature=+crt-static -C relocation-model=static`), passed as `--config target.aarch64-unknown-linux-musl.*` instead of environment variables, and with `--locked`:

```sh
cargo build --release --locked --target aarch64-unknown-linux-musl \
  --target-dir "$TMPDIR/rb/t$n" --config '<linker>' --config '<rustflags>' \
  -p composition-drm --example probe
cargo build --release --locked --target aarch64-unknown-linux-musl \
  --target-dir "$TMPDIR/rb/t$n" --config '<linker>' --config '<rustflags>' \
  -p composition-drm-harness --bin drm-harness
```

`$TMPDIR` is the task's own scratch directory, not `/tmp`. inferred: `--config` and the script's environment variables set the same target linker and rustflags, so the result should carry over to a run of the script itself; this was not checked.
