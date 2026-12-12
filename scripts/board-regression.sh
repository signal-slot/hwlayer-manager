#!/bin/sh
# board-regression.sh - one Linux DRM board regression run, judged per row
# A1-A6 by picture, log and trace, with a diff against a committed baseline.
# It only calls existing tools and changes none of them. See
# scripts/board-regression-README.md.
#
# usage:
#   board-regression.sh judge RUNDIR --board NAME --commit SHA --date YYYY-MM-DD
#       --source board|host --capture kvm|camera|none [--corners x,y,x,y,x,y,x,y]
#       [--width W] [--height H] [--scenarios DIR] [--pictures DIR]
#       [--expect DIR] [--colours FILE] [--evidence DIR] --out SUMMARY
#   board-regression.sh compare SUMMARY BASELINE
#   board-regression.sh expect DIR --capture kvm|camera [--corners ...]
#       [--width W] [--height H] [--colours FILE]
#   board-regression.sh bundle RUNDIR --soc rk3588|rk3572|bcm2711|bcm2712|imx95|stm32mp257|imx8mp --out DIR
#       [--name NAME] [--hostname NAME]...
#   board-regression.sh results RUNDIR
#
# RUNDIR layout (each part can be moved with an option):
#   RUNDIR/scenarios/  the board-scenarios.sh --out tree (ROW/result.txt,
#                      ROW/*.log, ROW/*.trace with --trace)
#   RUNDIR/pictures/   pictures.log ('ROW PHASE UTC-TIME FILE VERDICT') and
#                      the pictures it names (looked up by base name here)
#   RUNDIR/kernel      optional: the board's kernel version (bundle header)
#   RUNDIR/colours     optional: measured panel colours for camera judging
#   RUNDIR/expect/     optional camera-check EXPECT JSONs; missing ones are
#                      written by scenario-expect.py for the capture path
#
# Exit status:
#   judge:   0 every row PASS, 1 a row FAIL, 3 no FAIL but a row BLOCKED or
#            NOT-RUN, 2 usage or input error
#   compare: 0 same, 1 different (one CHANGED line per row/leg), 2 usage or
#            malformed file
#   expect:  0 ok, 2 usage or scenario-expect.py error
#   bundle:  the exit status of board-run-bundle.sh
#
# No address, host name, serial number or UART path is known here: the
# lease and the environment give them to the commands that fetch the run.

here=$(cd "$(dirname "$0")" && pwd) || exit 2
ROWS="A1 A2 A3 A4 A5 A6"
LEGS="log picture trace row"
HEADER="# board-regression summary v1"

usage() {
	sed -n '7,20s/^# \{0,1\}//p' "$0" >&2
	exit 2
}
die() { echo "board-regression: $*" >&2; exit 2; }
py() { python3 -I "$@"; }

row_name() {
	case $1 in
	A1) echo startup ;; A2) echo steady-state ;; A3) echo stop-restart ;;
	A4) echo lease-loss ;; A5) echo modeset ;; A6) echo display-recovery ;;
	esac
}

# row_runs ROW: the harness runs board-scenarios.sh makes for ROW; each
# writes RUN.log and, with --trace, RUN.trace in OUT/ROW/.
row_runs() {
	case $1 in
	A1) echo "master kernel-lease" ;;
	A2) echo rotate ;;
	A3) echo "TERM restart-after-TERM KILL restart-after-KILL" ;;
	A4) echo revoke ;;
	A5) echo modeset ;;
	A6) echo recovery ;;
	esac
}

# run_kinds ROW RUN: the X-03 event kinds RUN's trace must show. Every
# commit follows a validate (docs/trace-format.md §2, §7) and every run
# commits and latches (board-scenarios.sh --trace comparisons); rotate also
# releases (released == releases > 0). A SIGKILLed run may lose what it had
# not written yet, so KILL is only checked for its shape.
run_kinds() {
	case $1:$2 in
	A2:rotate) echo validate,commit,latched,released ;;
	A3:KILL) echo "" ;;
	*) echo validate,commit,latched ;;
	esac
}

# Verdict of one leg: lv (PASS FAIL BLOCKED NOT-RUN) and lw (reason).
lv=
lw=
set_leg() { lv=$1; lw=$2; }

