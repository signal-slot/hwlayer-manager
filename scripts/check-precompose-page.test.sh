#!/bin/sh
# Self-test of check-precompose-page.sh. Run: sh scripts/check-precompose-page.test.sh
# Privacy-rule bad cases are built at run time from the good fixture so no file holds an address.
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-precompose-page.sh
fx=$here/check-precompose-page-fixtures
name=board-regression-armadillo-x2-precompose-2026-12-30.md
good=$fx/good/$name
work=$(mktemp -d "${TMPDIR:-.}/cpp-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0
n=0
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
# gen <case> <sed-script>: edit the good page into $work/<case>/$name
gen() { mkdir -p "$work/$1"; sed "$2" "$good" >"$work/$1/$name"; page=$work/$1/$name; }

run "$good"; check "good page" 0 '^ok$'
run "$fx/bad-title-date/$name"; check "title date differs" 1 'title has no date'
run "$fx/bad-missing-row/$name"; check "missing ROW A4" 1 'ROW A4'
gen dup '/^ROW A2 /p'; run "$page"; check "duplicate ROW A2" 1 'ROW A2.*found 2'
gen malf 's/ trace=PASS row=PASS$/ trace=PASS/;/^ROW A5/!b;'; run "$page"; check "ROW without row=" 1 'ROW A'
gen nonever 's/never counts toward/counts toward/'; run "$page"; check "no never-count sentence" 1 'never counts'
gen nohw 's/is not hardware composition/is fine/'; run "$page"; check "no not-hardware statement" 1 'not hardware composition'
gen nocap 's/, observed 2026-12-30\././'; run "$page"; check "caption without tag" 1 'caption has neither'
gen nm 's/, observed 2026-12-30\./: not measured./'; run "$page"; check "caption not measured ok" 0 '^ok$'
gen nocap2 '/^Table 1/d'; run "$page"; check "no caption" 1 'no blend-time table caption'
gen notab '/^|/d'; run "$page"; check "no table" 1 'no table with a blend'
gen badname 's/x/x/'; mv "$page" "$work/badname/page.md"; run "$work/badname/page.md"; check "bad file name" 1 'file name does not match'
ip=$(printf '%s.%s.%s.%s' 192 168 1 20)
gen ip "s/^A composed/Board at $ip. A composed/"; run "$page"; check "IPv4" 1 'IPv4 address found'
gen loc "s/^A composed/Host x2$(printf .local) up. A composed/"; run "$page"; check "*.local" 1 '\.local found'
gen ts "s/^A composed/Host x2$(printf .ts.net) up. A composed/"; run "$page"; check "*.ts.net" 1 'ts.net found'
gen tty "s#^A composed#Console /dev/$(printf tty)USB0. A composed#"; run "$page"; check "/dev/tty" 1 'tty path found'

# The precompose-bench-<board>-<date>.md shape (docs/observed/).
bname=precompose-bench-synthetic-board-2026-12-30.md
bgood=$fx/good-bench/$bname
# bgen <case> <sed-script>: edit the good bench page into $work/<case>/$bname
bgen() { mkdir -p "$work/$1"; sed "$2" "$bgood" >"$work/$1/$bname"; page=$work/$1/$bname; }
run "$bgood"; check "bench: good page" 0 '^ok$'
run "$fx/bad-bench-title-date/$bname"; check "bench: second title date" 1 'second date 2026-12-29'
run "$fx/bad-bench-no-conditions/$bname"; check "bench: no governor line" 1 'cpufreq governor'
run "$fx/bad-bench-no-conditions/$bname"; check "bench: no temperature line" 1 'SoC temperature'
run "$fx/bad-bench-no-conditions/$bname"; check "bench: no mapping-attribute line" 1 'mapping attribute'
bgen bdate '1s/2026-12-30/2026-12-31/'; run "$page"; check "bench: title date differs" 1 'title has no date'
bgen bnever 's/never counts toward/counts toward/'; run "$page"; check "bench: no never-count sentence" 1 'never counts'
bgen bnorow '/^ROW /d'; run "$page"; check "bench: no ROW lines needed" 0 '^ok$'
bgen bcap 's/, 5 runs, observed 2026-12-30\././'; run "$page"; check "bench: caption without tag" 1 'caption has neither'
bgen bcapnm 's/, 5 runs, observed 2026-12-30\./: not measured./'; run "$page"; check "bench: caption not measured ok" 0 '^ok$'
bgen bnocap '/^Table 1/d'; run "$page"; check "bench: no caption" 1 'no blend-time table caption'
bgen bobs 's/observed 2026-12-30/seen/g'; run "$page"; check "bench: no observed tag" 1 "tag 'observed"
bgen binf 's/inferred/guessed/g'; run "$page"; check "bench: no inferred tag" 1 "tag 'inferred'"
bgen bnm 's/not measured/unknown/g'; run "$page"; check "bench: no not-measured tag" 1 "tag 'not measured'"
bgen bshadow '/^|.*shadow/d'; run "$page"; check "bench: no shadow in a table" 1 'path=shadow'
bgen bnodrm '/^|.*shadow/d;$a\
No DRM output: path=shadow and the other paths are not measured.'; run "$page"; check "bench: shadow not measured ok" 0 '^ok$'
bgen bgov 's/governor `ondemand` before and after; pinned `performance` for the runs, then restored/governor left alone/'
run "$page"; check "bench: governor without value" 1 'cpufreq governor'
bgen bgovnm 's/governor `ondemand` before and after; pinned `performance` for the runs, then restored/governor not measured/'
run "$page"; check "bench: governor not measured ok" 0 '^ok$'
bgen btemp 's/41.2 °C before, 47.9 °C after/read twice/'; run "$page"; check "bench: temperature without value" 1 'SoC temperature'
bgen bmap 's/the kernel does not expose it | not measured/see below | observed 2026-12-30/'; run "$page"; check "bench: mapping attribute without value" 1 'mapping attribute'
bgen bmapv 's/the kernel does not expose it | not measured/`write-combine` (from the kernel) | observed 2026-12-30/'; run "$page"; check "bench: mapping attribute value ok" 0 '^ok$'
bgen bip "s/^SYNTHETIC/Board at $ip. SYNTHETIC/"; run "$page"; check "bench: IPv4" 1 'IPv4 address found'
bgen bloc "s/^SYNTHETIC/Host b$(printf '.%s' local) up. SYNTHETIC/"; run "$page"; check "bench: mDNS host name" 1 'host name .* found'
bgen bupper 's/x/x/'; mv "$page" "$work/bupper/precompose-bench-Board-2026-12-30.md"
run "$work/bupper/precompose-bench-Board-2026-12-30.md"; check "bench: upper-case board name" 1 'file name does not match'
# The map and direct paths add no check: rows naming them pass, alone only with shadow 'not measured'.
rows='$a\
\
| line | median ms |\
| --- | --- |\
| 256x256 opaque map-unmap | 0.033 |\
| 256x256 opaque map-touch | 0.066 |\
| 256x256 opaque map | 0.098 |\
| 256x256 opaque direct | 1.311 |\
| 256x256 opaque direct-heapsrc | 0.328 |'
bgen bdirect "$rows"; run "$page"; check "bench: map and direct rows ok" 0 '^ok$'
bgen bdirectonly "/^|.*shadow/d;$rows"; run "$page"; check "bench: only map and direct rows" 1 'path=shadow'
bgen bdirectnm "/^|.*shadow/d;s/^The shadow path beats.*/path=shadow is not measured./;$rows"
run "$page"; check "bench: map and direct rows, shadow not measured ok" 0 '^ok$'
# A page that names shadow-frame: the fixture is the good bench page plus a one-frame section.
fgood=$fx/good-bench-frame/$bname
fgen() { mkdir -p "$work/$1"; sed "$2" "$fgood" >"$work/$1/$bname"; page=$work/$1/$bname; }
run "$fgood"; check "frame: good page" 0 '^ok$'
run "$fx/bad-bench-frame/$bname"; check "frame: no table line" 1 'no table line names it'
run "$fx/bad-bench-frame/$bname"; check "frame: no frame period" 1 "no 'frame period' line"
run "$fx/bad-bench-frame/$bname"; check "frame: no fit statement" 1 'which overlay sizes fit'
fgen fper 's/frame period is 16.667 ms/frame period is short/'; run "$page"; check "frame: period without number" 1 "no 'frame period' line"
fgen ffit '/fits the frame period for/d'; run "$page"; check "frame: fit statement removed" 1 'which overlay sizes fit'
fgen ffit2 's/fits the frame period for .*/is compared with the frame period of 16.667 ms./'; run "$page"; check "frame: no size said to fit" 1 'which overlay sizes fit'
fgen fnone 's/fits the frame period for .*/fits no overlay size in a frame period of 16.667 ms./'; run "$page"; check "frame: no size fits ok" 0 '^ok$'
fgen fnm 's/^The median total fits .*/The frame period is 16.667 ms; which sizes fit is not measured./'; run "$page"; check "frame: fit not measured ok" 0 '^ok$'
fgen ftab '/^|.*shadow-frame/d'; run "$page"; check "frame: table lines removed" 1 'no table line names it'
# shadow-frame-copysrc is a one-frame path: a page that names only it is judged the same.
cgen() { fgen "$1" "s/shadow-frame/shadow-frame-copysrc/g;$2"; }
cgen fcopy ''; run "$page"; check "frame: copysrc page ok" 0 '^ok$'
cgen fcopyrows '$a\
\
| line | median ms |\
| --- | --- |\
| 256x256 opaque shadow-frame-copysrc-source | 0.8 |\
| 256x256 opaque shadow-frame-copysrc-blend | 1.5 |'; run "$page"; check "frame: copysrc part rows ok" 0 '^ok$'
cgen fcopytab '/^|.*shadow-frame/d'; run "$page"; check "frame: copysrc in no table" 1 'no table line names it'
cgen fcopyper 's/frame period is 16.667 ms/frame period is short/'; run "$page"; check "frame: copysrc without period" 1 "no 'frame period' line"
cgen fcopyfit '/fits the frame period for/d'; run "$page"; check "frame: copysrc without fit statement" 1 'which overlay sizes fit'
# A page with figures of a paced log (gap_us=<n>) names that gap in a table caption.
paced='$a\
\
Table 9: one-frame blend, paced: gap_us=2000, observed 2026-12-30.'
fgen fgap "$paced"; run "$page"; check "gap: caption names it" 0 '^ok$'
fgen fgapraw '$a\
\
The raw logs have gap_us=2000 in the header.'; run "$page"; check "gap: no caption names it" 1 'names gap_us=2000 but no table caption'
fgen fgap2 "$paced\\
gap_us=20000 was run too."; run "$page"; check "gap: second gap without caption" 1 'names gap_us=20000 but no table caption'
fgen fgapopt '$a\
\
A run with --gap-us is not measured.'; run "$page"; check "gap: only the option named ok" 0 '^ok$'

run; check "no argument" 2 'usage'
run "$work/none.md"; check "unreadable" 2 'cannot read'

echo "$n checks, $fails failed"
[ "$fails" -eq 0 ]
