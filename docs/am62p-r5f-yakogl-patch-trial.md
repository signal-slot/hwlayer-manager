# M3-03 R5F image with B1 to B4 patched in a scratch yakogl copy (host trial)

Host trial, 2026-12-12. This records what happens to the M3-03 image
([tests/board/am62p_r5f_m3_03](../tests/board/am62p_r5f_m3_03/README.md))
when the four build blockers B1 to B4 of
[docs/am62p-r5f-yakogl-gap.md](am62p-r5f-yakogl-gap.md) are patched in a
scratch copy of yakogl. It answers "what comes after B4?".

**Read this first:**

- The patched yakogl is a local scratch copy. It is **not yakogl `main`**,
  and nothing here was sent upstream. This repository holds no yakogl patch.
  The changes are described in prose below, with short excerpts.
- The image was built and linked on the host only. **It was not run**, on a
  board or anywhere else. No display or timing result follows from it.
- No file of this repository other than this one was changed. The build used
  `tests/board/**` as it is on `main`.

Tags:

- **observed (2026-12-12)**: a command run on 2026-12-12 on this
  repository's build host.
- **read from source**: read in yakogl at the commit below, or in this
  repository.
- **inferred**: a conclusion drawn from the above.

## Inputs

Observed (2026-12-12):

- yakogl: <https://github.com/signal-slot/yakogl>, branch `main` at commit
  `6fe487a461839d30317d30eb48ab79c920c003fd` (committed 2026-12-10). It was
  cloned into the machine's dependency cache and left unchanged. The scratch
  copy is a second `git clone` of that clone, checked out at the same commit,
  in the task's temporary directory.
- The gap study cites yakogl `cff840fa56bc`. `git diff --stat
  cff840fa56bc 6fe487a46183` over `driver/zephyr`, `driver/rust/include`,
  `driver/rust/src/env.rs`, `driver/rust/src/ffi`, `driver/rust/src/mmio.rs`
  and `driver/drivers` is empty. So every yakogl line the gap study cites
  is the same at the trial's commit.
- Zephyr `v4.5.0` (`git describe --tags` of the workspace), west v1.5.0,
  Zephyr SDK 1.0.1 (`arm-zephyr-eabi-gcc` 14.3.0), rustc and cargo 1.100.1
  with the `armv7r-none-eabihf` target installed.
- This repository at the base of this branch,
  `a94a7395cbc0` (M3-03 README Build section with the build guard).

## Changes in the scratch copy

Each change is the smallest one that let the build go further. The yakogl
`file:line` references are to the trial's commit, before the change.

### B1. Kconfig: drop `depends on ARM64`

`driver/zephyr/Kconfig.am62p:58` (`YAKOGL_DRV_DSS_AM62P`) and `:81`
(`YAKOGL_DRV_DSI_CDNS_J721E`): the line `depends on ARM64` was deleted.

Why it was deleted and not rewritten as `depends on ARM64 || CPU_CORTEX_R5`
(read from source): the build guard in
`tests/board/am62p_r5f_m3_03/CMakeLists.txt` stops the configuration if
`Kconfig.am62p` has any line matching `^[ \t]*depends on .*ARM64`. That
guard would still match the `||` form, so the item's "drop" wording was
followed. An upstream change that keeps an architecture dependency must
avoid the word `ARM64` on that line, or the guard needs to be changed in
this repository. Inferred: CMake still stops any architecture other than
arm64 and Cortex-R5 (B2 below), so deleting the line does not let the
driver build on other targets.

### B2. CMake: accept the Cortex-R5 and pick `armv7r-none-eabihf`

`driver/zephyr/CMakeLists.txt:184-188`: the `if(NOT CONFIG_ARM64)` /
`FATAL_ERROR` block was replaced by a choice of the default Rust target:

```cmake
  if(CONFIG_ARM64)
    set(_yd_default_target "aarch64-unknown-none-softfloat")
  elseif(CONFIG_CPU_CORTEX_R5)
    set(_yd_default_target "armv7r-none-eabihf")
  else()
    message(FATAL_ERROR "... built for aarch64 or Cortex-R5 only")
  endif()
  ...
  set(YAKOGL_DRIVERS_RUST_TARGET "${_yd_default_target}" CACHE STRING
```

