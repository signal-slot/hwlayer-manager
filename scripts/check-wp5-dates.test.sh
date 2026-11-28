#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Host test for check-wp5-dates.sh (fixtures in a temp dir under $TMPDIR).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
S="$here/check-wp5-dates.sh"
base=${TMPDIR:-/tmp}
T=$(mktemp -d "$base/wp5dates.XXXXXX")
trap 'rm -rf "$T"' EXIT
WP5_DATES_TODAY=2026-06-15
export WP5_DATES_TODAY
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }

cat > "$T/good.md" <<'X'
observed 2026-03-01 fine
read from source (2026-06-15, pinned) fine
measured 2026-01-01 ok
no tag here 2099-99-99
X
cat > "$T/bad.md" <<'X'
line one
observed 2026-02-30 invalid
read from source (2026-06-16) future
measured 2025-12-31 old
observed 2026-13-01 month
two: observed 2026-02-31 and measured 2026-04-31
X

rc=0; sh "$S" "$T/good.md" >"$T/o1" 2>&1 || rc=$?
if [ "$rc" = 0 ] && [ ! -s "$T/o1" ]; then ok good; else bad good; fi

rc=0; sh "$S" "$T/bad.md" >"$T/o2" 2>&1 || rc=$?
if [ "$rc" = 1 ]; then ok "bad exit 1"; else bad "bad exit ($rc)"; fi
n=$(wc -l < "$T/o2")
if [ "$n" -eq 6 ]; then ok "six findings"; else bad "findings count $n"; cat "$T/o2"; fi
if grep -q "bad.md:2: not a valid" "$T/o2"; then ok invalid-day; else bad invalid-day; fi
if grep -q "bad.md:3: .*later than today" "$T/o2"; then ok future; else bad future; fi
if grep -q "bad.md:4: .*before 2026-01-01" "$T/o2"; then ok old; else bad old; fi
if grep -q "bad.md:5: not a valid" "$T/o2"; then ok bad-month; else bad bad-month; fi

# leap years
printf 'observed 2028-02-29\n' > "$T/leap.md"
rc=0; WP5_DATES_TODAY=2028-12-31 sh "$S" "$T/leap.md" >/dev/null 2>&1 || rc=$?
if [ "$rc" = 0 ]; then ok leap-2028; else bad "leap-2028 ($rc)"; fi
printf 'observed 2027-02-29\n' > "$T/noleap.md"
rc=0; WP5_DATES_TODAY=2028-12-31 sh "$S" "$T/noleap.md" >/dev/null 2>&1 || rc=$?
if [ "$rc" = 1 ]; then ok non-leap-2027; else bad "non-leap-2027 ($rc)"; fi

# missing file
rc=0; sh "$S" "$T/good.md" "$T/nope.md" >/dev/null 2>&1 || rc=$?
if [ "$rc" = 2 ]; then ok missing-exit-2; else bad "missing ($rc)"; fi

# default glob works on the real docs (0 or 1, never 2)
rc=0; sh "$S" >/dev/null 2>&1 || rc=$?
if [ "$rc" = 0 ] || [ "$rc" = 1 ]; then ok default-glob; else bad "default glob ($rc)"; fi

if [ "$fail" = 0 ]; then echo "all passed"; fi
exit "$fail"
