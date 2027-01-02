# RAM image of the RT1170 blend bench (writes no flash)

`ram.overlay` and `ram.conf` link [this app](README.md) into internal RAM, so
that a debug probe can load it without writing the boot flash, for a first
small figure. The settings are those of the RAM image of
[`rt1170_blend_check`](../rt1170_blend_check/README.md#ram-image-writes-no-flash):
code in ITCM, data and stacks in OCRAM, SDRAM disabled (nothing initialises it
after a debugger load), no boot header. The flash build does not use the two
files.

**Status: host build only, not run on a board** (2027-01-01).

**Never run `west flash` on this build directory.** It would write the image to
the boot flash at `0x30000000` and overwrite what is there.

**Portability and timing evidence only.** It never counts toward M1 to M3, and
it does not choose the M3-06 third target.

## Build

Prerequisites as in the [README](README.md#build). From `$ZEPHYR_WORKSPACE`,
with `<repo>` the repository root:

```sh
# Revision B (MIMXRT1170-EVKB)
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_blend_bench_ram \
  <repo>/tests/board/rt1170_blend_bench -- \
  -DEXTRA_DTC_OVERLAY_FILE=<repo>/tests/board/rt1170_blend_bench/ram.overlay \
  -DEXTRA_CONF_FILE=<repo>/tests/board/rt1170_blend_bench/ram.conf
# Revision A (MIMXRT1170-EVK)
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/rt1170_blend_bench_A_ram \
  <repo>/tests/board/rt1170_blend_bench -- \
  -DEXTRA_DTC_OVERLAY_FILE=<repo>/tests/board/rt1170_blend_bench/ram.overlay \
  -DEXTRA_CONF_FILE=<repo>/tests/board/rt1170_blend_bench/ram.conf
```

[`scripts/build-rt1170-apps.sh`](../../../scripts/build-rt1170-apps-README.md)
builds it for both revisions, as `rt1170_blend_bench ram`.

## Memory report of the link

Both commands exited 0 without a compiler warning (Zephyr v4.5.0, rustc 1.100.1,
`observed 2027-01-01`, host build).

| Region | Revision B | Revision A | Size | Holds |
|---|---|---|---|---|
| `FLASH` (here ITCM, `0x00000000`) | 53596 B | 53396 B | 256 KB | code, constants, initial data |
| `RAM` (here OCRAM, `0x20200000`) | 12 KB | 12 KB | 256 KB | data, bss, stacks (the main stack among them) |
| `DTCM` | 33024 B | 33024 B | 256 KB | the `.dtcm` buffers |
| `OCRAM1` | 256 KB | 256 KB | 512 KB | the `.ocram` destination |
| `OCRAM2` | 257 KB | 257 KB | 512 KB | the `.ocram` source and map |
| `SDRAM` | 0 B | 0 B | 64 MB | nothing |

`readelf -l` shows no loadable segment in the flash window at `0x30000000` on
either revision. The segments with file contents are in ITCM and at
`0x20200000` (physical address in ITCM); the others are zero-filled RAM. The
256 KB ITCM and DTCM sizes are the devicetree's; the board's fuses set the real
split (inferred).

## Cases that remain

Nine `path=blend` cases and six `path=blend+sync` cases, 15 `BENCH` lines, each
size with `opaque`, `premul100` and `premul25`:

| Case names | Code | Stack | dst, src, map | `blend+sync` too |
|---|---|---|---|---|
| `64x64-<kind>-blend.dtcm.code-itcm` | ITCM | OCRAM, cached | DTCM, not cached | no |
| `64x64-<kind>-blend.ocram.code-itcm` | ITCM | OCRAM, cached | OCRAM1, OCRAM2, cached | yes |
| `256x256-<kind>-blend.ocram.code-itcm` | ITCM | OCRAM, cached | OCRAM1, OCRAM2, cached | yes |

A `blend+sync` name has `+sync` after `-blend`, for example
`64x64-opaque-blend+sync.ocram.code-itcm`. `CASE-MEM` states where the buffers
are; `BENCH-INFO placement` prints the addresses of `ce_blend` and of the main
stack.

**Left out at build time:** every case with its buffers in SDRAM, which is all
those over a full-output base: 64x64, 256x256, 1920x120, the full output and
the half-size A1-A6 overlay. None of the larger overlays fits on chip (dst and
src of 360x640 are 900 KB each, an OCRAM bank is 512 KB). So this image gives
**no per-frame figure and no figure for rows A1-A6**. In every remaining case
the destination is a surface of the overlay's size, not the output.

The `output=` of the header is the build's setting (1920x1080 by default). No
surface of that size exists here, and `CONFIG_BLEND_BENCH_OUTPUT_720X1280=y`
would not change the cases.

## A figure from ITCM is its own case

The flash build runs `ce_blend` from flash through the I-cache; this image runs
it from ITCM, and its stack is in OCRAM instead of SDRAM. **A figure of this
image is not the figure of the flash build's case of the same size.** Quote it
with the `.code-itcm` suffix of its name, and do not put it in a table or a
budget as a flash-code figure.

[`rt1170-blend-bounds.py`](../../../scripts/rt1170-blend-bounds-README.md)
compares the `.code-itcm` cases with bounds of their own
([section 13 of the expectation page](../../../docs/rt1170-blend-expectation.md)),
never with the flash build's. Run it on the console log:
`python3 -I scripts/rt1170-blend-bounds.py LOG`, from the repository root. **Read
the log's `CACHE` line first:** the script does not, and with the D-cache off any
case of this image can stay inside. Exit 0 means that every case is inside, which
is plausible and not confirmed.

## Load and capture: not run on a board

Follow
[section 4 of the session runbook](../../../docs/rt1170-session-runbook.md#4-ram-only-blend-check-first-writes-no-flash),
which is written for blend-check, with these differences:

- `APP` is `$REPO/tests/board/rt1170_blend_bench` and `RAM` is
  `$BUILD/rt1170_blend_bench_ram` (`..._A_ram` for revision A).
- The capture has `--done BENCH-DONE` and its own `--out` file.
- Take SP and PC from this build's `zephyr.bin`. They change with every build.

The app prints nothing of the run until 45 s of uptime after `go`. Then pass the
console log through `host/extract.sh` and
`scripts/precompose-bench-summary.py` as in the
[README](README.md#extraction).

## What was checked on the host (2027-01-01)

A **synthetic** console log, filled from the `printk` formats of `src/main.c`
with the 15 case names above and invented numbers, went through
`host/extract.sh` (exit 0), `precompose-bench-summary.py` (exit 0,
`Verdict: OK, 15 cases`) and `rt1170-blend-bench-report.py` (exit 0). It is not
a run of the image.
