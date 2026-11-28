#!/bin/sh
# Host test of am62p-dss-regdump.sh with a fake devmem. Reads nothing real.
set -e
here=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d "${TMPDIR:-/tmp}/dssdump.XXXXXX")
trap 'rm -rf "$T"' EXIT
mkdir "$T/bin" "$T/empty" "$T/sh"
fail() { echo "FAIL: $1" >&2; exit 1; }

# Fake devmem: VP0 CONTROL has GO+ENABLE, VP0 SIZE_SCREEN 800x480, rest 0x12.
cat > "$T/bin/devmem" <<'F'
#!/bin/sh
[ "$2" = 32 ] || exit 2
case $1 in
  0x3020a004) echo 0x00000021 ;;
  0x3020a00c) echo 0x01df031f ;;
  *) echo 0x00000012 ;;
esac
F
chmod +x "$T/bin/devmem"

# The script checks -r /dev/mem; neutralise that check for the host run.
sed 's#\[ -r /dev/mem \]#true#' "$here/am62p-dss-regdump.sh" > "$T/sh/dump.sh"

PATH="$T/bin:$PATH" sh "$T/sh/dump.sh" > "$T/out.txt" || fail "dump exit"
grep -q '^VP0 CONTROL = 0x00000021$' "$T/out.txt" || fail "VP0 CONTROL line"
python3 -I "$here/am62p-dss-regs.py" --json "$T/out.txt" > "$T/parsed.json" || fail "parser rejected output"
grep -q '"go": true' "$T/parsed.json" || fail "GO bit not parsed"
[ "$(grep -c ' = 0x' "$T/out.txt")" -eq 16 ] || fail "register line count"

# No tool: SKIP, exit 0.
SHBIN=$(command -v sh)
out=$(PATH="$T/empty" "$SHBIN" "$T/sh/dump.sh") || fail "skip exit"
case $out in "REGDUMP SKIP: "*) ;; *) fail "no SKIP line: $out" ;; esac

# Tool that fails: SKIP.
printf '#!/bin/sh\nexit 1\n' > "$T/bin/devmem"
out=$(PATH="$T/bin:$PATH" sh "$T/sh/dump.sh") || fail "skip exit 2"
case $out in "REGDUMP SKIP: "*) ;; *) fail "no SKIP on failing tool: $out" ;; esac

# Read-only: no devmem call with a value argument.
if grep -E 'devmem2? +"?[^ ]+"? +(32|w) +(0x|[$"])' "$here/am62p-dss-regdump.sh" >/dev/null; then
    fail "script contains a devmem write form"
fi
echo "ok"