# combine V...: FAIL over BLOCKED over NOT-RUN over PASS.
combine() {
	c=PASS
	for v in "$@"; do
		case $v:$c in
		FAIL:*) c=FAIL ;;
		BLOCKED:PASS | BLOCKED:NOT-RUN) c=BLOCKED ;;
		NOT-RUN:PASS) c=NOT-RUN ;;
		esac
	done
	echo "$c"
}

# ---------------------------------------------------------------- expect

# expect_args ROW PHASE K: scenario-expect.py arguments for the K-th
# picture of PHASE in ROW, or nothing for a phase with no drawing of its own.
expect_args() {
	case $1:$2 in
	A1:hold-start | A3:hold-start | A3:restart-start) echo "--scenario two-planes" ;;
	A2:hold-start) echo "--scenario rotate" ;;
	A4:hold-start) echo "--scenario revoke" ;;
	# Both modes show the two-planes drawing; a KVM scales both to the
	# full frame, so the colours are judged, not a change.
	A5:hold-start) echo "--scenario modeset --modeset-compare drawing" ;;
	A6:hold-start)
		case $3 in
		1) echo "--scenario recovery --phase before" ;;
		2) echo "--scenario recovery --phase after" ;;
		esac ;;
	esac
}

# The pictures of these phases are judged; the others have no drawing.
judged_phase() {
	case $1 in hold-start | restart-start) return 0 ;; esac
	return 1
}

# write_expect DIR CAPTURE CORNERS W H: the default EXPECT set.
write_expect() {
	wd=$1 wcap=$2 wcor=$3 ww=$4 wh=$5
	case $wcap in
	kvm) set -- --rotation 0 --panel full ;;
	camera) set -- --rotation 180 --panel corners --corners "$wcor" ;;
	esac
	mkdir -p "$wd" || return 2
	for spec in A1:hold-start:1 A2:hold-start:1 A3:hold-start:1 \
		A3:restart-start:1 A4:hold-start:1 A5:hold-start:1 \
		A6:hold-start:1 A6:hold-start:2; do
		r=${spec%%:*} rest=${spec#*:}
		p=${rest%:*} k=${rest#*:}
		case $r:$p in A6:*) f=$wd/$r-$p-$k.json ;; *) f=$wd/$r-$p.json ;; esac
		# shellcheck disable=SC2046
		py "$here/scenario-expect.py" $(expect_args "$r" "$p" "$k") \
			--width "$ww" --height "$wh" "$@" > "$f" ||
			{ echo "board-regression: scenario-expect.py failed for $r $p" >&2; return 2; }
		# ROW.json too, the name picture-hook.sh looks for.
		[ "$p:$k" != hold-start:1 ] || cp "$f" "$wd/$r.json" || return 2
	done
}

# find_expect ROW PHASE K HALF: the EXPECT file for that picture, or nothing.
# K counts the pictures of PHASE in ROW. Files of the caller (RUNDIR/expect,
# --expect) are looked up by K, then by phase, then by row. The generated set
# (in $work/expect) has one A6 file for each hold phase: A6-hold-start-1 is
# the hold before the loss, -2 the hold after the recovery, chosen by HALF
# (see a6_half); with no HALF no generated file is used for A6.
find_expect() {
	for d in $expdirs; do
		if [ "$d" = "$work/expect" ] && [ "$1" = A6 ]; then
			[ -n "$4" ] && [ -f "$d/A6-$2-$4.json" ] && { echo "$d/A6-$2-$4.json"; return; }
			continue
		fi
		for n in "$1-$2-$3" "$1-$2" "$1"; do
			[ -f "$d/$n.json" ] && { echo "$d/$n.json"; return; }
		done
	done
}

# a6_half IDX N: 1 (hold before the loss) or 2 (hold after the recovery) for
# the IDX-th of N pictures of A6, which board-scenarios.sh takes in two holds
# (hold-start/hold-end twice). The first half of the pictures is the first
# hold, the second half the second. One picture is the hold before. An odd
# count above one cannot be split: nothing is printed and the caller must
# give EXPECT files.
a6_half() {
	if [ "$2" -eq 1 ]; then echo 1; return; fi
	[ $(($2 % 2)) -eq 0 ] || return 0
	if [ "$1" -le $(($2 / 2)) ]; then echo 1; else echo 2; fi
}

