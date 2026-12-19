#!/bin/sh
# board-regression.sh - one Linux DRM board regression run, judged per row
# A1-A6 by picture, log and trace, with a diff against a committed baseline;
# with --path am62p-r5f, one run of the AM62P R5F board test (M3-01), judged
# per scene S1-S8. It only calls existing tools and changes none of them.
# See scripts/board-regression-README.md.
#
# usage:
#   board-regression.sh judge RUNDIR --board NAME --commit SHA --date YYYY-MM-DD
#       --source board|host --capture kvm|camera|none [--corners x,y,x,y,x,y,x,y]
#       [--width W] [--height H] [--scenarios DIR] [--pictures DIR]
#       [--expect DIR] [--colours FILE] [--palette harness|camera]
#       [--match distance|nearest] [--evidence DIR] --out SUMMARY
#   board-regression.sh judge RUNDIR --path am62p-r5f --board NAME --commit SHA
#       --date YYYY-MM-DD --source board|host --capture kvm|camera|none
#       [--corners x,y,x,y,x,y,x,y|full] [--rotation N] [--width W] [--height H]
#       [--console FILE] [--pictures DIR] [--colours FILE] [--evidence DIR] --out SUMMARY
#   board-regression.sh compare SUMMARY BASELINE
#   board-regression.sh expect DIR --capture kvm|camera [--corners ...]
#       [--width W] [--height H] [--colours FILE] [--palette harness|camera]
#       [--match distance|nearest]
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
#   RUNDIR/palette     optional: the scene palette the run drew (harness|camera,
#                      written by board-scenarios.sh); --palette overrides it,
#                      none means harness; a colours file overrides the palette
#   RUNDIR/match       optional: the region rule, distance (default) or nearest
#                      (scenario-expect.py --match); --match overrides it
#   RUNDIR/expect/     optional camera-check EXPECT JSONs; missing ones are
#                      written by scenario-expect.py for the capture path
# RUNDIR layout of --path am62p-r5f:
#   RUNDIR/console     the raw remoteproc trace buffer (trace0) of the run
#   RUNDIR/pictures/   sceneN.jpg|jpeg|png|ppm, N = 1..8
#   RUNDIR/colours     optional: measured scene colours, skipped regions
#
# Exit status:
#   judge:   0 every row PASS, 1 a row FAIL, 3 no FAIL but a row BLOCKED or
#            NOT-RUN, 2 usage or input error (rows A1-A6, or the scenes
#            S1-S8 with --path am62p-r5f)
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
	sed -n '8,28s/^# \{0,1\}//p' "$0" >&2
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

PALETTES="harness camera"
# check_palette NAME: exit 2 on a palette scenario-expect.py does not know.
check_palette() {
	case " $PALETTES " in
	*" $1 "*) ;;
	*) die "--palette must be one of: $PALETTES" ;;
	esac
}
# pick_palette RUNDIR: palette stays as given by --palette, else the first
# line of RUNDIR/palette, else harness.
pick_palette() {
	if [ -z "$palette" ] && [ -f "$1/palette" ]; then
		palette=$(sed -n '1{s/[[:space:]]*$//;p;}' "$1/palette")
		[ -n "$palette" ] || die "empty palette file: $1/palette"
	fi
	palette=${palette:-harness}
	check_palette "$palette"
}

MATCHES="distance nearest"
# check_match NAME: exit 2 on a rule scenario-expect.py does not know.
check_match() {
	case " $MATCHES " in
	*" $1 "*) ;;
	*) die "--match must be one of: $MATCHES" ;;
	esac
}
# pick_match RUNDIR: match stays as given by --match, else the first line
# of RUNDIR/match, else distance. nearest judges against the palette, so a
# colours file does not go with it.
pick_match() {
	if [ -z "$match" ] && [ -f "$1/match" ]; then
		match=$(sed -n '1{s/[[:space:]]*$//;p;}' "$1/match")
		[ -n "$match" ] || die "empty match file: $1/match"
	fi
	match=${match:-distance}
	check_match "$match"
	[ "$match" = distance ] || [ -z "$colours" ] ||
		die "--match nearest judges with the palette; it does not take a colours file"
}

