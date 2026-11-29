# check-imx8mp-x2-docs

Checks the Armadillo-X2 (i.MX8M Plus, SoW §5.3) result documents. Bash plus
POSIX tools, no dependencies.

```
bash scripts/check-imx8mp-x2-docs.sh [--after-profile] [FILE...]
```

Without `FILE` it checks `docs/imx8mp-x2-board.md` and
`docs/imx8mp-x2-board-scenarios.md`. A default file that does not exist yet
prints `skip <file>: not written yet` and is not a failure. A `FILE` given on
the command line that does not exist is an error (exit 2), as is an unknown
flag. Findings print as `<file>:<line>: <reason>`, then exit 1; otherwise `ok`
and exit 0.

Checks, for every file:

- **(a)** each use of the word `observed` is followed by `YYYY-MM-DD` (on the
  same line, or at the start of the next line when `observed` ends a line).
  `observed/` (a directory link) and `not observed` are not tags.
- **(c)** no line states M1, M2 or M3 as met or claimed (a line with `M1`/`M2`/`M3`
  and a claim word such as `met`, `achieved`, `closes`, `counts toward`,
  unless the same line also has a negation such as `not`, `none`, `outside`,
  `never`). "§5.3 is outside M1-M3" passes.
- **(e)** no IPv4 address and no `/dev/tty*` path. Version numbers such as
  `6.12.3` are not addresses.

Only for a file whose name contains `scenarios`:

- **(b)** a row for each of A1..A6 (a table row, heading or list item starting
  with the id). The row must hold `observed YYYY-MM-DD`, or `not runnable`
  followed by a reason of at least two words.

Only for `imx8mp-x2-board.md`, with `--after-profile`:

- **(d)** the text `Not started` must be gone. Without the flag it is not
  checked, so the checker can run before the profile lands.

The milestone and row checks are line-based keyword matches, not a reading of
the text. A claim wrapped over two lines, or phrased without a claim word,
is not found. They do not replace review.

The script is not part of `scripts/check-all.sh` or CI.

## Test

```
bash scripts/check-imx8mp-x2-docs.test.sh
```

Builds good and bad fixture docs under a `mktemp` directory and asserts the
pass case, each failure case, the argument errors and the skip of the default
tree.
