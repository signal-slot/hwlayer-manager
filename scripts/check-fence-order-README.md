# check-fence-order.sh

Checks the order **signal → latched → presented → released** in an in-fence
board log (`docs/fences/imx95-board-check-design.md` §8 item 5, scenario F2).
POSIX `sh` and `awk`, modelled on `scripts/check-trace-log.sh`.

    sh scripts/check-fence-order.sh LOG [TRACE]

`LOG` holds the `FENCE-SIGNAL` lines. `CETRACE` lines are read from `TRACE`
when given, otherwise from `LOG` (CETRACE lines in `LOG` are then used, those
of a `LOG` with a separate `TRACE` are ignored). Test: `sh scripts/check-fence-order.test.sh`.

## FENCE-SIGNAL line format (the harness adopts this)

The harness prints one line immediately **before** each timeline signal:

    FENCE-SIGNAL scenario=<name> rep=<n> submission=<id> t_ns=<monotonic ns>

- Starts at column 0 with `FENCE-SIGNAL`; the four `key=value` fields are
  separated by single spaces, any order, no spaces in values. Other keys are
  ignored.
- `scenario`: a non-empty word (`f2`, `f4`, ...).
- `rep`: unsigned decimal, the repetition number, as printed in the result.
- `submission`: unsigned decimal, the engine `SubmissionId` (`sub=` of the
  `commit`/`latched` trace records) that the signal releases.
- `t_ns`: unsigned decimal, `CLOCK_MONOTONIC` in nanoseconds, read just before
  the timeline is advanced. It is the same clock as the trace (`hdr` with
  `clock=monotonic_ns`; any other `clock=` is malformed).
- A submission id may appear in one `FENCE-SIGNAL` only, so the harness must
  not reuse ids within one log (one engine session per log).
- CR at line end is ignored.

## Mapping onto docs/trace-format.md

`docs/trace-format.md` has no `presented` record. What it defines:

| design term | record / field |
|---|---|
| latched | `ev=latched out=.. sub=..`, its `t` (when the sink recorded the engine's latch) |
| presented | the hardware flip event time: `tev` of that `latched` record (DRM page-flip event timestamp); when `tev` is absent, `t` |
| released | `ev=released buf=.. sub=<previous submission>`; `sub=-` (device loss) is ignored |

"Previous submission" is the submission of the preceding `latched` record on
the same `out`; the first latch on an output releases nothing.
Since the event precedes its record (trace-format §4), "presented after
latched" is checked as: presented time ≤ the `latched` record's `t`. This is
the format's meaning, not the design's wording.

## Checks per FENCE-SIGNAL (one `rep`)

1. exactly one `latched` record for the submission;
2. it is not before the signal: `t ≥ t_ns`, and, when `LOG` is also the trace,
   it does not stand above the `FENCE-SIGNAL` line;
3. presented time `tev` (or `t`) `≥ t_ns` and `≤ latched t`;
4. every `released` record of the previous submission has `t ≥` presented time
  , and, when in
   one file, stands after the `latched` record. A previous submission with no
   `released` record is not a violation here (the checker cannot tell if it
   is still pending).

## Output and exit codes

    FENCE-ORDER rep=<n> ok
    FENCE-ORDER rep=<n> violation <scenario> submission=<id> <what>   (one per finding)
    FENCE-ORDER malformed <file>:<line>: <reason>
    FENCE-ORDER total=<n> violations=<m>

`total` counts FENCE-SIGNAL lines, `violations` the violation lines. A log
with no `FENCE-SIGNAL` line is malformed.

| code | meaning |
|---|---|
| 0 | no violation |
| 1 | a violation or a malformed line |
| 2 | usage error (argument count, argument starting with `-`) or unreadable file |

Only the order is checked, not that a latch is a real presentation: the
checker proves nothing about hardware. Logs from the host or vkms stay
marked as `check-trace-log.sh` requires.
