# strip-photo-meta

Removes metadata from JPEG and PNG photographs before they are committed
(for example under `docs/m3-am62p/`). Python 3 standard library only.

    python3 -I scripts/strip-photo-meta.py [--check] FILE...

- JPEG: drops APP1 (EXIF, XMP), APP2-APP13, APP15 and COM. Keeps APP0, APP14
  and all other segments. Everything from SOS on is copied unchanged.
- PNG: drops tEXt, zTXt, iTXt, eXIf and tIME. Other chunks are kept byte for byte.
- The format is detected from the magic bytes. Image data is never re-encoded.
- Without `--check` files are rewritten in place (temp file, then `os.replace`)
  and `STRIPPED <file> <n> removed` or `CLEAN <file>` is printed.
- With `--check` nothing changes; `HAS-META <file> <n>` is printed instead of STRIPPED.

Exit codes: 0 ok, 1 `--check` found metadata, 2 unknown format, truncated
file or usage error.

Test: `sh scripts/strip-photo-meta.test.sh`. It builds tiny fixtures itself.
Not wired into any report script, runbook or CI.
