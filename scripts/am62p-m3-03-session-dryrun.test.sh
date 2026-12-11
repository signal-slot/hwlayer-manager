#!/bin/sh
# Host dry run of the whole M3-03 session tool chain on fixture data.
#
# README
# ------
# docs/m3-03-session-procedure.md section 8 chains host tools that were merged
# one by one. This test runs them in session order on fixtures, with no
# device, so that a mismatch between two tools shows up on the host and not
# at the board:
#   (a) the GO-bit fixture of scripts/am62p-gobit-sample.test.sh (its test 11
#       trace and commit file, read out of that file) -> am62p-gobit-stats.py
#   (b) the stats numbers -> am62p-m3-03-params.py --flags-only, without and
#       with a synthetic --latch-to-callback-us (the fine window must differ)
#   (c) the M3-03 host scenes built with those flags, compiled like
#       check-am62p-m3-03-params.sh does, and the default host reference of
#       check-am62p-m3-03-c.sh (without cc or cargo: the captured console of
#       am62p-r5f-run-m3-03.test.sh is used for both, and the step says so)
#   (d) am62p-r5f-run.sh against a fake sysfs whose trace0 grows with that
#       console (the approach of am62p-r5f-run-m3-03.test.sh), then restore
#   (e) am62p-trace-extract.py on the run log and on the raw trace0
#   (f) am62p-m3-03-console-compare.py, extracted console vs host reference
#   (g) per HOLD: am62p-scenes.py expect --hold, a synthetic PNG drawn to that
#       EXPECT, camera-check.py on it, then am62p-photo-manifest.py --scenes 9-12
#   (h) am62p-torizon-check.sh against a stand-in ssh (its own last line is
#       pasted), a throw-away report under $TMPDIR, check-m3-03-report.sh on it
#
# Every result is a host result on fixtures: nothing here is a board
# observation, and no picture is a photograph. Where two tools disagree on an
# interface the test does not change either one: it prints
# "KNOWN GAP <step>: <file>:<line>: <what>", works around it inside the test,
# and keeps going. A known gap does not fail the test; a broken step does.
# Scratch files (cargo target dir included, unless CARGO_TARGET_DIR is set
# outside the repository) go to one mktemp directory under $TMPDIR, removed on
# exit. The repository tree is compared before and after (git status), so the
# test fails if it leaves a file there. Nothing goes under docs/.
#
# Usage: sh scripts/am62p-m3-03-session-dryrun.test.sh
# Exit: 0 every step passed (known gaps listed), 1 a step failed, 2 setup error.

here=$(cd "$(dirname "$0")" && pwd) || exit 2
root=$(cd "$here/.." && pwd) || exit 2
T=$(mktemp -d "${TMPDIR:-/tmp}/am62p-m3-03-dryrun.XXXXXX") || exit 2
simpid=
trap '[ -n "$simpid" ] && kill "$simpid" 2>/dev/null; rm -rf "$T"' EXIT
trap 'exit 1' HUP INT TERM
t0=$(date +%s)

fails=0
gaps=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fails=$((fails + 1)); }
gap() { # step file pattern what: the line number is looked up, not hard-coded
	_n=$(grep -n -m 1 -F -- "$3" "$root/$2" 2>/dev/null | cut -d: -f1)
	echo "KNOWN GAP ($1): $2:${_n:-?}: $4"
	gaps=$((gaps + 1))
}
py() { python3 -I "$@"; }

# The repository tree before the run (tracked changes, untracked and ignored).
tree_state() { (cd "$root" && git status --porcelain --ignored --untracked-files=all 2>/dev/null) | sort; }
have_git=0
if (cd "$root" && git rev-parse --is-inside-work-tree >/dev/null 2>&1); then
	have_git=1
	tree_state > "$T/tree-before.txt"
fi

# ---------------------------------------------------------------- (a) stats
echo "== (a) GO-bit fixture -> am62p-gobit-stats.py"
gtest=$here/am62p-gobit-sample.test.sh
# The test-11 trace: the synth block that ends in > "$T/commits-trace.txt".
awk 'index($0, "synth \047GOSAMPLE") == 1 { blk = ""; on = 1 }
     on { blk = blk $0 "\n" }
     on && index($0, ">") {
         if (index($0, "> \"$T/commits-trace.txt\"")) { printf "%s", blk; exit }
         on = 0
     }' "$gtest" | grep -o "'GOSAMPLE [^']*'" | tr -d "'" > "$T/gobit-trace.txt"
awk 'index($0, "> \"$T/commits.txt\"") && index($0, "synth \047") == 1 {
         s = $0; sub(/^synth \047/, "", s); sub(/\047.*/, "", s); print s }' \
	"$gtest" > "$T/gobit-commits.txt"
