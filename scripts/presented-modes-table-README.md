# presented-modes-table.py

Compares the blender modes over the logs of one raw directory. Python 3,
standard library only; it reads logs and runs nothing on a board. The log
parser and its checks are those of
[`compose-latch-metrics.py`](compose-latch-metrics-README.md), which must lie
beside this script.

    python3 -I scripts/presented-modes-table.py --refresh-us R DIR

**A CPU blend is not hardware composition and never counts toward M1, M2 or
M3.**

`R` is the refresh period in µs, `1000000000 / refresh_mhz`; a decimal is
accepted.

## Input

Files named `<set>[tag]-run<N>.log` in DIR, each the complete standard output
of one `drm-harness ... --precompose --frame-records --frames N rotate` run.
Other files are ignored. A tag such as `a76` (`opdirecta76-run1.log`) gives
its own pair of tables.

| Set | `compose` records | rotate `step` record |
|---|---|---|
| `opinplace` | `mode=in-place` or no `mode=` | no `overlay=` or `overlay=opaque` |
| `opdirect` | `mode=direct` | no `overlay=` or `overlay=opaque` |
| `pminplace` | `mode=in-place` or no `mode=` | `overlay=premultiplied` |
| `pmshadows1` | `mode=shadow-s1` | `overlay=premultiplied` |
| `pmshadows3` | `mode=shadow-s3` | `overlay=premultiplied` |

## Output

Per tag, one row per set (a set without logs has `runs` 0), over the steady
frames, that is the composed frames after submission 1:

| Column | Meaning |
|---|---|
| `blend ms`, `commit without blend ms`, `commit to flip ms` | `blend_us`, `commit_minus_blend_us` and `commit_to_flip_us` of `compose-latch-metrics.py`: median of the run medians (lowest to highest run median) |
| `periods: frames` | frames of all runs by refresh periods between two flips: `(flip_ns[k] - flip_ns[k-1]) / (R * 1000)`, rounded to the nearest integer, half up, the rule of [`presented-periods.py`](presented-periods-README.md). `n/a` without both flip times or if the later is not after the earlier |
| `frames above the most common` | frames with more `periods` than the row's most common count (on a tie, the smallest of them), which is named. A row that misses every time has few such frames: read it with the previous column |
| `flip_seq_diff: frames` | frames by the difference of `flip_sequence` between the same two flips |
| `flip_seq_diff minus periods: frames` | frames that have both, by their difference. Anything but 0 is a disagreement |
| `dropped` | sum of `dropped` of the `rotate_result` records: the harness's count over each whole run |
| `miss ms, median / largest` | `commit_start_ns[k] + commit_us[k] - flip_ns[k-1] - R`, over the frames of all runs. Negative: the commit call returned within one period of the previous flip. It includes the harness's redraw between the flip and the commit, and it is not the time of the next flip |

The periods come from the flip times because `flip_seq_diff` can count too
many: on the Armadillo-X2 it read one more than the periods between the flip
times (observed 2027-01-01). Unlike `presented-periods.py`, this table counts
the periods of a frame that has no `flip_sequence`.

A second table has blend, commit without blend and commit to flip of
submission 1 (the modeset) over the runs.

A missing value is `n/a`; where only some frames or runs have one, the cell
says how many. Nothing is estimated.

## Exit codes

0 ok. 1 malformed or mismatching input, reason on stderr and nothing on stdout:
whatever `compose-latch-metrics.py` refuses, a log that does not match its set,
not exactly one selected `output` or one `rotate_result` record, output modes
that differ, two runs in one log, a composed frame without a `frame_times`
record, no composed frame after submission 1, or no matching file. 2 usage
error or unreadable file or directory.

## Test

    sh scripts/presented-modes-table.test.sh

The logs it writes are **synthetic**, not board results.
