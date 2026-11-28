# m2-compare-traces.py

Prints one Markdown table comparing a Linux trace log and an i.MX95 M7 trace
log, both in the `CETRACE v=1` format of `docs/trace-format.md`. Python 3,
standard library only.

    python3 -I scripts/m2-compare-traces.py LINUX_TRACE M7_TRACE

Exit 0 ok, 1 an unparsable trace (message on stderr), 2 usage error.

The parsing is `scripts/trace-to-metrics.py`'s, loaded by file path, so the
input rules are the same: each log needs the `# date: YYYY-MM-DD` comment
and one `ev=hdr` line. Time conversion (`t0`, `freq_hz`, `cyc32` unwrap, and
`tev` for latch time when present) is the same too.

## Table

One row per metric, one column per trace; a metric that cannot be derived
from a trace prints `not measured`. Times are in ms.

| Row | Derivation |
|---|---|
| frame count (latched) | distinct `(out, sub)` with a `latched` line |
| commit-to-latch min / median / p99 / max | `commit result=ok` line time `t` to the latch time of the same `(out, sub)`; p99 is nearest-rank |
| latch interval min / median / p99 / max | differences of consecutive latch times per output, pooled; needs two latches |
| missed latches | `commit result=ok` entries with no `latched` line (dropped or still pending) |

The table header says the values come from the given files and carry no
hardware claim. Whether a log is a real measurement depends on how it was
produced (its `# date:` and not-a-hardware-result comments); the script
does not judge that. Linux and Zephyr clocks have no common origin, so only
intervals inside one log are compared.

## Test

`sh scripts/m2-compare-traces.test.sh`. The fixtures in
`scripts/testdata/m2-compare-traces/` are **synthetic**: invented numbers,
labelled so in their first line, not measurements. They cover a normal pair,
a trace without latches, a malformed line, an unreadable file and usage.
