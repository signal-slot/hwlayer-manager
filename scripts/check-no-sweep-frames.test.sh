#!/bin/sh
# Self-test of check-no-sweep-frames.sh (path lists as arguments, host only).
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chk="$here/check-no-sweep-frames.sh"
fail=0
# expect NAME WANT PATH...
expect() {
    name=$1 want=$2; shift 2
    out=$("$chk" "$@" 2>&1); got=$?
    if [ "$got" -ne "$want" ]; then echo "FAIL: $name (exit $got, want $want)"; echo "$out"; fail=1
    else echo "ok: $name"; fi
}
expect_prints() { # NAME PATH
    out=$("$chk" "$2" 2>&1)
    case "$out" in *"$2"*) echo "ok: $1 prints path" ;; *) echo "FAIL: $1 path not printed"; fail=1 ;; esac
}
T=tools/liftoff-crosscheck
expect hand-made 0 $T/frames/board/rpi5-bcm2712.xcheck $T/topologies/bcm2712.xcheck $T/fixtures/imx95-synthetic.xcheck scripts/testdata/x.xcheck
expect committed-finding 0 $T/findings/imx95-observed.observed.fill.0002.s952efad51700068f.full.xcheck $T/findings/rk3588-probe.observed.rand.0195.fixed-zpos.xcheck
for f in fill zperm fmt scale tie alpha0 rand; do
    expect "chunk $f" 1 /tmp/x/rpi5-bcm2712.observed.$f.00.xcheck
done
expect_prints chunk docs/x/rpi5-bcm2712.synthetic.rand.03.xcheck
expect finding 1 docs/rpi5.observed.scale.0012.s0123456789abcdef.structural.xcheck
expect finding-in-subdir-of-findings 1 $T/findings/sub/a.observed.tie.0001.s0123456789abcdef.full.xcheck
expect findings-name-at-root 1 a.observed.tie.0001.s0123456789abcdef.full.xcheck
expect chunk-in-findings-dir 0 $T/findings/a.observed.fill.00.xcheck
expect mixed 1 $T/frames/board/rpi5-bcm2712.xcheck docs/a.observed.fill.01.xcheck
expect not-a-family 0 a.observed.other.00.xcheck a.observed.fill.xcheck
expect usage 2 --bogus
"$chk" >/dev/null 2>&1 ; [ $? -eq 0 ] && echo "ok: current tree clean" || { echo "FAIL: current tree"; fail=1; }
[ "$fail" -eq 0 ] && echo "all passed"
exit "$fail"
