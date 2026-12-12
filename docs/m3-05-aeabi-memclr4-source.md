# Which object supplies `__aeabi_memclr4` in the Zephyr R5F image (source study for M3-05)

Status: source read, written 2026-12-09. **This document claims nothing about the board or the real firmware link.** No
Zephyr image was built and no board was used. The prediction below comes from public sources. Since 2026-12-11 one map
has been read: that of the link probe `tests/board/am62p_r5f_m3_03_link`, re-read by `scripts/check-am62p-m3-03-link.sh`.
It confirms the prediction for the probe link (**observed**, see the Result line below). A second map has been read on
2026-12-12: that of the M3-03 image linked with B1 to B5 patched in a **scratch** yakogl copy
([`am62p-r5f-patch-trial-link-2026-12-12.md`](am62p-r5f-patch-trial-link-2026-12-12.md)); it gives the same supplier
(**observed**, on the host). That image is not the approved display path and was never run. For the M3-03 image built
with an unpatched yakogl the answer stays **not measured**, because yakogl's display drivers do not build for the
32-bit R5F ([`am62p-r5f-yakogl-gap.md`](am62p-r5f-yakogl-gap.md)). It stays so until a `zephyr.map` from a west build of
`tests/board/am62p_r5f` or an approved `tests/board/am62p_r5f_m3_03` has been read with the command in
[Confirmation](#confirmation-on-the-board-session).

It serves the open part of M3-05 in [`open-issues.md`](open-issues.md) ("which object supplied `__aeabi_memclr4`
(the map file was not inspected)"), item C3 of [`m3-05-evidence-checklist.md`](m3-05-evidence-checklist.md) and the
`memclr4` row of [`m3-03-session-procedure.md`](m3-03-session-procedure.md). Folding the result into `open-issues.md`
is a later item; that file is not changed here.

## Answer

- **Predicted provider (inferred):** the `compiler_builtins` member of the engine's own static library,
  `libcomposition_engine.a`, which defines `__aeabi_memclr4` as a **weak** symbol. The map should show it as
  `libcomposition_engine.a(compiler_builtins-<hash>.compiler_builtins.<hash>-cgu.<n>.rcgu.o)`, pulled in by a
  `composition_core`, `composition_ffi` or `core` member of the same library.
- **Why:** the only objects that call `__aeabi_memclr4` are the Rust objects in that library (GCC does not emit the
  call), the same library carries a definition, and GNU ld resolves it inside that archive before it reaches the C
  library at the end of Zephyr's link line. Details in [Resolution at link time](#resolution-at-link-time).
- **Other candidates:** picolibc also defines it (weak alias of `bzero`); libgcc does not; newlib (strong alias) is not
  shipped by the pinned SDK; Zephyr's own `lib/libc` and `arch/arm` do not.
- **Collision:** none is possible with the pinned toolchain: every definition that can reach this link is weak
  (read from source for each definition; the "no error" conclusion is inferred from the ELF weak-symbol rule). A
  `multiple definition` error would need two strong definitions.

## Tags and pins

- **read from source**: read by this item on 2026-12-09 in the file and lines named, from a shallow or sparse git
  fetch of the pin given. No code is copied here.
- **inferred**: concluded from what was read, or general GNU ld / ELF behaviour that was not re-read in binutils
  source (binutils was **not** read; see [Limits](#limits)).
- **observed** (always with a date): one host check of the Rust library, `nm` on a development host for
  `thumbv7em-none-eabihf`, run 2026-12-09; not the R5F target, not the Zephyr link, not a board.

| Source | Pin | Why this pin |
|---|---|---|
| Zephyr | tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` | pinned by [`zephyr-workspace.md`](zephyr-workspace.md); the revision of the 2026-11-30 build in [`m3-am62p-report.md`](m3-am62p-report.md) |
| Zephyr SDK (sdk-ng) | tag `v1.0.1`, commit `cb61ae18a0de934660d42c75f2d2e862ec96bd2c` | `SDK_VERSION` of Zephyr `v4.5.0`; pinned by the same page |
| GCC (zephyrproject-rtos/gcc) | commit `a165a0ca0fb1f8bea4daab480a54fa30be6f3a5d` (`gcc/BASE-VER` reads `14.3.0`) | the `gcc` submodule of sdk-ng `v1.0.1` |
| picolibc (zephyrproject-rtos/picolibc) | commit `01254932e8e81085817ed61fd858648584ffe37c` (`meson.build` version `1.8.10`) | the `picolibc` submodule of sdk-ng `v1.0.1` **and** the `picolibc` revision in Zephyr `v4.5.0` `west.yml` line 374: the same commit, so the toolchain copy and the module copy have the same source |
| newlib (sourceware newlib-cygwin) | tag `newlib-4.5.0`, commit `5e5e51f1dc56a99eb4648c28e00d73b6ea44a8b0` | reference only; not in the pinned SDK (below) |
| Rust (rust-lang/rust, `library/compiler-builtins`) | tag `1.99.0`, commit `b940084d7eb6a299eb4bfeb8e34901bc051e7ac4` (`library/Cargo.lock`: `compiler_builtins` 0.1.160) | rustc 1.99.0 built the library for the 2026-11-28 image ([`board-test-am62p-r5f.md`](board-test-am62p-r5f.md)) |

## Who references `__aeabi_memclr4`

| Referencer | Finding | Tag |
|---|---|---|
| GCC 14.3 Arm back end (the SDK's `arm-zephyr-eabi-gcc`, which compiles `ce_twoplane.c`, the scenes and Zephyr) | `gcc/config/arm/` contains no `__aeabi_mem*` emission; the only hit is a comment in `vxworks.h` line 150 about another toolchain's library. GCC clears memory with calls to `memset` | read from source (directory grep); "GCC calls `memset`" agrees with [`ci.md`](ci.md) (Arm GCC 14.2.1) and is inferred for 14.3 |
| clang | emits `__aeabi_memclr4` for the C backend ([`ci.md`](ci.md), [`twoplane-backend.md`](twoplane-backend.md)); not used by the Zephyr build, which uses the GNU toolchain | read from source (this repository's docs) |
| Rust objects in `libcomposition_engine.a` (LLVM code generation) | undefined `__aeabi_memclr`, `__aeabi_memclr4`, `__aeabi_memclr8`, `__aeabi_memset4` in members of `composition_ffi`, `composition_core` and `core` | observed 2026-12-09 on a development host (`nm` of a `thumbv7em-none-eabihf` build, rustc 1.100.1; not the R5F target; that `armv7r-none-eabihf` does the same is inferred) |

So in the Zephyr image the reference comes from the Rust library alone (inferred from the two rows above).

## Who defines it

| Candidate | Definition | Binding | Tag |
|---|---|---|---|
| Rust `compiler_builtins` (inside `libcomposition_engine.a`) | `library/compiler-builtins/compiler-builtins/src/arm.rs` lines 295-301: `__aeabi_memclr4` in the `intrinsics!` block, compiled for `target_arch = "arm"` (`src/lib.rs` lines 56-57) except Apple and MSVC; it forwards to `__aeabi_memset4` of the same crate | weak: `src/macros.rs` lines 12-14 (doc) and the `linkage = "weak"` attributes (for example line 249) on every non-Windows, non-Cygwin target | read from source |
| same, in the built library | members `...compiler_builtins...-cgu.177.rcgu.o` with `W __aeabi_memclr4`, `cgu.410` `W __aeabi_memclr8`, `cgu.291` `W __aeabi_memclr`, `cgu.319` `W __aeabi_memset4`, `cgu.276` `W memset`, `cgu.312` `W memcpy` (the numbers are of that build and will differ) | weak | observed 2026-12-09 on a development host (`nm`, `thumbv7em-none-eabihf`, rustc 1.100.1); for `armv7r-none-eabihf` with rustc 1.99.0 the 2026-11-27 entry of [`board-test-am62p-r5f.md`](board-test-am62p-r5f.md) records the same: "defines `__aeabi_memclr4` and `memcpy` as weak symbols, from compiler_builtins" |
| Rust `memset`/`memcpy` exported at all | bootstrap enables `compiler-builtins-mem` for every no-std target (`src/bootstrap/src/core/build_steps/compile.rs` lines 648-649); `armv7r-none-eabihf` is one, so the prebuilt `rust-std` carries unmangled weak `memset`/`memcpy` (`src/mem/mod.rs`, `#[mem_builtin]` lines 11-57) | weak | read from source; "armv7r is built that way" inferred |
| picolibc 1.8.10 (SDK copy and `modules/lib/picolibc`) | `newlib/libc/machine/arm/bzero.c` lines 33-38: `bzero` (from the generic `string/bzero.c`) with `__aeabi_memclr4`, `__aeabi_memclr8` and `__aeabi_memclr` as references to it; the file is in `srcs_machine` of `newlib/libc/machine/arm/meson.build` and in `CMakeLists.txt` of the same directory, and a machine file overrides the generic one (`newlib/libc/string/meson.build` lines 163-178) | weak: `__weak_reference` in `newlib/libc/include/sys/cdefs.h` (line 281: `__weak__` alias for GCC on ELF) | read from source |
| picolibc, neighbours | `aeabi_memset.c` lines 43-55 (`__aeabi_memset` weak, `__aeabi_memset4/8` weak references), `memcpy.c` lines 48-50 and `memmove.c` lines 42-44 (weak `__aeabi_memcpy*`, `__aeabi_memmove*`) | weak | read from source |
| libgcc (GCC 14.3, `libgcc/config/arm/`) | no `__aeabi_mem*` in any file of the directory (`bpabi.S`, `bpabi.c`, `lib1funcs.S`, `t-bpabi`, ...): libgcc supplies division, shifts and floating-point helpers, not memory helpers | none | read from source (directory grep) |
| newlib / newlib-nano | `newlib/libc/machine/arm/aeabi_memclr.c` lines 32-41 at `newlib-4.5.0`: `__aeabi_memclr4` and `__aeabi_memclr8` as plain `alias` of `__aeabi_memclr`, listed in `Makefile.inc` line 5 | **strong** | read from source. **Not in the pinned SDK:** sdk-ng `release-notes.md` lines 31-33 ("Picolibc is now the default and only C library", "Removed newlib and newlib-nano"); `configs/common.config` line 25 selects only `CT_LIBC_PICOLIBC` (the leftover `CT_LIBC_NEWLIB_NANO_TARGET_CFLAGS` in `configs/arm-zephyr-eabi.config` line 9 has no effect without newlib; inferred) |
| Zephyr `lib/libc` (minimal, common, picolibc glue, newlib glue) and `arch/arm` | no `__aeabi_mem*` anywhere in `lib/`, `arch/arm/` or `cmake/` at `v4.5.0`. The minimal libc has a strong `memset` (`lib/libc/minimal/source/string/string.c` line 347) but is not selected (next section) | none | read from source (grep) |

## Which C library the image uses

- `lib/libc/Kconfig` lines 78-83: `LIBC_IMPLEMENTATION` defaults to `PICOLIBC` (after the native-build case);
  `tests/board/am62p_r5f/prj.conf` and `tests/board/am62p_r5f_m3_03/prj.conf` select no libc. (read from source)
- `lib/libc/picolibc/Kconfig` lines 6-10 and 22-24: `PICOLIBC_USE_TOOLCHAIN` is the default when the toolchain says
  `TOOLCHAIN_HAS_PICOLIBC`; sdk-ng `cmake/zephyr/gnu/generic.cmake` line 33 sets it `ON` for the SDK's GNU toolchain.
  Then `lib/libc/picolibc/CMakeLists.txt` lines 21-25 add `picolibc.specs` instead of building the module.
  (read from source)
- So the 2026-11-28 and 2026-11-30 builds, which passed `lib/picolibc` in `ZEPHYR_MODULES`
  ([`board-test-am62p-r5f.md`](board-test-am62p-r5f.md) "Build"), most likely linked the SDK's prebuilt picolibc
  rather than the module (inferred: the `.config` of that build was not read). Both are picolibc commit `01254932`, so
  the question of `__aeabi_memclr4` has the same answer either way (inferred).

## Resolution at link time

Zephyr's link line (read from source, Zephyr `v4.5.0`):

1. `cmake/modules/kernel.cmake` line 236 makes the application a Zephyr library (`zephyr_library_named(app)`), and
   `CMakeLists.txt` lines 1099-1103 put the Zephyr libraries in `WHOLE_ARCHIVE_LIBS` (the kernel in
   `NO_WHOLE_ARCHIVE_LIBS` unless `CONFIG_KERNEL_WHOLE_ARCHIVE`).
2. `cmake/linker/ld/target.cmake` lines 127-131 wrap those in `--whole-archive` / `--no-whole-archive`.
3. `cmake/linker/ld/target.cmake` lines 145-154 and `cmake/linker/ld/linker_libraries.cmake` lines 5-6 and 31-32
   append the standard libraries **after** everything else: `-lc -lgcc` (the `c;rt;c` order applies only to
   `NEWLIB_LIBC`, lines 26-30).
4. The board tests add the engine with `target_link_libraries(app PRIVATE composition_engine)`
   (`tests/board/am62p_r5f_m3_03/CMakeLists.txt`), an imported static library.

What follows (inferred; GNU ld and CMake behaviour, not re-read in their sources):

- CMake emits a library's link dependencies after the original items, so `libcomposition_engine.a` comes after the
  whole-archive group and before `-lc -lgcc` from step 3. It is not inside `--whole-archive`.
- GNU ld scans an archive repeatedly until no member is added. The Rust members that the C code needs (the `ce_*`
  functions) are pulled first; their undefined `__aeabi_memclr4` is then satisfied by the `compiler_builtins` member of
  the **same** archive, before ld reaches `libc.a`.
- ld does not extract an archive member to replace a symbol that is already defined, even weakly. So picolibc's
  `bzero.c` member is not pulled for `__aeabi_memclr4`. If it is pulled for another reason (a call to `bzero`), both
  definitions are weak, the first one in link order (the Rust one) is kept, and there is no error.
- Had the engine been linked inside `--whole-archive`, every Rust member would be included; the result is the same
  (the Rust weak definition comes first; picolibc's member is still not needed).
- libgcc cannot take part: it has no definition.

### Collision table (inferred from the bindings read above)

| Providers that could meet in one link | Result |
|---|---|
| Rust (weak) + picolibc (weak) | no error; first in link order wins (Rust, in Zephyr's order) |
| Rust (weak) + newlib (strong), only if a toolchain with newlib is used (not SDK 1.0.1) | no error if both members are linked: the strong one wins. If newlib's `aeabi_memclr.o` is never pulled (the usual case, since the symbol is already defined), Rust's wins |
| Rust (weak) + a second Rust staticlib (weak) | no error; first wins |
| Rust + libgcc | libgcc has none |
| two strong definitions | the only case with `multiple definition`; none of the sources read gives a second strong one |

### Side effect worth checking in the same map (inferred)

The same argument applies to `memset` and `memcpy`: the engine library carries weak `memset` and `memcpy`
(`compiler-builtins-mem`, above) and sits before `-lc`. GCC-compiled Zephyr and application code calls `memset` and
`memcpy`; if those are still undefined when ld reaches `libcomposition_engine.a`, the Rust copies are taken for the
**whole** image and picolibc's are not linked. This is what [`ci.md`](ci.md) records for the CI stub image with GCC.
It changes which `memset` the Zephyr kernel runs, so the map check below lists both. Not measured.

## Confirmation on the board session

Run on the build host after the west build of the M3-03 image, before the board run, with `B` the west build
directory (the same step as [`m3-03-session-procedure.md`](m3-03-session-procedure.md) §8 "Tools for the session", row
`memclr4`, and checklist C3):

```sh
python3 -I scripts/map-symbol-provider.py "$B/zephyr/zephyr.map" \
    __aeabi_memclr4 __aeabi_memclr8 __aeabi_memclr __aeabi_memset4 bzero memset memcpy
"$ZEPHYR_SDK_INSTALL_DIR/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi-nm" "$B/zephyr/zephyr.elf" \
    | grep -E ' (__aeabi_memclr4|bzero|memset|memcpy)$'
```

Expected if this study is right (not measured):

- `SYMBOL __aeabi_memclr4: libcomposition_engine.a(compiler_builtins-...rcgu.o)` with a `pulled in by` line naming a
  `composition_core`, `composition_ffi` or `core` member of the same library; no `DUPLICATE` line for it.
- `nm` prints `W __aeabi_memclr4` (weak).
- `bzero` absent, or from `libc.a` without being the provider of `__aeabi_memclr4`.
- `memset` and `memcpy`: from `libcomposition_engine.a(compiler_builtins-...)` (the side effect above) or from
  `libc.a`; whichever it is, record it.

A different provider (picolibc's `bzero.c` member) would mean the link order or the CMake placement is not what is read
above; record it and do not adjust this prediction afterwards.

Result: **not measured** for the M3-03 image with an unpatched yakogl (its display drivers do not build for the R5F, see
[`am62p-r5f-yakogl-gap.md`](am62p-r5f-yakogl-gap.md)). The link probe's map and the map of the scratch-patched M3-03
image were read and both confirm the provider, **observed** (next two paragraphs).

Confirmation (link probe, 2026-12-11): **observed**, for the link probe only. In the map of the probe link (stub
hardware layer, not the M3-03 image), `__aeabi_memclr4` is supplied by
`libcomposition_engine.a(compiler_builtins-...cgu.131.rcgu.o)`, referred to by the `composition_core` member of the
same library. This agrees with the prediction above. The lines and the output-section entry are in
[`tests/board/am62p_r5f_m3_03_link/README.md`](../tests/board/am62p_r5f_m3_03_link/README.md), section "Who supplies
`__aeabi_memclr4`". The map of the M3-03 image itself is still **not measured**: yakogl's display driver objects may
change the link, so the probe result does not replace it.

Confirmation (M3-03 image, scratch-patched yakogl, 2026-12-12): **observed**, on the host, from that image's
`zephyr/zephyr.map` as recorded in
[`am62p-r5f-patch-trial-link-2026-12-12.md`](am62p-r5f-patch-trial-link-2026-12-12.md) (section "`__aeabi_memclr4`
(M3-05)"). `scripts/map-symbol-provider.py` names `libcomposition_engine.a(compiler_builtins-...cgu.131.rcgu.o)` as the
supplier, pulled in by the `composition_core` member (`cgu.0`) of the same library, with no `DUPLICATE` line. This
**matches** the link probe's supplier and the prediction. `libyakogl_drivers.a` also carries a weak `compiler_builtins`
copy, but it comes after the engine library in the map's `LOAD` order and none of its `compiler_builtins` members is
linked. Caveats: the image was built with B1 to B5 patched in a scratch copy of yakogl (B5 only stubbed so that it
links), so it is not the approved display path; a build with the approved yakogl may differ, for example in link order.
It was not run on a board. The M3-03 image with an unpatched yakogl is still **not measured**.

Confirmation at a newer yakogl (2026-12-12): **observed**, on the host, in a scratch copy of yakogl `main` at
`686abdc82c3d466482f9967b96ca2a3e1ad8cba1` with B1 to B5 patched, as recorded in the section "Rerun at yakogl
`686abdc8` (2026-12-12)" of [`am62p-r5f-yakogl-patch-trial.md`](am62p-r5f-yakogl-patch-trial.md). The image linked
(exit status 0, no undefined reference), and `scripts/map-symbol-provider.py` on its `zephyr/zephyr.map` names the
`compiler_builtins` member of `libcomposition_engine.a` as the supplier of `__aeabi_memclr4`, pulled in by the
`composition_core` member (`cgu.0`) of the same library. This **matches** the earlier scratch-patched link above. The
rerun records the symbol, supplier and puller (member hashes elided there); it does not say whether a `DUPLICATE` line
is absent, so that is **not measured** for this rerun. Same caveats: scratch copy, B5 only stubbed, not run, not for
the board. The unpatched or approved M3-03 build is still **not measured**.

## Limits

- The probe's link is **observed** from its map (section above): the link probe `tests/board/am62p_r5f_m3_03_link`
  (stub hardware layer) names `libcomposition_engine.a(compiler_builtins-...)` as the provider of `__aeabi_memclr4`.
  The map of the scratch-patched M3-03 image (2026-12-12, host) gives the same supplier (**observed**), but that image
  used a scratch-patched yakogl and is not the approved build. With an unpatched yakogl the M3-03 image cannot link
  ([`am62p-r5f-yakogl-gap.md`](am62p-r5f-yakogl-gap.md)) and no map exists, so for the approved build the answer stays a
  prediction (two maps make it likelier, not measured). No `.config` of an M3-03 image was read.
- The host `nm` was for `thumbv7em-none-eabihf` with rustc 1.100.1, not `armv7r-none-eabihf` with rustc 1.99.0 (that
  target was not installed on the host). Member names and numbers differ per build.
- GNU binutils (archive scanning, weak resolution) and CMake (link-line ordering) were **not** read in source; the
  statements about them are general behaviour and tagged inferred.
- The SDK's prebuilt `libc.a` was not downloaded; that it is built from the picolibc commit above with the machine
  files read is inferred from sdk-ng's submodule pin and `configs/common.config`.
- No code from any of these projects is copied into this repository.
