#!/bin/sh
# Run every scripts/*.test.sh and scripts/**/*.test.sh host test from the
# repository root and report one result line per test.  POSIX sh.
#
# This is a plain runner: it finds every test, runs it, and reports pass or
# fail.  It never skips, never fixes and never edits anything.  For the
# pull-request CI step list, and for a lint list that skips tests whose
# tools are missing, see scripts/check-all.sh.
#
# Usage: sh scripts/run-script-tests.sh [--list] [pattern]
#        sh scripts/run-script-tests.sh --help
#
#   --list  print the repository-relative path of every test, one per line,
#           in the same order the runner would use, and exit 0.  Nothing is
#           run and no summary is printed.
#   --help  print this usage and exit 0.
#   pattern optional; run (or --list) only the tests whose path contains it
#           as a substring or matches it as a shell glob (e.g. am62p, 'afbc-*').
#           A pattern matching nothing prints the note and exits 0.
#
# Without options every file matching scripts/*.test.sh or
# scripts/**/*.test.sh runs as `sh scripts/<name>.test.sh` (any directory
# under scripts/) from the repository root, in LC_ALL=C name order.  A test
# passes when sh exits 0 and fails on any other exit status (including a
# signal or a missing file).
#
# Per-test output is exactly one line, then one summary line:
#
#   PASS scripts/<name>.test.sh
#   FAIL scripts/<name>.test.sh
#   summary: <passed> passed, <failed> failed, <total> total
#
# On a fail the test's exit status and its captured output follow the FAIL
# line, indented, to make triage possible; passes stay silent.
#
# Exit status:
#   0  every test passed (no tests found prints a note and also exits 0)
#   1  at least one test failed
#   2  runner error: unknown option, or no scratch directory
#
# Temporary files: the runner's own scratch directory, and the $TMPDIR each
# test inherits, live under ${TMPDIR:-.} (the current directory when TMPDIR
# is unset); never under a hard-coded /tmp.  Each run gets a fresh scratch
# directory, removed on exit.
#
# A test whose first line is a bash shebang (#!/bin/bash, #!/usr/bin/env
# bash, with or without arguments) runs as `bash FILE`; if bash is not
# installed that test FAILs with a message.  All others run under sh.
#
# Environment: RUN_SCRIPT_TESTS_DIR (relative to the repository root or
# absolute) replaces the default scripts directory to scan; for testing.
#
# See scripts/run-script-tests-README.md.

set -u

usage() {
    printf 'usage: sh scripts/run-script-tests.sh [--list] [pattern]\n'
    printf '       sh scripts/run-script-tests.sh --help\n'
}

die() {
    printf 'run-script-tests: %s\n' "$1" >&2
    usage >&2
    exit 2
}

list_only=0
pattern=
while [ $# -gt 0 ]; do
    case $1 in
        --list) list_only=1 ;;
        --help | -h) usage; exit 0 ;;
        --) die "nothing after -- is expected" ;;
        -*) die "unknown option: $1" ;;
        *) [ -z "$pattern" ] || die "only one pattern is accepted: $1"
           pattern=$1 ;;
    esac
    shift
done

# Work from the repository root no matter where the caller stands; this
# script lives one level below it.
here=$(cd "$(dirname "$0")" && pwd) || die "cannot resolve this script's directory"
root=$(cd "$here/.." && pwd) || die "cannot resolve the repository root"

scratch=$(mktemp -d "${TMPDIR:-.}/run-script-tests.XXXXXX") ||
    die "cannot create a scratch directory under ${TMPDIR:-.}"
# Pin it to an absolute path: the runner changes directory below, and a
# relative scratch path (the ${TMPDIR:-.} fallback) would then point
# somewhere else, including in the cleanup trap.
case $scratch in
    /*) ;;
    *) scratch=$(cd "$scratch" && pwd) ||
           die "cannot resolve the scratch directory $scratch" ;;
esac
trap 'rm -rf "$scratch"' EXIT HUP INT TERM
list=$scratch/tests
out=$scratch/out
mkdir "$scratch/tmp" || die "cannot create the scratch test directory"

# The list, in the order the runner uses.  LC_ALL=C keeps it stable.
(
    cd "$root" || exit 1
    d=${RUN_SCRIPT_TESTS_DIR:-scripts}
    [ -d "$d" ] || exit 0
    find "$d" -type f -name '*.test.sh' -print
) | LC_ALL=C sort >"$list" || die "cannot list the tests under scripts/"

# Optional pattern: keep only the tests whose repository-relative path
# contains it as a substring, or matches it as a shell glob.
if [ -n "$pattern" ]; then
    : >"$scratch/filtered"
    while IFS= read -r t; do
        case $t in
            *"$pattern"*) printf '%s\n' "$t" ;;
            $pattern) printf '%s\n' "$t" ;;
            */$pattern) printf '%s\n' "$t" ;;
        esac
    done <"$list" >"$scratch/filtered"
    mv "$scratch/filtered" "$list"
fi

if [ "$list_only" -eq 1 ]; then
    while IFS= read -r t; do
        printf '%s\n' "$t"
    done <"$list"
    exit 0
fi

cd "$root" || die "cannot enter the repository root $root"
# Children scratch under the run's scratch directory, itself under
# ${TMPDIR:-.}; they must not scatter the repository with scratch files.
TMPDIR=$scratch/tmp
export TMPDIR

total=0
passed=0
failed=0
while IFS= read -r t; do
    total=$((total + 1))
    # Honor the shebang: a first line naming bash runs under bash, anything
    # else under sh.  A needed but missing bash is a FAIL, never a skip.
    interp=sh
    first=
    IFS= read -r first <"$t" || :
    case $first in
        '#!'*bash | '#!'*bash\ * | '#!'*bash'	'*) interp=bash ;;
    esac
    if [ "$interp" = bash ] && ! command -v bash >/dev/null 2>&1; then
        printf 'run-script-tests: bash is required by %s but is not installed\n' "$t" >"$out"
        false
    elif "$interp" "$t" >"$out" 2>&1; then
        printf 'PASS %s\n' "$t"
        passed=$((passed + 1))
    else
        rc=$?
        printf 'FAIL %s\n' "$t"
        failed=$((failed + 1))
        printf '  exit status %s\n' "$rc"
        if [ -s "$out" ]; then
            printf '  output:\n'
            sed 's/^/    /' "$out"
        fi
    fi
done <"$list"

if [ "$total" -eq 0 ]; then
    printf 'note: no scripts/*.test.sh or scripts/**/*.test.sh tests found'
    [ -z "$pattern" ] || printf " matching '%s'" "$pattern"
    printf '\n'
fi
printf 'summary: %s passed, %s failed, %s total\n' "$passed" "$failed" "$total"

if [ "$failed" -gt 0 ]; then
    exit 1
fi
exit 0
