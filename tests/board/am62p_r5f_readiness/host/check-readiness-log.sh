#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# Check a captured console log of the AM62P R5F readiness app
# (tests/board/am62p_r5f_readiness, README.md "Output"), for example the
# --log file of scripts/am62p-r5f-run.sh.
#
# usage: check-readiness-log.sh LOG
#
# Checks: the READINESS line (repetitions) and the CLOCK line; the seven
# SCENE lines in order of number, each "SCENE <n> <name>: ...: ok|FAIL"; the
# TIME lines each timed scene that ran owes ("TIME <n> <name> <metric>: count <c>
# cycles min <a> max <b> mean <m> ns min <a> max <b> mean <m>"), with
# min <= mean <= max, ns matching cycles at the CLOCK line's assumed_hz
# (within 1 ns), and count equal to the repetitions for a scene that ended
# ok; one well-formed RESULT line that agrees with the SCENE lines. Lines
# starting with SCENE, TIME or RESULT that are not well formed (a trace copy
# taken in the middle of a line) are reported as notes and ignored.
#
# Prints one "ok ..." or "fail ..." line per check, then one verdict line:
#   VERDICT PASS                    exit 0
#   VERDICT FAIL: <why>             exit 1 (the run failed, or the log
#                                   contradicts itself)
#   VERDICT INCOMPLETE: <why>       exit 3 (no RESULT line: the log ends
#                                   before the run did)
# Usage errors and an unreadable log: exit 2.
set -u

if [ "$#" -ne 1 ]; then
	echo "usage: check-readiness-log.sh LOG" >&2
	exit 2
fi
log=$1
if [ ! -f "$log" ] || [ ! -r "$log" ]; then
	echo "error: cannot read $log" >&2
	exit 2
fi

