# wp0-later-summary

`python3 -I scripts/wp0-later-summary.py [--camera SCENARIO=FILE]... LOG...`
turns the raw `drm-harness` logs of the WP0 "Later" scenarios `video-ui`,
`priority-hold` and `producer-crash` into the verdict table of the dated
observed page (`docs/wp0-later-scenarios.md` describes the method). Python 3,
standard library only. Self-test: `sh scripts/wp0-later-summary.test.sh`.

## Input

- `LOG...`: raw harness stdout, the one-line `kind key=value ...` records of
  `tools/drm-harness/src/record.rs` ending in `VERDICT <scenario> PASS|FAIL|BLOCKED <reason>`.
  Several scenarios may share a file. Records belong to the scenario of the
  last `session scenario=...` line. A later run of a scenario (later log, or
  later in the same log) replaces an earlier one. Other scenarios are ignored.
- `--camera SCENARIO=FILE`: the stdout of `scripts/camera-check.py` for that
  scenario's picture. Its last `VERDICT: PASS|FAIL` line is the camera verdict.
  Any other content gives `not measured`.

## Output

Markdown on stdout, always the three rows in this order:

`| scenario | harness verdict | camera verdict | notes |`

- Harness verdict: `PASS`, `FAIL`, `BLOCKED`, or `not measured` (no log or no
  `VERDICT` line).
- Notes are built from record fields, then the harness reason (`harness: ...`):
  - video-ui: `format`, `placed`, `yuv_plane`/`overlay_plane`, `fallback*`,
    `test_only`, `committed` give "NV12 placed on plane N" or "fallback (...)",
    `TEST_ONLY=...`, "committed for real".
  - priority-hold: `held_frames` (or the count of `priority_held=yes` records),
    `refused_frames` (or the count of records of a `refus*` kind, `refused=yes`
    or `result=refused`), `degraded`.
  - producer-crash: `killed`/`signal` or a `*kill*` record, `stale_handling`
    (`stale_action`, `stale_buffer`, `stale`), `unsafe_release`,
    `recovered_after` (`recovered_frames`, `recovery_frames`) or `recovered`.
- A field no record carries is left out. A row with no notes says `not measured`.

*The field names are the implementer's reading of the harness records before
the scenarios were registered (the fixtures are synthetic). Check them against
the real records once `video-ui`, `priority-hold` and `producer-crash` exist and
adjust the lists in `note_video`, `note_priority` and `note_crash`.*

## Redaction

Notes and reasons are scrubbed: URLs, `user@host`, MAC and IPv4 addresses,
dotted host names (file names such as `rotate.log` stay), `/dev/tty*` and
`/dev/serial*` paths, `serial ...` values and Toradex-style host names become
`<redacted>`; `|` becomes `/`. Device paths from `session` records are never
printed. It is a heuristic: still run `scripts/check-no-board-secrets.sh` on the
page.

## Exit status

0 table printed (a FAIL in a log is data), 2 usage or input error (no log,
unreadable file, unknown `--camera` scenario).
