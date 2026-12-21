# liftoff-frame-variant

Recorded input of `scripts/liftoff-frame-variant.test.sh`.

- `nanopc-t6-rk3588-comp.xcheck`: the hand-made `comp` copy of
  `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck` used in the
  NanoPC-T6 fixed-harness session of 2026-12-14 (page
  `3ec4792b:docs/liftoff-board-nanopc-t6-2026-12-14-b.md`). It was committed as
  `docs/liftoff-board-nanopc-t6-2026-12-14-b/nanopc-t6-rk3588-comp.xcheck` and
  moved here unchanged when that session's page and raw files were removed
  from `docs/` (2026-12-21). The test checks that `liftoff-frame-variant.sh --comp` gives
  the same frames, comment lines aside.
