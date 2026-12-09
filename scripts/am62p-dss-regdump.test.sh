#!/bin/sh
# Host test of am62p-dss-regdump.sh with a fake devmem. Reads nothing real.
set -e
here=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d "${TMPDIR:-/tmp}/dssdump.XXXXXX")
trap 'rm -rf "$T"' EXIT
mkdir "$T/bin" "$T/empty" "$T/sh"
fail() { echo "FAIL: $1" >&2; exit 1; }

# Fake devmem: VP0 CONTROL has GO+ENABLE, VP0 SIZE_SCREEN 800x480,
# VP0 IRQSTATUS FRAMEDONE+VSYNC_EVEN+SYNC_LOST, others echo their address.
cat > "$T/bin/devmem" <<'F'
#!/bin/sh
[ "$2" = 32 ] || exit 2
case $1 in
  0x3020a004) echo 0x00000021 ;;
  0x3020a050) echo 0x01df031f ;;
  0x3020007c) echo 0x00000013 ;;
  *) printf '0x%08x\n' "$1" ;;
esac
F
chmod +x "$T/bin/devmem"

# The script checks -r /dev/mem; neutralise that check for the host run.
sed 's#\[ -r /dev/mem \]#true#' "$here/am62p-dss-regdump.sh" > "$T/sh/dump.sh"

PATH="$T/bin:$PATH" sh "$T/sh/dump.sh" > "$T/out.txt" || fail "dump exit"
grep -q '^VP0 CONTROL = 0x00000021$' "$T/out.txt" || fail "VP0 CONTROL line"
python3 -I "$here/am62p-dss-regs.py" --json "$T/out.txt" > "$T/parsed.json" || fail "parser rejected output"
grep -q '"go": true' "$T/parsed.json" || fail "GO bit not parsed"
# Offsets (tidss_dispc_regs.h; bases from the dss0 node of k3-am62p-main.dtsi,
# Toradex 6.6 tree; see the README "AM62P table"): the fake echoes the address read.
for l in 'VP0 SIZE_SCREEN = 0x01df031f' 'VP1 CONTROL = 0x3020b004' 'VP1 SIZE_SCREEN = 0x3020b050' \
  'VP0 IRQSTATUS = 0x00000013' 'VP1 IRQSTATUS = 0x30200080' \
  'VP0 CONTROL = 0x00000021' 'VID0 SIZE = 0x30202220' 'VID0 GLOBAL_ALPHA = 0x302021fc' \
  'VID0 ATTRIBUTES = 0x30202020' 'VID1 ATTRIBUTES = 0x30206020' 'VID1 SIZE = 0x30206220' \
  'VID1 GLOBAL_ALPHA = 0x302061fc' 'VID1 POSITION = 0x30206214' \
  'OVR0.L0 ATTRIBUTES = 0x30207020' 'OVR0.L1 ATTRIBUTES = 0x30207024' 'OVR1.L1 ATTRIBUTES = 0x30208024'; do
    grep -qx "$l" "$T/out.txt" || fail "offset line: $l"
done
[ "$(grep -c ' = 0x' "$T/out.txt")" -eq 18 ] || fail "register line count"

# Default bases and offsets equal the values the README cites from source.
for kv in BASE_COMMON=0x30200000 BASE_VID0=0x30202000 BASE_VID1=0x30206000 \
  BASE_OVR0=0x30207000 BASE_OVR1=0x30208000 BASE_VP0=0x3020a000 BASE_VP1=0x3020b000 \
  OFF_VP_CONTROL=0x04 OFF_VP_SIZE_SCREEN=0x50 OFF_COMMON_VP_IRQSTATUS=0x7c \
  OFF_VID_ATTRIBUTES=0x20 OFF_VID_GLOBAL_ALPHA=0x1fc OFF_VID_SIZE=0x220 \
  OFF_VID_POSITION=0x214 OFF_OVR_ATTRIBUTES=0x20; do
    k=${kv%%=*}; v=${kv#*=}
    got=$(sed -n "s/^$k=.*:-\(0x[0-9a-fA-F]*\)}.*/\1/p" "$here/am62p-dss-regdump.sh")
    [ "$got" = "$v" ] || fail "default $k is '$got', README cites $v"
    grep -q "$v" "$here/am62p-dss-regdump-README.md" || fail "README does not cite $v ($k)"
done

# IRQSTATUS decode through the parser (dispc_vp_irq_from_raw bit names).
python3 -I "$here/am62p-dss-regs.py" --irq "$T/out.txt" > "$T/irq.md" || fail "parser --irq"
grep -qF '| 0 | yes | yes | 800x480 | 0x00000021 | 0x00000013 | FRAMEDONE,VSYNC_EVEN,SYNC_LOST |' "$T/irq.md" \
    || fail "VP0 IRQSTATUS decode"
python3 -I - "$T/parsed.json" <<'PY' || fail "IRQSTATUS in json"
import json, sys
v = json.load(open(sys.argv[1]))["vps"]
assert v[0]["irqstatus"] == ["FRAMEDONE", "VSYNC_EVEN", "SYNC_LOST"]
assert v[1]["irqstatus_raw"] == "0x30200080"
PY

# The common1 region (tidss_am62_common1_regs: VP IRQSTATUS also at 0x7c).
DSS_BASE_COMMON=0x30201000 PATH="$T/bin:$PATH" sh "$T/sh/dump.sh" > "$T/out1.txt" || fail "common1 exit"
grep -qx 'VP0 IRQSTATUS = 0x3020107c' "$T/out1.txt" || fail "common1 VP0 IRQSTATUS"
grep -qx 'VP1 IRQSTATUS = 0x30201080' "$T/out1.txt" || fail "common1 VP1 IRQSTATUS"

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
