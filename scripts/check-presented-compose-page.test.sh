#!/bin/sh
# Self-test of check-presented-compose-page.sh. Run: sh scripts/check-presented-compose-page.test.sh
# Pages and logs are synthetic, built in $TMPDIR: none of their figures is a board result.
# The logs are copies of the vkms run with frame records (a virtual device).
# Privacy bad cases are built at run time so no file holds an address.
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-presented-compose-page.sh
src=$here/../docs/observed/vkms-precompose-frame-2026-12-30/rotate-with-records.log
work=$(mktemp -d "${TMPDIR:-.}/cpcp-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0
n=0
name=presented-compose-synthetic-board-2026-12-31
run() { out=$(sh "$chk" "$@" 2>&1); rc=$?; }
check() { # name want-rc want-pattern
    n=$((n + 1))
    if [ "$rc" -ne "$2" ] || { [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q -e "$3"; }; then
        echo "FAIL $1 (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "ok   $1"
    fi
}

# the good page and raw directory: 5 runs of set 'rotate', one control log
good=$work/good
mkdir -p "$good/$name"
# refresh_mhz=60003 in the log's output record: floor(1000000000 / 60003) = 16665
python3 -I "$here/compose-latch-metrics.py" --refresh-us 16665 "$src" >"$work/metrics" || exit 2
for i in 1 2 3 4 5; do
    cp "$src" "$good/$name/rotate-run$i.log"
    cp "$work/metrics" "$good/$name/rotate-run$i-metrics.txt"
done
grep -v -e '^compose ' -e '^frame_times ' "$src" >"$good/$name/control-run1.log"
{
    cat <<'PAGE'
# Synthetic board: presented composed frames, observed 2026-12-31

A CPU blend is
not hardware composition; this never counts toward M1, M2 or M3.
Differences are inferred. The picture is not measured.

Governor `ondemand` before and after.
Temperature: 41.2 °C before, 43.0 °C after.
Display clients: none found, nothing stopped.
End state: units active, temporary directory removed.

| log | metric | n | of | median | p95 | max |
| --- | --- | --- | --- | --- | --- | --- |
PAGE
    for i in 1 2 3 4 5; do
        for m in blend_us commit_minus_blend_us commit_to_flip_us flip_seq_diff; do
            sed -n "s/^STAT metric=$m n=\(.*\) of=\(.*\) median=\(.*\) p95=\(.*\) max=\(.*\)\$/| rotate-run$i | $m | \1 | \2 | \3 | \4 | \5 |/p" "$work/metrics"
        done
    done
} >"$good/$name.md"

# gen <case> [sed-script]: a copy of the good case; sets $page and $raw
gen() {
    rm -rf "${work:?}/$1"
    cp -r "$good" "$work/$1"
    page=$work/$1/$name.md
    raw=$work/$1/$name
    [ $# -lt 2 ] || { sed "$2" "$good/$name.md" >"$page"; }
}

run "$good/$name.md"; check "good page" 0 '^ok$'

# usage
run; check "usage: no argument" 2 usage
run a b; check "usage: two arguments" 2 usage
run -x; check "usage: option" 2 usage
run "$work/none.md"; check "usage: missing file" 2 'cannot read'

# (1) name and title date
gen date '1s/2026-12-31/2026-12-30/'; run "$page"; check "1: title date differs" 1 'title has no date'
gen date2 '1s/$/ (after 2026-12-30)/'; run "$page"; check "1: second title date" 1 'second date 2026-12-30'
gen badname; mv "$page" "$work/badname/page.md"; run "$work/badname/page.md"; check "1: file name" 1 'file name does not match'

# (2) runs
gen noraw; rm -rf "$raw"; run "$page"; check "2: no raw directory" 1 'no raw directory'
gen four '/rotate-run5 /d'; rm "$raw"/rotate-run5*; run "$page"; check "2: four runs" 1 'no set has 5 runs'
gen nomet; rm "$raw/rotate-run3-metrics.txt"; run "$page"; check "2: run without metrics" 1 'rotate-run3.log:1: run has no metrics file'

# (3) metrics files are the script's output
gen edit; sed 's/median=9060/median=9061/' "$work/metrics" >"$raw/rotate-run2-metrics.txt"
run "$page"; check "3: edited metrics file" 1 'rotate-run2-metrics.txt:[0-9]*: differs'
gen wrongr; python3 -I "$here/compose-latch-metrics.py" --refresh-us 8000 "$src" >"$raw/rotate-run2-metrics.txt"
run "$page"; check "3: metrics made with another R" 1 'differs from .* --refresh-us 16665'
gen norec; grep -v '^output ' "$src" >"$raw/rotate-run2.log"; run "$page"; check "3: no output record" 1 'no selected .output. record'

# (4) STAT table
gen val 's/\(| rotate-run1 | blend_us | 60 | 60 |\) 9060 /\1 9000 /'; run "$page"; check "4: changed figure" 1 'table says median=9000'
gen norow '/| rotate-run4 | flip_seq_diff |/d'; run "$page"; check "4: missing row" 1 'no table row for rotate-run4 flip_seq_diff'
gen nohead 's/| log | metric |/| run | metric |/'; run "$page"; check "4: no table header" 1 'no table with the header'
gen ghost '$a\
| rotate-run9 | blend_us | 60 | 60 | 1 | 1 | 1 |'; run "$page"; check "4: row of no run" 1 'no STAT line metric=blend_us in rotate-run9'

# (5) statements
gen never 's/never counts toward/counts toward/'; run "$page"; check "5: no never-count sentence" 1 'never counts'
gen nohw 's/not hardware composition/a composition/'; run "$page"; check "5: no not-hardware statement" 1 'CPU blend is'

# (6) tags
gen noobs 's/observed 2026-12-31/seen 2026-12-31/'; run "$page"; check "6: no observed tag" 1 "tag 'observed"
gen noinf 's/inferred/guessed/'; run "$page"; check "6: no inferred tag" 1 "tag 'inferred'"
gen nonm 's/not measured/unknown/'; run "$page"; check "6: no not-measured tag" 1 "tag 'not measured'"

# (7) run conditions
gen nogov '/^Governor/d'; run "$page"; check "7: no governor line" 1 'cpufreq governor'
gen notemp 's/^Temperature:.*/Temperature was read./'; run "$page"; check "7: temperature without value" 1 'recording the temperature'
gen nocli '/^Display clients/d'; run "$page"; check "7: no display clients" 1 'display clients'
gen noend '/^End state/d'; run "$page"; check "7: no end state" 1 'end state'

# (8) control
gen noctl; rm "$raw/control-run1.log"; run "$page"; check "8: no control" 1 'no control-run'
gen ctlnp '$a\
\
The control run is not possible on this board.'; rm "$raw/control-run1.log"; run "$page"; check "8: control not possible ok" 0 '^ok$'

# (9) privacy
ip=$(printf '%s.%s.%s.%s' 192 168 1 20)
gen ip "s/^Differences/Board at $ip. Differences/"; run "$page"; check "9: address" 1 'privacy: ipv4 found'

# (10) outcomes. A log of a run that composed nothing: the script refuses it.
outpage() { # case outcome
    gen "$1" '/^|/d'
    printf '\nOutcome: %s (synthetic).\n' "$2" >>"$page"
    rm "$raw"/rotate-run*
}
for o in 'not composed' 'lease refused' 'no flip timestamp'; do
    outpage out "$o"
    echo 'error: synthetic refusal' >"$raw/rotate-run1.log"
    run "$page"; check "10: $o, one log, ok" 0 '^ok$'
    rm "$raw"/*.log
    run "$page"; check "10: $o, no log" 1 'no raw log'
done
outpage flip 'no flip timestamp'
cp "$src" "$raw/rotate-run1.log"
run "$page"; check "10: no flip, composed log without metrics" 1 'run has no metrics file'
cp "$work/metrics" "$raw/rotate-run1-metrics.txt"
run "$page"; check "10: no flip, blend rows still required" 1 'no table'
{
    printf '\n| log | metric | n | of | median | p95 | max |\n|---|---|---|---|---|---|---|\n'
    sed -n 's/^STAT metric=\(blend_us\|commit_minus_blend_us\) n=\(.*\) of=\(.*\) median=\(.*\) p95=\(.*\) max=\(.*\)$/| rotate-run1 | \1 | \2 | \3 | \4 | \5 | \6 |/p' "$work/metrics"
} >>"$page"
run "$page"; check "10: no flip, flip rows skipped" 0 '^ok$'
gen noout; rm "$raw"/rotate-run[2-5]*; run "$page"; check "10: without Outcome line 5 runs needed" 1 'no set has 5 runs'

# (11) bench-run<N>.log is a bench reference, not a presented run
benchlogs() { # raw-directory
    for i in 1 2 3 4 5; do
        printf 'PRECOMPOSE-BENCH v1 synthetic\nBENCH-END cases=0\n' >"$1/bench-run$i.log"
    done
}
gen bench; benchlogs "$raw"; run "$page"; check "11: page with bench logs" 0 '^ok$'
gen benchonly '/^| rotate-run/d'; rm "$raw"/rotate-run*; benchlogs "$raw"
run "$page"; check "11: bench logs are not runs" 1 'no set has 5 runs'
gen benchframes; cp "$src" "$raw/bench-run1.log"
run "$page"; check "11: presented run named bench" 1 'bench-run1.log:[0-9]*: .*presented-frame records'

# (12) presented-modes pages. Synthetic logs, not board results: the fixture with
# the mode=, path= and overlay= fields of the new harness added by sed.
mname=presented-modes-synthetic-board-2026-12-31
mgood=$work/mgood
mkdir -p "$mgood/$mname"
sets='opinplace opdirect pminplace pmshadows1 pmshadows3'
modeof() { # set
    case $1 in
    opdirect*) mode=direct overlay=opaque ;;
    opinplace*) mode=in-place overlay=opaque ;;
    pminplace*) mode=in-place overlay=premultiplied ;;
    pmshadows1*) mode=shadow-s1 overlay=premultiplied ;;
    pmshadows3*) mode=shadow-s3 overlay=premultiplied ;;
    esac
}
mkset() { # raw-directory set runs
    modeof "$2"
    sed -e "/^compose /s/\$/ mode=$mode path=$mode/" \
        -e "/^step /s/\$/ overlay=$overlay/" "$src" >"$work/mlog"
    python3 -I "$here/compose-latch-metrics.py" --refresh-us 16665 "$work/mlog" >"$work/mmetrics" || exit 2
    i=1
    while [ "$i" -le "$3" ]; do
        cp "$work/mlog" "$1/$2-run$i.log"
        cp "$work/mmetrics" "$1/$2-run$i-metrics.txt"
        i=$((i + 1))
    done
}
for s in $sets; do mkset "$mgood/$mname" "$s" 5; done
cp "$good/$name/control-run1.log" "$mgood/$mname/"
{
    sed '/^|/,$d' "$good/$name.md"
    echo 'Sets (synthetic, not board results): opinplace, opdirect, pminplace, pmshadows1, pmshadows3.'
} >"$mgood/$mname.md"
mgen() { # case [sed-script]
    rm -rf "${work:?}/$1"
    cp -r "$mgood" "$work/$1"
    page=$work/$1/$mname.md
    raw=$work/$1/$mname
    [ $# -lt 2 ] || { sed "$2" "$mgood/$mname.md" >"$page"; }
}
edit() { sed "$2" "$1" >"$work/edited" && cp "$work/edited" "$1"; } # file sed-script
remet() { python3 -I "$here/compose-latch-metrics.py" --refresh-us 16665 "$raw/$1.log" >"$raw/$1-metrics.txt"; }

run "$mgood/$mname.md"; check "12: good modes page, no STAT table" 0 '^ok$'
mgen mrows
{
    printf '\n| log | metric | n | of | median | p95 | max |\n|---|---|---|---|---|---|---|\n'
    sed -n 's/^STAT metric=blend_us n=\(.*\) of=\(.*\) median=\(.*\) p95=\(.*\) max=\(.*\)$/| opdirect-run1 | blend_us | \1 | \2 | \3 | \4 | \5 |/p' "$raw/opdirect-run1-metrics.txt"
} >>"$page"
run "$page"; check "12: some matching rows ok" 0 '^ok$'
edit "$page" 's/^\(| opdirect-run1 | blend_us | 60 | 60 |\) 9060 /\1 9000 /'
run "$page"; check "12: wrong row" 1 'table says median=9000'
mgen mdate '1s/2026-12-31/2026-12-30/'; run "$page"; check "12: title date" 1 'title has no date'
mgen mname; mv "$page" "$work/mname/presented-modes-x.md"; run "$work/mname/presented-modes-x.md"; check "12: file name" 1 'presented-modes-<board>'
mgen mgov '/^Governor/d'; run "$page"; check "12: governor" 1 'cpufreq governor'
mgen mnever 's/never counts toward/counts toward/'; run "$page"; check "12: M1/M2/M3 sentence" 1 'never counts'
mgen mctl; rm "${raw:?}/control-run1.log"; run "$page"; check "12: control" 1 'no control-run'
mgen mip "s/^Differences/Board at $ip. Differences/"; run "$page"; check "12: privacy" 1 'privacy: ipv4 found'
mgen mmet; rm "${raw:?}/pmshadows1-run2-metrics.txt"; run "$page"; check "12: run without metrics" 1 'run has no metrics file'
mgen medit; edit "$raw/opdirect-run2-metrics.txt" 's/median=9060/median=9061/'; run "$page"; check "12: edited metrics" 1 'opdirect-run2-metrics.txt:[0-9]*: differs'

mgen mfour; rm "${raw:?}"/pmshadows3-run5*; run "$page"; check "12: four runs of a set" 1 'set pmshadows3 has 4 runs'
check "12: four runs, no full tag" 1 'no core tag has 5 runs'
mgen mmissing; rm "${raw:?}"/pmshadows3-run*; run "$page"; check "12: set missing" 1 'no core tag has 5 runs'
mgen mtags; rm "${raw:?}"/*-run[1-5]*
for s in $sets; do mkset "$raw" "${s}a76" 5; echo "Also ${s}a76." >>"$page"; done
cp "$good/$name/control-run1.log" "$raw/"
run "$page"; check "12: tagged sets" 0 '^ok$'
mkset "$raw" opinplacea55 2
run "$page"; check "12: short tagged set without line" 1 'set opinplacea55 has 2 runs'
check "12: tagged set not named" 1 'does not name the set opinplacea55'
echo 'Short set: opinplacea55' >>"$page"
run "$page"; check "12: short set line without reason" 1 'set opinplacea55 has 2 runs'
echo 'Short set: opinplacea55 because the session ended (synthetic).' >>"$page"
run "$page"; check "12: short set with reason" 0 '^ok$'
mgen msplit; rm "${raw:?}"/pmshadows3-run*; mkset "$raw" pmshadows3a55 5; echo 'Also pmshadows3a55.' >>"$page"
run "$page"; check "12: five sets split over tags" 1 'no core tag has 5 runs'
mgen mother; mkset "$raw" rotate 5; run "$page"; check "12: unknown set" 1 'set rotate is not one of'
mgen munnamed 's/, pmshadows3\././'; run "$page"; check "12: set not named" 1 'does not name the set pmshadows3'

mgen mmode; edit "$raw/opdirect-run1.log" 's/ mode=direct/ mode=in-place/'; remet opdirect-run1
run "$page"; check "12: wrong mode" 1 'opdirect-run1.log:[0-9]*: compose record has mode=in-place'
mgen mnomode; edit "$raw/opinplace-run1.log" 's/ mode=in-place//'; remet opinplace-run1
run "$page"; check "12: no mode" 1 'has mode=(none)'
mgen mnopath; edit "$raw/opinplace-run1.log" 's/ path=in-place//'; remet opinplace-run1
run "$page"; check "12: no path" 1 'no path='
mgen mover; edit "$raw/pminplace-run1.log" 's/ overlay=premultiplied/ overlay=opaque/'
run "$page"; check "12: wrong overlay" 1 'step record has overlay=opaque'
mgen mnoover; edit "$raw/opdirect-run1.log" 's/ overlay=opaque//'
run "$page"; check "12: no overlay" 1 'has overlay=(none)'
mgen mnostep; edit "$raw/opdirect-run1.log" '/^step /d'
run "$page"; check "12: no step record" 1 'run has no step record'
mgen mfell; edit "$raw/pmshadows1-run1.log" 's/ path=shadow-s1/ path=in-place/'; remet pmshadows1-run1
run "$page"; check "12: path differs" 1 'fell back'
echo 'The blender fell back to in place (synthetic).' >>"$page"
run "$page"; check "12: path differs, page says so" 0 '^ok$'

# the driver's --tag names: control<tag>-run<N>.log is a control
mgen mtctl; rm "${raw:?}/control-run1.log"
cp "$good/$name/control-run1.log" "$raw/controla76-run1.log"
cp "$good/$name/control-run1.log" "$raw/controla55-run1.log"
run "$page"; check "12: tagged control logs" 0 '^ok$'
mgen mtnoctl; rm "${raw:?}/control-run1.log"
run "$page"; check "12: no control log of any tag, no line" 1 'no control-run'
mgen mtother; rm "${raw:?}/control-run1.log"
cp "$good/$name/control-run1.log" "$raw/controla76-run1.log"
mkset "$raw" ctrla76 5; echo 'Also ctrla76.' >>"$page"
run "$page"; check "12: unknown set beside a tagged control" 1 'set ctrla76 is not one of'

mgen mout; rm "${raw:?}"/op* "${raw:?}"/pm*; echo 'error: synthetic refusal' >"$raw/opinplace-run1.log"
echo 'Outcome: not composed (synthetic).' >>"$page"
run "$page"; check "12: outcome, one log, ok" 0 '^ok$'

echo "$n cases, $fails failed"
[ "$fails" -eq 0 ]