tr -d '\r' < "$log" | awk '
BEGIN {
	nsc = 7
	name[1] = "start"; name[2] = "ready-isr"; name[3] = "ready-thread"
	name[4] = "failed-isr"; name[5] = "failed-thread"; name[6] = "timeout"
	name[7] = "after"
	# TIME lines each scene owes: "scene metric"
	nt = 0
	t[++nt] = "2 set-to-wake"; t[++nt] = "2 set-to-write"
	t[++nt] = "3 set-to-wake"; t[++nt] = "3 set-to-write"
	t[++nt] = "4 set-to-wake"; t[++nt] = "4 set-to-dropped"
	t[++nt] = "5 set-to-wake"; t[++nt] = "5 set-to-dropped"
	t[++nt] = "6 present-to-dropped"
	reps = ""; hz = ""; result = ""; fails = 0; bad = 0
}
/^READINESS / {
	if ($0 ~ /^READINESS reps [0-9]+ /) reps = $3 + 0
	next
}
/^CLOCK / {
	if ($0 ~ /^CLOCK assumed_hz [0-9]+ measured_hz [0-9]+ window_ms [0-9]+ system_timer_hz [0-9]+$/) {
		hz = $3 + 0; mhz = $5 + 0
	} else {
		print "note: malformed CLOCK line ignored: " $0
	}
	next
}
/^SCENE / {
	if ($0 ~ /^SCENE [0-9]+ [a-z-]+: .*: (ok|FAIL)$/) {
		n = $2 + 0; nm = $3; sub(/:$/, "", nm)
		if (n < 1 || n > nsc || nm != name[n]) {
			print "fail scene line with unknown number or name: " $0
			bad++
			next
		}
		if (n in sv) {
			print "fail scene " n " " nm ": more than one SCENE line"
			bad++
		}
		sv[n] = $NF
		if ($0 ~ /: not run, /) notrun[n] = 1
		order[++nso] = n
	} else {
		print "note: malformed SCENE line ignored: " $0
	}
	next
}
/^TIME / {
	if ($0 ~ /^TIME [0-9]+ [a-z-]+ [a-z-]+: count [0-9]+ cycles min [0-9]+ max [0-9]+ mean [0-9]+ ns min [0-9]+ max [0-9]+ mean [0-9]+$/) {
		m = $4; sub(/:$/, "", m)
		k = ($2 + 0) " " m
		if (k in tl) {
			print "fail time " k ": more than one TIME line"
			bad++
		}
		tl[k] = $0
		tn[k] = $3
		tc[k] = $6 + 0
		cmin[k] = $9 + 0; cmax[k] = $11 + 0; cmean[k] = $13 + 0
		nmin[k] = $16 + 0; nmax[k] = $18 + 0; nmean[k] = $20 + 0
	} else {
		print "note: malformed TIME line ignored: " $0
	}
	next
}
/^PMU / {
	# PMU lines (README.md "PMU lines"): optional, checked when present.
	if ($0 ~ /^PMU enable pmcr 0x[0-9a-f]{8} pmcntenset 0x[0-9a-f]{8} pmovsr 0x[0-9a-f]{8}$/) {
		pmu_enable++
		pmu_en_set = substr($6, 3, 1)
		if (index("89abcdef", pmu_en_set) == 0) pmu_refused = 1
	} else if ($0 ~ /^PMU overhead [A-Za-z0-9_]+: pairs [0-9]+ min [0-9]+ median [0-9]+ unit [a-z0-9_]+$/) {
		pmu_overhead++
		if ($7 + 0 > $9 + 0) { print "fail PMU overhead min above median: " $0; bad++ }
	} else if ($0 ~ /^PMU calib [0-9]+: busy_wait_us [0-9]+ ticks25 [0-9]+ pmu_cycles [0-9]+ f_core_hz [0-9]+ pmovsr 0x[0-9a-f]{8}$/) {
		pmu_calib++
		if ($7 + 0 == 0 || $9 + 0 == 0) { print "fail PMU calib with a zero delta: " $0; bad++ }
	} else if ($0 ~ /^PMU span [0-9]+ [a-z-]+ [a-z-]+: count [0-9]+ pmu_cycles_mean [0-9]+ ticks25 min [0-9]+ max [0-9]+ mean [0-9]+ tb_count [0-9]+ pmovsr 0x[0-9a-f]{8}$/) {
		pmu_span++
		m = $5; sub(/:$/, "", m)
		k = ($3 + 0) " " m
		if (k in tl && ($7 + 0) != tc[k]) { print "fail PMU span " k ": count differs from its TIME line"; bad++ }
		if (($18 + 0) != ($7 + 0)) { print "fail PMU span " k ": tb_count differs from count"; bad++ }
		if (($12 + 0) > ($16 + 0) || ($16 + 0) > ($14 + 0)) { print "fail PMU span " k ": ticks25 min/mean/max order"; bad++ }
	} else {
		print "note: malformed PMU line ignored: " $0
	}
	next
}
/^FAIL / { fails++; next }
/^RESULT/ {
	if ($0 ~ /^RESULT (PASS|FAIL)( \(.*\))?$/) {
		if (result != "") {
			print "fail more than one RESULT line"
			bad++
		}
		result = $2
	} else {
		print "note: malformed RESULT line ignored: " $0
	}
	next
}
END {
	if (reps == "") {
		print "fail no READINESS line"
		bad++
	} else {
		print "ok readiness reps " reps
	}
	if (hz == "" || hz == 0) {
		print "fail no well-formed CLOCK line"
		bad++
	} else {
		print "ok clock assumed_hz " hz " measured_hz " mhz
	}
	missing = ""
	failed = ""
	for (n = 1; n <= nsc; n++) {
		if (!(n in sv)) {
			missing = missing " " n
			continue
		}
		if (sv[n] == "ok") {
			print "ok scene " n " " name[n]
		} else {
			print "fail scene " n " " name[n]
			failed = failed " " n
		}
	}
	for (i = 2; i <= nso; i++) {
		if (order[i] <= order[i - 1]) {
			print "fail SCENE lines out of order"
			bad++
			break
		}
	}
	for (i = 1; i <= nt; i++) {
		k = t[i]
		split(k, kp, " ")
		n = kp[1] + 0
		if (!(n in sv) || (n in notrun)) continue
		if (!(k in tl)) {
			print "fail time " n " " name[n] " " kp[2] ": no TIME line"
			bad++
			continue
		}
		why = ""
		if (tn[k] != name[n]) why = why " name"
		if (tc[k] > 0 && !(cmin[k] <= cmean[k] && cmean[k] <= cmax[k])) why = why " cycles min/mean/max"
		if (tc[k] > 0 && !(nmin[k] <= nmean[k] && nmean[k] <= nmax[k])) why = why " ns min/mean/max"
		# ns = cycles * 1e9 / assumed_hz, rounded down: within 1 ns
		nsbad = 0
		if (hz != "" && hz > 0 && tc[k] > 0) {
			cc[1] = cmin[k]; nn[1] = nmin[k]
			cc[2] = cmax[k]; nn[2] = nmax[k]
			cc[3] = cmean[k]; nn[3] = nmean[k]
			for (j = 1; j <= 3; j++) {
				d = nn[j] - cc[j] * 1000000000 / hz
				if (d < 0) d = -d
				if (d > 1) nsbad = 1
			}
		}
		if (nsbad) why = why " ns do not match cycles at assumed_hz"
		if (sv[n] == "ok" && reps != "" && tc[k] != reps) why = why " count " tc[k] " (reps " reps ")"
		if (why != "") {
			print "fail time " n " " name[n] " " kp[2] ":" why
			bad++
		} else {
			print "ok time " n " " name[n] " " kp[2] ": count " tc[k] " cycles min " cmin[k] " max " cmax[k]
		}
	}
	if (pmu_enable > 0) {
		print "ok PMU enable line, overhead " pmu_overhead ", calib " pmu_calib ", spans " pmu_span
		if (pmu_refused) print "note: PMU enable read-back shows PMCNTENSET bit 31 clear (the enable was refused)"
	} else {
		print "note: no PMU lines (an older image)"
	}
	if (result == "") {
		if (missing != "") {
			print "VERDICT INCOMPLETE: no RESULT line, log ends before scene" missing
		} else {
			print "VERDICT INCOMPLETE: no RESULT line"
		}
		exit 3
	}
	print "ok result " result
	if (missing != "") {
		print "VERDICT FAIL: RESULT line but no SCENE line for scene" missing
		exit 1
	}
	if (result == "PASS" && (failed != "" || fails > 0)) {
		print "VERDICT FAIL: RESULT PASS contradicts the failed scenes or FAIL lines"
		exit 1
	}
	if (result == "FAIL" && failed == "" && fails == 0) {
		print "VERDICT FAIL: RESULT FAIL with every scene ok"
		exit 1
	}
	if (result == "FAIL") {
		print "VERDICT FAIL: run failed, scene" failed ", FAIL lines " fails
		exit 1
	}
	if (bad > 0) {
		print "VERDICT FAIL: " bad " format check(s) failed"
		exit 1
	}
	print "VERDICT PASS"
	exit 0
}'