if [ "$(grep -c '^GOSAMPLE [0-9]* 0x' "$T/gobit-trace.txt")" -ge 4 ] &&
	[ -s "$T/gobit-commits.txt" ]; then
	ok "(a) fixture trace and commit file read from am62p-gobit-sample.test.sh"
else
	bad "(a) the fixture of am62p-gobit-sample.test.sh (test 11) was not found"
fi
# Relative names, so that no scratch path is printed by the COMMITS line.
(cd "$T" && py "$here/am62p-gobit-stats.py" --commits gobit-commits.txt \
	--commit-time-unit ns --commit-clock-offset-ns 0 gobit-trace.txt) \
	> "$T/gobit-stats.txt" 2> "$T/gobit-stats.err" || bad "(a) am62p-gobit-stats.py failed"
sed 's/^/     | /' "$T/gobit-stats.txt"
# G: the upper bound on the longest set period (the stats README: "the bound
# is the figure to use"); L: the largest commit-to-latch upper bound.
G=$(sed -n 's/.*upper bound on the longest set period is \([0-9.]*\) us\..*/\1/p' "$T/gobit-stats.txt")
L=$(sed -n 's/^GOSAMPLE COMMITSUMMARY matched=[1-9][0-9]* .* max=\([0-9.]*\)us .*/\1/p' "$T/gobit-stats.txt")
if [ -n "$G" ] && [ -n "$L" ]; then
	ok "(a) go-set bound G=$G us, commit-to-latch bound L=$L us"
else
	bad "(a) G='$G' or L='$L' not found in the stats output"
fi
gap a scripts/am62p-gobit-stats.py "upper bound on the longest set period is" \
	"the go-set figure the params tool needs is only inside a prose BOUND sentence; there is no key=value line for it, so this test parses English text"
# The frame period T has no source in the chain.
FRAME_US=16667
gap a scripts/am62p-m3-03-params.py '"--frame-us"' \
	"--frame-us is required but no chain tool prints a frame period (gobit-stats has no such line, its fixture has no frame); this test uses the fixture value $FRAME_US us (60 Hz), not a measurement"
# Probe: the stats tool prints fractional microseconds, the params tool takes
# whole numbers only.
printf '%s\n' 'GOSAMPLE 1000000000 0x00000001' 'GOSAMPLE 1000000500 0x00000021' \
	'GOSAMPLE 1000001000 0x00000001' > "$T/frac.txt"
fracG=$(py "$here/am62p-gobit-stats.py" "$T/frac.txt" |
	sed -n 's/.*upper bound on the longest set period is \([0-9.]*\) us\..*/\1/p')
rc=0
py "$here/am62p-m3-03-params.py" --frame-us "$FRAME_US" --go-set-max-us "${fracG:-1.5}" \
	--commit-to-latch-us 3000 --flags-only > /dev/null 2> "$T/frac.err" || rc=$?
case $fracG in
*.*)
	if [ "$rc" -eq 2 ]; then
		gap a scripts/am62p-gobit-stats.py 'def us(v):' \
			"stats prints fractional us (G=$fracG on a 500 ns trace) and am62p-m3-03-params.py (type=int, line $(grep -n -m 1 '"--go-set-max-us", type=int' "$here/am62p-m3-03-params.py" | cut -d: -f1)) rejects it with exit 2; the caller must round up by hand"
	else
		ok "(a) a fractional G ($fracG) is accepted by the params tool"
	fi ;;
*) ok "(a) the stats tool printed a whole-number G on a 500 ns trace ($fracG)" ;;
esac
ceil_us() { # whole microseconds, rounded up
	case $1 in
	*.*) _i=${1%%.*}; _f=$(printf '%s' "${1#*.}" | tr -d 0); [ -n "$_f" ] && _i=$((_i + 1)); echo "${_i:-0}" ;;
	*) echo "$1" ;;
	esac
}
Gi=$(ceil_us "${G:-0}")
Li=$(ceil_us "${L:-0}")

# --------------------------------------------------------------- (b) params
echo "== (b) am62p-m3-03-params.py --flags-only"
rc=0
line=$(py "$here/am62p-m3-03-params.py" --frame-us "$FRAME_US" --go-set-max-us "$Gi" \
	--commit-to-latch-us "$Li" --flags-only 2> "$T/params.err") || rc=$?
echo "     | $line"
[ "$rc" -eq 0 ] && ok "(b) params tool accepts T=$FRAME_US G=$Gi L=$Li" ||
	{ bad "(b) params tool exit $rc: $(cat "$T/params.err")"; }
