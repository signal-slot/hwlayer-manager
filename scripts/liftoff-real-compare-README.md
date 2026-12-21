# liftoff-real-compare.py

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Compares two result files of `liftoff-crosscheck real` (format in
`tools/liftoff-crosscheck/README.md`, "Real device") frame by frame, for the
board pages that compare a new run with the board's earlier run. Python 3,
standard library only; the parsing follows `liftoff-real-table.py`. Exit 0 ok,
2 input error (unreadable, unrecognised line, missing or wrong
`done frames=<n>`).

    python3 -I scripts/liftoff-real-compare.py [--old-label L] [--new-label L] OLD_result.txt NEW_result.txt

Output (markdown): a table of the header keys of both files (versions, date,
origin); one row per frame, matched by frame index and name, with the
libliftoff verdict, placed and composed of each side, the agreement class of
each side, and `change`: `same` (verdict, placed, composed and class equal),
`changed`, `comp-split` and `comp-unknown` (see below), `newly-compared` (libliftoff skipped or not run before, a verdict now: the case of a `liftoff-modeset on` run against a pre-fix run with `skipped:crtc-inactive`; not an error), `no-longer-compared` (the reverse), `only-old`, `only-new`; then counts per change kind. A frame whose
index or name differs between the files shows as one `only-old` and one
`only-new` row.

## Composition-target plane

Each side gets a column `comp libliftoff/advise`: libliftoff's composition
plane (`liftoff_comp=`, or `comp=` in the C driver's `liftoff.out`) and advise's
(`advise_target=`). `-` means no composition target (`comp=-`); `n/a` means
the file does not carry the value. The pair counts in the verdict:

- a frame that is otherwise `same` but whose pair differs between old and new
  (e.g. `33/57` against `45/57`, both known) is `changed`;
- the two values (libliftoff, advise) are compared one by one. A frame otherwise
  `same` where a value known in both runs differs is `changed`, even if the other
  value is `n/a` (`n/a/57` against `n/a/45`, or `33/n/a` against `45/n/a`);
- a frame otherwise `same` where every differing value is `n/a` on one side (an
  old run made before the `comp=` opt-in, or one without `liftoff.out`: `n/a/57`
  against `33/57`) is `comp-unknown`. The composition plane was not measured on
  one side, so this is neither `same` nor a split and never counts as `changed`
  or `comp-split`; the summary has its own `comp-unknown` row. If both sides carry
  the same `n/a`, the frame stays `same` (nothing to compare);
- a frame otherwise `same` where, within one run, both values are known and
  differ (libliftoff `33`, advise `57`) is `comp-split`, a new change value with
  its own summary row, so `same-split` no longer hides it. `comp-split` is
  reported for each compare of such a run, also run against itself.

The joined `result.txt` of the tool does not carry libliftoff's comp plane
(`tools/liftoff-crosscheck` prints `advise_target=` but no `liftoff_comp=`; a
`liftoff_comp=` key is read if a later tool prints it). So the script also reads
`liftoff.out` beside each `result.txt`, matched by frame index and name, when
the result has no `liftoff_comp` key. Without either, libliftoff's side is `n/a`
and no within-run flag is possible.

Example, observed (2026-12-15 data, NanoPC-T6, committed under
`docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp/`), run on 2026-12-15 with
`--old-label comp-linear --new-label comp-afbc41` and the `run-comp-linear` and
`run-comp-afbc41` result files (frames 13-17 and 34; 30 same, 5 changed of 35):

    | frame | name | ... | old comp libliftoff/advise | new comp libliftoff/advise | change |
    | 14 | combo-5-layers | ... | -/57 | 33/57 | changed |
    | 34 | combo-8-layers-beyond-planes | ... | -/57 | 33/57 | changed |

(`run-comp-linear` carries `comp=-` on all 35 lines of its `liftoff.out`: a known "no composition target", not `n/a`, so the frames compare as `changed`. The same command re-run on 2026-12-16 with the current script (with `comp-unknown`) prints the same table and the same summary, `comp-unknown` 0.)

A run without any `comp=` data is a different case. Example, re-run on 2026-12-16 on the committed OK3572-C directories (`docs/liftoff-board-ok3572-c-2026-12-15/modeset-1`, whose `liftoff.out` has no `comp=` field, against `docs/liftoff-board-ok3572-c-2026-12-15-afbc-comp/afbc-comp-1`), `--old-label modeset-1 --new-label afbc-comp-1`: 0 same, 4 changed (15, 16, 24, 34), 31 `comp-unknown`, 0 `comp-split` of 35.

    | frame | name | ... | old comp libliftoff/advise | new comp libliftoff/advise | change |
    | 14 | combo-5-layers | ... | n/a/- | -/- | comp-unknown |
    | 15 | combo-6-layers | ... | n/a/59 | -/59 | changed |

(Frame 15 is `changed` because its placed count and class differ, not because of `n/a`.)
Run on `run-comp-afbc41` against itself, 5 frames are `comp-split` instead of `same`: 14-16 and 34 (`33/57`,
the frames of lead L-d that showed `same-split`) and 24 (`33/63`,
class `advise-more-planes`).

Timings are left out; the provenance line gives `observed (<origin>, <date>)`
for each side from the headers. Result-line and header keys the tool does not
know are ignored (new opt-in keys do not break it, and do not count as a
change); the layer:plane assignments are not compared either.

The tables carry no hardware claim. Self-test:
`scripts/liftoff-real-compare.test.sh`; the input in
`scripts/testdata/liftoff-real-compare/` is synthetic, not board data.
