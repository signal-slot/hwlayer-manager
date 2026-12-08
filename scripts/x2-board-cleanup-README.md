# x2-board-cleanup.sh

Removes deployed board binaries after a session. It only deletes regular
files (or a final symlink itself) under `/tmp/`.

```
X2_SSH='ssh <dest>' scripts/x2-board-cleanup.sh [--dry-run] [-f MANIFEST] [PATH...]
```

- `X2_SSH` is a command prefix (word-split) that runs a shell on the board;
  the script feeds it `sh -s -- ...` on stdin. Unset: runs locally.
- `-f MANIFEST`: one path per line; blank lines and `#` comments ignored.
- `--dry-run`: prints `WOULD-REMOVE` / `MISSING`, removes nothing.
- `X2_CLEANUP_ROOT`: test-only replacement for `/tmp`; refused (exit 2)
  when `X2_SSH` is set.

## Refused (exit 1, nothing removed, all paths are checked first)

Anything not strictly below `/tmp/`; `/tmp` itself; a `..`, `.` or empty
component (`//`); a trailing slash; any character outside
`A-Za-z0-9._/+@%=,:-` (so no globs, spaces, quotes, `$`); a path whose
parent directory resolves (`pwd -P`, on the board) outside `/tmp`
(symlink escape); a directory or non-regular file. A final symlink is
unlinked, never followed.

## Output and exit status

One line per path: `REMOVED`, `MISSING` or `WOULD-REMOVE`, then a
`removed N, missing M` summary. Missing files are not an error.
Exit: 0 ok, 1 refused, 2 usage, 3 board command failed.

The script runs with `set -f`: its path lists are split unquoted, and
without that a glob such as `/tmp/*` was expanded to real files before the
check, so each match passed it. Now a glob reaches the check literally and
is refused. `/tmp/yakogl-kexec` (kept by yakogl on the shared board) is
never touched unless named; the test pins that for manifests, `/tmp`,
`/tmp/` and globs.

No addresses or host names are stored; pass the destination only through
`X2_SSH` in the environment. Test: `scripts/x2-board-cleanup.test.sh`.