`armv7r-none-eabihf` matches the image's hard-float ABI (`CONFIG_FPU=y`,
`CONFIG_FP_HARDABI=y` in `tests/board/am62p_r5f_m3_03/prj.conf`, read from
source). The "no FP registers" question of the gap study (B2) was not
revisited.

### B3. Rust layout assertions per pointer width

A `const fn lp(lp64, ilp32)` helper was added, returning its first argument
when `target_pointer_width = "64"` and its second otherwise. Each failing
assertion now gives both numbers, e.g. `size_of::<YdEnv>() == lp(56, 28)`.
The 32-bit numbers are those of the gap study's B3 table:

- `driver/rust/src/env.rs:150-160` (`YdEnv`): size 28, the six function
  pointers at 4, 8, ..., 24.
- `driver/rust/src/ffi/am62p.rs:46-66` (`DssData`): size 168, `vp` 16,
  `safety_buf` 24, every later field 16 lower than on LP64.
- `driver/rust/src/ffi/am62p.rs:258-262` (`YdCdnsDsiData`): size 56, `wiz`
  12, `rate` 24, `band` 44, `line_bytes` 48.
- `driver/rust/src/ffi/board.rs:175-178` (`GmListScene`): size 32, `error`
  8, `entry` 16, `why` 28.

The assertions that hold on both widths were left as they are. Observed
(2026-12-12): `cargo check --locked -p yakogl-drivers --features am62p`
passes for `armv7r-none-eabihf` and for the host's x86_64 target (LP64),
with no error and no warning. The aarch64 target is not installed on the
build host, so aarch64 itself was not checked (not measured).

### B4. C header: accept ILP32

`driver/rust/include/yakogl_drivers.h`:

- The i.MX 95 pins at `:1292-1293` and `:1358-1359`, which fail on 32-bit
  and sit outside the LP64 block, were wrapped in `#if defined(__LP64__)`.
- At `:3058-3060`, the `#else` / `#error "... LP64 targets only"` became an
  `#elif UINTPTR_MAX == 0xffffffffu` branch with the display path's 32-bit
  pins (`yd_env`, `yd_gm_list_scene`, `yd_am62p_dss_config`/`_stats`/`_data`/
  `_plane`, `yd_cdns_dsi_data`/`_request`), the same numbers as in B3,
  followed by `#else` / `#error "... LP64 or ILP32 targets only"`.

The other SoCs' structures get no 32-bit pins in this branch. That is the
smallest change, but it means a 32-bit build does not check their layout.
An upstream change has to decide that.

Observed (2026-12-12): a file that only includes the header compiles with
`arm-zephyr-eabi-gcc -mcpu=cortex-r5 -mfloat-abi=hard -mfpu=vfpv3-d16
-std=c11 -fsyntax-only` and with the host `gcc -std=c11 -fsyntax-only`
(LP64), with no diagnostic.

## Build

Command: the one in
[tests/board/am62p_r5f_m3_03/README.md](../tests/board/am62p_r5f_m3_03/README.md),
"Build", run from `$ZEPHYR_WORKSPACE` with `YAKOGL_DIR` set to the scratch
copy and a build directory under the task's temporary directory.

### Run 1: B1 to B4 patched

Observed (2026-12-12), host time 1 min 11 s, exit status 1:

- The app's build guard passed (no `depends on ... ARM64` left).
- The configuration passed. `.config` has `CONFIG_YAKOGL_DRV_DSS_AM62P=y`,
  `CONFIG_YAKOGL_DRV_DSI_CDNS_J721E=y`, `CONFIG_YAKOGL_DRV_SN65DSI8X=y` and
  `CONFIG_YAKOGL_DRV_DISPLAY_RUST=y`. `YAKOGL_DRIVERS_RUST_TARGET` in the
  CMake cache is `armv7r-none-eabihf`.
