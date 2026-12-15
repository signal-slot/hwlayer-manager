# liftoff-frame-variant.sh

Writes an opt-in copy of a liftoff-crosscheck frame file (`.xcheck`), as the board runs need them (the `comp/` copies under `docs/liftoff-board-*`). Nothing else is changed: frames, topology and comments are copied as they are.

## Usage

```sh
scripts/liftoff-frame-variant.sh [--comp] [--modeset] [--edge strict|clip|accept] IN.xcheck OUT.xcheck
```

- `--comp`: inserts `liftoff-composition-layer on`.
- `--modeset`: inserts `liftoff-modeset on` (the TEST_ONLY modeset opt-in for an inactive CRTC; the Rust reader may not know it on every tip).
- `--edge RULE`: rewrites the `edge=` field of the `profile` line (adds it if absent).
- At least one of the three is required. The directive lines go right after the `origin` line, each once, followed by one comment line naming the variant (`# Variant copy (liftoff-frame-variant.sh): ...`). The comment is placed first, then `liftoff-composition-layer`, then `liftoff-modeset`.

## Refusals (exit 2, nothing written)

- IN or OUT does not end in `.xcheck`; IN does not exist.
- OUT is IN (same path or same file, e.g. a link).
- IN has no `origin` line.
- IN already holds `liftoff-composition-layer` (with `--comp`) or `liftoff-modeset` (with `--modeset`).
- `--edge` with a value other than strict, clip, accept, or with no `profile` line in IN.
- No variant asked for, unknown option, wrong argument count.

## Test

`scripts/liftoff-frame-variant.test.sh` (fixtures in `$TMPDIR`): `--comp` on `frames/board/nanopc-t6-rk3588.xcheck` equals `docs/liftoff-board-nanopc-t6-2026-12-14-b/nanopc-t6-rk3588-comp.xcheck` except comment lines; all directives and refusals. The reader check is skipped: `liftoff-crosscheck` has no parse-only subcommand for frame files.
