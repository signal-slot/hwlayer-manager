# C example run record: `examples/c/build-and-run.sh`

Tag: **observed (2026-11-29), host only.**

This records one run of the C consumer of `ce_advise` (`examples/c/advise_min.c`)
from a clean checkout. It says nothing about any board or display, and nothing
about timing. Hardware is **not measured**; no timing was taken.

## Setup

| Item | Value |
|---|---|
| Date | 2026-11-29 |
| Commit | `a5947bb1341b28835c0d82865730225db7b70c89` |
| rustc | 1.99.0 (b940084d7 2026-09-28) |
| cargo | 1.99.0 (5f94df478 2026-08-27) |
| gcc | 16.2.1 20260926 (Gentoo 16.2.1_p20260926 p1) |
| clang | 23.1.6 |
| default `cc` | gcc 16.2.1 20260926 |

The checkout was made with `git worktree add --detach <scratch>/co HEAD`
under the task's scratch directory (not the working tree). Paths below are
relative to that checkout.

## Does the script honour `CC`?

Yes: `examples/c/build-and-run.sh` uses `cc=${CC:-cc}` and compiles with
`$cc -std=c99 -Wall -Wextra -Werror -pedantic`. So the default run uses `cc`,
and the two other runs set `CC`.

## Commands

```sh
cargo fetch --locked
sh examples/c/build-and-run.sh              # default compiler (cc)
CC=gcc   sh examples/c/build-and-run.sh
CC=clang sh examples/c/build-and-run.sh
```

All three were run from the repository root of the clean checkout (the script
changes to the root itself). The runs were started through a small wrapper
that only sets `CC` and calls the same script; it is not part of the
repository.

## Results

| Run | Compiler used | Result | Warnings |
|---|---|---|---|
| default | `cc` (gcc 16.2.1) | PASS | none |
| `CC=gcc` | gcc 16.2.1 | PASS | none |
| `CC=clang` | clang 23.1.6 | PASS | none |

Each run ended with `PASS  output matches examples/c/advise_min.expected` and
printed the same five lines:

```
status: CE_OK (0)
layer_count: 2
layer 0: placement=plane blocker=none plane=31 plane_index=0 zpos=0 source=0,0 1280x800 destination=0,0 1280x800
layer 1: placement=plane blocker=none plane=51 plane_index=1 zpos=1 source=0,0 128x128 destination=64,0 128x128
compose: none
```

Notes:

- The C step uses `-Wall -Wextra -Werror -pedantic`, so any warning would have
  failed the run. None appeared for gcc or clang.
- The first (default) run compiled the three crates (`composition-core`,
  `composition-ffi`, `composition-ffi-staticlib`) in the release profile; the
  later runs reused that build. The `cargo fetch --locked` step printed
  nothing and no network error was seen.
- The default-compiler exit status was seen as the script's `PASS` line; the
  gcc and clang runs were checked the same way.

## What this does and does not show

- observed (2026-11-29): on this host, the C example builds against the host
  staticlib with gcc and with clang and its output matches the expected file.
- Not shown: any other host, libc, compiler version, or architecture; any
  board; any display or lease use; any timing. Those are **not measured**.
