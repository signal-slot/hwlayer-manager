# imx95-m7-elf-check

`scripts/imx95-m7-elf-check.sh ELF` checks a built i.MX95 Cortex-M7
`zephyr.elf` on the host before it is loaded through Linux remoteproc.

**This is a host check of file contents, not a board result.** It touches no
board and says nothing about whether the image runs.

## Prerequisites

- `readelf` (binutils), or another readelf-compatible tool named in `READELF`
  (for example the Zephyr SDK's `arm-zephyr-eabi-readelf`).
- `awk`, `grep`, a POSIX `sh`.

## Usage

```
scripts/imx95-m7-elf-check.sh ELF
```

- `ELF`: the built image. Exactly one argument.
- Environment `READELF`: the readelf to use (default `readelf`).
- Environment `RANGES`: the ranges file (default
  `scripts/testdata/imx95-m7-elf-check/ranges.txt`).

Exit status: 0 ok, 1 fail, 2 usage error (wrong argument count, ELF not a
file, ranges file missing).

## What it checks

1. The ELF is 32-bit ARM (`Class: ELF32`, `Machine: ARM`).
2. It has a `.resource_table` section, which Linux `imx_rproc` needs
   (see `docs/imx95-m7-memory-map.md`, the SoC linker script entry).
3. Every `PT_LOAD` segment with a non-zero memory size lies, by physical
   address and memory size, inside one range of `ranges.txt`: ITCM, DTCM, the
   16 MiB `m7_reserved` carve-out and the 4 KiB `rsc_table` carve-out. The
   vdev vring and buffer carve-outs are not allowed.
4. The entry point (Thumb bit cleared) lies inside a loaded segment.

Output is one line: `M7ELF: ok` or `M7ELF: fail <reason>` (the first failure
only).

## Ranges file

`scripts/testdata/imx95-m7-elf-check/ranges.txt` holds `NAME START END` lines
(hex, M7 address view, END exclusive). The values are SoC addresses copied from
`docs/imx95-m7-memory-map.md`; the file's comment names the lines. If that doc
changes, update the file and its comment together.

## Test

```
sh scripts/imx95-m7-elf-check.test.sh
```

The test feeds canned `readelf` outputs (`pass.h`, `pass.l`, `pass.S` in the
testdata directory) through a `READELF` stub and covers: pass, missing resource
table, segment out of range, segment running past its range, bad entry point,
non-32-bit-ARM ELF, no argument (exit 2) and a missing file (exit 2). It does
not use a real ARM ELF, so readelf's real output format is only as faithful as
the canned files.
