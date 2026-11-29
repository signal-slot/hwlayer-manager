# check-wp5-drafts.sh

Checks that the WP5 unsent drafts (text written for the owner to send or not)
say they are unsent, carry a date, and promise no upstream acceptance.
POSIX sh plus awk; no dependencies.

    sh scripts/check-wp5-drafts.sh [file ...]
    sh scripts/check-wp5-drafts.test.sh

## Files

With no arguments: every `docs/wp5-*-draft.md` that exists, named relative to
the repository holding the script. If there is none, it prints
`ok (no drafts)` and exits 0. With arguments: exactly those files.

## Rules

1. The word `unsent` (case-insensitive) occurs in the first 15 lines.
2. A date `2026-MM-DD` occurs in the first 15 lines.
3. No line contains (case-insensitive) `will be accepted`, `will be merged`,
   `guaranteed` or `upstream has agreed`, unless the same line also has the
   word `not`, `no` or `cannot`. These are matched as whole words, so `now`,
   `know` or `notably` do not excuse a line.

Exit status: 0 clean (prints `ok`), 1 findings, 2 missing file (message on
standard error, nothing checked). Each finding is one line,
`file:line: reason`; the missing banner and missing date are reported at
line 1.

## Limits

- A keyword match, not a reading of the text: a promise worded another way
  passes, and a negation anywhere on the line excuses the phrase. It does not
  replace review of the drafts.
- The date rule accepts only years 2026, as the task specified.
- Not part of `check-all.sh` or CI.

## Result of a run on the current docs

Run 2026-11-29 on the tree at commit fe238a7 (default mode): `ok (no drafts)`,
exit 0. No `docs/wp5-*-draft.md` existed at that commit; drafts written by
parallel work after it were not checked.

## Test

`check-wp5-drafts.test.sh` writes fixtures to a `mktemp` directory under
`$TMPDIR` and covers pass (including negated phrases), a missing banner, a
banner after line 15, a missing date, three promise lines, a missing file
(exit 2), a mixed pass/fail run, and the default mode in a copied fake repo
(no drafts, and one failing draft among others).
