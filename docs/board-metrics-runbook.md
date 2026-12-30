# Board metrics: session runbook

**These board figures sit outside the milestones. They say nothing about
M1, M2 or M3.** A session that follows this runbook does not pass or fail a
milestone, does not fill a cell of
[docs/m2-comparison-plan.md](m2-comparison-plan.md) §3, and is not the M3
AM62P regression. Every page it writes repeats this sentence.

This page is the ordered checklist for one board-metrics session on an idle
Linux DRM board in scope below. The definitions of the metrics are in
[docs/board-metrics.md](board-metrics.md); this page only says what to do,
in which order. It holds no board figure. Each step is tagged **read from
source** (code or docs of this repository) or **inferred** (a rule this
runbook sets, or a conclusion drawn from the sources).

Boards in scope for the first sessions (inferred, from the plan): Raspberry
Pi 5 (BCM2712, vc4), reTerminal (CM4, BCM2711, vc4), Raspberry Pi 4
(BCM2711, vc4) and STM32MP257F-DK (LTDC). RK3588 (NanoPC-T6, 2026-11-29 and
[2026-12-13](observed/rk3588-metrics-2026-12-13.md)) and RK3572 (OK3572-C,
2026-12-13, exit 2: weston holds DRM master) have since had sessions under
this runbook (read from source 2026-12-29). The guarded reruns, with `-g`
(hard rule 1), of the
[OK3572-C](observed/rk3572-ok3572-c-metrics-2026-12-14.md) and the
[STM32MP257F-DK](observed/stm32mp257-metrics-2026-12-14.md) were done on
2026-12-14 (read from source 2026-12-29, the two pages linked). The round of
2026-12-29 (plan #503) also covers the Luna SL1680 and the i.MX 8M Nano EVK,
as non-milestone portability boards (inferred 2026-12-29, from the plan).
Not in scope here: the i.MX95 and the Verdin AM62P, whose figures belong to
M1 and M3, and the other NXP boards, among them the Armadillo X2 (inferred
2026-12-29, from the plan).

## Hard rules (inferred: session rules of this plan)

Keep these through every step. If a step would break one, skip the step and
say so on the page.

1. **Exit 2 means stop; the one exception is the guarded mode** (inferred:
   session rules of this plan, amended 2026-12-13). `m2scene` exits 2 when it
   cannot become DRM master; it never stops other processes (read from
   source: [m2scene.rs](../crates/composition-drm/examples/m2scene.rs), the
   `DRM master unavailable` failure after `acquire_master_lock`). Without
   `-g`, the session must not stop, signal, restart or reconfigure another
   process to free the master: report the exit, the `VERDICT m2scene: FAIL
   DRM master unavailable ...` line and, if known, the holder (step 2); then
   go to step 10 (restore check) and step 12 (page).
   The only allowed way to free DRM master is the guarded mode of
   `board-metrics-run.sh` (`-g STATEFILE`, step 5). It stops only the display
   units that `display-guard.sh` lists
   ([scripts/display-guard-README.md](../scripts/display-guard-README.md);
   `weston-graphical-session.service` and `seatd-weston.service` are in that
   list), always restores them, and the session must confirm over ssh with
   `systemctl is-active <unit>` that each is active again (step 10). Nothing
   else may be stopped, signalled, restarted or reconfigured: no other
   service, no manual `systemctl stop`, no `kill`. On a board without
   `systemctl`, `display-guard.sh` handles the one listed init script,
   `S49weston` (recorded as `init.d/S49weston`), with its own `stop` and
   `start` (read from source:
   [display-guard.sh](../scripts/display-guard.sh), `INIT_CANDIDATES`).
   `systemctl is-active` does not exist there, so the check over ssh after the
   restore is `pidof weston`, which must find the process, and
   `sh drm-holders.sh`, to see who holds the card again
   ([scripts/drm-holders.sh](../scripts/drm-holders.sh); inferred). Do this
   before the session directory is removed (step 10). A guarded run that still
   exits 2 means stop too: no further stopping and no retry. Precedent
   (read from source): X-05 board regression stops and restores display
   units with `display-guard.sh`
   ([docs/board-regression.md](board-regression.md) §5).
2. **Only `/tmp` on the board.** Every file you copy or create on the board
   goes into one session directory under `/tmp`, removed at the end.
3. **No installs.** No package install, no `pip`, no new system files.
4. **No `vkms`, no udev, no seat.** Never load `vkms` or any module; never
   touch udev rules, logind or seat configuration.
5. **No identifiers in the repository.** Board addresses, host names,
   serial numbers, MAC addresses, UART paths and ssh targets never go into a
   file or a commit message
   ([scripts/check-no-board-secrets-README.md](../scripts/check-no-board-secrets-README.md),
   [scripts/check-no-farm-ids-README.md](../scripts/check-no-farm-ids-README.md)).
6. **No figure is invented.** A metric that has no source is written as
   "not measured" or "not available", never estimated.

## Helper scripts (read from source)

All of these exist at this commit. Each has a README next to it. The board
side scripts are POSIX sh and read-only; the host side scripts are Python 3
standard library only and run with `python3 -I`.

| Step | Where | Script |
|------|-------|--------|
| build | host | [scripts/cross-aarch64.sh](../scripts/cross-aarch64.sh) |
| display state | board | [scripts/display-state.sh](../scripts/display-state.sh), [scripts/drm-holders.sh](../scripts/drm-holders.sh), [scripts/drm-info.sh](../scripts/drm-info.sh) |
| display guard (only with `-g`, hard rule 1) | board | [scripts/display-guard.sh](../scripts/display-guard.sh), run by `board-metrics-run.sh -g` |
| run context | board | [scripts/cpu-clock-context.sh](../scripts/cpu-clock-context.sh) |
| repeat runs, CPU and RSS | board | [scripts/board-metrics-run.sh](../scripts/board-metrics-run.sh), [scripts/proc-sample.sh](../scripts/proc-sample.sh), [scripts/m2scene-sampler.sh](../scripts/m2scene-sampler.sh) |
| log check | host | [scripts/check-cetrace-log.sh](../scripts/check-cetrace-log.sh) |
| figures | host | [scripts/trace-to-metrics.py](../scripts/trace-to-metrics.py), [scripts/trace-extra-metrics.py](../scripts/trace-extra-metrics.py), [scripts/frame-interval-metrics.py](../scripts/frame-interval-metrics.py), [scripts/metrics-summary.py](../scripts/metrics-summary.py), [scripts/m2scene-run-summary.py](../scripts/m2scene-run-summary.py), [scripts/metrics-table.py](../scripts/metrics-table.py) |
| picture | host | [scripts/m2scene-expect.py](../scripts/m2scene-expect.py), [scripts/camera-check.py](../scripts/camera-check.py) |
| page | host | [scripts/metrics-page-skeleton.sh](../scripts/metrics-page-skeleton.sh), [scripts/check-metrics-page.sh](../scripts/check-metrics-page.sh), [scripts/check-observed-metrics-layout.sh](../scripts/check-observed-metrics-layout.sh) |

## Checklist

### 1. Prepare on the host (read from source)

- Check out the commit you will build and write its short SHA down; the page
  quotes it.
- Rehearse once without a device:
  `cargo run -p composition-drm --example m2scene -- --dry-run`. It prints
  the `RUN` line, the scene and the plan on a modelled topology. It is not a
  hardware result and its output is never quoted as a figure.
- Cross-build:
  `scripts/cross-aarch64.sh -p composition-drm --example m2scene`
  ([scripts/cross-aarch64-README.md](../scripts/cross-aarch64-README.md)).
  The script prints the executable path on stdout and fails unless `file`
  says `ARM aarch64`. Keep the `toolchain:` line for the page.

### 2. Record the display state first (read from source)

Before anything runs on the board, copy the board-side scripts of the table
above into one session directory under `/tmp` and save a "before" snapshot
there. All of these only read; none changes anything.

```sh
sh display-state.sh snapshot > before.txt
sh drm-holders.sh > holders-before.txt
sh drm-info.sh > drm-info.txt
```

- `display-state.sh` records the DRM holders by command name and the state
  of the usual display units
  ([scripts/display-state-README.md](../scripts/display-state-README.md)).
  Run it as the same user in both snapshots.
- `drm-info.sh` gives the kernel, driver per card, connectors and their
  modes, and the refresh if debugfs is already readable; otherwise it says
  `refresh=not available` and nothing is guessed
  ([scripts/drm-info-README.md](../scripts/drm-info-README.md)). Never mount
  debugfs for it.
- Note what the panel shows (text console, compositor picture, nothing).
- Record whether a display unit holds the master: copy `display-guard.sh`
  too and run `sh display-guard.sh detect` (it only lists active display
  units; it stops nothing). Decide on `-g` (inferred): use it only if a
  listed display unit is active and holds the master (an earlier exit 2, or
  `holders-before.txt`); otherwise run unguarded.

On a board without `systemctl`, `detect` prints `init.d/S49weston` when that
script is executable and `pidof weston` finds the process (read from source:
`detect` in [display-guard.sh](../scripts/display-guard.sh)).

If the board is reached over its console, read the console before anything is
sent to it, a key press included: a program may be running there (inferred).

This snapshot is what step 10 compares against. A board that is not idle (a
user session, a running demo, another program) is reported, not measured: stop,
keep the evidence in the raw directory and write the not-run page of step 12
(inferred). "Stop" means end the session: never stop the program that is using
the board, not even to get the record below.

**State record of a session that is not run** (inferred 2026-12-29). Before
leaving a board that is in use, record its observable state twice, at the start
and at the end of the look, by read-only means: the console output (read, with
nothing sent), a camera or KVM picture, and the process list and unit states
only if a login is already available. Save the two records as `before.txt` and
`after.txt` in `name=value` lines, in place of the snapshot above (keep one
already taken under another name). Values that change by nature (counters,
times) go in a separate raw file, not in these two. Then save the diff:

```sh
diff before.txt after.txt > compare.txt; echo "compare-exit=$?" >> compare.txt
```

### 3. Deploy (inferred)

- Copy the `m2scene` binary into the same session directory. Nothing else.
- Find the card that drives the panel from `drm-info.txt` (the connector
  with `status=connected`). Use that `/dev/dri/cardN` in every run.

### 4. Context of the run (read from source)

```sh
sh cpu-clock-context.sh > context.txt
```

It records the cpufreq governor, the frequencies and the thermal zones as
`CONTEXT` lines, with `not available` for anything unreadable
([scripts/cpu-clock-context-README.md](../scripts/cpu-clock-context-README.md)).
These are context, not figures.

### 5. Run the scene: three runs, 300 frames each (read from source)

`board-metrics-run.sh` runs `m2scene --profile generic` three times with
300 frames each, writes `run-K.log` (a `# cmd:` line, then stdout and stderr (read from source)
of `m2scene`) and `summary.txt`, and stops after a run that exits 2
([scripts/board-metrics-run-README.md](../scripts/board-metrics-run-README.md)).
`m2scene` prints its own `# date: YYYY-MM-DD` line, so the log is accepted
by `trace-to-metrics.py` without editing (read from source: `main()` in
[m2scene.rs](../crates/composition-drm/examples/m2scene.rs)).

**Sampler call (read from source).** `board-metrics-run.sh` starts its
sampler as `sh SAMPLER -p PID -i 1 -n TIMEOUT_S -l run-K`, with stdout
redirected to `runs/run-K.proc` and stderr discarded; `PID` is the `m2scene`
child of the `timeout` wrapper, found through `/proc/PID/task/PID/children`
or, without that file, through the `PPid:` lines of `/proc/*/status`; if none
is found, it can be the wrapper itself
([scripts/board-metrics-run.sh](../scripts/board-metrics-run.sh), the
`sh "$sampler"` line). `proc-sample.sh` accepts `-p -i -n -r -l` and `-o`
([scripts/proc-sample.sh](../scripts/proc-sample.sh), its `getopts` string
`p:i:n:r:l:o:`), so the default sampler works without an adapter, at one
sample per second. For finer sampling, and to be sure the `m2scene`
process and not its wrapper is sampled, pass the adapter
[scripts/m2scene-sampler.sh](../scripts/m2scene-sampler.sh) with `-s` (read
from source;
[scripts/m2scene-sampler-README.md](../scripts/m2scene-sampler-README.md)). It
takes the same `-p -i -n -l` arguments (`-i` is ignored), waits about 2 s for
the `m2scene` child, and runs `proc-sample.sh` on it every 0.1 s. It also
writes `VmHWM` to `runs/run-K.hwm`, which `proc-sample.sh` does not read. Copy
it into the session directory beside `proc-sample.sh` and
`board-metrics-run.sh`, and run from that directory. The adapter looks for
`proc-sample.sh` next to itself and by default writes the `.hwm` files to
`runs/` next to itself, so the scene runs use `-o runs`. The runner does not
tell the sampler its `-o` directory: for any other one, set
`M2SCENE_SAMPLER_OUT` to the same directory as `-o` (step 6), or the `.hwm`
files go to `runs/` and overwrite those already there (read from source:
[scripts/m2scene-sampler-README.md](../scripts/m2scene-sampler-README.md)).
Leave the variable unset for the scene runs.

```sh
cd /tmp/SESSION_DIR
sh board-metrics-run.sh -b ./m2scene -o runs -s ./m2scene-sampler.sh -- --device /dev/dri/cardN
echo "exit=$?" >> runs/summary.txt
```

**Guarded mode (hard rule 1; inferred).** Only when step 2 found a display
unit holding the master. Copy `display-guard.sh` into the session `/tmp`
directory as well, choose an absolute STATEFILE in that directory, and add
`-g STATEFILE` (`-d PATH` names `display-guard.sh`; the default is next to
the runner):

```sh
sh board-metrics-run.sh -g /tmp/SESSION_DIR/guard.state -d ./display-guard.sh -b ./m2scene -o runs -s ./m2scene-sampler.sh -- --device /dev/dri/cardN
echo "exit=$?" >> runs/summary.txt
```

The runner calls `display-guard.sh stop STATEFILE` once before the repeats
and `display-guard.sh restore STATEFILE` after them and on every exit path,
so the display units go down once per session, not per run. It writes
`runs/restore.log` (the `display-guard.sh` output and one
`is-active <unit>: <state>` line per recorded unit), and `summary.txt` gets
`display-guard: stopped <N> unit(s)` (or `none`, or `no-systemd`) and
`display-guard: restore ok` (or `restore FAILED`). On a board without
`systemctl`, `restore.log` has the `DISPLAY-GUARD` lines only, with no
`is-active` line (read from source: `guard_restore` in
[board-metrics-run.sh](../scripts/board-metrics-run.sh)). The session is on the
board without its display until the restore ends; keep the ssh and console
path open. The exit table below has the guarded rows.

With these commands the adapter writes into `runs/`, which the runner creates.
Omit `-s` to use `proc-sample.sh` directly; there is then no `.hwm` file.

Each `runs/run-K.proc` then holds `proc-sample.sh` output (`cpu_total_ms`,
`rss_max_kib`, per-sample lines;
[scripts/proc-sample-README.md](../scripts/proc-sample-README.md)). If a
`.proc` file is empty, record CPU and memory for that run as "not measured"
with the reason.
Before using CPU or RSS, check for `comm=m2scene` in the `.proc` file (without the adapter: no `# runner:` line).
More runs are fine (`-r`); fewer than three is not a
session.

After each run read `summary.txt` and the `VERDICT` line of the log:

| Exit | `VERDICT` | Meaning and next step |
|------|-----------|-----------------------|
| 0 | `DONE` | Good run. Continue. |
| 2 | `FAIL DRM master unavailable ...` | Hard rule 1: report and stop measuring. In guarded mode `summary.txt` says `run k: exit 2 (not DRM master; display units were stopped by -g)`: still stop, no retry, no more stopping; restore is done by the runner. |
| 2 | `FAIL cannot open ...`, or a usage message | Wrong device or arguments. Fix the command, not the board. |
| 1 | `FAIL ... no_plane layer=top reasons=0x10` | The board refuses the scene: step 6. |
| 1 | `FAIL ... no_plane` with `FORMAT` 0x2 in `reasons` | No plane takes an RGB `top`: step 6, YUV-top variant, if the board's only second plane takes no RGB. |
| 124 | none | The run hit the `-t` timeout. Report it; look at the last `CETRACE` lines. |
| 1 | any other `FAIL` | Report it as the result, with the log. |
| 70 | `display-guard: stop FAILED` or `restore FAILED` in `summary.txt`, or a unit not `active` in `restore.log` | Guarded mode only. A failed restore is a finding: recover the board over console or reset (without stopping anything else), confirm over ssh as in hard rule 1 (`systemctl is-active`, or `pidof weston` and `drm-holders.sh` without `systemctl`), and write it on the page. A failed stop: no runs were measured; check `restore.log`, restore, report. |

(read from source: `main()` and the failure paths of
[m2scene.rs](../crates/composition-drm/examples/m2scene.rs); exit 2 also
covers an unopenable device and bad arguments, so always read the `VERDICT`
line before deciding. `board-metrics-run.sh` writes every exit 2 as "not DRM
master", so the `VERDICT` line is the one to quote.)

### 6. If the scene is refused: a variant (read from source)

#### Plane alpha: `--plane-alpha`

`plan.no_plane ... reasons=0x10` means no plane can do the scene's plane
alpha on `top`. Report the refusal as the scene's result first, with the
`VERDICT` line. Then re-run the three runs into a separate directory, from the
session directory:

```sh
M2SCENE_SAMPLER_OUT=variant sh board-metrics-run.sh -b ./m2scene -o variant -s ./m2scene-sampler.sh -- --device /dev/dri/cardN --plane-alpha 0xffff
echo "exit=$?" >> variant/summary.txt
```

`M2SCENE_SAMPLER_OUT` must name the same directory as `-o`, so that the `.hwm`
files land in `variant/` and leave those in `runs/` alone (read from source:
[scripts/m2scene-sampler-README.md](../scripts/m2scene-sampler-README.md)). In
guarded mode add the `-g` and `-d` options of step 5; `restore.log` of these
runs is then `variant/restore.log`, and step 10 checks it too (read from
source: [board-metrics-run.sh](../scripts/board-metrics-run.sh)).
The `RUN` line then carries `alpha=0xffff`. This is a
**variant**, not the scene: label every figure from it "variant (plane alpha 0xffff)" on the page
and never put it in the same column or median as scene figures.
`trace-to-metrics.py` prints no `METRIC` lines for such a log (it notes it on
stderr). Use `trace-extra-metrics.py --variant plane-alpha` and
`frame-interval-metrics.py` for the variant's figures, and derive the commit
to latched figure from the `CETRACE` lines with the definition of
[docs/board-metrics.md](board-metrics.md) §(a); store the `awk` or script
used next to the raw logs. `metrics-summary.py` keeps runs with `alpha=` or
`variant=` apart from the scene runs.

#### YUV top layer: `--top-format`

For a board whose only second plane takes no RGB: the refusal's `reasons`
include `FORMAT` 0x2 (for example the `0x413` of
[sl1680-luna-metrics-2026-12-29.md](observed/sl1680-luna-metrics-2026-12-29.md)).
`reasons` is the union over all planes, so confirm the plane's formats in the
step 3 `props` dump. Report the scene's refusal first, as above. Then run the
variant into its own directory (use another name if `variant/` already holds
plane-alpha runs):

```sh
M2SCENE_SAMPLER_OUT=variant sh board-metrics-run.sh -b ./m2scene -o variant -s ./m2scene-sampler.sh -- --device /dev/dri/cardN --top-format NV12
echo "exit=$?" >> variant/summary.txt
```

`--top-format YUYV` is the packed alternative, for a plane or driver that does
not take NV12. The guarded-mode options are as above. The `RUN` line then ends
with ` top_format=NV12` (after `alpha=` if `--plane-alpha` was also given). The
top colour is converted to limited-range BT.601 and the top size rounded down
to even numbers.

These figures are a **variant**: label them "variant (top format NV12)", never
mix them with scene figures (same column or median), and do not treat them as
like-for-like with boards that ran the RGB scene. `trace-to-metrics.py` prints
no `METRIC` lines for such a log. Use
`trace-extra-metrics.py --variant yuv-top` and `frame-interval-metrics.py`, and
derive commit to latched as above (read from source).

### 7. Picture: one KVM capture (read from source)

While a run holds the scene on the panel, take one picture from the board's
KVM. Build the expectation from the panel mode and judge the picture:

```sh
python3 -I scripts/m2scene-expect.py --width W --height H > expect.json
python3 -I scripts/camera-check.py frame.png expect.json --panel full --rotation 0
```

([scripts/m2scene-expect-README.md](../scripts/m2scene-expect-README.md),
[scripts/camera-check-README.md](../scripts/camera-check-README.md)). Add
`--plane-alpha 0xffff` to `m2scene-expect.py` for a plane-alpha variant picture,
and `--top-format NV12` (or `YUYV`, as run) for a YUV-top variant picture. The
geometry follows [docs/m2-linux-scene.md](m2-linux-scene.md). The KVM lags
the output by many seconds
([docs/camera-check-boards.md](camera-check-boards.md)), so start a longer
run (for example `./m2scene --device /dev/dri/cardN --profile generic
--frames 3000`) for the picture; that run is not one of the three measured
runs. The picture only says the scene is on the panel; it adds no timing. A
board with no KVM records the picture as "not available".

### 8. Copy back and convert on the host (read from source)

- Copy `runs/` (and `variant/`), the snapshots, `drm-info.txt`,
  `context.txt` and the picture to the host.
- Check each log first:
  `sh scripts/check-cetrace-log.sh run-K.log 300`
  ([scripts/check-cetrace-log-README.md](../scripts/check-cetrace-log-README.md)).
  A log that fails is reported, not converted. A refused run fails this check
  (it has no latched frame); for a refused set still run the
  `trace-to-metrics.py` and `trace-extra-metrics.py` commands below, because
  the summariser needs their output files (inferred).
- Per log:
  `python3 -I scripts/trace-to-metrics.py --refresh-us N run-K.log > run-K.metrics.txt`
  with `N` the refresh period in microseconds from the log's `MODE` line
  ([scripts/trace-to-metrics-README.md](../scripts/trace-to-metrics-README.md)).
  Write on the page how `N` was chosen.
- Latched to released:
  `python3 -I scripts/trace-extra-metrics.py run-K.log > run-K.extra.txt`
  ([scripts/trace-extra-metrics-README.md](../scripts/trace-extra-metrics-README.md);
  definition in [docs/board-metrics.md](board-metrics.md) §(b)).
- Late frames from latched-to-latched intervals, as a cross-check of
  `M-3.late`:
  `python3 -I scripts/frame-interval-metrics.py --refresh-hz HZ run-K.log > run-K.interval.txt`
  ([scripts/frame-interval-metrics-README.md](../scripts/frame-interval-metrics-README.md)).
- `metrics-summary.py` (step 11) takes the `.metrics.txt` files as
  `trace-to-metrics.py` wrote them: its unquoted `M-5.plane` value is accepted,
  so no line is removed first (read from source:
  [scripts/metrics-summary-README.md](../scripts/metrics-summary-README.md)).
- Scene runs sampled with `m2scene-sampler.sh`, once the three `.metrics.txt`
  and `.extra.txt` files are in `runs/` beside the `.log`, `.proc` and `.hwm`
  files:
  `python3 -I scripts/m2scene-run-summary.py runs > summary-figures.txt`
  ([scripts/m2scene-run-summary-README.md](../scripts/m2scene-run-summary-README.md)).
  It reads runs 1 to 3 and needs the metrics files made with `--refresh-us`.
- Refused scene: the same command exits 3 and ends with
  `no figures: the scene was refused`. That is the expected result, not a tool
  failure; record the refusal (step 6) from the run lines it prints. If only
  some runs were refused, it says `no figures: the scene was refused in N of 3
  runs; no median over the remaining runs`, also with exit 3. The five files of
  each run (`.log`, `.metrics.txt`, `.extra.txt`, `.proc`, `.hwm`) must still
  exist. `trace-extra-metrics.py` exits 2 on a log with no latched frame, but
  the empty file its redirect leaves is enough (read from source:
  [scripts/m2scene-run-summary-README.md](../scripts/m2scene-run-summary-README.md)).
- Variant set of step 6: make the two files in `variant/`, with
  `trace-extra-metrics.py --variant plane-alpha` (`--variant yuv-top` for the
  YUV-top variant), then
  `python3 -I scripts/m2scene-run-summary.py variant > variant/summary-figures.txt`.
  A refused variant ends as above. For an accepted one,
  `trace-to-metrics.py` writes an empty `.metrics.txt`; keep it. The summariser
  marks every line of figures `VARIANT` and heads the summary `of the VARIANT
  (plane alpha 0xffff), not the fixed scene` (for the YUV-top variant
  `(top format NV12)`). Its `M-1`, `M-2a`, `M-3.late` and
  `M-6` figures are `None`, and their summary rows say that there is no figure;
  take commit to latched as step 6 says (read from source:
  [m2scene-run-summary.py](../scripts/m2scene-run-summary.py)).
- Exit 4 of the same command, for the scene or the variant: one or more runs
  failed (the `VERDICT` is neither `m2scene: DONE` nor a refusal).
  `summary-figures.txt` then has per-run values only, with no medians and no
  spread; if other runs were refused, it lists values for the failed runs only.
  Do not compare the values of a failed run with those of complete runs (read
  from source:
  [scripts/m2scene-run-summary-README.md](../scripts/m2scene-run-summary-README.md)).
- Check `RESULT`: `latched + dropped` should equal `committed`. Report any
  difference as it is.

### 9. Scrub the raw logs (inferred)

Before anything is committed, read every raw file and remove board
identifiers: IP addresses, host names (also in shell prompts and kernel
lines), serial numbers, MAC addresses, UART paths, user names in ssh
targets. Replace each with a neutral word such as `<board>`. For a KMS
`props` or `probe` dump use
[scripts/scrub-kms-dump.py](../scripts/scrub-kms-dump.py). The picture file
must not show anything but the panel. Then run, on the host:

```sh
sh scripts/check-no-board-secrets.sh
sh scripts/check-no-farm-ids.sh
```

Both must pass before the commit. Do not mark a hit `secrets-ok` to get it
through.

### 10. Restore the board and check it (read from source, inferred)

Without `-g` the session stopped nothing, so restoring means: no `m2scene`
process is left, the display stack matches step 2, and the session directory
under `/tmp` is removed. In guarded mode restoring also means that
`runs/restore.log` shows every recorded unit restored and `is-active:
active`, and that you confirm it yourself over ssh with
`systemctl is-active <unit>` for each unit (for example
`weston-graphical-session.service` and `seatd-weston.service`); the runner
exit 70 means it did not work. On a board without `systemctl`, `restore.log`
shows `DISPLAY-GUARD restored init.d/S49weston active` and you confirm with
`pidof weston` and `sh drm-holders.sh` over ssh instead (hard rule 1). Do the
check before the `rm -rf` below, since the STATEFILE and `restore.log` live in the session directory (copy
`restore.log` to the host first).

- `pgrep m2scene` (or `ps`) shows nothing.
- Take an "after" snapshot and compare:
  `sh display-state.sh snapshot > after.txt` then
  `sh display-state.sh compare before.txt after.txt` (exit 0: match; exit 1:
  a diff, which is a finding). Copy `after.txt` and the compare output to the
  host. In guarded mode the after snapshot is compared with before the same
  way: the display units and holders must match.
- `rm -rf` the session directory under `/tmp` (only that directory).
- Look once more at the panel through the KVM: it shows what it showed
  before (text console or compositor picture).

Save the results of these checks as files in the evidence directory (the raw
directory of step 12), not only as sentences on the page (inferred 2026-12-29,
after an audit found most pages state them without a file):

- the `pgrep` output for `m2scene`, with its exit status, since no match
  prints nothing. In the session directory, before it is removed (then copy
  the file back):
  `pgrep -x m2scene > pgrep-m2scene.txt; echo "exit=$?" >> pgrep-m2scene.txt`
  (exit 1: no process; where there is no `pgrep`, save the `ps` output);
- the confirmation that the session directory on the board was removed, taken
  after the `rm -rf`, for example run over ssh and saved on the host:
  `ssh <board> 'ls -d /tmp/SESSION_DIR; echo "exit=$?"' > session-removed.txt 2>&1`
  (`ls` reports that there is no such file and the exit status is not 0);
- any KVM check made after the restore: the capture, or a text file saying
  what it showed and when.

These files are written after step 9, so scrub them the same way and run its
two checks again.

If anything differs, write it on the page as a finding and tell the
planner. Do not "fix" it by restarting services that the session did not
stop. A failed restore of a unit the guard stopped is a finding too: recover
the board over console or reset, record how, and do not hide it.

### 11. Figures to report (read from source)

From [docs/board-metrics.md](board-metrics.md), per run, then the median
and the spread (min to max) over the runs:

- commit to latched (`M-2a.median`, `M-2a.p95`, `M-2a.max`), ms;
- latched to released, ms;
- late frames (`M-3.late`) with the refresh period used;
- dropped and timeouts (from `RESULT` and `M-3`);
- CPU time and CPU share of the `m2scene` process (`M-4`), if sampled;
- RSS max and last (`M-7`), if sampled.

`summary-figures.txt` of step 8 (`m2scene-run-summary.py`) gives each run's
figures, then median, min to max and spread, for a session sampled with the
adapter. `python3 -I scripts/metrics-table.py run-1.metrics.txt run-2.metrics.txt
run-3.metrics.txt` prints the per-run table, and
`python3 -I scripts/metrics-summary.py run-*.metrics.txt` the median, min,
max and spread per metric, from the unedited `trace-to-metrics.py` output
([scripts/metrics-table-README.md](../scripts/metrics-table-README.md),
[scripts/metrics-summary-README.md](../scripts/metrics-summary-README.md)).
List a single bad run as it is; do not average it away.

### 12. Write the page (inferred)

**Session not run.** A board that is not idle is not measured (step 2). Its
page has the same name and directory as a session page and a line that starts
at column 0 with exactly `Session: not run (<reason>)`, with a reason filled in.
The directory holds at least one non-empty file with the evidence (scrubbed,
step 9) and no run log, and the page links it as `<stem>/` (read from source:
[scripts/check-observed-metrics-layout-README.md](../scripts/check-observed-metrics-layout-README.md)).
Its section on how the board was left links `before.txt`, `after.txt` and
`compare.txt` of step 2 and the raw file of changing values, says that the
program using the board was not stopped and that no display unit was stopped,
and marks what could not be read as not measured (inferred 2026-12-29).

The list below is for a session that ran. The checks of step 13 still apply.
For a page with that marker line, `check-metrics-page.sh` prints
`NOT-RUN <page> ...`, requires a non-empty reason, and skips the `kernel`,
`driver`, `mode`, `refresh`, `median`, `spread` and `n-choice (i)` checks. The
other checks still run, so the page needs at least one tagged, dated table row
(read from source: [check-metrics-page.sh](../scripts/check-metrics-page.sh)).

For a session that ran, write `docs/observed/<soc>-metrics-<date>.md` with
the real date of the session, and put the scrubbed raw files in
`docs/observed/<soc>-metrics-<date>/`. Start from
`scripts/metrics-page-skeleton.sh --soc SLUG --date DATE --board NAME
--drm-info FILE --metrics FILE` (add `--variant plane-alpha` or
`--variant yuv-top` if step 6 ran that variant;
[scripts/metrics-page-skeleton-README.md](../scripts/metrics-page-skeleton-README.md))
and replace every `TODO`. The page holds, in this order:

1. The sentence: "These figures sit outside the milestones. They say
   nothing about M1, M2 or M3."
2. Board, SoC, kernel (`uname -r`), DRM driver, connector, mode, refresh
   rate and the refresh period used, and what held the display before the
   run. No address, host name, serial or UART path.
3. Commit SHA of the build, the `toolchain:` line and the exact run
   commands, including `-s ./m2scene-sampler.sh` (step 5) if it was used.
4. A per-run table of the figures of step 11, then median and spread.
5. Variant figures, if step 6 ran, in their own table marked as variant.
6. The picture verdict of step 7, or "not available".
7. Not measured: at least end-to-end latency to light, bandwidth and power
   ("not available", no instrument on the farm), plus anything else that
   was skipped and why.
8. Restore result of step 10. In guarded mode also `restore.log` (kept next
   to the raw logs) and which units were stopped; a failed restore and its
   recovery are written as a finding.

Tag every board statement with the session date, for example
"observed 2026-11-28" with the real date, so that
`scripts/check-doc-tags.sh` accepts the page. Statements taken from code are
tagged read from source; conclusions are tagged inferred.

### 13. Checks before the commit (read from source)

```sh
sh scripts/check-metrics-page.sh docs/observed/<soc>-metrics-<date>.md
sh scripts/check-observed-metrics-layout.sh
sh scripts/check-doc-tags.sh docs/observed/<soc>-metrics-<date>.md
sh scripts/check-doc-links.sh
sh scripts/check-no-board-secrets.sh
sh scripts/check-no-farm-ids.sh
```

All six must pass. `check-metrics-page.sh` checks words and layout only
([scripts/check-metrics-page-README.md](../scripts/check-metrics-page-README.md));
a page can pass with wrong numbers, so read the figures against the raw logs
once more.

## What this runbook does not cover (inferred)

Latency to light, bandwidth and power (not available), the i.MX95 and the
Verdin AM62P (their figures belong to M1 and M3), any Zephyr side, sync
fences, and any statement about a milestone. The figures a
session produces hold for that board, kernel and date only.
