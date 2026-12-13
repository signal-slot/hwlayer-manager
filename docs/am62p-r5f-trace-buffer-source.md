# AM62P R5F board test: size and wrap behaviour of the remoteproc trace buffer, from source

Source study, 2026-11-29. Nothing here is measured; no board was touched. Every claim is tagged **read from source**
(with file and tag or commit) or **inferred**.

The M3 board run reads the R5F console from `trace0` in debugfs over ssh. The questions: how big is the buffer, does it
wrap or stop when full, how does Linux present a wrapped buffer, and what must the run do.

Public sources used: Zephyr `v4.1.0` (tag object `d46356ab`), `drivers/console/ram_console.c` and
`drivers/console/Kconfig`; OpenAMP `main`, `lib/include/openamp/remoteproc.h`; Linux. The Linux `trace0` reader
(`remoteproc_debugfs.c`) could not be fetched again for this study (the hosts answered 429 and 403), so the Linux rows
rely on `docs/am62p-r5f-remoteproc-source.md` section 3, which read it in mainline `v6.6` `ffc25326` and the TI tree
`a7758da1`. Which Zephyr version the showcase's workspace pins is not recorded in this repository: the Zephyr rows are
**read from `v4.1.0`**, and the ram_console driver is small and old (copyright 2015), so a differing version is
unlikely to change them (**inferred**).

## 1. The buffer's size

| Fact | Tag and source |
|---|---|
| The image's console is a Zephyr RAM console: `CONFIG_RAM_CONSOLE=y`, `CONFIG_UART_CONSOLE=n`, `CONFIG_SERIAL=n`, `CONFIG_PRINTK=y`. The comment says the buffer is "offered to Linux as the remote processor's trace buffer" through the SoC's resource table. | read from source: `tests/board/am62p_r5f/prj.conf` |
| `main.c` and the scene code print only through `printk` (`.log = printk` and two direct `printk` calls). | read from source: `tests/board/am62p_r5f/src/main.c`, `src/scenes.c` |
| The buffer is `char ram_console_buf[CONFIG_RAM_CONSOLE_BUFFER_SIZE]`. When the board's devicetree has a chosen `zephyr,ram-console`, the buffer is placed in that region (`RAM_CONSOLE_BUFFER_SECTION`) and `CONFIG_RAM_CONSOLE_BUFFER_SIZE` defaults to the region's `reg` size. Otherwise the default is 1024 bytes. `prj.conf` does not set the size. | read from source: Zephyr `v4.1.0` `ram_console.c`, `Kconfig` |
| The linker report of the built image lists a `RAM_CONSOLE` region of 64 KB, 64 KB used (65536 bytes in the section table), and `RSC_TABLE` of 68 bytes. So the build used the chosen-region route, and the region is 64 KiB. | read from source: `docs/board-test-am62p-r5f.md`, "Image size" (a recorded build result, not re-checked here) |
| The effective capacity is the region size minus one byte (65535 bytes), because the last byte is kept as a NUL terminator. | read from source: Zephyr `v4.1.0` `ram_console.c`, `Kconfig` help |
| The resource table's trace entry has `type = 2` (`RSC_TRACE`), `da` (device address), `len` (bytes), `reserved = 0` and a 32-byte `name`. Linux uses `da` and `len` as the file's address and its read limit. | read from source: OpenAMP `remoteproc.h` `struct fw_rsc_trace`; Linux side `docs/am62p-r5f-remoteproc-source.md` section 3, rows 3 and 6 |
| **The value of `len` in the image's trace entry, and its `da`, are not in this repository.** The resource table comes with the SoC support of the private showcase (the 68 bytes of `RSC_TABLE`). The size of the buffer Linux reads is therefore `len`, which is unknown here. | read from source: `tests/board/am62p_r5f/CMakeLists.txt` and `prj.conf` define neither; the table itself is not read |
| Expected: `len` equals the RAM_CONSOLE region (65536) or 65535, and `da` is the region's address in the R5F's view. | inferred: the 64 KB region is the only buffer the image has and the comment in `prj.conf` says the table offers it. A `len` smaller than the region would cut the output Linux sees; a larger one would read past the buffer |

