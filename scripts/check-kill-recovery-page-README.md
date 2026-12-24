# check-kill-recovery-page.sh

Lints the Q7 kill-recovery pages `docs/fences/kill-recovery-<board>-YYYY-MM-DD.md`
(SIGKILL of a fence holder during a display run). It is separate from
`check-fence-board-page.sh`, which it does not change.

    sh scripts/check-kill-recovery-page.sh PAGE [PAGE...]

Output is `file:line: reason` per problem, else `ok`. Exit 0 all pages pass,
1 any page fails, 2 usage error (no page, an option, an unreadable file).

Rules, per page:

1. The name is `kill-recovery-<board>-YYYY-MM-DD.md`; the directory of the same
   stem exists beside the page and the page links it (`<stem>/`).
2. The page says `portability evidence only` and claims no milestone: a line with
   M1, M2 or M3 followed by pass/met/reached/done/verified/... fails, "not M1, M2
   or M3" passes (the same idea as `check-non-milestone.sh` and rule (a) of
   `check-fence-claims.sh`).
3. Every data row of a table that has a `Tag`, `Result`, `Results` or `Outcome`
   column carries `observed YYYY-MM-DD` (a range starts with one),
   `not measured`, `read from source` or `inferred`, or sits under a heading
   that carries one of those tags. Other tables (file lists, parameters) are
   not result tables and are not checked.
4. The page has a verdict line: a line starting `KILL-RECOVERY ` whose first
   word is `recovered`, `stuck`, `BLOCKED` or `HARNESS-CHANGE-NEEDED` (e.g.
   `KILL-RECOVERY recovered reboot=no`, `KILL-RECOVERY BLOCKED reason=...`).
   Other `KILL-RECOVERY <board> key=value ... observed DATE` lines are board
   data lines and are ignored. A page with no verdict line fails; two
   different verdicts conflict; BLOCKED and HARNESS-CHANGE-NEEDED need text
   after the verdict; `stuck` also needs a `Recovered by: <what>` line.
5. No address, host name, serial or credential: the page and the evidence
   directory go through `check-no-board-secrets.sh` (path form).

Test: `sh scripts/check-kill-recovery-page.test.sh` (found by `run-script-tests.sh`
automatically).
