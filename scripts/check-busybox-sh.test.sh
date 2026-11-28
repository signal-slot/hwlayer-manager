#!/bin/sh
# Test for check-busybox-sh.sh. POSIX sh; no busybox needed.
here=$(cd "$(dirname "$0")" && pwd)
chk="$here/check-busybox-sh.sh"

if [ -n "${TMPDIR:-}" ]; then
    base=$TMPDIR
else
    base="$here/../target"
    mkdir -p "$base" || exit 1
fi
d=$(mktemp -d "$base/cbs-test.XXXXXX") || exit 1
trap 'rm -rf "$d"' EXIT INT TERM

fails=0
ok() { echo "ok: $1"; }
bad() { echo "NOT OK: $1"; fails=$((fails + 1)); }

# run <name> <expected rc> <expected last line> <expected substring or ''> file...
run() {
    name=$1 rc=$2 last=$3 sub=$4
    shift 4
    out=$(sh "$chk" "$@")
    got=$?
    l=$(echo "$out" | tail -n 1)
    if [ "$got" != "$rc" ] || [ "$l" != "$last" ]; then
        bad "$name (rc=$got last='$l')"
    elif [ -n "$sub" ] && ! echo "$out" | grep -F -q -e "$sub"; then
        bad "$name (missing '$sub')"
    else
        ok "$name"
    fi
}

printf '#!/bin/sh\necho hello\nawk "BEGIN{print 1}"\n' >"$d/clean.sh"
printf '#!/bin/sh\nawk "BEGIN{print strtonum(\\"0x10\\")}"\n' >"$d/strtonum.sh"
printf '#!/bin/sh\nif [[ -n "$1" ]]; then echo y; fi\n' >"$d/dbl.sh"
printf '#!/bin/sh\ncat <<< "x"\n' >"$d/here.sh"
printf '#!/bin/sh\n  # if [[ -n x ]]; then\necho ok [[:space:]]\n' >"$d/comment.sh"

run clean 0 PASS "" "$d/clean.sh"
run strtonum 1 "FAIL: 1 hit(s)" "FAIL: $d/strtonum.sh:2: awk strtonum" "$d/strtonum.sh"
run dbl-bracket 1 "FAIL: 1 hit(s)" "FAIL: $d/dbl.sh:2: [[" "$d/dbl.sh"
run here-string 1 "FAIL: 1 hit(s)" "FAIL: $d/here.sh:2: <<<" "$d/here.sh"
run comment 0 PASS "" "$d/comment.sh"
run missing 0 PASS "SKIP: $d/nonexistent.sh missing" "$d/nonexistent.sh"

# no-argument mode on the real repository
out=$(sh "$chk")
rc=$?
l=$(echo "$out" | tail -n 1)
case "$rc:$l" in
0:PASS* | 1:FAIL*) ok "no-argument mode (rc=$rc, last='$l')" ;;
*) bad "no-argument mode (rc=$rc, last='$l')" ;;
esac

[ "$fails" -eq 0 ] && { echo "all passed"; exit 0; }
echo "$fails failed"
exit 1
