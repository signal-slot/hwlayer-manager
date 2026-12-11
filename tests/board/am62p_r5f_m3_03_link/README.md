# AM62P MCU R5F: link probe for the M3-03 app (Zephyr)

**This is not a display result.** The image has run on a Verdin AM62P MCU
R5F, but its hardware layer is a stub that draws nothing on the panel.
Status: built, and loaded, started and captured through the trace buffer by
`scripts/am62p-r5f-run.sh` on 2026-12-11 (exit 0, observed 2026-12-11; report:
[docs/am62p-r5f-run-report-2026-12-11-b.md](../../../docs/am62p-r5f-run-report-2026-12-11-b.md)).
That run shows that the code runs on the R5F, `__aeabi_memclr4` and the other
helpers included. Its `RESULT FAIL` line (4 checks failed, among them scene 11's
burst check) comes from the stub's fake timing and says nothing about the
display. The M3-03 display behaviour is not measured.
It is a link probe: the M3-03 scenes, the two-plane backend and the engine
library are linked for the AM62P MCU R5F target with a stub hardware layer
in place of the display driver. It answers one question from the link map:
which object supplies `__aeabi_memclr4` and the other AEABI memory helpers
in an R5F link (the open part of M3-05 in `docs/open-issues.md`).

## Why a probe

The M3-03 app ([../am62p_r5f_m3_03](../am62p_r5f_m3_03/README.md)) does not
build. It uses the DSS driver binding (`../am62p_r5f/src/hw_am62p.c`) and
yakogl's display drivers, and those build for 64-bit targets only (that
app's README, "Build"). This probe links everything except those two:

| Part | Where it comes from |
| --- | --- |
| the scenes 9 to 12 | `../am62p_r5f_m3_03/src/m3_03_scenes.c`, by path |
| the scene headers | `../am62p_r5f_m3_03/src/m3_03.h` and `../am62p_r5f/src/scenes.h`, by path |
| the two-plane backend | `backends/twoplane/ce_twoplane.c`, by path |
| the engine | `libcomposition_engine.a`, built exactly as `../am62p_r5f_m3_03/CMakeLists.txt` builds it (`composition-ffi-staticlib`, `--no-default-features --features panic-handler`, `--target armv7r-none-eabihf`) |
| the hardware layer | `src/hw_stub.c` (this directory): a `struct ce_twoplane_hw` that touches no register, with a 64 x 40 stub panel |
| the Zephyr port | `src/main.c` (this directory): the M3-03 app's port without yakogl, with a `k_timer` as the vsync; it calls `m3_03_run` once |

Nothing is copied from those directories, and nothing in them is changed.
`prj.conf` has the M3-03 app's console, FPU and stack settings. It leaves out
`CONFIG_I2C` and `CONFIG_GPIO`, which serve only the display path. There is
no device-tree overlay, so the display path stays disabled. The application
buffers have the M3-03 app's size (2 x 1280 x 800 RGB565).

## Build

The board target and the command are those of
[../am62p_r5f_hello](../am62p_r5f_hello/README.md). yakogl's `driver/`
module is still needed, because it holds the Verdin AM62P board and the
AM62P54 SoC that `tests/board` extends. None of its display drivers is
enabled.

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir> <repo>/tests/board/am62p_r5f_m3_03_link \
    -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
       -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

Use a build directory outside `/tmp` and outside the tracked tree (for
example `$TMPDIR`).

## Link result (2026-12-11)

Everything in this section is observed (link probe, stub hardware layer, not the M3-03 image), 2026-12-11. It was
built on an x86_64 Linux host with west from the Zephyr virtual environment and the setup below:

- Zephyr `v4.5.0` (`41d10b597304`)
- Zephyr SDK 1.0.1 (`arm-zephyr-eabi-gcc` 14.3.0)
- rustc 1.100.1
- yakogl `main` at `1258e7c79a2c`, which is newer than the `31531fb448ba` that the M3-03 app's README used
- picolibc from the toolchain (`CONFIG_PICOLIBC=y`, `CONFIG_PICOLIBC_USE_TOOLCHAIN=y`)

**The link succeeds**, with no compiler or linker warning. The device-tree step prints the three
`unknown vendor prefix 'yakogl'` notes that the hello app also prints.

Memory use, as the link prints it:

| Region | Used | Size |
| --- | --- | --- |
| FLASH | 0 B | 0 B |
| RAM | 4269432 B | 12 MB (33.93%) |
| ATCM | 288 B | 32 KB |
| BTCM | 0 B | 32 KB |
| RSC_TABLE | 68 B | 64 KB |
| RAM_CONSOLE | 16 KB | 64 KB |
| DRAM | 0 B | 12 MB |

Most of the RAM is the two application buffers (4096000 B). The stub's
safety buffers are 2 x 64 x 40 x 4 B. The real driver's safety buffers are
the driver's own and are not in this count.

### Who supplies `__aeabi_memclr4`

These lines are from `zephyr/zephyr.map`, section "Archive member included to satisfy reference by file (symbol)",
observed (link probe, stub hardware layer, not the M3-03 image), 2026-12-11. In the map, the line that names the
supplying member is followed by the line that names the object referring to it.

