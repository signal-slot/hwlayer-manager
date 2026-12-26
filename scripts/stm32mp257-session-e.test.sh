#!/bin/sh
# Offline test for scripts/stm32mp257-session-e/: every .cmds file passes the
# runner's --dry-run (its command filter refuses none), the files have the
# expected content, and the plane_commit EXPECT lines of the documented shape
# produce JSON in twoplane-expect.py. No board, no network, no ssh.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
dir=$here/stm32mp257-session-e
run=$here/stm32mp257-session-run.sh
t=$(mktemp -d "${TMPDIR:-/tmp}/stm32-session-e-test.XXXXXX")
trap 'rm -rf "$t"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

[ -f "$dir/README.md" ] || fail "README.md missing"
: > "$t/bin"
for f in q01-twoplane q02-plane34 q03-planes42-49 q04-nv12 q05-upscale; do
	c=$dir/$f.cmds
	[ -f "$c" ] || fail "$f.cmds missing"
	out=$(bash "$run" --dry-run --out "$t/o" --bin "$t/bin" --cmds "$c" 2>&1) || fail "$f.cmds refused by --dry-run: $out"
	n=$(printf '%s\n' "$out" | grep -c '^step ')
	m=$(grep -vc '^#\|^$' "$c" || true)
	[ "$n" = "$m" ] || fail "$f.cmds: $m commands, plan has $n"
done
[ ! -e "$t/o" ] || fail "dry-run wrote files"

grep -q -- '--swap-z' "$dir/q01-twoplane.cmds" || fail "q01 without --swap-z"
grep -q -- '--plane-alpha 32768' "$dir/q01-twoplane.cmds" || fail "q01 without --plane-alpha 32768"
grep -q 'rotation=180' "$dir/q02-plane34.cmds" || fail "q02 without 180"
grep -q 'rotation=reflect-x' "$dir/q02-plane34.cmds" || fail "q02 without reflect-x"
for p in plane=42 plane=49; do
	for r in reflect-x reflect-y reflect-x+reflect-y; do
		grep -q "$p,.*rotation=$r\$" "$dir/q03-planes42-49.cmds" || fail "q03 lacks $p $r"
	done
done
grep -q '^\./props ' "$dir/q04-nv12.cmds" || fail "q04 without props"
grep -q 'format=NV12' "$dir/q04-nv12.cmds" || fail "q04 without NV12"
grep -q 'src=960x540,dst=0,0,1920x1080' "$dir/q05-upscale.cmds" || fail "q05 without the 2x source"
grep -q 'hold-ms 20000' "$dir/q05-upscale.cmds" || fail "q05 hold"

# No address, credential or user name in the files.
if grep -Eiq '([0-9]{1,3}\.){3}[0-9]{1,3}|password|token|root@|BOARD_SSH=' "$dir"/*.cmds; then
	fail "an address or credential-like string in a .cmds file"
fi

# plane_commit EXPECT lines (header format) into twoplane-expect.py.
cat > "$t/pc.log" <<'LOG'
VERDICT plane_commit: DONE
EXPECT phase=commit "34-tl" x=480 y=270 fx=0.2500 fy=0.2500 rgb=#ff0000
EXPECT phase=commit "34-br" x=1440 y=810 fx=0.7500 fy=0.7500 rgb=#ffffff
EXPECT phase=commit "42-tl" x=800 y=420 fx=0.4167 fy=0.3889 rgb=#ff0000
EXPECT phase=commit "42-bl" x=800 y=660 fx=0.4167 fy=0.6111 rgb=#0000ff
LOG
python3 -I "$here/twoplane-expect.py" "$t/pc.log" --out "$t/e" >/dev/null || fail "twoplane-expect.py refused the EXPECT lines"
[ -s "$t/e/expect-commit.json" ] || fail "no expect-commit.json"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["rotation"]==0' "$t/e/expect-commit.json" || fail "expect-commit.json not valid JSON"

# twoplane phases.
cat > "$t/tp.log" <<'LOG'
EXPECT phase=normal "red block" x=40 y=50 fx=0.2000 fy=0.5000 rgb=#ff0000
EXPECT phase=swapped "red block" x=40 y=50 fx=0.2000 fy=0.5000 rgb=#ff0000
LOG
python3 -I "$here/twoplane-expect.py" "$t/tp.log" --out "$t/e2" >/dev/null || fail "twoplane phases refused"
[ -s "$t/e2/expect-normal.json" ] && [ -s "$t/e2/expect-swapped.json" ] || fail "phase files missing"
echo "PASS stm32mp257-session-e"
