# presented-periods.py

Counts the refresh periods of each presented frame of `drm-harness
--frame-records --frames N rotate` from its flip timestamps, and checks the
`flip_sequence` difference against that count. Python 3, standard library only;
it reads logs and runs nothing on a board.

    python3 -I scripts/presented-periods.py --refresh-us R LOG [LOG...]

**A CPU blend is not hardware composition and never counts toward M1, M2 or
M3.**

The other presented-frame scripts take the periods per frame from the
difference of `flip_sequence`. On the Armadillo-X2 that difference read 9 where
the timestamps and the display controller's interrupt count gave 8 (observed
2027-01-01), so check it here before using it.

`R` is the refresh period in µs, `1000000000 / refresh_mhz` of the `output`
record; a decimal with up to six places such as `16666.667` is accepted. All
logs of one call use the same `R`. The verdict is over all logs of the call, so
give the logs of one board per call.

## Values

Only `frame_times` records are read; other lines are ignored, and unknown
`key=value` fields of a `frame_times` record are accepted. A `submission` that
is not greater than the one before it starts a new run.

Submission 1 of each run, the modeset frame, is left out. Every other frame is
steady, and is compared with submission *k-1* of the same run:

| Value | Definition |
|---|---|
| `periods` | `(flip_ns[k] - flip_ns[k-1]) / (R * 1000)`, rounded to the nearest integer, half up |
| distance | how far that quotient is from `periods`, in periods |
| offset | `(flip_sequence[k] - flip_sequence[k-1]) mod 2^32`, minus `periods` |

Submission 2 is steady too, but its interval starts at the modeset frame's flip.

A frame cannot be compared if its predecessor has no record, if either has
`flip_ns=-` or `flip_sequence=-`, or if its flip time is not after the previous
one. Such frames are counted with the reason and are not in any statistic. The
next frame is compared again as soon as it and its predecessor have both
values: no interval spans a missing one.

## The distance limit

Frames with a distance above **0.10 periods** (1.67 ms at 60 Hz) are counted
and listed (the first 20). Rounding changes its result at 0.5, so a frame under
the limit is at least 0.4 periods from being counted differently. The limit is
well above what the committed logs show for whole intervals: one frame of the
composed and uncomposed logs of `presented-compose-*` and `presented-extra-*`
exceeds it, a submission 2 at 0.11, and all others are below 0.05 (observed
2027-01-01, by this script). A listed frame means that its timestamp is not
near a refresh boundary or that `R` is wrong; look before using its count. The
difference between `R` and the display's real period adds up over long
intervals: an error of 0.1 % reaches the limit at 100 periods (inferred).

Listed frames stay in the distributions and in the verdict.

## Output

Markdown: the number of frames compared and left out; a row per log with the
distribution of periods and of offsets and that log's verdict; then over all
logs the distribution of periods, their median, the distribution of offsets
(sequence difference minus periods), the largest distance, the listed frames,
and as the last line one of

| Verdict | Meaning, over all compared frames |
|---|---|
| `Verdict: agree` | every offset is 0 |
| `Verdict: constant offset N` | every offset is the same N, not 0 (N may be negative) |
| `Verdict: mixed` | the offsets differ, if only in one frame; see the distribution |

The offset is not explained by this script. A driver whose counter never moves
gives `-periods`, which is constant only if all frames take equally long. A
counter that went backwards gives an offset near 2^32, because the difference is
modulo 2^32.

A log of the table may have the verdict `n/a` if none of its frames can be
compared.

## Exit codes

0 ok, whatever the verdict. 1 with the reason on stderr and nothing on stdout: a
malformed `frame_times` record (a bad token, a key given twice, `submission`,
`commit_us`, `flip_ns`, `flip_sequence` or `latency_us` missing or not a
number, `flip_sequence` above 32 bits), a log without a `frame_times` record, or
no comparable frame in any log. 2 usage error or unreadable file.

## Test

    sh scripts/presented-periods.test.sh

The logs written in the test are synthetic.
