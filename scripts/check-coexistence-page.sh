#!/bin/sh
# Structural check of WP5-07 coexistence pages
# (docs/observed/<board>-coexistence-<YYYY-MM-DD>.md).
# Usage: check-coexistence-page.sh PAGE...
# Each missing element prints "FAIL <file>: <reason>"; a clean page prints
# "ok <file>".  Exit 1 if any element is missing on any page, 0 otherwise,
# 2 on a usage error or a missing file.
# Per-board differences (keyed on the board part of the file name) are
# documented in check-coexistence-page-README.md.
set -u

if [ "$#" -eq 0 ]; then
    echo "usage: check-coexistence-page.sh PAGE..." >&2
    exit 2
fi

status=0
for f in "$@"; do
    if [ ! -f "$f" ]; then
        echo "error: $f not found" >&2
        exit 2
    fi
    # Board slug: the part of the file name before "-coexistence-", or the
    # whole base name without ".md" when the convention is not followed.
    b=$(basename "$f")
    board=${b%-coexistence-*}
    if [ "$board" = "$b" ]; then
        board=${b%.md}
    fi
    case $board in
    bcm2711-cm4) diff=cm4 ;; # see README: no S49weston, two-tag vocabulary
    ok3572-c)    diff=s49 ;; # see README: restore through S49weston, over ssh
    *)           diff=generic ;;
    esac
    if ! awk -v file="$f" -v board="$board" -v diff="$diff" '
    function fail(r) { print "FAIL " file ": " r; bad = 1 }
    function hasobsdate(s,   i, rest) {
        # "observed" followed by a YYYY-MM-DD date within a few words
        s = tolower(s)
        while ((i = index(s, "observed")) > 0) {
            rest = substr(s, i + 8, 16)
            if (rest ~ /^[^0-9]*[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/) return 1
            s = substr(s, i + 8)
        }
        return 0
    }
    {
        line = $0; sub(/\r$/, "", line)
        low = tolower(line)
        if (line ~ /^```/) infence = !infence
        ish = (!infence && line ~ /^#+[ \t]/)

        # 1 verdict: a heading, or a lead line, containing "verdict";
        # fenced log lines (VERDICT modeset PASS ...) do not count
        if (ish && low ~ /verdict/) verdict = 1
        if (!ish && !infence && low ~ /^verdict/) verdict = 1

        # 2 both start orders, or a statement that one was not run
        if (low ~ /order[ _-]?1/ || low ~ /first (start )?order/) o1 = 1
        if (low ~ /order[ _-]?2/ || low ~ /second (start )?order/) o2 = 1
        if (low ~ /not run|not executed|did not run/ && low ~ /order|start/) notrun = 1

        # 3 the two-harness drm-lease-manager result
        if (low ~ /drm-lease-manager/ || low ~ /(^|[^a-z])dlm([^a-z]|$)/) dlm = 1
        # "two " with a space, so the scenario name two-planes on a harness
        # line does not by itself count as a two-harness record
        if ((low ~ /harness/ || low ~ /lease client/) && low ~ /two |both|second|pair of/) two = 1
        if (low ~ /verdict|pass|fail|granted|refused/) result = 1

        # 4 the compositor-as-lease-client case: run, or blocked by the image
        if (low ~ /blocked by (the )?(image|hardware)/) blocked = 1
        if (low ~ /lease client/ && low ~ /(^|[^a-z])(ran|run|tried|verdict|pass|fail|granted|refused|completed)([^a-z]|$)/) ran = 1

        # 6 evidence tags
        if (hasobsdate(line)) obsdate = 1
        if (low ~ /read from (the )?source/) readsource = 1
        if (low ~ /inferred/) inferred = 1
        if (low ~ /not measured/) notmeas = 1

        # 5 the State after section (heading to the next heading)
        if (ish) {
            if (low ~ /state[ _-]*after/) { statehead = 1; instate = 1 }
            else instate = 0
        }
        if (instate) {
            if (low ~ /compositor|weston|slint|launcher|display client/) s_comp = 1
            if (low ~ /none running|not running|stopped|restor|restart|as found|as before|running|unchanged/) s_state = 1
            if (low ~ /ssh/) s_ssh = 1
            if (low ~ /ssh|confirmed|fuser|pidof|pgrep|debugfs|checked|verified/) s_conf = 1
            if (low ~ /s49/) s_s49 = 1
        }
    }
    END {
        if (!verdict)
            fail("no verdict (no heading or lead line containing \"verdict\")")

        if (!o1 || !o2) {
            if (!notrun) {
                if (!o1 && !o2) miss = "order 1 and order 2"
                else if (!o1) miss = "order 1"
                else miss = "order 2"
                fail("start orders: no record of " miss ", and no statement that an order was not run")
            }
        }

        miss = ""
        if (!dlm) miss = miss " no drm-lease-manager mention,"
        if (!two) miss = miss " no line with two harnesses or lease clients,"
        if (!result) miss = miss " no result word (verdict, pass, fail, granted, refused),"
        if (miss != "") {
            sub(/^ /, "", miss); sub(/,$/, "", miss)
            fail("two-harness drm-lease-manager result: " miss)
        }

        if (!blocked && !ran)
            fail("no record of the compositor-as-lease-client case (run, or \"blocked by image\" / \"blocked by hardware\")")

        if (!statehead) {
            fail("no \"State after\" heading")
        } else {
            miss = ""
            if (!s_comp || !s_state) miss = miss " the section does not say how the compositor was left or restored,"
            if (diff == "cm4") {
                if (!s_conf) miss = miss " no confirmation method (ssh, fuser, pidof, ...) in the section,"
            } else {
                if (!s_ssh) miss = miss " the section does not record the confirmation over ssh,"
            }
            if (diff == "s49" && !s_s49) miss = miss " board " board ": the section does not name the restoration path (S49weston),"
            if (miss != "") {
                sub(/^ /, "", miss); sub(/,$/, "", miss)
                fail("State after: " miss)
            }
        }

        n = 0
        if (!obsdate) t[++n] = "observed with a date"
        if (!inferred) t[++n] = "inferred"
        if (diff != "cm4") {
            if (!readsource) t[++n] = "read from source"
            if (!notmeas) t[++n] = "not measured"
        }
        if (n > 0) {
            s = t[1]
            for (i = 2; i <= n; i++) s = s ", " t[i]
            fail("missing evidence tags: " s (diff == "cm4" ? " (board bcm2711-cm4 requires observed-with-date and inferred only)" : ""))
        }

        if (!bad) print "ok " file
        exit bad
    }' "$f"; then
        status=1
    fi
done
exit "$status"