# Verdin AM62P (tidss) recorded KMS data

Observed 2026-12-14, driver `tidss`, planes 31 (primary) and 41 (overlay),
CRTC 38. Copies of `tools/liftoff-crosscheck/fixtures/am62p-verdin-2026-12-14.probe.txt`
(`probe-2026-12-14.txt`) and of the raw dump of the same session
(`probe-raw-2026-12-14.dump`; not `.txt` so that `fence_presence_recorded`
does not look for a row in docs/fences/property-presence.md). zpos reads
`mutable boolean` 0 and 1 because the drm crate types a 0..1 range as Boolean.
