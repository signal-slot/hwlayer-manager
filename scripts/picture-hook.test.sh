#!/bin/sh
# Self-test for picture-hook.sh with a mocked capture command.
# Run: sh scripts/picture-hook.test.sh
# Builds fixtures under a mktemp directory inside $TMPDIR.

here=$(cd "$(dirname "$0")" && pwd)
hook=$here/picture-hook.sh
root=$(mktemp -d "${TMPDIR:-.}/pichook-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# Mock capture: a solid colour 8x8 binary PPM (camera-check reads P6).
cat > "$root/capture.sh" <<'M'
#!/bin/sh
printf 'P6\n8 8\n255\n' > "$1"
i=0
while [ $i -lt 64 ]; do printf '\310\024\024' >> "$1"; i=$((i + 1)); done
M
printf '#!/bin/sh\nexit 3\n' > "$root/capture-fail.sh"
mkdir "$root/exp"
# The picture is red (200,20,20): PASS against red, FAIL against blue.
mk_exp() {
	cat > "$root/exp/$1.json" <<J
{"rotation": 0, "panel": {"corners": [[0,0],[7,0],[7,7],[0,7]]},
 "regions": [{"name": "all", "rect": [0.2, 0.2, 0.8, 0.8], "expect": [$2]}]}
J
}
mk_exp PASSROW "200, 20, 20"
mk_exp FAILROW "20, 20, 200"

export PICTURE_EXPECT_DIR=$root/exp PICTURE_DELAY=0.3
# run_hold NAME ROW HOLD_SECONDS CAPTURE: start, hold, end; status of the end.
run_hold() {
	export PICTURE_DIR=$root/$1 PICTURE_CAPTURE=$4
	sh "$hook" "$2" hold-start || echo "hold-start status $?"
	sleep "$3"
	sh "$hook" "$2" hold-end
}
last() { tail -n 1 "$root/$1/pictures.log"; }

run_hold pass PASSROW 1 "sh $root/capture.sh"; rc=$?
[ "$rc" -eq 0 ] && ok "PASS exit 0" || bad "PASS exit $rc"
case $(last pass) in
"PASSROW hold-start "[0-9]*Z" $root/pass/PASSROW-hold-start-1.png PASS") ok "PASS logged" ;;
*) bad "PASS line: $(last pass)" ;;
esac
[ -s "$root/pass/PASSROW-hold-start-1.png" ] && ok "picture kept" || bad "no picture"

run_hold fail FAILROW 1 "sh $root/capture.sh"; rc=$?
[ "$rc" -eq 1 ] && ok "FAIL exit 1" || bad "FAIL exit $rc"
case $(last fail) in *" FAIL") ok "FAIL logged" ;; *) bad "FAIL line: $(last fail)" ;; esac

run_hold none NOEXP 1 "sh $root/capture.sh"; rc=$?
[ "$rc" -eq 0 ] && ok "no EXPECT exit 0" || bad "no EXPECT exit $rc"
case $(last none) in *" not judged") ok "not judged logged" ;; *) bad "none line: $(last none)" ;; esac