# write_expect DIR CAPTURE CORNERS W H: the default EXPECT set, in the scene
# palette $palette (harness when unset), with --match nearest when $match
# is nearest (distance writes the same files as before the option).
write_expect() {
	wd=$1 wcap=$2 wcor=$3 ww=$4 wh=$5
	case $wcap in
	kvm) set -- --rotation 0 --panel full ;;
	camera) set -- --rotation 180 --panel corners --corners "$wcor" ;;
	esac
	[ "${match:-distance}" = distance ] || set -- "$@" --match "$match"
	mkdir -p "$wd" || return 2
	for spec in A1:hold-start:1 A2:hold-start:1 A3:hold-start:1 \
		A3:restart-start:1 A4:hold-start:1 A5:hold-start:1 \
		A6:hold-start:1 A6:hold-start:2; do
		r=${spec%%:*} rest=${spec#*:}
		p=${rest%:*} k=${rest#*:}
		case $r:$p in A6:*) f=$wd/$r-$p-$k.json ;; *) f=$wd/$r-$p.json ;; esac
		# shellcheck disable=SC2046
		py "$here/scenario-expect.py" $(expect_args "$r" "$p" "$k") \
			--width "$ww" --height "$wh" --palette "${palette:-harness}" "$@" > "$f" ||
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

# picture_leg ROW: camera-check of every picture of ROW in pictures.log;
# with --match nearest, scenario-expect.py --judge, which judges the regions
# of an EXPECT with a nearest match block by that rule (an EXPECT without
# one is judged as camera-check.py judges it).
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
		if [ "$match" = nearest ]; then
			py "$here/scenario-expect.py" --judge "$pic" "$exp" $camopts > "$chk" 2>&1 < /dev/null
		else
			py "$here/camera-check.py" "$pic" "$exp" $camopts > "$chk" 2>&1 < /dev/null
		fi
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
	board= commit= date= source= capture= corners= width= height=
	scen= picdir= expdir= evidence= out= colours=
	path=linux console= rotation= palette= match=
	while [ $# -gt 0 ]; do
		[ $# -ge 2 ] || usage
		case $1 in
		--board) board=$2 ;; --commit) commit=$2 ;; --date) date=$2 ;;
		--source) source=$2 ;; --capture) capture=$2 ;; --corners) corners=$2 ;;
		--width) width=$2 ;; --height) height=$2 ;;
		--scenarios) scen=$2 ;; --pictures) picdir=$2 ;; --expect) expdir=$2 ;; --colours) colours=$2 ;;
		--palette) palette=$2 ;; --match) match=$2 ;;
		--evidence) evidence=$2 ;; --out) out=$2 ;;
		--path) path=$2 ;; --console) console=$2 ;; --rotation) rotation=$2 ;;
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
	case $path in
	linux)
		[ -z "$console" ] && [ -z "$rotation" ] ||
			die "--console and --rotation belong to --path am62p-r5f"
		width=${width:-1920} height=${height:-1080} ;;
	am62p-r5f)
		[ -z "$palette" ] || die "--palette does not apply to --path am62p-r5f"
		[ -z "$match" ] || die "--match does not apply to --path am62p-r5f"
		[ -z "$scen" ] && [ -z "$expdir" ] ||
			die "--scenarios and --expect do not apply to --path am62p-r5f"
		width=${width:-1024} height=${height:-600}
		judge_r5f
		return ;;
	*) die "--path must be linux or am62p-r5f" ;;
	esac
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
	pick_palette "$rundir"
	pick_match "$rundir"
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
		echo "PALETTE $palette"
		# Only a non-default rule is written; no MATCH line reads as distance.
		[ "$match" = distance ] || echo "MATCH $match"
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

