# trace-extra-metrics.py

Latched-to-released figures from one `m2scene` log (`CETRACE v=1`,
`docs/trace-format.md`). Python 3, standard library only. It does not repeat
commit-to-latched (`trace-to-metrics.py`), late frames
(`frame-interval-metrics.py`) or the median across runs
(`metrics-summary.py`).

    python3 -I scripts/trace-extra-metrics.py [--variant NAME] [LOG]

`LOG` is a file, or stdin if omitted. The log needs a `# date: YYYY-MM-DD`
line, as for `trace-to-metrics.py`. `--variant NAME` (for example
`plane-alpha` for a `--plane-alpha` re-run) adds `variant=NAME` to the RUN
line and every METRIC line; without it they say `variant=none`. A log whose
`RUN` line has `top_format=F` (`m2scene --top-format`) is a variant run: without
`--variant` the name is `yuv-top`, and the output `RUN` line also ends with
` top_format=F`.

## Output

    RUN date=D side=SRC tool=trace-extra-metrics variant=V
    METRIC id=X-1.latched name="latched frames" unit=frames value=N variant=V
    METRIC id=X-1.unreleased ...   latched frames with no released event
    METRIC id=X-1.count ...        latched frames paired with a released event
    METRIC id=X-1.median|p95|max   unit=ms, six decimals (only if count > 0)

## Definitions

- Pairing: `released` carries `sub=` (format section 3.4): the submission
  whose buffer left the screen. It is paired with the `latched` event of the
  same `sub=`. No pairing by order is needed. A `released` with `sub=-`
  (device loss) or with no matching latch is ignored. Submission ids are
  taken as unique in a log (`m2scene` drives one output).
- latched-to-released (b, `docs/board-metrics.md`) = for each `released`
  line with a numeric `sub`, its `t` minus the `t` (not `tev`) of the
  `latched` line with the same `sub`, so both ends come from the same sink
  clock. Every such `released` line counts, so two buffers released under one
  `sub` give two values. Unit conversion uses the `hdr` `freq_hz` (default 1e9, as
  `monotonic_ns`); for `clock=cyc32` the difference is taken modulo 2^32.
- Meaning: the release of the previous buffer is recorded when the next
  frame latches, so this figure is roughly the interval between consecutive
  latches plus the delay from the hardware event time to the moment the
  harness records `released`. It is not the buffer's time on screen from a
  clock the hardware read.
- The last latched frame of a run normally has no released event; expect
  `X-1.unreleased` of at least 1.
- p95 is nearest rank; median of an even count is the integer mean of the
  two middle values.

## Exit codes

0 ok. 2 with a stderr message: no `# date:` line (or two different dates),
no `latched` event, malformed CETRACE line, bad option, unreadable file.

## Fixtures

`scripts/testdata/trace-extra-metrics/` holds small synthetic logs written
by hand to check the arithmetic. **Fixture data is not a board measurement**
and says nothing about M1, M2 or M3. Test: `sh scripts/trace-extra-metrics.test.sh`.
