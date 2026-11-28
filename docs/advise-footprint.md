# Build size of the offered code (`composition_core::advise` / `ce_advise`)

Host record, 2026-11-29. Every figure below is
**observed (host build, 2026-11-29)**.

These are **build-artefact sizes only**. They are object-file section sizes of
archives and rlibs produced on a development host. They are not the size of a
linked firmware image.

| Not measured | Status |
|---|---|
| RAM use at run time (stack depth, heap, `.bss` of a linked image) | not measured |
| Linked image size after `--gc-sections` with a real linker script | not measured |
| Timing of `advise` / `ce_advise` | not measured |
| Anything on a Cortex-M or other board | not measured |

No hardware claim is made. The thumbv7em figures show what the compiler
emits for that target, not that the code runs there.

## Setup

- Date: 2026-11-29.
- Commit: `6e882338cfc86dd661ef7a449f4bd7b5c6b24859` (integration tip,
  tree clean).
- Toolchain: `rustc 1.99.0 (b940084d7 2026-09-28)`, `cargo 1.99.0
  (5f94df478 2026-08-27)`. The repository has no `rust-toolchain` file, so
  this is the host's stable toolchain. Installed targets include
  `thumbv7em-none-eabihf`.
- Size tools on the node: `llvm-size` and `llvm-nm` from
  `/usr/lib/llvm/23/bin`. No `arm-none-eabi-size`. All figures come from
  `llvm-size -A` (per-section) summed with `awk`.
- Profile: the workspace `release` profile, unchanged.
- No dependencies added, no code changed.

## Commands

```sh
# (a) composition-core, release, thumbv7em-none-eabihf
cargo build -p composition-core --release --target thumbv7em-none-eabihf

# (b) the project check: the C-ABI staticlib, no_std
cargo build -p composition-ffi-staticlib --no-default-features \
    --features panic-handler --target thumbv7em-none-eabihf --release

# (c) host x86_64 reference
cargo build -p composition-core --release
cargo build -p composition-ffi-staticlib --release

# sizes
ls -l target/thumbv7em-none-eabihf/release/libcomposition_core.rlib \
      target/thumbv7em-none-eabihf/release/libcomposition_engine.a \
      target/release/libcomposition_core.rlib \
      target/release/libcomposition_engine.a
llvm-size -A -t <object or archive>
llvm-nm -S --size-sort -C <object>
# the staticlib was unpacked with: ar x libcomposition_engine.a
```

All four builds finished without warnings or errors.

## Section naming

