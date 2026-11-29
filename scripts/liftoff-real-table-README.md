# liftoff-real-table.py

Turns result files of `liftoff-crosscheck real` (format in
`tools/liftoff-crosscheck/README.md`, "Real device") into markdown for the
board reports. Python 3, standard library only. Exit 0 ok, 2 input error
(unreadable, unrecognised line, missing or wrong `done frames=<n>`).

    python3 -I scripts/liftoff-real-table.py [--board LABEL] result.txt [more.txt]

Output per file: the header keys as a versions table; one table per frame
(advise, engine plan, engine validate, libliftoff: verdict, placed, layer:plane
assignment, composed layers, refusals, median, p99) with the agreement class;
a summary count per class. Times read `<value> observed (<board>, <date>)`,
the date from the header's `date`, the board from `--board` (default: the
header's `origin`). A time the file does not have prints `not measured`. The
static `plan` has no time. For libliftoff only the driver's own single
`test_ns`/`apply_ns` samples exist; they are shown as such (no median or p99).

The tables carry no hardware claim; the header's `claim` line is repeated.
Self-test: `scripts/liftoff-real-table.test.sh`; the input in
`scripts/testdata/liftoff-real-table/` is synthetic, not board data.
