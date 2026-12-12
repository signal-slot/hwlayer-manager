# composition-core size baseline on thumbv7em (2026-11-28)

Purpose: record the code size of `composition-core` before the readiness
token of [sync-fences §3.1](../sync-fences.md) lands, so its cost on the MCU
build can be measured later by running the same script and comparing. <!-- claims-ok -->

**Label: host cross-build sizes. This is not a hardware measurement.** The
numbers come from `scripts/core-size.sh` on a development host. No board was
involved and nothing here supports an M1, M2 or M3 claim.

## How to reproduce

```sh
scripts/core-size.sh
```

The script builds, for `thumbv7em-none-eabihf` with `--release` and
`--locked`:

- `composition-core` (rlib, no features);
- `composition-ffi-staticlib` with `--no-default-features --features
  panic-handler` (the C static library, `libcomposition_engine.a`).

It then runs `size -A` (or `llvm-size -A`, `arm-none-eabi-size -A`) on each
archive and sums the input sections by name prefix (`.text*`, `.rodata*`,
`.data*`, `.bss*`), printing `key=value` lines. `scripts/core-size.test.sh`
checks the format on stub input. If no size tool is on `PATH` the script
exits 2 with a message.

Unlinked archives keep one section per function and carry no garbage
collection, so the numbers are an upper bound on what a final link keeps. Use
them for before/after comparison on the same toolchain, not as a flash budget.

## Baseline

Measured 2026-11-28 on the integration tip `f16fb63` (host cross-build,
rustc 1.99.0, GNU size 2.46), release profile:

| archive | .text | .rodata | .data | .bss |
|---|---:|---:|---:|---:|
| `composition-core` rlib | 17596 | 326 | 0 | 0 |
| `composition-ffi-staticlib` (`libcomposition_engine.a`) | 382310 | 51819 | 4 | 0 |

Raw script output:

```text
core.text=17596
core.rodata=326
core.data=0
core.bss=0
staticlib.text=382310
staticlib.rodata=51819
staticlib.data=4
staticlib.bss=0
```

The static library includes the Rust `core` and `compiler_builtins` members
that its code pulls in, so it is much larger than the core rlib; its figure
moves with the toolchain as well as with this repository.

## Caveats

- The numbers depend on the rustc version, the `size` tool and the profile in
  `Cargo.toml`. Compare only runs made with the same toolchain.
- `.ARM.exidx` and other non-listed sections are not counted.
- The core rlib is generic code: much of the planner is instantiated in the
  crate that uses it, so the staticlib figure is the one nearer to what a C
  program links.