`llvm-size -A` reports sections. In the tables, **.text** is the sum of
`.text*` sections, **.rodata** the sum of `.rodata*`, **.data** the sum of
`.data*` (including `.data.rel.ro`), **.bss** the sum of `.bss*`. For ARM the
unwind index `.ARM.exidx*` is listed separately. `.llvmbc` (embedded bitcode
in the archive's Rust-library objects) is not loaded code and is excluded
from the tables; it is why the archive file is much larger than its code.
The Berkeley format of `size` / `llvm-size` (no `-A`) folds `.rodata` into
"text"; the tables here do not.

## (a) `composition-core`, thumbv7em-none-eabihf, release

observed (host build, 2026-11-29): rlib file
`target/thumbv7em-none-eabihf/release/libcomposition_core.rlib` is
884,254 bytes, of which 835,668 bytes are `.rmeta` (compiler metadata, not
code).

observed (host build, 2026-11-29): the rlib holds one code object:

| Object | .text | .ARM.exidx | .rodata | .data | .bss |
|---|---:|---:|---:|---:|---:|
| `composition_core` (1 codegen unit) | 17,596 | 240 | 326 | 0 | 0 |

The generic `advise` function is not in this object. Generic code is
instantiated in the crate that uses it (see (b)). What this object holds of
the advise module is the non-generic part:

| Symbol (observed (host build, 2026-11-29)) | Size in bytes |
|---|---:|
| `composition_core::advise::clip_to_output` | 3,914 |
| `composition_core::advise::explain_layer` | 876 |
| `<Advice>::promoted` | 182 |
| `composition_core::advise::static_blocker` | 172 |
| `<Advice>::is_direct` | 104 |
| `<Advice>::layers` | 32 |

(`nm --size-sort` reports these in hex; converted here.
`planner::clip_to_output` is a separate copy of the same size, 3,914 bytes.
Symbol sizes are `.text` bytes of the function body, without unwind index.)

## (b) `composition-ffi-staticlib`, no_std + panic-handler, thumbv7em-none-eabihf, release

observed (host build, 2026-11-29): the archive
`target/thumbv7em-none-eabihf/release/libcomposition_engine.a` is
8,539,944 bytes and has 506 members, of which about 3.9 MB is `.llvmbc`.

observed (host build, 2026-11-29): section sizes of all members, by origin
(bytes). This is the whole archive, before any linker garbage collection:

| Members | Count | .text | .ARM.exidx | .rodata | .data | .bss |
|---|---:|---:|---:|---:|---:|---:|
| `composition_core` | 1 | 17,596 | 240 | 326 | 0 | 0 |
| `composition_ffi` | 3 | 47,400 | 384 | 6,866 | 0 | 0 |
| prebuilt `core` | 1 | 140,250 | 4,328 | 38,018 | 4 | 0 |
| `compiler_builtins` | 439 | 169,692 | 6,168 | 6,243 | 0 | 0 |
| other (61 hash-named members, 1 `composition_engine` member) | 62 | not split out | not split out | not split out | not split out | not split out |
| **Total, all 506 members** | 506 | 382,310 | 11,128 | 51,819 | 4 | 0 |

The "other" row is the difference between the total and the four listed
origins (about 7.4 kB `.text`); it was not broken down.

The archive contains the whole prebuilt `core` and `compiler_builtins`. A
linked program takes only the members and sections it references (and drops
the rest with `--gc-sections`). The archive totals therefore **overstate**
what a linked image contains. The size of a linked image is not measured.
Only the `composition_core` and `composition_ffi` rows are the project's own
code: about 65.0 kB `.text` together (17,596 + 47,400 = 64,996 bytes), plus 7,192
bytes `.rodata`.

The project's two own-code members hold the advise code. `composition_ffi`
instantiates the generic `composition_core::advise::advise` for the C
buffers type, so the planner search for advise is in its objects:

| Symbol (observed (host build, 2026-11-29)) | Size in bytes |
|---|---:|
| `composition_ffi::ce_advise` (exported C function) | 8,322 |
| `composition_ffi::ce_explain_layer` (exported) | 6,598 |
| `composition_core::advise::advise::<CBuffers, ce_advise closure>` | 5,544 |
| `ce_abi_check_advise` (exported) | 44 |
| `Search<advise::{closure#7}>::descend` | 2,516 |
| `Search<advise::{closure#6}>::descend` | 2,006 |
| `plan_into::<CBuffers, advise::{closure#7}>` | 3,038 |
| `plan_into::<WithTarget<CBuffers>, advise::{closure#6}>` | 3,114 |
| `composition_ffi::ce_advise::{closure#2}` | 1,362 |
| `composition_core::advise::clip_to_output` | 3,914 |
| `composition_core::advise::explain_layer` | 876 |
| `<WithTarget<CBuffers> as BufferLookup>::buffer_info` | 184 |
| `composition_core::advise::static_blocker` | 172 |

Sizes are `nm --size-sort -S` values (hex) converted to decimal; local
(`t`) and global (`T`) symbols are both listed. The rows are not meant to
be added up: the compiler's inlining choices move bytes between callers and
callees, and `ce_advise` / `ce_explain_layer` include whatever was inlined
into them. The sizes are for this compiler
version and this commit only. A different rustc will give different numbers.

For comparison in the same archive, the frame-planning path of the engine
(`plan_into::<Presentation, plan_frame closure>`) is 2,966 bytes, and
`ce_present` is 938 bytes. The advise path adds the two `plan_into`
instantiations and the larger `ce_advise` / `ce_explain_layer` bodies.

## (c) Host x86_64 reference, release

observed (host build, 2026-11-29): default features, `std`,
target `x86_64-unknown-linux-gnu`.

| Artefact | File size (bytes) | .text | .rodata | .data | .bss |
|---|---:|---:|---:|---:|---:|
| `target/release/libcomposition_core.rlib` | 873,394 | 14,958 | 278 | 120 | 0 |
| `target/release/libcomposition_engine.a` (staticlib, links `std`) | 23,499,298 | not measured | not measured | not measured | not measured |

The host rlib's `.rmeta` (835,668 bytes) is metadata, not code. The host
staticlib embeds the Rust standard library and its bitcode; its section
totals were not taken, so they are marked not measured. Its file size is not
a code-size claim.

## Reading the numbers

- The offered `composition-core` code is about 17.6 kB of `.text` and about
  0.3 kB of `.rodata` on thumbv7em-none-eabihf before linking
  (observed (host build, 2026-11-29)).
- A C consumer of `ce_advise` additionally gets the `composition_ffi`
  members (about 47.4 kB `.text`, 6.9 kB `.rodata` in the archive). These
  contain the whole C ABI, not only advise (observed (host build,
  2026-11-29)).
- Whether a given consumer's linked image grows by these amounts is not
  measured. Static data of `advise` (for example `DriverProfile` tables) was
  not separated from `.rodata` in the object sizes above and is not
  measured separately.
- Comparison with the size of libliftoff or any other implementation: not
  measured. No such build was made.

## Reproduce

Run the commands in "Commands" on a clean checkout of the commit above with
the same toolchain. Object names carry compiler hashes that will differ
between machines; the section sums and symbol sizes should match on the same
rustc and commit. A different compiler version can change them.