Conclusion on size: the console buffer is 64 KiB with 65535 usable bytes (read from source for the Zephyr side,
via the recorded linker report); the trace entry's `len` is **not established** and is expected to match (inferred).

## 2. Wrap or stop

| Fact | Tag and source |
|---|---|
| It wraps. Each character is written at `ram_console[pos]`, then `pos = (pos + 1) % (CONFIG_RAM_CONSOLE_BUFFER_SIZE - 1)`. New output overwrites the oldest bytes in place; nothing stops, and nothing marks the wrap. The Kconfig help says: "Messages will wrap around if the actual length is exceeded." | read from source: Zephyr `v4.1.0` `ram_console.c`, `Kconfig` |
| The write position starts at 0 and the buffer is not initialised by the driver. | read from source: `ram_console.c` (`pos` is a static, no memset of the buffer) |
| Whether the section is zeroed at boot is not shown. A `.bss`-like region is zeroed by Zephyr's boot code; a NOLOAD region may not be. The linker report calls it a region, not `.bss`. If it is not zeroed, stale bytes from an earlier run or from Linux's use of the carveout can follow the new text, and the NUL after the text that `trace0` relies on (below) may be missing. | inferred |
| Linux does not clear or consume the buffer; it re-reads the whole `trace0` on every open. Reading does not advance anything and the R5F does not know it was read. | read from source: `docs/am62p-r5f-remoteproc-source.md` section 3 row 6 (every read calls `rproc_da_to_va` and `strnlen`); the R5F side has no consumer index (`ram_console.c`) |

## 3. What `trace0` shows

| Fact | Tag and source |
|---|---|
| A read gives `strnlen(va, trace->len)` bytes starting at the buffer's first byte, through `simple_read_from_buffer`. **The output ends at the first NUL byte or after `len` bytes, whichever comes first.** If the address is not mapped it returns the text `Trace trace0 not available`. | read from source: `docs/am62p-r5f-remoteproc-source.md` section 3 row 6, `remoteproc_debugfs.c:rproc_trace_read`, `v6.6` `ffc25326` and TI `a7758da1` (not re-read for this study) |
| Before the first wrap the text is linear from byte 0, in order, followed by NULs (if the buffer was zero): `trace0` shows the complete log. | inferred from the two rows above |
| After the first wrap `trace0` shows the buffer in memory order. Bytes `[0, pos)` are the newest text, bytes `[pos, size-1)` are the oldest text still kept. So the output **starts in the middle of the log, goes to the end of the stream's older part, and jumps back**: the lines are out of order and the first line is cut at a random byte. There is no NUL until byte `size-1` (the `strnlen` would cover `len` bytes, or stop at the terminator). | inferred from `ram_console_out` and the `strnlen` rule |
| No wrap marker, no head pointer and no sequence number is available to Linux. A reader cannot tell a wrapped buffer from a linear one except by the text itself (for example, a `BEGIN` line that is not first). | inferred |
| `trace0` is mode 0400 (root) and exists only while the remote processor is booted; a stop removes it. The run must read it before stopping the R5F. | read from source: `docs/am62p-r5f-remoteproc-source.md` section 3 rows 5 and 9 |

## 4. Will the 8 scenes' output fit

Estimated from the format strings in `tests/board/am62p_r5f/src/scenes.c` and `main.c` (**read from source**, the
sizes are **inferred** arithmetic, not a measurement):

- `BEGIN ...` about 45 bytes; `board test: output enable N` about 28 and `board test: backlight N` about 25;
  `SETUP: panel WxH, safety stride S, commits C latched L` about 60.
