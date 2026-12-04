# modetest-planes-parse

Host helper. Parses `modetest -p` plane dumps (Python standard library only)
into a plane, format and property table. Read-only: it only reads text files.

```
scripts/modetest-planes-parse.py DUMP                    # JSON summary
scripts/modetest-planes-parse.py --full DUMP             # JSON, every property
scripts/modetest-planes-parse.py --format markdown DUMP  # markdown table
scripts/modetest-planes-parse.py --diff A B              # compare two dumps
```

`DUMP` is a file, or `-` for stdin.

## What it reads

Per plane: id, `possible_crtcs` mask, current crtc and fb, the `formats:`
list, and every property with its flags, values, enums and current value.
The summary keeps `type`, `zpos`, `alpha`, `rotation`, `COLOR_ENCODING`,
`COLOR_RANGE` and `IN_FORMATS` (the decoded `format: modifier` lines). Other
property names are listed under `other_props`.

## Exit status

- 0: parsed; with `--diff`, no differences.
- 1: `--diff` found differences (one line per difference).
- 2: unreadable file or no planes found.

## Test

`scripts/modetest-planes-parse.test.sh` runs the parser on a hand-written
fixture shaped like the STM32MP257 LTDC dump (planes 34, 42 and 49, from
`docs/platform-capabilities.md` (STM32MP257 section); no addresses). Exit 0 means pass.

## Limits

- The fixture is written by hand from the recorded topology, not captured
  from a board. Tag any claim built on it as inferred, not observed.
- Raw blob hex lines are ignored; only the decoded `IN_FORMATS` lines are used.
- Other libdrm versions may print `modetest -p` differently; unknown lines
  are skipped, not rejected.