- Every C file and the Rust archive compiled, with no compiler warning.
  The only CMake warning is Zephyr's `No SOURCES given to Zephyr library:
  drivers__display` (an empty Zephyr library, excluded from the build).
- The link of `zephyr_pre0.elf` failed. That is B8 below.

### B8. Link: no implementation of `tisci_poll.h`

Observed (2026-12-12): 16 `undefined reference` errors, all to functions
declared in yakogl's `driver/include/yakogl_drv/tisci_poll.h`:

| yakogl file:line | Undefined symbol |
|---|---|
| `driver/drivers/display/display_am62p_dss_rust.c:291`, `:297` | `yakogl_drv_tisci_device_ensure_on` |
| `driver/drivers/display/display_am62p_dss_rust.c:305` | `yakogl_drv_tisci_clock_set_freq` |
| `driver/drivers/display/display_am62p_dss_rust.c:313`, `:327` | `yakogl_drv_tisci_clock_get_freq` |
| `driver/drivers/display/display_am62p_dss_rust.c:323`, `:324` | `yakogl_drv_tisci_clock_set_state` |
| `driver/drivers/mipi_dsi/dsi_cdns_rust.c:64`, `:69` | `yakogl_drv_tisci_device_ensure_on` |
| `driver/drivers/mipi_dsi/dsi_cdns_rust.c:75` | `yakogl_drv_tisci_clock_set_parent` |
| `driver/drivers/mipi_dsi/dsi_cdns_rust.c:77` | `yakogl_drv_tisci_clock_set_freq` |
| `driver/drivers/mipi_dsi/dsi_cdns_rust.c:79`-`:82` | `yakogl_drv_tisci_clock_set_state` |
| `driver/drivers/mipi_dsi/dsi_cdns_rust.c:96` | `yakogl_drv_tisci_clock_get_freq` |

The first error, as printed:

```
display_am62p_dss_rust.c:291:(.text.dss_init+0xbe): undefined reference to `yakogl_drv_tisci_device_ensure_on'
```

This is B5 of the gap study turning into a link error. The gap study left
open whether the compiler would drop these calls, because `cfg->tisci` is
NULL for this repository's nodes (no `tisci` phandle). Observed: it does
not. The calls stay in `dss_init`, `cdns_init` and `cdns_attach`, and the
link needs the symbols. Inferred: the NULL check at
`display_am62p_dss_rust.c:284` reads `cfg->tisci` through `dev->config` at
run time, so the compiler cannot prove the calls dead.

Change in the scratch copy, the smallest that links:

- A new file `driver/lib/tisci_none/tisci_none.c` defines all nine
  functions of `tisci_poll.h`, each returning `-ENOTSUP`.
- `driver/zephyr/CMakeLists.txt`, after the `CONFIG_YAKOGL_DRV_TISCI_ZEPHYR`
  block (`:383-386`): it is built as the Zephyr library
  `yakogl_drv_tisci_none` when `CONFIG_YAKOGL_DRV_TISCI_ZEPHYR` is off and
  the DSS or DSI driver is on.

This only satisfies the linker. Inferred: with no `tisci` phandle the shims
return before any of these calls, so the stub is never reached on this
image. Whether the DSS, DSI and D-PHY are powered and clocked when the R5F
starts is still the open B5 question (not measured). The stub is not a
proposal for upstream. B5's two options in the gap study (a polling client,
or an explicit "no TISCI" build option) still stand.

The B8 fix needs no change in `tests/board/am62p_r5f_m3_03`.

### Run 2: B1 to B4 and B8 patched

Observed (2026-12-12), host time 41 s, exit status 0. `zephyr.elf` links.
No compiler or linker warning. The same CMake warning as in run 1.

No further error appeared, so there is no B9.

## Link result

Observed (2026-12-12), from the run 2 build directory:

- `zephyr/zephyr.elf`: 1784288 bytes, sha256 starts with
  `328a5be2946647dc`. Inferred: the hash is of this scratch build and
  changes with any input. It does not identify a reproducible image.
- `arm-zephyr-eabi-size`: text 126668, data 132, bss 9084187, dec 9210987.
- `arm-zephyr-eabi-size -A`, the allocated sections with a non-zero size:

| Section | Size (bytes) |
|---|---|
| `rom_start` | 60 |
| `text` | 101248 |
| `.ARM.exidx` | 8 |
| `initlevel` | 136 |
| `device_area` | 280 |
| `sw_isr_table` | 4096 |
| `device_api_area` | 124 |
| `tbss` | 4 |
| `rodata` | 20360 |
| `datas` | 92 |
| `device_states` | 20 |
| `k_sem_area` | 16 |
| `RAM_CONSOLE` | 16384 |
| `.last_section` | 4 |
| `bss` | 4131543 |
| `noinit` | 4936256 |
| `.resource_table` | 68 |
| `boot_start` | 288 |

