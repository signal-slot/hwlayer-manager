# afbc-crosscheck

`sh scripts/afbc-crosscheck.test.sh` cross-checks two independent AFBC
implementations on the host: the Rust encoder behind
`crates/composition-drm/examples/afbc_probe` and the Python reference decoder
`scripts/afbc-decode.py`.

1. It runs `cargo run -p composition-drm --example afbc_probe -- --dump-buffer DIR`
   (host-only: no DRM device is opened) with `DIR` under `$TMPDIR`. This writes
   `<case>.afbc` and `<case>.json` (width, height, format, modifier, pitch,
   offset, size, pattern) for 13 built-in cases: 16x16 and 32x8; plain, SPARSE,
   SPARSE+YTR; quadrants and solid; two odd sizes (50x38, 70x21) that need
   padding; XB24 and AB24 channel orders.
2. It decodes each file with `afbc-decode.py` and compares every pixel with the
   documented pattern: top left red, top right green, bottom left blue, bottom
   right white (split rounded down to superblock boundaries, at least one
   superblock in), or magenta for `solid`. The expectation is written in the
   test, not taken from the encoder.
3. It prints `CROSSCHECK ok|FAIL <case> ...` per case and
   `CROSSCHECK-VERDICT PASS: N cases` or `CROSSCHECK-VERDICT FAIL`. Exit 0 on
   pass, 1 on any difference or a failed dump; `SKIP: cargo missing` (or
   python3), exit 0, when a tool is absent.

What it does not check: the subblock order. Every superblock of these pictures
is one colour, so the result does not depend on it. The encoder's table
(`afbc.rs`, 16x16: `2 1 14 13 / 3 0 15 12 / 4 7 8 11 / 5 6 9 10`; 32x8:
column pairs) and the decoder's table (`afbc-decode.py` `ORDER`, 16x16:
`0 1 4 5 / 3 2 7 6 / 12 13 8 9 / 15 14 11 10`) differ, and both are tagged
**inferred**; it is settled only by a board still of `Content::SubblockIndex`
or the Arm specification. YTR is only a modifier flag here (uncompressed
subblocks are not colour-transformed). Compressed subblocks, SPLIT and TILED
are not covered.

`--dump-buffer` is documented in the `afbc_probe.rs` header; its host test is
`cargo test -p composition-drm --example afbc_probe`.
