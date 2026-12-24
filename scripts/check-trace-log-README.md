# check-trace-log.sh

Checks trace logs against the header rules of
[`docs/trace-format.md`](../docs/trace-format.md) (section 3.1 version,
section 5.1 `# date:` line and the not-a-hardware-result comment). POSIX
`sh` and `awk`, no other dependencies. Only the shape is checked, as the
doc does; no date is validated as a real calendar date.

    sh scripts/check-trace-log.sh run1.log run2.log

One result per log on stdout: `ok`, or `fail <file>:<line>: <reason>` (the
first failure of that log only). Warnings go to stderr.

## Exit codes

| code | meaning |
|---|---|
| 0 | every log passed (warnings do not change this) |
| 1 | at least one log failed; every log is still reported |
| 2 | usage error: no arguments, an argument starting with `-`, or an unreadable file (nothing is checked) |

## Rules

A log passes when all of these hold. Carriage returns at line end are ignored.

- **CETRACE line.** At least one line starting with `CETRACE`; otherwise
  `no CETRACE line` (reported at line 1, so an empty file fails).
- **Version.** Every `CETRACE` line has `v=1` as its first field. Another
  or missing version fails with `unsupported or missing version`.
- **Compose line.** An `ev=compose` line has its fields checked as in
  `docs/trace-format.md` 3.4: `seq`, `t`, `at`, `out`, `sub`, `dst` and
  `pixels` unsigned decimals without leading zeros; `blended` is `-` or
  strictly ascending layer indices below 16 joined by `;`; `blend_dur` is
  optional; any other field (`dur`, `tev`, `result`, a repeat) or a missing
  one fails at that line. No rule ties events together here, so a blended
  layer's `released` at blend time (design section 7) is not an issue.
- **Date.** A comment line `# date: YYYY-MM-DD` (`:` or `=`, white space
  optional, nothing after the date but white space). Missing, or a line
  that is not of this shape, fails with `no "# date: YYYY-MM-DD" comment
  line`. The line may repeat; a copy with a different date fails with
  `date … differs from …`, naming the first line.
- **Host and dry runs.** If a comment line mentions `host`, `vkms` or
  `dry run` (also `dry-run`, `dryrun`), a comment line containing `not a
  hardware result` must also exist; otherwise the log fails, at the
  marking line. Matching ignores case.

## Errors and warnings

Errors are the failures above and set exit 1. There is one warning, which
leaves the result `ok` and exit 0: the log is neither marked as a
host/dry/vkms run nor says `not a hardware result`, and it has no hardware
evidence comment (`hardware evidence` or `board:` / `board=`). It is
printed as `warn <file>: …` on stderr, so a log of unknown origin is
flagged without being rejected.

The script does not prove a log came from hardware: a board log passes on
the header text alone.

## Test

`scripts/check-trace-log.test.sh` covers each rule, the exit codes and the
warning. Its fixtures in `scripts/testdata/check-trace-log/` are synthetic,
not board data.

## Mixed logs and what is not checked

A board log may mix harness output (`harness`, `session`, `commit step=...`,
`VERDICT ...`) with `CETRACE` lines. Only two kinds of line are read: lines
starting with `CETRACE`, and comment lines starting with `#`. All other lines
are skipped.

Event types are checked: the third field of every `CETRACE` line must be
`ev=` with one of the ten names of section 3.4 (`hdr`, `check`, `validate`,
`commit`, `latched`, `released`, `dropped`, `latch_timeout`, `device_lost`,
`caps_changed`). Anything else, a misspelling such as `latchd` or a missing
`ev=`, fails with `unknown event type "<value>"` at that line. The script does
not check event fields or counts. It does not count
`commit`, `latched`, `released` or `dropped`. For the counts, see
[`trace-to-metrics-README.md`](trace-to-metrics-README.md) (`commit`, `latched`,
`dropped`, `latch_timeout`) and the format rules in
[`docs/trace-format.md`](../docs/trace-format.md).

## Example

The sample logs in `scripts/testdata/trace-samples/` are synthetic and have no
`# date:` line, so the script rejects them as they are:

    $ sh scripts/check-trace-log.sh scripts/testdata/trace-samples/hold.log
    fail scripts/testdata/trace-samples/hold.log:1: no "# date: YYYY-MM-DD" comment line

With two comment lines added at the top of a copy of `hold.log`
(`# date: 2026-01-01` and `# host run, not a hardware result`), the same
`CETRACE` and harness lines pass:

    $ sh scripts/check-trace-log.sh hold-dated.log
    ok

A `v=2` line, as in `bad-unknown-version.log`, fails with `unsupported or
missing version "2" (supported: v=1)` once a date line is present.
