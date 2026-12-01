#!/bin/sh
# Self-test for check-scenario-rows.sh.
# Run: sh scripts/check-scenario-rows.test.sh
# Fixtures are created under $TMPDIR; the repository files are only read.
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-scenario-rows.sh
t=$(mktemp -d "${TMPDIR:-.}/csr-test.XXXXXX") || exit 2
trap 'rm -rf "$t"' EXIT HUP INT TERM
fails=0
ok() { echo "ok: $1"; }
bad() {
    echo "FAIL: $1"
    fails=$((fails + 1))
}

# mk DIR ROW...: write consistent b.sh, r.py and b.md fixtures with those rows.
mk() {
    d=$1
    shift
    mkdir -p "$d"
    list=$(echo "$*" | tr ' ' ',')
    pylist=$(echo "$*" | sed 's/[A-Z][0-9]*/"&"/g;s/" "/", "/g')
    {
        echo "#   --rows LIST     comma-separated rows to run, default $list;"
        echo "rows=$list"
        echo "for r in $*; do"
        echo "done"
    } >"$d/b.sh"
    echo "ROWS = [$pylist]" >"$d/r.py"
    echo '| # | name |' >"$d/b.md"
    for r in "$@"; do echo "| $r | **x** | A9 in text |" >>"$d/b.md"; done
}

# Pass case on the repository's own files.
if out=$(sh "$script" 2>&1); then ok "repository rows agree"; else bad "repository: $out"; fi

mk "$t/good" A1 A2 A3
if sh "$script" "$t/good/b.sh" "$t/good/r.py" "$t/good/b.md" >/dev/null 2>&1; then ok "fixture pass"; else bad "fixture pass"; fi

# Missing row: the python list lacks A3.
mk "$t/miss" A1 A2 A3
echo 'ROWS = ["A1", "A2"]' >"$t/miss/r.py"
out=$(sh "$script" "$t/miss/b.sh" "$t/miss/r.py" "$t/miss/b.md" 2>&1)
rc=$?
[ $rc -eq 1 ] && ok "missing row exits 1" || bad "missing row rc=$rc"
case $out in *"scenario-report.py ROWS is missing row A3"*) ok "missing row message" ;; *) bad "missing message: $out" ;; esac

# Extra row: the shell script has A4 that the docs lack.
mk "$t/extra" A1 A2 A3
mk "$t/x4" A1 A2 A3 A4
out=$(sh "$script" "$t/x4/b.sh" "$t/extra/r.py" "$t/extra/b.md" 2>&1)
rc=$?
[ $rc -eq 1 ] && ok "extra row exits 1" || bad "extra row rc=$rc"
case $out in *"board-scenarios.sh rows= has extra row A4"*) ok "extra row message" ;; *) bad "extra message: $out" ;; esac

# The docs gain a row the code lacks.
mk "$t/d4" A1 A2 A3 A4
sh "$script" "$t/good/b.sh" "$t/good/r.py" "$t/d4/b.md" >/dev/null 2>&1
[ $? -eq 1 ] && ok "doc-only row exits 1" || bad "doc-only row"

# Only the usage text drifts.
mk "$t/use" A1 A2 A3
sed 's/default A1,A2,A3/default A1,A2/' "$t/use/b.sh" >"$t/use/c.sh"
sh "$script" "$t/use/c.sh" "$t/use/r.py" "$t/use/b.md" >/dev/null 2>&1
[ $? -eq 1 ] && ok "usage drift exits 1" || bad "usage drift"

# Unreadable path and empty source.
sh "$script" "$t/nope" >/dev/null 2>&1
[ $? -eq 2 ] && ok "missing file exits 2" || bad "missing file"
: >"$t/good/empty.py"
sh "$script" "$t/good/b.sh" "$t/good/empty.py" "$t/good/b.md" >/dev/null 2>&1
[ $? -eq 1 ] && ok "empty source exits 1" || bad "empty source"

# A6 release fields: the checker reads rows only, so the A6 pass form
# (`still_busy=7,8 last_shown=7,8 not_released=-`) and a failing one
# (`not_released=7`) in the script text must not change the verdict.
mk "$t/rel" A1 A6
echo '	note "reported=true still_busy=7,8 last_shown=7,8 not_released=- relatched=1"' >>"$t/rel/b.sh"
if sh "$script" "$t/rel/b.sh" "$t/rel/r.py" "$t/rel/b.md" >/dev/null 2>&1; then ok "A6 not_released=- form accepted"; else bad "A6 not_released=- form"; fi
mk "$t/rel2" A1 A6
echo '	note "reported=true still_busy=7,8 last_shown=7,8 not_released=7 relatched=1"' >>"$t/rel2/b.sh"
sh "$script" "$t/rel2/b.sh" "$t/rel2/r.py" "$t/rel2/b.md" >/dev/null 2>&1
[ $? -eq 0 ] && ok "release fields are not row ids (not_released=7 ignored here; board-scenarios.sh fails it)" || bad "release field leaked into rows"

[ $fails -eq 0 ] && echo "all tests passed"
exit $fails
