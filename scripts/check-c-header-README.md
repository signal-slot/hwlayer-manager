# check-c-header

Compiles a C header as C99 and as C++11, syntax only, warnings as errors.
Host-only; builds and links no Rust.

    sh scripts/check-c-header.sh [HEADER]

`HEADER` defaults to `include/composition_engine.h` if present, otherwise
`crates/composition-ffi/include/composition_engine.h` (the header's actual
location in this repository).

## What is checked

A temporary translation unit (under `$TMPDIR`, which must be set) holds only
`#include "<header>"` and an empty function. It is compiled with
- C: `${CC:-cc} -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only`
- C++: `${CXX:-c++} -std=c++11 -Wall -Wextra -Werror -fsyntax-only`

with `-I` set to the header's directory.

## Output and exit status

`OK c`, `OK c++`, or `FAIL <lang> (<compiler>):` followed by the compiler
output. Exit 1 if any language fails, 0 otherwise.

## Missing compilers

If the compiler is not found, `SKIP c|c++: <compiler> not found` is printed
and that language does not count as a failure.

## Test

    sh scripts/check-c-header.test.sh

Covers the real header (diagnostics are printed if it fails), a small valid
header, and a deliberately broken one (must fail).
