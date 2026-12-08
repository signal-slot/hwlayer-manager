#!/bin/sh
# Test scripts/run-script-tests.sh: bash shebangs run under bash, others
# under sh, and a failing test makes the runner exit non-zero.  POSIX sh.
set -u
here=$(cd "$(dirname "$0")" && pwd) || exit 1
runner=$here/run-script-tests.sh
tmp=$(mktemp -d "${TMPDIR:-.}/rst-test.XXXXXX") || exit 1
case $tmp in /*) ;; *) tmp=$(cd "$tmp" && pwd) ;; esac
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
fail=0
check() { # name, condition result
    if [ "$2" -eq 0 ]; then printf 'ok   %s\n' "$1"
    else printf 'FAIL %s\n' "$1"; fail=1; fi
}
mkdir "$tmp/t" "$tmp/tmp"
cat >"$tmp/t/b.test.sh" <<'EOF'
#!/usr/bin/env bash
x=a
[[ $x == a ]] || exit 1
cat <<< "$x" >/dev/null
arr=(1 2); [ "${#arr[@]}" -eq 2 ]
EOF
printf '#!/bin/sh\nexit 0\n' >"$tmp/t/p.test.sh"
printf 'exit 0\n' >"$tmp/t/noshebang.test.sh"
out=$(TMPDIR=$tmp/tmp RUN_SCRIPT_TESTS_DIR=$tmp/t sh "$runner" 2>&1); rc=$?
check 'good dir exits 0' "$rc"
case $out in *"PASS $tmp/t/b.test.sh"*) r=0 ;; *) r=1 ;; esac
check 'bash-shebang test passes' "$r"
case $out in *"PASS $tmp/t/p.test.sh"*) r=0 ;; *) r=1 ;; esac
check 'sh test passes' "$r"
case $out in *'3 passed, 0 failed, 3 total'*) r=0 ;; *) r=1 ;; esac
check 'summary line' "$r"
printf '#!/bin/bash -e\nexit 3\n' >"$tmp/t/bad.test.sh"
out=$(TMPDIR=$tmp/tmp RUN_SCRIPT_TESTS_DIR=$tmp/t sh "$runner" 2>&1); rc=$?
[ "$rc" -ne 0 ]; check 'failing test makes runner exit non-zero' $?
case $out in *"FAIL $tmp/t/bad.test.sh"*) r=0 ;; *) r=1 ;; esac
check 'failing test reported' "$r"
exit "$fail"
