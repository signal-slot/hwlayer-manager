# board-regression

`scripts/board-regression.sh` judges one board regression run of rows A1-A6
of [`docs/board-scenarios.md`](../docs/board-scenarios.md) on the Linux DRM
path. For each row it records three verdicts: **log**, **picture** and
**trace**. It writes one summary file and compares that file with a
committed baseline. POSIX `sh`; `python3 -I` only for the Python helpers it
calls. With `--path am62p-r5f` it judges one run of the AM62P R5F board test
(`tests/board/am62p_r5f`, M3-01) instead, one row per scene S1-S8; see
[The AM62P R5F path](#the-am62p-r5f-path---path-am62p-r5f).

It only calls existing tools and changes none of them:

| Tool | Used for |
| --- | --- |
| [`board-scenarios.sh`](board-scenarios-README.md) | makes the run (on the board, over `tools/drm-harness`); the wrapper reads its `--out` tree |
| [`scenario-expect.py`](scenario-expect-README.md) | writes the camera-check EXPECT JSON of each row's picture |
| [`camera-check.py`](camera-check-README.md) | judges each picture |
| [`picture-hook.sh`](picture-hook-README.md) | one way to take the pictures; its `pictures.log` format is what the wrapper reads |
| [`check-trace-log.sh`](check-trace-log-README.md) | checks the shape of every trace file |
| [`trace-events.sh`](trace-events.sh) | checks that each run's trace has the event kinds it must have |
| [`board-run-bundle.sh`](board-run-bundle-README.md) | stores a dated, scrubbed copy of the per-row results (`bundle`) |
| [`am62p-scenes.py`](am62p-scenes-README.md) | `--path am62p-r5f`: `expect` writes the EXPECT of each scene, `summary` judges the console's `SCENE` and `RESULT` lines (log leg) |
| [`am62p-trace-extract.py`](am62p-trace-extract-README.md) | `--path am62p-r5f`: finds one complete run in the raw remoteproc trace buffer (trace leg) |

`twoplane-expect.py` is not used: rows A1-A6 do not run the `twoplane`
example, so no `EXPECT phase=` lines exist for them.

**A host or synthetic run is never a hardware result.** The self-test and
any run judged with `--source host` only test the wrapper. A hardware claim
needs a run made on the board, and the dated page that records it.

## The picture-and-log rule

[`docs/camera-check-boards.md`](../docs/camera-check-boards.md) states the
rule: a passing picture with a failing log is a failure, and a passing log
with a failing picture is a failure. Here a third leg is added, the trace
(SoW §10: hardware integration scenarios, structured traces and camera
verification). **A row is PASS only if log, picture and trace are all
PASS.**

Each leg and each row is one of `PASS`, `FAIL`, `BLOCKED`, `NOT-RUN`. They
combine as follows: any `FAIL` makes `FAIL`; otherwise any `BLOCKED` makes
`BLOCKED`; otherwise any `NOT-RUN` makes `NOT-RUN`; only three `PASS` legs
make `PASS`. If the log leg is `BLOCKED` or `NOT-RUN` (for example A5 on a
connector with one mode, or a row not selected), the picture and trace legs
get the same verdict, with the reason `row BLOCKED` or `row NOT-RUN`.

## Why the judging happens on the host

A hook on the board cannot reach the KVM or the board camera. The
2026-11-28 pictures were taken from the host, at markers the board wrote
([`docs/linux-board-scenarios-2026-11-28.md`](../docs/linux-board-scenarios-2026-11-28.md)).
So the wrapper does not drive the board. It judges a run directory that
was fetched to the host after the run:

```
RUNDIR/scenarios/   the board-scenarios.sh --out tree, run with --trace:
                    ROW/result.txt, ROW/*.log, ROW/*.trace
RUNDIR/pictures/    pictures.log and the pictures it names
RUNDIR/expect/      optional EXPECT JSONs (see below)
RUNDIR/colours      optional measured panel colours (see below)
RUNDIR/palette      optional: the scene palette the run drew, `harness` or `camera`
                    (board-scenarios.sh writes it); see "Scene palette"
RUNDIR/match        optional, first line: the region rule, `distance` or `nearest`
                    (written by hand, nothing writes it); see "Region rule"
RUNDIR/kernel       optional, one line: the board's kernel version (bundle)
```

`--scenarios DIR`, `--pictures DIR` and `--expect DIR` move each part.
Pictures can come from `picture-hook.sh` or from any other capture, as long
as `pictures.log` has one line per picture in the hook's format:
`ROW PHASE UTC-TIME FILE VERDICT`. The picture is looked up by the base name
of FILE in the pictures directory, so the path the capture side wrote does
not matter. The VERDICT column is not used, except that FILE `-` (capture
failed, picture missed) is a picture `FAIL`. File names must not contain
spaces.

How the run is made (ssh, copy, capture) is the caller's business. Board
addresses, host names, serial numbers and UART paths come from the lease
and the environment; the wrapper reads no environment variable for them
and writes none of them into the summary.

## Usage

```
board-regression.sh judge RUNDIR --board NAME --commit SHA --date YYYY-MM-DD
    --source board|host --capture kvm|camera|none [--corners x,y,x,y,x,y,x,y]
    [--width W] [--height H] [--scenarios DIR] [--pictures DIR]
    [--expect DIR] [--colours FILE] [--palette harness|camera]
    [--match distance|nearest] [--evidence DIR] --out SUMMARY
board-regression.sh judge RUNDIR --path am62p-r5f --board NAME --commit SHA --date YYYY-MM-DD
    --source board|host --capture kvm|camera|none [--corners x,y,x,y,x,y,x,y|full]
    [--rotation N] [--width W] [--height H] [--console FILE] [--pictures DIR]
    [--colours FILE] [--evidence DIR] --out SUMMARY
board-regression.sh compare SUMMARY BASELINE
board-regression.sh expect DIR --capture kvm|camera [--corners ...] [--width W] [--height H] [--colours FILE]
    [--palette harness|camera] [--match distance|nearest]
board-regression.sh bundle RUNDIR --soc rk3588|rk3572|bcm2711|bcm2712|imx95|stm32mp257|imx8mp --out DIR [--name NAME] [--hostname NAME]...
board-regression.sh results RUNDIR
```

| Option | Meaning |
| --- | --- |
| `--board NAME` | board kind for the summary, lower case, digits and `-` (`rpi5`, `imx95`). Not a host name. |
| `--commit SHA` | commit the harness was built from, 7 to 40 hex digits |
| `--date YYYY-MM-DD` | date of the run |
| `--source board\|host` | `board` for a run made on the board, `host` for anything else (the summary then says `# not a hardware result`) |
| `--capture kvm\|camera\|none` | capture path, see below. `none`: the board has no capture, every picture leg is `NOT-RUN` |
| `--corners` | panel corners for `camera`, TL, TR, BR, BL as fractions of the upright picture |
| `--width`, `--height` | screen size given to `scenario-expect.py` (default 1920x1080; it only moves the margins and the bar tolerance) |
| `--colours FILE` | measured panel colours for camera judging; default `RUNDIR/colours` if present. See "Measured colours" |
| `--palette harness\|camera` | scene palette the pictures were drawn in (`judge`, `expect`; not with `--path am62p-r5f`). Default: the first line of `RUNDIR/palette` if present, else `harness`. An unknown name is exit 2. See "Scene palette" |
| `--match distance\|nearest` | region rule of the picture leg (`judge`, `expect`; not with `--path am62p-r5f`, not with a colours file). Default: the first line of `RUNDIR/match` if present, else `distance`. An unknown name is exit 2. See "Region rule" |
| `--evidence DIR` | keep the EXPECT files, camera-check output and dated trace copies here; default: a temporary directory under `$TMPDIR`, removed at exit |
| `--out SUMMARY` | summary file to write |
| `--path linux\|am62p-r5f` | `linux` (default): rows A1-A6 as below. `am62p-r5f`: the AM62P R5F board test, see its section |
| `--console FILE` | `am62p-r5f` only: the raw trace buffer; default `RUNDIR/console` |
| `--rotation N` | `am62p-r5f` only: 0, 90, 180 or 270, given to `am62p-scenes.py expect` |

`--scenarios` and `--expect` belong to the Linux path, `--console` and
`--rotation` to the AM62P R5F path; given to the other path they are a
usage error (exit 2).

The only environment variable read is `TMPDIR` (scratch files).
`board-run-bundle.sh` reads its own (`BOARD_RUN_BUNDLE_DATE` and others,
see its README).

### Exit status

| Subcommand | 0 | 1 | 2 | 3 |
| --- | --- | --- | --- | --- |
| `judge` | every row PASS | a row FAIL | usage or input error | no FAIL, but a row BLOCKED or NOT-RUN |
| `compare` | summary matches the baseline | a difference | usage or malformed file | - |
| `expect` | ok | - | usage, or scenario-expect.py failed | - |
| `bundle` | as `board-run-bundle.sh` | | | |

## Per-capture-path settings

From [`docs/camera-check-boards.md`](../docs/camera-check-boards.md) §1 and §3.

| `--capture` | camera-check arguments | EXPECT panel | Notes |
| --- | --- | --- | --- |
| `kvm` (HDMI capture) | `--panel full --rotation 0` | full frame | the capture is the screen edge to edge. It runs behind the HDMI output (§3), so take pictures late in the hold |
| `camera` (board camera) | `--rotation 180` | `corners`, from `--corners` | the camera picture is upside down. The harness backgrounds are dark at the edge, so give the corners read from a picture of the panel; auto detection is not used |
| `none` | - | - | picture leg `NOT-RUN` |

## The three legs

### log

From `ROW/result.txt` and the harness logs of the row.

- No `result.txt`: `NOT-RUN`. First line not `SCENARIO <row name> <result>`:
  `FAIL`.
- `SCENARIO ... NOT-RUN`: `NOT-RUN`. `SCENARIO ... BLOCKED`: `BLOCKED`, with
  the runner's `BLOCKED:` reason.
- `PASS` or `FAIL`: every run log of the row must exist and be non-empty
  (A1 `master.log`, `kernel-lease.log`; A2 `rotate.log`; A3 `TERM.log`,
  `KILL.log`, `restart-after-TERM.log`, `restart-after-KILL.log`; A4
  `revoke.log`; A5 `modeset.log`; A6 `recovery.log`).
- `PASS`: log `PASS`. `FAIL`: log `FAIL` with the first `failed:` line as
  the reason, unless every `failed:` line is a `failed: trace:` line. Those
  belong to the trace leg, and the log leg is then `PASS`.

### picture

Every `pictures.log` line of the row, in order. K counts the pictures of
one phase of the row (1, 2, ...).

- Pictures of `hold-start` and `restart-start` are judged with
  `camera-check.py`, with the arguments of the capture path (with
  `--match nearest`: `scenario-expect.py --judge`, same arguments). Pictures of
  other phases (`post-stop-start`, ...) show no drawing of their own and
  are not judged.
- FILE `-`, a missing picture file, camera-check `FAIL` or camera-check
  error: `FAIL`.
- No line for the row: `FAIL`. No `pictures.log`: `NOT-RUN`. A judged
  picture with no EXPECT: `NOT-RUN`.
- `PASS` only if at least one picture was judged and every judged picture
  passed.

EXPECT lookup, first match wins: in `RUNDIR/expect`, then in the set the
wrapper writes for the capture path (`kvm`, or `camera` with `--corners`):
`ROW-PHASE-K.json`, `ROW-PHASE.json`, `ROW.json`. The written set
(`expect` subcommand, `scenario-expect.py`):

| Row, phase | `scenario-expect.py` |
| --- | --- |
| A1 `hold-start` | `--scenario two-planes` |
| A2 `hold-start` | `--scenario rotate` |
| A3 `hold-start`, `restart-start` | `--scenario two-planes` |
| A4 `hold-start` | `--scenario revoke` |
| A5 `hold-start` | `--scenario modeset --modeset-compare drawing` (both modes show the two-planes drawing) |
| A6 `hold-start`, first hold | `--scenario recovery --phase before` (file `A6-hold-start-1.json`) |
| A6 `hold-start`, second hold | `--scenario recovery --phase after` (file `A6-hold-start-2.json`) |

A6 has two holds (`board-scenarios.sh`: `hold-start`/`hold-end` twice, first
before the loss, then after the recovery). The wrapper counts the A6 pictures
(`hold-start` lines, plus a `hold-end` line with FILE `-`) and takes the first
half as the hold before and the second half as the hold after. One picture is
the hold before. An odd count above one cannot be split and is not guessed: the
picture leg is `NOT-RUN` with the reason `odd A6 picture count`, unless
`RUNDIR/expect` gives the EXPECT. Files in `RUNDIR/expect` are still looked
up by the picture's own K as above, so they win.

`expect` also writes `ROW.json` (the first picture's EXPECT), the name
`picture-hook.sh` looks for in `PICTURE_EXPECT_DIR`.

### Scene palette

The generated EXPECTs hold the colours the scenes were drawn in. `harness`
(default) is the table of `tools/drm-harness`; `camera` is the set below full
scale for a camera that clips (see `scenario-expect-README.md`). `judge` and
`expect` take `--palette NAME`, passed to every `scenario-expect.py` call;
without it `judge` reads `RUNDIR/palette` (what `board-scenarios.sh` wrote when
the scenes were drawn with `--palette`), and without that file uses `harness`.
Order: generated EXPECTs come from the palette, then a colours file still
overrides them (see below), and EXPECTs in `RUNDIR/expect` win over both. The
palette used is the `PALETTE` line of the summary.

### Region rule

`judge` and `expect` take `--match distance|nearest`; without it `judge`
reads the first line of `RUNDIR/match`, and without that file uses
`distance`. `distance` is what the wrapper always did: the generated EXPECTs
are the same files and `camera-check.py` judges each region's mean colour
against the tolerance. `nearest` passes `--match nearest` to every
`scenario-expect.py` call and judges the pictures with `scenario-expect.py
--judge`: each coloured region's median over the region shrunk by 0.2 each
side must be nearest to its expected palette entry, with nearest /
second-nearest distance below 0.75 (rule, defaults and report line:
`scenario-expect-README.md`, "Region rule"). Use it with the scene palette
(`--palette camera` on a camera that moves every colour far from its value
but keeps them apart); it does not take a colours file (exit 2), since it
judges against the palette. EXPECTs in `RUNDIR/expect` without a `match`
block are judged by `distance` even under `nearest`. The rule shows as the
summary line `MATCH nearest`; `distance` writes no line.

### Measured colours

`camera-check.py` has no option for colours: it reads them from the EXPECT
JSON (`regions[].expect`, `tolerance`). So a board whose camera or capture
shifts the harness colours gives the measured ones in a colours file,
`RUNDIR/colours` or `--colours FILE` (also accepted by `expect`). The wrapper
writes them into the EXPECTs it generates; EXPECTs in `RUNDIR/expect` are the
caller's and are never changed. Lines:

```
# comment
tolerance 60
0 40 120 blue bottom plane
```

`R G B REGION NAME` sets the colour of the named region in every generated
EXPECT that has it (names as `scenario-expect.py` prints, e.g. `blue bottom
plane`, `red top plane`, `green bottom plane`, `yellow top plane`).
`tolerance N` sets the tolerance of every region. A bad line, a value outside
0-255, or a name that matches no region is an input error (exit 2). The
camera-check arguments (`--rotation`, `--panel`) are not changed.

Names are matched whole, after the colour numbers, so commas and spaces
in them are fine. A4's EXPECT has four regions: `blue bottom plane`, `red top
plane` and the edge strips `no white frame, bottom plane top edge` and `no
yellow frame, top plane top edge`; give all four to move A4's colours (the
edge strips are separate regions and keep the harness colours otherwise).
A4's EXPECT has no `absent` list, so there is nothing else to set. The host
self-test pins this.

### trace

`board-scenarios.sh --trace` already runs the harness's strict
`trace-check` and compares its counts with the harness records. The trace
leg uses that and adds two checks:

1. No trace file and no `trace:` line in `result.txt`: `NOT-RUN` (run
   without `--trace`).
2. A `failed: trace:` line in `result.txt`: `FAIL`.
3. Every run of the row must have a non-empty `RUN.trace`, and
   `result.txt` must have a `trace:` evidence line.
4. `check-trace-log.sh` must print `ok` for every trace file. The harness
   writes no `# date:` line; [`docs/trace-format.md`](../docs/trace-format.md)
   §5.1 says the one who collects the log adds it. So the wrapper checks a
   copy that starts with `# date: <--date>` and, for `--source host`,
   `# not a hardware result`. A date already in the file that differs
   still fails.
5. `trace-events.sh --require KINDS` on each run's copy:

| Row | Run | Required kinds |
| --- | --- | --- |
| A1 | `master`, `kernel-lease` | `validate,commit,latched` |
| A2 | `rotate` | `validate,commit,latched,released` |
| A3 | `TERM`, `restart-after-TERM`, `restart-after-KILL` | `validate,commit,latched` |
| A3 | `KILL` | none (shape only: a killed process loses what it had not written) |
| A4 | `revoke` | `validate,commit,latched` |
| A5 | `modeset` | `validate,commit,latched` |
| A6 | `recovery` | `validate,commit,latched` |

Why these: the `--trace` comparisons in the header of `board-scenarios.sh`
say every run commits and latches, and that `rotate` releases (released ==
releases, and A2 requires releases > 0). Every commit follows a `validate`
(docs/trace-format.md §2 and §7). `dropped` is not required: A2 allows no
drops by default and two-planes requires `dropped == 0`. A4's `device_lost`
is not an X-03 kind of `trace-events.sh`; the runner's own comparison
(`device_lost == device_lost_events`) covers it.

## The AM62P R5F path (`--path am62p-r5f`)

The AM62P R5F board test runs eight scenes on the Verdin AM62P's MCU R5F,
started from Torizon through remoteproc
([`docs/m3-am62p-test-plan.md`](../docs/m3-am62p-test-plan.md),
[`docs/m3-am62p-report.md`](../docs/m3-am62p-report.md)). Its contract is
[`docs/camera-check-boards.md`](../docs/camera-check-boards.md) §2. The
wrapper judges a run directory fetched to the host:

```
RUNDIR/console      the raw remoteproc trace buffer (trace0) of the run, unedited
RUNDIR/pictures/    sceneN.jpg, .jpeg, .png or .ppm, N = 1..8 (am62p-camera-batch.sh's names)
RUNDIR/colours      optional measured colours and skipped regions (see below)
```

`--console FILE`, `--pictures DIR` and `--colours FILE` move each part. The
pictures are only read, never copied or changed.

One row per scene, `S1` to `S8`, with the same three legs and the same pass
rule as rows A1-A6: **a scene is PASS only if log, picture and trace are all
PASS**; legs and rows combine as above.

### log

`am62p-scenes.py summary` on the run's console lines (the output of
`am62p-trace-extract.py`; the raw buffer if that found no complete run).

- The scene's table row `ok`: `PASS`. Its verdict `FAIL` (the line's own
  `FAIL`, status, latched, delta, presented or released not as expected, or
  `commits changed while held`): `FAIL` with that verdict as the reason.
