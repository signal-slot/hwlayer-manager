#!/bin/sh
# Self-test: board-regression.sh judge with the options of an RPi5 run
# (--board rpi5 --capture kvm, full-frame panel, rotation 0), compared with the
# recorded baseline scripts/testdata/board-regression-baselines/rpi5-2026-12-12.baseline
# (see the README.md there), and a page built
# from the result checked by check-board-regression-page.sh.
# Run: sh scripts/board-regression-rpi5-compare.test.sh
# Host only: pictures, logs and traces are drawn here under a mktemp directory.
# No ssh, no board, no KVM, no DRM/udev/seat access. Holds no board address,
# host name or serial; the run is the synthetic run of board-regression.test.sh
# and the "board" paths in it are the placeholder /board/out.

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/board-regression.sh
pagechk=$here/check-board-regression-page.sh
baseline=$here/testdata/board-regression-baselines/rpi5-2026-12-12.baseline
root=$(mktemp -d "${TMPDIR:-.}/board-regression-rpi5-test.XXXXXX") || exit 2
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

py "$root/draw.py" two-planes "$root/two-planes.ppm"
py "$root/draw.py" recovered "$root/recovered.ppm"
py "$root/draw.py" revoke "$root/revoke.ppm"
sfx=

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


if [ ! -f "$baseline" ]; then echo "FAIL: baseline $baseline missing"; exit 1; fi
HDR="--board rpi5 --commit 0123456789abcdef --date 2026-01-01 --source board"

make_run "$root/run"
sh "$tool" judge "$root/run" $HDR --capture kvm --width $W --height $H \
	--out "$root/run.sum" > "$root/judge.out" 2> "$root/judge.err"
rc=$?
if [ $rc -eq 0 ]; then ok "judge, RPi5 options (--board rpi5 --capture kvm): exit 0"
else bad "judge exit $rc"; cat "$root/judge.err" "$root/run.sum"; fi

# 1. Matching rows: unchanged against the committed baseline.
sh "$tool" compare "$root/run.sum" "$baseline" > "$root/cmp1.out"; rc=$?
if [ $rc -eq 0 ] && [ -z "$(grep '^CHANGED' "$root/cmp1.out")" ]; then
	ok "A1-A6 match rpi5-2026-12-12.baseline: compare exits 0, no CHANGED line"
else bad "compare with the committed baseline (exit $rc)"; cat "$root/cmp1.out"; fi

# 2. A changed row is a regression (CHANGED, exit 1), only for that row.
sed 's/^ROW A4 .*/ROW A4 log=PASS picture=FAIL trace=PASS row=FAIL/' "$root/run.sum" > "$root/reg.sum"
sh "$tool" compare "$root/reg.sum" "$baseline" > "$root/cmp2.out"; rc=$?
if [ $rc -eq 1 ] && grep -qx 'CHANGED A4 picture: baseline=PASS run=FAIL' "$root/cmp2.out" &&
	grep -qx 'CHANGED A4 row: baseline=PASS run=FAIL' "$root/cmp2.out" &&
	[ "$(grep -c '^CHANGED' "$root/cmp2.out")" -eq 2 ]; then
	ok "changed A4: reported as regression, A1-A3, A5, A6 unchanged"
else bad "changed row (exit $rc)"; cat "$root/cmp2.out"; fi

# 3. The page built from the run passes the page checker.
d=$root/docs
mkdir -p "$d/board-regression"
cp "$root/run.sum" "$d/board-regression/rpi5-2026-01-01.baseline"
page=$d/board-regression-rpi5-2026-01-01.md
{
	echo '# Board regression, RPi5 (host self-test page)'
	echo
	echo 'Tested commit: 0123456789abcdef. Kernel: 6.18.50.'
	echo 'These runs never count toward M1, M2 or M3.'
	echo
	echo '| Row | Log | Picture | Trace |'
	echo '|---|---|---|---|'
	for r in A1 A2 A3 A4 A5 A6; do
		l=$(grep "^ROW $r " "$root/run.sum")
		lg=${l#*log=}; lg=${lg%% *}
		pc=${l#*picture=}; pc=${pc%% *}
		tr=${l#*trace=}; tr=${tr%% *}
		echo "| $r | $lg observed 2026-01-01 | $pc observed 2026-01-01 | $tr observed 2026-01-01 |"
	done
} > "$page"
out=$(sh "$pagechk" "$page" 2>&1); rc=$?
if [ $rc -eq 0 ] && [ "$out" = ok ]; then ok "page from the run passes check-board-regression-page.sh"
else bad "page check (exit $rc): $out"; fi

[ $fail -eq 0 ] && echo "all ok"
exit $fail
