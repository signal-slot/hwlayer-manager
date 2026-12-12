# Float ABI of the AM62P MCU R5F image and the Rust target for yakogl's drivers (B2)

Source study with a host-only link experiment, 2026-12-12. No board was used and no firmware image was linked. It
answers the open question of draft B2 in [`am62p-r5f-yakogl-issue-drafts.md`](am62p-r5f-yakogl-issue-drafts.md):
`armv7r-none-eabihf` or `armv7r-none-eabi` for yakogl's Rust drivers in the `tests/board/am62p_r5f_m3_03` image.

## Answer

- **The image is hard-float** (observed 2026-12-12 in a configure-only run): `-mfloat-abi=hard -mfpu=vfpv3xd
  -mcpu=cortex-r5+nofp.dp`, `CONFIG_FPU=y`, `CONFIG_FP_HARDABI=y`. It is set by
  `tests/board/am62p_r5f_m3_03/prj.conf:27-29`, not by the board defconfig.
- **Matching Rust target: `armv7r-none-eabihf`.** A staticlib built for `armv7r-none-eabi` (soft float) cannot be linked
  into this image: GNU ld refuses it (observed 2026-12-12, below). The gap study's scratch build used `eabihf`, which
  is the right one for this image.
- **Caveat (observed 2026-12-12 for the code, inferred for the hardware):** the image is configured for a
  single-precision FPU, `+nofp.dp`; the Rust `eabihf` target emits double-precision VFP instructions (`vcvt.f32.f64 s2, d1`).
  Whether the AM62P MCU R5F has double-precision hardware was not read from any source here. yakogl's drivers should not
  need `f64` at all; keep them free of it, or this is a trap that the link does not catch.

## What was read and run

Environment (observed 2026-12-12): Zephyr `v4.5.0` (`41d10b59730406bbab4ca9f1fbbe9e96aafb4966`) from `$ZEPHYR_WORKSPACE`,
Zephyr SDK 1.0.1 (`arm-zephyr-eabi-gcc` 14.3.0) from `$ZEPHYR_SDK_INSTALL_DIR`, rustc 1.100.1, yakogl `main` at
`5e855d8c109804919735d7d191047eb673063b2e` (fresh clone, only as `ZEPHYR_EXTRA_MODULES` for the board definition).

