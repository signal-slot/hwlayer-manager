# wp0-later-run.sh

Board-agnostic runner for the three SoW WP0 "Later" scenarios of `drm-harness`: `video-ui`, `priority-hold` and `producer-crash --producers external`, all with `--source master`. It runs on the board, under `/tmp`, with a cross-built harness (`scripts/cross-aarch64.sh`). It never stops or starts a display manager or compositor; the session does that (display-guard or the display-owner steps) before and after.

## Usage

```sh
scripts/wp0-later-run.sh [--dry-run] [--connector NAME] [--seconds N] \
    [--device PATH] [--hold N] HARNESS OUTDIR
```

- `HARNESS`: the drm-harness binary. `OUTDIR`: a new directory under `/tmp`.
- `--device` (default `/dev/dri/card0`), `--connector`, `--seconds` (default 8) are passed to the harness.
- `--hold N` (default 15): seconds to wait after `PICTURE NOW: <scenario>` is printed, so the camera or KVM picture can be taken before the scenario starts. The scenario's own `--seconds` hold then keeps the picture on the panel. `--hold 0` does not wait.
- `--dry-run`: prints the markers and command lines; runs and creates nothing.

POSIX `sh`, no bashisms (busybox ash is enough).

## Output

In `OUTDIR`: `session.txt` (UTC date, `uname -r`), `topology.log` (`drm-harness ... topology`; the harness has no such command yet, so the file then holds its error and the summary says so), `commands.txt` (exact command lines), `<scenario>.log` (header, harness output, `EXIT n`) and `summary.txt`. The summary ends with the `VERDICT` line of each scenario (`MISSING` if there is none).

Exit status: 0 all three PASS; 1 a scenario failed or has no PASS verdict; 2 usage error.

The runner writes no host names, addresses or serials. The harness output is stored as it is, so check the logs with `scripts/check-no-board-secrets.sh` before committing them.

## Test

`bash scripts/wp0-later-run.test.sh` runs the dry run and real runs against a shell stub that prints `VERDICT` lines.
