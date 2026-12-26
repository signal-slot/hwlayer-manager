# check-session-e-page.sh

Checks one dated STM32MP257F-DK board page of session E or of A1-A6:

- `docs/stm32mp257-ltdc-session-e-q01-q02-YYYY-MM-DD.md` (cases Q-01, Q-02)
- `docs/stm32mp257-ltdc-session-e-q03-q05-YYYY-MM-DD.md` (cases Q-03, Q-04, Q-05)
- `docs/stm32mp257-board-scenarios-YYYY-MM-DD.md` (cases A1-A6)

Usage: `sh scripts/check-session-e-page.sh PAGE`. It prints one
`file:line: reason` line per finding (line 0 = whole page), then `PAGE OK`
(exit 0) or `PAGE FAIL` (exit 1). Exit 2 is a usage error. Needs POSIX sh and
python3 (standard library only). The page's file name selects the expected
cases; the artefact directory is the page path without `.md`.

## What a page must contain

- A line with the word `commit` and a 7-40 digit hex hash.
- Lines containing `host UTC` that together carry at least two `HH:MMZ` times.
- One heading per case, its text starting with the case id (`## Q-01 ...`,
  `## A5 ...`). Under it, up to the next heading of the same or a higher level:
  - a link `](path.jpg|.jpeg|.png)` to a still that exists inside the artefact
    directory;
  - a line with `camera-check` and `VERDICT: PASS` or `VERDICT: FAIL`;
  - an `observed YYYY-MM-DD` tag.
- Q-04 section: a `COLOR_ENCODING <value>` and a `COLOR_RANGE <value>` on lines
  (a name alone, with no value after it, does not count).
- A5 section (scenarios page): one line with `dmesg` and `before` and one with
  `dmesg` and `after`, each linking a file that exists in the artefact directory.
- An `End state` heading whose section has a line with `weston` and `active`
  (not `inactive` or `not active`).

Every linked still must pass `scripts/strip-photo-meta.py --check`, and the page
must pass `scripts/check-no-board-secrets.sh PAGE`; their lines are reported as
findings. The script never edits anything. Test:
`sh scripts/check-session-e-page.test.sh`; fixtures in
`scripts/testdata/check-session-e-page/` (the test builds the stills).
