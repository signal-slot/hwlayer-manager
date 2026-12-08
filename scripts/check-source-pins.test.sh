#!/bin/sh
# Self-test for check-source-pins.sh.
# Run: sh scripts/check-source-pins.test.sh
# Uses fixtures in scripts/testdata/check-source-pins/; no network.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-source-pins.sh
fx=$here/testdata/check-source-pins
fail=0

check() { # NAME WANT_RC PATTERN [ARGS]
    name=$1 want=$2 pat=$3
    shift 3
    got=$(sh "$script" "$@" 2>&1)
    rc=$?
    if [ "$rc" != "$want" ]; then
        echo "FAIL $name: exit $rc, want $want"; printf '%s\n' "$got"; fail=1
    elif [ -n "$pat" ] && ! printf '%s\n' "$got" | grep -Fq -- "$pat"; then
        echo "FAIL $name: output lacks '$pat'"; printf '%s\n' "$got"; fail=1
    else
        echo "ok   $name"
    fi
}

check pinned-blob 0 "0 unpinned" "$fx/pinned-blob.md"
check tag-url 0 "0 unpinned" "$fx/tag-url.md"
check table-row-sha 0 "0 unpinned" "$fx/table-row.md"
check unpinned-main 1 "unpinned-main.md:2: unpinned https://github.com/zephyrproject-rtos/zephyr/blob/main/" "$fx/unpinned-main.md"
check unpinned-fenced 1 "unpinned-main.md:5: unpinned" "$fx/unpinned-main.md"
check cgit-branch 1 "cgit-branch.md:1: unpinned" "$fx/cgit-branch.md"
check version-tags 0 "0 unpinned" "$fx/version-tag-ok.md"
check version-tag-bad 1 "5 unpinned" "$fx/version-tag-bad.md"
check version-tag-scarthgap 1 "version-tag-bad.md:2: unpinned" "$fx/version-tag-bad.md"
check version-tag-nightly 1 "version-tag-bad.md:5: unpinned" "$fx/version-tag-bad.md"
check skipped 0 "0 unpinned" "$fx/skipped.md"
check mixed 1 "2 unpinned" "$fx/pinned-blob.md" "$fx/unpinned-main.md"
check unknown-option 2 "usage:" --bogus
check missing-file 2 "no such file" "$fx/nope.md"

[ "$fail" = 0 ] && echo "all passed"
exit "$fail"
