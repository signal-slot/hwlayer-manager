# metrics-page-skeleton.sh

POSIX sh. Prints a dated markdown skeleton of an observed board-metrics page
(`docs/observed/<soc>-metrics-<date>.md`) to stdout. It states that the
figures sit outside the milestones and say nothing about M1, M2 or M3, and
lists bandwidth and power as `not available (no instrument on the farm)`.
It claims no figure: unfilled fields are `TODO`.

    scripts/metrics-page-skeleton.sh --soc SLUG --date YYYY-MM-DD --board NAME
        [--drm-info FILE] [--metrics FILE] [--variant plane-alpha|yuv-top] [--runs N] [--guarded]

| Option | Meaning |
|---|---|
| `--soc SLUG` | required; lowercase slug, used in the raw-log path |
| `--date YYYY-MM-DD` | required; page title and `[observed DATE]` tags |
| `--board NAME` | board name for the title; `TODO` if omitted |
| `--drm-info FILE` | `key=value` lines: `kernel=`, `driver=`, `mode=`, `refresh_hz=`; other lines are ignored, missing keys stay `TODO` |
| `--metrics FILE` | `METRIC` lines (with optional `RUN` lines, as `trace-to-metrics.py` prints) become table rows; the run number counts `RUN` lines |
| `--variant plane-alpha` | Variant section gets a `VARIANT: plane-alpha` placeholder instead of `none` |
| `--variant yuv-top` | Variant section gets a `VARIANT: yuv-top` placeholder (the `m2scene --top-format` runs: never mixed with scene figures, not like-for-like with RGB boards) |
| `--runs N` | number of TODO rows when no `--metrics` (default 3) |
| `--guarded` | opt-in, off by default: adds a `Display guard` section (see below) for sessions run under `display-guard.sh` |

Section order: title, non-milestone statement, Setup, Commands, Per-run
figures, Median and spread, Variant, Not measured, Raw logs.
`--guarded` adds a `## Display guard` section between Variant and Not
measured. It holds: the units stopped (taken from the
`DISPLAY-GUARD stopped <unit>` lines), a link to `<soc>-metrics-<date>/restore.log`,
a restore-result row per unit, and the row `Weston active again, confirmed
over ssh (systemctl is-active)`. Every placeholder carries a `not measured`
tag until filled, so the skeleton passes `scripts/check-doc-tags.sh`. The
section says a failed restore is a finding and records the console or reset
recovery. Without `--guarded` the output is byte-identical to the output
before the option existed (the test checks a golden checksum and that
removing the section from guarded output gives the default output).

Evidence tags are written `[observed YYYY-MM-DD]`, the form
`scripts/check-doc-tags.sh` accepts. Values that look like an address, host
name, serial or UART path are replaced by `TODO`. Exit status 2 on usage
errors (missing `--soc` or `--date`, bad date, unreadable file).

Example:

    scripts/metrics-page-skeleton.sh --soc bcm2712 --date 2026-11-28 \
        --board "Raspberry Pi 5" --drm-info drm-info.txt \
        > docs/platform-capabilities.md (BCM2712 section)

Test: `sh scripts/metrics-page-skeleton.test.sh` (synthetic inputs only).
The test does not run `check-no-board-secrets.sh`, which scans git diffs
rather than files; it greps the output for addresses and UART paths instead.
