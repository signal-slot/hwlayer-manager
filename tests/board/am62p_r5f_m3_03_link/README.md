# AM62P MCU R5F: link probe for the M3-03 app (Zephyr)

**This is not a display result.** The image has run on a Verdin AM62P MCU
R5F, but its hardware layer is a stub that draws nothing on the panel.
Status: built, and loaded, started and captured through the trace buffer by
`scripts/am62p-r5f-run.sh` on 2026-12-11 (exit 0, observed 2026-12-11; report:
[docs/am62p-r5f-run-report-2026-12-11-b.md](../../../docs/am62p-r5f-run-report-2026-12-11-b.md)).
That run shows that the code runs on the R5F, `__aeabi_memclr4` and the other
helpers included. Its `RESULT FAIL` line (4 checks failed, all four scene 11
burst checks) came from the stub latching every commit at once, not from the
scenes or the backend; the stub is fixed (see [Burst release count](#burst-release-count)).
It says nothing about the display. The M3-03 display behaviour is not measured.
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
| the hardware layer | `src/hw_stub.c` (this directory): a `struct ce_twoplane_hw` that touches no register, with a 64 x 40 stub panel; commits latch at the next vsync |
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
  Read from source, 2026-12-12: yakogl `main` is now `c5df3a1ad`, and `git diff 1258e7c79a2c..c5df3a1ad` shows that the files the probe takes from `driver/` (`zephyr/module.yml`, `zephyr/Kconfig`, `boards/`, `soc/`, `dts/`) did not change. Only `zephyr/CMakeLists.txt` changed, in an STM32MP2 branch that the probe's configuration does not enable. The probe was not rebuilt against `c5df3a1ad`.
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

- 2026-12-12, fixed stub, not an M3-03 display result (observed 2026-12-12): [docs/am62p-r5f-link-probe-run-report-2026-12-12.md](../../../docs/am62p-r5f-link-probe-run-report-2026-12-12.md), `scripts/am62p-r5f-run.sh` exit 0, `RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3349)`, all four `BURST 11` lines `ok`; one run.
- 2026-12-12, six more runs, not an M3-03 display result (observed 2026-12-12): [docs/am62p-r5f-link-probe-repeat-run-report-2026-12-12.md](../../../docs/am62p-r5f-link-probe-repeat-run-report-2026-12-12.md), all six `RESULT PASS`, scene 10 mid-write in 6 of 6 runs (14 mid-write frames in total, at offsets 15930 to 15950 us).
- 2026-12-11, stub hardware layer, not an M3-03 result (observed 2026-12-11): [docs/am62p-r5f-run-report-2026-12-11-b.md](../../../docs/am62p-r5f-run-report-2026-12-11-b.md), `scripts/am62p-r5f-run.sh` exit 0, `RESULT FAIL` from the four scene 11 burst checks under the stub.

## Burst release count

This section covers the two stub runs with the unfixed stub only: 2026-12-11 and the 2026-12-12 stop run. On the board, both of those runs failed the four bursts of scene 11 with
`released 4 (expected 3)` (observed 2026-12-11 and 2026-12-12; reports
[docs/am62p-r5f-run-report-2026-12-11-b.md](../../../docs/am62p-r5f-run-report-2026-12-11-b.md)
and [docs/am62p-r5f-stop-run-report-2026-12-12.md](../../../docs/am62p-r5f-stop-run-report-2026-12-12.md)).
Runs after the stub fix are not covered here: the [2026-12-12 link-probe report](../../../docs/am62p-r5f-link-probe-run-report-2026-12-12.md) has all four `BURST 11` lines `ok` (observed 2026-12-12), and the [2026-12-12 repeat addendum](../../../docs/am62p-r5f-link-probe-repeat-run-report-2026-12-12.md) has `SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: ok` in its six runs (observed 2026-12-12).
The 2026-12-11 report quotes the lines; each of the four reads like rep 0:

```
BURST 11 rep 0: presents 3, crossed a frame start no, dropped 0 presented 3, released 4 (expected 3), commits +4 (expected +4), busy retries 0: FAIL
```

**Cause: the probe's stub, not the scene logic and not the backend.** Read from source (this repository at
`d7f8b15768fc`, before the fix):

- `src/hw_stub.c:101-105`: `stub_latched_count()` returned `stub.commits`, so every commit counted as latched the
  moment it was written, with no frame start in between. `hw_stub_vsync()` (`src/hw_stub.c:114-119`) only ran the
  backend's callback.
- `backends/twoplane/ce_twoplane.c:225`: each `twoplane_commit()` calls `note_latch()` before it replaces the pending
  submission. With the stub's count, `note_latch()` (`ce_twoplane.c:40-48`) finds the pending submission already
  latched and reports it. It is never replaced, so it is never dropped: the engine presents all three submissions
  of the burst.
- `tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c:929`: `burst()` decides "crossed a frame start" from the vsync
  count only. The burst takes microseconds, so it reports `no`. Then `m3_03_scenes.c:932-949` computes what the
  engine owes for a burst within one frame (two drops, one latch), and `m3_03_scenes.c:973-977` asks for
  `dropped == M3_BURST_N - 1`, `presented == 1` and those releases. The printed line shows only the release count
  against what is expected. The drop count also fails (0, against 2).

The 4 and the 3, with `M3_BURST_N` 3 and `M3_BURST_FLIP_AT` 1 (inferred from the release rule in the comment of
`burst()`, `m3_03_scenes.c:900-907`). On the panel before the burst: safety `S`, application `Y`. The burst presents
`{S, X}`, `{S', Y}`, `{S', X}`.

- Expected, one frame: dropping `{S, X}` releases `X`, dropping `{S', Y}` releases nothing, and latching `{S', X}`
  releases `S` and `Y`. That is 3.
- With the stub, every frame latches: `{S, X}` releases `Y`, `{S', Y}` releases `S` and `X`, and `{S', X}` releases
  `Y`. That is 4.

The scene's accounting is right for hardware that latches only at a frame start, as the DSS does with its GO bit
and as the host fake panel does. The host check (`scripts/check-am62p-m3-03-c.sh`) passes the same scene with the
same constants.

**Reproducer (observed 2026-12-12, x86_64 Linux host, not a board result).** `host/probe_host.c` runs scenes 9 to
12 on the backend with this probe's `src/hw_stub.c` (included) and a fake clock: a frame start every 16000 us that
calls `hw_stub_vsync()`, as the probe's `k_timer` does. From the repository root, after
`sh scripts/check-am62p-m3-03-c.sh` has built the engine into `target/debug`:

```sh
cc -std=c11 -Wall -Wextra -Werror -pedantic \
    -Icrates/composition-ffi/include -Ibackends/twoplane -Itests/board/am62p_r5f/src \
    -Itests/board/am62p_r5f_m3_03/src -Itests/board/am62p_r5f_m3_03_link/src \
    tests/board/am62p_r5f_m3_03_link/host/probe_host.c tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c \
    backends/twoplane/ce_twoplane.c target/debug/libcomposition_engine.a -lpthread -ldl -lm \
    -o "$TMPDIR/probe_host"
"$TMPDIR/probe_host"
```

- With the old stub, this prints the four lines of the 2026-12-11 board run word for word (`dropped 0 presented 3, released 4 (expected
  3)`). It ends with `RESULT FAIL (4 checks failed, flush errors 0, vsyncs 225)` and exits 1 (observed 2026-12-12).
- With the fixed stub, the four lines read `dropped 2 presented 1, released 3 (expected 3), ...: ok`. They are the
  same as the `BURST 11` lines of the host check. The run ends with `RESULT PASS (scenes 9-12, flush errors 0,
  vsyncs 284)` and exits 0 (observed 2026-12-12).

**Fix** (this directory only): the stub keeps `stub.latched` (`src/hw_stub.c:43`). `hw_stub_vsync()` sets it to
`stub.commits` before it runs the backend's callback (`src/hw_stub.c:123-129`), and `stub_latched_count()` returns
it (`src/hw_stub.c:106-110`). A commit now latches at the next vsync, as the DSS latches its shadow registers at the
next frame start. The scenes, the backend and the engine are unchanged. After the fix,
`scripts/check-am62p-m3-03-link.sh` prints `LINK PASS` (observed 2026-12-12).

Remaining differences from the host check, under the fixed stub: on the host reproducer the stub's writes take no
time, so scene 10's sweep never sees a frame start between two writes (`mid-write 0`; the host check has 5)
(observed 2026-12-12). Its 64 x 40 panel changes the cache-clean size in scene 12. Scene 12b runs, because
`host_fake` is false, but nothing can see a cache (read from source). The fixed stub ran once on the board through
`scripts/am62p-r5f-run.sh` (report
[docs/am62p-r5f-link-probe-run-report-2026-12-12.md](../../../docs/am62p-r5f-link-probe-run-report-2026-12-12.md)):
`RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3349)`, and all four `BURST 11` lines end `ok` with
`released 3 (expected 3)` (observed 2026-12-12). There scene 10 did see a frame start between two writes, once in
48 offsets: offset 15950 us printed `before 0 mid-write 1 dropped 0`, and the summary reads `before 24 mid-write 1
dropped 23` (observed 2026-12-12). So the board differs from the host reproducer in scene 10, as the `k_timer`
interrupt can fall between two writes of a commit (inferred from that one line). Whether it repeats at the same
offset in other runs: not measured, one run only. Scene 12 on the board: no cache is visible to the stub (read from
source). This is not a display result.

## Limits

- Inferred: the M3-03 image adds `hw_am62p.c` and yakogl's display drivers. Those add objects and possibly
  libraries (yakogl's post-processed `libyakogl_drivers.a`), so they can change the link order and which member is
  pulled in first. This map answers the question for this probe only. The M3-03 image's own map is still
  **not measured**.
- Not measured: anything about the display. The stub latches commits at its `k_timer` vsync and draws nothing, so
  the sequence's output says nothing about the scenes on the panel.
- The archive member names (the hashes and `cgu` numbers) depend on the rustc version and the build. They are not
  stable identifiers.
