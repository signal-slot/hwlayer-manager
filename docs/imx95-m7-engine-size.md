# Engine size on the Cortex-M7: host build measurement

Measurement date: 2026-11-29. Git commit measured: `67c1cb673bc7597d8334e266ed1c16f1b452459f`
(working tree clean). Toolchain: `rustc 1.99.0 (b940084d7 2026-09-28)`, LLVM
tools `llvm-size`/`llvm-nm` 23.1.6 (distribution package, not rustup's). No
`arm-none-eabi-*` tool was on this host, so `scripts/check-arm-link.sh` used its
clang + lld route.

**This is a host build measurement.** Nothing ran on a board, in an emulator or
anywhere else. Runtime stack use and heap use are **not measured**. No
timing, no hardware result and no claim about the Verdin iMX95 is made here.
Every size row below is tagged **measured (host build, 2026-11-29)**; the
M7 memory sizes are **read from source** in
[`imx95-m7-memory-map.md`](imx95-m7-memory-map.md), not re-read here.

## Commands

```
cargo build -p composition-ffi-staticlib --no-default-features \
    --features panic-handler --target thumbv7em-none-eabihf --release \
    --target-dir <scratch dir>
llvm-size -t libcomposition_engine.a          # Berkeley, per archive member
llvm-size -A libcomposition_engine.a          # SysV, summed per crate by a small python3 -I script
scripts/check-arm-link.sh <scratch dir>/armlink
llvm-size -A <scratch dir>/armlink/cortex-m7/image.elf
llvm-nm -S --size-sort -C <scratch dir>/armlink/cortex-m7/image.elf
```

`check-arm-link.sh` builds its own copy of the staticlib in the repository's
`target/` (the same cargo command, same features), so its image does not use
the library built above; both come from the same commit and toolchain. Neither
script nor crate was changed.

## 1. Static library (`libcomposition_engine.a`)

File size: 8,569,352 bytes (measured (host build, 2026-11-29)). This is an
archive, not a memory footprint: it carries the whole of `core` and
`compiler_builtins` as separate members, unreferenced code included, plus
embedded LLVM bitcode (`.llvmbc`, about 3.9 MB), which is never loaded.

Loadable section bytes per crate, from `llvm-size -A` summed over archive
members (measured (host build, 2026-11-29); `.ARM.*`, `.debug*` and the
`.llvmbc`/`.llvmcmd` sections are left out):

| Crate | .text | .rodata | .data | .bss |
|---|---:|---:|---:|---:|
| `composition_core` | 26,002 | 493 | 0 | 0 |
| `composition_ffi` | 47,694 | 8,922 | 0 | 0 |
| `composition_engine` (the staticlib stub) | 6 | 0 | 0 | 0 |
| **composition symbols subtotal** | **73,702** | **9,415** | **0** | **0** |
| `core` | 140,250 | 38,018 | 4 | 0 |
| `compiler_builtins` | 169,692 | 6,243 | 0 | 0 |
| two crates not named in the member file names (hash-only members) | 7,366 | 366 | 0 | 0 |

Read the composition rows with care: they are pre-link, with no garbage
collection. `composition_ffi` includes the code of every exported entry point
and its generics. The linked image below is the useful number. The
hash-named members are probably `compiler_builtins` helpers (inferred); the
split between them was not examined.

## 2. Linked minimal image (`scripts/check-arm-link.sh`, Cortex-M7)

The script linked `ce_twoplane.o`, `start.c`, `main.c` and the staticlib with
`-nostdlib`, `--gc-sections` and `backends/twoplane/arm/cortex-m7.ld`. It
reported `__aeabi_memclr4` defined and no undefined symbol (measured (host
build, 2026-11-29)). Section sizes of `image.elf`:

| Section | Bytes | Notes |
|---|---:|---|
| `.text` (code + `.rodata`, one output section in that linker script) | 26,112 | 25.5 KiB |
| `.ARM.exidx` | 16 | |
| `.data` | 0 | |
| `.bss` | 28,744 | 28,672 of it is `storage` in `main.c` |

Flash-side footprint (`.text` + `.ARM.exidx` + `.data`): 26,128 bytes. RAM-side
(`.data` + `.bss`): 28,744 bytes. Debug sections exist in the ELF but are not
loaded.

Largest symbols by `llvm-nm -S --size-sort` (measured (host build, 2026-11-29);
`t`/`T` code, `b` bss; the anonymous `.Lanon` entry is a read-only data blob
of the FFI crate):

| Size (bytes) | Symbol |
|---:|---|
| 28,672 (0x7000) | `storage` (`b`): the engine instance buffer `CE_ENGINE_SIZE`, defined in the check's `main.c` |
| 7,248 (0x1c50) | `.Lanon.…` (`t`, a data blob of the FFI crate) |
| 2,748 (0xabc) | `Presentation::readiness_failed` |
| 1,776 (0x6f0) | `composition_ffi::capabilities_from` |
| 1,442 (0x5a2) | `Presentation::check_readiness_failed` |
| 1,410 (0x582) | `compiler_builtins::mem::memmove` |
| 1,288 (0x508) | `Presentation::reset` |
| 1,258 (0x4ea) | `core::str::count::do_count_chars` |
| 812 (0x32c) | `Presentation::latched` |

(Top of the tool's size-sorted list, shown largest first; sizes are the tool's hex values.)

The 28,672-byte `storage` is a buffer the check's `main.c` reserves; it is a
choice of that test program, not a measured need of the engine. The engine's
true minimum buffer size is not measured here.

## 3. Against the M7 memory map

Sizes from [`imx95-m7-memory-map.md`](imx95-m7-memory-map.md) (read from
source, Zephyr `nxp_imx95_m7.dtsi`): ITCM 256 KiB at M7 `0x0`, DTCM 256 KiB at
`0x20000000`. That document records no OCRAM node for the M7 and finds no
source that grants the M7 the OCRAM at `0x204C0000` (96 KiB); OCRAM is
therefore not counted as M7 memory here.

| Item | Bytes | ITCM (262,144) | DTCM (262,144) |
|---|---:|---:|---:|
| Linked image flash-side (`.text`+`.ARM.exidx`) | 26,128 | 10.0 % | n/a |
| Linked image RAM-side (`.bss`, with the 28,672-byte test buffer) | 28,744 | n/a | 11.0 % |

These are ratios of two numbers, one host-measured and one read from source.
Whether the code placed there would fit in a real Zephyr image (kernel,
drivers, the DPU driver, the resource table and stacks also need TCM) is
**not measured**. This image has no RTOS, no display driver and no printk. The
check's linker script uses a flash window at `0x08000000` that belongs to no
particular board ([`check-arm-link.sh`](../scripts/check-arm-link.sh) says so),
so the section addresses in the ELF are not i.MX95 addresses.

## What is not claimed

- No runtime or hardware result: nothing was loaded, booted or executed.
- Runtime stack depth and heap use were not measured; the engine in this
  configuration takes its storage from the caller and the staticlib has a
  panic handler only.
- The Zephyr application (`tests/board/imx95_m7_engine/`) was not built for
  this note; its size is not stated.
- Size depends on the compiler version and flags; other toolchains give other
  numbers.
