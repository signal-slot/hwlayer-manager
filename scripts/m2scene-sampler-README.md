# m2scene-sampler.sh

Session adapter for `board-metrics-run.sh -s`. It samples the `m2scene`
process every 0.1 s instead of the runner's default of 1 s, and also records
its peak resident memory (`VmHWM`), which `proc-sample.sh` does not read.
POSIX `sh`, busybox compatible. It needs `cat`, `cut`, `dirname`, `sed`,
`sleep` (with fractions of a second) and what `proc-sample.sh` needs.

    sh m2scene-sampler.sh -p PID -i INTERVAL_S -n SECONDS -l LABEL > runs/LABEL.proc

These are the arguments `board-metrics-run.sh` passes. `-i` is accepted and
ignored: the interval is always 0.1 s, and `-n` times 10 is the sample limit
of `proc-sample.sh`.

## Where it must be

The adapter finds both its helper and its output directory next to itself
(the directory of `$0`):

    SESSION_DIR/m2scene-sampler.sh
    SESSION_DIR/proc-sample.sh
    SESSION_DIR/board-metrics-run.sh
    SESSION_DIR/runs/                  the runner's -o directory

So copy it into the session directory and run the runner with `-o runs`. The
directory must be named `runs`; with another `-o` the `.hwm` files go
elsewhere or are not written. Do not run it from `scripts/`.

    cd SESSION_DIR
    sh board-metrics-run.sh -b ./m2scene -o runs -s ./m2scene-sampler.sh -- --device /dev/dri/cardN

## What it does

1. If `PID` is not `m2scene` (the `timeout` wrapper), it waits up to about 2 s
   for an `m2scene` child, listed in `/proc/PID/task/PID/children`, and samples
   that. Without one it samples `PID` itself.
2. It runs `proc-sample.sh` on that process every 0.1 s.
3. In parallel it writes `VmHWM` every 0.1 s to `runs/LABEL.hwm`.

It ends when the sampled process is gone.

## Output

Standard output (the runner's `runs/LABEL.proc`): one
`# adapter: sampled pid=P comm=C` line, then the output of
[`proc-sample.sh`](proc-sample-README.md). Check `comm=m2scene`: another or an
empty name means the figures are not those of `m2scene`. An empty `comm=`
means the process had already exited, for example on a refused scene.

`runs/LABEL.hwm`:

    HWM t=1000.50 vmhwm_kib=8604

`t=` is the first field of `/proc/uptime`. The file is empty when the process
exited before the first read. A peak reached after the last read is missed.

## Test

    sh scripts/m2scene-sampler.test.sh

Host only, with a stub script named `m2scene` under `timeout`, directly and
through `board-metrics-run.sh`. It runs with the host's `sh` and, when
installed, again with busybox `sh` and busybox tools (else it prints
`skip: busybox not installed`). Not a board result.
