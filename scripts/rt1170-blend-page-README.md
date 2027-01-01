# rt1170-blend-page.py

Drafts the dated page `docs/rt1170-blend-bench-<date>.md` from a captured
console log of
[`tests/board/rt1170_blend_bench`](../tests/board/rt1170_blend_bench/README.md),
so that no figure is copied by hand.

**Portability and timing evidence only.** It never counts toward M1 to M3, and
it does not choose the M3-06 third target. The page says so too.

```
python3 -I scripts/rt1170-blend-page.py --date YYYY-MM-DD --revision A|B \
  --commit HASH CONSOLE_LOG > page.tmp && mv page.tmp docs/rt1170-blend-bench-YYYY-MM-DD.md
```

Python 3 (standard library only), `sh`, `sed` and `grep`.

| Argument | Meaning |
|---|---|
| `--date` | the real date of the run, required. It is not read from the system clock or the log |
| `--revision` | `A` (MIMXRT1170-EVK) or `B` (EVKB) |
| `--commit` | commit the image was built from, 7 to 40 lower-case hex digits |
| `CONSOLE_LOG` | the console as captured, one run |

The figures are the output of these tools, run as child processes:
[`extract.sh`](../tests/board/rt1170_blend_bench/README.md#extraction),
[`precompose-bench-summary.py`](precompose-bench-summary-README.md) (ns per
frame and per covered pixel) and
[`rt1170-blend-bench-report.py`](rt1170-blend-bench-report-README.md) (core
clock, memory of every case, cycles, cache sync cost). `extract.sh` wants a UTC
time, which is not known here: it gets midnight of `--date`, and the page shows
the date only.

## After printing

Replace the `TO FILL` lines (panel, flash or load path, console kind, what the
camera saw), each with its date. The log does not hold these facts. Check the
finished page with `sh scripts/check-no-board-secrets.sh -- <page>`.

For a [RAM image](../tests/board/rt1170_blend_bench/RAM-IMAGE.md) log, the case
names end in `.code-itcm`; say in the load path line that it is the RAM image,
and do not quote its figures as flash-code figures.

## Exit codes

- 0: page on stdout.
- 1: the log is refused; the reason is on stderr and nothing is on stdout:
  - a line that `redact-board-log.sh` would change or that
    `check-no-board-secrets.sh` reports: device path, IPv4 or IPv6 address,
    serial number, and also MAC address, host name, login or credential. The
    line numbers are named, not the text. The checker's per-line opt-outs do
    not apply to a log. These tools match patterns: they do not find every
    form, for example a serial number with no label. Read the page before it is
    committed;
  - any of the three tools above refuses the log (cut off, failed run, ...);
    its reason is quoted;
  - a `tcm-bench` log, a board target that is not `mimxrt1170_evk`, or one that
    names another revision than `--revision`.
- 2: usage error (a missing `--date` among them), or the log cannot be read.

## Test

`sh scripts/rt1170-blend-page.test.sh`. Its logs are **synthetic**, written by
the test; none is a board run.
