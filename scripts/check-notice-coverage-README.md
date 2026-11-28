# check-notice-coverage.sh

Checks that `NOTICE` names every third-party component listed in
`docs/third-party-licences.md` (SoW §8 WP5, WP5-05). Report-only; it edits
nothing. POSIX sh plus awk; no dependencies.

    sh scripts/check-notice-coverage.sh [licences-doc] [notice-file]
    sh scripts/check-notice-coverage.test.sh

Defaults: `docs/third-party-licences.md` and `NOTICE`.

## Extraction rule

Only inside `## 2.` and `## 3.` sections of the doc (section 1 describes this
repository, not third parties):

1. Each `###` heading: drop the number and any trailing ` (...)`, split on
   ` and `. `### 3.1 drm-lease-manager and libdlmclient (M1 tooling)` gives
   `drm-lease-manager` and `libdlmclient`.
2. Each row of a table whose header's first cell is `Crate` or `Component`:
   the first cell, backticks and a trailing ` (...)` removed. Duplicates
   (two versions of one crate) count once. Tables headed `Field` or `Item`
   are not component lists and are skipped.

A name is covered when it appears in `NOTICE` as a case-insensitive fixed
string (substring match, so `drm` is also covered by `libdrm`; this rule is
loose by design).

## Output and exit status

`missing in NOTICE: <name>` per gap, in document order. 0 all covered, 1
findings, 2 a missing input file (message on stderr).

Limit: the rule depends on the doc's layout; a table with another
first-column header is not picked up.
