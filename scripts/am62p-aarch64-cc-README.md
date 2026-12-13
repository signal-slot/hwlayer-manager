# am62p-aarch64-cc.sh

Builds a static aarch64 Linux C program, for the A53 producer of M3-03 (`docs/m3-03-a53-producer-design.md` §5). The Rust counterpart is `cross-aarch64.sh`.

```sh
scripts/am62p-aarch64-cc.sh -o OUT SRC... [CFLAGS]   # prints OUT on stdout
scripts/am62p-aarch64-cc.sh --print-cc               # print the compiler path
```

It compiles with `-static -O2 -Wall -Wextra -Werror` plus any extra flags (arguments starting with `-`; everything else is a source file).

## Compiler

1. `aarch64-linux-gnu-gcc` from `PATH`, if present (`HWL_AARCH64_CC_FORCE_ARM=1` skips this).
2. Otherwise the official Arm GNU Toolchain `aarch64-none-linux-gnu`, x86_64 Linux host, version `14.3.rel1`, from `developer.arm.com`, checked against a pinned sha256 (in the script), extracted into its own directory and reused on later runs. Needs `curl` or `wget` and `xz` on the first run only (about 150 MB download).

Cache: `${CONNECTED_DEPS_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/hwlayer-manager}/arm-gnu-aarch64/<version>/`. The script writes only there (and to `OUT`) and refuses a cache under `/tmp`, `/var/tmp` or the repository. Clear it by removing that directory. Progress goes to stderr; stdout carries only `OUT` or the compiler path.

## Test

`sh scripts/am62p-aarch64-cc.test.sh` uses fake compilers on `PATH` and a pre-populated fake cache: argument handling, the cache path, the refusals. No download.

## Real run

Observed 2026-12-13 on the task host (x86_64 Linux, no aarch64 gcc on `PATH`, first run, so the toolchain was downloaded and the sha256 verified; about 3 minutes in total), building a hello-world C file:

- compiler: `aarch64-none-linux-gnu-gcc (Arm GNU Toolchain 14.3.Rel1 (Build arm-14.174)) 14.3.1 20250623`
- `file`: `ELF 64-bit LSB executable, ARM aarch64, version 1 (GNU/Linux), statically linked, for GNU/Linux 3.7.0, with debug_info, not stripped`

The binary was not run on a board.
