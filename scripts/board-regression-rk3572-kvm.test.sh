#!/bin/sh
# Self-test of board-regression.sh for the OK3572-C (RK3572) picture leg:
# judge --capture kvm on a synthetic run directory, and compare against a
# copy of the committed 2026-12-12 baseline, which was run with capture none.
# Run: sh scripts/board-regression-rk3572-kvm.test.sh
# Everything is synthetic (pictures drawn here); it tests the wrapper, never
# a board, and is not a hardware result. Files go under a mktemp directory
# inside $TMPDIR (or .). judge has no --soc option: the SoC only enters
# through --board ok3572-c (the baseline's BOARD) and bundle --soc rk3572.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/board-regression.sh
root=$(mktemp -d "${TMPDIR:-.}/board-regression-rk3572-kvm-test.XXXXXX") || exit 2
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

HDR="--board ok3572-c --commit 0123456789abcdef --date 2026-01-01 --source host"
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

BASELINE=$here/testdata/board-regression-baselines/ok3572-c-2026-12-12.baseline
[ -f "$BASELINE" ] || { echo "FAIL: baseline $BASELINE not found"; exit 2; }
cp "$BASELINE" "$root/ok3572-c.baseline"

# 1. Correct pictures: picture=PASS on every row, exit 0.
make_run "$root/good"
judge good "$root/good" --capture kvm --width $W --height $H
n=0
for r in A1 A2 A3 A4 A5 A6; do has good "ROW $r $ALLPASS" && n=$((n + 1)); done
if [ $jrc -eq 0 ] && [ $n -eq 6 ] && has good "BOARD ok3572-c" && has good "CAPTURE kvm"; then
	ok "rk3572 kvm: correct pictures, picture=PASS on A1-A6, exit 0"
else bad "rk3572 kvm correct run (exit $jrc, $n rows PASS)"; cat "$root/good.sum" "$root/good.err"; fi

# 1b. A wrong picture: picture=FAIL on that row only.
cp -R "$root/good" "$root/wrongpic"
cp "$root/recovered.ppm" "$root/wrongpic/pictures/A2-hold-start-3.png"
judge wrongpic "$root/wrongpic" --capture kvm --width $W --height $H
if [ $jrc -eq 1 ] && has wrongpic "ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL" &&
	has wrongpic "ROW A1 $ALLPASS"; then
	ok "rk3572 kvm: wrong picture gives picture=FAIL on A2 only, exit 1"
else bad "rk3572 kvm wrong picture (exit $jrc)"; cat "$root/wrongpic.sum"; fi

# 2. A missing pictures.log: picture=NOT-RUN.
cp -R "$root/good" "$root/nolog"
rm "$root/nolog/pictures/pictures.log"
judge nolog "$root/nolog" --capture kvm --width $W --height $H
n=0
for r in A1 A2 A3 A4 A5 A6; do
	has nolog "ROW $r log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN" && n=$((n + 1))
done
if [ $jrc -eq 3 ] && [ $n -eq 6 ]; then
	ok "rk3572 kvm: missing pictures.log gives picture=NOT-RUN, exit 3"
else bad "rk3572 kvm missing pictures.log (exit $jrc, $n rows)"; cat "$root/nolog.sum" "$root/nolog.err"; fi

# 3. compare against a copy of the committed capture-none baseline: the
#    picture leg changing from NOT-RUN is reported, exit 1, no crash.
sh "$tool" compare "$root/good.sum" "$root/ok3572-c.baseline" > "$root/cmp.out" 2> "$root/cmp.err"; rc=$?
n=0
for r in A1 A2 A3 A4 A5 A6; do
	grep -qx "CHANGED $r picture: baseline=NOT-RUN run=PASS" "$root/cmp.out" && n=$((n + 1))
done
if [ $rc -eq 1 ] && [ $n -eq 6 ] && [ ! -s "$root/cmp.err" ]; then
	ok "compare vs the capture-none baseline: picture NOT-RUN -> PASS reported on A1-A6, exit 1"
else bad "compare vs the baseline (exit $rc, $n rows)"; cat "$root/cmp.out" "$root/cmp.err"; fi
if grep -qx 'CHANGED CAPTURE: baseline=none run=kvm' "$root/cmp.out"; then
	ok "compare names the capture change"
else bad "compare capture change"; cat "$root/cmp.out"; fi
# The same baseline against a capture none run of the same board: no picture
# difference (the legs agree), only rows' own differences if any.
judge none "$root/good" --capture none
sh "$tool" compare "$root/none.sum" "$root/ok3572-c.baseline" > "$root/cmp2.out" 2>&1; rc=$?
if ! grep -q ' picture:' "$root/cmp2.out" && [ $rc -le 1 ]; then
	ok "compare: capture none run has no picture difference against the baseline"
else bad "compare capture none (exit $rc)"; cat "$root/cmp2.out"; fi

# bundle accepts --soc rk3572 on the kvm run.
mkdir "$root/bundle"
BOARD_RUN_BUNDLE_DATE=2026-01-01 BOARD_RUN_BUNDLE_UNAME=0.0-test \
	sh "$tool" bundle "$root/good" --soc rk3572 --out "$root/bundle" > /dev/null 2> "$root/bundle.err"; rc=$?
if [ $rc -eq 0 ] && [ -f "$root/bundle/scenarios-2026-01-01-regression-rk3572.txt" ]; then
	ok "bundle --soc rk3572 on the kvm run"
else bad "bundle rk3572 (exit $rc)"; cat "$root/bundle.err"; fi

if [ $fail -eq 0 ]; then echo "board-regression-rk3572-kvm.test.sh: all passed"; else echo "FAILED"; fi
exit $fail