- Zephyr's memory report at the end of the link: RAM 9194304 B of 12 MB
  (73.07 %), ATCM 288 B of 32 KB, RSC_TABLE 68 B, RAM_CONSOLE 16 KB of
  64 KB.
- The largest symbols (`arm-zephyr-eabi-nm -S --size-sort`, observed,
  2026-12-12): `app_mem` 4096000 bytes, `safety_fb0` and `safety_fb1`
  2457600 bytes each. The panel node in the built devicetree is 1024 × 600
  (`width`, `height`), and 1024 × 600 × 4 = 2457600, so the two safety
  buffers of `display_am62p_dss_rust.c:64-74` are sized from the panel.
  `app_mem` is 1280 × 800 × 4, the app's `TEST_APP_MAX_WIDTH` and
  `_HEIGHT` defaults (read from source). Inferred: the two safety buffers
  (4915200 bytes) make up most of `noinit`, and `app_mem` most of `bss`.
  All of it fits in the image's RAM region. Whether that region is one the
  DSS can read at the same address is B7, not answered here.

### `__aeabi_memclr4` in the real image's map

Observed (2026-12-12), with `python3 -I scripts/map-symbol-provider.py
zephyr/zephyr.map __aeabi_memclr4`:

```
SYMBOL __aeabi_memclr4: libcomposition_engine.a(compiler_builtins-<hash>.compiler_builtins.<hash>-cgu.131.rcgu.o) section .text.__aeabi_memclr4
  pulled in by libcomposition_engine.a(composition_core-<hash>.composition_core.<hash>-cgu.0.rcgu.o) (__aeabi_memclr4)
```

(hashes and the address shortened here). No `DUPLICATE` line.

- This is the link probe's answer and the prediction of
  [docs/m3-05-aeabi-memclr4-source.md](m3-05-aeabi-memclr4-source.md): the
  `compiler_builtins` member of the engine's own `libcomposition_engine.a`,
  pulled in by a `composition_core` member. The real image (with yakogl's
  display drivers linked) gives the same supplier as the probe (observed,
  2026-12-12).
- New in this image: yakogl's `libyakogl_drivers.a` also carries a
  `compiler_builtins` member that defines `__aeabi_memclr4` as weak (`W` in
  `arm-zephyr-eabi-nm`; observed, 2026-12-12), with the same member name as
  the engine's. The map's `LOAD` order puts `libcomposition_engine.a` before
  `libyakogl_drivers.a`, and both before picolibc's `libc.a` and
  `libgcc.a` (observed). No member of `libyakogl_drivers.a` other than
  `yakogl_drivers-*` objects was pulled into the link (observed: every
  `libyakogl_drivers.a(...)` entry in the map is a `yakogl_drivers` member).
- Inferred: both copies come from the same rustc 1.100.1 `compiler_builtins`
  for `armv7r-none-eabihf`, and both are weak. So if the link order changed,
  the supplier could become yakogl's copy, with no error. That would be the
  same code (not checked byte for byte).
- The same tool, same run: `__aeabi_memclr`, `memset`, `memcpy` and
  `__aeabi_memcpy` also come from `compiler_builtins` members of
  `libcomposition_engine.a`. `memset` is pulled in by
  `m3_03_scenes.c.obj` and `memcpy` by `main.c.obj`. `yd_panic` comes from
  yakogl's `libyakogl_drivers_shims.a(yd_zephyr.c.obj)`.

## What this does not show

- It does not run the image: B6 (register access without barriers on
  Armv7-R) and B7 (CPU address against the DSS bus address) are runtime
  questions and are untouched (not measured).
- The aarch64 build of the patched yakogl was not tried (not measured).
- The eight-scene app `tests/board/am62p_r5f` was not built with this
  scratch copy (not measured).
- The B1 to B4 changes are the smallest that build. They are not checked
  against yakogl's own tests or CI (not measured).

## Rerun at yakogl `686abdc8` (2026-12-12)

Host rerun, scratch copy only. The same rules as at the top of this file
hold: the patched yakogl is not `main`, the image was built and linked on the
host only, it **was not run and is not for the board**, and no patch or build
output is kept in this repository. This section is the only change.

Inputs, observed (2026-12-12, host):

- yakogl `main` at `686abdc82c3d466482f9967b96ca2a3e1ad8cba1` (committed
  2026-12-12), cloned into the machine's dependency cache and left unchanged;
  the scratch copy is a second clone of it in the task's temporary
  directory. Earlier trials used `6fe487a4` and `75ef5572142`.
