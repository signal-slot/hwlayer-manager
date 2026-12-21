# WP5 compositor trial: tool chain overview

One page for a board session of [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md). It lists the merged helpers in the order a session uses them. Command lines, inputs, outputs and exit codes are copied from each tool's README or usage text; for anything more, read that README. Nothing on this page was run for it, and no helper makes a hardware claim by itself. The board steps themselves are in the [NanoPC-T6 runbook](wp5-trial-runbook-nanopc-t6.md).

All Python helpers are standard-library only and run with `-I`. None of them opens debugfs or touches a board: copy the dumps and logs off the board first. The one board-side tool is `weston-units-snapshot.sh` (section 4), which runs on the board and starts and stops nothing; it needs systemd; a board without systemd uses `compositor-proc-snapshot.sh` (section 13).

## Order of use

1. `wp5-trial-page-skeleton.py` - print the record skeleton for the board and date, before the session (host).
2. `trial_advise` - the advice for a scene (host).
3. `trial_scenes_all.rs` - check that every committed scene still renders (host).
4. `weston-units-snapshot.sh snapshot` - on the board, before any unit is started; `compare` again after the units are put back.
5. The board run itself (runbook): drive the scenes, take the debugfs `state` dump twice per scene, save Weston's debug log, and record each kernel `TEST_ONLY` verdict.
6. `drm-state-assign.py` - read the kernel's plane assignment from the dumps; `--diff` compares the two.
7. `trial-scene-annotate.py` - fill a scene's `compositor=` fields from the two dumps.
8. `weston-debug-planes-parse.py` - read Weston's own assignment from a log with the `drm-backend` debug scope.
9. `trial-table-fill.py` - fill the `TEST_ONLY` column of the filled-in scene table from the recorded verdicts.
10. `check-wp5-trial-record.sh` - structural check of the finished record.

On a board without systemd, `compositor-proc-snapshot.sh` (section 13) takes the place of step 4. Four tools sit outside the session order: `redact-weston-log.test.sh` (section 10, redaction coverage of Weston log lines), `run-script-tests.sh` (section 11, every `scripts/*.test.sh`) `redact-session-logs.sh` (section 12, run on collected logs before they are committed, with `--user` for the login name) and `compositor-proc-snapshot.sh` (section 13, the before/after check for boards without systemd).

## 1. `scripts/wp5-trial-page-skeleton.py` ([README](../scripts/wp5-trial-page-skeleton-README.md))

```
python3 -I scripts/wp5-trial-page-skeleton.py --board SLUG --date YYYY-MM-DD [--scene NAME ...] [--blocked-by-image]
```

- Purpose: prints the Markdown skeleton of a WP5 trial record (`docs/wp5-trial-<board>-<date>.md`) following §6 of the plan, to stdout. The board session fills in the `<placeholders>`; every value not yet measured is marked `not measured`. The generator writes nothing itself: redirect to a file (the test uses `$TMPDIR`, never `docs/`).
- Inputs: `--board` is a lowercase slug, `--date` a real calendar date; `--scene NAME` is repeatable (one section per scene: scene file, two state dumps and whether they agree, advice, the §4 table with its fixed header, the TEST_ONLY result); without it one `<scene>` section is printed. `--blocked-by-image` prints the short form - the read-only look and the reason - and does not combine with `--scene`.
- Sections of the full form: provenance (commit, Weston version, kernel, image), capability data used and whether it equals the xcheck, scenes, commands (`<board>` is the only host placeholder), unit states before and after, display capture (`not captured`), not measured.
- Exit status: 2 for an `--date` that is not a real calendar date. The README documents no other status. The unfilled output passes `sh scripts/check-doc-tags.sh` and `sh scripts/check-no-farm-ids.sh`; run both again after filling it in.

## 2. `trial_advise` ([`wp5-trial-advise.md`](wp5-trial-advise.md))

```
cargo run -p composition-fake --example trial_advise -- <caps.xcheck> <scene> [--no-compose]
```

- Inputs: a recorded capability set (`xcheck` v1 topology file) and a scene file (format in the doc above). `--no-compose` forbids composition; the default allows it.
- Output: stdout, the table of plan §4 with a footer. The kernel column always reads `not measured`: no `TEST_ONLY` commit is made. Timing is `not measured`.
- Exit status: 2 with a one-line message on a file it cannot read (the message names the line). The README documents no other status.

## 3. `crates/composition-fake/tests/trial_scenes_all.rs`

```
cargo test -p composition-fake --test trial_scenes_all
```

