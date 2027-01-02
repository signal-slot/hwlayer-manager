# rt1170-blend-bounds.py

Compares a log of
[`tests/board/rt1170_blend_bench`](../tests/board/rt1170_blend_bench/README.md)
with the bounds of
[`docs/rt1170-blend-expectation.md`](../docs/rt1170-blend-expectation.md),
which were worked out before any measurement. Both images of the bench are
covered: the flash image, and the
[RAM image](../tests/board/rt1170_blend_bench/RAM-IMAGE.md), whose case names end
in `.code-itcm` (section 13 of the page).

**A result inside the bounds is plausible and not confirmed.** The bounds are
inferred, and some faults stay inside them (section 9 of the page: dual issue
not effective; a real clock other than the one the log states; a D-cache that
is off can stay inside for `premul25` in OCRAM, and for any case of the RAM
image). Read the `CACHE` line of the
console log first. The script does not read it.

```
python3 -I scripts/rt1170-blend-bounds.py [--page PAGE] LOG
```

Python 3, standard library only. Test: `sh scripts/rt1170-blend-bounds.test.sh`
(**synthetic** logs written by the test, not a board run).

## Input

`LOG` is one run, either of:

- the output of the app's `host/extract.sh`
  ([`PRECOMPOSE-BENCH v1`](precompose-bench-summary-README.md)). It states no
  core clock, so its ns figures are compared as if computed at 996 MHz, and
  the report says so;
- the console log itself, parsed as
  [`rt1170-blend-bench-report.py`](rt1170-blend-bench-report-README.md) does.
  **Prefer it:** its `CLOCK ns_from=` line says which clock the ns figures
  come from.

The bounds come only from the page (`--page`, default the one in `docs/`). A
table is found by its heading (`## ... Bounds, `path=blend`` or
`` `path=blend+sync` ``, `###` also allowed), the bold build label above it
(`both builds`, `1920x1080 build`, `720x1280 build`, `RAM image`) and its columns
`case`, `floor cycles/px`, `floor ns/px` and `question above ns/px`. All eight
tables must be there. The build is chosen by `output=` in the log's header. The
`RAM image` tables serve both outputs; they must hold the `.code-itcm` cases and
no others, so that no figure is compared with the bounds of the other image.

## Output

One Markdown row per `BENCH` line, in log order: measured ns per covered pixel
(`ns_median / covered`), floor, question above and a verdict.

| Verdict | Meaning |
|---|---|
| `below floor (wrong until explained)` | under the floor |
| `inside (plausible, not confirmed)` | from the floor to question above, both ends included |
| `above (explain first)` | over question above |
| `no bound` | the page has no row for this case, path and output size. All `tcm-bench` cases are such, those with `.code-itcm.` inside the name too |
| `not below floor; question above not compared` | another core clock only, see below |

**Another core clock** (the console log's `ns_from` hz is not 996000000): the
floor is compared in cycles (`CASE-CYCLES` median / covered against
`floor cycles/px`). The page gives no cycle figure for question above, so that
side is not compared and no case is reported as inside.

## Exit codes

- 0: every case is inside.
- 1: a case is below the floor, above, not fully compared or without a bound.
- 2: usage or read error; a page without one of the eight tables, with a bound
  that is not a number or with a `.code-itcm` case in the wrong table; a log that does not parse (malformed line with a known
  keyword, missing header or `BENCH-END`, wrong case count, a repeated line),
  or a console log of a failed or unfinished run (`BENCH-DONE status=ok`
  missing, a `CASE-CHECK ... fail`, a missing `CLOCK` or `CASE-CYCLES` line, 0
  cycles).
