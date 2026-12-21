# out-fence-timing-summary.py

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Summarises `drm-harness out-fence-timing` logs, one block per log. Python 3,
standard library only. It reports numbers only and judges nothing: the order
inside the kernel (page-flip event versus out-fence signal) is not visible
from user space, and `same_wakeup=yes` is only the resolution limit of the
poll method (`tools/drm-harness/src/outfence_timing.rs`). It says nothing
about M1, M2 or M3; figures from it are portability evidence only.

    python3 -I scripts/out-fence-timing-summary.py LOG [LOG...]

## Input

`out_fence_timing ...` records are read as `key=value` fields **by name**,
never by position; unknown fields are ignored, so fields appended at the end
keep working. The `VERDICT out-fence-timing ...` line is echoed (`VERDICT none`
if absent). Other lines (display-guard output, exit codes, the harness's own
`out_fence_timing_summary`) are ignored. Required per record: `frame`,
`out_fence`, `fence_at_commit`, `same_wakeup` (each `yes`/`no`) and
`release_fence` (`yes`/`no`/`none`). `fence_minus_flip_ns`,
`t_flip_readable_ns` and `t_flip_kernel_ns` are optional: the harness leaves
them out when the flip or the fence was not seen (a FAIL run); such a frame
is left out of the figures that need the value.

## Output, per log

- `frames N`: records excluding frame 0 (the modeset).
- `same_wakeup yes=N` over those frames.
- `fence_minus_flip_ns n= min= median= p99= max=` (median is the upper middle
  element, as in the harness summary; p99 is nearest rank).
- `release_missing N`: frames whose `release_fence` is not `yes`.
- If any record carries `kernel_fence_minus_flip_ns` (value `none` =
  unavailable): its min/median/p99/max and `frames_with_value N`. Otherwise
  `kernel timestamp: not measured`.

Then, over every record (frame 0 included):

- `records N`.
- `out_fence yes=N no=N`.
- `fence_at_commit yes=N` (frame 0 is a blocking modeset, so normally 1).
- `same_wakeup_all yes=N no=N`.
- `release_fence yes=N no=N none=N`.
- `fence_minus_flip_ns_all n= min= median= p99= max=`: frames with
  `out_fence=yes` and a value.
- `fence_minus_flip_ns_not_at_commit n= ...`: the same, without the frames
  with `fence_at_commit=yes`.
- `flip_readable_minus_kernel_ns n= ...`: `t_flip_readable_ns -
  t_flip_kernel_ns` (the poll wakeup minus the event's own vblank time),
  signed and reported as is; which vblank instant a driver stamps is not
  something this script can see.

Last, the `VERDICT out-fence-timing ...` line as found, or `VERDICT none`.
The lines and their order are stable; new lines are only added before the
`VERDICT` line.

## Exit codes

0 ok; 1 no records or a malformed record (`file:line` on stderr; other logs
are still summarised); 2 usage or unreadable file.

## Test

    sh scripts/out-fence-timing-summary.test.sh

Runs the two recorded NanoPC-T6 logs and the synthetic fixtures in
`scripts/testdata/out-fence-timing-summary/` (that directory's README says
where the recorded logs come from). Each synthetic fixture's first line marks
it as synthetic: hand-written, not board data.
