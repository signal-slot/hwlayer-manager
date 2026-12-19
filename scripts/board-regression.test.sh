#!/bin/sh
# Self-test for board-regression.sh. Run: sh scripts/board-regression.test.sh
# The Linux A1-A6 runs below are synthetic: pictures drawn here, result.txt,
# logs and CETRACE traces written here. The AM62P R5F part judges the
# committed 2026-11-30 run again (console fixture in
# scripts/testdata/board-regression-am62p/, photographs read in place from
# docs/m3-am62p/): a host self-test, not a hardware result. It tests the
# wrapper, never a board.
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
# revoke: the same colours without any frame (revoke() draws none);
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
                         "revoke": (BLUE, RED, RED),
                         "recovered": (GREEN, YELLOW, BLUE)}[kind]
B = 8
def screen(x, y):
    if kind != "revoke" and (x < B or y < B or x >= w - B or y >= h - B):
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
py "$root/draw.py" revoke "$root/revoke.ppm"
py "$root/draw.py" two-planes "$root/two-planes-cam.ppm" camera
py "$root/draw.py" recovered "$root/recovered-cam.ppm" camera
py "$root/draw.py" revoke "$root/revoke-cam.ppm" camera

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
	pic A4 hold-start revoke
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

# Scene palette (--palette, RUNDIR/palette). A run whose pictures are drawn in
# the camera palette passes with it and fails with the harness colours; the
# summary records PALETTE and compare shows a change.
cat > "$root/recolour.py" <<'P'
import sys
# harness -> camera palette (scenario-expect.py PALETTES), exact matches only
m = {(0x00, 0x20, 0x80): (0x00, 0x18, 0x60), (0xE0, 0x10, 0x10): (0xA0, 0x08, 0x08),
     (0x10, 0xC0, 0x10): (0x08, 0x90, 0x08), (0xF0, 0xE0, 0x00): (0xA0, 0x90, 0x00),
     (0xFF, 0xFF, 0xFF): (0x80, 0x80, 0x80)}
d = open(sys.argv[1], "rb").read()
i = d.index(b"255\n") + 4
body = bytearray(d[i:])
for k in range(0, len(body), 3):
    body[k:k + 3] = bytes(m.get(tuple(body[k:k + 3]), tuple(body[k:k + 3])))
open(sys.argv[2], "wb").write(d[:i] + body)
P
for k in two-planes recovered revoke; do
	py "$root/recolour.py" "$root/$k.ppm" "$root/$k-pal.ppm"
	py "$root/recolour.py" "$root/$k-cam.ppm" "$root/$k-cam-pal.ppm"
