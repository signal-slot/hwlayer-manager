#!/bin/sh
# Host test for imx95-m7-uart-capture.sh (regular-file fixture, no device).
here=$(cd "$(dirname "$0")" && pwd)
S="$here/imx95-m7-uart-capture.sh"
FX="$here/testdata/imx95-m7-uart-capture/console.txt"
T=$(mktemp -d "${TMPDIR:-/tmp}/uartcap-test.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
fail=0
ck() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (got '$2', want '$3')"; fail=1; fi; }

sh "$S" --seconds 1 "$FX" "$T/out"; ck "exit 0" $? 0
ck "header" "$(head -n 1 "$T/out" | sed 's/ 20[0-9T:Z-]* / DATE /')" "# capture start DATE seconds=1"
ck "footer" "$(tail -n 1 "$T/out")" "# capture end lines=3"
sed '1d;$d' "$T/out" >"$T/body"
cmp -s "$T/body" "$FX"; ck "content copied" $? 0

: > "$T/empty"
sh "$S" --seconds 1 "$T/empty" "$T/out2"; ck "empty exit 0" $? 0
ck "empty footer" "$(tail -n 1 "$T/out2")" "# capture end lines=0"

sh "$S" --seconds 1 "$T/missing" "$T/out3" 2>/dev/null; ck "missing device exit 1" $? 1
sh "$S" --seconds 1 "$FX" "$T/nodir/out" 2>/dev/null; ck "bad outfile exit 1" $? 1
sh "$S" 2>/dev/null; ck "no args exit 2" $? 2
sh "$S" --seconds x "$FX" "$T/o" 2>/dev/null; ck "bad seconds exit 2" $? 2
exit $fail