- `RESULT` not `PASS`: every scene's log is `FAIL` (`RESULT FAIL (...)`),
  except a scene with its own failure, which keeps its own reason.
- `summary` exits 2 (a malformed line, a missing scene, no `RESULT`): every
  scene's log is `FAIL` with its message.
- No console file: every leg of every scene `NOT-RUN`.

### trace

The R5F image writes no X-03 `CETRACE` trace
([`docs/trace-format.md`](../docs/trace-format.md): the Zephyr applications
do not attach the sink). Its console is the remoteproc trace buffer, a ring
(test plan §4, §2: a scene line lost from the buffer fails that scene). The
trace leg judges that buffer with `am62p-trace-extract.py`, the same for every
scene: exit 0 (one complete run, banner to `RESULT`, `SCENE` 1-8) is `PASS`,
with the number of its warnings in the reason; exit 1 (no run, incomplete,
stale run refused) or 2 is `FAIL` with its message.

### picture

- EXPECT: `am62p-scenes.py expect --scene N --width W --height H --rotation R`
  with the panel of the capture path; scenes 6 to 8 use the EXPECT of scene 5
  (they are refused and leave the panel as scene 5 left it).
- `camera-check.py PICTURE EXPECT` per scene. For scenes 6 to 8, also
  `camera-check.py scene5-PICTURE COMPARE --compare PICTURE`, where COMPARE has
  scene 5's regions and asserts `same` for each (threshold 30): both must pass.
