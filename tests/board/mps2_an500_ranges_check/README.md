# ce_blend_touched_ranges check on an emulated Cortex-M7 (QEMU mps2/an500)

A Zephyr v4.5.0 app that compares what `ce_blend_touched_ranges`
(`crates/composition-ffi/include/composition_engine.h`) reports with the
destination bytes `ce_blend` changes, on the `thumbv7em-none-eabihf` build of
the library. `tests/board/rt1170_sync_bench` relies on that function to clean
only the touched parts of a buffer; its other tests run on the host.

**Functional evidence from an emulator only, no timing meaning. It never
counts toward M1 to M3, and it does not choose the M3-06 third target** (that
stays the owner's decision).

It says nothing about the RT1170 itself: its memories, D-cache, clocks and
display are not emulated, so no cache cleaning is checked. It is not part of
CI.

## What is checked

Each case runs `ce_blend` with a coverage map (`null-map` and
`window-null-map`: NULL with 0 words), then `ce_blend_touched_ranges` with the
same arguments and map words. The destination is XRGB8888 with a top byte of
0 beforehand, plane alpha is opaque.

- `ce_blend` returns the number of pixels of the clipped rectangle, or with a
  map, of its pixels in source runs of 16 that hold a non-zero alpha (worked
  out in the app, not read from the map). Of these, those with a non-zero
  alpha (all, if opaque) changed, and no other word of the buffer did,
  padding and the words after the surface included.
- Every changed byte lies in a reported range.
- No range leaves the clipped rectangle's rows and columns.
- The ranges are exactly the maximal byte spans of the written pixels, hence
  ascending, apart (adjacent spans merged) and of that number.
- Every capacity from 0 to one more than needed, and 64: a smaller array gets
  the same ranges with the last one widened to the end of the last span (it
  may then cover other columns, but starts and ends inside the rectangle);
  capacity 0 is refused with `CE_ERR_INVALID_ARGUMENT`, or returns 0 if the
  rectangle is clipped to nothing; entries beyond the returned number are
  left as they were.
- `ce_blend_touched_ranges` does not write the destination.
- The ranges asked without the map cover the blend made with it.

The app calls `ce_abi_check_blend` and `ce_abi_check_blend_range` first, and
on a mismatch prints `RANGES-DONE status=fail cases=0 failed=0` without
calling the library further.

The coordinates are unsigned, so a destination rectangle cannot be clipped at
the left or top edge. `edge-left-flush` and `edge-top-flush` are rectangles
flush with those edges, their source window starting inside the source.

Not covered: ARGB8888 destinations, plane alpha below opaque (neither changes
which bytes are written) and the refusals of bad arguments (the host tests,
`crates/composition-ffi/tests/blend_ranges_ffi.rs`).

## Build

Prerequisites as for [`rt1170_blend_bench`](../rt1170_blend_bench/README.md)
(Zephyr v4.5.0 workspace, Zephyr SDK with `arm-zephyr-eabi`, Rust with
`thumbv7em-none-eabihf`). From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_ranges_check <repo>/tests/board/mps2_an500_ranges_check
```

The build runs cargo itself; `-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a`
links a library built beforehand. `Kconfig` selects `CPU_HAS_FPU` for the
reason given in
[`mps2_an500_blend_check`](../mps2_an500_blend_check/README.md). The overlay
only names the console: all buffers are static data in the board's ordinary
RAM, so no memory region is added.

## Run

`qemu-system-arm` is needed. The task image lacks it (2026-12-30). It was
installed for the session with `sudo apt-get install qemu-system-arm`, after
`sudo apt-get update` (without which two dependencies failed to download with
404): QEMU 8.2.2, `1:8.2.2+ds-0ubuntu1.20`.

`west build -t run` does not use QEMU for this board. Start it directly:

```sh
timeout 30 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_ranges_check/zephyr/zephyr.elf < /dev/null
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `RANGES-DONE` line, not the
exit status. A failed case adds `why=<check> at=<number>` to its line.

## Emulated run, 2026-12-30

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2. The build exited 0 without
warnings. No fault of the crate showed. Console:

```
*** Booting Zephyr OS build v4.5.0 ***
RANGES-CHECK v1 app=mps2_an500_ranges_check board=mps2/an500 table=27 abi_check_blend=1 abi_check_blend_range=1
CASE name=opaque-full written=512 changed=2042 ranges=1 capacities=4 result=ok
CASE name=opaque-inner written=512 changed=2039 ranges=8 capacities=11 result=ok
CASE name=premult-sparse written=720 changed=1670 ranges=20 capacities=23 result=ok
CASE name=coverage-sparse written=496 changed=1133 ranges=18 capacities=21 result=ok
CASE name=no-coverage written=0 changed=0 ranges=0 capacities=3 result=ok
CASE name=null-map written=480 changed=653 ranges=6 capacities=9 result=ok
CASE name=edge-left-flush written=316 changed=720 ranges=14 capacities=17 result=ok
CASE name=edge-top-flush written=320 changed=557 ranges=11 capacities=14 result=ok
CASE name=clip-dst-right written=94 changed=258 ranges=3 capacities=6 result=ok
CASE name=clip-dst-bottom written=48 changed=72 ranges=3 capacities=6 result=ok
CASE name=clip-src-right written=102 changed=163 ranges=6 capacities=9 result=ok
CASE name=clip-src-bottom written=64 changed=136 ranges=4 capacities=7 result=ok
CASE name=clip-all-huge-size written=144 changed=112 ranges=8 capacities=11 result=ok
CASE name=outside-dst-right written=0 changed=0 ranges=0 capacities=3 result=ok
CASE name=outside-dst-bottom written=0 changed=0 ranges=0 capacities=3 result=ok
CASE name=outside-dst-max written=0 changed=0 ranges=0 capacities=3 result=ok
CASE name=outside-src-right written=0 changed=0 ranges=0 capacities=3 result=ok
CASE name=outside-src-bottom written=0 changed=0 ranges=0 capacities=3 result=ok
CASE name=outside-src-max written=0 changed=0 ranges=0 capacities=3 result=ok
CASE name=empty-rect written=0 changed=0 ranges=0 capacities=3 result=ok
CASE name=width-45 written=151 changed=364 ranges=4 capacities=7 result=ok
CASE name=width-17-opaque written=85 changed=340 ranges=5 capacities=8 result=ok
CASE name=stride-larger written=208 changed=470 ranges=9 capacities=12 result=ok
CASE name=stride-larger-opaque written=512 changed=2045 ranges=8 capacities=11 result=ok
CASE name=window-null-map written=250 changed=244 ranges=5 capacities=8 result=ok
CASE name=window-opaque written=250 changed=998 ranges=5 capacities=8 result=ok
CASE name=two-map-words written=1112 changed=1858 ranges=39 capacities=42 result=ok
RANGES-DONE status=ok cases=27 failed=0
```

`changed=` counts bytes, so it is not `4 * written`: a colour byte can keep
its value, and a transparent pixel of a covered run is not changed.

### Whether the check can fail, 2026-12-30

The same app was linked with libraries built from temporary copies of the
repository, each with one deliberate fault in `write_ranges` of
`crates/composition-ffi/src/lib.rs` (where the C function walks, merges and
widens the spans). The repository's crate was not changed.

| Fault in the copy | Failed cases of 27 |
|---|---|
| a full array is not widened | 19 |
| adjacent spans are not merged | 11 |
| the run of source pixels 16 to 31 is skipped | 9 |
| without a map, a row's span runs to the source's width | 2 |
