#!/bin/sh
# Self-test of check-vop2-afbc-cursor-page.sh. Run: sh scripts/check-vop2-afbc-cursor-page.test.sh
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-vop2-afbc-cursor-page.sh
work=$(mktemp -d "${TMPDIR:-.}/cvacp-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0
S=rk3572-vop2-afbc-cursor-2026-12-20
P=$work/$S.md
R=$work/$S

mk() {
    rm -rf "$work/$S" "$P"
    mkdir -p "$R"
    cat >"$P" <<EOT
# Test session

Portability evidence only.

| Step | Result |
| --- | --- |
| one cluster | observed (board, 2026-12-20) |
| quirk | read from source |
| cursor | not measured |

![one](./$S/s1.jpg)

## Board state afterwards

Left as found, observed.

## Not measured, with reasons

Nothing.

## Rows for platform-capabilities

| Cell | Value |
| --- | --- |
| afbc | inferred |
EOT
    : >"$R/s1.jpg"
    echo 'VERDICT: PASS' >"$R/s1-camera-check.txt"
    echo 'tool log' >"$R/s1-afbc-probe.txt"
    echo x >"$R/dmesg-before.txt"
    echo x >"$R/dmesg-after.txt"
}
run() { out=$(sh "$chk" "$@" 2>&1); rc=$?; }
check() {
    if [ "$rc" -ne "$2" ] || { [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q -e "$3"; }; then
        echo "FAIL $1 (rc=$rc): $out"; fails=$((fails + 1))
    else echo "ok   $1"; fi
}

mk; run "$P"; check "good page" 0 '^VERDICT PASS$'
mk; rm "$R/s1-afbc-probe.txt"; run "$P"; check "missing tool log" 1 'FAIL.*no-tool-log'
mk; rm "$R/s1-camera-check.txt"; run "$P"; check "missing camera-check" 1 'no-camera-check'
mk; echo 'nothing' >"$R/s1-camera-check.txt"; run "$P"; check "no VERDICT line" 1 'no-VERDICT-in'
mk; rm "$R/s1.jpg"; run "$P"; check "missing image" 1 'missing-image'
mk; sed -i 's/| cursor | not measured |/| cursor | maybe |/' "$P"; run "$P"; check "missing tag" 1 'row-tags.*FAIL'
mk; sed -i '/^## Not measured/d' "$P"; run "$P"; check "missing section" 1 "missing-section:'Not measured"
mk; rm "$R/dmesg-after.txt"; run "$P"; check "missing dmesg after" 1 'no-dmesg-after'
mk; rm -rf "$R"; run "$P"; check "missing raw dir" 1 'raw-dir.*FAIL'
mk; echo 'host 192.168.''1.20' >>"$P"; run "$P"; check "secret in page" 1 'no-secrets.*FAIL'
mk; mv "$P" "$work/bad-name.md"; run "$work/bad-name.md"; check "bad file name" 1 'name.*FAIL'
# No-argument mode scans <checker dir>/../docs; run a copy in a sandbox so
# the result does not depend on the repository's real pages.
sb=$work/sb
mkdir -p "$sb/scripts" "$sb/docs"
cp "$chk" "$here/check-no-board-secrets.sh" "$sb/scripts/"
out=$(sh "$sb/scripts/check-vop2-afbc-cursor-page.sh" 2>&1); rc=$?
check "no argument, no pages" 0 'VERDICT PASS'
mk; mv "$P" "$R" "$sb/docs/"
out=$(sh "$sb/scripts/check-vop2-afbc-cursor-page.sh" 2>&1); rc=$?
check "no argument runs" 0 "CHECK name $S.md: ok"
check "no argument passes" 0 'VERDICT PASS'
run "$work/nonexistent.md"; check "unreadable" 2 ''

[ $fails -eq 0 ] && echo "all passed"
exit $((fails > 0))
