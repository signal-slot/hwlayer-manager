# M3-03 R5F image linked with B1 to B5 patched in a scratch yakogl copy: map findings (host trial)

Host trial, 2026-12-12. This continues
[am62p-r5f-yakogl-patch-trial.md](am62p-r5f-yakogl-patch-trial.md) at the
current yakogl `main`: B1 to B4 of
[am62p-r5f-yakogl-gap.md](am62p-r5f-yakogl-gap.md) are patched in a scratch
copy of yakogl, B5 is worked around there with the least invasive option of
[am62p-r5f-tisci-options-source.md](am62p-r5f-tisci-options-source.md), and
the M3-03 image ([tests/board/am62p_r5f_m3_03](../tests/board/am62p_r5f_m3_03/README.md))
is west-built and its map read.

**Read this first:**

- **A scratch-patched yakogl is not the display path the owner approved.**
  The patches below exist only in a scratch copy in the task's temporary
  directory. They are not yakogl `main`, nothing was sent upstream, and this
  repository holds no yakogl patch and no driver code. The changes are
  described here in prose and diff excerpts only.
- **The image must not be run on the board.** It was built and linked on the
  host only. It was not run, on a board or anywhere else. No display, timing
  or register result follows from it.
- The TISCI stub (B5 below) only satisfies the linker. It is not an answer to
  B5 and not a proposal for upstream.
- No file of this repository other than this one was changed. The build used
  `tests/board/**` and `src/**` as they are at the base of this branch.

Tags:

- **observed (2026-12-12)**: a command run on 2026-12-12 on this
  repository's build host.
- **read from source**: read in yakogl at the commit below, or in this
  repository at the base commit below.
- **inferred**: a conclusion drawn from the above.
- **not measured**: nothing above covers it.

## Result

