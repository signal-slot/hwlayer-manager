# measure-ffi-stack-armv7r

Host measurement for M3-05 (`docs/m3-05-firmware-link-plan.md` section 4):
the stack frame of each exported `ce_*` C API function of
`composition-ffi-staticlib`, built for `armv7r-none-eabihf`.

These are host build figures from the compiler, not a board measurement.
They say nothing about the R5F thread's real stack use.

## Method

`scripts/measure-ffi-stack-armv7r.sh` builds the static library (release,
`--no-default-features --features panic-handler`) with
`RUSTFLAGS="-Z emit-stack-sizes -C codegen-units=1"` in a build directory
under `$TMPDIR` (or `<workspace>/target`, never `/tmp`). It reads
`.stack_sizes` with `llvm-readobj --stack-sizes` and the direct call edges
from the relocations of `llvm-objdump -dr`. Output, one line per `ce_*`:

    STACK <name> frame=<bytes> depth=<bytes>|not-bounded (<reason>)

`depth` is the worst-case sum of frames down the call graph. It is printed
only if every callee is a direct call to a function with a frame figure and
there is no cycle. An indirect call, a callee without a figure (for example
a `compiler_builtins` routine such as `__aeabi_memcpy`) or recursion prints
`not-bounded`, never an estimate. Return-address and register-save words
beyond what the compiler counts in the frame are not added.

Needs a nightly toolchain with the `armv7r-none-eabihf` target
(`STACK_TOOLCHAIN` overrides the name), `llvm-readobj` and `llvm-objdump`.
Otherwise it prints `STACK SKIP: <reason>` and exits 0. It installs nothing.
`STACK_RUSTC_BOOTSTRAP=1` with `STACK_TOOLCHAIN=stable` lets a non-nightly
toolchain accept `-Z` flags through `RUSTC_BOOTSTRAP`; that is opt-in only.

Test: `sh scripts/measure-ffi-stack-armv7r.test.sh` (SKIP path and parser on
synthetic input, no toolchain needed).

## Run

Date: 2026-11-29. Commit: 9af2bac28eaa (the integration tip at the start).

    $ sh scripts/measure-ffi-stack-armv7r.sh
    STACK SKIP: target armv7r-none-eabihf not installed for toolchain nightly

Toolchains on the node: nightly `rustc 1.102.0-nightly (c7d5ba59d 2026-11-20)`
without the `armv7r-none-eabihf` target; stable `rustc 1.99.0 (b940084d7
2026-09-28)` has the target but rejects `-Z` flags.

So this run holds **no byte figure** for `ce_present` or `ce_poll_event`.
The attempt to use stable with `RUSTC_BOOTSTRAP=1` was refused by the
environment and was not pursued; nothing was installed.

To get the figures, on a machine where `rustup +nightly target add
armv7r-none-eabihf` has been run (or with `rust-src` and `-Z build-std`, which
this script does not do), run the script again and paste its output in a
dated block here.
