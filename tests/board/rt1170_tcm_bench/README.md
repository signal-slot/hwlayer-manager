# ce_blend in tightly coupled memory on the i.MX RT1170 Cortex-M7 (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170. It times one
blend with `ce_blend`
(`crates/composition-ffi/include/composition_engine.h`) while three things move
into tightly coupled memory (TCM):

1. the **stack** of the calling thread: SDRAM or DTCM;
2. the **overlay rows** `ce_blend` reads: from SDRAM, or copied to DTCM first,
   with the copy inside the timed interval;
3. the **code** of `ce_blend`: flash or ITCM. This is a build variant.

[`../rt1170_blend_bench`](../rt1170_blend_bench/README.md) cannot answer this:
its `.dtcm` cases move only the pixel buffers, while the stack stays in SDRAM and
the code in flash.

**Portability and timing evidence only.** It never counts toward M1 to M3, and
it does not choose the M3-06 third target (that stays the owner's decision). No
display output.

**Status: host build only, not run on a board** (2026-12-31). **Every timing is
not measured.**

## Build

Prerequisites as for `../rt1170_blend_bench`: a Zephyr v4.5.0 workspace with
`hal_nxp` and `cmsis_6` (`scripts/prepare-zephyr.sh`), the Zephyr SDK with
`arm-zephyr-eabi`, and Rust with `thumbv7em-none-eabihf`. From the Zephyr
workspace (`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
# code where the linker puts it (flash)
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/rt1170_tcm_bench_A <repo>/tests/board/rt1170_tcm_bench
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_tcm_bench_B <repo>/tests/board/rt1170_tcm_bench
# ce_blend code in ITCM
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/rt1170_tcm_bench_A_itcm <repo>/tests/board/rt1170_tcm_bench -- -DCONFIG_TCM_BENCH_CODE_ITCM=y
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_tcm_bench_B_itcm <repo>/tests/board/rt1170_tcm_bench -- -DCONFIG_TCM_BENCH_CODE_ITCM=y
```

The build runs cargo for `libcomposition_engine.a` in the build directory. To
link one built beforehand add
`-DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a` after the `--`; the
ITCM variant needs that file name.

| Option | Default | Meaning |
|---|---|---|
| `CONFIG_TCM_BENCH_CODE_ITCM` | n | The code of `ce_blend` in ITCM |
| `CONFIG_TCM_BENCH_BAND_ROWS` | 16 | Overlay rows copied to DTCM per `ce_blend` call, 1 to 128. 1 copies row by row, with one call per row. Part of the case names |
| `CONFIG_TCM_BENCH_ITERATIONS` | 20 | Timed passes per case, after one untimed warm-up |

### Host build, 2026-12-31

Zephyr v4.5.0, Zephyr SDK 1.0.1. All four commands exit 0 with no compiler
warning. Link report:

| Build | FLASH | RAM (SDRAM) | ITCM | DTCM |
|---|---|---|---|---|
| A | 62444 B of 16 MB | 12921728 B of 64 MB | 0 of 256 KB | 27264 B of 256 KB |
| B | 62640 B of 64 MB | 12921728 B of 64 MB | 0 of 256 KB | 27264 B of 256 KB |
| A, ITCM | 62496 B of 16 MB | 12921728 B of 64 MB | 2848 B of 256 KB | 27264 B of 256 KB |
| B, ITCM | 62696 B of 64 MB | 12921728 B of 64 MB | 2848 B of 256 KB | 27264 B of 256 KB |

Symbol addresses (`arm-zephyr-eabi-nm <build>/zephyr/zephyr.elf`), the same for
both revisions:

| Symbol | Default build | ITCM build |
|---|---|---|
| `dtcm_stack` | 0x20000000 (DTCM) | the same |
| `dtcm_band`, the copy buffer | 0x20001080 (DTCM) | the same |
| `sdram_stack` | 0x80000600 (SDRAM) | the same |
| `ce_blend` | 0x30008a96 (flash) | 0x000000a4 (ITCM) |
| the pixel loop, `composition_blend::blend::{closure#0}` | 0x30008de4 (flash) | 0x000003f2 (ITCM) |
| `CoverageMap::rebuild_all` | 0x30009312 (flash) | 0x00000920 (ITCM) |
| `memcpy` (hal_nxp) | 0x300023b8 (flash) | 0x30002ed8 (flash) |

### How the code gets into ITCM

Without a change to Zephyr. `zephyr_code_relocate()` does not fit: its script
(`scripts/build/gen_relocate_app.py`) looks for the object files of Zephyr's own
targets and does not open an archive. Instead, `zephyr_linker_sources(ITCM_SECTION
itcm-code.ld)` adds [`itcm-code.ld`](itcm-code.ld) to Zephyr's ITCM output
section. That section comes before `.text` in the linker script, so it gets the
code first, and `arch_data_copy()` (`arch/common/xip.c`) copies it from flash at
boot.

- **Moved:** the archive's `composition_ffi` and `composition_blend` code that
  the link keeps, 2848 bytes.
- **Not moved:** the rest of the archive. It can supply `memcpy` and `memset`,
  and boot code calls those before the ITCM is filled. A first version that moved
  the whole archive failed to boot in an emulator for that reason.
- **Still in flash:** `memcpy`, the timing loop and `memset`. `ce_blend` clears
  its coverage map through `memset` code (`__aeabi_memclr4`), once per
  `premul100` call. Calls between flash and ITCM go through a short linker
  veneer.

## Cases

Output 720x1280 XRGB8888, destination in SDRAM; overlay 360x640 at (180,320), the
shape of rows A1-A6. `opaque` and `premul100` are those of
`../rt1170_blend_bench`: XRGB8888 `0xFFFF0000` without a coverage map, and
premultiplied `0x80804020` with one. Each build has eight cases, with
`<code>` = `flash` or `itcm`:

| Case name | Stack | `ce_blend` reads | `ce_blend` calls | ns per frame |
|---|---|---|---|---|
| `360x640-opaque-blend.code-<code>.stack-sdram.src-sdram` | SDRAM | SDRAM | 1 | not measured |
| `360x640-opaque-blend.code-<code>.stack-sdram.src-dtcm-copy16` | SDRAM | DTCM | 40 | not measured |
| `360x640-opaque-blend.code-<code>.stack-dtcm.src-sdram` | DTCM | SDRAM | 1 | not measured |
| `360x640-opaque-blend.code-<code>.stack-dtcm.src-dtcm-copy16` | DTCM | DTCM | 40 | not measured |
| `360x640-premul100-blend.code-<code>.stack-sdram.src-sdram` | SDRAM | SDRAM | 1 | not measured |
| `360x640-premul100-blend.code-<code>.stack-sdram.src-dtcm-copy16` | SDRAM | DTCM | 40 | not measured |
| `360x640-premul100-blend.code-<code>.stack-dtcm.src-sdram` | DTCM | SDRAM | 1 | not measured |
| `360x640-premul100-blend.code-<code>.stack-dtcm.src-dtcm-copy16` | DTCM | DTCM | 40 | not measured |

- **Stack:** two threads run the same function at the same priority with stacks
  of the same size. `ce_blend`'s argument structures are on that stack too. The
  pixel loop reads the stack or these structures 12 times per pixel
  (`docs/rt1170-blend-expectation.md` §2). Interrupts use Zephyr's own stack in
  SDRAM in every case.
- **Copy:** per band, one `memcpy` per overlay row into the DTCM buffer, then one
  `ce_blend` call on the band.
- **The coverage map stays in SDRAM** (cached) in every case. A copy case reuses
  the map words of one band.

## What each comparison answers

All answers are **not measured**.

| Compare | Question |
|---|---|
| `stack-sdram` with `stack-dtcm`, the rest equal | What does a caller gain from a stack in DTCM, against one in cached SDRAM? |
| `src-sdram` with `src-dtcm-copy16`, the rest equal | Does copying the overlay to DTCM first pay for itself? |
| `code-flash` with `code-itcm`, the rest equal (two images) | What does code in ITCM gain over flash through the I-cache? |
| `code-flash.stack-sdram.src-sdram` with `code-itcm.stack-dtcm.src-dtcm-copy16` | What do all three together gain? |

Limits:

- **The copy comparison includes 40 calls instead of 1.** The difference is the
  copy, the faster reads and the extra calls together. Builds with other
  `CONFIG_TCM_BENCH_BAND_ROWS` show how much the number of calls matters.
- **`premul100` reads the overlay twice per call**, for the coverage map and for
  the blend. The copy reads SDRAM only once, so `opaque` and `premul100` may
  answer differently.
- **The code comparison is between two images.** Other code moves too, `memcpy`
  among it. Calls are repeated back to back, so the I-cache is warm; a blend once
  per frame after other work is not covered.
- No D-cache maintenance is done or timed (`path=blend`).

## Safeguards

As in `../rt1170_blend_bench`, whose README explains them: the wait until 45 s
of uptime before the first line, the refusal of a cycle counter that does not
count, stops or disagrees with the uptime, and the clock read at run time. In
addition:

- **Placement.** The app checks the addresses of `ce_blend`, the buffers and a
  variable on the running stack against the devicetree regions. A mismatch is a
  `BENCH-ERROR`.
- **Result.** Each case is compared with the in-place blend (one plain
  `ce_blend` call per pass) over the whole 720x1280 destination, twice: before the
  timing with an overlay whose pixels all differ, so that a wrong row shows, and
  after it with the timed overlay. A difference is `CASE-CHECK ... fail`.

After any of these the case has no `BENCH` line and the run ends
`BENCH-DONE status=fail`.

## Capture and summary

Capture the console (LPUART1, 115200) from reset to the `BENCH-DONE` line, one
file per image. The log has the format of `../rt1170_blend_bench`, so its
`extract.sh` reads it:

```sh
sh tests/board/rt1170_blend_bench/host/extract.sh console.log 2026-12-31T12:34:56Z > bench.log
python3 -I scripts/precompose-bench-summary.py bench.log
```

The date is the host's UTC time at capture.

## Which readers accept the log

**Tried on an invented log, not on a board run** (2026-12-31): one sample per
image, written from the `printk` formats of `src/main.c` with invented values,
not committed. Both samples gave the same results.

| Command | Reads the log? | Reason |
|---|---|---|
| `sh tests/board/rt1170_blend_bench/host/extract.sh console.log <UTC date> > bench.log` | yes, exit 0 | It keeps the `PRECOMPOSE-BENCH v1`, `BENCH` and `BENCH-END` lines |
| `python3 -I scripts/precompose-bench-summary.py bench.log` (the `extract.sh` output) | yes, exit 0, `Verdict: OK, 8 cases` | The lines are v1, `path=blend` |
| `python3 -I scripts/rt1170-blend-bench-report.py console.log` | **no**, exit 1, `malformed line` at `BENCH-INFO app=` | It requires `app=rt1170_blend_bench`. It would also refuse `CASE-MEM`, where this app adds `code=` and `stack=` before `dst=` and `blend_reads=` before `map=` |

So for this app use `extract.sh` and the summary. There is no report-script
table with the run facts and cycles per pixel: take them from the console log.
In `CASE-MEM`, `src=` is where the overlay is stored (SDRAM in every case) and
`blend_reads=` is what `ce_blend` reads (DTCM in the copy cases).

## Console output

```
BENCH-INFO app=rt1170_tcm_bench board=<target> output=720x1280 iterations=<n> band_rows=<n> code=<flash|itcm>
BENCH-INFO buffers sdram_dst=<addr> sdram_src=<addr> sdram_map=<addr> dtcm_band=<addr>
BENCH-INFO stacks sdram_stack=<addr> dtcm_stack=<addr> size=<n>
BENCH-INFO placement ce_blend=<addr> memcpy=<addr> main=<addr>
BENCH-INFO abi_check_blend=<0|1> map_words_ok=<0|1>
CLOCK ... / CACHE ... / DWT ...              as in rt1170_blend_bench
BENCH-INFO at=header uptime_ms=<n>
PRECOMPOSE-BENCH v1 date=@DATE@ soc=nxp,mimxrt1176 output=720x1280 format=XR24 iterations=<n>
BENCH-INFO in-place kind=<kind> pattern_covered=<n> covered=<n> first=<hex>     once per kind
CASE-MEM case=<name> code=<..> stack=<..> dst=<..> src=<..> blend_reads=<..> map=<..|none> ce_blend_calls=<n> dst_surface=<WxH> at=<x>,<y>
CASE-CHECK case=<name> <ok|fail> ...         ok: with stack_at=<addr>
CASE-CYCLES case=<name> covered=<n> min=<c> median=<c> max=<c>
BENCH case=<name> dst=360x640 src=360x640 covered=<n> path=blend ns_min=<n> ns_median=<n> ns_max=<n>
...                                          (8 cases)
BENCH-INFO at=end uptime_ms=<n>
BENCH-END cases=<n>
BENCH-DONE status=<ok|fail> errors=<n>
```

## Emulated run, 2026-12-31: function only

`src/main.c` and `itcm-code.ld`, unchanged, were built for Zephyr's `mps2/an500`
and run under QEMU 8.2.2 with 3 iterations. A throwaway wrapper, not in the
repository, stood in for the cycle counter and `fsl_clock.h` and named emulated
RAM as SDRAM, DTCM and ITCM. The default build, the ITCM build, and the ITCM
build with 7-row bands (640 is not a multiple of 7) each ended
`BENCH-DONE status=ok` with 8 cases. **The timings have no meaning and are not
recorded.** Real TCM, the caches, the MPU and the RT1170 boot were not exercised.
