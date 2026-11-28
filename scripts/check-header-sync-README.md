# check-header-sync

`scripts/check-header-sync.sh [REPO_ROOT]` checks that
`crates/composition-ffi/include/composition_engine.h` declares every
`pub extern "C" fn` / `pub unsafe extern "C" fn` of
`crates/composition-ffi/src/lib.rs`, and the reverse. POSIX sh plus
grep/sed/awk/sort/comm. `REPO_ROOT` defaults to the script's repository.

Note: the header lives under `crates/composition-ffi/include/`, not a
top-level `include/`.

| Exit | Meaning |
| --- | --- |
| 0 | in sync, prints `ok` |
| 1 | mismatch, one line each: `missing from header: NAME` or `missing from composition-ffi: NAME` |
| 2 | a file is missing (message on stderr) |

Matching rules: Rust functions are lines starting with
`pub [unsafe] extern "C" fn` (function-pointer types are ignored). Header
prototypes are column-0 lines containing `(`, excluding
`typedef`/`struct`/`enum`/`union`; macro continuation lines (indented) and
comments are ignored. Only names are compared, not signatures. Not wired into
check-all.sh or CI.

Test: `sh scripts/check-header-sync.test.sh` (fixtures under `$TMPDIR`, plus
the real repository).
