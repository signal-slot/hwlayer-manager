# out-fence-timing-summary

`python3 -I scripts/out-fence-timing-summary.py FILE` summarises the
`out_fence_timing` records that `drm-harness out-fence-timing` prints (format:
`tools/drm-harness/src/outfence_timing.rs`, `Sample::record`). Python 3
standard library only.

**It reports numbers only and judges nothing.** It does not decide whether an
out-fence came before, with or after the page flip in the kernel: that order is
not visible from user space. The times are those at which user space saw each
file descriptor become readable, so `fence_minus_flip_ns` is an observation of
wake-up timing, not of kernel ordering. The `VERDICT` line is copied as found
and is the harness's own statement; this script does not recompute it.

## Input

Lines starting with `out_fence_timing ` are records. Lines starting with
`VERDICT out-fence-timing` give the verdict (the last one counts). All other
lines (display-guard output, exit codes, `out_fence_timing_summary`,
`out_fence_timing_output`) are ignored. Optional fields the harness leaves out
(for example `t_fence_readable_ns` when no fence was seen) may be absent.
Required: `frame`, `out_fence`, `fence_at_commit`, `same_wakeup`,
`release_fence`. Numeric fields must be integers, `yes/no` fields `yes` or
`no`, `release_fence` `yes`, `no` or `none`.

## Output (stable, one line each)

```
frames N
out_fence yes=N no=N
fence_at_commit yes=N
same_wakeup yes=N no=N
release_fence yes=N no=N none=N
fence_minus_flip_ns all n=N min=X median=X max=X
fence_minus_flip_ns excl_fence_at_commit n=N min=X median=X max=X
flip_readable_minus_kernel_ns n=N min=X median=X max=X
VERDICT out-fence-timing PASS|FAIL|BLOCKED <reason>   (or: VERDICT none)
```

- `fence_minus_flip_ns all`: frames with `out_fence=yes` that carry
  `fence_minus_flip_ns`. `excl_fence_at_commit` drops those with
  `fence_at_commit=yes` (frame 0 is a blocking modeset).
- `flip_readable_minus_kernel_ns`: `t_flip_readable_ns - t_flip_kernel_ns` over
  records that have both.
- The median of an even count is the upper middle element, as in the
  harness's own summary record.
- With no values the statistics read `n=0 min=none median=none max=none`.

## Exit status

0 success; 1 no record, or a malformed record (`file:line: ...` on stderr);
2 usage error or unreadable file.

## Test

`sh scripts/out-fence-timing-summary.test.sh`, with synthetic fixtures (invented
numbers, marked as such, no board data) in
`scripts/testdata/out-fence-timing-summary/`.