- Inputs: every `*.scene` in `crates/composition-fake/tests/data/trial-scenes/`, each with the `*.xcheck` there whose stem begins with the scene stem's first `-`-separated token, else `tools/liftoff-crosscheck/topologies/imx95-observed.xcheck`.
- Checks, per scene: the table header is present, `timing: not measured` is present, and the table has one row per `layer` line.
- Output and exit status: those of `cargo test`; a failing scene panics with its file name. Host-only, models, not hardware results.

## 4. `scripts/weston-units-snapshot.sh` ([README](../scripts/weston-units-snapshot-README.md))

```
sh scripts/weston-units-snapshot.sh snapshot FILE [UNIT...]
sh scripts/weston-units-snapshot.sh compare BEFORE AFTER
```

- Purpose: read-only before/after snapshot of the Weston systemd units, for the restore check of the trial (plan §5.B.6-7, §7). Runs ON the board; POSIX sh. It starts and stops nothing. **Needs systemd:** on a board without systemd, such as the OK3572-C, the script does not apply; use `compositor-proc-snapshot.sh` (section 13) and the restore check of the [OK3572-C runbook](wp5-trial-runbook-ok3572.md).
- Inputs: `FILE` is where `snapshot` writes; `UNIT...` defaults to `weston seatd-weston weston-graphical-session greetd`. `--root DIR` (before the command) prefixes `/proc` and `/run`; the test uses it.
- Output: sorted snapshot lines, one fact per line - per unit `ActiveState`, `SubState`, `UnitFileState`, `missing` or `unavailable`; the default target; the DRM holder (`dri-holder`, names only, `none` if no holder); the run user (`run-user`, names only, `none` if empty). No host names, addresses, serials, PIDs or paths are written; a missing command or directory gives `<key> unavailable`, never a failure. `compare` prints `SAME`, or a unified diff.
- Exit status: `snapshot` succeeds (0) unless the file cannot be written; `compare` exits 0 on `SAME` and 1 on a diff. Any diff after the units are put back is a restore failure. Note: a snapshot taken while `weston` runs differs by design (state, holders, socket) - take both snapshots with the units at rest.

## 5. `scripts/drm-state-assign.py` ([README](../scripts/drm-state-assign-README.md))

```
python3 -I scripts/drm-state-assign.py DUMP
python3 -I scripts/drm-state-assign.py --json DUMP
python3 -I scripts/drm-state-assign.py --diff A B
```

- Inputs: `DUMP`, `A`, `B` are copies of the DRI debugfs `state` file (`DUMP` may be `-` for stdin). Take the dump twice per scene and compare.
- Output: a markdown table of the active planes (plane, CRTC, fb size, format, src, dst, zpos); `--json` gives the same data as JSON; `--diff` prints `AGREE: ...` or `DISAGREE: ...` with one line per difference. `--diff` ignores fb ids, refcounts and the allocator.
- Exit status: 0 on success or `AGREE`; 1 on `DISAGREE` (`--diff` only); 2 on a usage or input error, including a file with no `plane[N]` block.

## 6. `scripts/trial-scene-annotate.py` ([README](../scripts/trial-scene-annotate-README.md))

```
python3 -I scripts/trial-scene-annotate.py SCENE DUMP_A DUMP_B [--crtc N]
```

- Inputs: a `trial_advise` scene and two debugfs `state` dumps of the same scene. `--crtc N` selects the CRTC; without it the scene's `output <id>` is used, and without that every active plane takes part.
- Output: the annotated scene on stdout (`compositor=plane:<id>` for a view matched by destination rectangle, fb size and format; `compositor=renderer` otherwise); facts (unmatched planes, ambiguities) on stderr.
- Exit status: 0 annotated; 1 the two dumps disagree (nothing on stdout); 2 usage or input error; 3 an ambiguous match (the involved layer lines are left unannotated).
- It reuses `drm-state-assign.py` from the same directory.

## 7. `scripts/weston-debug-planes-parse.py` ([README](../scripts/weston-debug-planes-parse-README.md))

```
python3 -I scripts/weston-debug-planes-parse.py [--json] [--last] [FILE|-]
```