# ---------------------------------------------------------------- am62p-r5f

# The AM62P R5F board test (tests/board/am62p_r5f, M3-01): eight scenes, one
# row each. EXPECT from am62p-scenes.py expect, the log from am62p-scenes.py
# summary, the trace leg from am62p-trace-extract.py on the raw trace buffer
# (the console of this path). docs/camera-check-boards.md §2.
R5F_ROWS="S1 S2 S3 S4 S5 S6 S7 S8"
R5F_HEADER="# board-regression am62p-r5f summary v1"

# r5f_picture N: the picture of scene N in $picdir, or nothing.
r5f_picture() {
	for ext in jpg jpeg png ppm; do
		[ -f "$picdir/scene$1.$ext" ] && { echo "$picdir/scene$1.$ext"; return; }
	done
}

# r5f_expect DIR: scene-1.json to scene-5.json from am62p-scenes.py, the
# colours file applied, compare-6..8.json (scene 5's regions, 'same') and
# 'skipped' (N COUNT: regions the colours file took out of scene N).
r5f_expect() {
	ed=$1
	mkdir -p "$ed" || return 2
	case $corners in
	full) set -- --panel full ;;
	*) set -- --panel corners --corners "$corners" ;;
	esac
	for n in 1 2 3 4 5; do
		py "$here/am62p-scenes.py" expect --scene "$n" --width "$width" \
			--height "$height" --rotation "$rotation" "$@" > "$ed/scene-$n.json" ||
			{ echo "board-regression: am62p-scenes.py expect failed for scene $n" >&2; return 2; }
	done
	py - "$ed" "$colours" <<'PYEOF'
import json, os, sys
d, src = sys.argv[1], sys.argv[2]
# The pure colours am62p-scenes.py writes (its RED, GREEN, BLUE, BLACK).
NAMES = {"red": [255, 0, 0], "green": [0, 255, 0], "blue": [0, 0, 255],
         "black": [0, 0, 0]}
PURE = {tuple(v): k for k, v in NAMES.items()}
tol, cols, skip = None, {}, []
if src:
    try:
        lines = open(src).read().splitlines()
    except OSError as e:
        sys.exit("board-regression: cannot read colours file: %s" % e)
    for n, ln in enumerate(lines, 1):
        ln = ln.strip()
        if not ln or ln.startswith("#"):
            continue
        w = ln.split()
        try:
            if w[0] == "tolerance" and len(w) == 2:
                tol = float(w[1])
                if not tol > 0:
                    raise ValueError
                tol = int(tol) if tol == int(tol) else tol
            elif w[0] == "skip" and len(w) > 1:
                skip.append(ln.split(None, 1)[1])
            elif w[0] in NAMES and len(w) == 4:
                rgb = [int(x) for x in w[1:]]
                if not all(0 <= x <= 255 for x in rgb):
                    raise ValueError
                cols[w[0]] = rgb
            else:
                raise ValueError
        except ValueError:
            sys.exit("board-regression: colours file line %d: want 'red|green|blue|black R G B', "
                     "'skip REGION NAME' or 'tolerance N'" % n)
seen, counts = set(), {}
for s in range(1, 6):
    f = os.path.join(d, "scene-%d.json" % s)
    with open(f) as i:
        j = json.load(i)
    keep = []
    for r in j["regions"]:
        if r["name"] in skip:
            seen.add(r["name"])
            continue
        name = PURE.get(tuple(r["expect"]))
        if name is None:
            sys.exit("board-regression: scene %d region %r: %r is not a scene colour"
                     % (s, r["name"], r["expect"]))
        if name in cols:
            r["expect"] = cols[name]
        keep.append(r)
    counts[s] = len(j["regions"]) - len(keep)
    j["regions"] = keep
    if tol is not None:
        j["tolerance"] = tol
    with open(f, "w") as o:
        json.dump(j, o, indent=1)
        o.write("\n")
