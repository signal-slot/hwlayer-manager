# Stack frames of `ce_present_multi` and `ce_fill_buffer`: not measured

Date: 2026-12-26. Plan #497, item ffi-fill.

This page gives the stack frames of the two pre-composition C entry
points, `ce_present_multi` (`docs/precomposition-q10-multi.md`) and
`ce_fill_buffer` (`docs/precomposition-q10-stopped-producer.md` §5, added
with this page), in a host build of `composition-ffi-staticlib` for
`armv7r-none-eabihf`, and for `thumbv7em-none-eabihf` if possible. They
would be **host-build compiler figures** (`-Z emit-stack-sizes`), **not
board figures**. They say nothing about the real stack use of a thread on
an R5F or a Cortex-M7.

## Result

    STACK ce_present_multi not measured (llvm-readobj and llvm-objdump not on this node)
    STACK ce_fill_buffer   not measured (llvm-readobj and llvm-objdump not on this node)

No figure for either target.

## What was run

Node: a task machine of the project's pool. Commit: the commit that adds
this page and `ce_fill_buffer` (subject "ffi: ce_fill_buffer"), whose parent
is `5ec29798d027`.

Toolchains in the image: `stable-x86_64-unknown-linux-gnu`, `rustc 1.100.1
(20ddd0171 2026-11-25)`, with the `armv7r-none-eabihf` and
`thumbv7em-none-eabihf` targets. There is no nightly, and no `llvm-tools`
component. There is no `llvm-readobj` or `llvm-objdump` on `PATH` either:
`/usr/lib/llvm-18/bin` has only `clang`.

    $ RUSTUP_AUTO_INSTALL=0 sh scripts/measure-ffi-stack-armv7r.sh
    STACK SKIP: toolchain nightly not installed
    $ STACK_TOOLCHAIN=stable STACK_RUSTC_BOOTSTRAP=1 sh scripts/measure-ffi-stack-armv7r.sh
    STACK SKIP: llvm-readobj not found

The documented stable route (`STACK_RUSTC_BOOTSTRAP=1`, see
`scripts/measure-ffi-stack-armv7r-README.md`) gets past the toolchain check
and stops at the missing `llvm-readobj`. Per the README, nothing was
installed to work around that.

A plain `sh scripts/measure-ffi-stack-armv7r.sh`, without
`RUSTUP_AUTO_INSTALL=0`, made rustup auto-install a nightly
(`1.103.0-nightly 6f5af70d5 2026-12-25`) when the script ran `rustc
+nightly -V`. That nightly had no `armv7r-none-eabihf` target, so the
script printed `STACK SKIP: target armv7r-none-eabihf not installed for
toolchain nightly`. The nightly was then uninstalled. Anyone running the
script on a node without nightly should set `RUSTUP_AUTO_INSTALL=0`.

`thumbv7em-none-eabihf`: the script has `target=armv7r-none-eabihf` built
in, with no parameter to change it, so it cannot measure this target without
being rewritten. Not measured, for that reason as well as the missing tools.

## What was checked instead

The symbol is exported by the thumbv7em release build that firmware links:

    $ cargo build -p composition-ffi-staticlib --no-default-features \
        --features panic-handler --target thumbv7em-none-eabihf --release
    $ nm -g --defined-only \
        target/thumbv7em-none-eabihf/release/libcomposition_engine.a \
        | grep -E ' T ce_(fill_buffer|present_multi)$'
    00000001 T ce_fill_buffer
    00000001 T ce_present_multi

`ce_fill_buffer` has no layer array or plan on its stack, unlike
`ce_present_multi`, which builds a `ce_layer` copy of the frame and a
`Plan`. Its own frame is expected to be small, but that is a reading of the
source, not a figure.

## To measure

Use a node with a nightly that has the `armv7r-none-eabihf` target and
with `llvm-readobj` and `llvm-objdump` (or stable with
`STACK_RUSTC_BOOTSTRAP=1` and those two tools). Run
`sh scripts/measure-ffi-stack-armv7r.sh` and copy its `ce_present_multi`
and `ce_fill_buffer` lines here, with the date, the commit and the
`# rustc:` line. Measuring thumbv7em needs a target parameter added to the
script first.
