# /proc CPU time and RSS: resolution and meaning (source note)

Method note behind the CPU and memory figures of the board-side
performance work (SoW §10, open issue X-04). It is a reading of
documentation and kernel source, dated 2026-11-29. It contains no
measurement.

**Scope.** This page says nothing about M1, M2 or M3. The figures it
supports sit outside the milestones.

Evidence tags: **read from source** means read in the file named; **inferred**
means a conclusion drawn from what was read. Nothing here is observed.

## References

Kernel ref: mainline tag v6.12. A board kernel may differ; compare against
its own tree before relying on a detail.

- https://github.com/torvalds/linux/blob/v6.12/fs/proc/array.c (`do_task_stat`)
- https://github.com/torvalds/linux/blob/v6.12/fs/proc/task_mmu.c (`task_mem`, `task_statm`, smaps code)
- https://github.com/torvalds/linux/blob/v6.12/kernel/sched/cputime.c (`task_cputime_adjusted`, `cputime_adjust`)
- proc(5) is an index on man7.org (man-pages 6.19); the fields are on
  https://man7.org/linux/man-pages/man5/proc_pid_stat.5.html and
  https://man7.org/linux/man-pages/man5/proc_pid_status.5.html.
  **read from source:** utime (14) and stime (15) are "measured in clock
  ticks (divide by sysconf(_SC_CLK_TCK))" and utime includes guest time;
  rss (24) is in pages and "inaccurate; see /proc/pid/statm"; VmRSS is "the
  sum of RssAnon, RssFile, and RssShmem" and also "inaccurate"; RssShmem
  covers SysV shm, tmpfs mappings and shared anonymous mappings. The man page
  never says USER_HZ. The statm page, which explains "inaccurate", was **not
  read yet**.

Fetch note: raw.githubusercontent.com answered 429 for `array.c` and
`task_mmu.c`, so they were read via the github.com blob view (`task_mmu.c`
only to about line 1000). No line numbers: blank lines were dropped.
The sampler is `scripts/proc-sample.sh`; this page does not depend on it.

## utime and stime (fields 14 and 15 of /proc/PID/stat)

- **read from source:** `do_task_stat` calls `thread_group_cputime_adjusted()`
  when `whole` is set (`/proc/PID/stat`) and `task_cputime_adjusted()` for a
  single thread (`/proc/PID/task/TID/stat`). So the PID file sums all threads
  of the process, living threads and, through the signal struct, exited ones.
- **read from source:** both values are nanoseconds (u64) inside the kernel
  and are printed through `nsec_to_clock_t()`, i.e. as clock ticks of
  USER_HZ. They are not gated by the ptrace `permitted` check.
- **inferred:** USER_HZ is an ABI constant, normally 100, so one printed unit
  is 10 ms (inferred). The printed value is truncated to whole ticks, so a single read
  has 10 ms (inferred) granularity regardless of the kernel's CONFIG_HZ.
- **inferred:** a run using 2% of one core for 5 s is 10 ticks; one tick of
  quantisation is 10% of that figure. CPU time of a few percent is therefore
  coarse for a 5 to 10 s window.

## Tick-based versus precise accounting

- **read from source:** without `CONFIG_VIRT_CPU_ACCOUNTING_NATIVE`,
  `task_cputime_adjusted` builds a `task_cputime` from the tick counters
  (`p->utime`, `p->stime`) and `p->se.sum_exec_runtime`, then calls
  `cputime_adjust`. That function keeps the precise total `rtime`
  (`sum_exec_runtime`) and splits it by the tick ratio:
  `stime = mul_u64_u64_div_u64(stime, rtime, stime + utime)`, with the rest
  as utime. If one tick counter is zero, all of `rtime` goes to the other.
- **read from source:** the result is forced monotonic against
  `prev_cputime` (`stime` and `utime` never decrease) and
  `utime + stime == rtime` after adjustment, unless the previous sum is
  already at or above `rtime`.
- **inferred:** so the total (utime + stime) follows the scheduler's
  nanosecond runtime, while the split between user and system is only as good
  as the tick sampling. Report the sum; treat the user/system split as
  approximate. The sum is still printed in 10 ms (inferred) units.
