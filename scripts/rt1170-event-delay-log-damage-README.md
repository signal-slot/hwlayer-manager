# rt1170-event-delay-log-damage.test.sh

A serial console can lose, double, reorder or cut lines and characters. This test
damages complete logs of
[`rt1170_event_delay`](../tests/board/rt1170_event_delay/README.md), one damage
per copy, and checks that
[`rt1170-event-delay-report.py`](rt1170-event-delay-report-README.md) either
refuses the copy or prints exactly what it prints for the whole log.

```sh
sh scripts/rt1170-event-delay-log-damage.test.sh          # a few seconds on 8 cores
sh scripts/rt1170-event-delay-log-damage.test.sh --list   # also each copy within a limit
```

Python standard library only. The reader's `parse`, `check` and `report` run in
memory; its command line is covered by its own test.

**No input is a board's log.** Nothing here says anything about hardware.

## Input

| Form | What it is |
|---|---|
| `plain` | **synthetic**, written through the `printk` formats of the app's `src/main.c`: nothing late, no event inside the poll, no underflow |
| `events` | **synthetic**: 2 late latches per case, 5 events inside the poll, a `display_blanking_off` line |
| `underflow` | **synthetic**: 12 late latches, 12 events inside the poll and 12 underflows, so counts of two digits |
| `qemu` | the newest [`qemu-run-late-inside-*.txt`](../tests/board/mps2_an500_event_delay/) of the emulated app. Its report has counts only, no figures |

## Damage

For every line that the reader takes for one of the app's:

- removed; doubled; swapped with the next line; joined with the next line;
- cut after each of its characters, with the line end kept, and with it lost
  (the next line follows on the same one);
- each character lost;
- each character changed: a digit to each other digit; any other character to
  `?`, and a letter also to the next one of the alphabet.

Not tried: two damages in one log, inserted characters.

## Known limits

The list is `LIMITS` in `rt1170-event-delay-log-damage.py`. All of these are
accepted with a changed report. A limit that no damaged log reaches fails the
run. A `late` or `inside_poll` that a lost or changed character turns into 0 is a
failure, not a limit.

| Line | Damage | Why it cannot be noticed |
|---|---|---|
| `EVENT-DELAY v1` | a character of `board` lost or changed | a name; nothing repeats it. If it no longer names an RT1170 the report prints no figure, but the wrong name |
| `EVENT-DELAY v1` | a digit of `output` changed, such as 720 to 721 | the overlay is half the output, rounded down, so it also fits the odd neighbour of an even width or height |
| `CLOCK m7_root_hz` | `lcdif_root_hz` lost a character, had one changed or was cut short | no other line holds the LCDIF clock |
| `display_blanking_off` | the line removed, or its first word damaged so that the reader no longer knows the line (a cut inside it too) | the app prints it only when the call failed, so its absence is a normal log |
| `display_blanking_off` | a digit or the sign of the return code wrong, or the code cut short | nothing repeats it |
| `EVENT-DELAY-RUN` | `late` wrong but not 0 | other lines only show whether any latch was late |
| `EVENT-DELAY-RUN` | `empty_wakes` wrong | wake-ups with nothing to report depend on the semaphore and the timer; no line counts them again |
| `EVENT-DELAY-RUN` | `inside_poll` wrong but not 0 | `handler_to_thread` only shows whether it is 0, and on which side of half the frames |
| `EVENT-DELAY-RUN` | `underflows` wrong, including 0 for a count and a count for 0 | no other line counts underflows. With a count that is not 0, `late` is not checked against the spans |

Damage to `rounds`, to the `DWT` line's `lsr` and `read_overhead_cycles`, to the
stack values and small changes of an uptime can pass too, but the report prints
none of them, so no report changes.
