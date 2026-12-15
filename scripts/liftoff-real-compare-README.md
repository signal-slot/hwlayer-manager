# liftoff-real-compare.py

Compares two result files of `liftoff-crosscheck real` (format in
`tools/liftoff-crosscheck/README.md`, "Real device") frame by frame, for the
board pages that compare a new run with the board's earlier run. Python 3,
standard library only; the parsing follows `liftoff-real-table.py`. Exit 0 ok,
2 input error (unreadable, unrecognised line, missing or wrong
`done frames=<n>`).

    python3 -I scripts/liftoff-real-compare.py [--old-label L] [--new-label L] OLD_result.txt NEW_result.txt

Output (markdown): a table of the header keys of both files (versions, date,
origin); one row per frame, matched by frame index and name, with the
libliftoff verdict, placed and composed of each side, the agreement class of
each side, and `change`: `same` (verdict, placed, composed and class equal),
`changed`, `newly-compared` (libliftoff skipped or not run before, a verdict now: the case of a `liftoff-modeset on` run against a pre-fix run with `skipped:crtc-inactive`; not an error), `no-longer-compared` (the reverse), `only-old`, `only-new`; then counts per change kind. A frame whose
index or name differs between the files shows as one `only-old` and one
`only-new` row.

Timings are left out; the provenance line gives `observed (<origin>, <date>)`
for each side from the headers. Result-line and header keys the tool does not
know are ignored (new opt-in keys do not break it, and do not count as a
change); the layer:plane assignments are not compared either.

The tables carry no hardware claim. Self-test:
`scripts/liftoff-real-compare.test.sh`; the input in
`scripts/testdata/liftoff-real-compare/` is synthetic, not board data.