# The line is a west argument: -DEXTRA_CFLAGS='-DM3_...=...u ...'.
flags=$(printf '%s\n' "$line" | sed -n "s/^-DEXTRA_CFLAGS='\(.*\)'\$/\1/p")
nflags=0
badflag=
for f in $flags; do
	nflags=$((nflags + 1))
	printf '%s\n' "$f" | grep -Eq '^-DM3_[A-Z0-9_]+=[0-9]+u$' || badflag="$badflag $f"
done
if [ "$nflags" -eq 17 ] && [ -z "$badflag" ]; then
	ok "(b) 17 -DM3_NAME=Nu flags unwrapped from the EXTRA_CFLAGS line"
else
	bad "(b) unwrapped $nflags flags, malformed:$badflag"
fi
gap b scripts/check-am62p-m3-03-params.sh "sets='default|" \
	"the params tool prints one shell-quoted -DEXTRA_CFLAGS='...' argument for west; check-am62p-m3-03-params.sh takes no flags (fixed matrix) and the host build needs bare -D flags, so this test unwraps the quotes itself"
# The D path, as a board session passes it: --latch-to-callback-us D (latch to
# the firmware vsync callback). D is a synthetic fixture value here, not a
# measurement. The fine window must differ from the placeholder run above.
D_SYN=800
rc=0
dline=$(py "$here/am62p-m3-03-params.py" --frame-us "$FRAME_US" --go-set-max-us "$Gi" \
	--commit-to-latch-us "$Li" --latch-to-callback-us "$D_SYN" --flags-only 2> "$T/params-d.err") || rc=$?
if [ "$rc" -ne 0 ]; then
	bad "(b) params tool with --latch-to-callback-us $D_SYN: exit $rc: $(cat "$T/params-d.err")"
else
	dflags=$(printf '%s\n' "$dline" | sed -n "s/^-DEXTRA_CFLAGS='\(.*\)'\$/\1/p")
	flag_of() { printf '%s\n' "$2" | tr ' ' '\n' | sed -n "s/^-D$1=\([0-9]*\)u\$/\1/p"; }
	w0=$(flag_of M3_SWEEP_FINE_WINDOW_US "$flags")
	w1=$(flag_of M3_SWEEP_FINE_WINDOW_US "$dflags")
	s0=$(flag_of M3_SWEEP_FINE_STEP_US "$flags")
	s1=$(flag_of M3_SWEEP_FINE_STEP_US "$dflags")
	if [ -n "$w0" ] && [ -n "$w1" ] && [ "$w0" != "$w1" ] && [ "$w1" -gt "$w0" ]; then
		ok "(b) with D=$D_SYN us the fine window is $w1 us (step $s1 us), not the placeholder $w0 us (step $s0 us)"
	else
		bad "(b) fine window with D=$D_SYN is '$w1', placeholder '$w0': expected a different (larger) window"
	fi
	# Only the two fine-sweep parameters may change.
	if [ "$(printf '%s\n' "$flags" | tr ' ' '\n' | grep -v 'M3_SWEEP_FINE_' | sort)" = \
		"$(printf '%s\n' "$dflags" | tr ' ' '\n' | grep -v 'M3_SWEEP_FINE_' | sort)" ]; then
		ok "(b) the D path changes only M3_SWEEP_FINE_STEP_US and M3_SWEEP_FINE_WINDOW_US"
	else
		bad "(b) the D path changed a parameter other than the fine step and window"
	fi
fi
burst_n=$(printf '%s\n' "$flags" | tr ' ' '\n' | sed -n 's/^-DM3_BURST_N=\([0-9]*\)u$/\1/p')

