# frame-interval-metrics.py

Counts late frames from the intervals between consecutive `latched` events of
one `m2scene` log (`CETRACE v=1`, `docs/trace-format.md`). Python 3, standard
library only. Exit 0 ok, 2 input error. These figures are board-side
performance figures outside the milestones; they say nothing about M1, M2 or M3.

    python3 -I scripts/frame-interval-metrics.py --refresh-hz 60 [--late-factor 1.5] [LOG]

`LOG` is a file, or stdin when omitted. `--refresh-hz` is required (take it
from the connector mode); `--late-factor` defaults to 1.5.

For a log whose `RUN` line has `top_format=F` (`m2scene --top-format`, a
variant run), the output `RUN` line ends with ` top_format=F`, so that
`metrics-summary.py` does not group it with scene runs.

## Input

Only `latched` lines are used; the time is `tev` when present, else `t`,
converted to ms with `hdr` `freq_hz` (1e9 when absent, the Linux
`monotonic_ns` clock). Intervals are taken per `out` and pooled. The log needs
a `# date: YYYY-MM-DD` comment line, as for `trace-to-metrics.py`; the script
never invents a date.

Exit 2 with a message on stderr: no `# date:` line (or two different ones),
fewer than two `latched` events on any one output (so no interval), `latched`
times going backwards, a missing, non-positive or malformed `--refresh-hz`,
an unreadable file.

## Output

A `RUN date=... tool=frame-interval-metrics refresh_hz=... late_factor=...`
line, then `METRIC` lines in the style of `trace-to-metrics.py`:

| id | Meaning |
|---|---|
| `FI-1.median`, `.p95`, `.max` | interval statistics in ms (p95 is nearest-rank) |
| `FI-2.late` | number of intervals longer than `late-factor` x refresh period |
| `FI-2.intervals` | total number of intervals |

## Late frame

A late frame is an interval `latched[i+1] - latched[i]` strictly greater than
`late-factor / refresh-hz` seconds (default 1.5 refresh periods, so 25 ms at
60 Hz). A frame latched exactly on the limit is not late. A dropped frame
that never produces a `latched` line shows up as a long interval, not as a
separate count; dropped and timeouts come from the `RESULT` line.

## Synthetic data

`frame-interval-metrics.test.sh` (`sh scripts/frame-interval-metrics.test.sh`)
builds small synthetic logs. They are test data, not a board measurement, and
no figure from them may be quoted as one.