- No pictures directory: `NOT-RUN`. A scene without a picture (or scene 5's
  picture missing for 6 to 8), camera-check `FAIL` or error: `FAIL`.
- `--capture none`: `NOT-RUN`.

| `--capture` | `--rotation` default | panel |
| --- | --- | --- |
| `camera` | 180 (board camera, upside down); 0 for a picture already turned upright | `--corners` required: TL, TR, BR, BL as fractions of the rotated picture (`am62p-scenes.py --panel corners`); `--corners full` for an edge-to-edge picture. The scene backgrounds are black, so auto detection is not used (test plan §5) |
| `kvm` | 0 | `full` unless `--corners` is given |
| `none` | - | picture leg `NOT-RUN` |

`--width` and `--height` default to 1024x600 (the Verdin AM62P's 7 inch
panel) and are only checked by `am62p-scenes.py`: its regions are fractions.

### Measured colours of this path

The colours file of this path has its own lines, because the regions of
`am62p-scenes.py` change colour from scene to scene:

```
# comment
tolerance 60
red 230 5 2
green 125 231 3
blue 4 60 232
black 3 3 1
skip below the rectangle
```

- `red|green|blue|black R G B`: every region that expects that colour of
  `am62p-scenes.py` (255,0,0; 0,255,0; 0,0,255; 0,0,0) expects R G B instead,
  in every scene. Take them from photographs of fills, as the 2026-11-30 run
  did (report, "Reference photographs").