for name in skip:
    if name not in seen:
        sys.exit("board-regression: colours file skips no region: %s" % name)
with open(os.path.join(d, "scene-5.json")) as i:
    five = json.load(i)
for s in (6, 7, 8):
    # Scenes 6-8 are refused: the panel must stay as scene 5 left it.
    c = dict(five)
    c["regions"] = [{"name": r["name"], "rect": r["rect"]} for r in five["regions"]]
    c["compare"] = [{"region": r["name"], "expect": "same"} for r in five["regions"]]
    with open(os.path.join(d, "compare-%d.json" % s), "w") as o:
        json.dump(c, o, indent=1)
        o.write("\n")
    counts[s] = counts[5]
with open(os.path.join(d, "skipped"), "w") as o:
    for s in sorted(counts):
        o.write("%d %d\n" % (s, counts[s]))
PYEOF
}

# r5f_trace_leg: am62p-trace-extract.py on the raw trace buffer. Writes the
# run's console lines to $work/console.txt; sets tv, tw and trc.
r5f_trace_leg() {
	py "$here/am62p-trace-extract.py" "$console" > "$work/console.txt" 2> "$work/trace-extract.err"
	trc=$?
	nwarn=$(grep -c '^WARNING:' "$work/trace-extract.err")
	msg=$(grep -v -e '^WARNING:' -e '^[[:space:]]*$' "$work/trace-extract.err" | head -n 1)
	[ -n "$msg" ] || msg=$(head -n 1 "$work/trace-extract.err")
	case $trc in
	0)
		tv=PASS tw="trace buffer holds one complete run (BEGIN to RESULT, scenes 1-8)"
		[ "$nwarn" -eq 0 ] || tw="$tw, $nwarn am62p-trace-extract warning(s)" ;;
	1) tv=FAIL tw="am62p-trace-extract: ${msg:-exit 1}" ;;
	*) tv=FAIL tw="am62p-trace-extract error: ${msg:-exit $trc}" ;;
	esac
}

# r5f_log_leg: am62p-scenes.py summary on the run's console lines (on the
# raw buffer if am62p-trace-extract.py found no complete run). Writes
# $work/log-N ('VERDICT reason') for N = 1..8.
r5f_log_leg() {
	lin=$work/console.txt
	[ "$trc" -eq 0 ] || lin=$console
	py "$here/am62p-scenes.py" summary "$lin" > "$work/scenes-summary.md" 2> "$work/scenes-summary.err"
	src=$?
	if [ "$src" -ne 0 ] && [ "$src" -ne 1 ]; then
		emsg=$(sed -n '1s/^am62p-scenes: //p' "$work/scenes-summary.err")
		for n in 1 2 3 4 5 6 7 8; do
			echo "FAIL am62p-scenes summary: ${emsg:-exit $src}" > "$work/log-$n"
		done
		return
	fi
	res=$(sed -n 's/^RESULT //p' "$work/scenes-summary.md" | head -n 1)
	# Table rows: '| N name | status | commits | latched | delta |
	# presented | released | verdict |'. A failed RESULT fails every scene.
	awk -F'|' -v W="$work" -v RES="$res" '
	NF == 10 && $2 ~ /^ [1-8] [a-z0-9-]+ $/ {
		split($2, a, " ")
		v = $9
		sub(/^ /, "", v); sub(/ $/, "", v)
		if (v == "ok" && RES ~ /^PASS /) out = "PASS SCENE " a[1] " ok, RESULT " RES
		else if (v == "ok") out = "FAIL RESULT " RES
		else out = "FAIL SCENE " a[1] " " v
		print out > (W "/log-" a[1])
		n++
	}
	END { exit n != 8 }' "$work/scenes-summary.md" ||
		for n in 1 2 3 4 5 6 7 8; do
			echo "FAIL am62p-scenes summary output not understood" > "$work/log-$n"
		done
}