- Input: a Weston log carrying the `drm-backend` debug scope - `weston -l`, the flight recorder dump, or `weston-debug -o`; `FILE` or stdin (the default). It never touches a device, a board, DRM or debugfs: save the log first.
- Output: per output (grouped in the order their first repaint appeared) and per repaint (numbered per output from 1), per view, the final placement - `plane <id> (<type>)`, `renderer`, or `not-placed` - plus the reason lines for views not placed on a plane (`not-assigning`, `ignoring`, `test-failed`), and a summary line. Plane-level rejections (`[plane] not trying plane <N>: ...`) are recorded per repaint as `plane_notes`, not attached to a view; such a view shows as `not-placed` with no reason line.
- `--json` prints one JSON document that additionally keeps the commit context: whether a `testing` (TEST_ONLY) or `applying` state followed each repaint, the `FORMAT:` and property-write lines, a failed commit, and the `unknown_lines`/`unparsed_tag_lines` counts. The TEST_ONLY verdict itself is not in this log.
- `--last` keeps only the last complete repaint of each output (complete once at least one final per-view placement line was logged). This is the option for a trial scene: drive one scene, then read the assignment actually in force. An output whose repaints are all incomplete is left out.
- Exit status: 0 if at least one drm-backend line was recognised; 1 if nothing was recognised; 2 if the input file could not be read. Unrecognised lines are counted, listed on stderr (the first eight, then a count) and reported as `unknown_lines` in the JSON; they never change the status. A line with a known tag whose text matches nothing documented is counted separately as `unparsed_tag_lines`, with a stderr note that the build may differ from Weston 12.0.5 - the signal to re-read `state-propose.c` for the build actually on the board.
- Caveats from its README: every message pattern is quoted in `docs/weston-plane-debug-source.md`, read from upstream Weston 12.0.5 (tag `12.0.5`, commit `3d2cd99`); another version may print different strings, which then come out as unrecognised or unparsed rather than mis-parsed - not checked against any board log, nor against a `weston-imx` fork. The `%p` view-pointer shape (`0x` + hex) is likewise not checked against a board log. The four fixtures in `scripts/weston-debug-planes-parse-fixtures/` are synthetic, not evidence.

## 8. `scripts/trial-table-fill.py` ([README](../scripts/trial-table-fill-README.md))

```
python3 -I scripts/trial-table-fill.py TABLE VERDICTS > filled-table
```