- `tolerance N`: the tolerance of every EXPECT (`am62p-scenes.py`'s default
  is 60).
- `skip REGION NAME`: the region is taken out of every EXPECT, for a region
  the picture does not show. The picture leg's reason then says how many
  regions were skipped, so a skipped region is never silent.
- A bad line, a value outside 0-255, an unknown colour name or a skip that
  names no region: input error, exit 2.

With `--evidence DIR` the EXPECTs (`expect/scene-N.json`,
`expect/compare-N.json`), the camera-check output (`pictures/`), the
extracted console (`console.txt`) and the `summary` table
(`scenes-summary.md`) are kept.

### Not covered

- No board run is claimed by this path or its self-test. The R5F display
  image does not build from yakogl `main` yet (blockers B1-B5), so no run has
  been judged by it on the board.
- The M3-03 scenes 9 to 12 (`HOLD` lines) are not part of this path.
- One picture per scene; the median of three (test plan §6) is not taken.
- `expect`, `results` and `bundle` have no AM62P R5F form.

## Summary and baseline format

One file, line based. The first line is the format header.

```
# board-regression summary v1
# not a hardware result: host run      (only with --source host)
DATE 2026-11-29
COMMIT 0123abc
BOARD rpi5
CAPTURE kvm
SOURCE board
PALETTE harness
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
...
ROW A6 log=FAIL picture=PASS trace=PASS row=FAIL
WHY A1 log scenario PASS
WHY A1 picture 2 pictures PASS
WHY A1 trace 2 trace files ok, required events seen
...
```

