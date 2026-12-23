# check-readme-docs

Checks that `docs/README.md`, the index of `docs/`, links every other
top-level entry of `docs/`, files and directories alike. POSIX `sh`, no
dependencies.

```
sh scripts/check-readme-docs.sh [repo-root]
```

For each entry `docs/<name>` other than the index itself it looks in
`docs/README.md` for a Markdown link target `](<name>)`, `](<name>/` or
`](<name>#`. It prints `missing docs/<name>` for each entry without one and
exits 1, or prints `ok` and exits 0. A missing `docs/README.md` is an error:
message on standard error, exit 2. The default root is the repository holding
the script.

A link to a file inside a directory (`](sub/x.md)`) counts as a link to the
directory. The script does not check that a link resolves;
`scripts/check-md-links.sh` and `scripts/check-doc-links.sh` do that.

## Test

```
sh scripts/check-readme-docs.test.sh
```

Builds fake repositories under a `mktemp` directory (in `$TMPDIR`) and covers
all linked, one missing (a mention in prose does not count), a directory
linked directly or through a file in it, the index not linking itself and a
missing `docs/README.md`.
