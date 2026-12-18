# check-liftoff-timing-page

`scripts/check-liftoff-timing-page.sh [PAGE.md ...]` lints the dated board
timing pages `docs/liftoff-board-timing-<board>-YYYY-MM-DD.md` (boards
`nanopc-t6`, `nanopc-t6-2`, `ok3572-c`) and the Cluster AFBC page
`docs/liftoff-board-nanopc-t6-cluster-afbc-YYYY-MM-DD.md` (board `nanopc-t6`).
Host only; needs bash, grep, awk, sed. Self-test:
`bash scripts/check-liftoff-timing-page.test.sh`.

- No argument: every existing page of those two patterns. With none it prints
  `SKIP ...` and exits 0.
- Output: one `PASS <page> (<check>) ...` or `FAIL <page> (<check>) ...` line
  per page and check (a FAIL line carries the offending line number).
- Exit 0 clean, 1 any FAIL, 2 usage. Not wired into `check-all.sh`.
- Board and date come from the file name; any other name is a FAIL.

## Checks

- **a** The first `# ` heading contains the date of the file name.
- **b** Every line with a time figure (a number, optional space, then `ms`,
  `µs`, `us` or `ns` as a whole word) is covered by the tag
  `observed (<board>, <date>)` with the file's board and date. Covered means:
  the line carries the tag, or any heading above it (any level, up the
  section nesting) does, or, for a table row, the caption (nearest non-blank
  non-table line directly before or after the table) does. Code fences count
  as part of their section.
- **c** Timing pages only (not the Cluster page): some line mentions
  `governor`; within two lines of a governor line there is `before` or
  `as found`, and one with `after` or `restored`; and the page contains
  `RESTORE ok` or `not pinned` (`Not pinned` also accepted).
- **d** One line has `Weston` or `display unit` together with `active`,
  `restored` or `as found` (the end state).
- **e** Forbidden wording (case-insensitive): `faster than`, `slower than`,
  `x faster`, `times faster`, `advantage`, `outperform`; and a line with a
  time figure that names two different boards (the list: nanopc-t6-2,
  nanopc-t6, ok3572-c, rpi5, reterminal, stm32mp257f-dk, am62p, imx95;
  `nanopc-t6-2` is not also counted as `nanopc-t6`). Exact exemption rule: a
  line containing `no ` followed later on the same line by `claim`
  (e.g. "no cross-board speed claim") is not checked by (e).
- **f** `scripts/check-no-board-secrets.sh <page>` passes (IPv4, MAC, and
  what that script covers); `.ts.net` is not among its patterns, so it is
  also grepped here. If the script is absent, a built-in IPv4/MAC/.ts.net grep
  is used.
