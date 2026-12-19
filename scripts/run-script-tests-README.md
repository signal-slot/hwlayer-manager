# run-script-tests

`run-script-tests.sh` is a plain host-test runner: it finds every
`scripts/*.test.sh` and `scripts/**/*.test.sh`, runs each with the interpreter its
shebang names (`bash` for a bash shebang, `sh` otherwise) from the
repository root, prints one result line per test and a summary, and exits
non-zero if any test failed. POSIX sh; no dependencies beyond `sh`, `find`,
`sort`, `mktemp` and `sed`.

```sh
sh scripts/run-script-tests.sh          # run every test
sh scripts/run-script-tests.sh --list   # print the test list only
sh scripts/run-script-tests.sh afbc     # only tests whose path contains "afbc"
sh scripts/run-script-tests.sh 'scripts/afbc-*'   # or a shell glob
sh scripts/run-script-tests.sh --help   # usage
```

The script is not wired into `.github/workflows/ci.yml`; run it by hand.
For the pull-request CI step list, and for a lint run that skips tests whose
tools are missing, see `scripts/check-all.sh`.

## What it does

- **Discovery.** Every file named `*.test.sh` under `scripts/`, any depth,
  in `LC_ALL=C` name order. Nothing is skipped and nothing is hard-coded;
  the list is exactly what `--list` prints.
- **Execution.** Each test runs as `<interp> scripts/<name>.test.sh` from
  the repository root (from any depth), where `<interp>` is `bash` when the
  first line is a bash shebang (`#!/bin/bash`, `#!/usr/bin/env bash`, with
  or without arguments) and `sh` otherwise. A bash test FAILs with a message
  if bash is not installed. The executable bit is irrelevant; the runner
  invokes the interpreter itself. A test with an `sh` shebang must pass under
  a POSIX sh such as dash (no `[[ ]]`, arrays, `local -a`, `$'..'`, `<<<`,
  `pipefail`, `echo -e`, `set -m` without a tty); use a bash shebang only when
  the test needs bash and the script under test is bash.
- **Verdict.** A test passes when its interpreter exits 0 and fails on any other exit
  status (non-zero, a signal, a missing file). The test's standard output
  and standard error are captured: a pass prints only its `PASS` line; a
  fail prints its `FAIL` line followed by the exit status and the captured
  output, indented.
- **Output.** Exactly one line per test and one summary line:

  ```text
  PASS scripts/alpha-mode-expect.test.sh
  FAIL scripts/decode-modifiers.test.sh
    exit status 3
    output:
      ...captured stdout+stderr, indented...
  summary: 1 passed, 1 failed, 2 total
  ```

- **Exit status.** `0` when every test passed (zero tests found also exits
  `0`, with a `note:` line), `1` when at least one test failed, `2` for a
  runner error (unknown option, argument, or no scratch directory).

## Pattern

One optional argument filters the tests (also with `--list`). A test is
kept when its repository-relative path contains the pattern as a substring,
or matches it as a shell glob (quote globs so your shell does not expand
them). A pattern that matches nothing prints the `note:` line and exits `0`;
a second pattern is a runner error (exit `2`).

## Temporary files

The runner's own scratch directory, and the `$TMPDIR` each test inherits,
are created under `${TMPDIR:-.}` (the current directory when `TMPDIR` is
unset) — never under a hard-coded `/tmp`. Each run gets a fresh scratch
directory, absolute-pinned, removed on exit. Tests may create scratch
below `$TMPDIR` as usual; because the runner points `$TMPDIR` at the run's
scratch, well-behaved tests leave no files in the repository.

## Conventions for tests it runs

- Name: `scripts/<name>.test.sh` (or a subdirectory under `scripts/`), so
  the runner finds it by name alone.
- Exit status is the verdict: `0` pass, anything else fail. Print whatever
  detail you like to stdout/stderr; on a fail the runner replays it.
- Scratch: use `$TMPDIR` (the usual `mktemp -d "${TMPDIR:-.}/tag.XXXXXX"`).
- A test may run from any working directory, like every existing test.

## Limits

- It runs every test it finds, with no skip logic: on a machine missing a
  tool a test needs (a cross toolchain, a board, a Python package) that
  test fails and the runner exits `1`.
- No timeout: a hanging test hangs the runner.
- It edits, fixes, or skips nothing, and writes nothing into the
  repository.