- `PALETTE` (`harness` or `camera`) is written by the Linux path. A summary
  without the line (every baseline before 2026-12-19) is read by `compare` as
  `harness`, so those baselines stay SAME; a palette change shows as
  `CHANGED PALETTE: baseline=harness run=camera`.
- `MATCH nearest` is written only when the picture leg used the nearest
  rule. A summary without the line reads as `distance` (every summary and
  baseline before the option, and every default run), so `compare` stays SAME
  for them; a rule change shows as `CHANGED MATCH: baseline=distance
  run=nearest`.
- `ROW` lines: always A1 to A6, the four fields in this order.
- `--path am62p-r5f`: the header is `# board-regression am62p-r5f summary v1`
  and the `ROW` lines are `S1` to `S8`, with the same four fields; the rest
  is the same.
- `WHY ROW LEG reason`: a short reason for each leg.
- No address, host name or serial number is written.

A baseline is a file in the same format with the expected verdicts.
`compare SUMMARY BASELINE` ignores `#` lines, `DATE`, `COMMIT` and `WHY`. It
compares `BOARD`, `CAPTURE`, `SOURCE`, `PALETTE` and every leg of every row, and prints
one line per difference. A summary of one path against a baseline of the
other also prints `CHANGED PATH: baseline=linux run=am62p-r5f` (and the rows
of both as `missing` on the other side):

