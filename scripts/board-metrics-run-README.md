# board-metrics-run.sh

Bounded repeat runs of `m2scene --profile generic` on a board, with dated
logs. POSIX sh, busybox-compatible. These are board figures outside the
milestones; they say nothing about M1, M2 or M3.

## Usage

    board-metrics-run.sh -b M2SCENE_BIN -o OUTDIR [-r REPEATS] [-f FRAMES]
                         [-t TIMEOUT_S] [-s SAMPLER] [-g STATEFILE]
                         [-d DISPLAY_GUARD] [-- extra m2scene args]

Defaults: REPEATS 3, FRAMES 300, TIMEOUT_S 120, SAMPLER `proc-sample.sh`
next to this script (used only if it is a readable file). Each run is
`timeout TIMEOUT_S M2SCENE_BIN --profile generic --frames FRAMES <extra>`.

### Guarded mode (`-g STATEFILE`, opt-in)

Off by default: without `-g` the script stops nothing and its outputs are
unchanged. `-g STATEFILE` (absolute path under `/tmp`, no `..`) turns on the
display-guard around the whole set of repeats, once, not per run.
`-d DISPLAY_GUARD` names `display-guard.sh` (default: next to this script).

1. `sh DISPLAY_GUARD stop STATEFILE` stops the active display units
   (e.g. `weston-graphical-session.service`, `seatd-weston.service`; the
   list lives in `display-guard.sh`). Its output goes to `OUTDIR/restore.log`
   and `summary.txt` gets `display-guard: stopped N unit(s)`,
   `display-guard: none` or `display-guard: no-systemd`.
2. All repeats run as usual.
3. After the last run, and on every early exit (exit 2, stop failure,
   SIGINT, SIGTERM, SIGHUP), `sh DISPLAY_GUARD restore STATEFILE` runs, then
   `systemctl is-active` is checked for each unit in STATEFILE and appended
   to `restore.log` as `is-active <unit>: <state>`. `summary.txt` gets
   `display-guard: restore ok` or `display-guard: restore FAILED`.

If stop fails, the runs are skipped, restore still runs, the summary says
`display-guard: stop FAILED` and the exit code is 70. In guarded mode an
m2scene exit 2 is recorded as
`run k: exit 2 (not DRM master; display units were stopped by -g)`.

The sampler is called as
`sh SAMPLER -p PID -i 1 -n TIMEOUT_S -l run-k > OUTDIR/run-k.proc`, the
real interface in `proc-sample-README.md`. PID is the m2scene process (see
below); `-n`
is a maximum sample count, so with a 1 s interval it equals TIMEOUT_S. The
sampler ends when the PID is gone or after `-n` samples, and the script waits
for it after m2scene exits. Its stdout (`# date:`, `RUN`, `METRIC` lines) is
the `.proc` file.

### Finding the m2scene process

m2scene is the process whose `comm` is the file name of `M2SCENE_BIN` (first
15 characters): the child of `timeout`, or the started process itself where
`timeout` execs in place (busybox). Children come from
`/proc/PID/task/PID/children`; if that file is missing or empty (a kernel
without `CONFIG_PROC_CHILDREN` has none), from the `PPid:` lines of
`/proc/*/status`. The runner waits up to about 2 s for it.

If it is still not found, the sampler gets the last child seen, or else the
`timeout` wrapper, and a `.proc` file with output ends with

    # runner: no m2scene process found; sampler given pid=P comm=C, not m2scene's figures

Do not use CPU or RSS of such a file. A sampler that prints its own
`# adapter: sampled pid=P comm=C` line (`m2scene-sampler.sh`) searches again;
then that line counts and the runner adds none.

`M2SCENE_PROC_ROOT` replaces `/proc` for this lookup only. It is for the host
test; leave it unset on a board.

## Output layout

- `OUTDIR/run-k.log`: `# date:` (UTC), `# cmd:`, then stdout and stderr of
  m2scene (the `CETRACE v=1` lines and the RESULT line).
- `OUTDIR/run-k.proc`: sampler stdout, if a sampler ran.
- `OUTDIR/summary.txt`: one line per run, `run k: exit N ...`; in guarded
  mode also the `display-guard: ...` lines.
- `OUTDIR/restore.log`: guarded mode only: display-guard stop and restore
  output and the `is-active <unit>: <state>` lines.

## Exit codes

- 0: all runs exited 0.
- 2: m2scene exited 2 (not DRM master). Recorded as
  `run k: exit 2 (not DRM master; nothing stopped)`; remaining repeats are
  skipped.
- 124: a run timed out; recorded, later repeats still run.
- other: the first non-zero m2scene code. 64: usage error.
- 70 (guarded mode only): stop failed, restore failed or a unit is not
  active again, whatever m2scene returned (the code `display-guard.sh run`
  uses). After SIGINT/SIGTERM/SIGHUP the exit is 130/143/129, or 70 if the
  restore failed.

## Safety

Without `-g` the script never kills or stops any process except its own
children and does not stop a display server or any other DRM holder: if the
device is held, m2scene exits 2 and that is the result. With `-g` it stops
only the units `display-guard.sh` found active and lists, only for the
duration of the runs, and always restores them and checks with
`systemctl is-active` (also on errors and signals); a unit that does not
come back is exit 70. It never enables, disables or masks units, never
touches udev, seat or vkms, and never uses sudo (run it as a user that may
manage the units).

## Test

`timeout 60 sh scripts/board-metrics-run.test.sh` uses stub binaries and a stub `systemctl` only, including the guarded cases.