# -------------------------------------------------------- (c) host consoles
echo "== (c) host scenes with those flags, and the default host reference"
fixture_console() { # the captured host console of am62p-r5f-run-m3-03.test.sh
	awk '/^cat > "\$T\/console.txt" <<.CONSOLE.$/ { on = 1; next }
	     on && /^CONSOLE$/ { exit }
	     on { print }' "$here/am62p-r5f-run-m3-03.test.sh"
}
cc=${CC:-cc}
built=0
if command -v "$cc" >/dev/null 2>&1 && command -v cargo >/dev/null 2>&1; then
	# cargo writes to <repo>/target unless told otherwise.
	case ${CARGO_TARGET_DIR:-} in
	"" | "$root" | "$root"/*) CARGO_TARGET_DIR=$T/cargo-target ;;
	esac
	export CARGO_TARGET_DIR
	if sh "$here/check-am62p-m3-03-c.sh" "$T/ref" > "$T/host-ref.txt" 2>&1; then
		ok "(c) host reference: check-am62p-m3-03-c.sh RESULT PASS"
	else
		bad "(c) check-am62p-m3-03-c.sh failed: $(tail -n 3 "$T/host-ref.txt")"
	fi
	lib=$(grep '"reason":"compiler-artifact"' "$T/ref/cargo.json" 2>/dev/null |
		grep -o '"[^"]*libcomposition_engine\.a"' | tail -n 1 | tr -d '"')
	app=$root/tests/board/am62p_r5f_m3_03
	base=$root/tests/board/am62p_r5f
	tp=$root/backends/twoplane
	# The compile line of check-am62p-m3-03-params.sh, with the params flags.
	# shellcheck disable=SC2086
	if [ -n "$lib" ] && [ -f "$lib" ] &&
		"$cc" -std=c11 -Wall -Wextra -Werror -pedantic $flags \
			-I"$root/crates/composition-ffi/include" -I"$tp" -I"$base/src" -I"$base/host" \
			-I"$app/src" \
			"$app/host/m3_03_host.c" "$app/src/m3_03_scenes.c" "$base/src/scenes.c" \
			"$tp/ce_twoplane.c" "$lib" -lpthread -ldl -lm -o "$T/m3_03_params.bin" \
			> "$T/params.cc.txt" 2>&1; then
		ok "(c) scenes 9-12 compile with the params flags"
		rc=0
		"$T/m3_03_params.bin" > "$T/host-console.txt" 2>&1 || rc=$?
		if [ "$rc" -eq 0 ] && grep -q '^RESULT PASS' "$T/host-console.txt" &&
			! grep -q FAIL "$T/host-console.txt"; then
			ok "(c) host run with the params flags: RESULT PASS"
			built=1
		else
			bad "(c) host run with the params flags: rc=$rc, $(grep -m 1 'FAIL\|^RESULT' "$T/host-console.txt")"
		fi
	else
		bad "(c) scenes do not compile with the params flags: $(head -n 5 "$T/params.cc.txt")"
	fi
	# The flags must reach the binary: STOP_FRAMES shows in 9a's stop line.
	sf=$(printf '%s\n' "$flags" | tr ' ' '\n' | sed -n 's/^-DM3_STOP_FRAMES=\([0-9]*\)u$/\1/p')
	if [ "$built" -eq 1 ] && grep -q "^SCENE 9 producer-stop-a: stopped for $sf vsyncs" "$T/host-console.txt"; then
		ok "(c) M3_STOP_FRAMES=$sf is visible in the console"
	elif [ "$built" -eq 1 ]; then
		bad "(c) the console does not show M3_STOP_FRAMES=$sf"
	fi
else
	echo "     skipped: no $cc or no cargo; the captured console of am62p-r5f-run-m3-03.test.sh stands in for both consoles (default flags, not the params flags)"
	fixture_console > "$T/host-console.txt"
	cp "$T/host-console.txt" "$T/host-ref.txt"
	if grep -q '^RESULT PASS' "$T/host-console.txt"; then
		ok "(c) fixture console read"
	else
		bad "(c) no fixture console"
	fi
fi
# Does the console fit the trace buffer of the M3-03 prj.conf?
conf=$root/tests/board/am62p_r5f_m3_03/prj.conf
bufsz=$(sed -n 's/^CONFIG_RAM_CONSOLE_BUFFER_SIZE=\([0-9]*\).*/\1/p' "$conf")
csz=$(wc -c < "$T/host-console.txt" | tr -d ' ')
if [ -n "$bufsz" ] && [ "$csz" -le "$bufsz" ]; then
	ok "(c) console $csz bytes fits CONFIG_RAM_CONSOLE_BUFFER_SIZE=$bufsz"
else
	bad "(c) console $csz bytes, buffer '${bufsz:-unknown}'"
fi
szout=$(sh "$here/check-am62p-trace-size.sh" -c "$T/host-console.txt" \
	-s "$root/tests/board/am62p_r5f_m3_03" 2>&1)
case $szout in
*"TRACE-SIZE PASS"*) ok "(c) check-am62p-trace-size.sh on the M3-03 app: $szout" ;;
*"SKIP"*)
	gap c scripts/check-am62p-trace-size.sh "trace.*(size|len)" \
		"on tests/board/am62p_r5f_m3_03 it prints '$szout': its search does not match CONFIG_RAM_CONSOLE_BUFFER_SIZE (tests/board/am62p_r5f_m3_03/prj.conf:$(grep -n -m 1 RAM_CONSOLE_BUFFER_SIZE "$conf" | cut -d: -f1)), so the params console's size is checked here by hand" ;;
*) bad "(c) check-am62p-trace-size.sh: $szout" ;;
esac