- One `SCENE` line is at most about 160 bytes with 4-digit counts (the format has two status numbers, six counters,
  `presented`, `released` and `ok`/`FAIL`); there are 8, plus one possible `commits changed while held` line each
  (about 75 bytes), and `DRAW` or `SETUP` lines only on failure.
- `RESULT ...` about 40 bytes.

The total is about 1.5 KB, and under 3 KB with every failure line, against 65535 bytes. That is about 2 to 4 percent of the
buffer, so the 8 scenes **do not wrap it** in a single run (inferred). The conditions that would change this:
the entry's `len` being much smaller than 64 KB (not established), the image printing more (a driver or Zephyr
subsystem using `printk`; the showcase driver's output is not read), or the run starting the same image twice without a reboot
(the buffer is not cleared by Linux; a restart of the same image would continue from `pos = 0` if the R5F's RAM is
re-initialised on load, which `rproc` does for loaded segments but not necessarily for a NOLOAD region; inferred).

## 5. What the board run must do

1. **Read `trace0` early and more than once.** Read it right after starting the remote processor, again after scene 8
   and `RESULT`, and once more before stopping. Save each raw dump unmodified (as a file, with a byte count). The reads
   are harmless: nothing is consumed (read from source, section 2).
2. **Record the buffer's size before trusting it.** From the running board, read `resource_table` in the rproc's debugfs
   directory (named in `docs/am62p-r5f-remoteproc-source.md`) and note the trace entry's `da` and `len`. Compare `len`
   with 65536 and 65535. Report the value. If `len` is below about 4 KB, treat the output as at risk and use point 4.
3. **Check the dump's shape, not only its content.** A complete log starts with the line `BEGIN hwlayer-manager board
   test am62p_r5f` and ends with `RESULT PASS` or `RESULT FAIL`, with `SCENE 1` to `SCENE 8` in order. If the first
   line is not `BEGIN`, or the byte count equals `len` or `len - 1` (no NUL inside), treat the buffer as wrapped or
   stale. A text that starts at `BEGIN` but ends in garbage after `RESULT` means stale bytes after the text
   (no zeroing), which is harmless for the scene lines.
4. **If the output can exceed the buffer** (the length above is a guess; a larger panel, `-DTEST_HOLD_MS` changes do not
   change the volume, but extra printing does), the run must not rely on the wrapped dump. In order of preference:
   (a) rebuild with a larger console region (only if the trace entry's `len` follows it; a source change in the
   showcase's SoC support or the chosen node, which this repository does not own: report it, do not copy showcase
   files into the repository);
   (b) poll `trace0` during the run, at an interval shorter than the time the buffer needs to fill (one scene is held
   `TEST_HOLD_MS`, 5000 ms by default (read from source), and prints one line per scene, so a read per scene suffices), and join the dumps
   by their SCENE numbers;
   (c) use the serial console as an extra (the UART is busy in this plan; the optional extra is studied separately);
   (d) the photographs of the panel still show each scene, so the scene judgement does not depend on the console,
   only the latched and release counts do (the R5F's own counters are in the SCENE lines only).
5. **Do not depend on the wrapped order.** If a wrap is seen, the report says so, takes the counts only from complete
   `SCENE` lines, and does not report a `PASS` from the console alone.
6. **A second image needs a reboot**, so the run sees a fresh buffer each time (read from source: the stop rule in
   `docs/board-test-am62p-r5f.md`). Note the buffer's leading bytes before starting, to see whether it is zeroed.

## 6. Open points (for the planner)

- The trace entry's `len` and `da`, and whether the RAM_CONSOLE section is zeroed at boot, are in the showcase's SoC
  support and linker script, which this study did not read. The board run's read of `resource_table` answers the first.
  A host check that parses the built ELF's `.resource_table` would answer both without a board (not done here).
- The Zephyr version of the showcase workspace is not recorded in the repository.
- The Linux reader was taken from the existing study, not re-read.
