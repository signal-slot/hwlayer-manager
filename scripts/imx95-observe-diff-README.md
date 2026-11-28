# imx95-observe-diff.sh

Compares two i.MX95 observation snapshots section by section. A board item
takes a snapshot before and after a run (`scripts/imx95-observe.sh`); this
script shows whether the board was left as found (criterion c8). Host only:
it reads two files and never contacts a board.

## Usage

```
sh scripts/imx95-observe-diff.sh BEFORE AFTER
```

| exit | meaning |
|---|---|
| 0 | every compared section is the same |
| 1 | at least one section differs |
| 2 | usage error (not exactly two arguments) or an unreadable file |

## Output

For each of `remoteproc`, `devicetree`, `scmi`, `weston`, in that order, one
line `OBSDIFF: same <section>` or `OBSDIFF: changed <section>`. A changed
section is followed by a unified diff (`--- before <section>` /
`+++ after <section>`).

## How sections are found

A section starts at a line beginning with `### ` (or `--- `) and runs to the
next such line. The header text picks the section (case-insensitive):

| section | header contains |
|---|---|
| `scmi` | `dmesg`, `scmi`, `lmm`, `sysfs` (the dmesg lines of `imx95-observe.sh`, which include the SM/SCMI version) |
| `remoteproc` | `remoteproc` (state and firmware names) |
| `devicetree` | `device tree`, `selected nodes`, `panel`, `ldb`, `lvds`, `reserved` (display, rproc and reserved-memory nodes) |
| `weston` | `weston` |

Both layouts are understood: the headers `imx95-observe.sh` writes
(`### remoteproc`, `### device tree`, `### dmesg (...)`) and the headers of
the committed `docs/imx95-zephyr/observed-*.txt`. Weston state is compared
from header text such as `### (f-start) weston: active` plus any body lines;
`imx95-observe.sh` itself writes no weston section, so a `### weston` section
with the state on the next line has to be added by the board item. Other
sections (`date`, `uname`, clk, genpd, free text) are not compared. A section
absent in both files counts as the same; absent in one only counts as changed.

## Ignored: documented filter

- The `### date` section and every other unclassified section.
- A leading dmesg time stamp `[  12.345678] ` is removed from each line, so
  only the message text is compared. A line whose message changed still
  differs.

## Test

`sh scripts/imx95-observe-diff.test.sh` covers identical input, time-stamp
noise, a remoteproc state change, a weston change, both snapshot layouts, and
usage errors. Fixtures are hand-written under
`scripts/testdata/imx95-observe-diff/` with no addresses, host names, users or
tty paths; the test checks that.

## Caveat

A `same` result only says two snapshots agree on these sections at their two
dates. It is not a hardware measurement by itself; cite the snapshots' dates.
