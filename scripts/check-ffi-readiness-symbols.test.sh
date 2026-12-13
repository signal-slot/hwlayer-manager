#!/bin/sh
# Test of check-ffi-readiness-symbols.sh with fixture headers and a fake nm;
# needs no cross tools.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-ffi-readiness-symbols.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/ffiready.XXXXXX")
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
cat >"$tmp/h.h" <<'HEOF'
/* ce_fake_ready(commented) is not a declaration */
ce_status ce_finish_write_ready(ce_engine *engine, uint32_t buffer, uint64_t token);
int32_t ce_buffer_readiness(const ce_engine *engine, uint32_t buffer,
			    uint64_t *token);
/*
 * multi-line comment mentioning ce_readiness_failed(x)
 */
ce_status ce_set_readiness_ops(ce_engine *e, const ce_readiness_ops *o, size_t n);
#define CE_SET_READINESS_OPS(e, o) \
	ce_set_readiness_ops((e), (o), sizeof(ce_readiness_ops))
typedef struct ops {
	ce_status (*set_readiness)(void *ctx, uint32_t buffer, uint64_t token);
} ops;
ce_status ce_finish_write(ce_engine *engine, uint32_t buffer);
ce_status ce_wait_fence(ce_engine *engine, int fd); // trailing ce_other_ready(
HEOF

cat >"$tmp/nm" <<'NMEOF'
#!/bin/sh
cat <<'OUT'

a.o:
00000000 T ce_finish_write_ready
00000010 T ce_buffer_readiness
00000020 T ce_set_readiness_ops
00000030 T ce_wait_fence
00000040 T ce_finish_write
OUT
NMEOF
chmod +x "$tmp/nm"

got=$(NM="$tmp/nm" sh "$script" --header "$tmp/h.h" --archive "$tmp/dummy.a") && rc=0 || rc=$?
check "all present: rc" 0 "$rc"
check "all present: output" "ok ce_buffer_readiness
ok ce_finish_write_ready
ok ce_set_readiness_ops
ok ce_wait_fence
readiness symbols: 4 declared, 0 missing" "$got"

# missing, undefined (U) and local (lower-case t) symbols
cat >"$tmp/nm2" <<'NMEOF'
#!/bin/sh
cat <<'OUT'
a.o:
00000000 T ce_finish_write_ready
         U ce_buffer_readiness
00000020 t ce_set_readiness_ops
OUT
NMEOF
chmod +x "$tmp/nm2"
got=$(NM="$tmp/nm2" sh "$script" --header "$tmp/h.h" --archive "$tmp/dummy.a") && rc=0 || rc=$?
check "missing: rc" 1 "$rc"
check "missing: output" "MISSING ce_buffer_readiness
ok ce_finish_write_ready
MISSING ce_set_readiness_ops
MISSING ce_wait_fence
readiness symbols: 4 declared, 3 missing" "$got"

# header without readiness functions
printf 'ce_status ce_finish_write(void);\n' >"$tmp/none.h"
NM="$tmp/nm" sh "$script" --header "$tmp/none.h" --archive "$tmp/dummy.a" >/dev/null 2>&1 && rc=0 || rc=$?
check "no declarations: rc" 1 "$rc"

# no nm
NM=/nonexistent/nm sh "$script" --header "$tmp/h.h" --archive "$tmp/dummy.a" >/dev/null 2>"$tmp/err" && rc=0 || rc=$?
check "no nm: rc" 2 "$rc"
check "no nm: message" 1 "$(grep -c 'no nm found' "$tmp/err")"

# missing archive and bad usage
NM="$tmp/nm" sh "$script" --header "$tmp/h.h" --archive "$tmp/nope.a" >/dev/null 2>&1 && rc=0 || rc=$?
check "missing archive: rc" 2 "$rc"
sh "$script" --bogus >/dev/null 2>&1 && rc=0 || rc=$?
check "usage: rc" 2 "$rc"

# the real header declares the six known readiness functions and
# ce_set_release_fence_ops (its name contains "fence")
real=$here/../crates/composition-ffi/include/composition_engine.h
got=$(NM="$tmp/nm" sh "$script" --header "$real" --archive "$tmp/dummy.a" | tail -n 1) || true
check "real header: functions found" "readiness symbols: 7 declared, 4 missing" "$got"

exit $fail