Observed (2026-12-12): with B1 to B5 patched in the scratch copy,
`zephyr.elf` of the M3-03 image **links**, exit status 0, host time 22 s, no
compiler or linker warning. The only CMake warning is Zephyr's `No SOURCES
given to Zephyr library: drivers__display`, as in the earlier trial.

| Question | Answer | Tag |
|---|---|---|
| Who supplies `__aeabi_memclr4` (M3-05) | the `compiler_builtins` member of the engine's `libcomposition_engine.a`, pulled in by a `composition_core` member | observed (2026-12-12), map |
| B7 map half: are the frame buffers and the `__noinit` safety buffers inside the carve-out | yes: `app_mem`, `safety_fb0` and `safety_fb1` all lie inside the 12 MiB image region of the board file, below 4 GiB, 64-byte aligned | observed (2026-12-12), map; criterion from the B7 study |
| Image size | `zephyr.elf` 1784324 bytes; text 126668, data 132, bss 9084187; RAM 9194304 B of 12 MB (73.07 %) | observed (2026-12-12) |

## Inputs

Observed (2026-12-12):

- yakogl: <https://github.com/signal-slot/yakogl>, branch `main` at commit
  `75ef5572142897439eb213d013543b1b9831567b` (committed 2026-12-12). It was
  cloned into the machine's dependency cache and left unchanged. The scratch
  copy is a second `git clone` of that clone at the same commit, in the
  task's temporary directory. Only the scratch copy was patched.
- The earlier trial used `6fe487a461839d30317d30eb48ab79c920c003fd`.
  `git diff --stat 6fe487a46183 75ef5572142` over `driver/` lists 19 files,
  all of the STM32MP2 path (`driver/zephyr/lib/board/stm32mp2/**`,
  `driver/rust/src/model_mp25_display*`, `driver/rust/src/ip/stm32_ltdc.rs`,
  `driver/include/yakogl_drv/stm32_ltdc.h`, `driver/docs/`, `driver/samples/`).
  None of the files the B1 to B5 patches touch changed, so the earlier trial's
  `file:line` references still hold.
- Zephyr `v4.5.0` (`git describe --tags` of the workspace), west v1.5.0,
  Zephyr SDK 1.0.1 (`arm-zephyr-eabi-gcc` 14.3.0), rustc 1.100.1 with the
  `armv7r-none-eabihf` target installed.
- This repository at the base of this branch, `d4ab47245c24`.
- The am62p-board task profile's `ZEPHYR_WORKSPACE` and
  `ZEPHYR_SDK_INSTALL_DIR` were set on this host.

## Changes in the scratch copy

The `file:line` references are to yakogl `75ef5572142`, before the change.
B1 to B4 follow the earlier trial's description; B5 is that trial's "B8"
stub, chosen here on purpose as the B5 workaround.

### B1. Kconfig: drop `depends on ARM64`

`driver/zephyr/Kconfig.am62p:58` (`YAKOGL_DRV_DSS_AM62P`) and `:81`
(`YAKOGL_DRV_DSI_CDNS_J721E`): the line `depends on ARM64` was deleted
(deleted, not rewritten, so that this repository's build guard in
`tests/board/am62p_r5f_m3_03/CMakeLists.txt` passes; see the earlier trial):

```diff
 	depends on DT_HAS_YAKOGL_AM62P_DSS_ENABLED
-	depends on ARM64
 	select YAKOGL_DRV_DISPLAY_RUST
```

(the same for the DSI entry).

### B2. CMake: accept the Cortex-R5 and pick `armv7r-none-eabihf`

`driver/zephyr/CMakeLists.txt:184-188`:

```diff
-  if(NOT CONFIG_ARM64)
-    message(FATAL_ERROR "yakogl-drivers: libyakogl_drivers.a is built for aarch64 only")
+  if(CONFIG_ARM64)
+    set(_yd_default_target "aarch64-unknown-none-softfloat")
+  elseif(CONFIG_CPU_CORTEX_R5)
+    set(_yd_default_target "armv7r-none-eabihf")
+  else()
+    message(FATAL_ERROR "yakogl-drivers: libyakogl_drivers.a is built for aarch64 or Cortex-R5 only")
   endif()
   include("${CMAKE_CURRENT_SOURCE_DIR}/../../capi/yakogl_capi.cmake")
-  set(YAKOGL_DRIVERS_RUST_TARGET "aarch64-unknown-none-softfloat" CACHE STRING
+  set(YAKOGL_DRIVERS_RUST_TARGET "${_yd_default_target}" CACHE STRING
```

The image is hard-float (`CONFIG_FPU=y`, `CONFIG_FP_HARDABI=y` in the built
`.config`, observed 2026-12-12), so `eabihf` was used. The B2 eabihf/eabi
question is not settled here.

### B3. Rust layout assertions per pointer width

`driver/rust/src/lib.rs`: a helper was added after `pub mod env;`:

```rust
pub const fn lp(lp64: usize, ilp32: usize) -> usize {
    if cfg!(target_pointer_width = "64") { lp64 } else { ilp32 }
}
```

Each assertion that fails on 32 bits now gives both numbers, for example
`size_of::<YdEnv>() == crate::lp(56, 28)`. The 32-bit numbers:

- `driver/rust/src/env.rs:152-159` (`YdEnv`): size 28; `busy_wait_us`,
  `sleep_ms`, `log`, `i2c_write`, `i2c_write_read`, `gpio_set` at 4, 8, 12,
  16, 20, 24 (half the LP64 offset).
- `driver/rust/src/ffi/am62p.rs:46-66` (`DssData`): size 168, `vp` 16,
  `safety_buf` 24, every later field 16 lower than on LP64.
- `driver/rust/src/ffi/am62p.rs:258-262` (`YdCdnsDsiData`): size 56, `wiz`
  12, `rate` 24, `band` 44, `line_bytes` 48.
- `driver/rust/src/ffi/board.rs:175-178` (`GmListScene`): size 32, `error`
  8, `entry` 16, `why` 28.

Assertions that hold on both widths were left as they are. Observed
(2026-12-12): `cargo check --locked -p yakogl-drivers --features am62p`
passes for `armv7r-none-eabihf` and for the host's x86_64 target (LP64). The
aarch64 target is not installed here, so aarch64 itself was not checked
(not measured).

### B4. C header: accept ILP32

`driver/rust/include/yakogl_drivers.h`:

- The i.MX 95 pins at `:1292-1293` (`yd_imx95_display_bases`) and
  `:1358-1359` (`yd_imx95_lvds_bases`), outside the LP64 block, were wrapped
  in `#if defined(__LP64__)` / `#endif`.
- At `:3058-3059` the `#else` / `#error "yakogl_drivers.h: LP64 targets
  only"` became:

```c
#elif UINTPTR_MAX == 0xffffffffu
/* Scratch trial: ILP32 pins of the AM62P display path only. */
_Static_assert(sizeof(struct yd_env) == 28, "struct yd_env");
...
_Static_assert(sizeof(struct yd_am62p_dss_data) == 168, "struct yd_am62p_dss_data");
...
#else
#error "yakogl_drivers.h: LP64 or ILP32 targets only"
```

The ILP32 branch carries the LP64 block's pins of `yd_env`,
`yd_gm_list_scene`, `yd_am62p_dss_config`, `_stats`, `_data`, `_plane`,
`yd_cdns_dsi_data` and `_request`, with the B3 numbers where they differ
(the others unchanged). Other SoCs' structures get no 32-bit pins.

Observed (2026-12-12): a file that only includes the header compiles with
`arm-zephyr-eabi-gcc -mcpu=cortex-r5 -mfloat-abi=hard -mfpu=vfpv3-d16
-std=c11 -fsyntax-only` and with the host `gcc -std=c11 -fsyntax-only`, with
no diagnostic.

### B5. No TISCI client: a link-only stub

Which option (read from source, the TISCI study): option (a), "no TISCI on
the R5F", is the one this repository's board nodes already follow: the DSS
and DSI nodes have no `tisci` phandle, so both shims return before any TISCI
call (`display_am62p_dss_rust.c:284-287`, `dsi_cdns_rust.c:57-60`). Observed
(2026-12-12): the built `zephyr.dts` has the `tisci-*-id` properties of the
two nodes but no `tisci` phandle, and `.config` has no `CONFIG_TISCI` and no
`CONFIG_YAKOGL_DRV_TISCI_ZEPHYR`. The earlier trial observed that the calls
after the NULL check are not compiled away, so option (a) still needs the
nine `tisci_poll.h` symbols at link time.

Two ways were possible in the scratch copy: a compile-time "no TISCI" option,
or a stub. A compile-time option would need `#if` around the calls inside
both driver C files. The stub touches no existing driver source, so it is the
less invasive one (inferred) and was used:

