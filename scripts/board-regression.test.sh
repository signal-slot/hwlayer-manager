#!/bin/sh
# Self-test for board-regression.sh. Run: sh scripts/board-regression.test.sh
# Every run below is synthetic: pictures drawn here, result.txt, logs and
# CETRACE traces written here. It tests the wrapper, never a board.
# Builds its files under a mktemp directory inside $TMPDIR (or .).

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/board-regression.sh
root=$(mktemp -d "${TMPDIR:-.}/board-regression-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$@"; }

W=480
H=270

# draw.py KIND OUT [camera]: a P6 picture in the harness's two-planes
# layout (scenarios.rs two_planes(): bottom plane full screen with a white
# 8 px frame, top plane w/2 x h/2 in the middle with an 8 px frame).
# KIND two-planes: blue / red (also the rotate and revoke colours);
# recovered: green / yellow. 'camera' puts the screen in a dark surround
# and turns the picture upside down, like the board camera.
cat > "$root/draw.py" <<'P'
import sys
kind, out = sys.argv[1], sys.argv[2]
camera = len(sys.argv) > 3
w, h = 480, 270
BLUE, RED = (0x00, 0x20, 0x80), (0xE0, 0x10, 0x10)
GREEN, YELLOW = (0x10, 0xC0, 0x10), (0xF0, 0xE0, 0x00)
WHITE = (0xFF, 0xFF, 0xFF)
bottom, top, topframe = {"two-planes": (BLUE, RED, YELLOW),
                         "recovered": (GREEN, YELLOW, BLUE)}[kind]
B = 8
def screen(x, y):
    if x < B or y < B or x >= w - B or y >= h - B:
        return WHITE
    tx, ty = w // 4, h // 4
    if tx <= x < tx + w // 2 and ty <= y < ty + h // 2:
        inner = tx + B <= x < tx + w // 2 - B and ty + B <= y < ty + h // 2 - B
        return top if inner else topframe
    return bottom
if camera:
    # 600x360 picture, screen at (60, 45), surround nearly black.
    pw, ph, ox, oy = 600, 360, 60, 45
    pix = [screen(x - ox, y - oy) if ox <= x < ox + w and oy <= y < oy + h
           else (8, 8, 8) for y in range(ph) for x in range(pw)]
    pix.reverse()  # 180 degrees
else:
    pw, ph = w, h
    pix = [screen(x, y) for y in range(h) for x in range(w)]
with open(out, "wb") as f:
    f.write(b"P6\n%d %d\n255\n" % (pw, ph))
    f.write(bytes(c for p in pix for c in p))
P

# Corners of the screen in the upright camera picture, as fractions.
CORNERS=0.1,0.125,0.9,0.125,0.9,0.875,0.1,0.875

py "$root/draw.py" two-planes "$root/two-planes.ppm"
py "$root/draw.py" recovered "$root/recovered.ppm"
py "$root/draw.py" two-planes "$root/two-planes-cam.ppm" camera
py "$root/draw.py" recovered "$root/recovered-cam.ppm" camera

# trace FILE KIND...: a CETRACE file as the harness writes it (hdr first,
# no '# date:' line), one line per event kind.
trace() {
	f=$1; shift
	{
		echo 'CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1 at_unit=ms build="0.0.0" board="linux-drm"'
		n=1
		for k in "$@"; do
			echo "CETRACE v=1 ev=$k seq=$n t=$((n * 1000)) at=0 out=0"
			n=$((n + 1))
		done
	} > "$f"
}

