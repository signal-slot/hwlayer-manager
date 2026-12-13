# check-observed-metrics-layout.sh

`sh scripts/check-observed-metrics-layout.sh [DIR]` checks the layout of the observed board-metrics pages (DIR defaults to `docs/observed`). Plain sh, grep and find.

For each `DIR/<soc>-metrics-YYYY-MM-DD.md` it requires:

- a directory `DIR/<soc>-metrics-YYYY-MM-DD/` with the same stem;
- at least 3 `*.log` or `*.log.gz` files in it (compressed logs count);
- a link in the page to that directory or to files in it (the text `<stem>/` appears in the page).

A `*-metrics-*` directory with no page is also a FAIL. Output is one `OK` or `FAIL` line per page or directory. Exit 0 when nothing fails, 1 otherwise. With no pages (and no orphans) it prints `NONE` and exits 0.

It does not read log contents or page fields. The figures it guards are board-side figures outside the milestones; they say nothing about M1, M2 or M3.

Test: `sh scripts/check-observed-metrics-layout.test.sh`.