# r5f_camera PICTURE EXPECT OUT [--compare PICTURE2]: camera-check; sets cv.
r5f_camera() {
	cp1=$1 ce=$2 co=$3; shift 3
	py "$here/camera-check.py" "$cp1" "$ce" "$@" > "$co" 2>&1 < /dev/null
	case $? in
	0) cv=PASS ;;
	1) cv=FAIL ;;
	*) cv="error: $(sed -n 's/^error: //p' "$co" | head -n 1)" ;;
	esac
}

# r5f_picture_leg N: sets lv, lw for the picture of scene N.
r5f_picture_leg() {
	if [ "$capture" = none ]; then set_leg NOT-RUN "no capture path on this board"; return; fi
	if [ ! -d "$picdir" ]; then set_leg NOT-RUN "no pictures directory"; return; fi
	pic=$(r5f_picture "$1")
	if [ -z "$pic" ]; then set_leg FAIL "no picture scene$1"; return; fi
	sk=$(awk -v N="$1" '$1 == N { print $2 }' "$work/expect/skipped")
	note=
	[ "${sk:-0}" -eq 0 ] || note=" ($sk region(s) skipped by the colours file)"
	es=$1
	[ "$1" -le 5 ] || es=5
	r5f_camera "$pic" "$work/expect/scene-$es.json" "$work/pictures/scene$1.check.txt"
	case $cv in
	PASS) ;;
	FAIL) set_leg FAIL "scene$1: camera-check FAIL"; return ;;
	*) set_leg FAIL "scene$1: camera-check $cv"; return ;;
	esac
	if [ "$1" -le 5 ]; then set_leg PASS "camera-check PASS$note"; return; fi
	p5=$(r5f_picture 5)
	if [ -z "$p5" ]; then set_leg FAIL "no picture scene5 to compare with"; return; fi
	r5f_camera "$p5" "$work/expect/compare-$1.json" "$work/pictures/scene$1.compare.txt" --compare "$pic"
	case $cv in
	PASS) set_leg PASS "camera-check PASS with scene 5's EXPECT, --compare with scene5: same$note" ;;
	FAIL) set_leg FAIL "scene$1: not the same as scene5 (camera-check --compare FAIL)" ;;
	*) set_leg FAIL "scene$1: camera-check --compare $cv" ;;
	esac
}