# apply_colours FILE DIR: measured panel colours into the generated EXPECTs.
# camera-check.py has no option for colours, so they go where it reads them,
# the regions' 'expect' (and the 'tolerance') of the EXPECT JSON. FILE lines:
#   # comment
#   tolerance N
#   R G B REGION NAME        e.g. 0 40 120 blue bottom plane
apply_colours() {
	py - "$1" "$2" <<'PYEOF'
import glob, json, os, sys
src, d = sys.argv[1], sys.argv[2]
tol, cols = None, {}
try:
    lines = open(src).read().splitlines()
except OSError as e:
    sys.exit("board-regression: cannot read colours file: %s" % e)
for n, ln in enumerate(lines, 1):
    ln = ln.strip()
    if not ln or ln.startswith("#"):
        continue
    w = ln.split(None, 3)
    try:
        if w[0] == "tolerance" and len(w) == 2:
            tol = float(w[1])
            if tol <= 0:
                raise ValueError
            continue
        rgb = [int(x) for x in w[:3]]
        if len(w) != 4 or not all(0 <= x <= 255 for x in rgb):
            raise ValueError
        cols[w[3].strip()] = rgb
    except ValueError:
        sys.exit("board-regression: colours file line %d: want 'R G B REGION NAME' or 'tolerance N'" % n)
used = set()
for f in sorted(glob.glob(os.path.join(d, "*.json"))):
    j = json.load(open(f))
    regs = j.get("regions", []) + j.get("regions_after", [])
    for r in regs:
        if r.get("name") in cols and "expect" in r:
            r["expect"] = cols[r["name"]]
            used.add(r["name"])
    if tol is not None:
        j["tolerance"] = tol
        for r in regs:
            r.pop("tolerance", None)
    with open(f, "w") as o:
        json.dump(j, o, indent=1)
        o.write("\n")
for name in cols:
    if name not in used:
        sys.exit("board-regression: colours file names no region: %s" % name)
PYEOF
}

# ---------------------------------------------------------------- legs

# log_leg ROW DIR: from result.txt and the run logs.
log_leg() {
	rf=$2/result.txt
	if [ ! -f "$rf" ]; then set_leg NOT-RUN "no result.txt"; return; fi
	read -r w1 w2 w3 w4 < "$rf"
	if [ "$w1" != SCENARIO ] || [ -n "$w4" ]; then
		set_leg FAIL "result.txt: first line is not 'SCENARIO name RESULT'"; return
	fi
	if [ "$w2" != "$(row_name "$1")" ]; then
		set_leg FAIL "result.txt is for scenario $w2"; return
	fi
	case $w3 in
	NOT-RUN) set_leg NOT-RUN "row not run"; return ;;
	BLOCKED)
		bwhy=$(sed -n 's/^BLOCKED: //p' "$rf" | head -n 1)
		set_leg BLOCKED "scenario BLOCKED${bwhy:+: $bwhy}"; return ;;
	PASS | FAIL) ;;
	*) set_leg FAIL "result.txt: unknown result $w3"; return ;;
	esac
	for run in $(row_runs "$1"); do
		if [ ! -s "$2/$run.log" ]; then set_leg FAIL "no $run.log"; return; fi
	done
	if [ "$w3" = PASS ]; then set_leg PASS "scenario PASS"; return; fi
	# Failures of the --trace comparison belong to the trace leg.
	first=$(grep '^failed: ' "$rf" | grep -v '^failed: trace:' | head -n 1)
	if [ -z "$first" ]; then
		set_leg PASS "scenario FAIL only on trace checks"
	else
		set_leg FAIL "${first#failed: }"
	fi
}

