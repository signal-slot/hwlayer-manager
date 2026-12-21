# out-fence-timing-summary

Inputs of `scripts/out-fence-timing-summary.test.sh`.

- `nanopc-t6-2026-12-12-harness.log`, `nanopc-t6-2026-12-12-harness-2.log`:
  the two `drm-harness out-fence-timing` series (300 and 600 frames) of the
  NanoPC-T6 (RK3588, VOP2) board run of 2026-12-12 (observed 2026-12-12, page
  `docs/fences/out-fence-nanopc-t6-2026-12-12.md`). They were committed as
  `docs/fences/out-fence-nanopc-t6-2026-12-12/harness.log` and `harness-2.log`
  and moved here unchanged when the raw run files were removed from `docs/`
  (2026-12-21). The test checks that the summary of each agrees with the
  page's summary lines. It is a statement about those logs, not a new board
  measurement.
- Every `.txt` file is a synthetic fixture: its first line says so
  (hand-written, not board data). A `.expected` file is the exact output of
  the summary for the `.txt` file of the same name.
