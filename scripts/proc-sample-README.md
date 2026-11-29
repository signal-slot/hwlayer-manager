# proc-sample.sh

Samples the CPU time and resident memory of one process from `/proc` and
prints dated `METRIC` lines. POSIX `sh`, busybox compatible. It needs only
`sed`, `sleep`, `date` and, optionally, `getconf`.

    sh scripts/proc-sample.sh -p PID [-i INTERVAL_S] [-n MAX_SAMPLES] [-r PROC_ROOT] [-l LABEL] [-o FILE]

| Option | Default | Meaning |
|---|---|---|
| `-p` | required | PID to sample |
| `-i` | 1 | seconds between samples (the `sleep` argument; fractions need a `sleep` that accepts them) |
| `-n` | 600 | hard upper bound on the number of samples |
| `-r` | `/proc` | proc root (a fake tree for tests) |
| `-l` | `proc` | label in the `RUN` line (no spaces) |
| `-o` | stdout | write the script's own lines to FILE; nothing of the sampled process goes there |

The loop ends when the PID's `stat` file is gone or after `-n` samples, so
it never runs unbounded. Exit 0 on a normal end. Exit 2 on bad options, or if
the PID does not exist at the start.

## dash

Works under dash and busybox `sh`. Numbers read from `/proc` are stripped of
leading zeros before any `$(( ))`, so `08` and `09` are not read as invalid
octal (the printed `value=` is the stripped number). With `-o FILE`, only the
script's own `# date:`, `RUN` and `METRIC` lines go to FILE; the sampled
process keeps its own stdout and stderr. The test runs under `sh` and, when
installed, under `dash` (else it prints `skip: dash not installed`).

## Output

    # date: 2026-11-29T12:00:00Z
    RUN label=m2scene pid=1234 interval_s=1 clk_tck=100
    METRIC name=cpu_utime_ticks unit=ticks value=150 t=1000.50
    METRIC name=cpu_stime_ticks unit=ticks value=50 t=1000.50
    METRIC name=rss_kib unit=KiB value=4096 t=1000.50
    ... (three lines per sample)
    METRIC name=cpu_total_ms unit=ms value=120 samples=5
    METRIC name=rss_max_kib unit=KiB value=4300 samples=5

The `METRIC` fields (`name=`, `unit=`, `value=`) follow the lines in
`trace-to-metrics-README.md`. The `# date:` line is UTC. If `getconf CLK_TCK`
is missing, 100 is used; the `RUN` line then carries `clk_tck_source=fallback`
and a `# note:` line says so.

## Units

- `t=` is the first field of `/proc/uptime`, in seconds.
- `cpu_utime_ticks`, `cpu_stime_ticks`: fields 14 and 15 of `PID/stat`,
  cumulative, in clock ticks (`clk_tck` per second). They are read after the
  last `)`, so a `comm` with spaces or `)` works.
- `rss_kib`: `VmRSS` of `PID/status`, in KiB. A process without a `VmRSS`
  line (zombie) gives 0.
- `cpu_total_ms`: (utime + stime at the last sample - at the first sample)
  x 1000 / `clk_tck`. It is the CPU used in the sampled window, not since
  process start.
- `rss_max_kib`: the largest `rss_kib` seen. A peak between two samples is
  missed.

## Not measured

- No per-thread data; only the process totals of `stat`.
- No GPU, CMA or display memory; only the process's own resident pages.
- RSS is not PSS: pages shared with other processes are counted in full.
- Resolution is one clock tick (10 ms at 100 Hz) and one interval.
- Children are not included (`cutime` and `cstime` are ignored).

## Example

    ./m2scene --profile generic >run.log 2>&1 &
    sh scripts/proc-sample.sh -p $! -i 0.5 -l m2scene-run1 >proc-run1.txt
    wait

## Test

    timeout 60 sh scripts/proc-sample.test.sh

It uses a fake proc root and one live `sleep 1`. Every call runs under
`timeout 20`.