# Hold shorter than the delay: the picture must not appear later.
PICTURE_DELAY=1 run_hold short PASSROW 0 "sh $root/capture.sh"; rc=$?
[ "$rc" -eq 1 ] && ok "missed exit 1" || bad "missed exit $rc"
case $(last short) in *"picture missed"*) ok "picture missed logged" ;; *) bad "short line: $(last short)" ;; esac
sleep 1.5
set -- "$root"/short/*.png
[ -e "$1" ] && bad "picture exists after missed hold" || ok "no picture after missed hold"
[ "$(wc -l < "$root/short/pictures.log")" -eq 1 ] && ok "one log line" || bad "extra log lines"

run_hold cfail PASSROW 1 "sh $root/capture-fail.sh"; rc=$?
[ "$rc" -eq 1 ] && ok "capture failure exit 1" || bad "capture failure exit $rc"
case $(last cfail) in *"capture failed (status 3)") ok "capture failure logged" ;; *) bad "cfail line: $(last cfail)" ;; esac

# Immediate picture on a listed phase; other phases do nothing.
export PICTURE_DIR=$root/phase PICTURE_CAPTURE="sh $root/capture.sh" PICTURE_ON_PHASES="foo,bar"
sh "$hook" PASSROW bar; rc=$?
if [ "$rc" -eq 0 ] && grep -q '^PASSROW bar .* PASS$' "$root/phase/pictures.log"; then
	ok "PICTURE_ON_PHASES picture"; else bad "on-phase picture (rc $rc)"; fi
sh "$hook" PASSROW other
[ "$(wc -l < "$root/phase/pictures.log")" -eq 1 ] && ok "unlisted phase ignored" || bad "unlisted phase logged"

# PICTURE_SHOTS: a counting capture. Its first two images are red, later ones
# are blue; judged against blue, so only a third or later shot passes.
cat > "$root/count.sh" <<M
#!/bin/sh
n=0
[ -f "$root/calls" ] && read -r n < "$root/calls"
n=\$((n + 1))
echo "\$n" > "$root/calls"
printf 'P6\n8 8\n255\n' > "\$1"
i=0
while [ \$i -lt 64 ]; do
	if [ "\$n" -lt 3 ]; then printf '\310\024\024'; else printf '\024\024\310'; fi >> "\$1"
	i=\$((i + 1))
done
M
mk_exp BLUEROW "20, 20, 200"
calls() { read -r c < "$root/calls"; echo "$c"; }
rm -f "$root/calls"
run_hold shots BLUEROW 1 "sh $root/count.sh"; rc=$?
[ "$(calls)" -eq 3 ] && ok "default 3 calls" || bad "default calls $(calls)"
if [ "$rc" -eq 0 ]; then
	case $(last shots) in *" PASS") ok "third image judged" ;; *) bad "default line: $(last shots)" ;; esac
else bad "default exit $rc"; fi
[ "$(wc -l < "$root/shots/pictures.log")" -eq 1 ] && ok "one log line for 3 shots" || bad "log lines"

rm -f "$root/calls"
PICTURE_SHOTS=1 run_hold one BLUEROW 1 "sh $root/count.sh"; rc=$?
[ "$(calls)" -eq 1 ] && ok "PICTURE_SHOTS=1 one call" || bad "SHOTS=1 calls $(calls)"
if [ "$rc" -eq 1 ]; then
	case $(last one) in *" FAIL") ok "single first image judged" ;; *) bad "SHOTS=1 line: $(last one)" ;; esac
else bad "SHOTS=1 exit $rc"; fi

rm -f "$root/calls"
PICTURE_SHOTS=2 run_hold two BLUEROW 1 "sh $root/count.sh"; rc=$?
[ "$(calls)" -eq 2 ] && [ "$rc" -eq 1 ] && ok "PICTURE_SHOTS=2 override, second image judged" || bad "SHOTS=2 calls $(calls) exit $rc"

for v in 0 -1 x 1.5 2x; do
	PICTURE_SHOTS=$v PICTURE_DIR=$root/badshots PICTURE_CAPTURE="sh $root/capture.sh" \
		sh "$hook" A1 hold-start 2>/dev/null; rc=$?
	[ "$rc" -eq 2 ] && ok "PICTURE_SHOTS='$v' exit 2" || bad "PICTURE_SHOTS='$v' exit $rc"
done

# A5 and PICTURE_MODESET_COMPARE: the EXPECT file comes from scenario-expect.py.
# A5.json is red and would PASS the red picture; the generated drawing EXPECT
# wants the two-planes colours, so a FAIL shows the generated file was used.
mk_exp A5 "200, 20, 20"
run_hold a5plain A5 1 "sh $root/capture.sh"; rc=$?
[ "$rc" -eq 0 ] && ok "A5 without the variable uses A5.json" || bad "A5 plain exit $rc"
PICTURE_MODESET_COMPARE=drawing run_hold a5draw A5 1 "sh $root/capture.sh"; rc=$?
[ "$rc" -eq 1 ] && ok "A5 drawing exit 1" || bad "A5 drawing exit $rc"
case $(last a5draw) in *" FAIL") ok "A5 drawing judged by the generated EXPECT" ;; *) bad "a5draw line: $(last a5draw)" ;; esac
f=$root/a5draw/A5-hold-start-1.expect.json
if [ -s "$f" ] && ! grep -q '"compare"' "$f" && grep -q '"regions"' "$f"; then
	ok "drawing EXPECT has colours, no compare"; else bad "drawing EXPECT content"; fi
PICTURE_MODESET_COMPARE=changed run_hold a5chg A5 1 "sh $root/capture.sh"
f=$root/a5chg/A5-hold-start-1.expect.json
grep -q '"compare"' "$f" 2>/dev/null && ok "changed EXPECT has compare" || bad "changed EXPECT content"
# Other rows ignore the variable.
PICTURE_MODESET_COMPARE=drawing run_hold a5other PASSROW 1 "sh $root/capture.sh"; rc=$?
[ "$rc" -eq 0 ] && ok "other row ignores the variable" || bad "other row exit $rc"
set -- "$root"/a5other/*.expect.json
[ -e "$1" ] && bad "other row wrote a generated EXPECT" || ok "other row wrote no generated EXPECT"
PICTURE_MODESET_COMPARE=bogus PICTURE_DIR=$root/a5bad PICTURE_CAPTURE="sh $root/capture.sh" \
	sh "$hook" A5 hold-start 2>/dev/null; rc=$?
[ "$rc" -eq 2 ] && ok "bad A5 compare value exit 2" || bad "bad A5 compare value exit $rc"

# before-revoke: one picture at once, judged and logged, no waiting, and a
# later hold-start/hold-end on the same row still works.
cat > "$root/count2.sh" <<M
#!/bin/sh
echo x >> "$root/calls2"
sh $root/capture.sh "\$1"
M
export PICTURE_DIR=$root/br PICTURE_CAPTURE="sh $root/count2.sh" PICTURE_DELAY=5 PICTURE_SHOTS=1
t0=$(date +%s)
sh "$hook" PASSROW before-revoke; rc=$?
t1=$(date +%s)
[ "$rc" -eq 0 ] && ok "before-revoke exit 0" || bad "before-revoke exit $rc"
[ $((t1 - t0)) -lt 3 ] && ok "before-revoke does not wait" || bad "before-revoke waited"
[ "$(wc -l < "$root/calls2")" -eq 1 ] && ok "before-revoke one capture" || bad "before-revoke captures"
case $(last br) in
"PASSROW before-revoke "[0-9]*Z" $root/br/PASSROW-before-revoke-1.png PASS") ok "before-revoke logged and judged" ;;
*) bad "before-revoke line: $(last br)" ;;
esac
[ -s "$root/br/PASSROW-before-revoke-1.png" ] && ok "before-revoke picture kept" || bad "before-revoke no picture"
sleep 1
[ "$(wc -l < "$root/calls2")" -eq 1 ] && ok "before-revoke leaves no job" || bad "before-revoke job"
PICTURE_DELAY=0.3 sh "$hook" PASSROW hold-start
sleep 1
sh "$hook" PASSROW hold-end; rc=$?
[ "$rc" -eq 0 ] && ok "hold after before-revoke exit 0" || bad "hold after before-revoke exit $rc"
[ "$(wc -l < "$root/br/pictures.log")" -eq 2 ] && [ "$(wc -l < "$root/calls2")" -eq 2 ] &&
	grep -q '^PASSROW hold-start .* PASS$' "$root/br/pictures.log" &&
	ok "later hold-start unaffected" || bad "hold after before-revoke log"
PICTURE_DIR=$root/brf PICTURE_CAPTURE="sh $root/capture-fail.sh" sh "$hook" PASSROW before-revoke; rc=$?
[ "$rc" -eq 1 ] && ok "before-revoke capture failure exit 1" || bad "before-revoke failure exit $rc"
unset PICTURE_SHOTS
export PICTURE_DELAY=0.3

# Environment errors.
PICTURE_CAPTURE= sh "$hook" A1 hold-start 2>/dev/null; rc=$?
[ "$rc" -eq 2 ] && ok "missing capture exit 2" || bad "missing capture exit $rc"

exit $fail