done
palrun() { # DIR KIND-SUFFIX: a make_run whose pictures are the camera palette
	make_run "$1" ${2:+camera}
	for pp in "$1"/pictures/*.png; do
		for k in two-planes recovered revoke; do
			cmp -s "$pp" "$root/$k$3.ppm" && cp "$root/$k$3-pal.ppm" "$pp"
		done
	done
}
palrun "$root/pal" "" ""
judge palh "$root/pal" --capture kvm --width $W --height $H
judge palc "$root/pal" --capture kvm --width $W --height $H --palette camera
n=0
for r in A1 A2 A3 A4 A5 A6; do has palc "ROW $r $ALLPASS" && n=$((n + 1)); done
if [ $n -eq 6 ] && [ $jrc -eq 0 ] && has palc "PALETTE camera" &&
	has palh "ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL" && has palh "PALETTE harness"; then
	ok "palette: camera-palette pictures pass with --palette camera, fail with harness"
else bad "palette camera (exit $jrc, $n rows)"; cat "$root/palc.sum"; fi
echo camera > "$root/pal/palette"
judge palf "$root/pal" --capture kvm --width $W --height $H
n=0
for r in A1 A2 A3 A4 A5 A6; do has palf "ROW $r $ALLPASS" && n=$((n + 1)); done
if [ $n -eq 6 ] && has palf "PALETTE camera"; then ok "palette: RUNDIR/palette is read"
else bad "RUNDIR/palette"; fi
judge palo "$root/pal" --capture kvm --width $W --height $H --palette harness
if has palo "ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL" && has palo "PALETTE harness"; then
	ok "palette: --palette overrides RUNDIR/palette"
else bad "--palette override"; fi
# A colours file is applied after the palette: a value equal to the palette's
# keeps A1 passing, a different one for the camera-drawn blue fails it.
printf '0 24 96 blue bottom plane\n' > "$root/pal.col"
judge palcol "$root/pal" --capture kvm --width $W --height $H --palette camera --colours "$root/pal.col"
if has palcol "ROW A1 $ALLPASS"; then ok "palette: a colours file is applied after the palette"
else bad "colours over palette"; fi
printf '0 32 224 blue bottom plane\n' > "$root/pal2.col"
judge palcol2 "$root/pal" --capture kvm --width $W --height $H --palette camera --colours "$root/pal2.col"
if has palcol2 "ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL"; then
	ok "palette: a colours file wins over the palette"
else bad "colours file wins"; fi
# The camera path with camera-palette pictures.
palrun "$root/palcam" camera -cam
judge palcam "$root/palcam" --capture camera --corners $CORNERS --width $W --height $H --palette camera
n=0
for r in A1 A2 A3 A4 A5 A6; do has palcam "ROW $r $ALLPASS" && n=$((n + 1)); done
[ $n -eq 6 ] && ok "palette: camera capture path, camera palette, every row PASS" || bad "camera path palette"
# (b) the default stays as before: no palette file, no option = harness.
if has good "PALETTE harness" && has cam "PALETTE harness"; then ok "palette: default is harness"
else bad "default palette"; fi
# A summary without a PALETTE line (a committed baseline) reads as harness.
grep -v '^PALETTE ' "$root/good.sum" > "$root/nopal.baseline"
if sh "$tool" compare "$root/good.sum" "$root/nopal.baseline" > "$root/cmpn.out" &&
	sh "$tool" compare "$root/nopal.baseline" "$root/good.sum" > "$root/cmpn2.out"; then
	ok "palette: a baseline without PALETTE reads as harness"
else bad "baseline without PALETTE"; cat "$root/cmpn.out"; fi
if ! sh "$tool" compare "$root/palc.sum" "$root/nopal.baseline" > "$root/cmpc.out" &&
	grep -q 'CHANGED PALETTE: baseline=harness run=camera' "$root/cmpc.out"; then
	ok "palette: compare shows a palette change"
else bad "compare palette change"; cat "$root/cmpc.out"; fi
# expect --palette writes camera colours.
sh "$tool" expect "$root/pe" --capture kvm --palette camera || bad "expect --palette"
if grep -q '"expect"' "$root/pe/A1.json" && py - "$root/pe/A1.json" <<'P'
import json, sys
c = [r["expect"] for r in json.load(open(sys.argv[1]))["regions"]]
assert [0, 24, 96] in c and [160, 8, 8] in c, c
P
then ok "palette: expect --palette camera"; else bad "expect --palette camera"; fi
# (d) camera-check with the generated EXPECT separates camera yellow from white
# (recovery, after: top plane YELLOW); harness 'white' there is far from it.
py "$here/scenario-expect.py" recovery --palette camera --width $W --height $H > "$root/rec-cam.json"
py - "$root/rec-cam.json" "$root/yel.ppm" "$root/wht.ppm" <<'P'
import json, sys
e = json.load(open(sys.argv[1]))
for out, col in ((sys.argv[2], (0xA0, 0x90, 0)), (sys.argv[3], (0x80, 0x80, 0x80))):
    w, h = 480, 270
    px = [(0, 0, 0)] * (w * h)
    for r in e["regions"]:
        u0, v0, u1, v1 = r["rect"]
        c = col if r["name"] == "yellow top plane" else tuple(r["expect"])
        for y in range(int(v0 * h), int(v1 * h) + 1):
            for x in range(int(u0 * w), int(u1 * w) + 1):
                px[y * w + x] = c
    with open(out, "wb") as f:
        f.write(b"P6\n%d %d\n255\n" % (w, h))
        f.write(bytes(v for p in px for v in p))
P
py "$here/camera-check.py" "$root/yel.ppm" "$root/rec-cam.json" > "$root/y.log" 2>&1
py "$here/camera-check.py" "$root/wht.ppm" "$root/rec-cam.json" > "$root/w.log" 2>&1
if grep -q 'VERDICT: PASS' "$root/y.log" && grep -q 'VERDICT: FAIL' "$root/w.log"; then
	ok "palette: camera-check separates camera yellow from camera white"
else bad "yellow/white separation"; cat "$root/y.log" "$root/w.log"; fi

# Region rule (--match, RUNDIR/match). The camera-palette pictures with every
# colour about 100 off its palette value but still clearly nearest to it (as
# a camera with a shifted response shows them): the distance rule fails them,
# --match nearest passes every row; the summary records MATCH nearest.
cat > "$root/far.py" <<'P'
import sys
# camera palette -> about 100 off, nearest still the same entry
m = {(0x00, 0x18, 0x60): (0, 24, 196), (0xA0, 0x08, 0x08): (255, 0, 0),
     (0x08, 0x90, 0x08): (8, 244, 8), (0xA0, 0x90, 0x00): (230, 214, 0),
     (0x80, 0x80, 0x80): (186, 186, 186)}
d = open(sys.argv[1], "rb").read()
i = d.index(b"255\n") + 4
body = bytearray(d[i:])
for k in range(0, len(body), 3):
    body[k:k + 3] = bytes(m.get(tuple(body[k:k + 3]), tuple(body[k:k + 3])))
open(sys.argv[2], "wb").write(d[:i] + body)
P
farrun() { # DIR CAMERA-ARG SUFFIX: palrun, then every colour moved off the palette
	palrun "$1" "$2" "$3"
	for pp in "$1"/pictures/*.png; do py "$root/far.py" "$pp" "$pp"; done
}
farrun "$root/far" "" ""
judge fard "$root/far" --capture kvm --width $W --height $H --palette camera
judge farn "$root/far" --capture kvm --width $W --height $H --palette camera --match nearest
n=0
for r in A1 A2 A3 A4 A5 A6; do has farn "ROW $r $ALLPASS" && n=$((n + 1)); done
if [ $n -eq 6 ] && [ $jrc -eq 0 ] && has farn "MATCH nearest" &&
	has fard "ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL" && ! grep -q '^MATCH' "$root/fard.sum"; then
	ok "match: off-palette pictures fail by distance, pass with --match nearest"
else bad "match nearest (exit $jrc, $n rows)"; cat "$root/farn.sum"; fi
echo nearest > "$root/far/match"
echo camera > "$root/far/palette"
judge farf "$root/far" --capture kvm --width $W --height $H
n=0
for r in A1 A2 A3 A4 A5 A6; do has farf "ROW $r $ALLPASS" && n=$((n + 1)); done
if [ $n -eq 6 ] && has farf "MATCH nearest"; then ok "match: RUNDIR/match is read"
else bad "RUNDIR/match"; cat "$root/farf.sum"; fi
judge faro "$root/far" --capture kvm --width $W --height $H --match distance
if has faro "ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL" && ! grep -q '^MATCH' "$root/faro.sum"; then
	ok "match: --match overrides RUNDIR/match"
else bad "--match override"; fi
# The nearest rule still fails a wrong picture: in A1 the top plane shows
# the off-palette blue instead of the off-palette red.
cp -r "$root/far" "$root/farbad"
py - "$root/farbad/pictures" <<'P'
import glob, sys
for f in glob.glob(sys.argv[1] + "/A1*"):
    d = open(f, "rb").read()
    i = d.index(b"255\n") + 4
    body = bytearray(d[i:])
    for k in range(0, len(body), 3):
        if body[k:k + 3] == bytes((255, 0, 0)):
            body[k:k + 3] = bytes((0, 24, 196))
    open(f, "wb").write(d[:i] + body)
P
judge farbad "$root/farbad" --capture kvm --width $W --height $H --evidence "$root/farbad.ev"
if has farbad "ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL" && has farbad "ROW A2 $ALLPASS" &&
	grep -q '^FAIL  red top plane .* nearest BLUE' "$root/farbad.ev/pictures/A1-hold-start-1.check.txt"; then
	ok "match: nearest fails a picture whose top plane is the wrong colour"
else bad "nearest wrong colour"; cat "$root/farbad.sum"; fi
# The camera path, the same off-palette colours.
farrun "$root/farcam" camera -cam
judge farcam "$root/farcam" --capture camera --corners $CORNERS --width $W --height $H --palette camera --match nearest
n=0
for r in A1 A2 A3 A4 A5 A6; do has farcam "ROW $r $ALLPASS" && n=$((n + 1)); done
[ $n -eq 6 ] && ok "match: camera capture path, nearest, every row PASS" || { bad "camera path nearest"; cat "$root/farcam.sum"; }
# The default stays: the earlier summaries have no MATCH line; a summary
# without one reads as distance, compare shows a change of rule.
if ! grep -q '^MATCH' "$root/good.sum" && ! grep -q '^MATCH' "$root/palc.sum"; then
	ok "match: default writes no MATCH line"
else bad "default MATCH line"; fi
if ! sh "$tool" compare "$root/farn.sum" "$root/palc.sum" > "$root/cmpm.out" &&
	grep -q 'CHANGED MATCH: baseline=distance run=nearest' "$root/cmpm.out"; then
	ok "match: compare shows a rule change"
else bad "compare match change"; cat "$root/cmpm.out"; fi
# expect --match nearest writes the match block; distance writes the same files.
sh "$tool" expect "$root/pm" --capture kvm --palette camera --match nearest || bad "expect --match"
sh "$tool" expect "$root/pmd" --capture kvm --palette camera --match distance || bad "expect --match distance"
if py - "$root/pm/A1.json" <<'P'
import json, sys
m = json.load(open(sys.argv[1]))["match"]
assert m["rule"] == "nearest" and m["palette"] == "camera" and m["ratio"] == 0.75, m
P
then ok "match: expect --match nearest"; else bad "expect --match nearest"; fi
if diff -r "$root/pe" "$root/pmd" > /dev/null; then ok "match: expect --match distance equals the default"
else bad "expect --match distance"; fi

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

# bundle is host-neutral: the kernel is the board's from RUNDIR/kernel, or
# 'not-recorded'; the host's `uname -r` and absolute host paths are not
# written, and the recorded command line has relative paths.
hostk=$(uname -r)
bundle_run() { # NAME RUNDIR [ARGS...]: bundle into $root/NAME, rc in brc
	bn=$1 bd=$2; shift 2
	mkdir -p "$root/$bn"
	(unset BOARD_RUN_BUNDLE_UNAME; BOARD_RUN_BUNDLE_DATE=2026-01-01 \
		sh "$tool" bundle "$bd" --soc bcm2712 --out "$root/$bn" "$@") \
		> "$root/$bn.out" 2> "$root/$bn.err"
	brc=$?
	bf=$root/$bn/scenarios-2026-01-01-regression-bcm2712.txt
}
neutral() { # FILE: no absolute host path of this test in it
	! grep -q -e "$root" -e "$here" -e "$(pwd)" "$1"
}
cp -R "$root/good" "$root/kern"
echo "9.9.9-board" > "$root/kern/kernel"
bundle_run bkern "$root/kern"
if [ $brc -eq 0 ] && grep -qx '# kernel: 9.9.9-board' "$bf" && neutral "$bf" &&
	grep -qx '# command: sh board-regression.sh results .' "$bf" &&
	{ [ "$hostk" = 9.9.9-board ] || ! grep -qF -e "$hostk" "$bf"; }; then
	ok "bundle: kernel from RUNDIR/kernel, relative command, no host path"
else bad "bundle kernel from the run directory (exit $brc)"; cat "$bf" "$root/bkern.err"; fi
bundle_run bnone "$root/good"
if [ $brc -eq 0 ] && grep -qx '# kernel: not-recorded' "$bf" && neutral "$bf" &&
	{ [ "$hostk" = not-recorded ] || ! grep -qF -e "$hostk" "$bf"; }; then
	ok "bundle: no kernel recorded gives 'not-recorded', not the host's"
else bad "bundle without a kernel (exit $brc)"; cat "$bf"; fi
# A relative RUNDIR and --out give the same neutral file.
(cd "$root" && mkdir -p brel && unset BOARD_RUN_BUNDLE_UNAME &&
	BOARD_RUN_BUNDLE_DATE=2026-01-01 sh "$tool" bundle kern --soc bcm2712 --out brel) > /dev/null 2>&1
if [ -f "$root/brel/scenarios-2026-01-01-regression-bcm2712.txt" ] &&
	neutral "$root/brel/scenarios-2026-01-01-regression-bcm2712.txt"; then
	ok "bundle: relative RUNDIR and --out"
else bad "bundle with relative paths"; fi
echo "6.1 bad" > "$root/kern/kernel"
bundle_run bbad "$root/kern"
if [ $brc -eq 2 ]; then ok "bundle: a bad RUNDIR/kernel is a usage error"; else bad "bundle bad kernel file (exit $brc)"; fi

# bundle --soc bcm2711, rk3588, rk3572, stm32mp257 and imx8mp are accepted; an unknown soc is refused.
mkdir "$root/b2711" "$root/bunk"
BOARD_RUN_BUNDLE_DATE=2026-01-01 BOARD_RUN_BUNDLE_UNAME=0.0-test \
	sh "$tool" bundle "$root/good" --soc bcm2711 --out "$root/b2711" > /dev/null 2> "$root/b2711.err"; rc=$?
bf=$root/b2711/scenarios-2026-01-01-regression-bcm2711.txt
if [ $rc -eq 0 ] && [ -f "$bf" ] && grep -q '^SCENARIO display-recovery PASS$' "$bf"; then
	ok "bundle: --soc bcm2711 is accepted"
else bad "bundle bcm2711 (exit $rc)"; cat "$root/b2711.err"; fi
for s in rk3588 rk3572 stm32mp257 imx8mp; do
	mkdir "$root/b$s"
	BOARD_RUN_BUNDLE_DATE=2026-01-01 BOARD_RUN_BUNDLE_UNAME=0.0-test \
		sh "$tool" bundle "$root/good" --soc $s --out "$root/b$s" > /dev/null 2> "$root/b$s.err"; rc=$?
	if [ $rc -eq 0 ] && [ -f "$root/b$s/scenarios-2026-01-01-regression-$s.txt" ]; then
		ok "bundle: --soc $s is accepted"
	else bad "bundle $s (exit $rc)"; cat "$root/b$s.err"; fi
done
sh "$tool" bundle "$root/good" --soc bcm9999 --out "$root/bunk" > /dev/null 2> "$root/bunk.err"; rc=$?
if [ $rc -ne 0 ] && grep -q -- '--soc must be' "$root/bunk.err" && [ -z "$(ls "$root/bunk")" ]; then
	ok "bundle: an unknown soc is refused"
else bad "bundle unknown soc (exit $rc)"; fi

# A6 lookup follows the hold phases: two holds of two pictures each.
a6set() { # NAME KIND...: a copy of good whose A6 pictures are KIND...
	cp -R "$root/good" "$root/$1"
	an=$1; shift
	grep -v '^A6 ' "$root/$an/pictures/pictures.log" > "$root/$an/pl"
	ai=0
	for k in "$@"; do
		ai=$((ai + 1))
		cp "$root/$k.ppm" "$root/$an/pictures/A6-hold-start-9$ai.png"
		echo "A6 hold-start 2026-01-01T00:01:0${ai}Z /b/A6-hold-start-9$ai.png not judged" >> "$root/$an/pl"
	done
	mv "$root/$an/pl" "$root/$an/pictures/pictures.log"
}
a6set a6four two-planes two-planes recovered recovered
judge a6four "$root/a6four" --capture kvm --width $W --height $H
if [ $jrc -eq 0 ] && has a6four "ROW A6 $ALLPASS"; then
	ok "A6: two pictures per hold, before then after, PASS"
else bad "A6 with four pictures (exit $jrc)"; cat "$root/a6four.sum"; fi
a6set a6bad two-planes two-planes recovered two-planes
judge a6bad "$root/a6bad" --capture kvm --width $W --height $H
if [ $jrc -eq 1 ] && has a6bad "ROW A6 log=PASS picture=FAIL trace=PASS row=FAIL"; then
	ok "A6: a before picture in the second hold fails"
else bad "A6 four pictures, wrong last (exit $jrc)"; cat "$root/a6bad.sum"; fi
a6set a6odd two-planes recovered recovered
judge a6odd "$root/a6odd" --capture kvm --width $W --height $H
if has a6odd "ROW A6 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN" &&
	grep -q '^WHY A6 picture .*odd A6 picture count' "$root/a6odd.sum"; then
	ok "A6: an odd picture count is not guessed (NOT-RUN)"
else bad "A6 odd count (exit $jrc)"; cat "$root/a6odd.sum"; fi
# RUNDIR/expect overrides still decide the odd case.
mkdir "$root/a6odd/expect"
py "$here/scenario-expect.py" --scenario recovery --phase after --width $W --height $H --panel full --rotation 0 \
	> "$root/a6odd/expect/A6.json"
judge a6odd2 "$root/a6odd" --capture kvm --width $W --height $H
if has a6odd2 "ROW A6 log=PASS picture=FAIL trace=PASS row=FAIL"; then
	ok "A6: RUNDIR/expect still wins (the first picture fails the 'after' EXPECT)"
else bad "A6 override"; cat "$root/a6odd2.sum"; fi

# Measured panel colours (RUNDIR/colours or --colours) go into the generated
# EXPECTs. A picture whose blue is off by more than the tolerance fails with
# the harness colours and passes with the measured ones.
py - "$root/two-planes.ppm" "$root/shifted.ppm" <<'P'
import sys
d = open(sys.argv[1], "rb").read()
hdr, body = d[:d.index(b"255\n") + 4], bytearray(d[d.index(b"255\n") + 4:])
for i in range(0, len(body), 3):
    if tuple(body[i:i + 3]) == (0x00, 0x20, 0x80):
        body[i:i + 3] = bytes((0x00, 0x20, 0xE0))
open(sys.argv[2], "wb").write(hdr + body)
P
cp -R "$root/good" "$root/shift"
for sp in "$root"/shift/pictures/*.png; do
	cmp -s "$sp" "$root/two-planes.ppm" && cp "$root/shifted.ppm" "$sp"
done
judge shift0 "$root/shift" --capture kvm --width $W --height $H
printf '# measured\n0 32 224 blue bottom plane\n' > "$root/shift/colours"
judge shift1 "$root/shift" --capture kvm --width $W --height $H
if has shift0 "ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL" && [ $jrc -eq 0 ] &&
	has shift1 "ROW A1 $ALLPASS"; then
	ok "colours: RUNDIR/colours makes the measured blue pass"
else bad "colours file (exit $jrc)"; grep "^ROW" "$root/shift0.sum"; fi
# The same through --colours, and a wrong measured colour still fails A1.
mv "$root/shift/colours" "$root/shift.col"
judge shift2 "$root/shift" --capture kvm --width $W --height $H --colours "$root/shift.col"
if has shift2 "ROW A1 $ALLPASS"; then ok "colours: --colours FILE"; else bad "--colours"; fi
printf 'tolerance 500\n' > "$root/tol.col"
judge shift3 "$root/shift" --capture kvm --width $W --height $H --colours "$root/tol.col"
if has shift3 "ROW A1 $ALLPASS" && has shift3 "ROW A2 $ALLPASS"; then
	ok "colours: a tolerance line is passed through"
else bad "colours tolerance"; fi
printf '0 0 0 blue bottom plane\n' > "$root/wrong.col"
judge shift4 "$root/good" --capture kvm --width $W --height $H --colours "$root/wrong.col"
if [ $jrc -eq 1 ] && has shift4 "ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL"; then
	ok "colours: a wrong measured colour still fails the picture"
else bad "wrong colours (exit $jrc)"; fi
printf '1 2 3 no such region\n' > "$root/nore.col"
judge shift5 "$root/good" --capture kvm --width $W --height $H --colours "$root/nore.col"
[ $jrc -eq 2 ] && ok "colours: an unknown region name is an input error" || bad "unknown region (exit $jrc)"
printf '300 0 0 blue bottom plane\n' > "$root/range.col"
judge shift6 "$root/good" --capture kvm --width $W --height $H --colours "$root/range.col"
[ $jrc -eq 2 ] && ok "colours: out-of-range value is an input error" || bad "colour range (exit $jrc)"

# A4's generated EXPECT (revoke) names two edge regions with commas and spaces
# in the name, and has no 'absent' list; the colours file sets all four
# regions' colours, edge strips included, and a judge run on a picture whose
# blue and red are shifted passes only with all four named.
mkdir "$root/a4e"
printf '# measured\ntolerance 40\n0 32 224 blue bottom plane\n255 64 64 red top plane\n1 2 3 no white frame, bottom plane top edge\n4 5 6 no yellow frame, top plane top edge\n' > "$root/a4e.col"
sh "$tool" expect "$root/a4e" --capture camera --corners $CORNERS --width $W --height $H \
	--colours "$root/a4e.col" > "$root/a4e.out" 2>&1
a4erc=$?
py - "$root/a4e/A4.json" <<'P'
import json, sys
j = json.load(open(sys.argv[1]))
got = {r["name"]: r["expect"] for r in j["regions"]}
want = {"blue bottom plane": [0, 32, 224], "red top plane": [255, 64, 64],
        "no white frame, bottom plane top edge": [1, 2, 3],
        "no yellow frame, top plane top edge": [4, 5, 6]}
sys.exit(0 if got == want and j["tolerance"] == 40 and "absent" not in j else 1)
P
a4prc=$?
if [ $a4erc -eq 0 ] && [ $a4prc -eq 0 ]; then
	ok "colours: expect --capture camera sets A4's plane and edge regions (names with commas), no absent list"
else bad "A4 colours in generated EXPECT (expect $a4erc, check $a4prc)"; fi
printf '1 2 3 no yellow frame, top plane\n' > "$root/a4bad.col"
mkdir "$root/a4e2"
sh "$tool" expect "$root/a4e2" --capture camera --corners $CORNERS --colours "$root/a4bad.col" > /dev/null 2>&1
[ $? -eq 2 ] && ok "colours: a near-miss edge region name is an input error" || bad "A4 near-miss name"

# Judge (camera path, tolerance 48): A4's picture with blue and red shifted past the tolerance.
py - "$root/revoke-cam.ppm" "$root/revoke-shift.ppm" <<'P'
import sys
d = open(sys.argv[1], "rb").read()
k = d.index(b"255\n") + 4
hdr, body = d[:k], bytearray(d[k:])
for i in range(0, len(body), 3):
    t = tuple(body[i:i + 3])
    if t == (0x00, 0x20, 0x80):
        body[i:i + 3] = bytes((0x00, 0x20, 0xE0))
    elif t == (0xE0, 0x10, 0x10):
        body[i:i + 3] = bytes((0xFF, 0x40, 0x40))
open(sys.argv[2], "wb").write(hdr + body)
P
cp -R "$root/cam" "$root/a4s"
# 1920x1080 only sets the tolerance (48); the 480x270 picture is sampled by fractions.
CAMA="--capture camera --corners $CORNERS --width 1920 --height 1080"
for sp in "$root"/a4s/pictures/A4-*.png; do cp "$root/revoke-shift.ppm" "$sp"; done
judge a4s0 "$root/a4s" $CAMA
printf '0 32 224 blue bottom plane\n255 64 64 red top plane\n' > "$root/a4planes.col"
judge a4s1 "$root/a4s" $CAMA --colours "$root/a4planes.col"
printf '0 32 224 blue bottom plane\n255 64 64 red top plane\n0 32 224 no white frame, bottom plane top edge\n255 64 64 no yellow frame, top plane top edge\n' > "$root/a4all.col"
judge a4s2 "$root/a4s" $CAMA --colours "$root/a4all.col"
if has a4s0 "ROW A4 log=PASS picture=FAIL trace=PASS row=FAIL" &&
	has a4s1 "ROW A4 log=PASS picture=FAIL trace=PASS row=FAIL" &&
	has a4s2 "ROW A4 $ALLPASS"; then
	ok "colours: A4 judged with measured plane and edge colours (planes only leaves the edge regions failing)"
else bad "A4 judge with edge colours"; grep "^ROW A4" "$root"/a4s?.sum; fi

# ------------------------------------------------------------------------
# AM62P R5F path (--path am62p-r5f): HOST SELF-TEST built from the committed
# 2026-11-30 run (docs/m3-am62p-report.md). Not a hardware result: nothing
# runs on a board, the committed console and photographs are judged again.
# Photographs are read in place (symbolic links in scratch directories pick
# a subset or a wrong one); the console is the fixture, which must still
# equal the report's block.
repo=$(dirname "$here")
fx=$here/testdata/board-regression-am62p
photos=$repo/docs/m3-am62p
R5CORNERS=$(cat "$fx/corners-2026-11-30")
R5HDR="--path am62p-r5f --board verdin-am62p --commit 0f4cca01cfed --date 2026-11-30 --source host"
R5PASS="log=PASS picture=PASS trace=PASS row=PASS"
r5ok() { ok "am62p-r5f host self-test (2026-11-30 run, not a hardware result): $1"; }
r5bad() { bad "am62p-r5f host self-test: $1"; }
# r5judge NAME RUNDIR [ARGS...]: judge --path am62p-r5f into $root/NAME.sum.
r5judge() {
	jn=$1 jd=$2; shift 2
	# shellcheck disable=SC2086
	sh "$tool" judge "$jd" $R5HDR "$@" --out "$root/$jn.sum" > "$root/$jn.out" 2> "$root/$jn.err"
	jrc=$?
}
# r5run NAME [CONSOLE-SED]: RUNDIR with the fixture console (edited by the
# sed script if one is given) and the colours file.
r5run() {
	mkdir -p "$root/$1"
	if [ -n "${2:-}" ]; then sed "$2" "$fx/console-2026-11-30.txt" > "$root/$1/console"
	else cp "$fx/console-2026-11-30.txt" "$root/$1/console"; fi
	cp "$fx/colours-2026-11-30" "$root/$1/colours"
}
# r5pics DIR N=FILE...: DIR/sceneN.jpg -> docs/m3-am62p/FILE.
r5pics() {
	pd=$1; shift
	mkdir -p "$pd"
	for sp in "$@"; do ln -s "$photos/${sp#*=}" "$pd/scene${sp%%=*}.jpg"; done
}
R5CAM="--capture camera --rotation 0 --corners $R5CORNERS"

awk '/^## Console/ { f = 1; next } f && /^```$/ { if (b) exit; b = 1; next } b' \
	"$repo/docs/m3-am62p-report.md" > "$root/report-console.txt"
if [ -s "$root/report-console.txt" ] && cmp -s "$root/report-console.txt" "$fx/console-2026-11-30.txt"; then
	r5ok "the console fixture equals the report's trace buffer block"
else r5bad "console fixture differs from docs/m3-am62p-report.md"; fi

# R1. The good run: console fixture, the eight photographs in place, the
#     measured colours: every scene PASS, exit 0, and a matching baseline.
r5run r5good
r5judge r5good "$root/r5good" $R5CAM --pictures "$photos" --evidence "$root/r5good.ev"
n=0
for r in S1 S2 S3 S4 S5 S6 S7 S8; do has r5good "ROW $r $R5PASS" && n=$((n + 1)); done
if [ $jrc -eq 0 ] && [ $n -eq 8 ]; then r5ok "good run: S1-S8 log, picture and trace PASS, exit 0"
else r5bad "good run (exit $jrc, $n rows PASS)"; cat "$root/r5good.sum" "$root/r5good.err"; fi
if has r5good "# board-regression am62p-r5f summary v1" && has r5good "# not a hardware result: host run" &&
	has r5good "BOARD verdin-am62p" && has r5good "CAPTURE camera" && has r5good "SOURCE host" &&
	has r5good "WHY S3 log SCENE 3 ok, RESULT PASS (8 scenes, vsyncs 14156)" &&
	has r5good "WHY S7 picture camera-check PASS with scene 5's EXPECT, --compare with scene5: same (1 region(s) skipped by the colours file)" &&
	has r5good "WHY S1 trace trace buffer holds one complete run (BEGIN to RESULT, scenes 1-8)"; then
	r5ok "summary header and reasons"
else r5bad "summary header and reasons"; cat "$root/r5good.sum"; fi
# The EXPECTs are am62p-scenes.py's, with the measured colours put in.
py "$here/am62p-scenes.py" expect --scene 4 --width 1024 --height 600 --rotation 0 \
	--panel corners --corners "$R5CORNERS" > "$root/r5-e4.json"
if py - "$root/r5-e4.json" "$root/r5good.ev/expect/scene-4.json" <<'P'
import json, sys
a, b = (json.load(open(f)) for f in sys.argv[1:])
cols = {(255, 0, 0): [230, 5, 2], (0, 255, 0): [125, 231, 3]}
want = [dict(r, expect=cols[tuple(r["expect"])]) for r in a["regions"]
        if r["name"] != "below the rectangle"]
sys.exit(not (b["regions"] == want and b["panel"] == a["panel"] and b["rotation"] == 0))
P
then r5ok "scene 4's EXPECT is am62p-scenes.py expect --scene 4 with the colours file applied"
else r5bad "EXPECT of scene 4"; fi
sed 's/^DATE .*/DATE 2026-01-01/; /^WHY /d' "$root/r5good.sum" > "$root/r5good.baseline"
if sh "$tool" compare "$root/r5good.sum" "$root/r5good.baseline" > "$root/r5cmp1.out"; then
	r5ok "compare against a matching baseline: SAME"
else r5bad "compare against its baseline"; cat "$root/r5cmp1.out"; fi
sh "$tool" compare "$root/r5good.sum" "$root/good.baseline" > "$root/r5cmp2.out"; rc=$?
if [ $rc -eq 1 ] && grep -qx 'CHANGED PATH: baseline=linux run=am62p-r5f' "$root/r5cmp2.out" &&
	grep -qx 'CHANGED S1 row: baseline=missing run=PASS' "$root/r5cmp2.out"; then
	r5ok "compare against a Linux A1-A6 baseline: CHANGED PATH, exit 1"
else r5bad "compare against a Linux baseline (exit $rc)"; cat "$root/r5cmp2.out"; fi

# R2. Broken logs. A failed SCENE line (and its RESULT FAIL) fails that
#     scene's log; with its photograph passing, the row still fails.
r5run r5scene 's/^\(SCENE 3 .*\): ok$/\1: FAIL/; s/^RESULT PASS/RESULT FAIL/'
r5pics "$root/r5scene/pictures" 3=scene3.jpg
r5judge r5scene "$root/r5scene" $R5CAM
if [ $jrc -eq 1 ] && has r5scene "ROW S3 log=FAIL picture=PASS trace=PASS row=FAIL" &&
	has r5scene "WHY S3 log SCENE 3 FAIL" && has r5scene "WHY S1 log RESULT FAIL (8 scenes, vsyncs 14156)"; then
	r5ok "SCENE 3 FAIL with RESULT FAIL: S3 log FAIL beside a passing picture, row FAIL, exit 1"
else r5bad "failed SCENE line (exit $jrc)"; cat "$root/r5scene.sum"; fi
# Counts that disagree (latched 4 of 5 commits) on a line that says ok:
# am62p-scenes.py summary fails that scene alone.
r5run r5count 's/^\(SCENE 3 .*\)latched 5 (+1/\1latched 4 (+1/'
r5judge r5count "$root/r5count" --capture none
if [ $jrc -eq 1 ] && has r5count "ROW S3 log=FAIL picture=NOT-RUN trace=PASS row=FAIL" &&
	has r5count "ROW S2 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN"; then
	r5ok "latched != commits on scene 3: S3 log FAIL, the other scenes' logs PASS"
else r5bad "scene 3 counts (exit $jrc)"; cat "$root/r5count.sum"; fi
# RESULT FAIL with every SCENE line ok fails every scene's log.
r5run r5result 's/^RESULT PASS/RESULT FAIL/'
r5judge r5result "$root/r5result" --capture none
n=0
for r in S1 S2 S3 S4 S5 S6 S7 S8; do has r5result "ROW $r log=FAIL picture=NOT-RUN trace=PASS row=FAIL" && n=$((n + 1)); done
if [ $jrc -eq 1 ] && [ $n -eq 8 ]; then r5ok "RESULT FAIL alone: every scene's log FAIL"
else r5bad "RESULT FAIL alone (exit $jrc)"; cat "$root/r5result.sum"; fi
# A lost SCENE 7 line: the trace buffer holds no complete run.
r5run r5lost '/^SCENE 7 /d'
r5judge r5lost "$root/r5lost" --capture none
if [ $jrc -eq 1 ] && has r5lost "ROW S7 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL" &&
	has r5lost "WHY S1 trace am62p-trace-extract: incomplete run: missing SCENE 7" &&
	has r5lost "WHY S1 log am62p-scenes summary: missing scene 7"; then
	r5ok "a lost SCENE line: trace and log FAIL"
else r5bad "lost SCENE line (exit $jrc)"; cat "$root/r5lost.sum"; fi
# No console: every leg NOT-RUN.
mkdir "$root/r5none"
r5judge r5none "$root/r5none" --capture none
if [ $jrc -eq 3 ] && has r5none "ROW S5 log=NOT-RUN picture=NOT-RUN trace=NOT-RUN row=NOT-RUN"; then
	r5ok "no console: NOT-RUN, exit 3"
else r5bad "no console (exit $jrc)"; cat "$root/r5none.sum"; fi

# R3. Wrong pictures: scene 4's photograph as scene 2 (rectangle on the
#     wrong side, green instead of blue) and scene 3's as scene 7 (not what
#     scene 5 left) fail with a passing log.
r5run r5wrong
r5pics "$root/r5wrong/pictures" 2=scene4.jpg 5=scene5.jpg 7=scene3.jpg
r5judge r5wrong "$root/r5wrong" $R5CAM
if [ $jrc -eq 1 ] && has r5wrong "ROW S2 log=PASS picture=FAIL trace=PASS row=FAIL" &&
	has r5wrong "WHY S2 picture scene2: camera-check FAIL" &&
	has r5wrong "ROW S5 $R5PASS" &&
	has r5wrong "ROW S7 log=PASS picture=FAIL trace=PASS row=FAIL" &&
	has r5wrong "WHY S1 picture no picture scene1"; then
	r5ok "wrong photographs for scenes 2 and 7: picture FAIL with a passing log, exit 1"
else r5bad "wrong pictures (exit $jrc)"; cat "$root/r5wrong.sum"; fi
# Without the measured colours (am62p-scenes.py's pure colours) scene 2
# fails on the camera's blue, and without the skip line the region below
# the rectangle is outside the picture: camera-check error, FAIL.
mkdir -p "$root/r5pure"
cp "$fx/console-2026-11-30.txt" "$root/r5pure/console"
r5pics "$root/r5pure/pictures" 2=scene2.jpg
grep -v '^skip ' "$fx/colours-2026-11-30" > "$root/r5noskip.col"
r5judge r5pure "$root/r5pure" $R5CAM
r5judge r5noskip "$root/r5pure" $R5CAM --colours "$root/r5noskip.col"
if has r5pure "ROW S2 log=PASS picture=FAIL trace=PASS row=FAIL" &&
	has r5noskip "ROW S2 log=PASS picture=FAIL trace=PASS row=FAIL" &&
	grep -q '^WHY S2 picture scene2: camera-check error: .*outside the picture' "$root/r5noskip.sum"; then
	r5ok "pure colours or no skip line: scene 2 FAIL"
else r5bad "pure colours / no skip"; cat "$root/r5pure.sum" "$root/r5noskip.sum"; fi

# R4. Input errors of the path: exit 2.
printf 'purple 1 2 3\n' > "$root/r5bad.col"
r5judge r5badcol "$root/r5good" $R5CAM --pictures "$photos" --colours "$root/r5bad.col"
[ $jrc -eq 2 ] && r5ok "unknown colour name in the colours file: exit 2" || r5bad "bad colours line (exit $jrc)"
printf 'skip no such region\n' > "$root/r5skip.col"
r5judge r5badskip "$root/r5good" $R5CAM --pictures "$photos" --colours "$root/r5skip.col"
[ $jrc -eq 2 ] && r5ok "skip of an unknown region: exit 2" || r5bad "unknown skip (exit $jrc)"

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
uerr "judge unknown --path" judge "$root/good" $HDR --path zephyr --capture kvm --out "$root/x.sum"
uerr "judge --console on the Linux path" judge "$root/good" $HDR --capture kvm --console "$root/x" --out "$root/x.sum"
uerr "judge --rotation on the Linux path" judge "$root/good" $HDR --capture kvm --rotation 0 --out "$root/x.sum"
uerr "judge am62p-r5f with --scenarios" judge "$root/r5good" $R5HDR --capture none --scenarios "$root/good/scenarios" --out "$root/x.sum"
uerr "judge am62p-r5f camera without corners" judge "$root/r5good" $R5HDR --capture camera --out "$root/x.sum"
uerr "judge am62p-r5f bad rotation" judge "$root/r5good" $R5HDR --capture kvm --rotation 45 --out "$root/x.sum"
uerr "compare with one file" compare "$root/good.sum"
printf 'ROW A1 log=PASS\n' > "$root/malformed.baseline"
uerr "compare malformed baseline" compare "$root/good.sum" "$root/malformed.baseline"
sed 's/picture=PASS/picture=GOOD/' "$root/good.baseline" > "$root/badvalue.baseline"
uerr "compare unknown verdict" compare "$root/good.sum" "$root/badvalue.baseline"
uerr "judge unknown palette" judge "$root/good" $HDR --capture kvm --palette neon --out "$root/x.sum"
mkdir -p "$root/badpal/scenarios" && echo neon > "$root/badpal/palette"
uerr "judge unknown palette in RUNDIR/palette" judge "$root/badpal" $HDR --capture kvm --out "$root/x.sum"
uerr "expect unknown palette" expect "$root/e" --capture kvm --palette neon
uerr "judge am62p-r5f with --palette" judge "$root/r5good" $R5HDR --capture none --palette camera --out "$root/x.sum"
uerr "judge unknown match" judge "$root/good" $HDR --capture kvm --match closest --out "$root/x.sum"
mkdir -p "$root/badmatch/scenarios" && echo closest > "$root/badmatch/match"
uerr "judge unknown match in RUNDIR/match" judge "$root/badmatch" $HDR --capture kvm --out "$root/x.sum"
printf '0 24 96 blue bottom plane\n' > "$root/m.col"
uerr "judge --match nearest with a colours file" judge "$root/good" $HDR --capture kvm --match nearest --colours "$root/m.col" --out "$root/x.sum"
uerr "expect unknown match" expect "$root/e" --capture kvm --match closest
uerr "expect --match nearest with a colours file" expect "$root/e" --capture kvm --match nearest --colours "$root/m.col"
uerr "judge am62p-r5f with --match" judge "$root/r5good" $R5HDR --capture none --match nearest --out "$root/x.sum"
uerr "expect bad capture" expect "$root/e" --capture none
uerr "bundle bad soc" bundle "$root/good" --soc imx8mq --out "$root/bundle"
uerr "bundle option without value" bundle "$root/good" --soc

if [ $fail -eq 0 ]; then echo "board-regression.test.sh: all passed"; else echo "FAILED"; fi
exit $fail
