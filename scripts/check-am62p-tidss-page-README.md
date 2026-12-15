# check-am62p-tidss-page

`scripts/check-am62p-tidss-page.sh <topic> <page.md>` checks one finished
AM62P tidss session page on the host (no device is opened). `topic` is
`extreme-scaling`, `overlay-only` or `rebind`. A session runs it before it
hands back.

Output: one `PAGE-CHECK OK <topic>` line, or one `PAGE-CHECK FAIL <reason>`
line per broken rule with exit 1. Exit 2 on a usage error (wrong argument
count, unknown topic). Needs POSIX sh, grep, sed, find and the sibling
`check-no-board-secrets.sh`.

Rules:

- (a) The file name is `am62p-tidss-<topic>-YYYY-MM-DD.md` and the directory
  with the same name minus `.md` exists next to it (the raw directory).
- (b) A heading (`#` line) contains `draft`, any case: the draft rows for
  platform-capabilities, the AM62P matrix and open-issues.
- (c) The page contains `TORIZON UP`.
- (d) `check-no-board-secrets.sh` is clean on the page and on every non-empty
  text file under the raw directory (binary files such as photos are skipped).
- (e) Topic markers:
  - `extreme-scaling`: for each of 16x, 40x and 64x a line naming the factor
    with `VERDICT: PASS|FAIL` or `not measured`; a `SYNC_LOST` or `underflow`
    line; a `regdump` / `REGDUMP` line.
  - `overlay-only`: `TEST_ONLY ok` or `TEST_ONLY E<NAME>`; a `VERDICT` line;
    `Primary plane required`; at least one `.jpg` in the raw directory.
  - `rebind`: `re-bind recovers` or `rebind recovers` (any case).
- (f) No line matches the word `M3` unless it also says `no M3 claim`.

Limits: the checks are textual. They do not verify that a figure carries its
tag (observed / read from source / inferred / not measured), that a verdict is
true, or that Torizon really was up. The `M3` rule works per line, not per
sentence. Raw file names with spaces are not supported.

Test: `sh scripts/check-am62p-tidss-page.test.sh` builds fixture pages under
`$TMPDIR` (a passing page per topic and one failing page per rule) and prints
`ok:` per case, `all ok` and exit 0 on success.
