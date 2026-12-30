# check-precompose-page.sh

Mechanical check of the dated Armadillo-X2 pre-composition board page,
`docs/board-regression-armadillo-x2-precompose-<YYYY-MM-DD>.md`.

A second page shape, chosen by the file name, is
`docs/observed/precompose-bench-<board>-<YYYY-MM-DD>.md` (`<board>` is `[a-z0-9-]+`):
one board's `drm-harness precompose-bench` run with the blend, heap and shadow
paths (`docs/precomposition-design.md` §9). Its checks are listed under
"The precompose-bench shape" below.

```
sh scripts/check-precompose-page.sh docs/board-regression-armadillo-x2-precompose-<YYYY-MM-DD>.md
sh scripts/check-precompose-page.sh docs/observed/precompose-bench-<board>-<YYYY-MM-DD>.md
sh scripts/check-precompose-page.test.sh   # self-test, fixtures in check-precompose-page-fixtures/
```

Output is `ok` or one `fail <file>:<line>: <reason>` line per problem.
Exit 0 ok, 1 fail, 2 usage error. POSIX sh plus grep.

## What it checks

1. The file name is `board-regression-armadillo-x2-precompose-<YYYY-MM-DD>.md`;
   the first `# ` title contains that same date and no other date.
2. Exactly one line `ROW A<n> log=... picture=... trace=... row=...` for each of A1 to A6
   (values are single words; any other `ROW ` line is malformed).
3. The sentence `never counts toward M1, M2 or M3`, and a line saying a composed
   frame is not hardware composition.
4. A blend-time table: a caption line starting with `Table` that names blend and
   carries `observed <YYYY-MM-DD>` or `not measured`, plus a table row naming blend
   and pixel or frame.
5. Privacy rule: no IPv4 address, no `*.local` or `*.ts.net` host name, no `/dev/tty*` path.

## The precompose-bench shape

For a file named `precompose-bench-<board>-<YYYY-MM-DD>.md` the checks are:

- The title date, as in item 1: the first `# ` title contains the file name's date
  and no other date.
- The sentence `never counts toward M1, M2 or M3` (the first half of item 3).
- The blend-time caption of item 4: a line starting with `Table` that names blend
  and carries `observed <YYYY-MM-DD>` or `not measured`.
- The privacy rule of item 5, unchanged.
- The page uses each tag somewhere: `observed <YYYY-MM-DD>`, `inferred`, `not measured`.
- A table line (starting `|`) naming `shadow` (the `path=shadow`, `shadow-blend` or
  `shadow-copy` results), or, for a board with no DRM output, a line naming shadow
  that says `not measured`.
- A line naming the cpufreq `governor` with a value (a governor name such as
  `performance`, `ondemand`, `schedutil`, `powersave`, or a `` `quoted` `` value) or
  `not measured`.
- A line naming the SoC `temperature` with a value (a number with `°C`, `C`, `degC`
  or `millidegree`, or a `` `quoted` `` value) or `not measured`.
- A line naming the dumb-buffer `mapping attribute` with a value (`write-combine`,
  `uncached`, `cached`, `cacheable`, or a `` `quoted` `` value) or `not measured`.

A page that names `shadow-frame` anywhere (the one-frame paths `shadow-frame`,
`shadow-frame-heapsrc` and `shadow-frame-copysrc`, or a part of one) must also
have:

- a table line (starting `|`) naming `shadow-frame`;
- a line with the words `frame period` and a number in `ms`;
- a line with `fit` or `fits` that names a size (`<W>x<H>`) or says none, all
  sizes, every size or no size; or a line that says `not measured` and names
  `shadow-frame`, `frame period` or `fit`.

Each is looked for on one line. The fit line of `precompose-frame-fit.py`
satisfies the last two. Pages that do not name `shadow-frame` are judged without
these three checks. The checks do not tell the three paths apart: a page about
one of them passes with that one in its table.

A page that has `gap_us=<n>` anywhere (the header field of a log made with
`--gap-us`) must have, for each such value, a line starting with `Table` that
carries the same `gap_us=<n>`, as the captions of the bench scripts do, so that
paced figures are not read as back-to-back ones. The option's name alone
(`--gap-us`) asks for nothing. The check cannot tell which rows are paced.

The opt-in paths `map` (`map-unmap`, `map-touch`, `map`), `direct` and
`direct-heapsrc` add no check: a page may name them in its tables, and a page
that has them is judged like any other page of this shape. A page with only
these paths still needs the `shadow` line above (`not measured`).

Not checked for this shape: the ROW A1-A6 lines of item 2, the composed-frame
statement of item 3 and the table row of item 4. A board without a DRM output has
no results table, only `not measured`. The pages under `docs/observed/` dated
2026-12-24 and 2026-12-25 predate this shape and are not required to pass it.
A file name of neither shape fails (and is then checked as the X2 shape).

A minimal page of this shape: `check-precompose-page-fixtures/good-bench/` (synthetic).

It does not call `check-board-regression-page.sh`: that one needs an A1-A6 table, a
baseline file and a commit/kernel line, which these page shapes do not have.
Not in the default list of `check-board-scripts-posix.sh`; run
`sh scripts/check-board-scripts-posix.sh scripts/check-precompose-page.sh scripts/check-precompose-page.test.sh`.
