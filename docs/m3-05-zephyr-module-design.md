# M3-05 design: the engine as a Zephyr module

Date: 2026-11-29. A design note. It adds no `zephyr/module.yml`, no CMake file and no Cargo change. Nothing here was built or run for this note. Every statement has a tag:

- **read from source**: read in a file of this repository; the file is named.
- **inferred**: a conclusion from what was read, or a general fact about Zephyr, CMake or the Rust toolchain that this repository does not state. It needs a check.

The private showcase was not read and is not described. Where its build must choose, this note names the choice (section 7) and does not make it.

Related: [m3-05-firmware-link-plan.md](m3-05-firmware-link-plan.md) (what M3-05 must show and which checks), [zephyr-workspace.md](zephyr-workspace.md) (the pinned workspace), [ci.md](ci.md) (the `arm-backend` job).

## 1. The question

A downstream Zephyr firmware wants the engine as a **module**: it lists this repository in its `west.yml`, and its own `CMakeLists.txt` gets `libcomposition_engine.a`, the C header and the two-plane backend without knowing the paths inside this repository. Today the repository offers no such thing. [read from source: `git ls-files` has no `zephyr/module.yml`; the only `Kconfig` files are under `tests/board/`]

## 2. What the repository has today

| Item | Where | Tag |
| --- | --- | --- |
| Static library `libcomposition_engine.a`: crate `composition-ffi-staticlib`, `[lib] name = "composition_engine"`, `crate-type = ["staticlib"]` | `crates/composition-ffi-staticlib/Cargo.toml` | read from source |
| Features: `std` (default); `panic-handler` adds a halting `#[panic_handler]` when `std` is off | same; `crates/composition-ffi-staticlib/src/lib.rs` | read from source |
| The C header | `crates/composition-ffi/include/composition_engine.h` (there is no top-level `include/` directory) | read from source |
| The header includes only `<stdbool.h>`, `<stddef.h>`, `<stdint.h>`, and has `extern "C"` guards for C++ | `composition_engine.h` lines 15 to 24 | read from source |
| The two-plane backend in C, compiled by the firmware: `backends/twoplane/ce_twoplane.c`, `ce_twoplane.h`. The source includes `<stddef.h>` only; the header includes `<composition_engine.h>` | `backends/twoplane/` | read from source |
| The port (`struct ce_twoplane_hw`, `irq_lock`, `irq_unlock`, vsync callback) is firmware code | `backends/twoplane/ce_twoplane.h`; example `tests/board/am62p_r5f/src/hw_am62p.c` | read from source |
| The library has no registry dependencies: its dependency tree is `composition-ffi` and `composition-core`, both in the workspace | `cargo tree --locked --offline -p composition-ffi-staticlib --no-default-features -e normal`, run for this note | read from source (command output) |
| No `rust-toolchain` file, no `.cargo/` directory. The workspace says `rust-version = "1.83"` | repository root; `Cargo.toml` | read from source |
| Two thumb/arm targets are built in CI: `thumbv7em-none-eabihf` and `armv7r-none-eabihf`, by `scripts/check-arm-link.sh` (job `arm-backend`) | `docs/ci.md` | read from source |

The task text calls the header `include/composition_engine.h`. In this tree it is `crates/composition-ffi/include/composition_engine.h`. This note uses the second path. [read from source]

## 3. How `tests/board/am62p_r5f` takes the engine now

All of this is in `tests/board/am62p_r5f/CMakeLists.txt` and `prj.conf`. [read from source]

