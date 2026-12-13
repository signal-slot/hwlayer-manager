# check-am62p-a53-producer-report

`sh scripts/check-am62p-a53-producer-report.sh [REPORT ...]` checks the dated
A53 producer run report `docs/am62p-r5f-a53-producer-run-report-2026-12-NN.md`
(M3-03, see `docs/m3-03-a53-producer-design.md`). With no argument it checks
every such file under `docs/` and passes when there is none.

Per report, it needs:

- the phrases `not a display result`, `not an M3 pass`, `touches no display register`;
- a line with `TORIZON UP` and a date `YYYY-MM-DD`;
- a value for each of `CONFIG_DEVMEM`, `CONFIG_STRICT_DEVMEM`,
  `CONFIG_IO_STRICT_DEVMEM` (`=y`, `=n`, or `is not set`), or the words
  `config.gz absent`;
- a `DEVMEM` verdict line and a `MAPPING` verdict line (line starts with the word);
- a latency section (a Markdown heading containing "latenc");
- every line with a figure and a unit (`us`, `µs`, `ns`, `ms`, `cycles`) also
  carries `observed 2026-`, `not measured` or `inferred`;
- no IPv4 address, no `/dev/tty*` path, no `user@host` form.

Output: `ok FILE` or one `fail FILE: reason` per finding. Exit 0 all ok, 1 any
fail (also an unreadable file), 2 for an option argument.

Test: `sh scripts/check-am62p-a53-producer-report.test.sh`. It writes synthetic
good and bad reports into its own temp dir; no fixtures are kept in the tree.
