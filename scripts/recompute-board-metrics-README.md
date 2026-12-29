# recompute-board-metrics.sh

Rebuilds the figures of an observed board-metrics page from its raw logs, using
the trace tools unchanged. POSIX `sh` plus `python3`. These are board-side
performance figures outside the milestones; they say nothing about M1, M2 or M3.

    sh scripts/recompute-board-metrics.sh DIR [--refresh-hz HZ]

`DIR` is a raw-log directory such as `docs/observed/<soc>-metrics-<date>/`
(not searched recursively).

## What it does

1. Takes every file in `DIR` (also `*.gz`) with a `CETRACE v=1` line.
2. Per log runs `trace-to-metrics.py`, `trace-extra-metrics.py` and, when a
   refresh rate is known, `frame-interval-metrics.py --refresh-hz HZ`, each as
   `python3 -I`. HZ is `--refresh-hz` if given, else the number in the log's
   `MODE` line (width x height at HZ Hz); with neither, the frame-interval tool is not run.
3. Prints, per log, a `# log NAME` line and its RUN/METRIC lines, then
   `# summary` and the `metrics-summary.py` SUMMARY/METRIC lines.

A log a tool rejects (for example no `# date:` line) prints
`skip NAME: TOOL exit N` on stdout and is left out of the summary entirely;
the run goes on. Exit 1 when no log was usable, 2 on bad usage, 1 if
`metrics-summary.py` fails.

## Glue the script has to do (findings; the tools are not changed)

- `metrics-summary.py` starts a new run at every `RUN` line, but each tool
  prints its own. Only `trace-to-metrics.py`'s `RUN` line is kept per log;
  the other tools contribute their `METRIC` lines. Otherwise `runs=` would be
  three times the log count.
- `trace-to-metrics.py` prints `M-5.plane` with an unquoted value containing
  spaces. `metrics-summary.py` accepts it, so the script passes the line through
  unchanged. The summary shows `M-5.plane ... skipped=non-numeric`.
- `trace-extra-metrics.py` ends its `METRIC` lines with `variant=V`.
  `metrics-summary.py` accepts the suffix but takes the variant from the `RUN`
  line only; the script drops it so that the printed `METRIC` lines of all the
  tools have one form. For a variant run (`--plane-alpha`) the variant label
  therefore comes only from the `alpha=` field of the `RUN` line that
  `trace-to-metrics.py` writes, if it writes one; the script passes no
  `--variant` to `trace-extra-metrics.py`.
- The summary pools every log in `DIR`. Directories that mix run lengths or
  variants (for example a 300-frame and a 2400-frame run) give a spread that
  mixes them; check the `# log` lines.
- Metric ids repeat across tools with different meanings (`M-3.latched` and
  `X-1.latched` are both latched-frame counts); both are printed.

## Test

`sh scripts/recompute-board-metrics.test.sh` builds a synthetic directory (three
small logs, one without a date, one non-log file) and checks `runs=3`, the skip
line, the HZ-from-MODE rule, `--refresh-hz`, the unquoted `M-5.plane` line and
its `skipped=non-numeric` summary, the dropped `variant=` suffix and the exit 1
case. Synthetic data
is not a board measurement.