1. The app finds the repository by `HWLAYER_ROOT`, three directories above the app. It does not use west module resolution.
2. `CE_RUST_TARGET` is fixed to `armv7r-none-eabihf`. The cargo target directory is `${CMAKE_BINARY_DIR}/cargo`.
3. A custom target `composition_engine_build` runs `cargo build --locked --release -p composition-ffi-staticlib --no-default-features --features panic-handler --target armv7r-none-eabihf --target-dir ...` in `HWLAYER_ROOT`. It declares the library as `BYPRODUCTS` and runs at every build, so cargo decides whether anything changed.
4. An imported static library `composition_engine` points to the `.a` and depends on that target. `target_link_libraries(app PRIVATE composition_engine)`.
5. The app lists `backends/twoplane/ce_twoplane.c` as one of its own sources, by path.
6. Include directories: `src`, `backends/twoplane`, `crates/composition-ffi/include`, by path.
7. `prj.conf` sets `CONFIG_FPU=y` and `CONFIG_FP_HARDABI=y` to match the hard-float Rust target, `CONFIG_MAIN_STACK_SIZE=16384`, `CONFIG_WATCHDOG=n`, a RAM console and no UART.
8. The board, the SoC, the DSS driver and the demo module come from `ZEPHYR_MODULES` given on the `west build` command line; none of them is in this repository. [read from source: comment at the top of `CMakeLists.txt`; `docs/board-test-am62p-r5f.md` lines 50 and 63]
9. The start-up calls `CE_ABI_CHECK()` before the scenes. [read from source: `tests/board/am62p_r5f/src/scenes.c` line 213] The older plan note says the board test has no such call; that is out of date at this tip.

What is missing for a downstream firmware, compared with a module [inferred]:

- The build rule, the include path and the backend source are written in the app, not in a reusable place. A second firmware copies them.
- The target is fixed in the CMake file; the thumbv7em case exists only in CI.
- Nothing ties the header, the library and `ce_twoplane.c` to one commit, except that they come from the same checkout.

## 4. The module layout

Zephyr finds a module from a `zephyr/module.yml` at the module's root, and the `west.yml` of the firmware lists the project. [inferred: general Zephyr fact. `docs/zephyr-workspace.md` shows the workspace layout but does not describe the module format.]

A minimal shape, **not added by this item**:

```text
<repo root>/
  zephyr/
    module.yml        # name: hwlayer-manager; build: cmake: zephyr, kconfig: zephyr/Kconfig
    CMakeLists.txt    # the cargo rule and the imported library (section 5)
    Kconfig           # CONFIG_COMPOSITION_ENGINE and its choices (section 7)
  crates/composition-ffi/include/composition_engine.h
  backends/twoplane/ce_twoplane.[ch]
```

Points that affect the layout [inferred]:

- With `build: cmake: zephyr`, Zephyr runs `zephyr/CMakeLists.txt` of the module for every firmware that has the module in its `west.yml`. A `Kconfig` option should guard everything in it, so that a firmware that lists the repository but does not use the engine pays nothing.
- `module.yml` can name `cmake: <dir>` and `kconfig: <file>` separately. Whether to keep them under `zephyr/` or at the root is a decision (D1).
- The module root is the repository root, because the library is built from the workspace (`Cargo.toml`, `Cargo.lock`, `crates/`). A west checkout must contain the whole repository; sparse checkout of `backends/twoplane` alone does not work. [inferred from `cargo build -p` in section 3, point 3]
- The `module.yml` does not need to say where the header is. The CMake rule exports the include directories.

## 5. The CMake rule

The rule has the same parts as `tests/board/am62p_r5f/CMakeLists.txt`, in a module and with the target chosen from Zephyr's configuration. This is a description, not a file to add. [inferred]

1. **Target.** Map the Zephyr architecture to the Rust target:

   | Zephyr config | Rust target | C flags the Zephyr toolchain already sets |
   | --- | --- | --- |
   | Cortex-R5 (`CONFIG_CPU_CORTEX_R5`) | `armv7r-none-eabihf` | `-mcpu=cortex-r5`, hard float when `CONFIG_FP_HARDABI=y` |
   | Cortex-M7 (`CONFIG_CPU_CORTEX_M7`) | `thumbv7em-none-eabihf` | `-mcpu=cortex-m7`, hard float when `CONFIG_FP_HARDABI=y` |

   The two targets are the two that CI builds with the same flags. [read from source: `docs/ci.md`] The mapping above is an inference about Zephyr's Kconfig names. A soft-float firmware needs a soft-float Rust target, which CI does not build (D4).

2. **Build.** A custom target runs `cargo build --locked --release -p composition-ffi-staticlib --no-default-features --features panic-handler --target <rust target> --target-dir <binary dir>/cargo` in the repository root. `BYPRODUCTS` is the library path. `USES_TERMINAL` and `VERBATIM` as in the board test. [read from source: `tests/board/am62p_r5f/CMakeLists.txt`; the flags are the ones in `scripts/check-am62p-r5f-elf.sh` and `scripts/check-ffi-r5f-link.sh`]

