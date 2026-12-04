# check-wp0-later-pages

`sh scripts/check-wp0-later-pages.sh [ROOT]` checks the structure of the WP0
"Later" observed pages in `ROOT/docs/observed`: the dated board pages for the
three scenarios `video-ui`, `priority-hold` and `producer-crash`. POSIX `sh`,
no dependencies. POSIX `awk`. Read-only.

The default `ROOT` is the repository holding the script. A test may pass a
fixture root instead. `ROOT/docs/observed` is read case-sensitively:

- `docs/platform-capabilities.md (BCM2712 section)*.md` (Raspberry Pi 5, BCM2712 vc4)
- `docs/platform-capabilities.md (i.MX95 section)*.md` (Verdin iMX95)

It checks nothing else and touches no other file. **When no such page exists,
it prints nothing and exits 0.** It does not decide whether any scenario
worked; it only checks that a page records one.

## Required layout

*Layout chosen by the implementer; the owner may revisit it. Copy the skeleton
at the end of this file.*

1. **File name.** `<board>-wp0-later-YYYY-MM-DD.md`, lowercase, one of the two
   boards above. The date must be a real calendar date (years 1970 to 2100).
   `2026-02-30` or a name without a date is a finding.
2. **Log directory.** A directory with the same name as the file, without the
   `.md`: `bcm2712-wp0-later-2026-11-29.md` needs
   `bcm2712-wp0-later-2026-11-29/`. It must exist and must be a directory. Its
   contents are not checked (an empty directory passes; put the raw logs there).
3. **Kernel version.** The page must record a kernel version in one of two
   forms:
   - a line `Kernel: <value>` (or `Kernel version:`, or `BSP/kernel version:`;
     bold and backticks are ignored), where the value contains a digit; or
   - a table row whose first cell starts with `Kernel` or `Kernel,` or is
     `BSP/kernel version`, and whose second cell contains a digit (for
     example `| Kernel, card | 6.18.50+rpt-rpi-2712 | observed 2026-11-29 |`).
     A first cell like `kernel-log.txt` does not count.
4. **Results table.** One markdown table row per scenario, all three rows
   present, each exactly once. The row format is

   ```
   | Scenario | Verdict | Detail |
   |---|---|---|
   | video-ui | PASS | NV12 layer on an overlay plane under an ARGB UI layer, committed for real and shown |
   | priority-hold | not measured | no priority-capable client was available in this session |
   | producer-crash | BLOCKED | the external producer binary was not cross-built for this run |
   ```

   - First cell: exactly `video-ui`, `priority-hold` or `producer-crash`
     (case-insensitive; `-`/`_`/spaces are equivalent, so `Video UI` also
     works). A row whose first cell contains one of these but is not equal to
     it (for example `producer-crash-retry`) is reported as an unknown
     scenario row, so a mis-typed scenario never goes unnoticed.
   - Second cell (**verdict**): exactly `PASS`, `FAIL`, `BLOCKED` or
     `SKIPPED` (uppercase), or `not measured` (any case). Anything else is a
     finding. `BLOCKED`, `SKIPPED` and `not measured` need a non-empty third
     cell giving the reason.
   - Third cell (**Detail**): the reason for BLOCKED, SKIPPED or `not
     measured`; free text otherwise. Keep extra columns out of this table:
     the checker reads the verdict from the second cell and the reason from
     the third. A host-time or tag column makes the reason check meaningless.
5. **BCM2712 pages: disclaimer.** One line (case-insensitive) containing both
   `portability evidence` and a milestone denial (`counts toward no
   milestone`, `any milestone`, `never count toward`, `does not count
   toward`, or `M1, M2 or M3`), for example:
   `These runs are portability evidence and count toward no milestone.`
   The two parts must be on the same line.
6. **No M1 claim wording** (checked on both page families). These wordings
   are findings (case-insensitive, bold/backticks ignored):
   `M1 pass`, `M1 passed`, `M1 passes`, `M1 passing`, `M1 condition met`,
   `M1 conditions met`, `M1 conditions were met`, `M1 acceptance criteria
   met`, `M1 verdict: passed`, `conditions met for M1`, `meets the M1`,
   `met the M1`. Wording that is
   fine on an i.MX95 page: "These are WP0 scenarios beyond the M1
   conditions", "counts toward no milestone", a plain link to
   `docs/m1-imx95-report.md`. Never write the forbidden wordings, even to
   deny them: write "no M1 verdict is given on this page" instead of "not an
   M1 pass".

## Output and exit codes

One line per finding: `file:line: reason` for page-content findings, and
`file: reason` for name, log-directory, missing-row, kernel and disclaimer
findings (line `1`). Name findings print before content findings. No findings:
no output.

| Code | Meaning |
| --- | --- |
| 0 | No pages found, or every page clean |
| 1 | At least one finding |
| 2 | Usage error (more than one argument, or ROOT is not a directory) |

## Self-test

`bash scripts/check-wp0-later-pages.test.sh` (plain `sh` works too). It
builds good and bad fixture pages under a `mktemp` directory (one case root
per case), runs the checker on each, and checks the exit code and the finding
text. It never writes into the repository. All 32 cases print `ok`.

`scripts/check-all.sh` does not run this checker or its test yet (it lists
scripts explicitly, it does not discover them by glob).

## What it does not check

- That a verdict is true, or that any run happened.
- That the log directory holds real logs, or that pictures exist.
- That the file-name date is the date of the runs (it checks it is a real
  date), and it does not require a date or host time inside the page.
- Evidence tags (`observed`, `read from source`, `inferred`): use
  `scripts/check-doc-tags.sh`.
- Links inside the page: use `scripts/check-doc-links.sh`.
- That a kernel version is plausible or matches the board.

## Skeletons

BCM2712 page (`docs/platform-capabilities.md` (BCM2712 section), with a sibling
directory `bcm2712-wp0-later-2026-11-29/` holding the raw logs):

```
# BCM2712 (Raspberry Pi 5): WP0 Later scenarios

Kernel: 6.18.50+rpt-rpi-2712

These runs are portability evidence and count toward no milestone.

## Results

| Scenario | Verdict | Detail |
|---|---|---|
| video-ui | PASS | NV12 layer on an overlay plane under an ARGB UI layer, committed for real and shown |
| priority-hold | not measured | no priority-capable client was available in this session |
| producer-crash | BLOCKED | the external producer binary was not cross-built for this run |
```

i.MX95 page (`docs/platform-capabilities.md` (i.MX95 section), same rules, plus
a sibling log directory):

```
# Verdin iMX95: WP0 Later scenarios

Kernel: 6.12.42-atmark

## Results

| Scenario | Verdict | Detail |
|---|---|---|
| video-ui | PASS | NV12 layer on overlay plane 82 under an ARGB UI layer, committed for real and shown |
| priority-hold | PASS | the priority layer stayed on plane 80 while the application layers changed |
| producer-crash | not measured | the producer was not killed in this session |

These are WP0 scenarios beyond the M1 conditions; they do not change docs/m1-imx95-report.md.
```
