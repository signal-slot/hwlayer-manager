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
from `llvm-objdump -dr`: the relocations, and the `bl`/`blx` that have none
(resolved by the assembler, as in a Thumb self-call). Output, one line per `ce_*`:

    STACK <name> frame=<bytes> depth=<bytes>|not-bounded (<reason>)

`depth` is the worst-case sum of frames down the call graph. It is printed
only if every callee is a direct call to a function with a frame figure and
there is no cycle. An indirect call, a callee without a figure (for example
a `compiler_builtins` routine such as `__aeabi_memcpy`) or recursion prints
`not-bounded`, never an estimate. A function that reaches a cycle gives
recursion as the reason, even if it has other unknowns below it.
Return-address and register-save words
beyond what the compiler counts in the frame are not added.

Needs a nightly toolchain with the `armv7r-none-eabihf` target
(`STACK_TOOLCHAIN` overrides the name), `llvm-readobj` and `llvm-objdump`.
Otherwise it prints `STACK SKIP: <reason>` and exits 0. It installs nothing.
`STACK_RUSTC_BOOTSTRAP=1` with `STACK_TOOLCHAIN=stable` lets a non-nightly
toolchain accept `-Z` flags through `RUSTC_BOOTSTRAP`; that is opt-in only.

Test: `sh scripts/measure-ffi-stack-armv7r.test.sh` (SKIP path and parser on
synthetic input, no toolchain needed).

## Run

Date: 2026-11-29. Commit: 2b00f2638678 (this branch; the Rust sources equal
the integration tip 9af2bac28eaa). Toolchain: `rustc 1.99.0 (b940084d7
2026-09-28)` with `RUSTC_BOOTSTRAP=1`, because the node's nightly
(`1.102.0-nightly c7d5ba59d 2026-11-20`) has no `armv7r-none-eabihf` target
(plain `sh scripts/measure-ffi-stack-armv7r.sh` prints `STACK SKIP: target
armv7r-none-eabihf not installed for toolchain nightly` there).

    $ STACK_TOOLCHAIN=stable STACK_RUSTC_BOOTSTRAP=1 sh scripts/measure-ffi-stack-armv7r.sh
    STACK ce_abi_check frame=16 depth=16
    STACK ce_abi_check_advise frame=8 depth=8
    STACK ce_advance_time frame=16 depth=not-bounded (no frame figure for core::slice::index::slice_index_fail)
    STACK ce_advise frame=16736 depth=not-bounded (indirect call in ce_advise)
    STACK ce_begin_write frame=24 depth=not-bounded (no frame figure for __aeabi_memcpy8)
    STACK ce_buffer_state frame=8 depth=not-bounded (no frame figure for __aeabi_memcpy8)
    STACK ce_engine_init frame=48 depth=not-bounded (no frame figure for __aeabi_memclr8)
    STACK ce_explain_layer frame=9592 depth=not-bounded (indirect call in ce_explain_layer)
    STACK ce_finish_write frame=24 depth=not-bounded (no frame figure for core::slice::index::slice_index_fail)
    STACK ce_poll_event frame=88 depth=not-bounded (indirect call in ce_poll_event)
    STACK ce_present frame=4024 depth=not-bounded (indirect call in ce_present)
    STACK ce_register_buffer frame=56 depth=not-bounded (no frame figure for core::slice::index::slice_index_fail)
    STACK ce_set_latch_timeout frame=8 depth=8
    STACK ce_unregister_buffer frame=24 depth=not-bounded (no frame figure for __aeabi_memcpy8)

(The slice_index_fail name is shortened here from its mangled form.)

Reading: the large frames are `ce_advise` 16736 bytes, `ce_explain_layer` 9592
and `ce_present` 4024 own frame, as the planner's fixed arrays suggested;
`ce_poll_event` is 88. Worst-case depth is not bounded for most functions:
the callees `__aeabi_mem*` and panic paths have no frame figure, and some
functions contain a register-indirect branch (possibly a jump table, not
necessarily a call). The depth must therefore be at least the frame, plus an
unknown amount. Do not read the frame as a thread-stack size.
