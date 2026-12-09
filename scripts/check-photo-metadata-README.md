# check-photo-metadata

Fails if a photograph under `docs/` carries identifying metadata. The text
checks (`check-no-board-secrets.sh`) cannot see inside images.

    sh scripts/check-photo-metadata.sh [PATH...]     # default: docs/
    python3 -I scripts/check-photo-metadata.py --strip IN OUT
    sh scripts/check-photo-metadata.test.sh          # self-test

Checked: every `*.jpg`, `*.jpeg`, `*.png` under the given files or directories.

- JPEG EXIF (APP1): any GPS IFD tag; Artist, Copyright, HostComputer,
  CameraOwnerName, BodySerialNumber, LensSerialNumber, CameraSerialNumber;
  a maker note containing the text "serial" followed by an identifier
  (best effort, text only; binary maker-note serials are not decoded).
- JPEG XMP (APP1): serial-number, owner, host, creator, rights, Artist,
  Copyright and GPS properties with a value.
- JPEG comments (COM): only those mentioning serial, host name, GPS, an IPv4
  address, `/dev/`, artist, copyright or owner.
- PNG: `eXIf` chunk (as EXIF), XMP in `iTXt`, text chunks keyed Author,
  Artist, Copyright, Serial*, Host*, Owner*, GPS*.
- A file that cannot be parsed is a finding.

Not checked: other APPn segments (ICC, Photoshop IRB, MPF) beyond what
`--strip` removes; EXIF thumbnails; pixels. Other metadata such as camera
model or timestamps is allowed.

Output: `file: where: field` per finding, exit 1; `OK (N image(s))`, exit 0;
exit 2 for usage errors.

`--strip` writes a copy without APP1..APP15 and COM segments (APP0 JFIF and
APP14 Adobe are kept), or for PNG without eXIf/tEXt/iTXt/zTXt chunks. The
image data is copied unchanged, nothing is re-encoded. IN and OUT must differ.
Strip a photo, then check the copy, then commit the copy.