# ------------------------------------------------------------- (d) r5f-run
echo "== (d) am62p-r5f-run.sh against a fake sysfs"
ROOT=$T/root
RP=$ROOT/sys/class/remoteproc/remoteproc1
PARAM=$ROOT/sys/module/firmware_class/parameters/path
DRV=$ROOT/sys/bus/platform/drivers/display-drv
TR=$ROOT/sys/kernel/debug/remoteproc/remoteproc1/trace0
SD=$T/state
mkdir -p "$RP" "$ROOT/sys/module/firmware_class/parameters" "$DRV" \
	"$ROOT/sys/kernel/debug/remoteproc/remoteproc1" "$T/fw" "$T/bin" "$T/units"
img=$T/fw/m3_03.elf
: > "$img"
printf 'mcu-r5f0\n' > "$RP/name"
printf 'offline\n' > "$RP/state"
printf 'orig-fw\n' > "$RP/firmware"
printf '/lib/firmware\n' > "$PARAM"
printf 'active\n' > "$T/units/weston"
: > "$TR"
: > "$DRV/display-dev"
: > "$DRV/unbind"
: > "$DRV/bind"
printf 'dmesg 1\n' > "$T/dmesg.txt"
printf '#!/bin/sh\ncat "%s/dmesg.txt"\n' "$T" > "$T/bin/dmesg"
cat > "$T/bin/systemctl" <<SYS
#!/bin/sh
f=$T/units/\$2
case \$1 in
is-active) [ -f "\$f" ] && cat "\$f" || echo inactive ;;
stop) echo inactive > "\$f" ;;
start) echo active > "\$f" ;;
esac
SYS
chmod +x "$T/bin/dmesg" "$T/bin/systemctl"
cp "$T/host-console.txt" "$T/trace-src.txt"
echo "POST-RESULT line after the result" >> "$T/trace-src.txt"
ntotal=$(wc -l < "$T/trace-src.txt" | tr -d ' ')
# The fake kernel: "start" -> running; trace0 grows CHUNK lines every third
# pass; writes to bind/unbind add or remove the device entry.
CHUNK=16
sim() {
	k=0
	while :; do
		for _f in "$DRV/unbind" "$DRV/bind"; do
			_l=$(head -n 1 "$_f" 2>/dev/null | tr -d ' \t\r')
			[ -n "$_l" ] || continue
			: > "$_f"
			case $_f in
			*unbind) rm -f "$DRV/$_l" ;;
			*) : > "$DRV/$_l" ;;
			esac
		done
		if [ "$(cat "$RP/state" 2>/dev/null)" = start ]; then
			echo "fw=$(cat "$RP/firmware") path=$(cat "$PARAM")" > "$T/seen"
			echo running > "$RP/state"
			echo 0 > "$T/pos"
		fi
		k=$((k + 1))
		if [ $((k % 3)) -eq 0 ]; then
			p=$(cat "$T/pos" 2>/dev/null)
			if [ -n "$p" ] && [ "$p" -lt "$ntotal" ]; then
				sed -n "$((p + 1)),$((p + CHUNK))p" "$T/trace-src.txt" >> "$TR"
				echo $((p + CHUNK)) > "$T/pos"
			fi
		fi
		sleep 0.02
	done
}
sim &
simpid=$!
printf '# one unit, one unbind\nstop weston\nunbind display-drv display-dev\n' > "$T/stop.list"
rc=0
ROOT=$ROOT RPROC_FW_ROOT=$T AM62P_STATE_DIR=$SD RPROC_POLL=0.05 \
	RPROC_POLLS_PER_SEC=20 AM62P_TRACE_POLL=0.05 AM62P_TRACE_POLLS=400 \
	SYSTEMCTL=$T/bin/systemctl DMESG=$T/bin/dmesg \
	sh "$here/am62p-r5f-run.sh" --timeout 1 --run-secs 120 --interval 1 \
	"$img" 1 "$T/stop.list" > "$T/run.out" 2>&1 || rc=$?
[ "$rc" -eq 0 ] && ok "(d) am62p-r5f-run.sh exit 0" || bad "(d) am62p-r5f-run.sh exit $rc: $(tail -n 3 "$T/run.out")"
grep -q 'result: RESULT line seen' "$T/run.out" && ok "(d) capture stopped at the RESULT line" ||
	bad "(d) no 'RESULT line seen' in the run output"
grep -q "fw=m3_03.elf path=$T/fw" "$T/seen" 2>/dev/null && ok "(d) firmware name and path set at start" ||
	bad "(d) the fake core was not started with the image"
