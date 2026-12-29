#!/bin/sh
# Test of check-observed-metrics-layout.sh with inline fixtures.
here=$(cd "$(dirname "$0")" && pwd)
t=$(mktemp -d "${TMPDIR:-/tmp}/obslayout.XXXXXX") || exit 1
trap 'rm -rf "$t"' EXIT
fail=0
S=x-metrics-2027-01-02
mk() { # case nlogs link
    c=$t/$1
    mkdir -p "$c/$S"
    i=0
    while [ "$i" -lt "$2" ]; do
        : > "$c/$S/run-$i.log"
        i=$((i + 1))
    done
    if [ "$3" = 1 ]; then echo "[logs]($S/run-0.log)" > "$c/$S.md"; else echo page > "$c/$S.md"; fi
}
expect() { # case status text
    out=$(sh "$here/check-observed-metrics-layout.sh" "$t/$1")
    st=$?
    if [ "$st" -ne "$2" ] || ! printf '%s\n' "$out" | grep -qF "$3"; then
        echo "FAIL $1: status $st, want $2 and '$3'"
        printf '%s\n' "$out"
        fail=1
    fi
}
mk good 3 1
expect good 0 "OK $S.md"
mk gz3 0 1
for i in 1 2 3; do : > "$t/gz3/$S/run-$i.log.gz"; done
echo "[logs]($S/run-1.log.gz)" > "$t/gz3/$S.md"
expect gz3 0 "OK $S.md"
mk gz2 0 1
for i in 1 2; do : > "$t/gz2/$S/run-$i.log.gz"; done
echo "[logs]($S/run-1.log.gz)" > "$t/gz2/$S.md"
expect gz2 1 "need at least 3"
mk fewlogs 2 1
expect fewlogs 1 "need at least 3"
mk rest2 2 1
: > "$t/rest2/$S/restore.log"
expect rest2 1 "need at least 3"
mk rest3 3 1
: > "$t/rest3/$S/restore.log"
expect rest3 0 "restore.log present"
mk gzrest 0 1
for i in 1 2; do : > "$t/gzrest/$S/run-$i.log.gz"; done
: > "$t/gzrest/$S/restore.log"
expect gzrest 1 "need at least 3"
mk gzrest3 0 1
for i in 1 2 3; do : > "$t/gzrest3/$S/run-$i.log.gz"; done
: > "$t/gzrest3/$S/restore.log"
expect gzrest3 0 "restore.log present"
mk names 0 1
for n in run-dsi-1.log run2.log run-3.log.gz; do : > "$t/names/$S/$n"; done
expect names 0 "OK $S.md"
mk other 0 1
for n in kernel-messages.log run-1.check-cetrace.log run-1.log run-2.log; do : > "$t/other/$S/$n"; done
expect other 1 "holds 2 run log"
mk nolink 3 0
expect nolink 1 "does not link"
mk nodir 3 1
rm -rf "$t/nodir/$S"
expect nodir 1 "no directory"
O=x-metrics-2026-12-21
mkdir -p "$t/removed"
echo page > "$t/removed/$O.md"
expect removed 0 "OK $O.md: $O/ removed from the repository"
mk orphan 3 1
mkdir "$t/orphan/y-metrics-2026-01-03"
expect orphan 1 "has no page"
nr() { # case reason evidence
    c=$t/$1
    mkdir -p "$c/$S"
    [ "$3" = 1 ] && echo 'board in use' > "$c/$S/ps.txt"
    printf 'Session: not run (%s)\n\n[evidence](%s/ps.txt)\n' "$2" "$S" > "$c/$S.md"
}
nr notrun 'board in use (jog)' 1
expect notrun 0 "NOT-RUN $S.md: board in use (jog)"
nr notrundot 'board in use' 1
printf 'Session: not run (board in use).\n[evidence](%s/ps.txt)\n' "$S" > "$t/notrundot/$S.md"
expect notrundot 0 "NOT-RUN $S.md: board in use"
nr noreason '' 1
expect noreason 1 "empty reason"
nr blankreason '  ' 1
expect blankreason 1 "empty reason"
nr ranlogs 'board in use' 1
: > "$t/ranlogs/$S/run-1.log"
expect ranlogs 1 "holds 1 run log"
nr ranlogs3 'board in use' 1
for i in 1 2 3; do echo x > "$t/ranlogs3/$S/run-$i.log.gz"; done
expect ranlogs3 1 "holds 3 run log"
nr noevidence 'board in use' 0
expect noevidence 1 "no non-empty file"
nr emptyevidence 'board in use' 0
: > "$t/emptyevidence/$S/ps.txt"
expect emptyevidence 1 "no non-empty file"
nr nrnolink 'board in use' 1
echo 'Session: not run (board in use)' > "$t/nrnolink/$S.md"
expect nrnolink 1 "does not link"
nr nrnodir 'board in use' 1
rm -rf "$t/nrnodir/$S"
expect nrnodir 1 "no directory"
mkdir -p "$t/nrold"
echo 'Session: not run (board in use)' > "$t/nrold/$O.md"
expect nrold 1 "no directory"
nr midline 'board in use' 1
printf 'Note: Session: not run (board in use)\n[evidence](%s/ps.txt)\n' "$S" > "$t/midline/$S.md"
expect midline 1 "need at least 3"
mkdir "$t/empty"
expect empty 0 NONE
[ "$fail" -eq 0 ] && echo "all passed"
exit $fail
