#!/bin/sh
# Host test of am62p-dss-regdump.sh: a fake devmem for the devmem route, and a
# sparse regular file standing in for /dev/mem (DSS_DEVMEM_PATH) for the
# python3-mmap route. Reads nothing real, touches no device.
set -e
here=$(cd "$(dirname "$0")" && pwd)
S=$here/am62p-dss-regdump.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/dssdump.XXXXXX")
trap 'rm -rf "$T"' EXIT
mkdir "$T/bin" "$T/empty" "$T/cwd" "$T/pybin" "$T/nopy"
fail() { echo "FAIL: $1" >&2; exit 1; }
SHBIN=$(command -v sh)
PY=$(command -v python3) || fail "python3 is needed on the host for this test"

# A readable stand-in path for the devmem route's readability check.
: > "$T/readable"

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

# Every register line, in output order (defaults: tidss_dispc_regs.h offsets,
# bases from the dss0 node of k3-am62p-main.dtsi, Toradex 6.6 tree; see the
# README "AM62P table"). Apart from the three VP0 values above, each register
# holds its own address.
cat > "$T/expect.txt" <<'E'
VP0 CONTROL = 0x00000021
VP0 SIZE_SCREEN = 0x01df031f
VP0 IRQSTATUS = 0x00000013
VP1 CONTROL = 0x3020b004
VP1 SIZE_SCREEN = 0x3020b050
VP1 IRQSTATUS = 0x30200080
COMMON IRQSTATUS_RAW = 0x30200028
VID0 ATTRIBUTES = 0x30202020
VID0 POSITION = 0x30202214
VID0 SIZE = 0x30202220
VID0 GLOBAL_ALPHA = 0x302021fc
VID0 PICTURE_SIZE = 0x3020220c
VID0 FIRH = 0x3020205c
VID0 FIRV = 0x30202064
VID0 PIXEL_INC = 0x30202210
VID0 ROW_INC = 0x3020221c
VID0 ACCU_H0 = 0x30202000
VID0 ACCU_V0 = 0x30202010
VID1 ATTRIBUTES = 0x30206020
VID1 POSITION = 0x30206214
VID1 SIZE = 0x30206220
VID1 GLOBAL_ALPHA = 0x302061fc
VID1 PICTURE_SIZE = 0x3020620c
VID1 FIRH = 0x3020605c
VID1 FIRV = 0x30206064
VID1 PIXEL_INC = 0x30206210
VID1 ROW_INC = 0x3020621c
VID1 ACCU_H0 = 0x30206000
VID1 ACCU_V0 = 0x30206010
OVR0.L0 ATTRIBUTES = 0x30207020
OVR0.L1 ATTRIBUTES = 0x30207024
OVR0 DEFAULT_COLOR = 0x30207008
OVR0 DEFAULT_COLOR2 = 0x3020700c
OVR1.L0 ATTRIBUTES = 0x30208020
OVR1.L1 ATTRIBUTES = 0x30208024
OVR1 DEFAULT_COLOR = 0x30208008
OVR1 DEFAULT_COLOR2 = 0x3020800c
E
NLINES=$(wc -l < "$T/expect.txt")
[ "$NLINES" -eq 37 ] || fail "expect list has $NLINES lines"

# check_lines OUT: every expected line present exactly, and nothing else.
check_lines() {
    while IFS= read -r l; do
        grep -qxF "$l" "$1" || fail "$2: missing line: $l"
    done < "$T/expect.txt"
    [ "$(grep -c ' = 0x' "$1")" -eq "$NLINES" ] || fail "$2: register line count"
    grep ' = 0x' "$1" | cmp -s - "$T/expect.txt" || fail "$2: register line order"
    ! grep -q 'read failed' "$1" || fail "$2: unexpected read failure"
}

# ---- devmem route ---------------------------------------------------------
DSS_DEVMEM_PATH=$T/readable PATH="$T/bin:$PATH" sh "$S" > "$T/out.txt" || fail "dump exit"
check_lines "$T/out.txt" devmem
grep -qx '# route: devmem' "$T/out.txt" || fail "devmem route header"
python3 -I "$here/am62p-dss-regs.py" --json "$T/out.txt" > "$T/parsed.json" || fail "parser rejected output"
grep -q '"go": true' "$T/parsed.json" || fail "GO bit not parsed"

