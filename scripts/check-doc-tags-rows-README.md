# check-doc-tags-rows.sh

Opt-in per-row evidence tag check for one markdown section.

```
scripts/check-doc-tags-rows.sh FILE 'SECTION HEADING'
```

The section starts at the ATX heading whose text equals `SECTION HEADING`
and runs to the next heading of the same or a higher level; nested
subsections are included. Every table row in it (header and separator rows
skipped) must contain one of the tags `observed`, `read from source` or
`inferred` (case-insensitive, the same vocabulary as `check-doc-tags.sh`).

Output: `UNTAGGED <line>: <row text>` per failing row, then
`rows checked: N, untagged: M`. Exit 0 if M is 0, 1 if M > 0, 2 if the file
or the section is missing.

## Why it exists

`scripts/check-doc-tags.sh` passes a whole file as soon as one tag appears
in it, so a single untagged claim can hide in a tagged file. This script
checks each row of one chosen section. It is not wired into CI or into any
other script.

Test: `bash scripts/check-doc-tags-rows.test.sh` (fixtures in `$TMPDIR`).

## Results

- 2026-11-29: on the current tip, `docs/platform-capabilities.md`, section
  `STM32MP257 (LTDC)`: rows checked: 71, untagged: 14.