```
CHANGED A6 row: baseline=FAIL run=PASS
DIFFERENT: 1 change(s) against the baseline
```

A field missing on one side shows as `missing`. A known failure (for
example the RPi5 A6 buffer-release FAIL) is written into the baseline as
`FAIL`, so a run that matches what is known gives no difference. Any change,
better or worse, needs a look and a new baseline.

Baselines live in `docs/board-regression/<board>-<date>.baseline`, next to
the dated page of the run. To make one from a reviewed run, copy the
summary; `WHY` lines may stay.

## bundle and results

The file is host-neutral. Its `# kernel:` line is the board's kernel from
`RUNDIR/kernel` (first line, letters, digits and `._+-`); with no such file,
`$BOARD_RUN_BUNDLE_UNAME` if the caller set it, else `not-recorded`. It is
never the host's `uname -r`. The recorded command line is
`sh board-regression.sh results .`, run from a scratch directory (under
`$TMPDIR`) that links the script and `RUNDIR/scenarios`, so no absolute host
path is written. `RUNDIR` and `--out` may be relative.

`results RUNDIR` prints each row's `result.txt` under a `== ROW/result.txt`
line. `bundle RUNDIR --soc S --out DIR` runs `board-run-bundle.sh --kind
scenarios --name regression-S` on that output, so the stored file is dated,
scrubbed and checked for board secrets. Pass every plain host name with
`--hostname`, as that script's README says.

