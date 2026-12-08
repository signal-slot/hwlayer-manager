#!/bin/sh
# Test for board-hook-marker.sh and kvm-marker-watch.sh with a mocked
# $HWL_BOARD_CAT and a mocked snapshot command. No board, no KVM.
here=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d "${TMPDIR:-/tmp}/hook-marker-test.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# --- board side
M=$T/markers
HWL_MARKER_FILE=$M sh "$here/board-hook-marker.sh" A1 hold-start || bad "hook exit"
HWL_MARKER_FILE=$M sh "$here/board-hook-marker.sh" A4 pre-revoke "two words" || bad "hook exit 2"
HWL_MARKER_FILE=$M sh "$here/board-hook-marker.sh" A6 hold-end
[ "$(wc -l < "$M")" -eq 3 ] && ok "three lines" || bad "line count"
grep -Eq '^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}Z A1 hold-start -$' "$M" && ok "line format" || bad "line format"
grep -q ' A4 pre-revoke two_words$' "$M" && ok "label cleaned" || bad "label"
sh "$here/board-hook-marker.sh" A1 2>/dev/null; [ $? -eq 2 ] && ok "usage exit" || bad "usage exit"

# --- host side
cat > "$T/snap" <<'EOF2'
#!/bin/sh
echo "$1" >> "$SNAPLOG"
n=$(wc -l < "$SNAPLOG")
echo "shot$n" > "$1"
EOF2
chmod +x "$T/snap"
export SNAPLOG=$T/snaplog
: > "$SNAPLOG"
# the mock "board": a file, appended to by a background job
B=$T/board
printf '%s\n' "t A1 hold-start -" > "$B"
( sleep 2; printf '%s\n' "t A4 pre-revoke lab" "t A6 hold-end -" "t A1 never -" >> "$B" ) &
HWL_BOARD_CAT="cat $B" HWL_KVM_SNAPSHOT=$T/snap HWL_MARKER_MAX=30 \
    sh "$here/kvm-marker-watch.sh" -d 0 -p 1 "$T/out" > "$T/watch.out" 2>&1
rc=$?
[ $rc -eq 0 ] && ok "stops with 0" || bad "watch exit $rc"
[ -f "$T/out/A1-hold-start.jpg" ] && [ -f "$T/out/A4-pre-revoke-lab.jpg" ] && ok "named files" || bad "names: $(ls "$T/out")"
[ "$(cat "$T/out/A1-hold-start.jpg")" = shot2 ] && ok "second shot kept" || bad "second shot"
[ "$(wc -l < "$SNAPLOG")" -eq 4 ] && ok "two calls per line" || bad "snapshot calls"
[ ! -e "$T/out/A6-hold-end.jpg" ] && [ ! -e "$T/out/A1-never.jpg" ] && ok "stopped at A6 end" || bad "A6 end"
ls "$T/out" | grep -q tmp && bad "tmp left" || ok "no tmp files"

# SIGTERM
: > "$SNAPLOG"
printf '%s\n' "t A2 hold-start -" > "$B"
HWL_BOARD_CAT="cat $B" HWL_KVM_SNAPSHOT=$T/snap sh "$here/kvm-marker-watch.sh" -d 0 -p 1 "$T/out2" > /dev/null 2>&1 &
pid=$!
sleep 3
kill -TERM $pid
i=0
while kill -0 $pid 2>/dev/null && [ $i -lt 50 ]; do sleep 0.2; i=$((i + 1)); done
if kill -0 $pid 2>/dev/null; then kill -KILL $pid; bad "SIGTERM did not stop it"; else ok "SIGTERM stops"; fi
[ -f "$T/out2/A2-hold-start.jpg" ] && ok "picture before SIGTERM" || bad "no picture"

# delay is honoured
: > "$SNAPLOG"
printf '%s\n' "t A3 hold-start -" "t A6 hold-end -" > "$B"
s=$(date +%s)
HWL_BOARD_CAT="cat $B" HWL_KVM_SNAPSHOT=$T/snap sh "$here/kvm-marker-watch.sh" -d 2 -p 1 "$T/out3" > /dev/null 2>&1
e=$(date +%s)
[ $((e - s)) -ge 2 ] && ok "delay waited" || bad "delay"
# unsafe fields written straight into the marker file: nothing escapes OUTDIR
mkdir -p "$T/sub"
: > "$SNAPLOG"
printf '%s\n' "t ../../../x y -" "t A1 .. -" "t * hold -" "t A1 a/b -" "t A7 ok -" "t A6 hold-end -" > "$B"
HWL_BOARD_CAT="cat $B" HWL_KVM_SNAPSHOT=$T/snap sh "$here/kvm-marker-watch.sh" -d 0 -p 1 "$T/sub/out5" > "$T/w5.out" 2>&1
[ "$(ls "$T/sub/out5")" = "A7-ok.jpg" ] && ok "unsafe lines skipped" || bad "unsafe: $(ls "$T/sub/out5")"
[ -z "$(ls "$T/sub" | grep -v '^out5$')" ] && [ ! -e "$T/x-y.jpg" ] && ok "nothing outside OUTDIR" || bad "escaped OUTDIR"
[ "$(grep -c 'skipping unsafe' "$T/w5.out")" -eq 4 ] && ok "four unsafe warned" || bad "warnings"
# missing HWL_BOARD_CAT
env -u HWL_BOARD_CAT sh "$here/kvm-marker-watch.sh" "$T/o4" 2>/dev/null; [ $? -eq 2 ] && ok "needs HWL_BOARD_CAT" || bad "no cat var"
exit $fail