# trace_leg ROW DIR: board-scenarios.sh --trace evidence, check-trace-log.sh
# on every trace file and trace-events.sh --require on each run's file.
trace_leg() {
	rf=$2/result.txt
	ntr=0
	for f in "$2"/*.trace; do [ -f "$f" ] && ntr=$((ntr + 1)); done
	ev=$(grep -c '^trace: ' "$rf")
	tf=$(grep '^failed: trace:' "$rf" | head -n 1)
	if [ "$ntr" -eq 0 ] && [ "$ev" -eq 0 ] && [ -z "$tf" ]; then
		set_leg NOT-RUN "run without --trace"; return
	fi
	if [ -n "$tf" ]; then set_leg FAIL "board-scenarios ${tf#failed: }"; return; fi
	for run in $(row_runs "$1"); do
		if [ ! -s "$2/$run.trace" ]; then set_leg FAIL "no $run.trace"; return; fi
	done
	if [ "$ev" -eq 0 ]; then
		set_leg FAIL "no trace-check line in result.txt"; return
	fi
	mkdir -p "$work/trace/$1" || exit 2
	for f in "$2"/*.trace; do
		b=$(basename "$f")
		c=$work/trace/$1/$b
		# The harness writes no '# date:' line; the collector adds it
		# (docs/trace-format.md §5.1). A different date in the file
		# itself still fails.
		{
			echo "# date: $date"
			if [ "$source" = host ]; then
				echo "# not a hardware result: host run judged by board-regression.sh"
			else
				echo "# board: $board, run judged by board-regression.sh"
			fi
			cat "$f"
		} > "$c" || exit 2
		tlo=$(sh "$here/check-trace-log.sh" "$c" 2>/dev/null)
		if [ "$tlo" != ok ]; then
			set_leg FAIL "check-trace-log: $b: ${tlo#fail "$c":}"; return
		fi
	done
	for run in $(row_runs "$1"); do
		kinds=$(run_kinds "$1" "$run")
		[ -n "$kinds" ] || continue
		c=$work/trace/$1/$run.trace
		sh "$here/trace-events.sh" --require "$kinds" "$c" > "$c.events" 2>&1
		trc=$?
		if [ "$trc" -eq 1 ]; then
			miss=$(sed -n 's/^MISSING //p' "$c.events")
			lack=
			for k in $(echo "$kinds" | tr ',' ' '); do
				case ",$miss," in *",$k,"*) lack="$lack${lack:+,}$k" ;; esac
			done
			set_leg FAIL "$run.trace has no $lack event"; return
		elif [ "$trc" -ne 0 ]; then
			set_leg FAIL "trace-events error on $run.trace"; return
		fi
	done
	set_leg PASS "$ntr trace files ok, required events seen"
}

# picture_leg ROW: camera-check of every picture of ROW in pictures.log.
picture_leg() {
	if [ "$capture" = none ]; then set_leg NOT-RUN "no capture path on this board"; return; fi
	pl=$picdir/pictures.log
	if [ ! -f "$pl" ]; then set_leg NOT-RUN "no pictures.log"; return; fi
	npass=0 pfail= nofile= pseen=0
	mkdir -p "$work/pictures" || exit 2
	# K counts the pictures of one phase of the row, in log order.
	: > "$work/pictures/$1.count"
	a6n=0 a6i=0
	if [ "$1" = A6 ]; then
		# The pictures of A6's two holds (a miss logged at hold-end counts).
		a6n=$(awk '$1 == "A6" && ($2 == "hold-start" || ($2 == "hold-end" && $4 == "-"))' "$pl" | wc -l)
		a6n=$((a6n + 0))
	fi
	while read -r prow pphase _ptime pfile pverdict; do
		[ "$prow" = "$1" ] || continue
		pseen=$((pseen + 1))
		echo "$pphase" >> "$work/pictures/$1.count"
		half=
		if [ "$1" = A6 ]; then
			case $pphase:$pfile in
			hold-start:* | hold-end:-) a6i=$((a6i + 1)); half=$(a6_half "$a6i" "$a6n") ;;
			esac
		fi
		k=$(grep -cx "$pphase" "$work/pictures/$1.count")
		if [ "$pfile" = - ]; then
			pfail=${pfail:-"$pphase-$k: $pverdict"}; continue
		fi
		judged_phase "$pphase" || continue
		pic=$picdir/$(basename "$pfile")
		if [ ! -s "$pic" ]; then
			pfail=${pfail:-"$pphase-$k: picture file missing"}; continue
		fi
		exp=$(find_expect "$1" "$pphase" "$k" "$half")
		if [ -z "$exp" ]; then
			why_no="$pphase-$k: no EXPECT"
			[ "$1" != A6 ] || [ -n "$half" ] || why_no="$why_no (odd A6 picture count: give RUNDIR/expect)"
			nofile=${nofile:-$why_no}; continue
		fi
		chk=$work/pictures/$1-$pphase-$k.check.txt
		# shellcheck disable=SC2086
		py "$here/camera-check.py" "$pic" "$exp" $camopts > "$chk" 2>&1 < /dev/null
		case $? in
		0) npass=$((npass + 1)) ;;
		1) pfail=${pfail:-"$pphase-$k: camera-check FAIL"} ;;
		*) pfail=${pfail:-"$pphase-$k: camera-check error"} ;;
		esac
	done < "$pl"
	if [ "$pseen" -eq 0 ]; then set_leg FAIL "no picture of this row"
	elif [ -n "$pfail" ]; then set_leg FAIL "$pfail"
	elif [ -n "$nofile" ]; then set_leg NOT-RUN "$nofile"
	elif [ "$npass" -eq 0 ]; then set_leg FAIL "no picture of a judged phase"
	else set_leg PASS "$npass pictures PASS"
	fi
}

# ---------------------------------------------------------------- judge

is_num() { case $1 in '' | *[!0-9]*) return 1 ;; esac; }

cmd_judge() {
	[ $# -ge 1 ] || usage
	rundir=$1; shift
	case $rundir in -*) usage ;; esac
	board= commit= date= source= capture= corners= width=1920 height=1080
	scen= picdir= expdir= evidence= out= colours=
	while [ $# -gt 0 ]; do
		[ $# -ge 2 ] || usage
		case $1 in
		--board) board=$2 ;; --commit) commit=$2 ;; --date) date=$2 ;;
		--source) source=$2 ;; --capture) capture=$2 ;; --corners) corners=$2 ;;
		--width) width=$2 ;; --height) height=$2 ;;
		--scenarios) scen=$2 ;; --pictures) picdir=$2 ;; --expect) expdir=$2 ;; --colours) colours=$2 ;;
		--evidence) evidence=$2 ;; --out) out=$2 ;;
		*) usage ;;
		esac
		shift 2
	done
	[ -d "$rundir" ] || die "no run directory: $rundir"
	case $board in '' | *[!a-z0-9-]*) die "--board must be lower-case letters, digits and -" ;; esac
	case $commit in '' | *[!0-9a-f]*) die "--commit must be a hex commit id" ;; esac
	[ ${#commit} -ge 7 ] && [ ${#commit} -le 40 ] || die "--commit must be 7 to 40 hex digits"
	echo "$date" | grep -Eqx '[0-9]{4}-[0-9]{2}-[0-9]{2}' || die "--date must be YYYY-MM-DD"
	case $source in board | host) ;; *) die "--source must be board or host" ;; esac
	case $capture in
	kvm) camopts="--panel full --rotation 0" ;;
	camera) camopts="--rotation 180" ;;
	none) camopts= ;;
	*) die "--capture must be kvm, camera or none" ;;
	esac
	is_num "$width" && is_num "$height" || die "--width and --height must be numbers"
	[ -n "$out" ] || die "--out SUMMARY is required"
	scen=${scen:-$rundir/scenarios}
	picdir=${picdir:-$rundir/pictures}
	expdir=${expdir:-$rundir/expect}
	[ -d "$scen" ] || die "no scenarios directory: $scen"
	[ -n "$colours" ] || { [ -f "$rundir/colours" ] && colours=$rundir/colours; }
	[ -z "$colours" ] || [ -f "$colours" ] || die "no colours file: $colours"
	if [ "$capture" = camera ] && [ -z "$corners" ] && [ ! -d "$expdir" ]; then
		die "--capture camera needs --corners (or an --expect directory)"
	fi

	if [ -n "$evidence" ]; then
		mkdir -p "$evidence" || die "cannot create $evidence"
		work=$evidence
	else
		work=$(mktemp -d "${TMPDIR:-.}/board-regression.XXXXXX") || exit 2
		trap 'rm -rf "$work"' EXIT HUP INT TERM
	fi
	expdirs=
	[ -d "$expdir" ] && expdirs=$expdir
	if [ "$capture" = kvm ] || { [ "$capture" = camera ] && [ -n "$corners" ]; }; then
		write_expect "$work/expect" "$capture" "$corners" "$width" "$height" || exit 2
		expdirs="$expdirs $work/expect"
		[ -z "$colours" ] || apply_colours "$colours" "$work/expect" || exit 2
	fi

	tmp=$out.tmp.$$
	{
		echo "$HEADER"
		[ "$source" = board ] || echo "# not a hardware result: host run"
		echo "DATE $date"
		echo "COMMIT $commit"
		echo "BOARD $board"
		echo "CAPTURE $capture"
		echo "SOURCE $source"
	} > "$tmp" || die "cannot write $out"
	why=
	worst=PASS
	for row in $ROWS; do
		rdir=$scen/$row
		log_leg "$row" "$rdir"; v_log=$lv w_log=$lw
		case $v_log in
		PASS | FAIL)
			picture_leg "$row"; v_pic=$lv w_pic=$lw
			trace_leg "$row" "$rdir"; v_tr=$lv w_tr=$lw ;;
		*)
			v_pic=$v_log w_pic="row $v_log" v_tr=$v_log w_tr="row $v_log" ;;
		esac
		v_row=$(combine "$v_log" "$v_pic" "$v_tr")
		worst=$(combine "$worst" "$v_row")
		line="ROW $row log=$v_log picture=$v_pic trace=$v_tr row=$v_row"
		echo "$line" >> "$tmp"
		echo "$line"
		why="${why}WHY $row log $w_log
WHY $row picture $w_pic
WHY $row trace $w_tr
"
	done
	printf '%s' "$why" >> "$tmp"
	mv "$tmp" "$out" || die "cannot write $out"
	case $worst in PASS) return 0 ;; FAIL) return 1 ;; *) return 3 ;; esac
}

# ---------------------------------------------------------------- compare

# norm FILE: 'KEY LEG VALUE' lines of the compared fields; exit 1 if the
# file is not a summary in the format above.
norm() {
	awk -v H="$HEADER" '
	function leg(s, want,   a) {
		if (split(s, a, "=") != 2 || a[1] != want) return ""
		if (a[2] !~ /^(PASS|FAIL|BLOCKED|NOT-RUN)$/) return ""
		return a[2]
	}
	{ sub(/\r$/, "") }
	NR == 1 { if ($0 != H) bad = 1; next }
	/^#/ || /^[ \t]*$/ { next }
	$1 == "DATE" || $1 == "COMMIT" || $1 == "WHY" { next }
	$1 == "BOARD" || $1 == "CAPTURE" || $1 == "SOURCE" {
		if (NF != 2 || seen[$1]++) bad = 1
		print $1, "-", $2; next
	}
	$1 == "ROW" {
		if (NF != 6 || $2 !~ /^A[1-6]$/ || seen[$2]++) { bad = 1; next }
		split("log picture trace row", L, " ")
		for (i = 1; i <= 4; i++) {
			v = leg($(i + 2), L[i])
			if (v == "") bad = 1
			print $2, L[i], v
		}
		next
	}
	{ bad = 1 }
	END { if (NR == 0) bad = 1; exit bad }' "$1"
}

cmd_compare() {
	[ $# -eq 2 ] || usage
	for f in "$1" "$2"; do
		[ -f "$f" ] && [ -r "$f" ] || die "cannot read $f"
	done
	work=$(mktemp -d "${TMPDIR:-.}/board-regression.XXXXXX") || exit 2
	trap 'rm -rf "$work"' EXIT HUP INT TERM
	norm "$1" > "$work/run" || die "not a board-regression summary: $1"
	norm "$2" > "$work/base" || die "not a board-regression summary: $2"
	keys="BOARD:- CAPTURE:- SOURCE:-"
	for r in $ROWS; do for l in $LEGS; do keys="$keys $r:$l"; done; done
	awk -v KEYS="$keys" '
	FNR == NR { base[$1 ":" $2] = $3; next }
	{ run[$1 ":" $2] = $3 }
	END {
		n = split(KEYS, K, " ")
		for (i = 1; i <= n; i++) {
			k = K[i]
			b = (k in base) ? base[k] : "missing"
			r = (k in run) ? run[k] : "missing"
			if (b == r) continue
			split(k, p, ":")
			name = p[2] == "-" ? p[1] : p[1] " " p[2]
			printf "CHANGED %s: baseline=%s run=%s\n", name, b, r
			d++
		}
		if (d) { printf "DIFFERENT: %d change(s) against the baseline\n", d; exit 1 }
		print "SAME: the summary matches the baseline"
	}' "$work/base" "$work/run"
}

# ---------------------------------------------------------------- others

cmd_expect() {
	[ $# -ge 1 ] || usage
	dir=$1; shift
	case $dir in -*) usage ;; esac
	capture= corners= width=1920 height=1080 colours=
	while [ $# -gt 0 ]; do
		[ $# -ge 2 ] || usage
		case $1 in
		--capture) capture=$2 ;; --corners) corners=$2 ;; --colours) colours=$2 ;;
		--width) width=$2 ;; --height) height=$2 ;;
		*) usage ;;
		esac
		shift 2
	done
	case $capture in
	kvm) ;;
	camera) [ -n "$corners" ] || die "--capture camera needs --corners" ;;
	*) die "--capture must be kvm or camera" ;;
	esac
	is_num "$width" && is_num "$height" || die "--width and --height must be numbers"
	[ -z "$colours" ] || [ -f "$colours" ] || die "no colours file: $colours"
	write_expect "$dir" "$capture" "$corners" "$width" "$height" || return 2
	[ -z "$colours" ] || apply_colours "$colours" "$dir" || return 2
}

# results RUNDIR: every row's result.txt, the raw run output to bundle.
cmd_results() {
	[ $# -eq 1 ] || usage
	scen=$1/scenarios
	[ -d "$scen" ] || die "no scenarios directory: $scen"
	for r in $ROWS; do
		echo "== $r/result.txt"
		if [ -f "$scen/$r/result.txt" ]; then cat "$scen/$r/result.txt"; else echo "(missing)"; fi
	done
}

cmd_bundle() {
	[ $# -ge 1 ] || usage
	rundir=$1; shift
	case $rundir in -*) usage ;; esac
	soc= out= name=
	set -- "$@" --end-of-args
	while [ "$1" != --end-of-args ]; do
		# Every option takes a value; the marker is never one.
		[ "$2" != --end-of-args ] || usage
		case $1 in
		--soc) soc=$2; shift 2 ;;
		--out) out=$2; shift 2 ;;
		--name) name=$2; shift 2 ;;
		--hostname) set -- "$@" --hostname "$2"; shift 2 ;;
		*) usage ;;
		esac
	done
	shift
	case $soc in rk3588 | rk3572 | bcm2711 | bcm2712 | imx95 | stm32mp257 | imx8mp) ;; *) die "--soc must be rk3588, rk3572, bcm2711, bcm2712, imx95, stm32mp257 or imx8mp" ;; esac
	[ -n "$out" ] || die "--out DIR is required"
	[ -d "$rundir/scenarios" ] || die "no scenarios directory: $rundir/scenarios"
	# Host-neutral: the kernel is the board's, from RUNDIR/kernel (one
	# word), else a caller-set BOARD_RUN_BUNDLE_UNAME, else 'not recorded';
	# never the host's `uname -r`. The command is run from a scratch
	# directory that links the script and the scenarios, so the recorded
	# command line holds relative paths only.
	kern=
	if [ -f "$rundir/kernel" ]; then
		read -r kern < "$rundir/kernel"
		case $kern in *[!A-Za-z0-9._+-]*) die "$rundir/kernel: not a kernel version" ;; esac
	fi
	[ -n "$kern" ] || kern=${BOARD_RUN_BUNDLE_UNAME:-not-recorded}
	case $out in /*) ;; *) out=$(pwd)/$out ;; esac
	case $rundir in /*) ;; *) rundir=$(pwd)/$rundir ;; esac
	work=$(mktemp -d "${TMPDIR:-.}/board-regression.XXXXXX") || exit 2
	trap 'rm -rf "$work"' EXIT HUP INT TERM
	ln -s "$here/board-regression.sh" "$work/board-regression.sh" &&
		ln -s "$rundir/scenarios" "$work/scenarios" || exit 2
	cd "$work" || exit 2
	BOARD_RUN_BUNDLE_UNAME=$kern sh "$here/board-run-bundle.sh" --soc "$soc" --kind scenarios \
		--name "${name:-regression-$soc}" "$@" --out "$out" -- \
		sh board-regression.sh results .
}

[ $# -ge 1 ] || usage
sub=$1; shift
case $sub in
judge) cmd_judge "$@" ;;
compare) cmd_compare "$@" ;;
expect) cmd_expect "$@" ;;
results) cmd_results "$@" ;;
bundle) cmd_bundle "$@" ;;
*) usage ;;
esac
exit $?