- Purpose: fills the last column ("kernel accepts advice (TEST_ONLY)?") of the table `trial_advise` prints, from the kernel verdicts a trial record transcribes. It never reads harness logs and writes no date: the record carries the date.
- Inputs: `TABLE` is `trial_advise` stdout for one scene (every row must still say `not measured`). `VERDICTS` is the record's own transcription of the harness output, one line per scene (`#` starts a comment): `scene <name> accepted` or `scene <name> refused errno=<NAME or number> [plane=<id> ...]`. One verdict is one atomic TEST_ONLY commit of the whole advised assignment, so it applies to every view the advice places on a plane; `plane=` lists the planes the refusal names and may repeat.
- Output: the filled table on stdout. A plane row of an accepted scene gains a `yes` verdict marked as observed; of a refused scene a `no, errno=X` verdict marked the same way, plus `, plane named in refusal` when `plane=N` is listed; compose rows become `n/a (composed)` and hidden rows `n/a`. A scene with no line in `VERDICTS` keeps `not measured` on every row (stdout equals the input).
- Exit status: 0 ok; 1 scene name mismatch (`VERDICTS` has exactly one scene and it is not the table's `scene:` name); 2 unreadable file, malformed verdict line, duplicate scene, table without rows, or a row that is already filled.

## 9. `scripts/check-wp5-trial-record.sh` ([README](../scripts/check-wp5-trial-record-README.md))

```
sh scripts/check-wp5-trial-record.sh FILE...
```

- Purpose: structural check of WP5 trial records (`docs/wp5-trial-<board>-<YYYY-MM-DD>.md`). POSIX sh plus awk. Each failure prints `FAIL <file>: <reason>`; a clean file prints `ok <file>`.
- Rules it checks: the file name and a real calendar date; the record either says `blocked by image` (needs a heading containing read-only look or observed, and no §4 table) or has a §4 table with the exact header `| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |`, 5-cell rows and at least one row; no `not measured` in the last cell unless the same section contains `TEST_ONLY not run`; a `Weston <major>.<minor>` version line; `dumps agree` or `dumps differ`; and a units section holding `SAME` or an explicit diff.
- Exit status: 0 all clean; 1 at least one failure; 2 no argument or missing file.
- Limits: keyword and layout matching only - it does not judge whether the content is true or complete. Not part of `check-all.sh` or CI.

## 10. `scripts/redact-weston-log.test.sh` ([README](../scripts/redact-weston-log-README.md))

```
sh scripts/redact-weston-log.test.sh
```

- Purpose: runs the existing `redact-board-log.sh` over synthetic Weston journal lines (`journalctl -u weston` format) and checks the result. It changes no redactor; it records what the redactor misses. A host-side check, not part of the board session.
- What it checks on the redacted output: each identifier class is gone or is a listed gap (prints `GAP <class>`); `check-no-farm-ids.sh` finds nothing (or only lines of a gap class); Weston content survives (version string, plane ids and formats, unit and `weston[pid]:` prefixes, output and mode lines, `/run/user/1000/wayland-1`). Prints `FIXED <class>` (still a pass) when a gap closes; then drop it from `GAPS` in the test and from the README.
- Covered by `redact-board-log.sh`: IPv4, IPv6, MAC, the host part of `user@host`, and `serial number <value>` in free text. Expected gaps (a later item should fix them): host names in the journal prefix and free text; user names in free text and the login part of `user@host`; `Serial Number: <v>` after a journal prefix and EDID `serial '<v>'`.
- Exit status: those of the test - 0 pass, non-zero fail.

## 12. `scripts/redact-session-logs.sh` ([README](../scripts/redact-session-logs-README.md))

```
sh scripts/redact-session-logs.sh [--out DIR] [--host NAME]... [--user NAME] [PATH...]
```

- Purpose: cleans text logs collected on a board session before they are committed. POSIX `sh` plus `sed`; runs on the host or on a busybox board. With no `PATH` it filters stdin to stdout; without `--out` files are rewritten in place.
- `--user NAME` names the local login user name to redact; it defaults to `$USER`, and the step is skipped (exit 0, nothing replaced) when neither is set or the name is empty. It takes one name (a later `--user` wins). The name is replaced by `<user>` as a whole word (`xNAMEy` is left alone), and a `/home/NAME/` path prefix becomes `/home/<user>/`. Case sensitive. An ssh-style `NAME@target` goes to `<host>` first. Options, `--user` included, must come before the paths. <!-- secrets-ok: documented placeholder, not an address -->
- Limits: only that one name is found; another login in a log line is not. Exit status: 0 done, 2 usage error or missing path, 3 a binary file was skipped.

## 11. `scripts/run-script-tests.sh` ([README](../scripts/run-script-tests-README.md))

```
sh scripts/run-script-tests.sh [PATTERN]
sh scripts/run-script-tests.sh --list
```

- Purpose: one host runner for every `scripts/*.test.sh`, at any depth. Not part of the board session; run it by hand after changing any trial script (it is not wired into CI).
- Inputs: one optional pattern keeps tests whose repository-relative path contains it as a substring or matches it as a shell glob (quote globs); also works with `--list`, which prints the test list only. A pattern matching nothing prints a `note:` line and exits 0.
- Behaviour: each test runs from the repository root with the interpreter its shebang names (`bash` or `sh`), with `$TMPDIR` pointed at a fresh per-run scratch directory removed on exit. One `PASS`/`FAIL` line per test - a fail is followed by the exit status and the captured output, indented - plus a summary line. Nothing is skipped and nothing is hard-coded.
- Exit status: 0 when every test passed (zero tests found also exits 0, with a `note:` line); 1 when at least one test failed; 2 for a runner error (unknown option, argument, or no scratch directory). No timeout: a hanging test hangs the runner.

## 13. `scripts/compositor-proc-snapshot.sh` ([README](../scripts/compositor-proc-snapshot-README.md))

```
sh scripts/compositor-proc-snapshot.sh [--name NAME]... > FILE
sh scripts/compositor-proc-snapshot.sh --compare BEFORE AFTER
```

- Purpose: read-only before/after snapshot of the compositor state on a board **without systemd** (e.g. the OK3572-C image), for the same restore check as section 4. Runs ON the board; POSIX sh. It starts and stops nothing and never runs an init script. It takes the place of step 4 of the order of use on such a board; on a systemd board use `weston-units-snapshot.sh`.
- Inputs: `--name NAME` (repeatable) adds a process or init-script name to look for; give it identically for both snapshots, since it also changes the `initd` lines. `COMPOSITOR_SNAPSHOT_ROOT=DIR` prefixes `/proc` and `/etc` (the test uses it with fixture trees). Snapshot to a file by redirecting stdout; take the first before any compositor is started and the second after it is stopped.
- Output: sorted lines (`LC_ALL=C`), one fact per line - `process <comm>` for `weston*`, `sway*`, `Xorg`, `matchbox*` and each `--name` (`process none` if there is none); `initd <name> absent` or `executable|not-executable start-link|no-start-link` for `/etc/init.d/<name>`; `dri-holder card|render <comm>` per open DRM fd (`dri-holder none` if no holder). No host names, addresses, user names, PIDs or paths are written; without `/proc` the lines are `proc unavailable` and `dri-holder unavailable`. `--compare` prints `SAME`, or a unified diff.
- Exit status: the snapshot exits 0; `--compare` exits 0 on `SAME`, 1 on a diff, 2 on a usage error. Any diff after the compositor is stopped is a restore failure. A snapshot taken while the compositor runs differs by design.
- Test: `sh scripts/run-script-tests.sh compositor-proc-snapshot`.
