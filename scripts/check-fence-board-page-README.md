# check-fence-board-page.sh

Lints dated in-fence board pages `docs/fences/in-fence-<board>-YYYY-MM-DD.md`.

    sh scripts/check-fence-board-page.sh [PAGE...]

Default: every `docs/fences/in-fence-*-YYYY-MM-DD.md`; none present is exit 0
with a note. Prints `file:line: reason` per problem, `ok` otherwise.
Exit 0 ok, 1 a page failed, 2 usage error or unreadable file.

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

Not wired into CI. `sh scripts/check-fence-board-page.test.sh` is the self-test.