# The console up to and including RESULT; the run keeps the whole poll that
# held RESULT, so the log may run on a little, but only with console lines.
nres=$(grep -n -m 1 '^RESULT' "$T/trace-src.txt" | cut -d: -f1)
head -n "${nres:-0}" "$T/trace-src.txt" > "$T/upto-result.txt"
nlog=$(wc -l < "$SD/log" 2>/dev/null | tr -d ' ')
if [ -n "$nres" ] && head -n "$nres" "$SD/log" | cmp -s - "$T/upto-result.txt" &&
	head -n "${nlog:-0}" "$T/trace-src.txt" | cmp -s - "$SD/log"; then
	ok "(d) the run log is the console through RESULT (plus $((nlog - nres)) line(s) of the same poll)"
else
	bad "(d) the run log is not the console through RESULT"
fi
cp "$SD/log" "$T/run.log" 2>/dev/null
rc=0
ROOT=$ROOT RPROC_FW_ROOT=$T SYSTEMCTL=$T/bin/systemctl DMESG=$T/bin/dmesg \
	sh "$here/am62p-r5f-run.sh" restore "$SD/state" > "$T/restore.out" 2>&1 || rc=$?
if [ "$rc" -eq 0 ] && [ -e "$DRV/display-dev" ] && [ "$(cat "$T/units/weston")" = active ]; then
	ok "(d) restore: device bound and unit active again"
else
	bad "(d) restore exit $rc: $(tail -n 3 "$T/restore.out")"
fi
kill "$simpid" 2>/dev/null
wait "$simpid" 2>/dev/null
simpid=

# ------------------------------------------------------- (e) trace-extract
echo "== (e) am62p-trace-extract.py"
rc=0
py "$here/am62p-trace-extract.py" "$T/run.log" > "$T/board-console.txt" 2> "$T/extract.err" || rc=$?
if [ "$rc" -eq 0 ] && cmp -s "$T/board-console.txt" "$T/upto-result.txt"; then
	ok "(e) the run log extracts to the console through RESULT (exit 0)"
else
	bad "(e) extract of the run log: exit $rc, $(head -n 2 "$T/extract.err")"
fi
rc=0
py "$here/am62p-trace-extract.py" "$TR" > "$T/raw-console.txt" 2> "$T/extract-raw.err" || rc=$?
if [ "$rc" -eq 0 ] && cmp -s "$T/raw-console.txt" "$T/upto-result.txt" &&
	grep -q 'after the first RESULT dropped' "$T/extract-raw.err"; then
	ok "(e) the raw trace0 extracts to the same console, the late line dropped with a warning"
else
	bad "(e) extract of the raw trace0: exit $rc, $(head -n 2 "$T/extract-raw.err")"
fi

# ----------------------------------------------------- (f) console-compare
echo "== (f) am62p-m3-03-console-compare.py"
rc=0
py "$here/am62p-m3-03-console-compare.py" "$T/board-console.txt" "$T/host-ref.txt" \
	> "$T/compare.txt" 2>&1 || rc=$?
sed 's/^/     | /' "$T/compare.txt" | cut -c 1-160
if [ "$rc" -eq 0 ] && tail -n 1 "$T/compare.txt" | grep -q '^COMPARE PASS'; then
	if [ "$built" -eq 1 ]; then
		ok "(f) COMPARE PASS (params-built console vs default host reference)"
	else
		ok "(f) COMPARE PASS (fixture console against itself; no params build)"
	fi
else
	bad "(f) console-compare exit $rc"
fi
grep -q '^HOLD .*: MISSING' "$T/compare.txt" && bad "(f) a HOLD is MISSING in the compare"

# ---------------------------------------------- (g) EXPECT, camera, manifest
echo "== (g) am62p-scenes.py expect --hold, camera-check.py, am62p-photo-manifest.py"
mkdir -p "$T/photos" "$T/verdicts" "$T/expect"
# render.py R G B SIDE W H OUT.png: the firmware's integer rectangle geometry,
# upside down (expect's default rotation is 180), stdlib PNG.
cat > "$T/render.py" <<'P'
import struct, sys, zlib
r, g, b = int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3])
side, w, h, out = sys.argv[4], int(sys.argv[5]), int(sys.argv[6]), sys.argv[7]
rw, rh, ry = w // 3, h // 2, h // 4
rx = w // 12 if side == "left" else w - w // 12 - rw
red, app = bytes((250, 5, 5)), bytes((r, g, b))
rows = []
for y in range(h):
    row = b"".join(red if side == "full" or (rx <= x < rx + rw and ry <= y < ry + rh)
                   else app for x in range(w))
    rows.append(row)
# Turned by 180 degrees: rows in reverse order, pixels of a row in reverse.
rows =[b"".join(reversed([row[i:i + 3] for i in range(0, len(row), 3)])) for row in reversed(rows)]
def chunk(t, d):
    return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
