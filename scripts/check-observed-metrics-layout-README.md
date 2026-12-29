# check-observed-metrics-layout.sh

`sh scripts/check-observed-metrics-layout.sh [DIR]` checks the layout of the observed board-metrics pages (DIR defaults to `docs/observed`). Plain sh, grep and find.

For each `DIR/<soc>-metrics-YYYY-MM-DD.md` without the not-run marker (below) it requires:

- a directory `DIR/<soc>-metrics-YYYY-MM-DD/` with the same stem. A page dated 2026-12-21 or earlier without it is OK and the two rules below do not apply: the raw-log directories of those pages were removed from the repository on 2026-12-21, and commit `3ec4792b` holds them;
- at least 3 run logs in it (compressed logs count). Run logs are `run-<N>.log`, `run-<label>-<N>.log` and `run<N>.log`, each optionally with `.gz`. Other `*.log` files, such as `restore.log` (written by a guarded board-metrics session), `kernel-messages.log` or `run-1.check-cetrace.log`, do not count, so `restore.log` cannot make up for a missing run log. It is allowed, and the OK line then says `restore.log present`;
- a link in the page to that directory or to files in it (the text `<stem>/` appears in the page).

## A session that was not run

A board session that never started (for example because another program was using the board) has no run log. Its page says so with a line that starts with exactly `Session: not run (`, followed by a reason and `)`:

    Session: not run (board in use by another program)

A not-run page is not a measurement. For such a page the script prints `NOT-RUN <page>: <reason>` instead of `OK` and does not count it as a failure, provided that:

- the directory `DIR/<stem>/` exists and the page links to it, as above (whatever the page date);
- the directory holds at least one non-empty file, the evidence for the reason;
- the directory holds no run log (by the naming rule above).

A marker with an empty reason, with run logs present or without evidence is a `FAIL`. Pages without the marker follow the rules above unchanged.

## Other checks and output

A `*-metrics-*` directory with no page is also a FAIL. Output is one `OK`, `NOT-RUN` or `FAIL` line per page or directory. Exit 0 when nothing fails, 1 otherwise. With no pages (and no orphans) it prints `NONE` and exits 0.

It does not read log contents, and reads no page field other than the not-run marker line. The figures it guards are board-side figures outside the milestones; they say nothing about M1, M2 or M3.

Test: `sh scripts/check-observed-metrics-layout.test.sh`.