# Default bases and offsets equal the values the README cites from source.
for kv in BASE_COMMON=0x30200000 BASE_VID0=0x30202000 BASE_VID1=0x30206000 \
  BASE_OVR0=0x30207000 BASE_OVR1=0x30208000 BASE_VP0=0x3020a000 BASE_VP1=0x3020b000 \
  OFF_VP_CONTROL=0x04 OFF_VP_SIZE_SCREEN=0x50 OFF_COMMON_VP_IRQSTATUS=0x7c \
  OFF_COMMON_IRQSTATUS_RAW=0x28 \
  OFF_VID_ATTRIBUTES=0x20 OFF_VID_GLOBAL_ALPHA=0x1fc OFF_VID_SIZE=0x220 \
  OFF_VID_POSITION=0x214 OFF_OVR_ATTRIBUTES=0x20 \
  OFF_VID_PICTURE_SIZE=0x20c OFF_VID_FIRH=0x5c OFF_VID_FIRV=0x64 \
  OFF_VID_PIXEL_INC=0x210 OFF_VID_ROW_INC=0x21c OFF_VID_ACCU_H0=0x00 \
  OFF_VID_ACCU_V0=0x10 OFF_OVR_DEFAULT_COLOR=0x08 OFF_OVR_DEFAULT_COLOR2=0x0c; do
    k=${kv%%=*}; v=${kv#*=}
    got=$(sed -n "s/^$k=.*:-\(0x[0-9a-fA-F]*\)}.*/\1/p" "$S")
    [ "$got" = "$v" ] || fail "default $k is '$got', README cites $v"
    grep -q "$v" "$here/am62p-dss-regdump-README.md" || fail "README does not cite $v ($k)"
    # Each default stays overridable through DSS_<name>.
    grep -q "^$k=\${DSS_$k:-" "$S" || fail "$k is not overridable through DSS_$k"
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
DSS_BASE_COMMON=0x30201000 DSS_DEVMEM_PATH=$T/readable PATH="$T/bin:$PATH" sh "$S" > "$T/out1.txt" || fail "common1 exit"
grep -qx 'VP0 IRQSTATUS = 0x3020107c' "$T/out1.txt" || fail "common1 VP0 IRQSTATUS"
grep -qx 'VP1 IRQSTATUS = 0x30201080' "$T/out1.txt" || fail "common1 VP1 IRQSTATUS"

# An offset override moves the read (DSS_OFF_*).
DSS_OFF_VID_FIRH=0x60 DSS_DEVMEM_PATH=$T/readable PATH="$T/bin:$PATH" sh "$S" > "$T/out2.txt" || fail "override exit"
grep -qx 'VID1 FIRH = 0x30206060' "$T/out2.txt" || fail "DSS_OFF_VID_FIRH override"

# ---- python3-mmap route: a sparse file in place of /dev/mem ---------------
# The file ends at the end of the VP1 page; every word holds its own address
# except the three VP0 values. Written with seek, so it stays sparse.
MEM=$T/mem.bin
"$PY" -I - "$MEM" "$T/expect.txt" <<'PY' || fail "building the fake register file"
import struct, sys
path, expect = sys.argv[1], sys.argv[2]
special = {0x3020a004: 0x21, 0x3020a050: 0x01df031f, 0x3020007c: 0x13}
end = 0x3020c000
with open(path, "wb") as f:
    f.truncate(end)
    for line in open(expect):
        v = int(line.split("=")[1], 16)
        a = v
        if v in special.values():
            a = [k for k, x in special.items() if x == v][0]
        f.seek(a)
        f.write(struct.pack("<I", special.get(a, a)))
PY
blocks=$(du -k "$MEM" | cut -f1)
[ "$blocks" -lt 1024 ] || fail "fake register file is not sparse (${blocks} KiB)"
sum0=$(cksum < "$MEM")

# Forced to python3 on a PATH that also has the fake devmem.
(cd "$T/cwd" && DSS_REGDUMP_FORCE_ROUTE=python3 DSS_DEVMEM_PATH=$MEM \
    PATH="$T/bin:$PATH" sh "$S") > "$T/py.txt" || fail "python3 route exit"
check_lines "$T/py.txt" python3
grep -qx '# route: python3-mmap' "$T/py.txt" || fail "python3 route header"
[ "$(head -n 1 "$T/py.txt")" = '# am62p-dss-regdump (read-only; not run on a board until a report says so)' ] \
    || fail "python3 route: first line"
# Same register lines as the devmem route.
grep -v '^#' "$T/out.txt" > "$T/a.txt"
grep -v '^#' "$T/py.txt" > "$T/b.txt"
cmp -s "$T/a.txt" "$T/b.txt" || fail "python3 and devmem routes differ"
# Read-only: the file is unchanged and the run created no file.
[ "$(cksum < "$MEM")" = "$sum0" ] || fail "python3 route changed the register file"
[ -z "$(ls -A "$T/cwd")" ] || fail "python3 route created a file in its working directory"
python3 -I "$here/am62p-dss-regs.py" --json "$T/py.txt" > "$T/pyparsed.json" || fail "parser rejected python3 output"
grep -q '"go": true' "$T/pyparsed.json" || fail "python3 route: GO bit not parsed"

# Fallback chosen on its own when devmem and devmem2 are missing.
ln -s "$PY" "$T/pybin/python3"
DSS_DEVMEM_PATH=$MEM PATH="$T/pybin" "$SHBIN" "$S" > "$T/py2.txt" || fail "fallback exit"
grep -qx '# route: python3-mmap' "$T/py2.txt" || fail "fallback not chosen without devmem/devmem2"
check_lines "$T/py2.txt" fallback

# A later failing read is a comment line, the rest still prints, exit 0:
# OVR1 moved past the end of the file (the mmap is refused).
DSS_BASE_OVR1=0x30300000 DSS_REGDUMP_FORCE_ROUTE=python3 DSS_DEVMEM_PATH=$MEM \
    PATH="$T/pybin" "$SHBIN" "$S" > "$T/py3.txt" || fail "partial exit"
grep -qx '# OVR1 DEFAULT_COLOR2: read failed' "$T/py3.txt" || fail "partial: failed line"
grep -qx 'OVR0 DEFAULT_COLOR2 = 0x3020700c' "$T/py3.txt" || fail "partial: good line"
grep -qx '# 4 register read(s) failed' "$T/py3.txt" || fail "partial: failure count"

# The reader process dies part way (as on a bus error): the lines it did not
# print are marked failed.
cat > "$T/nopy/python3" <<'F'
#!/bin/sh
echo 'VP0 CONTROL = 0x00000021'
echo 'VP0 SIZE_SCREEN = 0x01df031f'
exit 135
F
chmod +x "$T/nopy/python3"
DSS_DEVMEM_PATH=$MEM PATH="$T/nopy" "$SHBIN" "$S" > "$T/py4.txt" || fail "died exit"
grep -qx '# VP0 IRQSTATUS: read failed' "$T/py4.txt" || fail "died: missing line not marked"
grep -qx '# 35 register read(s) failed' "$T/py4.txt" || fail "died: failure count"

# ---- SKIP paths: one line, exit 0 -------------------------------------------
# skip_ok NAME OUT [REQUIRED-TEXT]
skip_ok() {
    [ "$(printf '%s\n' "$2" | wc -l)" -eq 1 ] || fail "$1: more than one line: $2"
    case $2 in "REGDUMP SKIP: "*) ;; *) fail "$1: no SKIP line: $2" ;; esac
    [ -z "${3:-}" ] || case $2 in *"$3"*) ;; *) fail "$1: reason lacks '$3': $2" ;; esac
}
# No tool at all: the reason names the three routes.
out=$(PATH="$T/empty" "$SHBIN" "$S") || fail "no-tool exit"
skip_ok "no tool" "$out" "devmem, devmem2 or python3"
# Forced python3 that is not there.
out=$(DSS_REGDUMP_FORCE_ROUTE=python3 PATH="$T/empty" "$SHBIN" "$S") || fail "forced exit"
skip_ok "forced missing python3" "$out" python3
out=$(DSS_REGDUMP_FORCE_ROUTE=bogus PATH="$T/empty" "$SHBIN" "$S") || fail "bogus route exit"
skip_ok "unknown route" "$out"
# Unreadable path (python3 route).
out=$(DSS_DEVMEM_PATH=$T/no-such-file PATH="$T/pybin" "$SHBIN" "$S") || fail "unreadable exit"
skip_ok "unreadable path" "$out" "not readable"
# Failing first read (python3 route): a file too short for the VP0 page.
head -c 4096 /dev/zero > "$T/short.bin"
out=$(DSS_DEVMEM_PATH=$T/short.bin PATH="$T/pybin" "$SHBIN" "$S") || fail "first-read exit"
skip_ok "python3 first read" "$out" "first read"
# A reader that dies before printing anything.
printf '#!/bin/sh\nexit 135\n' > "$T/nopy/python3"
out=$(DSS_DEVMEM_PATH=$MEM PATH="$T/nopy" "$SHBIN" "$S") || fail "dead reader exit"
skip_ok "reader died at once" "$out" "first read"
# Failing first read (devmem route): a tool that fails.
printf '#!/bin/sh\nexit 1\n' > "$T/bin/devmem"
out=$(DSS_DEVMEM_PATH=$T/readable PATH="$T/bin:$PATH" sh "$S") || fail "skip exit 2"
skip_ok "devmem first read" "$out" "first read"

# ---- read-only, by text ----------------------------------------------------
# No devmem call with a value argument.
if grep -E 'devmem2? +"?[^ ]+"? +(32|w) +(0x|[$"])' "$S" >/dev/null; then
    fail "script contains a devmem write form"
fi
# The python reader never opens or maps writable.
for w in O_RDWR O_WRONLY O_CREAT PROT_WRITE ACCESS_WRITE; do
    if grep -n "$w" "$S" >/dev/null; then fail "script contains $w"; fi
done
grep -q 'os.O_RDONLY | os.O_SYNC' "$S" || fail "python reader does not open O_RDONLY|O_SYNC"
grep -q 'prot=mmap.PROT_READ' "$S" || fail "python reader does not map PROT_READ"
grep -q 'python3 -I -c' "$S" || fail "python3 is not run isolated (-I)"
echo "ok"
