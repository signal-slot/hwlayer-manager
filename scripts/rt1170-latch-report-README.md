# rt1170-latch-report.py

Reads raw console logs of
[`tests/board/rt1170_latch_probe`](../tests/board/rt1170_latch_probe/README.md)
and prints, as Markdown, the latch window `g` of the eLCDIF with what it rests
on. Python standard library only.

```sh
python3 -I scripts/rt1170-latch-report.py --date 2026-12-30 run1.log run2.log
```

`--date` is the date of the run; the log carries none.

**Portability and timing evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target.

## Input

One run per log. CR, LF and CR LF line ends are accepted. NUL bytes and ANSI
colour sequences are removed, anything before a line's `LATCH-` keyword (a log
prefix, serial noise) and unprintable bytes at its end are dropped, and other
lines are ignored. Noise inside a line that is read refuses the log.

## Output

File names are shown without their directory.

1. **Run facts:** board, panel, output, `vtotal`, core clock, underflow events,
   longest store, and whether the counts were checked against the trials.
2. **Set-up**, only for logs with `LATCH-SETUP` lines (the app prints them since
   2026-12-31): the time of each set-up `display_write`, the frame-done, VSYNC
   and underflow flags with their enables in brackets, and whether the
   frame-done flag set while its interrupt was off (`yes`, `no` or `not
   settled`). The app's README, "The set-up lines", gives the reading.
3. **Frame period:** `t_ns_median`, with minimum, maximum, `off_by_a_line` and
   `line_ns`.
4. **Write offsets**, one table per log: nominal offset, real write times, and
   the counts `next boundary` (`next`), `one later` (`later`), `never`, `mixed`
   and `disagree`.
5. **Even and odd frames:** the offsets that were `next` only some of the time,
   and those whose classes depend on the parity of the frame number, with the
   `next` trials in even and in odd frames (below).
6. **Result lines** of each pass. `none reason=...` gives no figure; the reason
   is printed.
7. **Latch window g**, one row per log.
8. **Spread of g**, only with several logs: lowest, highest and difference.
   Figures from the event and figures relative to the callback are not mixed.
9. **Window of the latch point**, one row per log: the window between the two
   result writes, and the same window widened (below).

## Even and odd frames

The app prints the `LATCH-SEQ` and `LATCH-PARITY` lines since 2027-01-01. They
show whether the latch point alternates between frames: an offset between two
alternating latch points is `next` in all frames of one parity and in none of
the other, `depends on parity` is then **yes**, and the offset lies inside the
window. The app's README ("Which frames a trial meets") lists the periods that
stay hidden.

**A log without these lines is accepted, with a warning in this section:** all
its trials may have met the same one of two alternating latch points, and `g`
can then be too short.

## The latch window

```
g = -(last_all_next_w_ns + irq_latency_ns)
```

`w_ns` is relative to the frame-done callback, which runs `irq_latency_ns` after
the hardware event, so `w_ns + irq_latency_ns` is the write's time from the
event. `g` is positive for a write before the event. With
`irq_latency_ns=unavailable`, `g = -last_all_next_w_ns`, labelled as relative to
the callback.

This agrees with the app's README ("The page's method in the code", "Left out"),
with `print_result` and `calibrate_latency` in `src/main.c`, and with
[`docs/rt1170-elcdif-latch-source.md`](../docs/rt1170-elcdif-latch-source.md)
§5.6 (which uses microseconds).

