# check-linux-board-results

`sh scripts/check-linux-board-results.sh [--board NAME]... FILE` checks a
dated Linux board results doc (rows A1-A6 per board). Self-test:
`sh scripts/check-linux-board-results.test.sh` (fixtures in
`scripts/testdata/linux-board-results/`).

## Inputs

- `FILE`: one Markdown results doc in the layout of
  `scripts/check-board-results-README.md` (`## Board: NAME` sections, rows
  `| Row | Verdict | Host time | Tag | Detail |`).
- `--board NAME` (repeatable): boards that must have a section. Default:
  `NanoPC-T6`, `RPi5`, `reTerminal`. Names compare case-insensitively.

## Rules

*Rule set chosen by the implementer; the owner may revisit it.*

- a. Each named board has a `## Board: NAME` section.
- b. Each board has exactly one row A1-A6, verdict `PASS`, `FAIL` or
  `BLOCKED`; BLOCKED has a reason in Detail. `SKIPPED` is rejected.
- c. Each row has an ISO 8601 host time (`YYYY-MM-DDThh:mm:ss`, then `Z`
  or an offset; the plan asks for UTC, so use `Z`).
- d. Each row's tag is `observed`, `read from source` or `inferred`, the
  vocabulary of `scripts/check-doc-tags.sh`. The date pairing is that
  checker's job; run both.
- e. A line says `portability evidence` and `never count toward M1, M2 or M3`.

Rows, times and tags are checked by `scripts/check-board-results.sh`, which
this script calls; findings are re-labelled with the board.

## Output and exit codes

One line per problem: `FILE:LINE: [board NAME] reason` (no board prefix for
the disclaimer). Exit 0 clean, 1 findings, 2 usage error (no FILE, unknown
option, unreadable file, more than one FILE).
