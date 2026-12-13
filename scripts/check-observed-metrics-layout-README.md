# check-observed-metrics-layout.sh

`sh scripts/check-observed-metrics-layout.sh [DIR]` checks the layout of the observed board-metrics pages (DIR defaults to `docs/observed`). Plain sh, grep and find.

For each `DIR/<soc>-metrics-YYYY-MM-DD.md` it requires:

- a directory `DIR/<soc>-metrics-YYYY-MM-DD/` with the same stem;
- at least 3 run logs in it (compressed logs count). Run logs are `run-<N>.log`, `run-<label>-<N>.log` and `run<N>.log`, each optionally with `.gz`. Other `*.log` files, such as `restore.log` (written by a guarded board-metrics session), `kernel-messages.log` or `run-1.check-cetrace.log`, do not count, so `restore.log` cannot make up for a missing run log. It is allowed, and the OK line then says `restore.log present`;
- a link in the page to that directory or to files in it (the text `<stem>/` appears in the page).

Legacy exception: `rk3572-ok3572-c-metrics-2026-12-13` (one run, exit 2) is still judged by the old count of all log files; the OK line says so.

A `*-metrics-*` directory with no page is also a FAIL. Output is one `OK` or `FAIL` line per page or directory. Exit 0 when nothing fails, 1 otherwise. With no pages (and no orphans) it prints `NONE` and exits 0.

It does not read log contents or page fields. The figures it guards are board-side figures outside the milestones; they say nothing about M1, M2 or M3.

Test: `sh scripts/check-observed-metrics-layout.test.sh`.