# make_run DIR [camera]: a correct synthetic run of rows A1-A6.
make_run() {
	d=$1 sfx=
	[ "${2:-}" = camera ] && sfx=-cam
	s=$d/scenarios
	for spec in A1:startup A2:steady-state A3:stop-restart A4:lease-loss \
		A5:modeset A6:display-recovery; do
		r=${spec%%:*} name=${spec#*:}
		mkdir -p "$s/$r"
		{
			echo "SCENARIO $name PASS"
			echo "exit=0"
			echo "trace: commit=3 latched=3 released=0 dropped=0 device_lost=0 lines=4"
		} > "$s/$r/result.txt"
	done
	for run in A1/master A1/kernel-lease A3/TERM A3/restart-after-TERM \
		A3/KILL A3/restart-after-KILL A4/revoke A5/modeset A6/recovery; do
		echo "VERDICT synthetic PASS" > "$s/$run.log"
		trace "$s/$run.trace" validate commit latched
	done
	echo "VERDICT rotate PASS" > "$s/A2/rotate.log"
	trace "$s/A2/rotate.trace" validate commit latched released
	p=$d/pictures
	mkdir -p "$p"
	n=0
	: > "$p/pictures.log"
	# pic ROW PHASE KIND: one picture and its pictures.log line.
	pic() {
		n=$((n + 1))
		f=$1-$2-$n.png	# picture-hook.sh's name; the content is P6
		cp "$root/$3$sfx.ppm" "$p/$f"
		echo "$1 $2 2026-01-01T00:00:${n}Z /board/out/pictures/$f not judged" >> "$p/pictures.log"
	}
	pic A1 hold-start two-planes
	pic A1 hold-start two-planes
	pic A2 hold-start two-planes
	pic A3 hold-start two-planes
	pic A3 restart-start two-planes
	pic A3 hold-start two-planes
	pic A3 restart-start two-planes
	pic A4 hold-start two-planes
	pic A5 hold-start two-planes
	pic A6 hold-start two-planes
	pic A6 hold-start recovered
}

HDR="--board synthetic --commit 0123456789abcdef --date 2026-01-01 --source host"

# judge NAME DIR [ARGS...]: run judge into $root/NAME.sum; rc in jrc.
judge() {
	jn=$1 jd=$2; shift 2
	# shellcheck disable=SC2086
	sh "$tool" judge "$jd" $HDR "$@" --out "$root/$jn.sum" > "$root/$jn.out" 2> "$root/$jn.err"
	jrc=$?
}
# has NAME LINE: the summary NAME has the exact line LINE.
has() { grep -qx "$2" "$root/$1.sum"; }

ALLPASS="log=PASS picture=PASS trace=PASS row=PASS"

# 1. A correct run passes, and matches a baseline of the same verdicts.
make_run "$root/good"
judge good "$root/good" --capture kvm --width $W --height $H
n=0
for r in A1 A2 A3 A4 A5 A6; do has good "ROW $r $ALLPASS" && n=$((n + 1)); done
if [ $jrc -eq 0 ] && [ $n -eq 6 ]; then ok "correct run: every row PASS, exit 0"
else bad "correct run (exit $jrc, $n rows PASS)"; cat "$root/good.sum" "$root/good.err"; fi
if has good "# board-regression summary v1" && has good "DATE 2026-01-01" &&
	has good "COMMIT 0123456789abcdef" && has good "BOARD synthetic" &&
	has good "CAPTURE kvm" && has good "SOURCE host" &&
	has good "# not a hardware result: host run"; then
	ok "summary header"
else bad "summary header"; fi
sed 's/^DATE .*/DATE 2025-12-31/; s/^COMMIT .*/COMMIT fedcba9/; /^WHY /d' \
	"$root/good.sum" > "$root/good.baseline"
if sh "$tool" compare "$root/good.sum" "$root/good.baseline" > "$root/cmp1.out"; then
	ok "compare against a matching baseline exits 0 (date, commit, reasons ignored)"
else bad "compare against a matching baseline"; cat "$root/cmp1.out"; fi

# 2. A wrong picture (wrong colours) fails that row's picture leg and the row;
#    its log still passes (log pass + picture fail is a failure).
cp -R "$root/good" "$root/wrongpic"
cp "$root/recovered.ppm" "$root/wrongpic/pictures/A2-hold-start-3.png"
judge wrongpic "$root/wrongpic" --capture kvm --width $W --height $H
if [ $jrc -eq 1 ] && has wrongpic "ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL" &&
	has wrongpic "ROW A1 $ALLPASS" && grep -q '^WHY A2 picture hold-start-1: camera-check FAIL$' "$root/wrongpic.sum"; then
	ok "wrong picture: picture FAIL, row FAIL with a passing log, exit 1"
else bad "wrong picture (exit $jrc)"; cat "$root/wrongpic.sum"; fi
# The second A6 picture is judged as the picture after the recovery: the
# picture before the loss in its place fails.
cp -R "$root/good" "$root/a6order"
cp "$root/two-planes.ppm" "$root/a6order/pictures/A6-hold-start-11.png"
judge a6order "$root/a6order" --capture kvm --width $W --height $H
if has a6order "ROW A6 log=PASS picture=FAIL trace=PASS row=FAIL"; then
	ok "A6: the second picture must show the recovered drawing"
else bad "A6 picture order"; cat "$root/a6order.sum"; fi

# 3. A trace that lacks a required event kind fails the trace leg and the row.
cp -R "$root/good" "$root/notrace"
trace "$root/notrace/scenarios/A2/rotate.trace" validate commit latched
judge notrace "$root/notrace" --capture kvm --width $W --height $H
if [ $jrc -eq 1 ] && has notrace "ROW A2 log=PASS picture=PASS trace=FAIL row=FAIL" &&
	grep -q '^WHY A2 trace rotate.trace has no released event$' "$root/notrace.sum"; then
	ok "missing trace event: trace FAIL, row FAIL"
else bad "missing trace event (exit $jrc)"; cat "$root/notrace.sum"; fi
# A missing trace file and a trace with another date fail as well.
cp -R "$root/good" "$root/tracefile"
rm "$root/tracefile/scenarios/A1/kernel-lease.trace"
{ echo '# date: 2025-01-01'; cat "$root/good/scenarios/A5/modeset.trace"; } > "$root/tracefile/scenarios/A5/modeset.trace"
judge tracefile "$root/tracefile" --capture kvm --width $W --height $H
if has tracefile "ROW A1 log=PASS picture=PASS trace=FAIL row=FAIL" &&
	has tracefile "ROW A5 log=PASS picture=PASS trace=FAIL row=FAIL" &&
	grep -q '^WHY A1 trace no kernel-lease.trace$' "$root/tracefile.sum" &&
	grep -q '^WHY A5 trace check-trace-log: modeset.trace: .*differs' "$root/tracefile.sum"; then
	ok "missing trace file and conflicting trace date: trace FAIL"
else bad "trace file checks"; cat "$root/tracefile.sum"; fi
# A row the runner failed only on its --trace comparison: log PASS, trace FAIL.
cp -R "$root/good" "$root/tracecmp"
{ echo "SCENARIO lease-loss FAIL"; echo "trace: commit=3 latched=2 released=0 dropped=0 device_lost=1 lines=4";
  echo "failed: trace: latched=2 but the harness's records say 3"; } > "$root/tracecmp/scenarios/A4/result.txt"
judge tracecmp "$root/tracecmp" --capture kvm --width $W --height $H
if has tracecmp "ROW A4 log=PASS picture=PASS trace=FAIL row=FAIL"; then
	ok "runner trace comparison failure goes to the trace leg"
else bad "runner trace comparison failure"; cat "$root/tracecmp.sum"; fi
# A run without --trace: trace NOT-RUN, so the row is not a PASS.
cp -R "$root/good" "$root/untraced"
rm "$root/untraced/scenarios/A3/"*.trace
grep -v '^trace: ' "$root/good/scenarios/A3/result.txt" > "$root/untraced/scenarios/A3/result.txt"
judge untraced "$root/untraced" --capture kvm --width $W --height $H
if [ $jrc -eq 3 ] && has untraced "ROW A3 log=PASS picture=PASS trace=NOT-RUN row=NOT-RUN"; then
	ok "run without --trace: trace NOT-RUN, row NOT-RUN, exit 3"
else bad "run without --trace (exit $jrc)"; cat "$root/untraced.sum"; fi

# 4. A passing picture with a failing log fails the row (the reverse is case 2).
cp -R "$root/good" "$root/badlog"
{ echo "SCENARIO lease-loss FAIL"; echo "trace: commit=3 latched=3 released=0 dropped=0 device_lost=0 lines=4";
  echo "failed: device_lost_events=0, expected 1"; } > "$root/badlog/scenarios/A4/result.txt"
judge badlog "$root/badlog" --capture kvm --width $W --height $H
if [ $jrc -eq 1 ] && has badlog "ROW A4 log=FAIL picture=PASS trace=PASS row=FAIL" &&
	grep -q '^WHY A4 log device_lost_events=0, expected 1$' "$root/badlog.sum"; then
	ok "picture pass + log fail: row FAIL"
else bad "picture pass + log fail (exit $jrc)"; cat "$root/badlog.sum"; fi
# A missing picture (the hook's 'picture missed' line) is not a pass.
cp -R "$root/good" "$root/missed"
echo "A5 hold-end 2026-01-01T00:01:00Z - picture missed (hold shorter than 20s)" >> "$root/missed/pictures/pictures.log"
judge missed "$root/missed" --capture kvm --width $W --height $H
if has missed "ROW A5 log=PASS picture=FAIL trace=PASS row=FAIL"; then
	ok "missed picture: picture FAIL"
else bad "missed picture"; cat "$root/missed.sum"; fi
# BLOCKED and NOT-RUN rows carry their verdict to every leg.
cp -R "$root/good" "$root/blocked"
printf 'SCENARIO modeset BLOCKED\nBLOCKED: the connector offers one mode\n' > "$root/blocked/scenarios/A5/result.txt"
printf 'SCENARIO stop-restart NOT-RUN\nrow not selected\n' > "$root/blocked/scenarios/A3/result.txt"
judge blocked "$root/blocked" --capture kvm --width $W --height $H
if [ $jrc -eq 3 ] && has blocked "ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED" &&
	has blocked "ROW A3 log=NOT-RUN picture=NOT-RUN trace=NOT-RUN row=NOT-RUN"; then
	ok "BLOCKED and NOT-RUN rows, exit 3"
else bad "BLOCKED and NOT-RUN rows (exit $jrc)"; cat "$root/blocked.sum"; fi
# No capture path: picture NOT-RUN on every row.
judge nocap "$root/good" --capture none
if [ $jrc -eq 3 ] && has nocap "ROW A1 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN"; then
	ok "--capture none: picture NOT-RUN"
else bad "--capture none (exit $jrc)"; cat "$root/nocap.sum"; fi

# Board camera path: rotation 180 and explicit corners.
make_run "$root/cam" camera
judge cam "$root/cam" --capture camera --corners $CORNERS --width $W --height $H
n=0
for r in A1 A2 A3 A4 A5 A6; do has cam "ROW $r $ALLPASS" && n=$((n + 1)); done
if [ $jrc -eq 0 ] && [ $n -eq 6 ]; then ok "camera path: 180 degrees and corners, every row PASS"
else bad "camera path (exit $jrc)"; cat "$root/cam.sum"; fi
judge camkvm "$root/cam" --capture kvm --width $W --height $H
if [ $jrc -eq 1 ] && has camkvm "ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL"; then
	ok "camera picture judged with KVM settings fails"
else bad "camera picture with KVM settings (exit $jrc)"; fi

# EXPECT files in RUNDIR/expect win over the generated ones.
cp -R "$root/good" "$root/ownexp"
sh "$tool" expect "$root/ownexp/expect" --capture kvm --width $W --height $H || bad "expect exit"
if [ -f "$root/ownexp/expect/A1.json" ] && [ -f "$root/ownexp/expect/A6-hold-start-2.json" ]; then
	ok "expect writes the EXPECT set"
else bad "expect writes the EXPECT set"; fi
cp "$root/ownexp/expect/A6-hold-start-2.json" "$root/ownexp/expect/A1-hold-start.json"
judge ownexp "$root/ownexp" --capture kvm --width $W --height $H
if has ownexp "ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL" && has ownexp "ROW A2 $ALLPASS"; then
	ok "RUNDIR/expect wins over generated EXPECTs"
else bad "RUNDIR/expect"; cat "$root/ownexp.sum"; fi

# 5. A changed baseline makes compare exit 1 and name the row and leg.
sed 's/^ROW A3 .*/ROW A3 log=PASS picture=PASS trace=PASS row=FAIL/' "$root/good.baseline" > "$root/flip.baseline"
sh "$tool" compare "$root/good.sum" "$root/flip.baseline" > "$root/cmp5.out"; rc=$?
if [ $rc -eq 1 ] && grep -qx 'CHANGED A3 row: baseline=FAIL run=PASS' "$root/cmp5.out" &&
	[ "$(grep -c '^CHANGED' "$root/cmp5.out")" -eq 1 ]; then
	ok "changed baseline: compare exits 1 and names A3"
else bad "changed baseline (exit $rc)"; cat "$root/cmp5.out"; fi
sh "$tool" compare "$root/wrongpic.sum" "$root/good.baseline" > "$root/cmp6.out"; rc=$?
if [ $rc -eq 1 ] && grep -qx 'CHANGED A2 picture: baseline=PASS run=FAIL' "$root/cmp6.out" &&
	grep -qx 'CHANGED A2 row: baseline=PASS run=FAIL' "$root/cmp6.out"; then
	ok "a new failure shows as CHANGED lines"
else bad "new failure against baseline (exit $rc)"; cat "$root/cmp6.out"; fi
sed 's/^BOARD .*/BOARD other/' "$root/good.baseline" > "$root/board.baseline"
sh "$tool" compare "$root/good.sum" "$root/board.baseline" > "$root/cmp7.out"; rc=$?
if [ $rc -eq 1 ] && grep -qx 'CHANGED BOARD: baseline=other run=synthetic' "$root/cmp7.out"; then
	ok "a baseline of another board differs"
else bad "baseline of another board (exit $rc)"; fi
grep -v '^ROW A6 ' "$root/good.baseline" > "$root/short.baseline"
sh "$tool" compare "$root/good.sum" "$root/short.baseline" > "$root/cmp8.out"; rc=$?
if [ $rc -eq 1 ] && grep -qx 'CHANGED A6 row: baseline=missing run=PASS' "$root/cmp8.out"; then
	ok "a row missing from the baseline differs"
else bad "row missing from the baseline (exit $rc)"; fi

# bundle: a dated, scrubbed copy of the per-row results via board-run-bundle.sh.
mkdir "$root/bundle"
BOARD_RUN_BUNDLE_DATE=2026-01-01 BOARD_RUN_BUNDLE_UNAME=0.0-test \
	sh "$tool" bundle "$root/good" --soc bcm2712 --out "$root/bundle" > "$root/bundle.out" 2> "$root/bundle.err"; rc=$?
bf=$root/bundle/scenarios-2026-01-01-regression-bcm2712.txt
if [ $rc -eq 0 ] && [ -f "$bf" ] && grep -q '^# date: 2026-01-01$' "$bf" &&
	grep -q '^SCENARIO display-recovery PASS$' "$bf"; then
	ok "bundle writes the dated results file"
else bad "bundle (exit $rc)"; cat "$root/bundle.err"; fi

# Usage and input errors: exit 2.
uerr() { # NAME ARGS...
	un=$1; shift
	sh "$tool" "$@" > /dev/null 2>&1; urc=$?
	if [ $urc -eq 2 ]; then ok "usage error: $un"; else bad "usage error: $un (exit $urc)"; fi
}
uerr "no arguments"
uerr "unknown subcommand" frobnicate
uerr "judge without --board" judge "$root/good" --commit 0123abc --date 2026-01-01 --source host --capture kvm --out "$root/x.sum"
uerr "judge bad --capture" judge "$root/good" $HDR --capture photo --out "$root/x.sum"
uerr "judge bad --date" judge "$root/good" --board b --commit 0123abc --date 26-1-1 --source host --capture kvm --out "$root/x.sum"
uerr "judge camera without corners" judge "$root/good" $HDR --capture camera --out "$root/x.sum"
uerr "judge without --out" judge "$root/good" $HDR --capture kvm
uerr "judge missing run directory" judge "$root/nonexistent" $HDR --capture kvm --out "$root/x.sum"
uerr "judge option without value" judge "$root/good" $HDR --capture
uerr "compare with one file" compare "$root/good.sum"
printf 'ROW A1 log=PASS\n' > "$root/malformed.baseline"
uerr "compare malformed baseline" compare "$root/good.sum" "$root/malformed.baseline"
sed 's/picture=PASS/picture=GOOD/' "$root/good.baseline" > "$root/badvalue.baseline"
uerr "compare unknown verdict" compare "$root/good.sum" "$root/badvalue.baseline"
uerr "expect bad capture" expect "$root/e" --capture none
uerr "bundle bad soc" bundle "$root/good" --soc rk3588 --out "$root/bundle"
uerr "bundle option without value" bundle "$root/good" --soc

if [ $fail -eq 0 ]; then echo "board-regression.test.sh: all passed"; else echo "FAILED"; fi
exit $fail
