# check-spdx.sh

Reports git-tracked source files that have no SPDX licence header.

    sh scripts/check-spdx.sh [--strict] [path...]

- **Scope:** `git ls-files -- '*.rs' '*.c' '*.h' '*.sh'`. Other file types are not scanned.
- **Header:** a file passes if one of its first 10 lines contains `SPDX-License-Identifier:`. The licence named is not checked.
- **Output:** `missing SPDX: <path>` per failing file, then one summary line (`check-spdx: N of M files missing an SPDX header`).
- **Paths:** optional files or directories limit the scan (relative to the current directory, inside the repository).
- **Exit codes:** 0 by default, even with findings; with `--strict`, 1 if any file is missing a header; 2 on usage error (unknown option, or not a git repository).
- **Tools:** POSIX sh, git, grep, head, sed.

## Why it only reports

Which licence the repository uses (Apache-2.0 or MIT) is an open owner decision, so the script neither adds headers nor fails by default. It is not wired into CI or `check-all.sh`. `--strict` is for use once the owner has decided and headers exist.

Test: `sh scripts/check-spdx.test.sh` (builds a temporary git repository under `$TMPDIR`, or the current directory if unset).
