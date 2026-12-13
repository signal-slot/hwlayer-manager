# release-producer-page-skeleton

Prints the Markdown skeleton of a dated release-producer board page
(`docs/fences/release-producer-<board>-<date>.md`) to stdout. The board item
fills in the `<placeholders>`; the layout follows
`docs/fences/out-fence-rpi4-2026-12-12.md`.

```sh
python3 -I scripts/release-producer-page-skeleton.py \
    --board rpi4 --soc-label 'BCM2711, vc4' --date 2026-12-13 \
    --raw-dir release-producer-rpi4-2026-12-13 \
    [--pending] [--summary summary.txt] > docs/fences/release-producer-rpi4-2026-12-13.md
```

- `--board`: lowercase slug (`rpi4`, `stm32mp257f-dk`).
- `--soc-label`: free text for the title.
- `--date`: `YYYY-MM-DD`, a real calendar date; otherwise exit 2.
- `--raw-dir`: raw directory, relative to `docs/fences` (no `..`, not absolute).
- `--pending`: page of an `--early-release` run. Title reads `Pending
  release-fence producer run on <board> ...`, the pinned command shows
  `--early-release`, and rows for `received_pending_on_receipt`,
  `waits_on_pending`, `pending_wait_us_max`, `pending_wait_us_median` are
  added as placeholders unless the summary supplies them.
- `--summary`: text output of `scripts/release-producer-summary.py`, treated as
  opaque: the first line starting `verdict` or `RELEASE_PRODUCER_VERDICT` is quoted in the Verdict section
  (a `BLOCKED` verdict is flagged), lines that are only `key=value` (such as `pending-counts.txt`) and the
  fields of a `release_producer_summary` line become table rows, and the
  whole text is pasted verbatim into a fenced block. Without it the figures and
  verdict are placeholders.

- `--baseline`: summary output of the default run without `--early-release`,
  next to the `--early-release` run. It is pasted verbatim in its own fenced
  block, but a `RELEASE_PRODUCER_VERDICT <status> <reason>` line in it is
  relabelled `baseline verdict <status> <reason>`: `check-fence-board-page.sh`
  rejects a page with more than one `RELEASE_PRODUCER_VERDICT` line, so the
  page keeps exactly one (the verbatim main `--summary` block; the Verdict-section quote of it reads `verdict <status> ...`). The baseline's information
  is unchanged; the raw `baseline/summary.txt` keeps the original line.

Sections: what was run, environment, observed figures (every row tagged
`observed <date>`), verdict, what this does not show (portability evidence
only; nothing about M1, M2 or M3; one board, one run), raw files.

The unfilled skeleton passes `check-fence-claims.sh`, `check-timing-claims.sh`,
`check-no-board-secrets.sh` and `check-no-farm-ids.sh`. Run them again after
filling in: write a date on every line with a timing number, and no host names,
addresses or serial paths. Test: `bash scripts/release-producer-page-skeleton.test.sh`.
