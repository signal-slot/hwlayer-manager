# check-demo-paths

`scripts/check-demo-paths.sh [FILE]` checks that the repository paths and cargo names a Markdown file mentions exist. The default file is `docs/wp5-demo.md`. It is POSIX `sh` and needs `awk`, `sed`, `find` and `grep`. It does not build anything and touches no network or board.

```sh
sh scripts/check-demo-paths.sh docs/wp5-demo.md
```

## What it extracts

Only text in inline code spans and fenced blocks is read. Each is split into words.

| Word | Check |
|---|---|
| starts with `scripts/`, `crates/`, `tools/`, `docs/`, `backends/`, `include/`, `examples/` or `tests/` | the file or directory exists (a `#anchor` or `:line` suffix and trailing `.` or `:` are dropped) |
| after `-p` / `--package` on a `cargo` line | a package name of a member listed in the workspace `Cargo.toml` |
| after `--example` | a file `*/examples/<name>.rs` under `crates/`, `tools/` or `backends/`, or a `name = "<name>"` in one of their `Cargo.toml` files |
| after `--bin` | a `name = "<name>"` in one of those `Cargo.toml` files, or `src/bin/<name>.rs` |

Ignored: board paths (`/tmp/...`, `/usr/...`, `/dev/...`; absolute paths never start with a checked directory word), words containing `$`, `*` or `...`, `<placeholder>` text (split at `<` and `>`), `target/...` build output, and `-p` of other commands such as `mkdir -p`.

## Output and exit status

One line per missing reference, `missing <path|crate|example|bin>: <name> (<file>)`. Exit 0 if nothing is missing, 1 if something is, 2 on a usage error (file not found, no `Cargo.toml`). `DEMO_ROOT` overrides the repository root (default: the parent of `scripts/`); the test uses it.

## Test

`sh scripts/check-demo-paths.test.sh` builds a throwaway tree under `$TMPDIR` with inline fixture documents and covers a passing doc, a missing script, a missing example and crate, ignored board paths, and a missing input file.

## Limits

- Prose outside backticks is not read. A path split across lines or written with a shell variable is not checked.
- A word that merely starts with a checked directory name is treated as a path.
- Not wired into CI or `scripts/check-all.sh`.
