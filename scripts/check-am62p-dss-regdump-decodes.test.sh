#!/bin/sh
# Self-test of scripts/check-am62p-dss-regdump-decodes.sh (host only).
# Builds a temporary directory from the fixtures of
# scripts/testdata/am62p-dss-regs/, decodes it with the parser and checks the
# OK / STALE / SKIP / NO-DECODE / ORPHAN paths and the usage errors.
# POSIX sh and python3 only. No device is touched; the only files written are
# under $TMPDIR.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chk="$here/check-am62p-dss-regdump-decodes.sh"
parser="$here/am62p-dss-regs.py"
[ -n "${TMPDIR:-}" ] || { echo "TMPDIR not set" >&2; exit 2; }
[ -f "$chk" ] || { echo "checker not found: $chk" >&2; exit 2; }
[ -f "$parser" ] || { echo "parser not found: $parser" >&2; exit 2; }
d=$(mktemp -d "$TMPDIR/dss-decodes.XXXXXX") || exit 2
trap 'rm -rf "$d"' EXIT
fail=0
n=0

# sub FILE SED-EXPR: rewrite FILE in place (no sed -i: POSIX sh)
sub() { sed "$2" "$1" >"$1.tmp" && mv "$1.tmp" "$1"; }

# fresh: start an empty case directory
c=$d/c
fresh() { rm -rf "$c"; mkdir -p "$c"; }

# mkcase FIXTURE [NAME]: copy a regdump fixture into $c as
# regdump-<name>.txt and write decode-<name>.txt / .json with the parser, in
# the shape the dated pages use: a leading '$ <command>' line and a trailing
# 'exit=<n>' line around the parser output.
mkcase() {
    n=$((n + 1))
    mkdir -p "$c"
    src="$here/testdata/am62p-dss-regs/${1:?fixture}"
    [ -f "$src" ] || { echo "FAIL: fixture missing: $src" >&2; exit 2; }
    name=${2:-case$n}
    cp "$src" "$c/regdump-$name.txt"
    python3 -I "$parser" --irq "$c/regdump-$name.txt" >"$c/body.txt" 2>/dev/null ||
        { echo "FAIL: parser refuses fixture $src" >&2; exit 2; }
    { printf '$ python3 -I scripts/am62p-dss-regs.py --irq regdump-%s.txt\n' "$name"
      cat "$c/body.txt"
      printf 'exit=0\n'; } >"$c/decode-$name.txt"
    rm -f "$c/body.txt"
    python3 -I "$parser" --json "$c/regdump-$name.txt" >"$c/decode-$name.json" ||
        { echo "FAIL: parser --json refuses fixture $src" >&2; exit 2; }
}

