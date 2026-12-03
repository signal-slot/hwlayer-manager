# am62p-trace-extract

Turns a raw remoteproc `trace0` dump of the AM62P R5F board test
(`tests/board/am62p_r5f`) into the run's own console lines. The trace buffer is
a fixed-size ring, so a dump can start mid-line, hold NUL padding, and hold an
older run's lines after a wrap. Python 3, standard library only. It does not
touch a board: read the dump over ssh first (see
`docs/board-test-am62p-r5f.md` and `docs/am62p-r5f-remoteproc-source.md`).

```
python3 scripts/am62p-trace-extract.py [DUMP|-] > console.txt
python3 scripts/am62p-scenes.py summary console.txt
```

With no argument, or `-`, it reads stdin.

## What it does

1. Drops NUL bytes, then drops lines that are not valid UTF-8 and empty lines.
   A first line cut in the middle stays; it is not part of a run and falls away
   in step 2.
2. Finds the start of the last run: the last `BEGIN hwlayer-manager board test
   am62p_r5f` line (`scenes.c`, `scenes_run()`). If no banner is left (the
   ring overwrote it), the last `SCENE 1 <name>:` line.
3. Takes the lines from there to the first `RESULT PASS|FAIL` line after it.
   Lines after that `RESULT` (an older run's wrapped tail) are dropped. Lines
   in between that are not `SCENE` or `RESULT` lines are kept in order.
4. Checks that `RESULT` is present and that a `SCENE n <name>: status ...`
   line exists for each of 1..8 (the `SCENE ... commits changed while held`
   line does not count).

The newest run decides: if a later run has started and has no `RESULT`, the
output is "incomplete", not the earlier complete run. This avoids reporting
stale results. Lines before the banner (`board test: output enable ...`) are
not part of the run and are not printed.

## Exit status

| Status | Meaning |
| --- | --- |
| 0 | a complete run was found and printed |
| 1 | no run, the last run is incomplete (`no RESULT line`, `missing SCENE 7`), or a stale run is refused (`WARNING: stale run refused`); reason on stderr, nothing on stdout |
| 2 | usage error, or the file cannot be read |

Exit 0 only says the run is complete. `RESULT FAIL` still exits 0; the verdict
is for `am62p-scenes.py summary`, which exits 1 on a failed scene.

## Warnings

Every `WARNING:` line goes to stderr. Unless noted, stdout and the exit status
are unchanged (a complete run still exits 0).

| WARNING text starts with | Meaning | Exit |
| --- | --- | --- |
| `N NUL run(s) inside a line were deleted` | NUL bytes in the middle of a line were removed and the text around them joined | unchanged |
| `banner glued to preceding text, which is dropped` | a banner follows a fragment on one line (lost newline); the fragment is dropped | unchanged |
| `N line(s) after the first RESULT dropped` | lines follow the run's first `RESULT` and are not printed | unchanged |
| `stale run refused` | after the `RESULT` of the last banner's run, `SCENE` lines follow that do not restart at 1 or that go backwards, and the dump's first line is not cut mid-line (a cut first line marks a ring wrap whose older tail follows the newest run, which is only dropped): an older run with its banner is mixed with a newer run whose banner was lost to the wrap | 1, no stdout |

The `incomplete run: ...` and `no run found: ...` messages are not
`WARNING` lines; they come with exit 1. A trailing `SCENE 1 ... RESULT` after
the first `RESULT` still only gives the "lines dropped" warning. Test:
`sh scripts/am62p-trace-extract-partial.test.sh` (case B2).

## Test

`sh scripts/am62p-trace-extract.test.sh` runs it on the synthetic fixtures in
`scripts/testdata/am62p-trace/` (clean, wrapped, NUL padding, two runs,
incomplete) and checks that `am62p-scenes.py summary` accepts the output. The
fixtures are not board output; `generate.py` there rebuilds them.

## Limits

A wrap that cuts the newest run's banner and its `SCENE 1` line makes it
incomplete (`missing SCENE 1`). An older run's banner that survives before a
banner-less newer run is refused (see Warnings), not repaired. Neither
happens with one run per boot, the case the board session uses.
