# out-fence-timing-summary.py

Summarises `drm-harness out-fence-timing` logs, one block per log. Python 3,
standard library only. Numbers only; it judges nothing and says nothing about
M1, M2 or M3.

    python3 -I scripts/out-fence-timing-summary.py LOG [LOG...]

## Input

`out_fence_timing ...` records are read as `key=value` fields **by name**,
never by position; unknown fields are ignored, so fields appended at the end
keep working. The `VERDICT out-fence-timing ...` line is echoed (`VERDICT none`
if absent). Required per record: `frame`, `same_wakeup`, `release_fence`, and
`fence_minus_flip_ns` when `out_fence` is `yes`.

## Output, per log

- `frames N`: records excluding frame 0 (the modeset).
- `same_wakeup yes=N` over those frames.
- `fence_minus_flip_ns n= min= median= p99= max=` (median is the upper middle
  element, as in the harness summary; p99 is nearest rank).
- `release_missing N`: frames whose `release_fence` is not `yes`.
- If any record carries `kernel_fence_minus_flip_ns` (value `none` =
  unavailable): its min/median/p99/max and `frames_with_value N`. Otherwise
  `kernel timestamp: not measured`.

## Exit codes

0 ok; 1 no records or a malformed record (`file:line` on stderr; other logs
are still summarised); 2 usage or unreadable file.

## Test

    sh scripts/out-fence-timing-summary.test.sh

Runs the two NanoPC-T6 logs under `docs/fences/out-fence-nanopc-t6-2026-12-12/`
and synthetic fixtures in `scripts/testdata/out-fence-timing-summary/`.
