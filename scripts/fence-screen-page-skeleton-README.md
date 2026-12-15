# fence-screen-page-skeleton

Builds the page `docs/fences/in-fence-screen-<board>-<date>.md` of an in-fence
screen run from its raw directory. Modelled on
`release-producer-page-skeleton.py`; the page layout follows
`docs/fences/in-fence-ok3572-c-2026-12-12.md`. Python 3 standard library only.

```sh
python3 -I scripts/fence-screen-page-skeleton.py --board ok3572-c --date 2026-12-13 \
    --raw-dir docs/fences/in-fence-screen-ok3572-c-2026-12-13 \
    [--judge FILE] [-o docs/fences/in-fence-screen-ok3572-c-2026-12-13.md]
```

The raw directory must be named `in-fence-screen-<board>-<date>`. It holds
`run-output.txt` (required), `exit-status.txt`, `fence-caps.txt`, `*.jpg` KVM
stills and optionally the judge file `frame-judge.txt` (or `--judge FILE`).
A missing optional file is listed as "not present", not linked.

**Judge file format** (as written by `scripts/fence-frame-colour.py`): one line
per still, `<file>.jpg <frame-a|frame-b|no-picture|unknown>`; blank lines and
`#` lines are ignored; any other value, or a still with no line, counts as
`unknown`.

**Which step a still follows**: from the file name. The longest `step` label of
`run-output.txt` that is a prefix of the file stem (after an optional leading
`NN-`), followed by the end, `-`, `_` or `.`, e.g. `fence-hold-start.jpg` or
`fence-hold-start-1.jpg`. Otherwise "no matching step".

**Page content**: the five `VERDICT fence-<s>` lines copied from
`run-output.txt` (the first if there are several; a missing one becomes
`VERDICT fence-<s> BLOCKED not in run output`); the `FENCE-SOURCE` line, with
wording that follows the source it names: `sw_sync` (a software timeline),
`vgem` (a vgem BO fence exported as a sync_file with
`DMA_BUF_IOCTL_EXPORT_SYNC_FILE`), `panthor` (a GPU wait job on a panthor
group; a real producer, so no "not a producer", and the 4000 ms hold limit is
named) or `none` (no fence source, scenarios BLOCKED; a
`reason=panthor-...` such as `panthor-not-present` or
`panthor-setup-failed-<step>` gets panthor wording). A hold-limit BLOCKED
verdict is a normal VERDICT line and is copied as it is. If the log has
`PANTHOR-PROBE <check> PASS|FAIL|BLOCKED <details>` lines (checks `hold`,
`gpu-release`, `cpu-release`, `destroy-status`, `timeout-hold`) the page gets a
"Panthor probe" section with the first line of each check, in that order; checks
without a line are listed as not in the run output; no such lines, no section.
`sw_sync` and `vgem` pages carry "not a producer"; a log with no
recognised `FENCE-SOURCE` line gets neutral wording. The `sw_sync` page is
unchanged from before the source was read from the log; the hold step records and hold
length; a table of stills (file, step, judged frame, expected frame from the
step's `expect` field); "portability evidence only"; the phrase "harness log";
links to every raw file and JPEG; and two lines

    SCREEN-HELD <FRAME-A|FRAME-B|NO-PICTURE|UNKNOWN|NOT-MEASURED> <reason> (observed <date>|not measured)
    SCREEN-SIGNALLED <same values> <reason> (observed <date>|not measured)

Rule. Held uses the stills of steps `fence-hold-start` and `fence-hold-end`;
signalled uses the stills of `fence-hold-signalled`. Any still of the opposite
frame gives the opposite value (FRAME-B held, FRAME-A signalled); all of the
wanted frame gives FRAME-A held / FRAME-B signalled; all `no-picture` gives
NO-PICTURE; anything else UNKNOWN; no still in the window gives NOT-MEASURED
tagged `not measured` (the other values are tagged `observed <date>`).

Only the harness lines above are copied; a line with an address, `@` or URL is
withheld (for a VERDICT line that makes it BLOCKED). The page makes no claim
about M1, M2 or M3. Test: `sh scripts/fence-screen-page-skeleton.test.sh`; it
checks the page with `check-fence-board-page.sh`, `check-doc-links.sh`,
`check-no-board-secrets.sh` and `check-no-farm-ids.sh`.