```
cargo/armv7r-none-eabihf/release/libcomposition_engine.a(compiler_builtins-66c91a0802284493.compiler_builtins.e76e7db9c2360056-cgu.131.rcgu.o)
                              cargo/armv7r-none-eabihf/release/libcomposition_engine.a(composition_core-fe59dc416cfcb672.composition_core.9494b8ab20eb6308-cgu.0.rcgu.o) (__aeabi_memclr4)
```

In the output section of the same map:

```
 .text.__aeabi_memclr4
                0x9ba0c3d4       0x44 cargo/armv7r-none-eabihf/release/libcomposition_engine.a(compiler_builtins-66c91a0802284493.compiler_builtins.e76e7db9c2360056-cgu.131.rcgu.o)
```

So `__aeabi_memclr4` comes from the `compiler_builtins` member of `libcomposition_engine.a`, and the engine's own
`composition_core` refers to it. `nm` on `zephyr.elf` lists it as `W` (weak). This matches the prediction in
[docs/m3-05-aeabi-memclr4-source.md](../../../docs/m3-05-aeabi-memclr4-source.md), section "Confirmation on the board
session", for this probe's link only.

The other AEABI memory helpers, from the same map section. Each supplier is a `compiler_builtins` member of
`libcomposition_engine.a`; `<cb>` stands for
`cargo/armv7r-none-eabihf/release/libcomposition_engine.a(compiler_builtins-66c91a0802284493.compiler_builtins.e76e7db9c2360056`:

| Symbol | Supplier | Pulled in by | In `zephyr.elf` (`nm`) |
| --- | --- | --- | --- |
| `__aeabi_memclr8` | `<cb>-cgu.223.rcgu.o)` | `composition_ffi` (`cgu.2`) | `W` |
| `__aeabi_memclr` | `<cb>-cgu.246.rcgu.o)` | `composition_ffi` (`cgu.2`) | `W` |
| `__aeabi_memcpy4` | `<cb>-cgu.311.rcgu.o)` | `composition_ffi` (`cgu.2`) | `W` |
| `__aeabi_memcpy8` | `<cb>-cgu.324.rcgu.o)` | `composition_ffi` (`cgu.2`) | `W` |
| `__aeabi_memcpy` | `<cb>-cgu.359.rcgu.o)` | `core` (`cgu.0`) | not kept: the linker drops its section |
| `__aeabi_memset` | `<cb>-cgu.327.rcgu.o)` | `core` (`cgu.0`) | not kept: the linker drops its section |
| `__aeabi_memset8` | `<cb>-cgu.122.rcgu.o)` | `composition_ffi` (`cgu.0`) | not kept: the linker drops its section |
| `__aeabi_memmove8` | `<cb>-cgu.429.rcgu.o)` | `composition_core` (`cgu.0`) | `W` |
| `__aeabi_memset4` | not in the map | | |
| `bzero` | not in the map | | |

The plain C functions come from the same place. `memcpy` (`<cb>-cgu.153.rcgu.o)`) is pulled in by
`app/libapp.a(main.c.obj)`, and `memset` (`<cb>-cgu.181.rcgu.o)`) by `app/libapp.a(m3_03_scenes.c.obj)`. Zephyr's own
objects also take helpers from there and not from picolibc or libgcc: `strlen` for `cbprintf_packaged.c.obj`, and
the double-precision helpers (`__aeabi_ddiv`, `__aeabi_dmul`, ...) for `timeutil.c.obj`. Those members are pulled
in, but `nm` does not list `strlen`, `__aeabi_ddiv` or `__aeabi_dmul` in `zephyr.elf`, because the linker drops their
sections. `memcpy` and `memset` are kept, as `W` (weak).

`scripts/map-symbol-provider.py` prints the same suppliers for `__aeabi_memclr4`, `__aeabi_memclr8`,
`__aeabi_memclr`, `memset` and `memcpy`, and reports `__aeabi_memset4` and `bzero` as not in the map. It finds no
duplicate supplier for any of these symbols.

## Board runs

- 2026-12-11, stub hardware layer, not an M3-03 result (observed 2026-12-11): [docs/am62p-r5f-run-report-2026-12-11-b.md](../../../docs/am62p-r5f-run-report-2026-12-11-b.md), `scripts/am62p-r5f-run.sh` exit 0, `RESULT FAIL` from the four scene 11 burst checks under the stub.

## Limits

- Inferred: the M3-03 image adds `hw_am62p.c` and yakogl's display drivers. Those add objects and possibly
  libraries (yakogl's post-processed `libyakogl_drivers.a`), so they can change the link order and which member is
  pulled in first. This map answers the question for this probe only. The M3-03 image's own map is still
  **not measured**.
- Not measured: anything at run time. The stub reports every commit as latched at once and draws nothing, so the
  sequence's output would say nothing about the scenes on the panel.
- The archive member names (the hashes and `cgu` numbers) depend on the rustc version and the build. They are not
  stable identifiers.