- **read from source:** with the tick path, `account_process_tick` adds
  `TICK_NSEC` to the user or system counter of whatever was running at the
  timer tick. With `CONFIG_VIRT_CPU_ACCOUNTING_GEN` on a CPU where vtime is
  enabled, time is accounted from `sched_clock()` deltas at user/kernel
  transitions and flushed in `TICK_NSEC` chunks; `task_cputime()` adds the
  not yet flushed part, and `task_cputime_adjusted` then uses
  `task_sched_runtime(p)` for `rtime`.
- **inferred:** GEN accounting normally applies only to `nohz_full` CPUs, so
  the tick path is the likely one on a stock board; read the board's config
  rather than assume.
- **read from source:** with `CONFIG_IRQ_TIME_ACCOUNTING`, irq time is removed
  from task tick accounting.

## VmRSS in /proc/PID/status

- **read from source:** `task_mem` computes
  `total_rss = anon + file + shmem` from `get_mm_counter()` of
  `MM_ANONPAGES`, `MM_FILEPAGES` and `MM_SHMEMPAGES`, and prints it as
  `VmRSS` (pages shifted to kB), plus `RssAnon`, `RssFile`, `RssShmem`
  separately. `VmHWM` is the high-water mark.
- **read from source:** field 24 of `/proc/PID/stat` is
  `get_mm_rss(mm)` in pages, with no conversion in `do_task_stat`. The
  definition of `get_mm_rss` itself was **not read yet**.
- **read from source:** `/proc/PID/statm` computes shared as file + shmem and
  resident as shared + anon.
- **inferred:** a GEM or dumb buffer mmapped by the process counts only for
  resident pages in its page tables. Shmem-backed GEM objects would show as
  `RssShmem`; CMA-backed dumb buffers may show as `RssFile` or not at all
  (PFN mappings carry no struct page). Which holds per board is not read yet.
- **inferred:** VmRSS counts a shared page in full in every process mapping
  it, so it overstates the process's own share.

## Why it is not PSS

- **read from source:** PSS is computed only in the smaps code of
  `task_mmu.c` (`struct mem_size_stats`, `smaps_account`), by dividing each
  page by its map count (`pss /= mapcount`), and is reached through
  `/proc/PID/smaps` and `smaps_rollup` under `CONFIG_PROC_PAGE_MONITOR`.
  `task_mem` reads no such field. The `smaps_rollup` handlers were **not read
  yet** (the rendering was cut off).
- **inferred:** RSS is the right quantity for "resident pages this process
  has mapped" and the wrong one for "memory this process costs the system".
  It is cheap to read and good for a before/after or run-to-run comparison of
  the same binary; it is not a system memory cost and must not be quoted as
  one.

## What a 1 s sample over a 5 to 10 s run can resolve

- **inferred:** a 5 to 10 s run gives 5 to 10 samples. CPU time is
  cumulative, so the run's CPU is the last minus the first sample, with error
  of at most one tick (10 ms, inferred) at each end, plus sampling-phase jitter. Divided
  by wall time, a 5 s run resolves CPU share to about 0.2 to 0.4 percentage
  points of one core, and the usable precision is worse because of the
  tick-based split above.
- **inferred:** per-second deltas are 0 to 100 ticks per core and quantised
  to 1 %; they show a gross trend (startup versus steady state) but not
  per-frame cost. At 60 Hz (inferred) one second holds 60 frames, so nothing below a
  second, and nothing per frame, can be resolved.
- **inferred:** RSS sampled once per second can miss a peak shorter than the
  interval. `VmHWM` in the same file gives the peak at the end of the run and
  is the better figure for a maximum; per-second RSS shows the shape only.
- **inferred:** the file vanishes at exit, so the last sample precedes exit
  by up to one interval and misses the final CPU.

## Open

Tick versus vtime accounting per board, the RSS class of the scene's
buffers, `get_mm_rss`, `smaps_rollup` and proc_pid_statm(5): not read yet.