- New file `driver/lib/tisci_none/tisci_none.c`: all nine functions of
  `driver/include/yakogl_drv/tisci_poll.h`, each `return -ENOTSUP;`.
- `driver/zephyr/CMakeLists.txt`, after the `CONFIG_YAKOGL_DRV_TISCI_ZEPHYR`
  block (`:378-382`):

```cmake
# Scratch trial only: no TISCI client on this core; satisfy the linker.
if(NOT CONFIG_YAKOGL_DRV_TISCI_ZEPHYR AND (CONFIG_YAKOGL_DRV_DSS_AM62P OR CONFIG_YAKOGL_DRV_DSI_CDNS_J721E))
  zephyr_library_named(yakogl_drv_tisci_none)
  zephyr_library_sources(${CMAKE_CURRENT_SOURCE_DIR}/../lib/tisci_none/tisci_none.c)
endif()
```

Observed (2026-12-12): the map has all nine `.text.yakogl_drv_tisci_*`
sections from this library. Inferred: with no `tisci` phandle they are never
reached on this image. Who powers and clocks the DSS, DSI and D-PHY when the
R5F starts is still the open B5 question (not measured). The study's options
(a) to (c) and its open facts are unchanged by this trial.

## Build

Command: the one in
[tests/board/am62p_r5f_m3_03/README.md](../tests/board/am62p_r5f_m3_03/README.md),
"Build", run from `$ZEPHYR_WORKSPACE` with `YAKOGL_DIR` set to the scratch
copy and a build directory under the task's temporary directory.

