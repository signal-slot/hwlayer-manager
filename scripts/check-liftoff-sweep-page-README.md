# check-liftoff-sweep-page

`scripts/check-liftoff-sweep-page.sh [PAGE.md ...]` checks the dated board
sweep pages `docs/liftoff-board-sweep-<board>-YYYY-MM-DD.md` (generated sweep
frames submitted TEST_ONLY to a board). Host only; needs bash, grep, awk, sed.
Self-test: `bash scripts/check-liftoff-sweep-page.test.sh`.

- No argument: every `docs/liftoff-board-sweep-*-????-??-??.md` except
  `*-comparison-*`. With none present it prints that and exits 0.
- Exit 0 clean, 1 findings (`file:line: message`), 2 usage.
- Not wired into `check-all.sh` (a later item does that).

## Rules

1. File name `liftoff-board-sweep-<board>-YYYY-MM-DD.md` with a valid date.
2. A heading containing `class` with a markdown table (header and separator row) under it.
3. A heading containing `refus` whose section covers the Rust planners (`real`), libliftoff and the planners' *final request*.
4. A link to an existing 35-frame page of the same board: target named `liftoff-board-*.md` or `liftoff-*real*.md`, containing the board name, resolving relative to the page (sweep pages do not count).
5. The sibling raw directory (`<page name without .md>/`) exists, or the page carries the note, under its title, that its raw files were removed from the repository (`> Note, YYYY-MM-DD: the raw logs, captures and pictures ... were removed from the repository`; the raw directories of the pages up to 2026-12-21 were removed then and stay in the git history).
6. A `restore: ok` line, or a `restore: <explanation>` line (three words or more), in the page or in a file of the raw directory (when it exists).
7. Claim tags: `observed (... YYYY-MM-DD ...)` and/or `read from source`; any `observed (` without a date is a finding.
8. No M1/M2/M3 claim: a paragraph naming M1, M2 or M3 must carry a non-milestone statement (wording rule of `check-non-milestone.sh`, plus "no milestone is claimed").
9. `scripts/liftoff-report-lint.sh` passes (its messages are passed through; it also requires the phrase "portability evidence" and an ISO date in the first heading).

Fixtures: `testdata/check-liftoff-sweep-page/{good,bad-m-claim,bad-no-link}/docs/`; the test builds the other bad cases from `good` by editing a copy.
