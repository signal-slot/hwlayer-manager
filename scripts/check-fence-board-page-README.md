# check-fence-board-page.sh

Lints dated board pages: in-fence pages `docs/fences/in-fence-<board>-YYYY-MM-DD.md`
and out-fence pages `docs/fences/out-fence-<board>-YYYY-MM-DD.md`. The file
name selects the rule set; the two sets are separate.

    sh scripts/check-fence-board-page.sh [PAGE...]

Default: every `docs/fences/in-fence-*-YYYY-MM-DD.md` and
`docs/fences/out-fence-*-YYYY-MM-DD.md`; none present is exit 0
with a note. Prints `file:line: reason` per problem, `ok` otherwise.
Exit 0 ok, 1 a page failed, 2 usage error or unreadable file.

## In-fence pages

A page fails when:

- it lacks exactly one `VERDICT fence-<s> <PASS|FAIL|BLOCKED> <reason>` line
  (line start) for each s in hold, signal, error, badfd, timeout; a malformed
  or duplicate line also fails;
- it has no `FENCE-SOURCE` line;
- it lacks the phrase `portability evidence only`;
- the file-name date does not appear as `observed <date>`;
- a line claims M1, M2 or M3 as reached (same rule as
  `check-fence-claims.sh` rule (a); the `claims-ok` opt-out is not honoured);
- a PASS on fence-hold or fence-signal appears while the `FENCE-SOURCE` line
  names sw_sync and no line says `not a producer`.

## Out-fence pages

Written for the first board runs of `drm-harness out-fence-timing`
(`docs/fences/out-fence-request.md` section 7). A page fails when:

- it lacks exactly one line `VERDICT out-fence-timing <PASS|FAIL|BLOCKED>
  <reason>` (the line the harness prints; line start, non-empty reason); a
  malformed or duplicate line also fails;
- it lacks exactly one `VERDICT fence-chain <PASS|FAIL|BLOCKED> <reason>`
  line (written by the page author from the run of the composition-drm
  example `fence_chain`);
- it lacks the phrase `portability evidence only`;
- the file-name date does not appear as `observed <date>`;
- a line claims M1, M2 or M3 as reached (same rule as the in-fence pages; no
  `claims-ok` opt-out);
- it does not link its raw output directory `out-fence-<board>-<date>/` (the
  page's own stem plus a slash, as a markdown link target or in backticks), or
  that directory is missing next to the page, or lacks `fence-caps.txt` or
  `out-fence-timing.txt`.

The FENCE-SOURCE, five `fence-*` verdict and sw_sync rules do not apply.

Not wired into CI. `sh scripts/check-fence-board-page.test.sh` is the self-test.
