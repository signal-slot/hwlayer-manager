# check-metrics-restore.sh

Checks that a board-metrics page has the evidence that the board was left as found (steps 10 and 12 of [the runbook](../docs/board-metrics-runbook.md)). POSIX sh, grep and awk.

    sh scripts/check-metrics-restore.sh docs/observed/<name>-metrics-YYYY-MM-DD.md [...]

It prints one `OK` or `FAIL` line per page with the reason. Exit 0 if no page fails, 1 if any fails, 2 without arguments. It checks only the pages given: older pages predate this evidence, so it does not sweep `docs/observed`.

**It checks recorded evidence only. It does not prove the state of a board.** It cannot tell when or how the files were written, and it does not compare `before.txt` with `after.txt` itself.

## Rules

The evidence directory is the page path without `.md`. They apply to every page, including one with a line starting `Session: not run (` (the output then says `(not-run page)`).

- `before.txt` and `after.txt` exist and are not empty (a file of blank lines counts as empty).
- `compare.txt` exists. It may be empty.
- **`OK` does not mean the two states match.** The output says `compare.txt prints no difference` only when the file holds nothing but blank lines, `compare-exit=0` and the echoed command `$ diff before.txt after.txt`. Any other content is reported as `a reader must judge it` and does not fail the page.
- `restore.log` and `runs/restore.log`, when present, fail the page if they report a failed restore (`restore-failed`, `no-state-file`, `restore FAILED`), an `is-active` line with a state other than `active`, or a unit the guard stopped with no later `restored ... active` line.
- A log without `systemctl` (`is-active`) lines, as on a board without systemd, is valid; the output says that unit state is not shown.

`variant/restore.log` of a guarded `--plane-alpha` run (step 6 of the runbook) is not read; check it by hand.

Test: `sh scripts/check-metrics-restore.test.sh`.