raw = b"".join(b"\0" + row for row in rows)
with open(out, "wb") as f:
    f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))
P
rgb() {
	case $1 in
	blue) echo "0 0 248" ;; green) echo "0 252 0" ;; yellow) echo "252 250 0" ;;
	magenta) echo "250 0 250" ;; white) echo "250 250 250" ;; *) echo "" ;;
	esac
}
W=240
H=150
grep '^HOLD ' "$T/board-console.txt" > "$T/holds.txt"
nholds=$(wc -l < "$T/holds.txt" | tr -d ' ')
[ "$nholds" -ge 9 ] && ok "(g) $nholds HOLD lines in the extracted console" || bad "(g) only $nholds HOLD lines"
gfail=0
while IFS= read -r hl; do
	n=$(printf '%s\n' "$hl" | sed 's/^HOLD \([0-9]*\) .*/\1/')
	name=$(printf '%s\n' "$hl" | sed 's/^HOLD [0-9]* \([a-z0-9-]*\):.*/\1/')
	colour=$(printf '%s\n' "$hl" | sed 's/.*expect app \([a-z]*\),.*/\1/')
	side=$(printf '%s\n' "$hl" | sed 's/.*safety rect \([a-z]*\).*/\1/')
	stem=scene$n-$name
	if ! py "$here/am62p-scenes.py" expect --hold "$hl" --width $W --height $H \
		> "$T/expect/$stem.json" 2> "$T/expect/$stem.err"; then
		bad "(g) expect --hold refused: $hl ($(cat "$T/expect/$stem.err"))"
		gfail=1
		continue
	fi
	c=$(rgb "$colour")
	[ -n "$c" ] || { bad "(g) no picture colour for '$colour'"; gfail=1; continue; }
	# shellcheck disable=SC2086
	py "$T/render.py" $c "$side" $W $H "$T/photos/$stem.png" || { bad "(g) render $stem"; gfail=1; continue; }
	py "$here/camera-check.py" "$T/photos/$stem.png" "$T/expect/$stem.json" \
		> "$T/verdicts/$stem.txt" 2>&1
	grep -q 'VERDICT: PASS' "$T/verdicts/$stem.txt" ||
		{ bad "(g) camera-check on $stem: $(grep VERDICT "$T/verdicts/$stem.txt")"; gfail=1; }
done < "$T/holds.txt"
[ "$gfail" -eq 0 ] && ok "(g) every HOLD: EXPECT made, synthetic picture judged PASS by camera-check.py"
rc=0
py "$here/am62p-photo-manifest.py" --photos "$T/photos" --verdicts "$T/verdicts" \
	--link-prefix photos --scenes 9-12 --require-pass > "$T/manifest.md" 2> "$T/manifest.err" || rc=$?
mlines=$(grep -c '^- Scene [0-9]* (hold [a-z0-9-]*): camera-check PASS - \[scene' "$T/manifest.md")
if [ "$rc" -eq 0 ] && [ "$mlines" -eq "$nholds" ]; then
	ok "(g) photo manifest: $mlines HOLD lines, one per console HOLD"
else
	bad "(g) photo manifest exit $rc, $mlines lines for $nholds HOLDs: $(head -n 2 "$T/manifest.err")"
fi
# The manifest names must be the console's HOLD names.
sed -n 's/^- Scene \([0-9]*\) (hold \([a-z0-9-]*\)).*/\1 \2/p' "$T/manifest.md" | sort > "$T/m-names.txt"
sed 's/^HOLD \([0-9]*\) \([a-z0-9-]*\):.*/\1 \2/' "$T/holds.txt" | sort > "$T/c-names.txt"
cmp -s "$T/m-names.txt" "$T/c-names.txt" && ok "(g) manifest HOLD names equal the console's" ||
	bad "(g) manifest HOLD names differ from the console's"

# ------------------------------------------------- (h) torizon and report
echo "== (h) am62p-torizon-check.sh format and check-m3-03-report.sh"
cat > "$T/bin/fake-ssh" <<'SH'
#!/bin/sh
cat <<'A'
DATE 2026-01-01T00:00:00Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7
OS_PRETTY_NAME Torizon OS 7
OS_VARIANT
KERNEL 6.6.0-test
UPTIME 10:00:00 up 1 min, 0 users
BOOT_ID bbbb-2222
PROC_UPTIME 42.50
SYSTEMD running
REMOTEPROC remoteproc0 name r5f state offline firmware am62-mcu-r5f0_0-fw
END
A
SH
chmod +x "$T/bin/fake-ssh"
rc=0
SSH=$T/bin/fake-ssh sh "$here/am62p-torizon-check.sh" board > "$T/torizon.txt" 2>&1 || rc=$?
tline=$(tail -n 1 "$T/torizon.txt")
if [ "$rc" -eq 0 ] && [ "$tline" = "TORIZON UP" ]; then
	ok "(h) am62p-torizon-check.sh (stand-in ssh) ends with '$tline', exit 0"
