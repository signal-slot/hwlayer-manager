# WP5 compositor trial: tool chain overview

One page for a board session of [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md). It lists the **merged** helpers in the order a session uses them. Command lines, inputs, outputs and exit codes are copied from each tool's README or usage text; for anything more, read that README. Nothing on this page was run for it, and no helper makes a hardware claim by itself. The board steps themselves are in the [NanoPC-T6 runbook](wp5-trial-runbook-nanopc-t6.md).

All Python helpers are standard-library only and run with `-I`. None of them opens debugfs or touches a board: copy the dumps and logs off the board first.

## Order of use

1. `trial_advise` - the advice for a scene (host).
2. `trial_scenes_all.rs` - check that every committed scene still renders (host).
3. `drm-state-assign.py` - read the kernel's plane assignment from a debugfs `state` dump; `--diff` compares two dumps (after the board run).
4. `weston-debug-planes-parse.py` - read Weston's own assignment from a log with the `drm-backend` debug scope (after the board run).
5. `trial-scene-annotate.py` - fill a scene's `compositor=` fields from two dumps (after the board run).

## 1. `trial_advise` ([`wp5-trial-advise.md`](wp5-trial-advise.md))

```
cargo run -p composition-fake --example trial_advise -- <caps.xcheck> <scene> [--no-compose]
```

- Inputs: a recorded capability set (`xcheck` v1 topology file) and a scene file (format in the doc above). `--no-compose` forbids composition; the default allows it.
- Output: stdout, the table of plan §4 with a footer. The kernel column always reads `not measured`: no `TEST_ONLY` commit is made. Timing is `not measured`.
- Exit status: 2 with a one-line message on a file it cannot read (the message names the line). The README documents no other status.

## 2. `crates/composition-fake/tests/trial_scenes_all.rs`

```
cargo test -p composition-fake --test trial_scenes_all
```

- Inputs: every `*.scene` in `crates/composition-fake/tests/data/trial-scenes/`, each with the `*.xcheck` there whose stem begins with the scene stem's first `-`-separated token, else `tools/liftoff-crosscheck/topologies/imx95-observed.xcheck`.
- Checks, per scene: the table header is present, `timing: not measured` is present, and the table has one row per `layer` line.
- Output and exit status: those of `cargo test`; a failing scene panics with its file name. Host-only, models, not hardware results.

## 3. `scripts/drm-state-assign.py` ([README](../scripts/drm-state-assign-README.md))

```
python3 -I scripts/drm-state-assign.py DUMP
python3 -I scripts/drm-state-assign.py --json DUMP
python3 -I scripts/drm-state-assign.py --diff A B
```

- Inputs: `DUMP`, `A`, `B` are copies of the DRI debugfs `state` file (`DUMP` may be `-` for stdin). Take the dump twice per scene and compare.
- Output: a markdown table of the active planes (plane, CRTC, fb size, format, src, dst, zpos); `--json` gives the same data as JSON; `--diff` prints `AGREE: ...` or `DISAGREE: ...` with one line per difference. `--diff` ignores fb ids, refcounts and the allocator.
- Exit status: 0 on success or `AGREE`; 1 on `DISAGREE` (`--diff` only); 2 on a usage or input error, including a file with no `plane[N]` block.

## 4. `scripts/weston-debug-planes-parse.py` ([README](../scripts/weston-debug-planes-parse-README.md))

```
python3 -I scripts/weston-debug-planes-parse.py [--json] [--last] [FILE|-]
```

- Input: a Weston log carrying the `drm-backend` debug scope; `FILE` or stdin (the default).
- Output: per output, per repaint and per view, the final placement (plane id and type, or renderer) plus the reason lines for views not placed on a plane. `--json` prints one JSON document that also keeps the commit context. `--last` keeps only the last complete repaint of each output.
- Exit status: 0 if at least one drm-backend line was recognised; 1 if nothing was recognised; 2 if the input file could not be read. Unrecognised lines are listed on stderr and never change the status.
- Caveat from its README: the message patterns come from Weston 12.0.5; another version may print different strings, which then show up as unrecognised lines. This README is being changed by another item (`weston-debug-finish`); re-read it before the session.

## 5. `scripts/trial-scene-annotate.py` ([README](../scripts/trial-scene-annotate-README.md))

```
python3 -I scripts/trial-scene-annotate.py SCENE DUMP_A DUMP_B [--crtc N]
```

- Inputs: a `trial_advise` scene and two debugfs `state` dumps of the same scene. `--crtc N` selects the CRTC; without it the scene's `output <id>` is used, and without that every active plane takes part.
- Output: the annotated scene on stdout (`compositor=plane:<id>` for a view matched by destination rectangle, fb size and format; `compositor=renderer` otherwise); facts (unmatched planes, ambiguities) on stderr.
- Exit status: 0 annotated; 1 the two dumps disagree (nothing on stdout); 2 usage or input error; 3 an ambiguous match (the involved layer lines are left unannotated).
- It reuses `drm-state-assign.py` from the same directory.

## Helpers still in review

Not merged when this page was written; no interface is given here.

- `scripts/weston-units-snapshot.sh` - snapshot and compare of the Weston units for the restore check.
- `scripts/trial-table-fill.py` - fills the `TEST_ONLY` column of a `trial_advise` table.
- `scripts/check-wp5-trial-record.sh` - structural check of a trial record.
- `wp5-trial-page-skeleton.py` - skeleton generator for a trial record.
- `redact-weston-log` - redaction of Weston journal and debug logs.
