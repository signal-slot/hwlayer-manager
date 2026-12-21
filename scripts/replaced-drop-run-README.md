# replaced-drop-run.sh

One board session for an engine `dropped reason=replaced` trace line
(SoW §10-4e, open-issues X-03). Runs ON the board (POSIX sh,
busybox-compatible) and writes everything into the output directory. Why the
second run gives the drop when the first cannot is explained in
[docs/replaced-drop-route-source.md](../docs/replaced-drop-route-source.md).

    sh replaced-drop-run.sh [--device PATH] [--connector NAME] \
      [--profile NAME] [--seconds N] ./drm-harness OUT

`--device`, `--connector` and `--profile` are passed to the harness
unchanged when given, as `board-scenarios.sh` passes them. `--seconds`
(default 3) is how long each picture is held. The harness needs DRM master
(`--source master`), so stop the compositor first, as for
`board-scenarios.sh` (for example with `display-guard.sh stop`, then
`restore` afterwards). The script itself stops and restores nothing.

## Runs

Both runs use `--source master --seconds N --trace OUT/<name>.trace`. The
script then runs `drm-harness trace-check` on each trace file.

1. `provoke-replaced`: `--provoke replaced two-planes`. This is the old
   route: two commits back to back with the harness's replace claim. A
   driver that refuses the second nonblocking commit gives
   `outcome=commit_err_busy` and no drop. vc4 on the RPi5 and reTerminal,
   and rockchip on the NanoPC-T6, did this in
   `3ec4792b:docs/linux-board-scenarios-2026-11-28.md`.
2. `replaced-gate`: the opt-in `replaced-gate` scenario. A frame is held
   on a harness readiness token in software and never reaches DRM. The
   engine's readiness timeout withdraws it, and later a declared failure
   withdraws a second one. Each gives `dropped reason=replaced` and a
   `released` line for the gated buffer. A last frame must then latch.

## Output

- `<name>.log`: the harness output (records and `VERDICT`).
- `<name>.trace`: the CETRACE file.
- `<name>.trace-check`: the `TRACE <type> <n>` counts. A parse error goes
  to `<name>.trace-check.err`.
- `exit-status.txt`: one `<name> <status>` line per harness run.
- `result.txt`: also printed on stdout. It has a header line, and for each
  run a `RUN` line with its trace counts (`commit_ok commit_err latched
  released dropped dropped_replaced dropped_device_lost`) and a `VERDICT`
  line:
  - `VERDICT provoke-replaced PASS outcome=<word>` when the harness
    exited 0, `trace-check` parsed the trace, the harness's
    `trace lines= failed=0` record is there, and the outcome is
    `dropped_replaced` (with at least one `dropped_replaced` line) or
    `commit_err_busy` (with at least one `commit_err` line). Otherwise
    `FAIL` with the reasons.
  - `VERDICT replaced-gate PASS dropped_replaced=<n>` when the harness
    exited 0 with `VERDICT replaced-gate PASS`, both
    `replaced_gate route=timeout|failed` records say
    `outcome=dropped_replaced` and `reached_drm=no`, `trace-check`
    parsed the trace with at least 2 `dropped_replaced` lines, and the
    harness reported `failed=0`. Otherwise `FAIL` with the reasons.

Exit status: 0 when `replaced-gate` PASSes, 1 when it FAILs, 2 for a usage
error. A usage error runs nothing. The `provoke-replaced` verdict is
recorded but does not change the exit status, because either board answer
is data.

The logs hold the device and connector names. Run
`scripts/redact-board-log.sh` on them before you commit them.

## Test

    bash scripts/replaced-drop-run.test.sh

This uses a fake harness that is passed by path. It checks the call order
and the options passed on, both verdicts and the counts, the failure cases
and the usage errors. It also checks that the script holds no address, user
name or device path.
