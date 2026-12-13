# am62p-m3-shared-addr.py: address of `.m3_shared` from an R5F ELF

In the M3-03 A53 variant (`docs/m3-03-a53-producer-design.md` section 2.2) the R5F image links a section `.m3_shared` that holds the symbol `m3_shared`. The host passes the symbol's physical address to the A53 producer. This tool reads it from the ELF and checks it. It parses the ELF32 little-endian section and symbol tables itself (no readelf), uses the standard library only, and touches no device and no file but the ELF.

```sh
python3 -I scripts/am62p-m3-shared-addr.py ELF [--carveout BASE:SIZE]
```

`--carveout` takes numbers in any base Python accepts (`0x...` or decimal). It is optional; without it the range check is not done.

Output, one line on stdout: `M3_SHARED addr 0x... size N section-align N`.

- `addr`: value of the symbol `m3_shared`. The design says the device address equals the bus address, and remoteproc loads at the segment's `p_paddr`, so the tool does not translate it. The tool does not read program headers.
- `size`: `sh_size` of `.m3_shared`, in bytes.
- `section-align`: `sh_addralign` of the section.

Exit status:

| Code | Meaning |
| --- | --- |
| 0 | line printed, all checks passed |
| 1 | a check failed (reason on stderr, prefix `FAIL:`): not ELF32 little-endian, unreadable or malformed ELF; section or symbol missing (or duplicated); section empty; symbol not inside the section; symbol or section address, or the section's alignment, not a multiple of 64 KiB; section not wholly inside `--carveout` |
| 2 | usage error (no or extra ELF, unknown option, bad `--carveout`) |

The tool says nothing about the contents of the section, caches or timing. Whether the A53 may map the range is a board question (`/dev/mem`, design section 5).

Test: `sh scripts/am62p-m3-shared-addr.test.sh`. It builds minimal ELF32 files with Python and, if `$ZEPHYR_SDK_INSTALL_DIR` has `arm-zephyr-eabi-gcc`, one real object linked with a small linker script. The carve-out values in the test are made up, not board values.
