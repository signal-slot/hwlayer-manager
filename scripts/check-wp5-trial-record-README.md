# check-wp5-trial-record.sh

Structural check of WP5 compositor-trial records
(`docs/wp5-trial-<board>-<YYYY-MM-DD>.md`, evidence list in
`docs/wp5-compositor-trial-plan.md` §6). POSIX sh plus awk.

    sh scripts/check-wp5-trial-record.sh FILE...
    sh scripts/check-wp5-trial-record.test.sh

Each failure prints `FAIL <file>: <reason>`; a clean file prints `ok <file>`.
Exit status: 0 all clean, 1 at least one failure, 2 no argument or missing file.

## Rules

1. File name is `wp5-trial-<board>-<YYYY-MM-DD>.md` (board: lower-case letters,
   digits, `-`) and the date is a real calendar date (leap years honoured).
2. The record either says `blocked by image` or has a §4 table.
   - Blocked: it needs a heading containing `read-only look` or `observed`
     (this repository writes the read-only look as an `Observed <date>`
     section). No other rule below applies.
   - Blocked with §4 tables (the runbook's shape: Weston blocked, advice and
     kernel verdict still filled in): the read-only look is still required,
     and in every row of a table with the exact header below the
     compositor cell must start with `blocked` (e.g. `blocked by image: ...`)
     or be `n/a`, `-` or `—`; the `same?` cell likewise; the advice and
     TEST_ONLY cells must be non-empty. A real placement in the compositor
     cell fails. Not-blocked rules (3-6) are not applied.
   - Otherwise: at least one table whose header line is exactly
     `| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |`,
     with at least one row. Every row has 5 cells. Only the markdown separator
     row (dashes, colons and pipes) is skipped; a table written without one has
     its first line counted as a data row.
3. A row whose last cell says `not measured` is a failure unless a line
   containing `TEST_ONLY not run` is in the same section (between the same two
   headings, any level).
4. A `Weston <major>.<minor>` version line exists.
5. The text says `dumps agree` or `dumps differ` (case-insensitive).
6. A heading naming the units (`unit`/`units`, or `before` and `after`) starts
   a section that contains the word `SAME` (verdict of the units snapshot
   script) or an explicit diff (`---`/`+++`/`@@` lines, or a fenced `diff`).

## Limits

- Keyword and layout matching only; it does not judge whether the content is
  true or complete (scene descriptions, dumps, commands, KVM capture are not
  checked).
- Cells containing a literal `|` inside code are counted as separators.
- Not part of `check-all.sh` or CI.

## Fixtures

`scripts/check-wp5-trial-record-fixtures/` holds synthetic records (no farm
identifiers), one per rule, named `wp5-trial-<case>-2026-01-02.md`; they live
outside `docs/` so `check-doc-links` does not see them.
