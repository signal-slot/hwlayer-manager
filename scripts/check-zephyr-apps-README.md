# check-zephyr-apps.sh

Lints the layout of the Zephyr board-test apps. POSIX `sh`, no dependencies.
It reads files only; it does not build anything (building is
`scripts/build-zephyr-apps.sh`). Layout and how to write an app:
[tests/board/README.md](../tests/board/README.md).

    sh scripts/check-zephyr-apps.sh [repo-root]

`repo-root` defaults to the parent of `scripts/`. Every directory directly
under `<root>/tests/board/` and `<root>/tests/zephyr/` is one app; a missing
parent directory is skipped.

## What it checks per app

| check | failure text |
|---|---|
| `CMakeLists.txt`, `prj.conf` and `README.md` exist | `missing <file>` |
| `src/` exists, or the app compiles sources outside it (below), or it is in the [shared-source case](#shared-source) | `missing src/ and CMakeLists.txt names no source file outside the app`, `missing src/ and source file not found: <path>...`, or `missing src/ and ../<app>/src is missing or has no source file` |
| `src/` holds at least one `*.c`, `*.cpp`, `*.cc`, `*.S` or `*.rs` file | `src/ has no source file` |
| `README.md` contains the text `west build` | `README.md has no west build command` |
| no IPv4 address anywhere in the app (version-like numbers such as `1.2.3` do not match) | `contains an IPv4 address` |
| no `/dev/tty...` path; `/dev/ttyRPMSG*` (the Linux rpmsg node) is allowed | `contains /dev/tty` |
| no `password`, case-insensitive | `contains password` |

The last three scan every text file under the app and keep board addresses,
serial paths and credentials out of the repository (see
[CONTRIBUTING.md](../CONTRIBUTING.md)).

## Apps without `src/`

An app may compile a sibling app's sources instead of holding a copy
(`tests/board/mps2_an500_blend_check` builds
`../rt1170_blend_check/src/main.c`). It passes the `src/` rule only if its
`CMakeLists.txt` names at least one source file by a relative path that leaves
the app, and every such file exists.

The check reads the CMake text; it does not run CMake.

- Only arguments of `target_sources`, `zephyr_sources` and
  `zephyr_library_sources` (and their `_ifdef` forms) count, and only those
  ending in `.c`, `.cpp`, `.cc`, `.S` or `.rs`.
- Variables made by `set()` or `get_filename_component(... ABSOLUTE)`,
  `${CMAKE_CURRENT_SOURCE_DIR}` and `${CMAKE_CURRENT_LIST_DIR}` are followed.
  Nested references (`${A_${B}}`) are not.
- Absolute paths and arguments with any other variable (for example a module
  directory from the Zephyr workspace) are ignored.
- `if()` blocks are not evaluated: a source in any branch counts and must exist.

## Output and exit codes

One line per app: `ok <app dir>`, or `fail <app dir>: <reason>; <reason>`
listing every failed check. All apps are checked even after a failure.
No apps at all prints nothing.

| code | meaning |
|---|---|
| 0 | every app passed (or there are none) |
| 1 | at least one app failed |

## Shared source

An app under `tests/board/` whose `CMakeLists.txt` names no source file outside
the app (as described above) may still have no `src/`, if it names a sibling's
source directory, for instance to pass it to a variable or an include path:

- its `CMakeLists.txt` names `../<app>/src`, optionally after
  `${CMAKE_CURRENT_SOURCE_DIR}/` or `${CMAKE_CURRENT_LIST_DIR}/` and
  optionally followed by `/<file>`, where `<app>` is another directory under
  `tests/board/`; and
- every such directory exists and holds a source file, else the failure is
  `missing src/ and ../<app>/src is missing or has no source file`.

This case reads the text and does not run CMake: text after `#` is ignored, and
a path built from other variables is not recognised. It does not apply under
`tests/zephyr/`. The other rules apply unchanged.

## Self-test

`scripts/check-zephyr-apps.test.sh` builds fixture apps in a temporary
directory and checks one case per rule above (for an app without `src/`: a
sibling source that exists, one that does not, none, and variables that refer
to themselves), plus empty trees, apps in both
parent directories, a mixed good/bad tree, the `/dev/ttyRPMSG` exception and
the version-number case, and the shared-source cases. It prints `pass <name>` or `FAIL <name>` and exits
non-zero if any case fails. It runs on the host only.
