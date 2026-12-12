# release-producer-page-skeleton

Prints the Markdown skeleton of a dated release-producer board page
(`docs/fences/release-producer-<board>-<date>.md`) to stdout. The board item
fills in the `<placeholders>`; the layout follows
`docs/fences/out-fence-rpi4-2026-12-12.md`.

```sh
python3 -I scripts/release-producer-page-skeleton.py \
    --board rpi4 --soc-label 'BCM2711, vc4' --date 2026-12-13 \
    --raw-dir release-producer-rpi4-2026-12-13 \
    [--summary summary.txt] > docs/fences/release-producer-rpi4-2026-12-13.md
```

- `--board`: lowercase slug (`rpi4`, `stm32mp257f-dk`).
- `--soc-label`: free text for the title.
- `--date`: `YYYY-MM-DD`, a real calendar date; otherwise exit 2.
- `--raw-dir`: raw directory, relative to `docs/fences` (no `..`, not absolute).
- `--summary`: text output of `scripts/release-producer-summary.py`, treated as
  opaque: the first line starting `verdict` is quoted in the Verdict section
  (a `BLOCKED` verdict is flagged), `key=value` lines become table rows, and the
  whole text is pasted verbatim into a fenced block. Without it the figures and
  verdict are placeholders.

Sections: what was run, environment, observed figures (every row tagged
`observed <date>`), verdict, what this does not show (portability evidence
only; nothing about M1, M2 or M3; one board, one run), raw files.

The unfilled skeleton passes `check-fence-claims.sh`, `check-timing-claims.sh`,
`check-no-board-secrets.sh` and `check-no-farm-ids.sh`. Run them again after
filling in: write a date on every line with a timing number, and no host names,
addresses or serial paths. Test: `bash scripts/release-producer-page-skeleton.test.sh`.
