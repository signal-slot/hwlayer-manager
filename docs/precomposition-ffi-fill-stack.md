# Stack frames of `ce_present_multi` and `ce_fill_buffer`

Date: 2026-12-26. Plan #497, item ffi-stack-measure (replaces the earlier
"not measured" version written by item ffi-fill).

These are **host-build compiler figures** (`-Z emit-stack-sizes`) of the
two pre-composition C entry points, `ce_present_multi`
(`docs/precomposition-q10-multi.md`) and `ce_fill_buffer`
(`docs/precomposition-q10-stopped-producer.md` §5), from a host build of
`composition-ffi-staticlib`. They are **not board figures** and say nothing
about the real stack use of a thread on an R5F or a Cortex-M7.

## Result (2026-12-26)

    armv7r-none-eabihf:
      ce_present_multi  frame=6488 bytes, depth not-bounded (no frame figure for __aeabi_memclr8)
      ce_fill_buffer    frame=656 bytes,  depth not-bounded (indirect call in ce_fill_buffer)
    thumbv7em-none-eabihf:
      ce_present_multi  not measured (2026-12-26): scripts/measure-ffi-stack-armv7r.sh has the target armv7r-none-eabihf built in; no target parameter
      ce_fill_buffer    not measured (2026-12-26): same reason

`frame` is the compiler's own stack size for the function. `depth` (the
sum down the call graph) is not bounded for either function, so no depth
figure is given; the frame figures are lower bounds of the real use.

## What was run

Commit `0ca9ac73`. Toolchain: nightly `rustc 1.103.0-nightly (6f5af70d5
2026-12-25)` with the `armv7r-none-eabihf` target, and `llvm-readobj` and
`llvm-objdump` from the `llvm-tools` component. Both were added with
rustup for the user (`rustup toolchain install nightly --profile minimal -c
llvm-tools -t armv7r-none-eabihf -t thumbv7em-none-eabihf`); nothing
system-wide. The stable route gave the same numbers: stable `rustc 1.100.1
(20ddd0171 2026-11-25)` with `STACK_TOOLCHAIN=stable
STACK_RUSTC_BOOTSTRAP=1`.

    $ RUSTUP_AUTO_INSTALL=0 sh scripts/measure-ffi-stack-armv7r.sh
    # rustc: rustc 1.103.0-nightly (6f5af70d5 2026-12-25)
    STACK ce_fill_buffer frame=656 depth=not-bounded (indirect call in ce_fill_buffer)
    STACK ce_present_multi frame=6488 depth=not-bounded (no frame figure for __aeabi_memclr8)

`RUSTUP_AUTO_INSTALL=0` stops rustup from auto-installing a nightly on a
node that lacks one.

## thumbv7em

The script cannot take another target, and the contract of this item
excludes code changes. Measuring `thumbv7em-none-eabihf` needs a target
parameter added to the script first; the toolchain on this node already
has that target and the tools.
