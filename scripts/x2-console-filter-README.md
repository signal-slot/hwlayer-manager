# x2-console-filter

`x2-console-filter.py` reads a console or dmesg log file and prints the kernel
messages that concern the display path. It reads a file only. It claims
nothing about a board: what the lines mean, and whether a run was clean, is
for the session that captured the log.

```
python3 -I scripts/x2-console-filter.py LOG [--since MARKER] [--until MARKER] [--case-markers]
```

- Kept: lines containing `imx-lcdifv3`, `lcdifv3`, `imx-drm`, `drm`, `[drm:`,
  `dwhdmi` or `hdmi` (case-insensitive), printed with their own timestamp and
  prefix. ANSI escapes and carriage returns are removed first.
- Summary: `messages N errors M`. An error is a kept line containing `error`,
  `fail`, `timeout`, `underrun` or `WARNING` (case-insensitive).
- `--since MARKER`: start after the first line containing the literal text
  MARKER (for example `CASE pitch-modeset start`, echoed by the session).
  `--until MARKER`: stop before the next line containing it. A marker that is
  not found is a usage error. Marker lines are not messages.
- `--case-markers`: report per case. A case runs from a line
  `CASE <name> start` to the next `CASE <name> end` (or the next start).
  Output has a `CASE <name>` heading, its messages and
  `case <name>: messages N errors M` for each case, then `total errors M`.
  Lines outside any case are ignored.

Exit status: 0 no errors, 1 errors, 2 usage error (bad option, unreadable
file, missing marker).

Test: `sh scripts/x2-console-filter.test.sh` (synthetic logs only).
