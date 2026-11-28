#!/bin/sh
# Test of list-ffi-staticlib-undefined.sh with a fake nm; needs no cross tools.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
script=$here/list-ffi-staticlib-undefined.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/ffiundef.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fail=0
check() { # name expected actual
	if [ "$2" = "$3" ]; then
		echo "ok: $1"
	else
		echo "FAIL: $1"
		echo "expected:"
		echo "$2"
		echo "got:"
		echo "$3"
		fail=1
	fi
}

: >"$tmp/dummy.a"
cat >"$tmp/nm" <<'NMEOF'
#!/bin/sh
cat <<'OUT'

a.o:
00000000 T ce_engine_init
         U memcpy
         U helper
         U memcpy
00000010 t local_fn

b.o:
00000000 T helper
         U sqrtf
00000004 d some_data
OUT
NMEOF
chmod +x "$tmp/nm"

# helper is defined in b.o; memcpy is listed twice; memcpy and sqrtf are
# never defined.
exp='memcpy
sqrtf
UNDEFINED 2'
got=$(NM="$tmp/nm" sh "$script" --archive "$tmp/dummy.a")
check "output with NM" "$exp" "$got"

mkdir "$tmp/bin"
cp "$tmp/nm" "$tmp/bin/llvm-nm"
for t in awk sort cat; do
	p=$(command -v "$t")
	ln -s "$p" "$tmp/bin/$t"
done
got=$(PATH="$tmp/bin" /bin/sh "$script" --archive "$tmp/dummy.a" 2>&1 || true)
check "fake llvm-nm via PATH" "$exp" "$got"

got=$(NM="$tmp/missing-nm" sh "$script" --archive "$tmp/dummy.a")
check "SKIP missing NM" "SKIP: no nm found" "$got"

got=$(PATH="$tmp/empty" /bin/sh "$script" --archive "$tmp/dummy.a")
check "SKIP empty PATH" "SKIP: no nm found" "$got"

rc=0
NM="$tmp/nm" sh "$script" --bogus 2>/dev/null || rc=$?
check "usage rc" 2 "$rc"
rc=0
NM="$tmp/nm" sh "$script" --archive 2>/dev/null || rc=$?
check "usage missing arg rc" 2 "$rc"
rc=0
NM="$tmp/nm" sh "$script" --archive "$tmp/nope.a" 2>/dev/null || rc=$?
check "unreadable archive rc" 2 "$rc"

[ "$fail" = 0 ] && echo "all passed"
exit "$fail"