Observed (2026-12-12), one run, host time 22 s, exit status 0:

- The app's build guard passed.
- CMake: `yakogl-drivers: features 'am62p', target armv7r-none-eabihf`.
- `.config`: `CONFIG_YAKOGL_DRV_DSS_AM62P=y`,
  `CONFIG_YAKOGL_DRV_DSI_CDNS_J721E=y`, `CONFIG_YAKOGL_DRV_SN65DSI8X=y`,
  `CONFIG_YAKOGL_DRV_DISPLAY_RUST=y`.
- All 159 build steps ran; the last is `Linking C executable
  zephyr/zephyr.elf`. No `undefined reference`, no warning.

## Image size

Observed (2026-12-12), from the build directory:

- `zephyr/zephyr.elf`: 1784324 bytes, sha256 starts with `27b12db7883cc332`.
  No `zephyr.bin` is generated for this board. Inferred: the hash is of this
  scratch build and changes with any input, including the build paths in
  the debug information; it does not identify a reproducible image.
- `arm-zephyr-eabi-size`: text 126668, data 132, bss 9084187, dec 9210987.
  These are the same numbers as the earlier trial's run 2. This ELF file is
  36 bytes larger than that run's (1784288) by file size only; inferred: the
  longer scratch path in the debug sections.
- Zephyr's memory report at the end of the link: RAM 9194304 B of 12 MB
  (73.07 %), ATCM 288 B of 32 KB, BTCM 0 B, RSC_TABLE 68 B of 64 KB,
  RAM_CONSOLE 16 KB of 64 KB.
- Largest allocated sections (`arm-zephyr-eabi-size -A`): `noinit` 4936256,
  `bss` 4131543, `text` 101248, `rodata` 20360, `RAM_CONSOLE` 16384,
  `sw_isr_table` 4096 bytes.
- Largest symbols (`arm-zephyr-eabi-nm -S --size-sort`): `app_mem` 4096000
  bytes, `safety_fb0` and `safety_fb1` 2457600 bytes each. The built
  devicetree's panel is 1024 × 600, and 1024 × 600 × 4 = 2457600.

## `__aeabi_memclr4` (M3-05)

Observed (2026-12-12), `python3 -I scripts/map-symbol-provider.py
zephyr/zephyr.map __aeabi_memclr4` (hashes and the address shortened):

```
SYMBOL __aeabi_memclr4: libcomposition_engine.a(compiler_builtins-<hash>.compiler_builtins.<hash>-cgu.131.rcgu.o) section .text.__aeabi_memclr4
  pulled in by libcomposition_engine.a(composition_core-<hash>.composition_core.<hash>-cgu.0.rcgu.o) (__aeabi_memclr4)
```

No `DUPLICATE` line.

- The supplier is the same as in the link probe, in the earlier trial, and
  as predicted by [m3-05-aeabi-memclr4-source.md](m3-05-aeabi-memclr4-source.md)
  (observed, 2026-12-12).
- `libyakogl_drivers.a` again carries a `compiler_builtins` member
  (`cgu.131`) with a weak `__aeabi_memclr4` (`W` in `arm-zephyr-eabi-nm -A`;
  observed, 2026-12-12). The map's `LOAD` order is
  `libcomposition_engine.a`, then `libyakogl_drivers.a`, then the SDK's
  `libc.a` and `libgcc.a` (observed). All 253 `libyakogl_drivers.a(...)`
  entries in the map are `yakogl_drivers` members, so yakogl's
  `compiler_builtins` copy is not linked (observed). Inferred, as in the
  earlier trial: if the link order changed, the supplier could become
  yakogl's copy with no error.
- The same tool: `__aeabi_memclr`, `memset`, `memcpy` and `__aeabi_memcpy`
  come from `compiler_builtins` members of `libcomposition_engine.a`
  (`memset` pulled in by `m3_03_scenes.c.obj`, `memcpy` by `main.c.obj`);
  `yd_panic` from `libyakogl_drivers_shims.a(yd_zephyr.c.obj)` (observed,
  2026-12-12).

