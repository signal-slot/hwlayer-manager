# check-non-milestone.sh

Checks that every board-metrics page says its figures are outside the
milestones and say nothing about M1, M2 or M3.

    sh scripts/check-non-milestone.sh [files...]

Default files: `docs/board-metrics.md` and `docs/observed/*-metrics-*.md`
(`.md` files only, not the raw-log directories).

A file passes when one paragraph (lines between blank lines, joined into one
string with whitespace squeezed, so a wrapped statement counts) mentions `M1`, `M2` and `M3` together with one of
`non-milestone`, `outside the milestones`, `say nothing about`,
`says nothing about` (wording is case-insensitive; `M1`..`M3` are matched as
whole words, case-sensitive).

Output: `ok <file>` or `missing <file>: no non-milestone statement`.
Exit 1 if any file is missing; exit 0 with `ok: no metrics pages` when the
default glob matches nothing.

Example line that passes: `These figures are non-milestone and say nothing
about M1, M2 or M3.` (may be wrapped over several lines of one paragraph; a statement split across
two paragraphs fails).

Test: `sh scripts/check-non-milestone.test.sh` (fixtures under a temp dir).
Uses POSIX sh and awk only (runs under dash). Not wired into CI.
