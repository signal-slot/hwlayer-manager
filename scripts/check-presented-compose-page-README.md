# check-presented-compose-page.sh

Mechanical check of a dated page about presented composed frames and its raw
directory. A CPU blend is not hardware composition; nothing on such a page counts
toward M1, M2 or M3. The script reads files only and runs nothing on a board.

```
sh scripts/check-presented-compose-page.sh docs/observed/presented-compose-<board>-<YYYY-MM-DD>.md
sh scripts/check-presented-compose-page.sh docs/observed/presented-modes-<board>-<YYYY-MM-DD>.md
sh scripts/check-presented-compose-page.test.sh   # self-test
```

POSIX sh and Python 3 (standard library). It runs `compose-latch-metrics.py` and
`check-no-board-secrets.sh` from its own directory.

Output is `ok` or one `fail <file>:<line>: <reason>` line per problem. `<file>`
is the page, a log or a metrics file; a problem with no line of its own says 1.

| Exit | Meaning |
| --- | --- |
| 0 | ok |
| 1 | at least one `fail` line |
| 2 | usage error: not exactly one argument, an argument starting with `-`, an unreadable page, or no `python3` |

The self-test builds synthetic pages in `$TMPDIR` around copies of
`docs/observed/vkms-precompose-frame-2026-12-30/rotate-with-records.log` (a
virtual device). **Its data are not board results.**

## File contract

This section and "What it checks" describe `presented-compose` pages; a
`presented-modes` page differs as said under "Presented-modes pages" below. The page is `docs/observed/presented-compose-<board>-<YYYY-MM-DD>.md`, `<board>`
being `[a-z0-9-]+`. Its raw directory has the same name without `.md`:

| File | Contents |
| --- | --- |
| `<set>-run<N>.log` | the complete stdout of one `drm-harness ... --precompose --frame-records --frames N rotate` run; `<set>` is `[a-z0-9]+` and never `control` or `bench` |
| `<set>-run<N>-metrics.txt` | the unchanged stdout of `python3 -I scripts/compose-latch-metrics.py --refresh-us R <log>` |
| `control-run<N>.log` | a run without `--precompose` |
| `bench-run<N>.log` | a `precompose-bench` reference log, see below |
| `conditions.txt` | governor, clock and temperature before and after |

`R` = `floor(1000000000 / refresh_mhz)`, `refresh_mhz` from the log's first
`output` record with `selected=yes`.

The page has a table with exactly this header, whose rows copy `STAT` lines of the
metrics files unchanged; `log` is the log's file name without `.log`:

```
| log | metric | n | of | median | p95 | max |
```

Other files in the raw directory are ignored (`conditions.txt` among them), and so
is a log whose name has another shape, such as `bench-ref.log` or
`bench-a55-run1.log`.

`bench-run<N>.log` is a bench reference: it needs no metrics file and no table
rows, and it counts neither towards the 5 runs nor as the raw log of item 10.
It must hold no presented-frame record (a line starting `compose ` or
`frame_times `); one that does is a `fail`, so the name cannot hide a presented
run. A reference log must not use any other `<word>-run<N>.log` name: it would be
taken for a presented run.

## What it checks

1. The file name has the shape above; the first `# ` title contains its date and
   no other date.
2. The raw directory exists and one set has at least 5 runs. Each run (any set
   but `control` and `bench`) has its metrics file. No `bench-run<N>.log` holds a
   presented-frame record.
3. For every log that has a metrics file, a control log too, running
   `compose-latch-metrics.py` again with `R` gives that file byte for byte.
4. Each row of a table with that header equals the `STAT` line of the same log and
   metric, cell by cell (backticks around a cell are ignored). Each run has rows
   for `blend_us`, `commit_minus_blend_us`, `commit_to_flip_us` and
   `flip_seq_diff`; `n/a` is right where the metrics file says so.
5. The page has the sentence `never counts toward M1, M2 or M3` and a sentence
   with both `CPU blend` and `not hardware composition`. Line breaks do not
   matter here or in item 6.
6. The tags `observed <YYYY-MM-DD>`, `inferred` and `not measured` are each used.
7. Run conditions, each looked for on one line:
   - `governor` with a value (`performance`, `ondemand`, `schedutil`,
     `powersave`, `userspace`, `conservative` or a `` `quoted` `` value) or
     `not measured`;
   - `temperature` with a value (a number with `°C`, `C`, `degC` or
     `millidegree`, or a `` `quoted` `` value) or `not measured`;
   - `display client` or `display clients`;
   - `end state`.
8. There is a `control-run<N>.log`, or a line with the word `control` that says
   `not measured` or `not possible`.
9. `check-no-board-secrets.sh` is clean on the page. The `fail` line gives the
   kind and the line, not the matched text. The raw directory is not scanned;
   run `sh scripts/check-no-board-secrets.sh <raw directory>` for it.
10. A board that did not compose or gave no flip time is a valid result. A line
    starting `Outcome: not composed`, `Outcome: lease refused` or
    `Outcome: no flip timestamp` relaxes what needs the missing data:

    | | `not composed`, `lease refused` | `no flip timestamp` |
    | --- | --- | --- |
    | 5 runs | not needed; at least one `.log` (a control log counts) | the same |
    | metrics files | not needed | needed for a run unless the script refuses its log |
    | table rows | not needed | `blend_us` and `commit_minus_blend_us` for each run with a metrics file |

    A metrics file or table row that is there is still checked. All other items
    apply, so such a page also needs item 8's control log or line.

## Presented-modes pages

`docs/observed/presented-modes-<board>-<YYYY-MM-DD>.md` compares the blender
modes. A file whose name starts `presented-modes-` is checked by these rules.
Items 1, 3, 4 (rows present), 5 to 9, the metrics files of item 2, the bench
rule and the `Outcome:` lines of item 10 apply as above, except that a control
log may carry a core tag: `control<tag>-run<N>.log`, `<tag>` being `[a-z0-9]*`
(`controla76-run1.log`, as `presented-modes-board-run.sh --tag a76 --controls N`
writes it). It is a control like `control-run<N>.log`: not a run, not a set, and
enough for item 8. On a `presented-compose` page only the untagged name is a
control.

| Set | `mode=` of each compose record | `overlay=` of each step record |
| --- | --- | --- |
| `opinplace` | `in-place` | `opaque` |
| `opdirect` | `direct` | `opaque` |
| `pminplace` | `in-place` | `premultiplied` |
| `pmshadows1` | `shadow-s1` | `premultiplied` |
| `pmshadows3` | `shadow-s3` | `premultiplied` |

A set name may carry a tag `[a-z0-9]+` naming the core (`opdirecta55`). Besides
the items above:

- No other set than these five (and `control<tag>`, `bench`) is allowed.
- For at least one tag (or none) all five sets have 5 runs or more.
- Every set present has 5 runs or more, unless a line starts
  `Short set: <set>` and gives the reason after the name. This does not lift the
  rule above.
- The page names every set it has.
- Every run has at least one `compose` and one `step` record. A `compose` record
  with `result=ok` also has `path=`. If any `path=` differs from the set's mode,
  the page has a line containing `fell back`.
- `STAT` table rows, and the table itself, are optional; a row that is there
  must match (item 4).

With an `Outcome:` line the run counts and the presence of `compose` and `step`
records are not required; records that are there are still checked.

## What it does not check

That the runs have the same frame count or composed any frame; that the control
log was made without `--precompose`; the figures in prose or in other tables; the
contents of `conditions.txt`.
