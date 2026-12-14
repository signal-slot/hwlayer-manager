#!/bin/sh
# Host test for fence-step-snap.sh. Run: sh scripts/fence-step-snap.test.sh
# Uses a fake HWL_KVM_SNAPSHOT that copies a small JPEG made by
# testdata/fence-snap/gen.py. No device, no network.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/fence-step-snap.sh
command -v python3 >/dev/null 2>&1 || { echo "SKIP: python3 not found"; exit 0; }
root=$(mktemp -d "${TMPDIR:-/tmp}/fence-step-snap-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
python3 -I "$here/testdata/fence-snap/gen.py" "$root/frame.jpg" A 32x18 || exit 2

# Fake snapshot: counts calls in $root/count, slow (0.3 s) so the EOF wait is
# observable; fails when $root/fail exists; writes the call number as a tail
# comment-free copy so the last shot is identifiable by size is not needed.
cat >"$root/snap" <<EOS
#!/bin/sh
echo x >>"$root/count"
sleep 0.3
[ ! -e "$root/fail" ] || exit 4
cp "$root/frame.jpg" "\$1"
echo "SECRET-URL-LEAK"
EOS
chmod +x "$root/snap"

cat >"$root/stream" <<'EOS'
mode 1920x1080
step label=fence-hold-a expect="frame A: red rectangle over green full screen" t_ns=100
step label=fence-hold-start expect="frame A: red rectangle over green full screen" t_ns=200
FENCE-SIGNAL scenario=fence-hold
step label=fence-hold-end expect="frame A" t_ns=300
step label=fence-hold-signalled expect="frame B: blue rectangle over yellow full screen" t_ns=400
VERDICT fence-hold PASS ok
EOS
printf 'tail without newline' >>"$root/stream"

export HWL_KVM_SNAPSHOT="$root/snap"
o1=$root/o1
sh "$tool" -l 'fence-hold-start=0.1 fence-hold-signalled=0.2' -n 2 "$o1" <"$root/stream" >"$root/out1"
rc=$?
[ $rc -eq 0 ] && ok "exit 0" || bad "exit $rc"
cmp -s "$root/stream" "$root/out1" && ok "stream passed through unchanged" || bad "pass-through differs"
grep -q SECRET "$root/out1" "$o1/snaps.log" && bad "snapshot output leaked" || ok "snapshot output not passed on"
[ -s "$o1/001-fence-hold-start.jpg" ] && [ -s "$o1/002-fence-hold-signalled.jpg" ] && ok "file names" || bad "file names: $(ls "$o1")"
cmp -s "$root/frame.jpg" "$o1/001-fence-hold-start.jpg" && ok "kept picture is the JPEG" || bad "picture content"
[ "$(ls "$o1" | wc -l)" -eq 3 ] && ok "no stray files (shots dropped)" || bad "stray files: $(ls "$o1")"
[ "$(wc -l <"$o1/snaps.log")" -eq 2 ] && ok "two snaps.log lines" || bad "snaps.log: $(cat "$o1/snaps.log")"
grep -q '^label=fence-hold-start t_ns=200 start=[0-9.]* end=[0-9.]* status=0 file=001-fence-hold-start.jpg$' "$o1/snaps.log" &&
    grep -q '^label=fence-hold-signalled t_ns=400 .* status=0 file=002-fence-hold-signalled.jpg$' "$o1/snaps.log" &&
    ok "snaps.log fields" || bad "snaps.log fields: $(cat "$o1/snaps.log")"
[ "$(wc -l <"$root/count")" -eq 4 ] && ok "SHOTS=2 per capture" || bad "snapshot calls: $(wc -l <"$root/count")"
# the wait: each snapshot takes 0.3 s, so files and log lines exist at return only if EOF waited
[ "$(wc -l <"$o1/snaps.log")" -eq 2 ] && [ -s "$o1/002-fence-hold-signalled.jpg" ] && ok "waited for captures at EOF" || bad "returned too early"

# default labels, F4 labels, unlisted labels ignored
rm -f "$root/count"
printf '%s\n' 'step label=fence-timeout-1-start expect=x t_ns=5' 'step label=fence-timeout-1-end expect=x t_ns=6' |
    sh "$tool" -l 'fence-timeout-1-start=0' -n 1 "$root/o2" >/dev/null
[ -s "$root/o2/001-fence-timeout-1-start.jpg" ] && [ "$(wc -l <"$root/o2/snaps.log")" -eq 1 ] && ok "only listed label captured" || bad "label filter: $(ls "$root/o2")"
HWL_SNAP_LABELS= sh "$tool" "$root/o3" </dev/null >/dev/null && ok "empty stream" || bad "empty stream"
printf 'step label=fence-hold-start expect=x t_ns=1\n' | PICTURE_SHOTS=1 HWL_SNAP_LABELS='fence-hold-start=0' sh "$tool" "$root/o4" >/dev/null
[ -s "$root/o4/001-fence-hold-start.jpg" ] && ok "env label list and PICTURE_SHOTS" || bad "env config"

# implicit-hold: default labels capture start and signalled, not end
cat >"$root/istream" <<'EOS'
step label=implicit-hold-start expect="frame A" t_ns=10
step label=implicit-hold-end expect="frame A" t_ns=20
step label=implicit-hold-signalled expect="frame B" t_ns=30
step label=implicit-override-start expect="frame B" t_ns=40
EOS
env -u HWL_SNAP_LABELS sh "$tool" -n 1 "$root/oi" <"$root/istream" >/dev/null
[ -s "$root/oi/001-implicit-hold-start.jpg" ] && [ -s "$root/oi/002-implicit-hold-signalled.jpg" ] &&
    [ "$(wc -l <"$root/oi/snaps.log")" -eq 2 ] && ok "implicit-hold default labels" || bad "implicit default: $(ls "$root/oi")"
env -u HWL_SNAP_LABELS sh "$tool" -n 1 -l 'implicit-override-start=0' "$root/oj" <"$root/istream" >/dev/null
[ -s "$root/oj/001-implicit-override-start.jpg" ] && [ "$(wc -l <"$root/oj/snaps.log")" -eq 1 ] && ok "implicit-override via -l" || bad "implicit override: $(ls "$root/oj")"

# baseline
printf 'x\n' | sh "$tool" --baseline before -n 1 "$root/o5" >/dev/null
[ -s "$root/o5/000-before.jpg" ] && grep -q '^label=before t_ns=- ' "$root/o5/snaps.log" && ok "baseline picture" || bad "baseline"

# failing snapshot: status recorded, no file
touch "$root/fail"
printf 'step label=fence-hold-start expect=x t_ns=9\n' | sh "$tool" -l 'fence-hold-start=0' -n 1 "$root/o6" >/dev/null
rc=$?
grep -q 'status=4 file=-$' "$root/o6/snaps.log" && [ ! -e "$root/o6/001-fence-hold-start.jpg" ] && [ $rc -eq 0 ] && ok "failed snapshot recorded" || bad "failed snapshot: $(cat "$root/o6/snaps.log")"
rm -f "$root/fail"

# usage
sh "$tool" </dev/null >/dev/null 2>&1; [ $? -eq 2 ] && ok "no OUTDIR exit 2" || bad "no OUTDIR"
sh "$tool" -n 0 "$root/o7" </dev/null >/dev/null 2>&1; [ $? -eq 2 ] && ok "bad shots exit 2" || bad "bad shots"
sh "$tool" -l 'bad label=1' "$root/o7" </dev/null >/dev/null 2>&1; [ $? -eq 2 ] && ok "bad label list exit 2" || bad "bad list"
sh "$tool" -l 'a=x' "$root/o7" </dev/null >/dev/null 2>&1; [ $? -eq 2 ] && ok "bad delay exit 2" || bad "bad delay"
sh "$tool" --bogus "$root/o7" </dev/null >/dev/null 2>&1; [ $? -eq 2 ] && ok "unknown option exit 2" || bad "unknown option"

# offline mode: stills by label name and by manifest, no snapshot command
rm -f "$root/count"
mkdir "$root/st"
cp "$root/frame.jpg" "$root/st/fence-hold-start.jpg"
cp "$root/frame.jpg" "$root/st/implicit-hold-start.jpeg"
cp "$root/frame.jpg" "$root/st/shot7.jpg"
printf '# comment\nimplicit-hold-signalled=shot7.jpg\nfence-hold-signalled=../evil.jpg\n' >"$root/man"
{ cat "$root/stream"; echo; cat "$root/istream"; } >"$root/ostream"
env -u HWL_SNAP_LABELS HWL_KVM_SNAPSHOT=/nonexistent sh "$tool" -d "$root/st" -m "$root/man" --baseline fence-hold-start "$root/f1" <"$root/ostream" >"$root/out8"
rc=$?
[ $rc -eq 0 ] && [ ! -e "$root/count" ] && ok "offline: exit 0, snapshot command unused" || bad "offline rc=$rc"
[ -s "$root/f1/000-fence-hold-start.jpg" ] && [ -s "$root/f1/002-fence-hold-signalled.jpg" -o ! -e "$root/f1/002-fence-hold-signalled.jpg" ] && ok "offline: baseline" || bad "offline baseline"
[ -s "$root/f1/001-fence-hold-start.jpg" ] && [ -s "$root/f1/003-implicit-hold-start.jpg" ] && [ -s "$root/f1/004-implicit-hold-signalled.jpg" ] &&
    cmp -s "$root/frame.jpg" "$root/f1/004-implicit-hold-signalled.jpg" && ok "offline: SEQ-LABEL.jpg names (label file, .jpeg, manifest)" || bad "offline names: $(ls "$root/f1")"
grep -q '^label=fence-hold-signalled t_ns=400 start=[0-9.]* end=[0-9.]* status=1 file=-$' "$root/f1/snaps.log" &&
    [ ! -e "$root/f1/002-fence-hold-signalled.jpg" ] && ok "offline: missing/unsafe manifest file logged status=1" || bad "offline missing: $(cat "$root/f1/snaps.log")"
grep -q '^label=implicit-hold-start t_ns=10 .* status=0 file=003-implicit-hold-start.jpg$' "$root/f1/snaps.log" && ok "offline: snaps.log fields" || bad "offline log: $(cat "$root/f1/snaps.log")"
cmp -s "$root/ostream" "$root/out8" && ok "offline: stream passed through" || bad "offline pass-through"
# -l restricts labels; implicit-override via -l
env -u HWL_SNAP_LABELS sh "$tool" -d "$root/st" -l 'implicit-hold-start=0' "$root/f2" <"$root/istream" >/dev/null
[ "$(wc -l <"$root/f2/snaps.log")" -eq 1 ] && [ -s "$root/f2/001-implicit-hold-start.jpg" ] && ok "offline: -l filter" || bad "offline -l: $(ls "$root/f2")"
# no stream: label the stills found, list order
env -u HWL_SNAP_LABELS sh "$tool" -d "$root/st" -m "$root/man" "$root/f3" </dev/null >/dev/null
[ "$(wc -l <"$root/f3/snaps.log")" -eq 3 ] && [ -s "$root/f3/001-fence-hold-start.jpg" ] && [ -s "$root/f3/002-implicit-hold-start.jpg" ] && [ -s "$root/f3/003-implicit-hold-signalled.jpg" ] &&
    grep -q '^label=implicit-hold-signalled t_ns=- ' "$root/f3/snaps.log" && ok "offline: no stream, list order" || bad "offline no stream: $(cat "$root/f3/snaps.log")"
sh "$tool" -d "$root/nodir" "$root/f4" </dev/null >/dev/null 2>&1; [ $? -eq 2 ] && ok "offline: bad -d exit 2" || bad "offline bad -d"
sh "$tool" -m "$root/man" "$root/f4" </dev/null >/dev/null 2>&1; [ $? -eq 2 ] && ok "-m without -d exit 2" || bad "-m without -d"

[ $fail -eq 0 ] && echo "all fence-step-snap tests passed"
exit $fail
