# board-scenarios

`scripts/board-scenarios.sh` runs rows A1-A6 of
[`docs/board-scenarios.md`](../docs/board-scenarios.md) (SoW §10) on a Linux
board that has no compositor. It drives the `drm-harness` binary
(`tools/drm-harness`, built for the board) once or twice per row, judges the
harness's records and writes one result file per row. POSIX `sh`.

The runner has been used on other Linux DRM boards; see
[`docs/linux-board-scenarios.md`](../docs/linux-board-scenarios.md) for the
method and the dated results. Those runs are portability evidence and never
count toward M1, M2 or M3. This README records no result.

## Usage

```
scripts/board-scenarios.sh [options] HARNESS
```

`HARNESS` is the path of the drm-harness binary on the machine that runs the
script. It must be executable. The board and how to reach it come from the
lease of the board item; the script itself knows no address, user or host.
It runs where the board's DRM device is, so it is copied there and run there.

| Option | Meaning |
| --- | --- |
| `--out DIR` | Result directory. Default `/tmp/board-scenarios`. |
| `--rows LIST` | Comma-separated rows to run. Default `A1,A2,A3,A4,A5,A6`. Others get `NOT-RUN`. A row other than A1-A6 is a usage error. |
| `--hold SECS` | A2 steady-state hold. Default 10. A2 frames = `SECS * FPS`. |
| `--fps N` | Refresh rate assumed for A2. Default 60. It is assumed, not read from the sink. |
| `--frames N` | A2 frame count; overrides `--hold`/`--fps`. |
| `--seconds N` | How long each picture is held in A1, A3, A4, A5, A6. Default 3. A hold that a picture is taken 20 s or more into needs 25 or more. A5 and A6 use it too; A5 runs 1 s unless this is given. |
| `--loss NAME` | A6: how the harness loses the display, `master` or `disable`. Default: the harness's (`master`). |
| `--pause SECS` | A3: how long the screen is held between the signal and the restart. Default: the `--seconds` value. |
| `--allow-drops N` | Dropped frames A2 may report. Default 0. |
| `--stop-wait N` | Seconds to wait for a signalled run (and for a first commit) before giving up. Default 10. The environment variable `BOARD_SCENARIOS_START_WAIT=N` sets the wait for a first record (A3's first commit, the hold-start record, A6's first commit) apart from it; all waits poll the run's log every 0.1 s, none is a fixed sleep. The FILL run's wait for its `hold` record, which comes only after all the frames, restarts at every new record: it times out only after that many seconds of silence in the log, not of total time. |
| `--trace` | Pass `--trace FILE` to every harness run, run the harness's `trace-check FILE` on it (strict parse) and compare its counts with the harness's own records. A mismatch or parse failure fails the row. The per-row comparisons are listed in the script header. |
| `--modeset-compare changed\|drawing` | Row A5 only: the hook is called with `PICTURE_MODESET_COMPARE` set to this value, so a hook that judges pictures (see [`picture-hook-README.md`](picture-hook-README.md)) compares the A5 picture that way. No other row sets it. The script itself judges nothing from it. |
| `--provoke` | Opt-in, off by default. After the rows, one extra run per selected row A4 and A6 with `--trace --provoke`: A4 `revoke --provoke pending-loss` must trace a `dropped` line with reason `device_lost`; A6 `recovery --provoke latch-timeout` must trace a `latch_timeout` line. Each must exit 0 with `VERDICT PASS` and a trace that `trace-check` parses. Prints `PROVOKE NAME RESULT host_start=.. host_end=.. host_seconds=..`, writes `OUT/PROVOKE-NAME/`, and a FAIL makes the exit status 1. With `--hook` the provoked runs also call it, with ROW `provoke-pending-loss` or `provoke-latch-timeout` (see Hook phases). |
| `--provoke-only` | Skips every row A1-A6 (no `ROW` lines, `--rows` ignored) and runs only the provoked runs asked for with `--provoke`, `--provoke-replaced` and `--provoke-caps-changed`, each as if its row were selected. Results, trace checks and `--hook` calls are as for those flags; a FAIL still makes the exit status 1. Exit 2 with a message if none of the three is given. |
| `--provoke-replaced`, `--provoke-caps-changed` | Opt-in, off by default, independent of `--provoke`. With row A1 selected, one extra `--source master --trace F --provoke replaced two-planes` or `--provoke caps-changed two-planes` run each (the harness's wrapper-injected triggers). `replaced` follows the harness's `provoke trigger=replaced outcome=` record: `dropped_replaced` needs a `dropped` line with reason `replaced`; `commit_err_busy` (a board refusing the second commit) is PASS, noted as observed (`note: observed: ...` in `result.txt`), and needs a `commit_err`; any other outcome without a `dropped_replaced` line FAILs. `caps-changed` needs at least one `caps_changed` line. Reporting is as for `--provoke` (`PROVOKE replaced|caps-changed ...`, `VERDICT provoke-replaced|provoke-caps-changed`, `OUT/PROVOKE-NAME/`). With `--hook` the ROW is `provoke-replaced` or `provoke-caps-changed`; phases `hold-start` (first `commit` record) and `hold-end`, no `after`. A picture verdict needs `ROW.json` EXPECT files with those names. |
| `--precompose` | Opt-in, off by default: the one-plane pre-composition variants of rows A1-A6 ([`docs/board-scenarios.md`](../docs/board-scenarios.md) §6). Every harness run of rows A1-A6 (the A3 restarts included) gets `--precompose`; the provoked runs do not (the harness refuses `--precompose` with `--provoke`). The rows are judged as without it, plus the log and trace evidence of §6.5: see [Pre-composition](#pre-composition---precompose). Without the option the harness is called as before. |
| `--max-compositions N` | Opt-in, needs `--precompose` or `--precompose-fill`: `1` or `2`. Every `--precompose` run of rows A1-A6, and the FILL run, gets `--max-compositions N` (`Engine::set_max_compositions`). With `2` each such `VERDICT` (row A5's `modeset` included) must carry the harness's `max-compositions 2: 1 composition in A frames, 2 in B frames` (or `no frame composed`), else the row FAILs; evidence `precompose: max-compositions=2 one=A two=B`. See [Pre-composition](#pre-composition---precompose). |
| `--precompose-fill` | Opt-in, off by default, independent of `--rows`: after the rows and the provoked runs, one `precompose-fill --source master --seconds N` run (the stopped-producer row), reported as row `FILL`. See [Stopped producer](#stopped-producer---precompose-fill). |
| `--fill-frames N` | With `--precompose-fill` only: frames of the FILL run (`--frames N` to the harness; default the harness's 120). |
| `--device PATH` | Passed to the harness unchanged. |
| `--connector NAME` | Passed to the harness unchanged. |
| `--profile NAME` | Passed to the harness unchanged (`generic`, `imx95`, `imx8mp`). |
| `--palette NAME` | Scene colours, passed unchanged to every harness run of every row (A1-A6, the A3 restart, the provoked and caps runs): `harness` (the harness's own colours, the default) or `camera` (below full scale, for a camera that clips). The name is written as one line to `OUT/palette` (`harness` when the option is not given). Without the option the harness is called as before. The harness refuses an unknown name; the script only refuses characters other than `a-z`, `0-9` and `-`. |
| `--hook CMD` | Command called as `CMD ROW PHASE [LABEL]` around each hold, so the caller can take a camera or KVM picture (see below). Its failure is only noted. |
| `--` | End of options. |

The numeric options must be numbers. An unknown option, row or loss name, a
missing or non-executable `HARNESS`, or a non-number is a usage error (exit 2).

## What it runs

| Row | Name | Harness run | PASS when |
| --- | --- | --- | --- |
| A1 | startup | `two-planes` with `--source master`, then `--source kernel-lease` | exit 0, `VERDICT PASS`, at least one `commit`, every commit has `latency_us`, a `lease` record for kernel-lease, whose first line the evidence of the row carries (`kernel-lease: lease route=.. lessee=.. ..`) |
| A2 | steady-state | `rotate --frames N --buffers 3` | `VERDICT PASS`, presented == frames, dropped <= `--allow-drops`, releases == 2*(presented-1)+2*dropped and > 0, no order violations |
| A3 | stop-restart | long `two-planes`, SIGTERM once the first commit is seen; separately SIGKILL; then A1's master check again after each | each run exits within `--stop-wait` with an expected status, the restart passes. The SIGTERM run's own log is judged with the same check as every other row's: a harness that handles SIGTERM prints `VERDICT two-planes PASS ..; stopped by SIGTERM or SIGINT ..` and exits 0, and that must be the PASS. A `143` with no `VERDICT` at all (a harness with no SIGTERM handler, which has nothing to print) stays accepted and is noted in the evidence; a SIGKILL run prints no `VERDICT` and is judged by its status alone |
| A4 | lease-loss | `revoke --source kernel-lease` | `VERDICT PASS`, `DeviceLost` on the first attempt, `device_lost_events=1`, nothing busy, no outputs or planes after, no commit after `before_revoke` |
| A5 | modeset | `modeset --source master` | commits on the current mode, switches to the first other mode that passes TEST_ONLY, re-plans, commits, restores. `VERDICT PASS`, at least one `commit step=modeset-after` and each latched, `modeset_result` restored= the original mode. `VERDICT BLOCKED` (exit 3, connector offers one mode) gives `BLOCKED` |
| A6 | display-recovery | `recovery --source master [--loss NAME]` (commits, loses the display, checks the engine reports it and holds no buffer, then a new run commits) | `VERDICT PASS`, `reported=true`, `not_released=-`, `relatched >= 1`, `crtc_active_end=true`, commits before and after all latched, none of the first run after the loss, a `resources` record |

The script never starts or stops a display manager and never touches DRM,
udev or seat configuration. Stop the compositor yourself before the run and
restore it afterwards. The A5 mode switch and the A6 CRTC off are commits of
the harness on the device it was given, undone before it exits. Only
`--source master` and `kernel-lease` are used.

### Host time

Every row records `host_start=` and `host_end=` (UTC, ISO-8601) and
`host_seconds=` (whole seconds, from the host clock) in its `result.txt`,
whatever the result, and prints
`ROW name RESULT host_start=.. host_end=.. host_seconds=..` on standard
output. Use these for the host time of a run.

### Pre-composition (`--precompose`)

With `--precompose` the harness registers the bottom layer's buffers
engine-writable, puts the layer above in the compose mask and commits with
the CPU blender when the output has too few planes; its `VERDICT` reason then
ends with `composed N (layer 1 into layer 0, P pixels)`, or with
`precompose: no composition, the frames fit the planes` when every frame got
planes (`tools/drm-harness/src/precompose.rs`). On top of each row's own
checks:

- Every run that prints a `VERDICT` (all but the SIGKILLed A3 run and a 143
  without one) must say `composed N` with N >= 1, else the row FAILs with
  `NAME: not composed` (§6.5, check 2). Evidence: `precompose: composed=N`.
  A5 `BLOCKED` stays `BLOCKED`.
- A2: `rotate_result` carries `composed=` and `blend_releases=`. composed
  must equal presented + dropped (every committed frame was composed),
  blend_releases must equal composed, and releases must be
  `(presented-1) + dropped + blend_releases`: one plane per frame, and the
  blended buffer is released when the blend returns, not at a latch (§6.2,
  Releases). Evidence: `composed=N blend_releases=M`.
- With `--trace`: `trace-check`'s `compose` count must equal the `VERDICT`'s
  N for every run that prints one (§6.5, check 3, as one `compose` line per
  composed commit). Evidence: `trace: compose=N`.

A composed frame is a CPU-flattened framebuffer, not hardware composition: a
row that passes this way is portability evidence only and never counts toward
M1, M2 or M3. The picture leg of `board-regression.sh` cannot tell a
flattened frame from a two-plane one; these log and trace checks can. A host
(vkms) run is never a hardware result.

With `--max-compositions 2` as well, the engine may plan two compositions for
one frame. Rows A1-A6 have one engine-writable layer, so their frames get at
most one; the check only requires that the harness reports the counts
(`two=0` is the expected evidence for these rows, not a failure).

### Stopped producer (`--precompose-fill`)

One more harness run after the rows: `precompose-fill --source master
--seconds N [--frames F] [--max-compositions N] [--trace FILE]`
(`tools/drm-harness/README.md`). The producer of the bottom layer stops after
one frame; for F frames the engine fills one of two spares from a background
with `Engine::fill_buffer` and the moving overlay is presented over the
spare. Reported as row `FILL`: `FILL precompose-fill PASS|FAIL host_start=..
host_end=.. host_seconds=..` on standard output, `OUT/FILL/result.txt` and
`OUT/FILL/precompose-fill.log`. PASS needs exit 0, `VERDICT precompose-fill
PASS`, the `precompose-fill` record's `frames=` and `fills=` equal to the
`step` record's `frames=` (at least 1), every `commit` latched, and `composed
N` with N >= 1 in the `VERDICT` (as for a `--precompose` row: a run that
composed nothing is not a variant run); with `--trace`, `trace-check`'s
`compose` count must equal N and its `fill` count (`ev=fill` lines) must
equal the record's `fills=`. Evidence: `fill: frames=F fills=F composed=C
compositions=K`. A FAIL makes the exit status 1. With `--hook` the ROW is
`FILL`: `hold-start` at the `hold step=precompose-fill` record (after the
frames), `hold-end` at the exit. On an output with enough planes for both
layers nothing is composed and the row FAILs `not composed`, as rows A1-A6
do with `--precompose`. Like them it is CPU pre-composition, not hardware
composition, and never M1-M3 evidence.

### Trace check (`--trace`)

With `--trace` each harness run writes `FILE.trace` next to its log and the
script runs `HARNESS trace-check FILE` on it: a strict parse (a malformed
line fails the row) whose `commit`, `latched`, `dropped`, `released` and
`device_lost` counts are compared with the harness's own records of the same
run. The comparison per scenario (A1/A3 restart: commit and latched against
the `commit` records, no drops; A2: latched == presented, dropped, released;
A4: latched == frames before revoke (plus the `pre_revoke_hold frames=` record's frames when the hold ran), `device_lost` == `device_lost_events`;
A5: commit and latched; A6: commit >= records, latched == records with
`latency_us`; A3 TERM compares commit and latched and fails without the
`trace lines=` record; A3 KILL parses and needs the trace's commit count to be
at least the log's `commit` records, and a `trace lines=` record, if the log
has one (the killed harness normally writes none), must be at most the parsed
line count: the sink flushes every line and the record follows the last one, so
the file holds at least that many) is in the script header. When the log has the harness's `trace lines= failed=` record, lines
must equal the file's line count and failed must be 0. The format is in
[`docs/trace-format.md`](../docs/trace-format.md). BLOCKED rows are checked
too.

### Hook phases

`--hook` is called as `CMD ROW PHASE [LABEL]`. `hold-start` is called once
the hold is under way (the run's first `commit` record is seen), so the hook
may sleep and then take its picture; `hold-end` follows the end of the hold.
A5's `hold-start` comes with its first commit on the original mode, about 1 s
before the switch, so a picture taken 20 s in shows the second mode only if
`--seconds` is 25 or more. A1 and A3 pass a label (source, or signal); A3 also has `post-stop-start` /
`post-stop-end` and `restart-start` / `restart-end`; A6 calls the hold phases
twice, before the loss and after the recovery. The header of the script lists
every phase by row.

A4 also has `before-revoke`, called when the harness prints its
`before_revoke` record: both planes are on screen then, and the revoke
follows at once, so the hook should take its picture without a delay (a
20 s delay lands after the revoke). A4's `hold-start` now comes with the
harness's `hold` record, after the revoke, so it shows the screen the revoke
left; `before-revoke` always comes first. To give a slow
KVM time, with `--hook` set A4's revoke run gets `--pre-revoke-ms N`, a harness
hold after `before_revoke` and before the revoke. `N` is the environment
variable `A4_PRE_REVOKE_MS`, default 3000; a non-number is a usage error (exit
2). Without `--hook` the option is not passed. 3000 ms is a default chosen from
the KVM lag seen on the NanoPC-T6 and the RPi5, not a measured requirement. The
hold adds `N` ms to A4's wall time (before the `--seconds` hold) and, with
`--trace`, extra commit, latched and released events.

## Where it writes

Only below `--out` (default `/tmp/board-scenarios`, on the board when run
there). Per row `OUT/ROW/`:

- `result.txt`: first line `SCENARIO <name> PASS|FAIL|BLOCKED|NOT-RUN`, then
  evidence lines, then `failed: ...` lines;
- the raw harness records as `*.log` (with `--trace`, also `*.trace` and
  `*.trace-check`).

Nothing else is written; the script does not write to the repository.

## Output and exit codes

One `ROW name RESULT` line per row on standard output (`A1 startup PASS`).

| Exit | Meaning |
| --- | --- |
| 0 | every selected row PASS |
| 1 | a row FAILed |
| 2 | usage error |
| 3 | no FAIL, but a selected row is BLOCKED or NOT-RUN |

## Test

```
sh scripts/board-scenarios.test.sh
```

[`scripts/board-scenarios.test.sh`](board-scenarios.test.sh) is a host test
against a mocked `drm-harness` (a fake executable printing canned records in
the harness's format, chosen by `MOCK_*` variables). It needs no board and no
DRM device and never runs the script on hardware.

## See also

- [`docs/board-scenarios.md`](../docs/board-scenarios.md): the SoW §10
  scenarios and how each row would be run.
- [`docs/linux-board-scenarios.md`](../docs/linux-board-scenarios.md): the
  runner on other Linux boards, method and dated results.

### Hook phases in the provoked runs

With `--provoke --hook CMD`, each provoked run calls `CMD ROW PHASE` (no
LABEL) with ROW `provoke-pending-loss` (row A4's run) or
`provoke-latch-timeout` (row A6's run): `hold-start` once the hold is under
way (pending-loss: the harness's `hold` record, after the loss, so the
screen shows what the pending frame left; latch-timeout: the first
`commit` record), `hold-end` after the run exits, and for pending-loss one
`after` call last. A failing hook is only noted (a `note:` line in
`OUT/PROVOKE-NAME/result.txt`) and never fails the run, as in rows A1-A6.
Without `--hook` the runs are unchanged. For judging the pending-loss
picture, `scenario-expect.py` has a `pending-loss` scene.
