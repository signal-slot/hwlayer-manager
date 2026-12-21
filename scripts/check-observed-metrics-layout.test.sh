#!/bin/sh
# Test of check-observed-metrics-layout.sh with inline fixtures.
here=$(cd "$(dirname "$0")" && pwd)
t=$(mktemp -d "${TMPDIR:-/tmp}/obslayout.XXXXXX") || exit 1
trap 'rm -rf "$t"' EXIT
fail=0
S=x-metrics-2026-01-02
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
mk removed 3 1
rm -rf "$t/removed/$S"
printf '# x\n\n> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history.\n' > "$t/removed/$S.md"
expect removed 0 "OK $S.md: $S/ removed from the repository"
mk removedother 3 1
rm -rf "$t/removedother/$S"
printf '# x\n\n> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository.\n' > "$t/removedother/$S.md"
expect removedother 1 "no directory"
mk orphan 3 1
mkdir "$t/orphan/y-metrics-2026-01-03"
expect orphan 1 "has no page"
mkdir "$t/empty"
expect empty 0 NONE
[ "$fail" -eq 0 ] && echo "all passed"
exit $fail
