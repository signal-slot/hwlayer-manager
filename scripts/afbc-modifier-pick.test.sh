#!/bin/bash
# Test for afbc-modifier-pick.py. Run: bash scripts/afbc-modifier-pick.test.sh
here=$(cd "$(dirname "$0")" && pwd)
py=$here/afbc-modifier-pick.py
fx=$here/afbc-modifier-pick-fixtures
afbc=$here/../crates/composition-drm/examples/afbc_probe/afbc.rs
fail=0
check() { # name expected actual
  if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1"; echo "--- expected"; echo "$2"; echo "--- got"; echo "$3"; fail=1; fi
}

got=$(python3 -I "$py" "$fx/probe-sample.txt")
check summary-form "PICK plane=59 type=Primary format=XR24 modifier=0x800000000000041 (AFBC 16x16+SPARSE)
PICK plane=149 type=Overlay format=XB24 modifier=0x800000000000002 (AFBC 32x8)
NONE plane=77 type=Cursor reason=no AFBC modifier listed (linear only)
NONE plane=90 type=Overlay reason=AFBC listed only for formats the encoder does not take: XR30" "$got"

got=$(python3 -I "$py" "$fx/probe-infmt.txt")
check in-formats-form "NONE plane=59 type=Primary reason=no AFBC modifier listed (linear only)
PICK plane=149 type=Overlay format=XR24 modifier=0x800000000000041 (AFBC 16x16+SPARSE)" "$got"

got=$(python3 -I "$py" --all "$fx/probe-infmt.txt" | grep -c '^PICK')
check all-count 3 "$got"

got=$(python3 -I "$py" "$fx/props-sample.txt")
check props-form "NONE plane=59 type=Primary reason=no format list with modifiers in listing" "$got"

# refusal reasons, from stdin
got=$(printf 'plane 1 Overlay: x\n  formats (3): XR24:0x800000000000022 XR24:0x800000000000003 XR24:0xb00000000000002\n' | python3 -I "$py")
check refused-reasons "NONE plane=1 type=Overlay reason=AFBC listed but refused: block size code 3 not encoded (1 modifiers); flags SPLIT not encoded (1 modifiers)" "$got"

# YTR/CBR/SPLIT preference and decode
got=$(printf 'plane 2 Overlay: x\n  formats (3): XR24:0x800000000000052 XR24:0x8000000000000c2 XR24:0x800000000000012\n' | python3 -I "$py")
check prefer-sparse-then-no-ytr "PICK plane=2 type=Overlay format=XR24 modifier=0x8000000000000c2 (AFBC 32x8+SPARSE+CBR)" "$got"

# recorded RK3572 listing (scripts/testdata/afbc-modifier-pick/README.md)
raw=$here/testdata/afbc-modifier-pick/rk3572-ok3572-c-probe-raw-2026-12-14.txt
got=$(python3 -I "$py" "$raw" | grep -E 'plane=(149|77) ')
check real-rk3572 "PICK plane=149 type=Overlay format=XR24 modifier=0x800000000000042 (AFBC 32x8+SPARSE)
NONE plane=77 type=Cursor reason=no AFBC modifier listed (linear only)" "$got"

# empty input is an error
python3 -I "$py" </dev/null 2>/dev/null; check empty-input-rc 1 "$?"

# the RULES table against afbc.rs
if [ -f "$afbc" ]; then
  c() { sed -n "s/^pub const $1: u64 = \(.*\);/\1/p" "$afbc"; }
  want="BLOCK_SIZE_MASK=$(c BLOCK_SIZE_MASK) BLOCK_SIZE_16X16=$(c BLOCK_SIZE_16X16) BLOCK_SIZE_32X8=$(c BLOCK_SIZE_32X8) YTR=$(c YTR) SPLIT=$(c SPLIT) SPARSE=$(c SPARSE) CBR=$(c CBR) TILED=$(c TILED) SC=$(c SC) DB=$(c DB) BCH=$(c BCH) USM=$(c USM)"
  have=$(python3 -I - "$py" <<'PY'
import sys, importlib.util
spec = importlib.util.spec_from_file_location("p", sys.argv[1]); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
R = m.RULES
inv = {}
for d in (R["allowed_flags"], R["refused_flags"]):
    for b, n in d.items(): inv[n] = b
bl = {n: b for b, n in R["blocks"].items()}
f = lambda v: "0x%x" % v
print("BLOCK_SIZE_MASK=%s BLOCK_SIZE_16X16=%d BLOCK_SIZE_32X8=%d " % (f(R["block_mask"]), bl["16x16"], bl["32x8"]) +
      " ".join("%s=1 << %d" % (n, inv[n].bit_length() - 1) for n in ["YTR","SPLIT","SPARSE","CBR","TILED","SC","DB","BCH","USM"]))
PY
)
  check rules-vs-afbc.rs "$want" "$have"
  names=$(sed -n '/^const REFUSED_FLAGS/,/^\];/p' "$afbc" | grep -o '"[A-Z]*"' | tr -d '"' | sort | tr '\n' ' ')
  mine=$(python3 -I -c "
import importlib.util,sys
s=importlib.util.spec_from_file_location('p','$py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
print(' '.join(sorted(m.RULES['refused_flags'].values())),'')")
  check refused-set "$names" "$mine"
  fm=$(sed -n '/pub fn from_name/,/^    }/p' "$afbc" | grep -o '"[A-Z0-9]*" =>' | tr -d '" =>' | tr '\n' ' ')
  mine=$(python3 -I -c "
import importlib.util
s=importlib.util.spec_from_file_location('p','$py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
print(' '.join(m.RULES['formats']),'')")
  check formats "$fm" "$mine"
fi

[ $fail = 0 ] && echo PASS
exit $fail
