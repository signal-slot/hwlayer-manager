#!/bin/sh
# Host test for scripts/imx95-m7-elf-check.sh. Uses canned readelf outputs
# (scripts/testdata/imx95-m7-elf-check/) through a READELF stub; no ARM
# cross compiler is needed (none was available when written). Not a board result.
here=$(cd "$(dirname "$0")" && pwd)
data=$here/testdata/imx95-m7-elf-check
tmp=$(mktemp -d "${TMPDIR:-/tmp}/m7elf.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0

cat > "$tmp/readelf" <<'STUB'
#!/bin/sh
case "$1" in
  -h) cat "$STUB_DIR/h" ;;
  -lW) cat "$STUB_DIR/l" ;;
  -SW) cat "$STUB_DIR/S" ;;
  *) exit 2 ;;
esac
STUB
chmod +x "$tmp/readelf"
: > "$tmp/fake.elf"

# run NAME EXPECTED_RC EXPECTED_TEXT (fixture dir is $tmp/fx)
run() {
  name=$1; rc_want=$2; text=$3
  out=$(READELF="$tmp/readelf" STUB_DIR="$tmp/fx" RANGES="$data/ranges.txt" \
        sh "$here/imx95-m7-elf-check.sh" "$tmp/fake.elf" 2>&1)
  rc=$?
  if [ "$rc" = "$rc_want" ] && printf '%s\n' "$out" | grep -qF -- "$text"; then
    echo "ok   $name"
  else
    echo "FAIL $name (rc=$rc, want $rc_want and '$text')"; echo "$out"
    fails=$((fails + 1))
  fi
}
fixture() {
  rm -rf "$tmp/fx"; mkdir "$tmp/fx"
  for e in h l S; do cp "$data/pass.$e" "$tmp/fx/$e"; done
}

fixture; run pass 0 "M7ELF: ok"
fixture; sed 's/\.resource_table/.other_table/' "$data/pass.S" > "$tmp/fx/S"
run missing-resource-table 1 "M7ELF: fail no .resource_table"
fixture; sed 's/0x88220000 0x88220000/0x90000000 0x90000000/' "$data/pass.l" > "$tmp/fx/l"
run segment-out-of-range 1 "M7ELF: fail PT_LOAD"
fixture; sed 's/0x01400 R E/0x2000000 R E/' "$data/pass.l" > "$tmp/fx/l"
run segment-too-long 1 "M7ELF: fail PT_LOAD"
fixture; sed 's/0x80000101/0x90000101/' "$data/pass.h" > "$tmp/fx/h"
run bad-entry 1 "M7ELF: fail entry"
fixture; sed 's/ELF32/ELF64/; s/ARM/AArch64/' "$data/pass.h" > "$tmp/fx/h"
run not-arm32 1 "M7ELF: fail not 32-bit ARM"

out=$(sh "$here/imx95-m7-elf-check.sh" 2>&1); rc=$?
if [ "$rc" = 2 ] && printf '%s' "$out" | grep -q '^usage:'; then
  echo "ok   usage"
else
  echo "FAIL usage rc=$rc"; fails=$((fails + 1))
fi
sh "$here/imx95-m7-elf-check.sh" "$tmp/nonexistent.elf" >/dev/null 2>&1; rc=$?
if [ "$rc" = 2 ]; then echo "ok   missing-file"; else echo "FAIL missing-file rc=$rc"; fails=$((fails + 1)); fi

if [ "$fails" = 0 ]; then echo "all passed"; exit 0; fi
echo "$fails failed"; exit 1
