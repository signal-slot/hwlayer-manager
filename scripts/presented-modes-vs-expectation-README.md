# presented-modes-vs-expectation.py

Sets the presented frames of one raw directory beside the predictions of
[`drm-blender-modes-expectation.md`](../docs/drm-blender-modes-expectation.md)
for one board and core. Python 3, standard library only; it reads files and runs
nothing on a board. The log parser and its checks are those of
[`compose-latch-metrics.py`](compose-latch-metrics-README.md), which must lie
beside this script.

    python3 -I scripts/presented-modes-vs-expectation.py --refresh-us R \
        --board NAME --core CORE [--tag TAG] PAGE DIR

**It judges predictions, not boards.** `refuted` means that the page was wrong,
not that a board or a mode failed. **It chooses no default mode.** CPU-blend
timing is non-milestone evidence: a CPU blend is not hardware composition and
never counts toward M1, M2 or M3.

Example:

    python3 -I scripts/presented-modes-vs-expectation.py --refresh-us 16667 \
        --board NanoPC-T6 --core A55 docs/drm-blender-modes-expectation.md DIR

`NAME` and `CORE` are the two parts of the page's `Board, core` column. `R` is
the refresh period of the session in µs, `1000000000 / refresh_mhz`.

## Input

**The page.** The predictions are read from the one table under
`## Predictions`; the script holds no figure of the page. The table must have the
committed columns, `**N**` in `Periods`, `N` or `N or M` in `Could be`, `low to
high` in `Blend refuted outside`, and all five sets for each board and core.
Anything else is refused with the line and the reason.

**The logs.** `<set>[tag]-run<N>.log` in DIR, with the sets and the `mode=` and
`overlay=` rules of
[`presented-modes-table.py`](presented-modes-table-README.md). Other files
(controls, bench logs) are ignored. The tag read is `--tag` if given
(`--tag ""`: logs without a tag). Otherwise it is the core in lower case
(`a55`); if there is no such log and the page has only one core for the board,
logs without a tag are read. Set logs with another tag are named under the
table.

## Output

One row per set, over the steady frames (submission 1, the modeset, left out).
Measured figures are the median of the run medians.

| Column | Meaning |
|---|---|
| `predicted periods`, `other possible periods` | the page's `Periods`, and the rest of `Could be` |
| `measured median periods` | `(flip_ns[k] - flip_ns[k-1]) / (R * 1000)` per frame, nearest, half up, the rule of [`presented-periods.py`](presented-periods-README.md). `flip_sequence` is not used: on the Armadillo-X2 it counts one too many per flip |
| `blend refuted outside ms` | the page's column of that name |
| `measured median blend ms` | `blend_us` |
| `verdict` | see below |

| Verdict | When |
|---|---|
| `as predicted` | the median periods are the predicted count and the median blend is within the limits (a value on a limit is within) |
| `possible` | the median periods are another count of `Could be` and the median blend is within the limits |
| `refuted` | the median periods are not in `Could be` (a median between two counts is not), or the median blend is outside the limits |
| `not measured` | the set has no log |

These are statements 1 and 2 of the page's "What would refute a prediction". The
page's other statements (`outside`, the formula, the claims over all boards)
and the predicted blend range before widening are **not** judged. The page asks
for at least 5 runs; with fewer a verdict is still given and a line under the
table says so. Frames without two flip times are left out of the periods and
counted in a line there.

## Exit codes

0 ok, whatever the verdicts. 1: the page's table does not have the expected
form, the board and core are not on it, or a log that was read is malformed,
does not match its set, is incomplete (one selected `output`, one
`rotate_result`, one run), has an output mode that differs from the others, or
has no steady frame with flip times or `blend_us`; reason on stderr, nothing on
stdout. 2: usage error or unreadable file or directory. A directory without logs
is not an error.

## Test

    sh scripts/presented-modes-vs-expectation.test.sh

The logs and small pages it writes are **synthetic**, not board results.