# check LABEL WANT-EXIT GREP-ERE: run the checker on $c, compare exit and output
out=
check() {
    out=$("$chk" "$c" 2>&1)
    got=$?
    if [ "$got" -ne "$2" ]; then
        echo "FAIL: $1 (exit $got, want $2)"; printf '%s\n' "$out"; fail=1
    elif [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q "$3"; then
        echo "FAIL: $1 (no line matching '$3')"; printf '%s\n' "$out"; fail=1
    else
        echo "ok: $1"
    fi
}

# (1) every decode matches: DECODES OK, exit 0
fresh
mkcase regdump.txt up
mkcase regdump-upscale16.txt up16
mkcase regdump-downscale64.txt down64
# rewrite one decode with another key order and indentation: JSON is compared
# semantically, so it must still be OK
python3 -I -c "
import json, sys
p = sys.argv[1]
d = json.load(open(p))
json.dump(d, open(p, 'w'), indent=4, sort_keys=False)
" "$c/decode-down64.json"
check "(1) matching decodes" 0 '^DECODES OK$'
check "(1) one OK line per dump" 0 '^DECODE OK up$'
check "(1) JSON key order does not matter" 0 '^DECODE OK down64$'

# (2) an edited decode text: STALE with a diff, exit 1
fresh
mkcase regdump.txt up
sub "$c/decode-up.txt" 's/^| 1 | yes |/| 1 | yesx |/'
check "(2) edited decode text" 1 '^DECODE STALE up$'
check "(2) stale names the decode file" 1 'decode-up\.txt:'
check "(2) stale has a diff" 1 '^ +- \| 1 \| yesx \|'
check "(2) stale summary" 1 '^DECODES STALE 1$'

# (3) an edited decode JSON: STALE, exit 1, and the text decode still OK
fresh
mkcase regdump-upscale16.txt up16
python3 -I -c "
import json, sys
p = sys.argv[1]
d = json.load(open(p))
d['route'] = 'devmem'
json.dump(d, open(p, 'w'), indent=2)
" "$c/decode-up16.json"
check "(3) edited decode json" 1 '^DECODE STALE up16$'
check "(3) stale names the json file" 1 'decode-up16\.json:'
check "(3) one stale pair counted once" 1 '^DECODES STALE 1$'

# (4) trailing whitespace on every line does not matter (the parser output
# already ends with a blank line before the recorded 'exit=0')
fresh
mkcase regdump.txt up
sub "$c/decode-up.txt" 's/$/   /'
check "(4) trailing whitespace and exit= line" 0 '^DECODES OK$'

# (5) a REGDUMP SKIP file has no decode and is not a failure
fresh
mkcase regdump.txt up
printf 'REGDUMP SKIP: cannot read DSS registers\n' >"$c/regdump-skip.txt"
check "(5) SKIP file" 0 '^DECODE SKIP skip '

# (6) a dump with no decode at all is not a failure
fresh
mkcase regdump-upscale16.txt up16
rm -f "$c/decode-up16.txt" "$c/decode-up16.json"
check "(6) dump without decode" 0 '^DECODE NO-DECODE up16$'

# (7) a decode without a dump is not a failure
fresh
mkcase regdump.txt up
printf 'stale table\n' >"$c/decode-ghost.txt"
check "(7) decode without dump" 0 '^DECODE ORPHAN ghost (txt)$'

# (8) a dump the parser refuses: STALE with the parser's reason. unknown.txt is
# not a DSS dump, so its decode cannot be generated; it is a stale one.
fresh
cp "$here/testdata/am62p-dss-regs/unknown.txt" "$c/regdump-bad.txt"
printf 'not a decode\nexit=2\n' >"$c/decode-bad.txt"
check "(8) parser refuses the dump" 1 '^DECODE STALE bad$'
check "(8) the reason is printed" 1 'parser exit 2'

# (9) usage errors and a missing parser: exit 2
"$chk" >"$d/o" 2>&1; got=$?
if [ "$got" -eq 2 ] && grep -qi usage "$d/o"; then
    echo "ok: (9) no argument"
else
    echo "FAIL: (9) no argument (exit $got)"; cat "$d/o"; fail=1
fi
"$chk" "$c" extra >"$d/o" 2>&1; got=$?
if [ "$got" -eq 2 ] && grep -qi usage "$d/o"; then
    echo "ok: (9) two arguments"
else
    echo "FAIL: (9) two arguments (exit $got)"; cat "$d/o"; fail=1
fi
"$chk" "$d/no-such-dir" >"$d/o" 2>&1; got=$?
if [ "$got" -eq 2 ] && grep -q 'no such directory' "$d/o"; then
    echo "ok: (9) missing directory"
else
    echo "FAIL: (9) missing directory (exit $got)"; cat "$d/o"; fail=1
fi
mkdir -p "$d/noparser"
cp "$chk" "$d/noparser/"
"$d/noparser/check-am62p-dss-regdump-decodes.sh" "$c" >"$d/o" 2>&1; got=$?
if [ "$got" -eq 2 ] && grep -q 'parser not found' "$d/o"; then
    echo "ok: (9) missing parser"
else
    echo "FAIL: (9) missing parser (exit $got)"; cat "$d/o"; fail=1
fi
mkdir -p "$d/empty"
"$chk" "$d/empty" >"$d/o" 2>&1; got=$?
if [ "$got" -eq 2 ] && grep -q 'no regdump' "$d/o"; then
    echo "ok: (9) directory without regdump files"
else
    echo "FAIL: (9) directory without regdump files (exit $got)"; cat "$d/o"; fail=1
fi

[ "$fail" -eq 0 ] && echo "ALL PASS"
exit "$fail"