3. **Import.** An imported static library `composition_engine` with `IMPORTED_LOCATION` the `.a`, `add_dependencies` on the custom target. Linked into Zephyr's `app` or the `zephyr_interface` library (D2). [inferred]

4. **Include path.** Export `crates/composition-ffi/include` (and `backends/twoplane` if the backend is part of the module) as `INTERFACE` include directories of the imported library. In Zephyr this is also possible with `zephyr_include_directories`. Which one to use is D2. [inferred]

5. **Backend source.** `backends/twoplane/ce_twoplane.c` is built by the firmware, "built by the firmware that uses it". [read from source: `backends/twoplane/Cargo.toml` comment, as quoted in the plan note] In a module this is `zephyr_library_sources(...)` behind a second Kconfig option, because a firmware with another backend does not want it. The port (`struct ce_twoplane_hw`) stays in the firmware. (D3)

6. **Out of the Zephyr build tree.** The cargo target directory goes under `${CMAKE_BINARY_DIR}`, not into the repository; the same as the board test. Nothing is written into the module's own tree. [read from source: `CMakeLists.txt`; `scripts/check-am62p-r5f-elf.sh` uses `CARGO_TARGET_DIR` when set, else `target`]

7. **Cargo needs to find the toolchain.** `cargo` and the installed Rust target must be on the build host. Zephyr's SDK does not bring Rust, and `docs/zephyr-workspace.md` lists no Rust tool in its host tools or steps. [read from source: `docs/zephyr-workspace.md`, "Host tools needed"] So `scripts/prepare-zephyr.sh` does not prepare it today (D6).

## 6. The two things a firmware must still provide

### 6.1 The panic handler

- `--features panic-handler` defines `#[panic_handler] fn panic(...) -> ! { loop {} }` when `std` is off. A panic therefore hangs the core. [read from source: `crates/composition-ffi-staticlib/src/lib.rs`]
- The feature is for "bare-metal C programs that link this library and contain no other Rust code". A firmware with another Rust library must depend on `composition-ffi` (an `rlib`) from that library instead, to have one copy of `core` and one handler. [read from source: `crates/composition-ffi-staticlib/Cargo.toml`, `crates/composition-ffi/Cargo.toml` comment]
- So the module can offer only the first route. The second route is a Rust dependency, not a CMake rule, and the module cannot cover it. (D5)
- A hang is silent without a watchdog. The board test turns the watchdog off. [read from source: `prj.conf`] What a production firmware does on a panic (halt, reset, log) is open: the staticlib's handler has no hook. A different behaviour needs a code change in the crate (D5).

### 6.2 Runtime symbols

What the link needs beyond the library and the backend [read from source unless marked]:

- **`__aeabi_memclr4`** with clang, or `memset` with GCC, for `ce_twoplane.c`. In CI the library's `compiler_builtins` defines it (weak) and the image gets that definition; with GCC, `-lgcc` follows as a fallback. [`docs/ci.md`, "Where `__aeabi_memclr4` comes from"; `scripts/check-arm-link.sh`]
- **Other `memcpy`, `memset`, `__aeabi_*`** from `compiler_builtins` in the library. A Zephyr image also has its own libc (picolibc, in the module list the board test passes: `$M/lib/picolibc`) and libgcc. Two definitions of the same symbol are possible; a weak one loses to a strong one without a message. Which wins is not observed. [read from source for the module list: `docs/board-test-am62p-r5f.md` line 63; the rest inferred] The plan's check C3 records it.
- **No `malloc`, no global allocator, no `alloc` crate.** The core is `no_std` and allocation-free; the FFI crate takes caller-provided storage; `ce_twoplane.c` has no `<stdlib.h>`. [read from source: `crates/composition-core/src/lib.rs`, `crates/composition-ffi/src/lib.rs`, `ce_twoplane.c`] A Zephyr heap is not needed for the engine. A check of the final ELF for `__rust_alloc` is the proof (plan check C4).
- **No unwinding.** The host links with `-nostdlib` and `--gc-sections`, and `check-arm-link.sh` fails on any undefined symbol, so no `rust_eh_personality` or `_Unwind_*` is undefined for the two CI targets. [read from source: `scripts/check-arm-link.sh`, `scripts/check-am62p-r5f-elf.sh`] Zephyr's own link line differs; this is not yet shown there.
- **The full list for the Zephyr link** does not exist yet. A script that lists the undefined symbols of the staticlib (`scripts/list-ffi-staticlib-symbols.sh`) is being written by another item of the plan; it is not in this tree at this tip. [read from source: no such file in `scripts/`]
- **A start-up that enables the FPU** when the library is hard-float. The CI stub start-up does not, since nothing runs; the Zephyr one does with `CONFIG_FPU=y`. [read from source: `docs/ci.md` for the stub; `prj.conf`. The Zephyr behaviour is inferred.]
- **Stack.** The board test sets 16 KiB for the main thread, because `ce_present` and `ce_poll_event` run there. It is a setting, not a measurement. [read from source: `prj.conf`] A module should not decide it; it can document it (D7).

