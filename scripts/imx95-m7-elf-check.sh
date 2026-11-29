#!/bin/sh
# Host check of a built i.MX95 M7 zephyr.elf before a remoteproc load.
# usage: imx95-m7-elf-check.sh ELF
# Env: READELF (default readelf), RANGES (default testdata ranges.txt).
# Exit 0 ok, 1 fail, 2 usage error. Does not touch any board.
here=$(cd "$(dirname "$0")" && pwd)
if [ $# -ne 1 ]; then
  echo "usage: $0 ELF" >&2; exit 2
fi
elf=$1
[ -f "$elf" ] || { echo "usage: $0 ELF (not a file: $elf)" >&2; exit 2; }
readelf=${READELF:-readelf}
# readelf output is parsed below; fix the locale so it is not translated.
LC_ALL=C
export LC_ALL
ranges=${RANGES:-$here/testdata/imx95-m7-elf-check/ranges.txt}
[ -f "$ranges" ] || { echo "usage: ranges file missing: $ranges" >&2; exit 2; }

fail() { echo "M7ELF: fail $*"; exit 1; }

hdr=$($readelf -h "$elf" 2>&1) || fail "readelf -h failed"
printf '%s\n' "$hdr" | grep -q 'Class:[[:space:]]*ELF32' || fail "not 32-bit ARM (class)"
printf '%s\n' "$hdr" | grep -q 'Machine:[[:space:]]*ARM$' || fail "not 32-bit ARM (machine)"

# Section name from upstream Zephyr's OpenAMP resource table (see
# docs/imx95-m7-memory-map.md line 79: the SoC linker adds .resource_table).
secs=$($readelf -SW "$elf" 2>&1) || fail "readelf -S failed"
printf '%s\n' "$secs" | grep -q '[[:space:]]\.resource_table[[:space:]]' \
  || fail "no .resource_table section (imx_rproc needs it)"

# in_ranges START END: 0 if [START, END) lies inside one range
in_ranges() {
  while read -r name s e; do
    case $name in ''|'#'*) continue ;; esac
    if [ $(($1)) -ge $((s)) ] && [ $(($2)) -le $((e)) ]; then return 0; fi
  done < "$ranges"
  return 1
}

phdrs=$($readelf -lW "$elf" 2>&1) || fail "readelf -l failed"
loads=$(printf '%s\n' "$phdrs" | awk '$1=="LOAD" {print $3, $4, $6}')
[ -n "$loads" ] || fail "no PT_LOAD segments"
segs=
while read -r va pa msz; do
  [ $((msz)) -eq 0 ] && continue
  in_ranges "$pa" $((pa + msz)) \
    || fail "PT_LOAD paddr $pa size $msz outside M7 ranges"
  segs="$segs $va,$msz"
done <<EOF2
$loads
EOF2

entry=$(printf '%s\n' "$hdr" | awk '/Entry point address/ {print $NF}')
[ -n "$entry" ] || fail "entry point not found"
e=$(( entry & ~1 ))   # clear the Thumb bit
found=0
for s in $segs; do
  va=${s%,*}; msz=${s#*,}
  if [ "$e" -ge $((va)) ] && [ "$e" -lt $((va + msz)) ]; then found=1; fi
done
[ "$found" = 1 ] || fail "entry $entry not inside a loaded segment"

echo "M7ELF: ok"
exit 0
