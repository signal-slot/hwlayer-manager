# afbc-modifier-pick

Picks, per plane, an AFBC modifier that the CPU encoder
(`crates/composition-drm/examples/afbc_probe/afbc.rs`) can build, from a
plane listing printed by `probe.rs` or `props.rs`.

    python3 -I scripts/afbc-modifier-pick.py [--all] [LISTING|-]

Output, one line per plane (`--all`: one PICK per accepted format/modifier):

    PICK plane=<id> type=<t> format=<fourcc> modifier=0x... (<decoded>)
    NONE plane=<id> type=<t> reason=...

Exit 0 on output, 1 if no plane line was found, 2 on bad arguments.

## Input

- `probe.rs`: the compact `formats (N):` lines (modifiers only on the formats
  that carry one) and the later `IN_FORMATS (N): FOURCC:0xMOD ...` lines. When
  both exist for a plane, `IN_FORMATS` wins; the compact line can be truncated
  to the first modifiers.
- `props.rs` prints only `IN_FORMATS: N formats, M modifiers`, no pairs, so a
  props-only listing yields NONE (`no format list with modifiers`). Use a
  probe listing for picking; props is only read for the plane type.

## Rules (the `RULES` table in the script, cites afbc.rs)

| Item | Accepted | Refused |
|---|---|---|
| vendor/type | Arm AFBC (`0x08` vendor, type 0) | everything else (linear, Rockchip `0x0b`, Arm MISC) |
| block size | 16x16 (1), 32x8 (2) | 64x4 (3), 32x8\|64x4 (4), others |
| flags | YTR (bit 4), SPARSE (6), CBR (7) | SPLIT (5), TILED (8), SC (9), DB (10), BCH (11), USM (12) |
| unknown bits | none | refused |
| formats | XR24, AR24, XB24, AB24 | all others (XR30, NV12, ...) |

Preference: 16x16, then SPARSE, then no YTR, then no CBR, then format order
XR24, AR24, XB24, AB24.

`scripts/afbc-modifier-pick.test.sh` checks the table against the constants
in afbc.rs when run from a checkout, so a drift of afbc.rs fails the test.

## Known listing result

The RK3572 listing in
`scripts/testdata/afbc-modifier-pick/rk3572-ok3572-c-probe-raw-2026-12-14.txt`
gives a PICK for the Overlay planes (32x8 + SPARSE, `0x...42`) and NONE for
Primary and Cursor planes (linear only). Its `0x...22` modifier is SPLIT and
refused. This is a statement about that listing, not a board measurement.

## Test

    bash scripts/afbc-modifier-pick.test.sh

Fixtures in `scripts/afbc-modifier-pick-fixtures/` are synthetic and carry no
address or host name. The RK3572 listing above is a recorded one (see
`scripts/testdata/afbc-modifier-pick/README.md`); the test checks the
result given above on it.
