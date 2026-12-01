# check-wp5-demo-pins

`sh scripts/check-wp5-demo-pins.sh [FILE]` (default `docs/wp5-demo.md`) checks every
40-hex SHA in a Markdown file with `git cat-file -e <sha>^{commit}`. POSIX sh, runs under dash,
no network.

- SHA found: `ok <sha>`.
- SHA not found: `warn not in this repository: <sha> (file:line)`, exit stays 0, because some
  pins are of other projects.
- SHA not found and the line says `this repository` or `This page`:
  `missing this-repository commit: <sha> (file:line)`, exit 1.
- Exit 2: file missing or not a git repository. `DEMO_ROOT` overrides the repository root.

## Paths

Repository paths (`scripts/`, `tools/`, `crates/`, `docs/`, `include/`, ...) are not checked
here. `scripts/check-demo-paths.sh` already covers them (it also checks cargo names), so run
both: `sh scripts/check-demo-paths.sh && sh scripts/check-wp5-demo-pins.sh`.

## Limits

A shallow clone lacks old commits, so a this-repository pin can be reported missing; fetch
full history first. Only whole 40-hex words count; abbreviated SHAs are not checked.

Test: `sh scripts/check-wp5-demo-pins.test.sh` (fixture repo under `$TMPDIR`).