## B7: the map half of section 6

[am62p-r5f-dss-address-source.md](am62p-r5f-dss-address-source.md), section 6,
step 1, asks for the addresses of `app_mem` and the driver's two safety
buffers from the image's map, to compare with the DSS `BA_0` and `BA_EXT_0`
registers, and for all of them to lie in the `DRAM` region. This trial gives
the map half. The register half needs a board run and is **not measured**.

Read from source: the board file
`tests/board/boards/toradex/verdin_am62p/verdin_am62p_am62p54_mcu_r5f0_0.dts`
puts the image region `ddr1: memory@9ba00000`, 12 MiB, inside the DDR
carve-out its header lists, and selects it as `zephyr,sram`.

Observed (2026-12-12), map `Memory Configuration`: the linker regions `RAM`
and `DRAM` both start at that node's address and are 12 MiB long. The image
is linked into `RAM` (memory report above); `DRAM` reports 0 B used. Inferred:
both names cover the same 12 MiB, the board file's image region, so "in the
`DRAM` region" of section 6 is met by lying in `RAM`.

Placements, given as offsets from the start of that region (observed,
2026-12-12, `arm-zephyr-eabi-nm` and the map):

| Symbol | Output section | Input section and object | Offset | Size | End offset |
|---|---|---|---|---|---|
| `app_mem` | `bss` | `.bss.app_mem`, `libapp.a(main.c.obj)` | `0x01ee00` | `0x3e8000` | `0x406e00` |
| `safety_fb1` | `noinit` | `.noinit.<yakogl>/driver/drivers/display/display_am62p_dss_rust.c.1`, `libyakogl_drivers_shims.a(display_am62p_dss_rust.c.obj)` | `0x40f900` | `0x258000` | `0x667900` |
| `safety_fb0` | `noinit` | `.noinit.<yakogl>/.../display_am62p_dss_rust.c.0`, same object | `0x667900` | `0x258000` | `0x8bf900` |
| `_image_ram_end` | | | `0x8c4b40` | | |

Region length: `0xc00000` (12 MiB).

Findings:

- All three buffers start and end inside the 12 MiB image region, and so
  inside the carve-out (observed, 2026-12-12). The image's RAM ends at
  `0x8c4b40`, which is 9194304 bytes and matches the memory report; 3388608
  bytes of the region are left.
- None is in ATCM or BTCM (observed: BTCM 0 B used, ATCM 288 B, the boot
  section only). Section 5 of the B7 study names a TCM buffer as the case
  where B7 would be real; it does not apply to this image (inferred).
- The safety buffers are in the `noinit` output section as `__noinit` input
  sections of the DSS shim, as the B7 study read from source; `app_mem` is in
  `bss` (observed).
- Each offset is a multiple of 64, and the region start is too, so the
  buffers are 64-byte aligned (observed from the numbers).
- The region lies below 4 GiB (board file, read from source), so each
  buffer's address fits 32 bits. Inferred: the driver's `BA_EXT_0` word
  (bits 47:32) will be 0.
- Inferred: the map half of the section 6 criterion passes. Whether each
  `BA_0` on the board equals one of these symbol addresses, and the
  photograph judged with the console and the register log, is the board half,
  **not measured**. Such a board run must not use this scratch image (see
  "Read this first").

## What this does not show

- It does not run the image. B6 (MMIO ordering on Armv7-R) and the board half
  of B7 are untouched (not measured).
- It does not answer B5: the stub only links. Whether the DSS, DSI and D-PHY
  are powered and clocked when the R5F starts is not measured.
- The aarch64 build of the patched yakogl, the eight-scene app
  `tests/board/am62p_r5f`, and yakogl's own tests and CI were not tried with
  this scratch copy (not measured).
- The B1 to B4 changes are the smallest that build; they are not a proposal
  for upstream. The upstream texts are in
  [am62p-r5f-yakogl-issue-drafts.md](am62p-r5f-yakogl-issue-drafts.md).