`--out DIR` must already exist: `board-run-bundle.sh` does not create it, and
`bundle` exits 2 with `board-run-bundle: no output directory` otherwise.
`RUNDIR/kernel` is what supplies the `# kernel:` line: put the board's kernel
version there as one word before bundling. A kernel file with other
characters is refused (`not a kernel version`).

```
mkdir -p OUT
echo KERNEL_VERSION > RUNDIR/kernel
sh scripts/board-regression.sh bundle RUNDIR --soc rk3588 --out OUT
```

## Test

```
sh scripts/board-regression.test.sh
```

It builds synthetic runs under a `mktemp` directory in `$TMPDIR` (pictures
drawn as P6 with `python3 -I`, `result.txt`, logs and CETRACE traces written
by the test) and checks: a correct run passes and matches its baseline; a
wrong picture fails the picture leg and the row; a trace missing a required
kind fails the trace leg and the row; a passing picture with a failing log
fails the row, and the reverse; a changed baseline makes `compare` exit 1
and name the row; the camera path with 180 degrees and corners; BLOCKED and
NOT-RUN rows; A6 with two pictures per hold, and an odd count; a measured
colours file; the host-neutral bundle; usage errors. None of it is a hardware result.

The AM62P R5F part is a **host self-test built from the committed
2026-11-30 run, not a hardware result**: the console is the fixture
[`testdata/board-regression-am62p/console-2026-11-30.txt`](testdata/board-regression-am62p/README.md)
(checked to equal the report's trace buffer block), the photographs are read
in place from `docs/m3-am62p/`, with the fixture's colours file and corners.
It checks: the good run gives PASS on S1-S8 and matches its baseline; the
EXPECT is `am62p-scenes.py`'s with the colours put in; a failed `SCENE` line,
wrong counts on an `ok` line, `RESULT FAIL` and a lost `SCENE` line give
`FAIL` (also beside a passing picture); wrong photographs for scenes 2 and 7
give `FAIL` beside a passing log; the pure colours, or no `skip` line, fail
scene 2; a summary of this path against a Linux baseline differs; input
errors exit 2.