`g` is the latest write that was **seen** to be always taken. The latch point
lies between it and `first_no_next_w_ns`, which never comes from an offset with
`mixed` trials (the app's README, "An offset with mixed trials"), so the `g`
given errs on the long side, by at most that gap and the two delays below. The
limits of the app's README apply: idle core and bus, registers and not the glass.

Pass 2 decides when it ran. If it gives `none`, the log gives no `g`; the
figures of pass 1 stay in the result lines.

## The widened window

```
window:  -(first_no_next_w_ns + irq_latency_ns)  to  g
widened: -(first_no_next_w_ns + irq_latency_ns) - (poll_gap_ns_max + store_ns_max)  to  g
```

In ns before the event, negative after it. The store comes up to `store_ns_max`
after `w_ns`, and `irq_latency_ns` reads low by up to `poll_gap_ns_max`, the
longest interval between two polls of the flag. Both make a write look earlier
than it was. So the write that missed may have come later, and the near end
moves down. `g` needs no change: the last write that was taken may also have
come later, which makes the true figure smaller than the printed `g`. `g`
therefore stays the safe-side figure.

The widened window covers those two delays only; the app's README ("The widened
window") lists what it leaves out.

There is no widened window, and the reason is printed, if `irq_latency_ns` is
unavailable, or in a log from before the parity lines that has no
`poll_gap_ns_max` line (the app prints it since 2027-01-01) or no
`store_ns_max`. A newer log without one of the two lines is refused. A missing bound is never
taken as 0. Without an interrupt latency the plain window is relative to the
callback.

## Checks and exit codes

- 0: report printed. `status=ok` does not mean that a latch point was found.
- 1: a log is refused; the reason goes to stderr and nothing to stdout:
  - no `LATCH-DONE` line, or not `status=ok`, or a `LATCH-ERROR` line;
  - no header, frame period, `irq_latency_ns` or pass 1 result line;
  - a `poll_gap_ns_max` that is not above 0, or one without an `irq_latency_ns`
    figure (an older log without the line is accepted, see below);
  - some `LATCH-SETUP` lines but not all four (a log with none is accepted);
  - pass 2 missing after a pass 1 result, or present without one;
  - `LATCH-OFFSET` lines that do not match the header's `coarse=` or `fine=`;
  - a result line that does not follow from the `LATCH-OFFSET` lines;
  - with trial lines: `next`, `later`, `never`, `mixed`, `bad`, `disagree`,
    `cur_f1_b` or a write time that differs from the trials', or a lost trial;
  - some `LATCH-SEQ` and `LATCH-PARITY` lines but not all (a log with none is
    accepted), a `LATCH-SEQ` line whose numbers do not fit together, or a
    `LATCH-PARITY` line that does not follow from it, from the `LATCH-OFFSET`
    line and from the trials;
  - a malformed line that is read, or a repeated one (more than one run);
  - in a log with `LATCH-SEQ` or `LATCH-PARITY` lines (an app that prints the
    other lines too): no `core_hz` or `underflow_events` line, or an
    `irq_latency_ns` figure without a `poll_gap_ns_max` line;
  - `core_hz` more than 1 % from `sys_clock_hw_cycles_per_sec`;
  - in `LATCH-CAL frames=`: `frames` not 600, `min`, `median`, `max` out of
    order, or `off_by_a_line` above `frames`; with a `core_hz` line, also
    `line_ns` that is not `t_ns_median` / `vtotal`, or an `off_by_a_line` that
    does not go with `min` and `max`;
  - `LATCH-OFFSET` lines not in ascending offsets, classes that do not add up
    to `n`, `disagree` or `cur_f1_b` above `n`, `w_ns_min` above `w_ns_max`, or
    a write time more than 4 lines from its offset times `line_ns`;
  - a trial whose `class` does not follow from its `crc` (`bad` excepted);
  - a set-up `wait_ms` that is not 100, or a flag that differs from `ctrl1`.

What still goes unnoticed in a damaged log is listed in
[rt1170-latch-log-damage-README.md](rt1170-latch-log-damage-README.md).
- 2: usage error, or a log cannot be read.

A build with `CONFIG_LATCH_PROBE_PRINT_TRIALS=n` has no trial lines; the report
then says that the counts were not checked.

## Test

```sh
sh scripts/rt1170-latch-report.test.sh
```

The logs are generated by the test; none is a board log. Their lines are checked
against the `printk` formats in the app's `src/main.c`, so a changed format
fails the test.
