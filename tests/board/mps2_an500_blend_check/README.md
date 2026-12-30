# composition-blend check vectors on an emulated Cortex-M7 (QEMU mps2/an500)

The blend-check app of [`rt1170_blend_check`](../rt1170_blend_check/README.md)
built for Zephyr v4.5.0's `mps2/an500` board and run under QEMU, so that a
fault in the app, the vectors or the `thumbv7em-none-eabihf` build shows
before a board session. The source is `../rt1170_blend_check/src`, compiled
in place, not copied; its cases and output format are described there.

**Functional portability evidence from an emulator only, no timing meaning.
It never counts toward M1 to M3, and it does not choose the M3-06 third
target** (that stays the owner's decision).

It says nothing about the RT1170 itself: its memories, D-cache, clocks and
console are not emulated. It is not part of CI.

## Build

Prerequisites as for [`rt1170_blend_bench`](../rt1170_blend_bench/README.md)
(Zephyr v4.5.0 workspace, Zephyr SDK with `arm-zephyr-eabi`, Rust with
`thumbv7em-none-eabihf`). From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_blend_check <repo>/tests/board/mps2_an500_blend_check
```

## Run

`qemu-system-arm` is needed. **The task image lacks it** (2026-12-30): it was
not on `PATH`, and the Zephyr SDK's host tools were only present as an
installer that had not been run,
`hosttools/zephyr-sdk-x86_64-hosttools-standalone-0.10.sh` (which contains
one). It was installed for the session with
`sudo apt-get install qemu-system-arm` (QEMU 8.2.2,
`1:8.2.2+ds-0ubuntu1.20`, Ubuntu 24.04).

Upstream Zephyr declares only Arm FVP as this board's simulator, so
`west build -t run` does not use QEMU. Start it directly:

```sh
timeout 30 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_blend_check/zephyr/zephyr.elf < /dev/null
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `CHECK-DONE` line, not the exit
status.

## What this directory adds

- `boards/mps2_an500.overlay`: the source places buffers in DTCM, OCRAM1 and
  OCRAM2. The overlay makes three regions of those names (256 KiB each) out of
  the emulated board's RAM at `0x20000000`, and limits `zephyr,sram` to the
  first 2 MiB. So the `.dtcm` and `.ocram` cases, and the unsuffixed ones
  (SDRAM on the RT1170), all run in the same ordinary RAM: they check the
  build and the arithmetic, not the memories.
- `Kconfig`: selects `CPU_HAS_FPU`. Zephyr's `mps2/an500` does not declare the
  FPU, so without this `CONFIG_FPU=y` and `CONFIG_FP_HARDABI=y` of `prj.conf`
  are dropped with Kconfig warnings and the link fails (2026-12-30), for
  every object of the library:

  ```
  ld.bfd: error: cargo/thumbv7em-none-eabihf/release/libcomposition_engine.a(composition_ffi-f14ba26d71e44c1c.composition_ffi.49ffdf6e78b4cd1c-cgu.0.rcgu.o) uses VFP register arguments, zephyr/zephyr_pre0.elf does not
  ```

  With it, Zephyr compiles with `-mfpu=fpv5-sp-d16` and the hard-float ABI,
  and QEMU's `cortex-m7` runs the result. No FPU or CPU option of QEMU was
  changed.

## Emulated run, 2026-12-30

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2. The build exited 0. The console
had 58 `CHECK` lines, all `result=ok`. Its first two and last lines:

```
*** Booting Zephyr OS build v4.5.0 ***
BLEND-CHECK v1 app=rt1170_blend_check board=mps2/an500 table=42 seed=0x1170b1e5 abi_check_blend=1
...
CHECK case=clip-dst-corner.ocram crc=f9c9f4d9 expected=f9c9f4d9 count=152 result=ok
CHECK case=clip-dst-all.ocram crc=dd07a783 expected=dd07a783 count=567 result=ok
CHECK-DONE status=ok cases=58 failed=0
```

The `app=` field is the reused source's; `board=` tells the two apart.