judge_r5f() {
	case $capture in
	kvm) rotation=${rotation:-0} corners=${corners:-full} ;;
	camera)
		rotation=${rotation:-180}
		[ -n "$corners" ] || die "--capture camera needs --corners (or --corners full)" ;;
	none) rotation=${rotation:-180} ;;
	*) die "--capture must be kvm, camera or none" ;;
	esac
	case $rotation in 0 | 90 | 180 | 270) ;; *) die "--rotation must be 0, 90, 180 or 270" ;; esac
	is_num "$width" && is_num "$height" || die "--width and --height must be numbers"
	[ -n "$out" ] || die "--out SUMMARY is required"
	console=${console:-$rundir/console}
	picdir=${picdir:-$rundir/pictures}
	[ -n "$colours" ] || { [ -f "$rundir/colours" ] && colours=$rundir/colours; }
	[ -z "$colours" ] || [ -f "$colours" ] || die "no colours file: $colours"

	if [ -n "$evidence" ]; then
		mkdir -p "$evidence" || die "cannot create $evidence"
		work=$evidence
	else
		work=$(mktemp -d "${TMPDIR:-.}/board-regression.XXXXXX") || exit 2
		trap 'rm -rf "$work"' EXIT HUP INT TERM
	fi
	mkdir -p "$work/pictures" || exit 2
	if [ "$capture" != none ]; then
		r5f_expect "$work/expect" || exit 2
	fi
	if [ -f "$console" ]; then
		r5f_trace_leg
		r5f_log_leg
	fi

	tmp=$out.tmp.$$
	{
		echo "$R5F_HEADER"
		[ "$source" = board ] || echo "# not a hardware result: host run"
		echo "DATE $date"
		echo "COMMIT $commit"
		echo "BOARD $board"
		echo "CAPTURE $capture"
		echo "SOURCE $source"
	} > "$tmp" || die "cannot write $out"
	why=
	worst=PASS
	for row in $R5F_ROWS; do
		n=${row#S}
		if [ -f "$console" ]; then
			read -r v_log w_log < "$work/log-$n"
			r5f_picture_leg "$n"; v_pic=$lv w_pic=$lw
			v_tr=$tv w_tr=$tw
		else
			v_log=NOT-RUN w_log="no console (raw trace buffer)"
			v_pic=NOT-RUN w_pic="row NOT-RUN" v_tr=NOT-RUN w_tr="row NOT-RUN"
		fi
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
	awk -v H="$HEADER" -v HR="$R5F_HEADER" '
	function leg(s, want,   a) {
		if (split(s, a, "=") != 2 || a[1] != want) return ""
		if (a[2] !~ /^(PASS|FAIL|BLOCKED|NOT-RUN)$/) return ""
		return a[2]
	}
	{ sub(/\r$/, "") }
	NR == 1 {
		if ($0 == H) { kind = "linux"; re = "^A[1-6]$" }
		else if ($0 == HR) { kind = "am62p-r5f"; re = "^S[1-8]$" }
		else bad = 1
		print "PATH", "-", kind; next
	}
	/^#/ || /^[ \t]*$/ { next }
	$1 == "DATE" || $1 == "COMMIT" || $1 == "WHY" { next }
	$1 == "BOARD" || $1 == "CAPTURE" || $1 == "SOURCE" || $1 == "PALETTE" || $1 == "MATCH" {
		if (NF != 2 || seen[$1]++) bad = 1
		print $1, "-", $2; next
	}
	$1 == "ROW" {
		if (NF != 6 || re == "" || $2 !~ re || seen[$2]++) { bad = 1; next }
		split("log picture trace row", L, " ")
		for (i = 1; i <= 4; i++) {
			v = leg($(i + 2), L[i])
			if (v == "") bad = 1
			print $2, L[i], v
		}
		next
	}
	{ bad = 1 }
	END {
		# summaries written before PALETTE existed drew the harness colours
		if (kind == "linux" && !seen["PALETTE"]) print "PALETTE", "-", "harness"
		# summaries without MATCH were judged by the distance rule
		if (kind == "linux" && !seen["MATCH"]) print "MATCH", "-", "distance"
		if (NR == 0) bad = 1; exit bad
	}' "$1"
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
	# PATH (linux or am62p-r5f, from the header) only shows when it differs.
	keys="PATH:- BOARD:- CAPTURE:- SOURCE:- PALETTE:- MATCH:-"
	bk=$(awk '$1 == "PATH" { print $3 }' "$work/base")
	rk=$(awk '$1 == "PATH" { print $3 }' "$work/run")
	kinds=$bk
	[ "$rk" = "$bk" ] || kinds="$bk $rk"
	for k in $kinds; do
		case $k in am62p-r5f) krows=$R5F_ROWS ;; *) krows=$ROWS ;; esac
		for r in $krows; do for l in $LEGS; do keys="$keys $r:$l"; done; done
	done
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
	capture= corners= width=1920 height=1080 colours= palette= match=
	while [ $# -gt 0 ]; do
		[ $# -ge 2 ] || usage
		case $1 in
		--capture) capture=$2 ;; --corners) corners=$2 ;; --colours) colours=$2 ;; --palette) palette=$2 ;;
		--match) match=$2 ;;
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
	palette=${palette:-harness}
	check_palette "$palette"
	match=${match:-distance}
	check_match "$match"
	[ "$match" = distance ] || [ -z "$colours" ] ||
		die "--match nearest judges with the palette; it does not take a colours file"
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