1. **Configure-only run.** `tests/board/am62p_r5f_m3_03` itself stops in its own build guard ("yakogl display drivers are
   64-bit only", B1; observed 2026-12-12), so the configure was done on the sibling `tests/board/am62p_r5f_m3_03_link`,
   which has the same board, the same board root and the same three FP lines in `prj.conf` (lines 17-20; the M3-03
   file has them at 27-29). Command: `west build -b verdin_am62p/am62p54/mcu_r5f0_0 --cmake-only <app> --
   -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=... -DDTS_ROOT=... -DZEPHYR_EXTRA_MODULES=<yakogl>/driver`, build
   directory in `$TMPDIR`. Result (observed 2026-12-12): `CONFIG_FPU=y`, `CONFIG_FP_HARDABI=y`, `# CONFIG_FP_SOFTABI is not
   set`, `CONFIG_CPU_CORTEX_R5=y`, `CONFIG_ARMV7_R_FP=y`, `CONFIG_VFP_SP_D16=y`, `CONFIG_VFP_FEATURE_SINGLE_PRECISION=y`,
   `CONFIG_FPU_SHARING=y`; all 115 compile lines in `build.ninja` carry `-mcpu=cortex-r5+nofp.dp -mthumb -mabi=aapcs
   -mfpu=vfpv3xd -mfloat-abi=hard`. The M3-03 image's own configure was not run (guard); its three FP lines are the same
   text, so the same result is inferred.
2. **Where the flag comes from** (read from source, Zephyr `v4.5.0`): `arch/arm/core/Kconfig:328-345` defines the choice
   "Floating point ABI", `default FP_HARDABI`, `depends on FPU`; `cmake/compiler/gcc/target_arm.cmake:37-40` adds
   `-mfloat-abi=hard` for `CONFIG_FP_HARDABI` and `softfp` otherwise. So `CONFIG_FPU=y` alone already gives hard-float;
   the explicit `CONFIG_FP_HARDABI=y` is documentation. Without `CONFIG_FPU` the build is soft-float (inferred from the
   same file; not run). Zephyr has no `-mfloat-abi=soft` for FPU-enabled ARM builds.
3. **Multilib** (observed 2026-12-12, `arm-zephyr-eabi-gcc -print-multi-directory`): the image's flags select
   `thumb/v7-r+fp.sp/hard`; a soft-float R5 build would select `thumb/v7/nofp`. Both exist in the SDK.
4. **Tiny `no_std` staticlib** (observed 2026-12-12, sources in `$TMPDIR`, not kept): `extern "C" fn rs_scale(f32, f64) ->
   f32`, built `--crate-type staticlib -O -C panic=abort` for both targets (`rustup target add armv7r-none-eabi` was
   needed). A C file compiled with the image's flags calls it; link with the SDK's `arm-zephyr-eabi-gcc -nostdlib`.
   - `armv7r-none-eabihf`: links without error or warning other than the generic executable-stack note. The members
     carry `Tag_ABI_VFP_args: VFP registers` and `Tag_FP_arch: VFPv3-D16`, as does the C object compiled with the
     image flags (the assembler tags `vfpv3xd` as D16 too, so ld cannot see the SP/DP difference).
   - `armv7r-none-eabi`: **fails**, for every member (the Rust object and each `compiler_builtins` object):
     `error: <elf> uses VFP register arguments, <member> does not` and `failed to merge target specific data of file
     <member>`. The members have no `Tag_ABI_VFP_args` and no `Tag_FP_arch`.
5. **Disassembly of the linked `eabihf` result** (observed 2026-12-12): `rs_scale` takes `x` in `s0` and `y` in `d1`
   (VFP register arguments, like the C side) and contains `vcvt.f32.f64`, a double-precision instruction. The same
   archive has about 2800 `.f64` mentions in its disassembly (`compiler_builtins`); which of them end up in a real link
   was not read.

## Reasoning

- The ARM EABI build attribute `Tag_ABI_VFP_args` must agree across all inputs; the Zephyr objects use the hard-float
  variant, so Rust objects must too. This is what the observed `ld` error is (the rule is inferred from the ld message, binutils source not read;
  the error text is observed).
- The "no FP registers in ISRs" argument for `eabi` in draft B2 would need the whole image to be soft-float, that is
  `CONFIG_FPU=n`. That would move the whole M3-03 image and the engine (`armv7r-none-eabihf` too, see
  `tests/board/am62p_r5f_m3_03/CMakeLists.txt`) to `eabi` together. The inverse mismatch (soft image, `eabihf` Rust)
  was not run (inferred to fail the same way).
- Mixing hard and soft within one image is not possible at the object level; the engine already is `eabihf`, so the
  drivers must be too.

## Recommendation

1. Use `armv7r-none-eabihf` for yakogl's R5F drivers; say so in draft B2 and drop the open question there. Editing the
   drafts is a later item.
2. Keep `CONFIG_FPU=y` in the image; with it `eabihf` is the only linkable choice.
3. Ask upstream (or check the Cortex-R5F configuration in the AM62P TRM) whether the MCU R5F's FPU has double
   precision, and keep driver code free of `f32`/`f64` arithmetic where practical: Zephyr's flags assume single
   precision only and the Rust `eabihf` target does not.
4. When the first real link of the M3-03 image exists, add `arm-zephyr-eabi-readelf -A` of the final ELF to the link
   record: it would show a stray `Tag_ABI_VFP_args` mismatch at once (not measured).

## Not measured

- The M3-03 image's own configure and link (blocked by B1 to B5).
- The AM62P R5F FPU's precision (no source read).
- Any run on the board.
