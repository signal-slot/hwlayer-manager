# check-no-sweep-frames.sh

Host-only check that no generated sweep frame file is committed.

    scripts/check-no-sweep-frames.sh [PATH...]

Without arguments it checks `git ls-files`; with arguments it checks those
paths (used by the test). Exit 0 clean (`NO-SWEEP-FRAMES OK`), 1 found (each
path printed), 2 usage.

Flagged, by file name anywhere in the tree (read from
`tools/liftoff-crosscheck/src/sweep.rs` and its README):

- `<topology>.<origin>.<family>.<chunk>.xcheck`
- `<topology>.<origin>.<family>.<index>.s<16 hex>.<model>.xcheck`

with family `fill|zperm|fmt|scale|tie|alpha0|rand`. Board runs keep generated
frames in `$TMPDIR` and record only their sha256 and the generator command.

Exception: files directly in `tools/liftoff-crosscheck/findings/` (hand-picked
findings, e.g. `imx95-observed.observed.fill.0002.s952efad51700068f.full.xcheck`,
which collide with the pattern). The hand-made frames, topologies, fixtures and
`scripts/testdata` match nothing.

Test: `bash scripts/check-no-sweep-frames.test.sh`.
