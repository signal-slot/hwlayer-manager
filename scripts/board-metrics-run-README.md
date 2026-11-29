# board-metrics-run.sh

Bounded repeat runs of `m2scene --profile generic` on a board, with dated
logs. POSIX sh, busybox-compatible. These are board figures outside the
milestones; they say nothing about M1, M2 or M3.

## Usage

    board-metrics-run.sh -b M2SCENE_BIN -o OUTDIR [-r REPEATS] [-f FRAMES]
                         [-t TIMEOUT_S] [-s SAMPLER] [-- extra m2scene args]

Defaults: REPEATS 3, FRAMES 300, TIMEOUT_S 120, SAMPLER `proc-sample.sh`
next to this script (used only if it is a readable file). Each run is
`timeout TIMEOUT_S M2SCENE_BIN --profile generic --frames FRAMES <extra>`.

The sampler is called as
`sh SAMPLER -p PID -i 1 -n TIMEOUT_S -l run-k > OUTDIR/run-k.proc`, the
real interface in `proc-sample-README.md`. PID is the m2scene process; `-n`
is a maximum sample count, so with a 1 s interval it equals TIMEOUT_S. The
sampler ends when the PID is gone or after `-n` samples, and the script waits
for it after m2scene exits. Its stdout (`# date:`, `RUN`, `METRIC` lines) is
the `.proc` file.

## Output layout

- `OUTDIR/run-k.log`: `# date:` (UTC), `# cmd:`, then stdout and stderr of
  m2scene (the `CETRACE v=1` lines and the RESULT line).
- `OUTDIR/run-k.proc`: sampler stdout, if a sampler ran.
- `OUTDIR/summary.txt`: one line per run, `run k: exit N ...`.

## Exit codes

- 0: all runs exited 0.
- 2: m2scene exited 2 (not DRM master). Recorded as
  `run k: exit 2 (not DRM master; nothing stopped)`; remaining repeats are
  skipped.
- 124: a run timed out; recorded, later repeats still run.
- other: the first non-zero m2scene code. 64: usage error.

## Safety

The script never kills or stops any process except its own children. It
does not stop a display server or any other DRM holder to become DRM
master: if the device is held, m2scene exits 2 and that is the result. It
never touches udev, seat or vkms and never uses sudo.

## Test

`timeout 60 sh scripts/board-metrics-run.test.sh` uses stub binaries only.
