# FFI staticlib size baseline (thumbv7em)

Status: host build measurement. Not a board measurement; no M1 to M3 claim.

Baseline of `composition-ffi-staticlib` before the readiness token reaches the
C ABI (ffi-fence). Later growth is compared against these numbers.

- date: 2026-11-28 (UTC, as printed by the script)
- base commit: c28df58
- toolchain: rustc 1.99.0 (b940084d7 2026-09-28)
- target: thumbv7em-none-eabihf, release
- size tool: llvm-size (`-A`, sections summed over all archive members)
- command: `scripts/ffi-size.sh`, which builds
  `cargo build -p composition-ffi-staticlib --no-default-features --features panic-handler --target thumbv7em-none-eabihf --release`

| .text | .rodata | .data | .bss |
| ---: | ---: | ---: | ---: |
| 391010 | 54042 | 4 | 0 |

Caveats:

- These are sections of the unlinked archive, summed over members. The linker
  drops unused sections, so a linked firmware is smaller. The numbers are an
  upper bound and are only meaningful as a before/after comparison made the
  same way with the same toolchain.
- A different rustc version changes the numbers; rerun on the same toolchain
  when comparing.
- `scripts/measure-ffi-staticlib-size.sh` measures the same archive and adds an
  optional armv7r row; this baseline uses `scripts/ffi-size.sh`.
