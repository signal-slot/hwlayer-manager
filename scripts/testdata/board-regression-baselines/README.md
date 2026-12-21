# board-regression-baselines

Recorded baselines read by two host self-tests. They are copies of
committed board-regression baselines whose run pages were later superseded
and removed from `docs/` (2026-12-21); the copies are unchanged except that
their comment lines now name the removed paths with the commit that still
holds them (`3ec4792b:docs/...`). **The self-tests are host self-tests, not
hardware results.**

- `rpi5-2026-12-12.baseline`: Raspberry Pi 5 (BCM2712, vc4), capture kvm,
  observed 2026-12-12. Read by `scripts/board-regression-rpi5-compare.test.sh`,
  which compares a synthetic judged run with it.
- `ok3572-c-2026-12-12.baseline`: Forlinx OK3572-C (RK3572, VOP2), capture
  none, observed 2026-12-12. Read by
  `scripts/board-regression-rk3572-kvm.test.sh`.

The current baseline of each board is the one next to its latest page in
`docs/board-regression/`; these two are kept only as fixed test inputs.
