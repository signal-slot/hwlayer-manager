#!/bin/sh
# Self-test of check-rt1170-pages.sh. Run: sh scripts/check-rt1170-pages.test.sh
# Every fixture is SYNTHETIC, written here into a temporary directory: no board,
# no run, invented figures. Privacy-rule bad values are built at run time so no
# file holds an address. The checker runs under the shell named by $SH (sh).
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-rt1170-pages.sh
work=$(mktemp -d "${TMPDIR:-.}/crp-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0
n=0
run() { out=$("${SH:-sh}" "$chk" "$@" 2>&1); rc=$?; }
check() { # name want-rc want-pattern
    n=$((n + 1))
    if [ "$rc" -ne "$2" ] || { [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q -e "$3"; }; then
        echo "FAIL $1 (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "ok   $1"
    fi
}

bname=rt1170-board-session-2026-12-30.md
pname=rt1170-blend-bench-2026-12-30.md
mkdir -p "$work/good/rt1170-blend-bench"
board=$work/good/$bname
bench=$work/good/$pname
log=$work/good/rt1170-blend-bench/bench-synthetic.log

cat >"$board" <<'EOF'
# SYNTHETIC RT1170 board session, 2026-12-30

SYNTHETIC fixture, not a board run. **Portability and timing evidence only.** It
never counts toward M1 to M3, and the M3-06 third target stays the owner's
decision.

| fact | value | tag |
|---|---|---|
| board | SYNTHETIC-EVK | observed 2026-12-30 |
| revision | SYNTHETIC | observed 2026-12-30 |
| panel | none | observed 2026-12-30 |
| flash path | SYNTHETIC probe | observed 2026-12-30 |

Console: SYNTHETIC UART, not measured.
EOF

cat >"$log" <<'EOF'
PRECOMPOSE-BENCH v1 date=2026-12-30T00:00:00Z soc=synthetic output=1920x1080 format=XR24 iterations=20
BENCH case=64x64-opaque-blend dst=64x64 src=64x64 covered=4096 path=blend ns_min=1 ns_median=2 ns_max=3
BENCH case=64x64-opaque-blend.dtcm dst=64x64 src=64x64 covered=4096 path=blend ns_min=1 ns_median=2 ns_max=3
BENCH-END cases=2
EOF

cat >"$bench" <<'EOF'
# SYNTHETIC RT1170 blend bench, 2026-12-30

SYNTHETIC fixture, invented figures. Portability or timing evidence only; it
never counts toward M1, M2 or M3. The M3-06 third target stays the owner's decision.

Core clock: 1 MHz (synthetic).

Log: [bench](rt1170-blend-bench/bench-synthetic.log).

```
PRECOMPOSE-BENCH v1 date=2026-12-30T00:00:00Z soc=synthetic output=1920x1080 format=XR24 iterations=20
```

| case names | memory |
|---|---|
| `<size>-<kind>-blend` | SDRAM |
| `.dtcm` | DTCM |

| case | dst | src | covered px | path | ns/frame median |
|---|---|---|---|---|---|
| 64x64-opaque-blend | 64x64 | 64x64 | 4096 | blend | 2 |
| `64x64-opaque-blend.dtcm` | 64x64 | 64x64 | 4096 | blend | 2 |
EOF

# gen <case> <file> <sed-script>: a copy of the good directory with one file edited
gen() {
    rm -rf "${work:?}/$1"
    cp -R "$work/good" "$work/$1"
    sed "$3" "$work/good/$2" >"$work/$1/$2"
    page=$work/$1/$2
    case $2 in *.log) page=$work/$1/$pname ;; esac
}
# bad <name> <file> <sed-script> <want-pattern> / good <name> <file> <sed-script>
bad() { gen case "$2" "$3"; run "$page"; check "$1" 1 "$4"; }
good() { gen case "$2" "$3"; run "$page"; check "$1" 0 '^ok$'; }

run "$board"; check "good board page" 0 '^ok$'
run "$bench"; check "good bench page" 0 '^ok$'
run "$board" "$bench"; check "both pages at once" 0 '^ok$'

for s in board bench; do
    if [ $s = board ]; then p=$bname; else p=$pname; fi
    bad "$s: title date differs" $p '1s/2026-12-30/2026-12-31/' ':1: title has no date'
    bad "$s: no title" $p '1d' 'no title line'
    bad "$s: no evidence-only statement" $p 's/evidence only/evidence/' 'evidence only'
    bad "$s: no never-counts statement" $p 's/never counts/counts/' 'never counts toward'
    bad "$s: no owner statement" $p "s/owner's/team's/" "owner's decision"
    ip=$(printf '%s.%s.%s.%s' 192 0 2 1)
    bad "$s: IPv4" $p "\$a\\
at $ip" 'IPv4 address found'
    bad "$s: *.local" $p "\$a\\
host x$(printf .local) up" '\.local found'
    tn=$(printf '.%s.%s' ts net)
    bad "$s: tailnet host name" $p "\$a\\
host x.y$tn up" 'tailnet host name found'
    bad "$s: tty path" $p "\$a\\
on /dev/$(printf tty)X" 'tty path found'
done

bad "board: no board line" $bname '/^| board /d;s/SYNTHETIC RT1170 board/SYNTHETIC RT1170/;s/not a board run/not a run/' 'naming the board tagged'
bad "board: no revision" $bname '/^| revision /d' 'naming the board revision'
bad "board: no panel" $bname '/^| panel /d' 'naming the panel'
bad "board: no flash path" $bname '/^| flash /d' 'naming the flash path'
bad "board: no console" $bname '/^Console/d' 'naming the console'
bad "board: fact without tag" $bname '/^| panel /s/observed 2026-12-30/seen/' 'naming the panel'
bad "board: observed without date" $bname '/^| panel /s/2026-12-30/today/' 'naming the panel'
good "board: fact not measured" $bname '/^| panel /s/observed 2026-12-30/not measured/'

bad "bench: no header" $pname '/^PRECOMPOSE-BENCH/d' "no 'PRECOMPOSE-BENCH v1' header"
bad "bench: no core clock" $pname '/^Core clock/d' 'core clock'
bad "bench: core clock without unit" $pname 's/1 MHz/996/' 'core clock'
good "bench: core clock in a table" $pname 's/^Core clock.*/| core clock used for ns | 1 Hz, from m7_root |/'
bad "bench: no summary table" $pname '/^| case |/,$d' 'no summary table'
bad "bench: row without memory" $pname '/^| case names/,/^| `.dtcm`/d' ":[0-9]*: case row '64x64-opaque-blend' names no memory"
bad "bench: the name alone is not a memory" $pname '/^| case names/,/^| `.dtcm`/d' "case row '64x64-opaque-blend.dtcm'"
bad "bench: table does not cover a name" $pname '/^| `.dtcm` |/d' "case row '64x64-opaque-blend.dtcm'"
bad "bench: mapping table names no memory" $pname 's/| DTCM |$/| on chip |/' "case row '64x64-opaque-blend.dtcm'"
good "bench: memory column on the row" $pname '/^| case names/,/^| `.dtcm`/d;s/| blend | 2 |$/| blend | OCRAM |/'
good "bench: exact names mapped" $pname 's/`<size>-<kind>-blend`/`64x64-opaque-blend`/'

bad "bench: linked log missing" $pname 's/bench-synthetic\.log/bench-none.log/' 'bench-none.log cannot be read'
bad "bench: reference-style link checked" $pname '$a\
[raw]: rt1170-blend-bench/bench-none.log' 'bench-none.log cannot be read'
bad "bench: log rejected by the summary" rt1170-blend-bench/bench-synthetic.log '/^BENCH-END/d' 'not accepted'
bad "bench: log without path=blend" rt1170-blend-bench/bench-synthetic.log 's/path=blend /path=blend+sync /' 'no path=blend case'
ip=$(printf '%s.%s.%s.%s' 192 0 2 1)
bad "bench: IPv4 in the linked log" rt1170-blend-bench/bench-synthetic.log "1s/\$/\\
# $ip/" 'bench-synthetic.log:2: IPv4 address found'

tn=$(printf '.%s.%s' ts net)
bad "bench: tailnet host name in the linked log" rt1170-blend-bench/bench-synthetic.log "1s/\$/\\
# x$tn/" 'bench-synthetic.log:2: tailnet host name found'

# 2027 dates, in the file name, the title, the tags and the log.
mkdir -p "$work/y2027/rt1170-blend-bench"
for p in "$bname" "$pname" rt1170-blend-bench/bench-synthetic.log; do
    sed 's/2026-12-30/2027-01-05/g' "$work/good/$p" \
        >"$work/y2027/$(printf '%s' "$p" | sed 's/2026-12-30/2027-01-05/')"
done
run "$work/y2027/rt1170-board-session-2027-01-05.md" "$work/y2027/rt1170-blend-bench-2027-01-05.md"
check "2027 dates" 0 '^ok$'

# Case names in the forms the merged benches write, each mapped to its memory by
# a report table row, as rt1170-blend-bench-report.py prints it.
names='64x64-premul100-blend 1920x1080-opaque-blend 960x540-premul25-blend+sync
64x64-opaque-blend.dtcm 256x256-premul25-blend.ocram 256x256-opaque-blend+sync.ocram
64x64-opaque-blend.code-itcm 64x64-opaque-blend+sync.ocram.code-itcm'
gen case "$pname" '/^| case names/,$d'
{
    printf '| case | overlay | dst mem | path |\n|---|---|---|---|\n'
    for c in $names; do printf '| %s | 64x64 | SDRAM | blend |\n' "$c"; done
    printf '\n| case | dst | path |\n|---|---|---|\n'
    for c in $names; do printf '| %s | 64x64 | blend |\n' "$c"; done
} >>"$page"
run "$page"; check "merged case names" 0 '^ok$'
printf '| 64x64-opaque-blend.unmapped | 64x64 | blend |\n' >>"$page"
run "$page"; check "unmapped case name" 1 "case row '64x64-opaque-blend.unmapped'"

cp "$board" "$work/page.md"
run "$work/page.md"; check "other file name" 1 'file name is neither'
run "$board" "$work/page.md"; check "one bad page of two" 1 'file name is neither'
run; check "no argument" 2 'usage'
run -x; check "option" 2 'usage'
run "$work/none.md"; check "unreadable" 2 'cannot read'

echo "$n checks, $fails failed"
[ "$fails" -eq 0 ]
