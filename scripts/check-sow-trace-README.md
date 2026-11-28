# check-sow-trace.sh

Checks that `docs/sow-traceability.md` points at files that exist.

```sh
sh scripts/check-sow-trace.sh [--wp5-status] [repo-root]
```

- Reads every Markdown table row. Each Markdown link target and each backticked
  repository path (starting with `docs/`, `scripts/`, `crates/`, `tools/`,
  `tests/`, `include/`, `backends/`, `examples/`, `.github/`, or a top-level
  `*.md`, `*.sh`, `*.toml`, `*.lock`, `LICENSE`, `NOTICE`) must exist.
  Tokens with spaces, globs, `<>`, `{}` or `...`, URLs and `#anchors` are skipped.
- `--wp5-status` prints `report:` lines for WP5 rows whose status cell says
  "not started" or whose evidence cell starts with "None". This is a report
  only: it does not change the exit code.
- Exit 0: ok. Exit 1: one `file:line: missing PATH` line per finding.
  Exit 2: usage error or missing `docs/sow-traceability.md`.
- Test: `sh scripts/check-sow-trace.test.sh` (fixture trees under `$TMPDIR`).
- Not wired into `scripts/check-all.sh`.
