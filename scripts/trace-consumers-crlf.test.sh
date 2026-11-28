#!/bin/sh
# Host test: check-trace-log.sh, trace-to-metrics.py and trace-events.sh give
# the same output and exit code on the LF trace samples and on CRLF copies
# (board logs taken over a serial console end lines with CRLF).
# Run: sh scripts/trace-consumers-crlf.test.sh

here=$(cd "$(dirname "$0")" && pwd)
samples=$here/testdata/trace-samples
root=$(mktemp -d "${TMPDIR:-.}/crlf-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

mkdir "$root/lf" "$root/crlf" || exit 2
n=0
for f in "$samples"/*.log; do
    b=$(basename "$f")
    # strip CRs first so a sample that ever gains them is still converted once
    tr -d '\r' < "$f" > "$root/lf/$b"
    # dated copy: the samples have no date comment, so consumers that need
    # one reject them; this copy takes the accepting paths as well
    { printf '# date: 2026-11-28\n# host run, not a hardware result\n'; cat "$root/lf/$b"; } > "$root/lf/dated-$b"
    awk '{ printf "%s\r\n", $0 }' "$root/lf/dated-$b" > "$root/crlf/dated-$b"
    awk '{ printf "%s\r\n", $0 }' "$root/lf/$b" > "$root/crlf/$b"
    n=$((n + 1))
done
[ "$n" -gt 0 ] || { echo "FAIL: no sample logs"; exit 1; }
if grep -q "$(printf '\r')" "$root/crlf/hold.log"; then ok "CRLF copies carry CR"; else bad "CRLF copies carry CR"; fi

# run <tag> <dir> <cmd...>: stdout in $root/<tag>.out, exit code in $root/<tag>.rc
run() {
    tag=$1; dir=$2; shift 2
    (cd "$dir" && "$@") > "$root/$tag.out" 2> "$root/$tag.err"
    echo $? > "$root/$tag.rc"
}
same() { # <label> <tag-lf> <tag-crlf>
    if cmp -s "$root/$2.out" "$root/$3.out" && cmp -s "$root/$2.rc" "$root/$3.rc"; then
        ok "$1 (exit $(cat "$root/$2.rc"))"
    else
        bad "$1 differs between LF and CRLF"
        diff "$root/$2.out" "$root/$3.out" | head -5
        echo "exit: $(cat "$root/$2.rc") vs $(cat "$root/$3.rc")"
    fi
}

for b in $(cd "$root/lf" && ls); do
    for kind in lf crlf; do
        run "chk-$kind" "$root/$kind" sh "$here/check-trace-log.sh" "$b"
        run "met-$kind" "$root/$kind" python3 -I "$here/trace-to-metrics.py" "$b"
        run "evt-$kind" "$root/$kind" sh "$here/trace-events.sh" "$b"
    done
    same "check-trace-log.sh $b" chk-lf chk-crlf
    same "trace-to-metrics.py $b" met-lf met-crlf
    same "trace-events.sh $b" evt-lf evt-crlf
done

# several logs at once, with --require
for kind in lf crlf; do
    run "all-$kind" "$root/$kind" sh "$here/trace-events.sh" --require commit,latched hold.log stop.log recovery.log
    run "allchk-$kind" "$root/$kind" sh "$here/check-trace-log.sh" hold.log stop.log
done
same "trace-events.sh several logs" all-lf all-crlf
same "check-trace-log.sh several logs" allchk-lf allchk-crlf

# sanity: the CRLF copies are judged, not just copied
run s1 "$root/crlf" sh "$here/check-trace-log.sh" dated-hold.log
if [ "$(cat "$root/s1.rc")" = 0 ]; then ok "CRLF dated-hold.log accepted"; else bad "CRLF dated-hold.log accepted"; fi
run s4 "$root/crlf" python3 -I "$here/trace-to-metrics.py" dated-hold.log
if [ "$(cat "$root/s4.rc")" = 0 ] && grep -q '^RUN ' "$root/s4.out"; then ok "CRLF dated-hold.log converts"; else bad "CRLF dated-hold.log converts"; fi
run s2 "$root/crlf" sh "$here/check-trace-log.sh" bad-unknown-version.log
if [ "$(cat "$root/s2.rc")" = 1 ]; then ok "CRLF bad-unknown-version.log rejected"; else bad "CRLF bad-unknown-version.log rejected"; fi
run s3 "$root/crlf" sh "$here/trace-events.sh" hold.log
if grep -q 'commit=1 latched=1' "$root/s3.out"; then ok "CRLF hold.log counts"; else bad "CRLF hold.log counts"; fi

[ $fail -eq 0 ] && echo "all passed"
exit $fail
