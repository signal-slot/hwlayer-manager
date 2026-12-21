# check-am62p-dss-regdump-decodes

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

`scripts/check-am62p-dss-regdump-decodes.sh <dir>` answers one question on the
host: are the committed `decode-*` files still what
`scripts/am62p-dss-regs.py` prints for the `regdump-*` files next to them? A
board session writes a raw dump per hold and decodes it with the parser; when
the parser changes, the committed decodes go stale silently. This checker
re-runs the parser and says which files no longer match.

Self-test: `sh scripts/check-am62p-dss-regdump-decodes.test.sh`.

```
sh scripts/check-am62p-dss-regdump-decodes.sh <regdump-dir>
```

Host only: it reads text, runs `python3 -I scripts/am62p-dss-regs.py` and writes
nothing. It never opens a device, never runs a board script and prints no
address, host name or credential. Needs POSIX sh and python3 (standard library).

## Input

`<dir>` is a directory of a dated regdump page's raw files (the one of
2026-12-16, `docs/am62p-dss-regdump-2026-12-16/`, is in the git history only).
Names pair up by the part between the
prefix and `.txt` / `.json`:

| file | meaning |
|---|---|
| `regdump-<name>.txt` | one raw register dump taken during a hold |
| `decode-<name>.txt` | `python3 -I scripts/am62p-dss-regs.py --irq regdump-<name>.txt` |
| `decode-<name>.json` | `python3 -I scripts/am62p-dss-regs.py --json regdump-<name>.txt` |

Those are the flags the dated pages used (`docs/am62p-dss-regdump-2026-12-16.md`
§12). `--irq` only changes the Markdown output; the JSON document always
carries `irqstatus_raw` and `irqstatus`, so `--json` alone is enough for the
JSON decode. Other files in the directory (pictures, dmesg, commit records) are
ignored.

## Output

One status line per `regdump-*.txt`, in name order:

| line | meaning | failure? |
|---|---|---|
| `DECODE OK <name>` | every `decode-<name>.*` file equals the parser output | no |
| `DECODE STALE <name>` | at least one differs; a short diff follows, prefixed with the file name | yes |
| `DECODE SKIP <name>` | the dump is a `REGDUMP SKIP` file (no register lines), so no decode exists | no |
| `DECODE NO-DECODE <name>` | the dump has no decode file at all | no |
| `DECODE ORPHAN <name>` | a `decode-<name>.*` file has no `regdump-<name>.txt` | no |

A name counts once even when both its text and JSON decode are stale. The run
ends with `DECODES OK` (exit 0) or `DECODES STALE <n>` (exit 1, `n` = number of
stale names). Exit 2, with `DECODES ERROR ...` on stderr, for a usage error, a
directory that does not exist, a directory without any `regdump-*.txt`, a
missing `scripts/am62p-dss-regs.py` or a missing `python3`.

A dump the parser refuses (exit 2, for example a file that is not a DSS dump)
is reported `DECODE STALE` with the parser's message, because the checker
cannot confirm it.

## What is compared

- **Text** (`decode-<name>.txt`): the parser's stdout against the committed
  file, after stripping trailing whitespace on every line and trailing empty
  lines, and after dropping the two lines the capture session records around
  the output — a leading `$ <command>` echo and the trailing `exit=<n>` line.
  Everything else, including the `Source format:` and `Read route:` lines, must
  match exactly. The command echo itself is not checked against the flags.
- **JSON** (`decode-<name>.json`): loaded with `json` and compared as data, so
  key order, indentation and whitespace do not matter; a value change does.
  The diff of a stale JSON file is printed over both documents re-serialized
  with `indent=2, sort_keys=True`.
- The diff is capped at 12 lines with a `... (n more diff lines)` note.

## Not checked

The register values themselves, the page's prose, dates and tags
(`check-am62p-dss-regdump-page.sh` covers the page), and whether a dump that is
present *should* have been taken. `yinc` stays inferred in the parser output;
this checker only says whether the committed decode is that output.

## Status

Not part of `scripts/check-all.sh` on purpose: the decodes of
`docs/am62p-dss-regdump-2026-12-16/` were made with the parser as it was on
2026-12-16, and they stay valid only until a parser change is followed by a
regeneration of those files. Run it by hand after touching
`scripts/am62p-dss-regs.py`.