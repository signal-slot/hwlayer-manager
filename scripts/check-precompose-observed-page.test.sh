#!/bin/sh
# Self-test for check-precompose-observed-page.sh. Synthetic pages in $TMPDIR.
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-precompose-observed-page.sh
d=$(mktemp -d "${TMPDIR:-.}/cpop-test.XXXXXX") || exit 2
trap 'rm -rf "$d"' EXIT HUP INT TERM
fails=0

good() {
    cat <<'EOP'
# Board precompose fill/multi
observed 2026-12-26

Composed frames are non-milestone CPU blends, not hardware composition.
M1, M2 and M3 are not claimed.

| Row | Result |
|---|---|
| A1 | VERDICT pass |
| A2 | VERDICT pass |
| A3 | VERDICT pass |
| A4 | not run |
| A5 | VERDICT pass |
| A6 | VERDICT pass |
| fill | VERDICT pass |
EOP
}
name=board-precompose-fill-multi-2026-12-26.md

run() { # case expected-rc grep-substring file
    out=$(sh "$chk" "$4"); rc=$?
    case $out in *"$3"*) [ "$rc" -eq "$2" ] && { echo "pass $1"; return; } ;; esac
    echo "FAIL $1: rc=$rc out=$out"; fails=$((fails + 1))
}

good >"$d/$name"
run good 0 "CHECK no-secrets ok" "$d/$name"

good >"$d/board-precompose-fill-multi.md"
run nodate 1 "CHECK name-date FAIL" "$d/board-precompose-fill-multi.md"

mkdir "$d/a"; good | grep -v -i 'non-milestone' >"$d/a/$name"
run nostatement 1 "CHECK cpu-blend-statement FAIL" "$d/a/$name"

mkdir "$d/b"; good | grep -v '^observed' >"$d/b/$name"
run notag 1 "CHECK observed-tag FAIL" "$d/b/$name"

mkdir "$d/c"; good | grep -v '^| A3' >"$d/c/$name"
run missingrow 1 "A3(absent)" "$d/c/$name"

mkdir "$d/e"; good | sed 's/^| fill | VERDICT pass/| fill | ran/' >"$d/e/$name"
run noverdict 1 "fill(no VERDICT or not run)" "$d/e/$name"

mkdir "$d/f"; { good; echo "M2 is met on this board."; } >"$d/f/$name"
run m2met 1 "CHECK no-milestone-claim FAIL" "$d/f/$name"

# Fixture strings are built here so this file stays clean.
usb=USB; w=w
mkdir "$d/g"; { good; echo "Serial console on /dev/tty${usb}0 pass${w}ord: hunter2"; } >"$d/g/$name"
run secrets 1 "CHECK no-secrets FAIL" "$d/g/$name"

# precompose-bench shape
bench() {
    cat <<'EOP'
# Board precompose bench
observed 2026-12-27

Composed frames are non-milestone CPU blends, not hardware composition.

| path | blend+sync ms |
|---|---|
| shadow blend+sync | 4.2 |
| heap blend | 3.9 |
EOP
}
bname=precompose-bench-board-1-2026-12-27.md
mkdir "$d/h"; bench >"$d/h/$bname"
run benchgood 0 "CHECK bench-rows ok" "$d/h/$bname"
case $(sh "$chk" "$d/h/$bname") in *"CHECK rows"*) echo "FAIL benchgood-norows"; fails=$((fails + 1)) ;; *) echo "pass benchgood-norows" ;; esac

mkdir "$d/i"; bench | grep -v -i 'shadow' >"$d/i/$bname"
run benchnoshadow 1 "CHECK bench-rows FAIL" "$d/i/$bname"

mkdir "$d/j"; { bench | grep -v -i 'shadow'; echo "The shadow bench was not measured on this board."; } >"$d/j/$bname"
run benchnotmeasured 0 "CHECK bench-rows ok" "$d/j/$bname"

mkdir "$d/k"; bench >"$d/k/precompose-bench-board-today.md"
run benchwrongname 1 "CHECK name-date FAIL" "$d/k/precompose-bench-board-today.md"

mkdir "$d/l"; bench >"$d/l/precompose-bench-Bad_Board-2026-12-27.md"
run benchbadboard 1 "CHECK name-date FAIL" "$d/l/precompose-bench-Bad_Board-2026-12-27.md"

# A bench page whose tables use the one-frame path names.
mkdir "$d/m"; { bench | grep -v '^|'
cat <<'EOP'
| size | path | median ms |
|---|---|---|
| 256x256 | shadow-frame-refresh | 1.0 |
| 256x256 | shadow-frame-blend | 3.1 |
| 256x256 | shadow-frame-copy | 0.5 |
| 256x256 | shadow-frame | 4.6 |
| 256x256 | shadow-frame-heapsrc-blend | 1.5 |
| 256x256 | shadow-frame-heapsrc | 3.0 |
EOP
} >"$d/m/$bname"
run benchframepaths 0 "CHECK bench-rows ok" "$d/m/$bname"

# The same with only the lines of shadow-frame-copysrc, and without its blend line.
mkdir "$d/n" "$d/o"; { bench | grep -v '^|'
cat <<'EOP'
| size | path | median ms |
|---|---|---|
| 256x256 | shadow-frame-copysrc-refresh | 1.0 |
| 256x256 | shadow-frame-copysrc-source | 0.8 |
| 256x256 | shadow-frame-copysrc-blend | 1.5 |
| 256x256 | shadow-frame-copysrc-copy | 0.5 |
| 256x256 | shadow-frame-copysrc | 3.9 |
EOP
} >"$d/n/$bname"
run benchcopysrc 0 "CHECK bench-rows ok" "$d/n/$bname"
grep -v 'copysrc-blend' "$d/n/$bname" >"$d/o/$bname"
run benchcopysrcnoblend 1 "CHECK bench-rows FAIL" "$d/o/$bname"

sh "$chk" >/dev/null 2>&1; [ $? -eq 2 ] && echo "pass usage" || { echo "FAIL usage"; fails=$((fails + 1)); }

[ "$fails" -eq 0 ] && echo "all passed" || { echo "$fails failed"; exit 1; }
