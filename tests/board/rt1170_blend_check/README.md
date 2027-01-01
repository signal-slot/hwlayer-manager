# composition-blend bit-exactness check on the i.MX RT1170 Cortex-M7 (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170 that shows
whether the CPU pre-composition blend gives the same pixels on the target as
on the host. It calls `ce_blend` of
`crates/composition-ffi/include/composition_engine.h`, linked from
`libcomposition_engine.a`, on inputs it generates itself, and compares the
CRC-32 of the whole destination and the returned pixel count with the values
computed on the host (`src/vectors.h`). It times nothing and does not touch
the display.

**Portability evidence only.** It never counts toward M1 to M3, and it does
not choose the M3-06 third target (that stays the owner's decision).

**Status: host build only, not run on a board** (2026-12-30).

## Build

Boards, prerequisites and the linking of the library are those of
[`rt1170_blend_bench`](../rt1170_blend_bench/README.md): upstream board
`mimxrt1170_evk`, cm7 qualifier, revisions `A` and `B`. From the Zephyr
workspace (`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_blend_check <repo>/tests/board/rt1170_blend_check
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/rt1170_blend_check_A <repo>/tests/board/rt1170_blend_check
```

The build runs `cargo build` of `composition-ffi-staticlib` for
`thumbv7em-none-eabihf`. To use a library built beforehand, add
`-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a`.

Both commands exited 0 in the task image on 2026-12-30 (Zephyr v4.5.0).

`prj.conf` sets `CONFIG_BOOT_DELAY=45000`, so that the console can be attached
again after a power cycle. Zephyr's own wait for that option
(`lib/os/boot_banner.c` of Zephyr v4.5.0, before `main`) is one `k_busy_wait`
counted in 32-bit cycles, which wraps at 996 MHz and lasts only about 1.9 s
(inferred from source, not measured). So `main` first calls `wait_boot_delay()`,
which busy-waits until **45 s of uptime**. The RAM
image below keeps the delay: it waits until 45 s of uptime after `go`.

The console is the board's `zephyr,console`; capture it from reset to the
`CHECK-DONE` line.

## Output

```
BLEND-CHECK v1 app=rt1170_blend_check board=<target> table=<n> seed=0x<hex> abi_check_blend=<0|1>
CHECK case=<name> crc=<hex> expected=<hex> count=<n> result=<ok|fail>
...
CHECK-DONE status=<ok|fail> cases=<n> failed=<n>
```

- `crc`: CRC-32 (IEEE, Zephyr `crc32_ieee`) of all `dst_h * dst_stride` words
  of the destination after the blend: the pixels outside the rectangle and
  the stride padding are included.
- `count`: what `ce_blend` returned (a negative value is its error code).
- `result=ok`: both `crc` and `count` equal the table's. Only `crc` is printed
  with its expected value; the expected count is in `src/vectors.h`.
- `cases`: the number of `CHECK` lines, the repeats included (58 now: 42
  table rows and 8 of them twice more). `status=ok` only if `failed=0`.
- If `CE_ABI_CHECK_BLEND()` fails, nothing is blended and the last line is
  `CHECK-DONE status=fail cases=0 failed=0`.

## Cases

The table is `src/vectors.h`, at most 64x64 pixels per surface:

- opaque, premultiplied and coverage modes, each to XRGB8888 and ARGB8888 with
  plane alpha `0xFFFF`, `0x8000` and `0`;
- with and without a coverage map;
- strides larger than the width;
- a rectangle clipped at the right and bottom edges of the destination and of
  the source, one inside the source placed at (0,0), and rectangles with
  nothing to write. `ce_blend` takes unsigned coordinates, so a rectangle
  cannot start left of or above either surface: there is no left or top
  clipping to check;
- widths around one run of 16 pixels.

Inputs: an xorshift32 seeded with `BLEND_CHECK_SEED`, restarted for every
case, fills the source (with transparent and opaque runs of 16 pixels) and
then the destination. Premultiplied sources may have colour above alpha, so
that the blend's clamp is reached.

## Memory placement

The case name says where the three buffers (destination, source, coverage map)
are. The macros are those of `rt1170_blend_bench`.

| Name | Cases | Buffers |
|---|---|---|
| `<name>` | all | SDRAM (`zephyr,sram`) |
| `<name>.dtcm` | rows marked `subset` | DTCM |
| `<name>.ocram` | rows marked `subset` | destination in OCRAM1, source and map in OCRAM2 |

SDRAM and OCRAM are cacheable. The CPU writes and reads every buffer itself,
so no cache maintenance is done.

## RAM image (writes no flash)

`ram.overlay` and `ram.conf` link the app into internal RAM (code in ITCM), so
that a debug probe can load it without touching the boot flash. The build
above does not use them. Background:
[section 5 of the flash path page](../../../docs/rt1170-flash-path.md#5-fallback-that-writes-no-flash).

**Never run `west flash` on this build.** It would write the image to the boot
flash at `0x30000000` and overwrite what is there.

**Cases without a suffix, which this README calls SDRAM, are in OCRAM in this
image.** Nothing sets up SDRAM here. A log of this image must say so; its
output does not.

From `$ZEPHYR_WORKSPACE`, for revision `B` (use `@A` for revision `A`):

```sh
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_blend_check_ram \
  <repo>/tests/board/rt1170_blend_check -- \
  -DEXTRA_DTC_OVERLAY_FILE=<repo>/tests/board/rt1170_blend_check/ram.overlay \
  -DEXTRA_CONF_FILE=<repo>/tests/board/rt1170_blend_check/ram.conf
```

`zephyr.bin` starts with the vector table: word 0 is the initial SP, word 1 the
PC (the reset handler). Read both from your own build:

```sh
xxd -e -l 8 <build>/rt1170_blend_check_ram/zephyr/zephyr.bin
# 00000000: <SP> <PC>   (write each with 0x in front)
```

Load sequence, **not run on a board**. `$PYOCD` is the pyocd executable
(installation: section 3 of the flash path page). Replace `<SP>` and `<PC>`
with the two words read above; they can change with every build.

```sh
"$PYOCD" commander -W -t mimxrt1170_cm7 \
  -c 'reset halt' \
  -c "load <build>/rt1170_blend_check_ram/zephyr/zephyr.elf" \
  -c 'wreg sp <SP>' -c 'wreg pc <PC>' -c 'go'
```

Do not reset after the load, because that leaves the image.

## Keeping the table right

`crates/composition-ffi/tests/blend_check_vectors.rs` parses `src/vectors.h`,
regenerates every case's inputs, blends them with `composition-blend` and
compares count and CRC:

```sh
cargo test -p composition-ffi --test blend_check_vectors
```

A mismatch prints the row's table values and the computed ones. A new row
starts with count `0` and CRC `0x00000000`; take the values from that message.

The generator exists twice, in `src/main.c` and in the test: change both
together. The test does not compile the C code, so a change to `main.c` alone
shows only when the app runs.
