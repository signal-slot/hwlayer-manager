# check-fence-board-page.sh

Lints dated board pages: in-fence pages `docs/fences/in-fence-<board>-YYYY-MM-DD.md`,
out-fence pages `docs/fences/out-fence-<board>-YYYY-MM-DD.md` and implicit-sync
pages `docs/fences/implicit-sync-<board>-YYYY-MM-DD.md` and release-producer
pages `docs/fences/release-producer-<board>-YYYY-MM-DD.md`. The file name
selects the rule set; the four sets are separate.

    sh scripts/check-fence-board-page.sh [PAGE...]

Default: every dated in-fence, out-fence, implicit-sync and release-producer page; none present is exit 0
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
  names a harness-controlled source (sw_sync or vgem) and no line says `not a producer`.

## Out-fence pages

Written for the board runs of `drm-harness out-fence-timing`
(`docs/fences/out-fence-request.md` section 7). A page fails when:

- it has no line `VERDICT out-fence-timing <PASS|FAIL|BLOCKED> <reason>`
  (line start); every such line (a page may hold one per series) must be
  well formed with a non-empty reason;
- it lacks the phrase `portability evidence only`;
- the file-name date does not appear as `observed <date>`;
- a line claims M1, M2 or M3 as reached (same rule as the in-fence pages; no
  `claims-ok` opt-out).

No raw-directory, fence-chain or FENCE-SOURCE rule applies.

## Implicit-sync pages

`docs/fences/implicit-sync-<board>-YYYY-MM-DD.md`. A page fails when:

- it lacks exactly one `VERDICT implicit-hold <PASS|FAIL|BLOCKED> <reason>`
  and exactly one `VERDICT implicit-override <PASS|FAIL|BLOCKED> <reason>`
  line (a malformed, duplicate or unknown `implicit-*` line also fails);
- it has no `FENCE-SOURCE` line;
- it lacks `portability evidence only`, or the `observed <date>` of the file
  name, or claims M1, M2 or M3 as reached;
- implicit-hold or implicit-override is PASS while the `FENCE-SOURCE` line
  names a harness-controlled source (sw_sync or vgem) and no line says `not a producer`.

## Release-producer pages

`docs/fences/release-producer-<board>-YYYY-MM-DD.md`, written by
`scripts/release-producer-page-skeleton.py`. A page fails when:

- it lacks exactly one line containing
  `RELEASE_PRODUCER_VERDICT <PASS|FAIL|BLOCKED> <reason>` (anywhere in the
  line, so a line inside a fenced block counts); a second such line fails.
  A prose mention with no reason after the status, such as
  `` `RELEASE_PRODUCER_VERDICT PASS`. `` in the short result, is not a
  verdict line and is not counted;
- it lacks the phrase `portability evidence only`;
- the file-name date does not appear as `observed <date>`;
- a line claims M1, M2 or M3 as reached (same rule as the other sets; no
  `claims-ok` opt-out).

`VERDICT out-fence-timing` and `fence-caps` lines that such a page carries
are not checked (a release-producer page needs no out-fence-timing verdict).
No other rule applies, so the set stays loose for new pages.

Fixtures for the self-test are under `scripts/testdata/check-fence-board-page/`
(`good/`, `bad/`).

Not wired into CI. `sh scripts/check-fence-board-page.test.sh` is the self-test.
