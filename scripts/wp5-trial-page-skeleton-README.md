# wp5-trial-page-skeleton

Prints the Markdown skeleton of a WP5 compositor trial record
(`docs/wp5-trial-<board>-<date>.md`) to stdout, following §6 of
`docs/wp5-compositor-trial-plan.md`. The board session fills in the
`<placeholders>`; every value not yet measured is marked `not measured`.

```sh
python3 -I scripts/wp5-trial-page-skeleton.py --board nanopc-t6 --date 2026-12-19 \
    --scene two-planes --scene video-overlay > "$TMPDIR/wp5-trial-nanopc-t6-2026-12-19.md"
python3 -I scripts/wp5-trial-page-skeleton.py --board rpi5 --date 2026-12-19 \
    --blocked-by-image > "$TMPDIR/wp5-trial-rpi5-2026-12-19.md"
```

- `--board`: lowercase slug. `--date`: real calendar date `YYYY-MM-DD`;
  otherwise exit 2.
- `--scene NAME`: repeatable; one section per scene (scene file, two state
  dumps and whether they agree, advice, the §4 table with its fixed header,
  the TEST_ONLY result). Without it one `<scene>` section is printed.
- `--blocked-by-image`: short form: the read-only look and the reason. Does
  not combine with `--scene`.

Full form sections: provenance (commit, Weston version, kernel, image),
capability data used and whether it equals the xcheck, scenes, commands
(`<board>` is the only host placeholder), unit states before and after,
display capture (`not captured`), not measured.

The unfilled output passes `sh scripts/check-doc-tags.sh` and
`sh scripts/check-no-farm-ids.sh`; run both again after filling it in. The
generator writes nothing itself: redirect to a file (the test uses
`$TMPDIR`, never `docs/`). Test: `sh scripts/wp5-trial-page-skeleton.test.sh`.
