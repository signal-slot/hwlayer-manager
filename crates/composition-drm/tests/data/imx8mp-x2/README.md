# Armadillo-X2 (i.MX8M Plus, imx-lcdifv3) recorded KMS data

Board: Atmark Techno Armadillo-X2, display card driver `imx-drm`, kernel
`6.12.105-0-at`, HDMI-A connected at 1920x1080@60 on CRTC 37; the LVDS
connector is disconnected and its CRTC 34 inactive. Observed 2026-11-28, no
display manager or compositor running. Copied unchanged from
`docs/platform-capabilities.md` (i.MX8M Plus section) (already scrubbed with
`scripts/scrub-kms-dump.py`); `soc.txt` and the picture files are not copied.
See `docs/imx8mp-x2-board.md`.

| File | Source file | Content |
| --- | --- | --- |
| `probe-raw-2026-11-28.txt` | `probe-card1.txt` | `probe --raw` summary plus the raw KMS view. Loadable by `common::recorded`. |
| `props-2026-11-28.txt` | `props-card1.txt` | every KMS property with id, flags and value |
| `sweep-crtc37-2026-11-28.txt`, `sweep-crtc34-2026-11-28.txt` | `sweep-crtc*.txt` | TEST_ONLY sweep per CRTC |
| `sweep-plane-commit-testonly-crtc37-2026-11-28.txt` | same name | TEST_ONLY plane commits |
| `sweep-scale-crtc37-2026-11-28.txt` | same name | TEST_ONLY scale ladder |