## 7. Comparison

| | `tests/board/am62p_r5f` now | A module (this design) |
| --- | --- | --- |
| Where the rule lives | in the app's `CMakeLists.txt` | in the repository, once |
| How the repository is found | `HWLAYER_ROOT`, three levels above the app | the west module path |
| Rust target | fixed `armv7r-none-eabihf` | from the Zephyr CPU config (two targets); soft float open |
| Include path | by path in the app | exported by the module |
| Backend source | listed by path in the app | a module option; the port stays in the firmware |
| cargo flags | in the app | in the module, the same flags |
| Which commit | the checkout of the board test | the commit the firmware's `west.yml` pins |
| Reached by a firmware outside this repository | no | yes |
| Checked in CI | no; the host link scripts are separate from it (not wired in CI) | not yet; a module has no CI check |

CI status: `scripts/check-arm-link.sh` is in the `arm-backend` job; `check-am62p-r5f-elf.sh` and `check-ffi-r5f-link.sh` are host scripts, and whether CI runs them is not stated in `docs/ci.md` at this tip. [read from source: `docs/ci.md`; absence is the claim]

## 8. Open decisions

Not made here. Each needs an owner.

| ID | Decision | Notes |
| --- | --- | --- |
| D1 | Does this repository carry the module files (`zephyr/module.yml`, `CMakeLists.txt`, `Kconfig`), or does each firmware keep the rule in its own tree? | A code change; outside this note. The cost of "each firmware" is the copy in section 3. |
| D2 | Which CMake form: imported library with `INTERFACE` includes, or `zephyr_library` with `zephyr_include_directories`? | Affects whether the include path leaks to all of the firmware. |
| D3 | Is `ce_twoplane.c` part of the module, or does the firmware keep compiling it? | The port is the firmware's in both cases. |
| D4 | Which CPU configurations are supported, and is soft float supported? | CI covers two hard-float targets only. |
| D5 | Panic behaviour of a production firmware, and the route for a firmware with its own Rust code. | The `panic-handler` feature halts; there is no hook. |
| D6 | Who installs the Rust toolchain and the targets on the build host, and which version is pinned? | `docs/zephyr-workspace.md` pins Zephyr, the SDK and west only. The workspace has `rust-version = "1.83"` and no toolchain file. |
| D7 | Stack size and who measures it. | The 16 KiB is unmeasured. |
| D8 | Offline builds. | The engine library has no registry crates today, so no network is needed for it; `--locked` still needs `Cargo.lock`. If a dependency is added, vendoring becomes a question. |
| D9 | Is a CI check wanted that a firmware-shaped build of the module works? | A host check without Zephyr already exists in part (`check-am62p-r5f-elf.sh`). A Zephyr build in CI needs the workspace and the board modules. |
| D10 | Does the header move to a top-level `include/`? | Today it is `crates/composition-ffi/include/`. Moving it changes every script that names the path. |

## 9. What is not shown

- That a module built this way links in Zephyr. No module file exists and none was built.
- That the Zephyr link has no undefined symbol, no duplicate runtime symbol and no allocator symbol (plan checks C2 to C4). Only the CI and host-script links show that, for stub images.
- Anything about running on the board.
