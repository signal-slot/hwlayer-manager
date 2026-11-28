# AM62P MCU R5F: the MCU UART as an optional second console (desk note)

Desk note, 2026-11-29. It makes no hardware claim. Every statement is tagged
*read from source* (with the file) or *inferred*. Files read: the four files
under `tests/board/am62p_r5f/` that mention the console (`prj.conf`,
`CMakeLists.txt`, `README.md`, `src/main.c` header comment) and
`docs/board-test-am62p-r5f.md`. `docs/remoteproc-bringup.md` does not exist in
this repository (the document the board-test doc points to lives in the
showcase and was not read), and the directory has no board overlay.

## 1. Which console device does the test select today?

- The test selects a RAM console: `CONFIG_RAM_CONSOLE=y`, with `CONFIG_SERIAL=n`
  and `CONFIG_UART_CONSOLE=n`. *Read from source:* `tests/board/am62p_r5f/prj.conf`.
- There is no devicetree overlay and no board `.conf` in the directory; the only
  configuration file is `prj.conf`. *Read from source:* directory listing of
  `tests/board/am62p_r5f/`.
- `zephyr,console` is not chosen by the test. If the board's own devicetree
  chooses one, it is not overridden here. *Inferred* (no overlay exists; the
  board files were not read).

## 2. Where do printk and console output go?

- To the RAM console only, which the SoC's resource table offers to Linux as
  the remote processor's trace buffer. The `prj.conf` comment says Linux keeps
  the UART. *Read from source:* `tests/board/am62p_r5f/prj.conf`;
  `docs/board-test-am62p-r5f.md` ("read the console from its trace buffer";
  the image's linker report lists a 64 KB `RAM_CONSOLE` region).
- `printk` is the console API of the test. *Read from source:*
  `tests/board/am62p_r5f/src/main.c` (header comment) and
  `docs/board-test-am62p-r5f.md`.
- Output reaches the UART in no way today: the UART console and the serial
  driver are off. *Inferred* from `CONFIG_SERIAL=n` and `CONFIG_UART_CONSOLE=n`.

## 3. What would add a UART console next to the trace buffer?

Zephyr can run several console backends at once; the options below are the
ones to touch. None is in the test's files except where tagged.

| Change | Tag |
|---|---|
| Keep `CONFIG_RAM_CONSOLE=y` and `CONFIG_PRINTK=y` (the trace buffer stays) | read from source: `tests/board/am62p_r5f/prj.conf` |
| Change `CONFIG_SERIAL=n` to `y` | read from source: the line to change is in `prj.conf`; that it is needed is inferred |
| Change `CONFIG_UART_CONSOLE=n` to `y` (printk then also goes to the UART) | read from source: the line to change is in `prj.conf`; that both backends then print is inferred |
| Devicetree: `chosen { zephyr,console = &<MCU UART node>; }` in a new board overlay file, plus `status = "okay"` and the pin and clock setup of that node if the board file lacks them | inferred (no overlay exists; the board's devicetree was not read) |
| Possibly `CONFIG_UART_INTERRUPT_DRIVEN` or a UART driver option for the SoC | inferred; not checked |
| Reserve nothing new in the resource table; the trace buffer entry is untouched | inferred |

## 4. What must the board session check before relying on it?

- Whether Linux or another core already owns the MCU UART (pin mux, clock,
  power domain, an assigned remote-processor resource). The `prj.conf` comment
  says Linux keeps the UART; two owners would corrupt output or disturb the
  other. Inferred; the answer comes from the board session, not from this note.
- Whether the UART instance Zephyr's board devicetree names is the one wired to
  the farm's serial resource, and whether that resource is free at the time.
- That the image still fits: a UART driver adds code and the 64 KB RAM console
  region must stay in the image. Re-read the linker report. Inferred.
- That the trace buffer is still the reference console: compare the SCENE and
  RESULT lines from both. Inferred.
- That the UART's baud rate and the terminal side match what the devicetree
  sets, and that the first run with it is not the only run (a second image needs
  a reboot). *Read from source:* `docs/board-test-am62p-r5f.md` for the reboot.

## Verdict

The test has a trace-buffer-only console today and no UART path; adding one is
a small `prj.conf` change plus a devicetree overlay, but the overlay content and
the UART ownership are unknown from the files read. It is not worth doing
before the first trace-buffer run; treat it as optional.

## Suggested follow-ups

1. Read the board's own devicetree for the chosen console and the MCU UART's
   status, in a separate desk item.
2. In the board session, check ownership of the MCU UART first, before any image
   with the UART enabled.
3. Build one image variant with both consoles only after the trace-buffer run
   has passed.
