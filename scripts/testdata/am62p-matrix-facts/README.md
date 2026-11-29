# am62p-matrix-facts fixtures

SYNTHETIC. Made up to look like an M3 session directory; no board was
involved and none of the numbers is a measurement. They exist only to test
`scripts/am62p-matrix-facts.py`.

- full/: trace.txt (console), verdicts/scene1..8.txt (camera-check outputs),
  board-info.md (placeholder values).
- partial/: only a console with scenes 1 and 2 and no RESULT line.
- ext/: a console plus facts-extra.txt with an ambiguous label.
- The IPv4 case is built by the test at run time, not stored here.
