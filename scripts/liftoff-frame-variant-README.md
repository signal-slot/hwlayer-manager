# liftoff-frame-variant.sh

Writes an opt-in copy of a liftoff-crosscheck frame file (`.xcheck`), as the board runs need them (the `comp/` copies under `docs/liftoff-board-*`). Nothing else is changed: frames, topology and comments are copied as they are.

## Usage

```sh
scripts/liftoff-frame-variant.sh [--comp [--comp-modifier 0xHEX]] [--modeset] [--apply-repeat N] [--edge strict|clip|accept] [--blend premul] [--crtc ID] IN.xcheck OUT.xcheck
```

- `--comp`: inserts `liftoff-composition-layer on`.
- `--comp-modifier 0xHEX`: with `--comp`, also inserts `liftoff-composition-modifier 0xHEX` (lead L-d, the opt-in AFBC composition buffer; syntax and allowed values in `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md` "Composition modifier"). `0x` and 1-16 hex digits; the value itself is checked by the driver, not here. It alone does not count as a variant and needs `--comp` (the driver refuses the modifier without the composition layer). Line order: `liftoff-composition-layer`, `liftoff-composition-modifier`, `liftoff-modeset`.
- `--modeset`: inserts `liftoff-modeset on` (the TEST_ONLY modeset opt-in for an inactive CRTC; the Rust reader may not know it on every tip).
- `--apply-repeat N`: inserts `liftoff-apply-repeat N` (driver_real only: per-frame apply median and spread over N repeats, spec in `PROTOCOL-real.md`). N is decimal, 1 to 1000, no leading zero. Each frame then does 1 + N full searches, so size N with the frame count and `--timeout-ns` in mind. Line order: `liftoff-composition-layer`, `liftoff-composition-modifier`, `liftoff-modeset`, `liftoff-apply-repeat`.
- `--edge RULE`: rewrites the `edge=` field of the `profile` line (adds it if absent).
- `--blend premul`: rewrites `blend=` to `blend=premul` on every `layer` line that has one (`opaque`, `coverage` or `premul`; the frame grammar writes `blend=` on every layer). The rule is the same for every pixel format: the format is not looked at, so layers in formats without alpha (XR24) become `premul` too. Reason: on a plane without a `pixel blend mode` property libliftoff only accepts a layer whose blend is the plane default (premultiplied), and without an alpha channel `premul` and `opaque` draw the same. The point is to lift that mask on such planes (LTDC on the STM32MP257F-DK). The variant is a different test input: do not compare its verdicts with the original as if the blend were unchanged. Only `premul` is accepted.
- `--crtc ID`: rewrites the CRTC/output id: the id of the single `output` line and the `output=` of every `frame` line (frame grammar in `c/PROTOCOL.md`; the `plane ... outputs=` mask is the output's order, not its id, so planes are left alone). ID is decimal, 1 to 4294967295. Use: `calibration/scaled-range.xcheck` is on CRTC 1, the NanoPC-T6 (RK3588) has no CRTC 1 (5 frames `skipped:unknown-output`); `--crtc 81` makes the copy that was made by hand on 2026-12-15 (`docs/liftoff-board-nanopc-t6-2026-12-15-leads/scaled-range-crtc81.xcheck`) apart from its comment. The source file is not changed. Combines with every other option.
- At least one of the six is required. The directive lines go right after the `origin` line, each once, followed by one comment line naming the variant (`# Variant copy (liftoff-frame-variant.sh): ...`). The comment is placed first, then `liftoff-composition-layer`, then `liftoff-modeset`.

## Refusals (exit 2, nothing written)

- IN or OUT does not end in `.xcheck`; IN does not exist.
- OUT is IN (same path or same file, e.g. a link).
- IN has no `origin` line.
- IN already holds `liftoff-composition-layer` (with `--comp`) or `liftoff-modeset` (with `--modeset`).
- `--apply-repeat` with a value that is not a decimal count in 1..1000, or with IN already holding `liftoff-apply-repeat`.
- `--blend` with a value other than premul, or with no `layer ... blend=` line in IN.
- `--edge` with a value other than strict, clip, accept, or with no `profile` line in IN.
- `--comp-modifier` without `--comp`, with a value that is not `0x` plus 1-16 hex digits, or with IN already holding `liftoff-composition-modifier`.
- `--crtc` with a value that is not a decimal id in 1..4294967295, or with an IN that does not have exactly one `output` line.
- No variant asked for, unknown option, wrong argument count.

## Test

`scripts/liftoff-frame-variant.test.sh` (fixtures in `$TMPDIR`): `--comp` on `frames/board/nanopc-t6-rk3588.xcheck` equals `docs/liftoff-board-nanopc-t6-2026-12-14-b/nanopc-t6-rk3588-comp.xcheck` except comment lines; all directives and refusals. The test script has no reader check: `liftoff-crosscheck` has no parse-only subcommand for frame files. Checked by hand: a premul variant of `frames/board/stm32mp257f-dk.xcheck` is read by `liftoff_crosscheck::xcheck::read` (a throwaway integration test, not committed).

`--crtc 81` on `calibration/scaled-range.xcheck`: no frame or output line still names CRTC 1, only output ids differ; bad ids are refused.

The `premul` and `--modeset` cases are in the test (`--modeset --blend premul` on the same file).