- `git diff --stat 6fe487a46183 686abdc82c3d -- driver` is not empty
  (28 files, mostly STM32MP2 and i.MX 95 additions). Within the files the
  patches touch, `driver/zephyr/CMakeLists.txt` gained 6 lines and
  `driver/rust` gained STM32MP2 sources and a `Cargo.toml` entry; the
  anchors the patches use were unaffected (below).
- Same toolchain as the earlier trials: Zephyr `v4.5.0`, Zephyr SDK 1.0.1,
  `armv7r-none-eabihf` Rust target. The build command is the one in the app
  README, run from the Zephyr workspace with `YAKOGL_DIR` set to the scratch
  copy and the build directory in the task's temporary directory.

Patch results, observed (2026-12-12, scratch copy). The earlier trials kept
no patch file, so each patch was rewritten from the prose above (the patch
was reapplied by a script that requires its anchor text to occur exactly
once; none failed):

| Patch | Applied unchanged? | Observed |
|---|---|---|
| B1 Kconfig | yes | both `depends on ARM64` lines (DSS, DSI) in `Kconfig.am62p` found and deleted |
| B2 CMake | yes | the `if(NOT CONFIG_ARM64)` block and the `YAKOGL_DRIVERS_RUST_TARGET` default matched at `:184` as before; replaced as described |
| B3 Rust asserts | yes | `lp()` added to `lib.rs`; every LP64 number of `YdEnv`, `DssData`, `YdCdnsDsiData` and `GmListScene` found once and given its 32-bit value; `cargo check --locked -p yakogl-drivers --features am62p --target armv7r-none-eabihf` passes |
| B4 header | yes | the i.MX 95 pins at `:1292-1293` and `:1358-1359` and the `#error` at `:3058-3059` are at the lines of the first trial; the header compiles with `arm-zephyr-eabi-gcc -mcpu=cortex-r5 -mfloat-abi=hard -mfpu=vfpv3-d16 -std=c11 -fsyntax-only` and with the host `gcc`, no diagnostic |
| B5 stub | yes | `tisci_none.c` with the nine `tisci_poll.h` functions returning `-ENOTSUP`, and the `yakogl_drv_tisci_none` library after the `CONFIG_YAKOGL_DRV_TISCI_ZEPHYR` block |

"Unchanged" means the same change in the same place. The 52 B4 pins were
picked from the LP64 block by structure name and halved or lowered by the
B3 numbers, not typed in again (inferred: equal to the first trial's, not
compared byte for byte).

Build and link, observed (2026-12-12, host): host time 18 s, exit status 0,
159 build steps, `zephyr.elf` links, no warning in the log, no undefined
reference. There is no new blocker.

- `zephyr.elf` 1783940 bytes, sha256 starts with `374c69377a56f1c1` (a hash
  of this scratch build only; it changes with any input).
- `arm-zephyr-eabi-size`: text 126668, data 132, bss 9084187, dec 9210987.
  The same numbers as the 2026-12-12 `75ef5572142` link (inferred: the
  sections did not move).
- Memory report: RAM 9194304 B of 12 MB (73.07 %), ATCM 288 B of 32 KB,
  RSC_TABLE 68 B, RAM_CONSOLE 16 KB of 64 KB.
- The map has 24 lines naming `tisci_none` (the stub's sections).

`__aeabi_memclr4`, observed (2026-12-12), `python3 -I
scripts/map-symbol-provider.py zephyr/zephyr.map __aeabi_memclr4`:

```
SYMBOL __aeabi_memclr4: libcomposition_engine.a(compiler_builtins-<hash>.compiler_builtins.<hash>-cgu.131.rcgu.o) section .text.__aeabi_memclr4
  pulled in by libcomposition_engine.a(composition_core-<hash>.composition_core.<hash>-cgu.0.rcgu.o) (__aeabi_memclr4)
```

The supplier is the `compiler_builtins` member of the engine's
`libcomposition_engine.a`, as in the earlier trials. Inferred: yakogl's
weak copy in `libyakogl_drivers.a` is still not the supplier, and a changed
link order could change that, so the map is read on every image.

Not measured: a run of the image, the aarch64 build, the B6 and B7 runtime
questions, whether B5's stub is what the owner wants.
