# trial-table-fill

Fills the last column ("kernel accepts advice (TEST_ONLY)?") of the table that
`trial_advise` prints (`docs/wp5-trial-advise.md`), from the kernel verdicts a
trial record transcribes. Python 3 stdlib only. It never reads harness logs and
writes no date: the record carries the date.

```
python3 -I scripts/trial-table-fill.py TABLE VERDICTS > filled-table
```

`TABLE` is `trial_advise` stdout for one scene (every row must still say
`not measured`). `VERDICTS` is the record's own transcription of the harness
output, one line per scene (`#` starts a comment):

```
scene <name> accepted
scene <name> refused errno=<NAME or number> [plane=<id> ...]
```

One verdict is one atomic TEST_ONLY commit of the whole advised assignment, so
it applies to every view the advice places on a plane. `plane=` lists the planes
the refusal names (as the record transcribes it); it may repeat.

## Last column per row

| advise cell | accepted | refused |
|---|---|---|
| `plane N ...` | `yes (observed)` | `no, errno=X (observed)`, plus `, plane named in refusal` when `plane=N` is listed |
| `compose ...` | `n/a (composed)` | `n/a (composed)` |
| `hidden` | `n/a` | `n/a` |

A scene with no line in `VERDICTS` keeps `not measured` on every row (stdout
equals the input).

## Exit status

- 0 ok.
- 1 scene name mismatch: `VERDICTS` has exactly one scene and it is not the
  table's `scene:` name. (A file with several scenes that lacks the table's is
  the "missing scene" case: table unchanged, exit 0.)
- 2 unreadable file, malformed verdict line, duplicate scene, table without
  rows, or a row that is already filled.

Test: `sh scripts/trial-table-fill.test.sh`; fixtures in
`scripts/trial-table-fill-fixtures/` (the table is the example output of
`docs/wp5-trial-advise.md`, verbatim).
