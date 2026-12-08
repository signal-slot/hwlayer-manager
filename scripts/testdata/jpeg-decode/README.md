# jpeg_decode test fixtures (2026-12-08)

Used by `scripts/jpeg_decode.test.sh`. All synthetic; no camera or KVM
capture, no board data. Standard library only (no Pillow).

- `encode.py`: a tiny baseline JPEG encoder for tests only. It writes the
  pictures at test time into a mktemp directory: solid colours, a two-colour
  split and a gradient; 4:4:4, 4:2:2, 4:2:0 or grayscale; optional restart
  interval (DRI / RSTn); one interleaved scan or one scan per component; and
  header-only files with another SOF type (`--sof 2` progressive, `--sof 9`
  arithmetic, `--sof 3` lossless) for the rejection tests. Its zigzag order is
  computed, not copied from the decoder, and its Huffman tables are built
  from the picture's symbol counts, so the two do not share tables.
- `check.py`: decodes a file with `scripts/jpeg_decode.py` and compares
  every pixel with the pattern it was encoded from, within a tolerance.

Run: `sh scripts/jpeg_decode.test.sh`.
