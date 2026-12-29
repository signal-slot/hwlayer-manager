#!/bin/sh
# Test for recompute-board-metrics.sh on a synthetic directory built at run
# time. Synthetic data, not a board measurement; says nothing about M1-M3.
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/recompute-test.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# mklog FILE DATE(or -) COMMIT_TO_LATCH_NS
mklog() {
    {
        [ "$2" = - ] || echo "# date: $2"
        echo "RUN date=2026-01-01 side=linux tool=m2scene frames=4 mode=device"
        echo "MODE 640x480@60.000Hz output 0 (crtc 1)"
        echo 'CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=0 at_unit=same build="x" board="y"'
        echo "CETRACE v=1 ev=validate seq=1 t=999000000 at=999000000 out=1 layers=2 n=2 assign=0:57:3:0;1:63:4:1 result=ok dur=1000"
        n=1; seq=2; t=1000000000
        while [ $n -le 4 ]; do
            c=$t; l=$((t + $3))
            echo "CETRACE v=1 ev=commit seq=$seq t=$c at=$c out=1 result=ok sub=$n dur=1000"
            seq=$((seq + 1))
            echo "CETRACE v=1 ev=latched seq=$seq t=$l at=$c out=1 sub=$n tev=$l vseq=$n"
            seq=$((seq + 1))
            if [ $n -gt 1 ]; then
                echo "CETRACE v=1 ev=released seq=$seq t=$l at=$c buf=1 sub=$((n - 1))"
                seq=$((seq + 1))
            fi
            n=$((n + 1)); t=$((t + 16666666))
        done
        echo "RESULT committed=4 latched=4 dropped=0 timeouts=0"
    } >"$1"
}

mklog "$tmp/run-1.log" 2026-01-01 15000000
mklog "$tmp/run-2.log" 2026-01-01 16000000
mklog "$tmp/run-3.log" 2026-01-01 17000000
mklog "$tmp/run-nodate.log" - 15000000
echo "not a trace" >"$tmp/notes.txt"

out=$(timeout 60 sh "$here/recompute-board-metrics.sh" "$tmp" 2>&1); rc=$?
[ $rc -eq 0 ] && ok "exit 0" || { bad "exit $rc"; echo "$out"; }
case $out in *"SUMMARY dates=2026-01-01 runs=3 variant=none"*) ok "SUMMARY header runs=3" ;; *) bad "SUMMARY header"; echo "$out" ;; esac
case $out in *"skip run-nodate.log: trace-to-metrics.py exit "*) ok "skip line" ;; *) bad "skip line"; echo "$out" ;; esac
case $out in *"FI-2.late"*) ok "frame-interval used (HZ from MODE line)" ;; *) bad "no FI metrics" ;; esac
case $out in *"id=X-1.median"*) ok "trace-extra used" ;; *) bad "no X-1 metrics" ;; esac
case $out in *"id=M-2a.median"*"n=3 median=16.000000"*) ok "commit-to-latch median over runs" ;; *) bad "M-2a median"; echo "$out" ;; esac
m5='value=layer 0 plane 57 zpos 0, layer 1 plane 63 zpos 1'
case $out in *"$m5"*) ok "M-5.plane printed unquoted, as trace-to-metrics prints it" ;; *) bad "M-5.plane line"; echo "$out" ;; esac
case $out in *'id=M-5.plane name="plane assignment (first validate ok)" n=3 skipped=non-numeric'*) ok "summary accepts M-5.plane" ;; *) bad "M-5.plane summary"; echo "$out" ;; esac
printf '%s\n' "$out" | grep -q '^METRIC .* variant=' && bad "variant= left on a METRIC line" || ok "variant= suffix dropped"

# explicit --refresh-hz overrides the MODE line
out=$(timeout 60 sh "$here/recompute-board-metrics.sh" "$tmp" --refresh-hz 1000 2>&1)
case $out in *"refresh_hz=1000"*) ok "--refresh-hz honoured" ;; *) bad "--refresh-hz" ;; esac

# no usable log: exit 1
mkdir "$tmp/empty"; echo "x" >"$tmp/empty/a.txt"
timeout 60 sh "$here/recompute-board-metrics.sh" "$tmp/empty" >/dev/null 2>&1; rc=$?
[ $rc -eq 1 ] && ok "no usable log exits 1" || bad "empty dir exit $rc"

exit $fail
