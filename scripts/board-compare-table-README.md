# board-compare-table.py

Prints one markdown table comparing boards, one column per input file. Python 3,
standard library only: `python3 -I scripts/board-compare-table.py FILE...`.
Exit 0 ok, 2 input error. These figures sit outside the milestones and say
nothing about M1, M2 or M3.

## Input (one file per board)

Comment lines `# date: YYYY-MM-DD`, `# board: NAME`, `# page: docs/platform-capabilities.md`
(all required; a missing or malformed one, or two different ones, is exit 2
with a message), and `METRIC` lines in the style of
`trace-to-metrics-README.md` carrying the median and spread of the repeated runs:

    METRIC id=commit_to_latched name="..." unit=ms median=16.70 spread=16.60..16.90

`median` is required; `spread` is optional and copied verbatim. Accepted ids:
`commit_to_latched` (or `M-2a.median`), `latched_to_released`, `late_frames`
(or `M-3.late`), `dropped` (`M-3.dropped`), `timeouts` (`M-3.timeouts`), `cpu`,
`rss`. Other ids, including any `bandwidth` or `power`, are ignored. On any line,
`variant=plane-alpha`, `variant=yuv-top` or a `top_format=F` token (as on the
`RUN` line of `m2scene --top-format`, or inside a `metrics-summary.py` label such
as `variant=top_format=NV12`) marks the board as a variant run. A YUV-top run is
not like-for-like with the RGB boards.
This input line format (`median=`/`spread=`) is this script's own choice; the
README of the summarising script, not this one, defines how it is produced.

## Output

Rows: commit_to_latched, latched_to_released, late_frames, dropped, timeouts,
cpu, rss, bandwidth, power. Cells: `median unit (spread) [observed DATE]` with
that board's date (the tag form `scripts/check-doc-tags.sh` accepts), or
`not measured`; bandwidth and power are always `not available`. A variant
board's header ends in `(variant)`. A list of cited pages follows the table.
No number is computed or filled in.

## Test

`sh scripts/board-compare-table.test.sh`. The data in
`scripts/testdata/board-compare-table/` is **synthetic** (invented numbers and
dates, labelled in each file), not a measurement of any board.