else
	bad "(h) torizon check exit $rc, last line '$tline'"
fi

day=$(date +%Y-%m-%d)
mkdir -p "$T/report"
rep=$T/report/m3-03-am62p-report-$day.md
secs=$(( $(date +%s) - t0 ))
{
	echo "# M3-03 board report $day (dry run on fixtures, throw-away)"
	echo
	echo "Everything below is a host dry run of scripts/am62p-m3-03-session-dryrun.test.sh, not a board result."
	echo "read from source: the scenes are those of tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c."
	echo "inferred: the M3_* values are the params tool's starting points."
	echo
	echo "## Timing"
	echo
	echo "observed $day (fixture trace of am62p-gobit-sample.test.sh, not a board): GO bit set, upper bound $Gi us."
	echo "observed $day (same fixture): commit-to-latch upper bound $Li us."
	echo "inferred: frame period $FRAME_US us is a fixture value."
	echo
	echo "## Parameters (inferred)"
	echo
	printf '%s\n' "$flags" | tr ' ' '\n' | sed 's/^-D//; s/u$//; s/^/- /'
	echo
	echo "## Build"
	echo
	echo "__aeabi_memclr4: not measured: dry run, no zephyr.map was built."
	echo
	echo "## Run"
	echo
	echo "observed $day: run through scripts/am62p-r5f-run.sh against a fake sysfs."
	echo "host time per run: $secs s (whole dry run)."
	echo
	grep -E '^(SCENE (9|10|11|12)[ :]|RESULT )' "$T/board-console.txt"
	echo
	cat "$T/manifest.md"
	echo
	echo "## Restore"
	echo
	echo "$tline"
} > "$rep"
rc=0
sh "$here/check-m3-03-report.sh" "$rep" > "$T/report-check.txt" 2>&1 || rc=$?
sed 's/^/     | /' "$T/report-check.txt"
if [ "$rc" -eq 0 ] && tail -n 1 "$T/report-check.txt" | grep -q '^REPORT PASS'; then
	ok "(h) check-m3-03-report.sh: REPORT PASS"
else
	bad "(h) check-m3-03-report.sh exit $rc"
fi
[ -n "$burst_n" ] && grep -q "M3_BURST_N=$burst_n\$" "$rep" && ok "(h) M3_BURST_N=$burst_n from the params line is in the report" ||
	bad "(h) M3_BURST_N not carried into the report"
if grep -qF "$T" "$rep" || { [ -n "${HOME:-}" ] && grep -qF "$HOME" "$rep"; }; then
	bad "(h) the report holds a host path"
else
	ok "(h) no scratch or home path in the report"
fi
# Probe: does the report check notice a missing photo line?
sed '/^- Scene [0-9]* (hold /d' "$rep" > "$T/report/nophoto.tmp"
mkdir -p "$T/report/nophoto"
mv "$T/report/nophoto.tmp" "$T/report/nophoto/m3-03-am62p-report-$day.md"
if sh "$here/check-m3-03-report.sh" "$T/report/nophoto/m3-03-am62p-report-$day.md" >/dev/null 2>&1; then
	gap h scripts/check-m3-03-report.sh 'g "^SCENE $n( |:)"' \
		"a report with no photo line at all still passes: there is no check for the 'Scene N (hold NAME)' lines of am62p-photo-manifest.py, whose README (scripts/am62p-photo-manifest-README.md:$(grep -n -m 1 'report check' "$here/am62p-photo-manifest-README.md" | cut -d: -f1)) leaves HOLD completeness to the report check"
else
	ok "(h) the report check fails a report without photo lines"
fi

# --------------------------------------------------------- tree unchanged
if [ "$have_git" -eq 1 ]; then
	tree_state > "$T/tree-after.txt"
	if cmp -s "$T/tree-before.txt" "$T/tree-after.txt"; then
		ok "no file created or changed in the repository tree"
	else
		bad "the repository tree changed: $(diff "$T/tree-before.txt" "$T/tree-after.txt" | grep '^[<>]' | head -n 5 | tr '\n' ' ')"
	fi
else
	echo "     (not a git work tree: the repository-tree check was not run)"
fi

echo "known gaps: $gaps (listed as KNOWN GAP above; host dry run, not a board result)"
if [ "$fails" -eq 0 ]; then
	echo "DRYRUN PASS"
	exit 0
fi
echo "DRYRUN FAIL ($fails step check(s) failed)"
exit 1
