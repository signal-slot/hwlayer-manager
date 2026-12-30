#!/bin/sh
# Stub-only test of board-metrics-run.sh. Runs no real m2scene, no cargo.
here=$(cd "$(dirname "$0")" && pwd)
run=$here/board-metrics-run.sh
t=$(mktemp -d) || exit 1
sf=$(mktemp /tmp/bmr-test-state.XXXXXX) || exit 1
trap 'rm -rf "$t" "$sf"' EXIT
fail=0
unset M2SCENE_PROC_ROOT
ck() { if eval "$1"; then :; else echo "FAIL: $2"; fail=1; fi; }

cat > "$t/stub" <<'S'
#!/bin/sh
echo "CETRACE v=1 ev=validate t=1 at=1"
echo "CETRACE v=1 ev=commit t=2 at=2"
echo "CETRACE v=1 ev=latched t=3 at=3"
echo "RESULT committed=1 latched=1 dropped=0 timeouts=0"
[ -n "$STUB_SLEEP" ] && exec sleep "$STUB_SLEEP"
exit "${STUB_EXIT:-0}"
S
cat > "$t/sampler" <<'S'
#!/bin/sh
pid=; n=; i=; l=
while [ $# -gt 0 ]; do
    case $1 in
        -p) pid=$2 ;; -i) i=$2 ;; -n) n=$2 ;; -l) l=$2 ;; -r) ;;
        *) echo "stub sampler: bad option $1" >&2; exit 2 ;;
    esac
    shift 2
done
[ -n "$pid" ] && [ -n "$n" ] && [ -n "$l" ] || { echo "stub sampler: missing option" >&2; exit 2; }
[ -z "$GO" ] || : > "$GO"
echo "# date: 2026-01-01T00:00:00Z"
echo "RUN label=$l pid=$pid interval_s=${i:-1} clk_tck=100"
echo "METRIC stub pid=$pid n=$n"
S
chmod +x "$t/stub" "$t/sampler"

# 1: three successes
STUB_EXIT=0 timeout 30 sh "$run" -b "$t/stub" -o "$t/o1" -s "$t/sampler" -t 5; rc=$?
ck "[ $rc -eq 0 ]" "success rc=$rc"
for k in 1 2 3; do
    ck "grep -q '^# date: ' $t/o1/run-$k.log" "date in run-$k"
    ck "grep -q '^# cmd: ' $t/o1/run-$k.log" "cmd in run-$k"
    ck "grep -q '^RESULT' $t/o1/run-$k.log" "RESULT in run-$k"
    ck "[ -s $t/o1/run-$k.proc ]" "proc file $k"
    ck "head -n 1 $t/o1/run-$k.proc | grep -q '^# date: '" "proc date line $k"
    ck "grep -q '^RUN label=run-$k ' $t/o1/run-$k.proc" "proc label $k"
    ck "grep -q ' n=5\$' $t/o1/run-$k.proc" "proc -n from timeout $k"
done
ck "[ \$(wc -l < $t/o1/summary.txt) -eq 3 ]" "summary has 3 entries"

# 2: exit 2 stops after first run
STUB_EXIT=2 timeout 30 sh "$run" -b "$t/stub" -o "$t/o2" -s "$t/sampler" -t 5; rc=$?
ck "[ $rc -eq 2 ]" "exit2 rc=$rc"
ck "[ ! -e $t/o2/run-2.log ]" "no run 2"
ck "grep -q 'run 1: exit 2 (not DRM master; nothing stopped)' $t/o2/summary.txt" "exit2 summary"

# 3: timeout
STUB_SLEEP=20 timeout 30 sh "$run" -b "$t/stub" -o "$t/o3" -s "$t/sampler" -r 1 -t 1; rc=$?
ck "[ $rc -eq 124 ]" "timeout rc=$rc"
ck "grep -q 'run 1: exit 124' $t/o3/summary.txt" "timeout summary"

# Stub systemctl first on PATH; unit state lives in files under $t/sc.
# Files: u.<unit> holds the state, nostart.<unit> makes start a no-op.
mkdir -p "$t/bin" "$t/sc"
cat > "$t/bin/systemctl" <<'S'
#!/bin/sh
d=$SC_DIR
echo "$*" >> "$d/log"
op=$1; u=$2
case $op in
    is-active) st=$(cat "$d/u.$u" 2>/dev/null || echo inactive); echo "$st"
               [ "$st" = active ] ;;
    stop) echo inactive > "$d/u.$u" ;;
    start) [ -e "$d/nostart.$u" ] || echo active > "$d/u.$u" ;;
    *) exit 1 ;;
esac
S
chmod +x "$t/bin/systemctl"
PATH="$t/bin:$PATH"; export PATH
SC_DIR=$t/sc; export SC_DIR
guard=$here/display-guard.sh
resetsc() {
    rm -f "$t"/sc/*
    echo active > "$t/sc/u.weston-graphical-session.service"
    echo active > "$t/sc/u.seatd-weston.service"
}

# 4: default mode never calls systemctl
resetsc
STUB_EXIT=0 timeout 30 sh "$run" -b "$t/stub" -o "$t/o4" -s "$t/sampler" -r 1 -t 5; rc=$?
ck "[ $rc -eq 0 ]" "default rc=$rc"
ck "[ ! -e $t/sc/log ]" "default mode made no systemctl call"
ck "[ ! -e $t/o4/restore.log ]" "default mode has no restore.log"
ck "! grep -q display-guard $t/o4/summary.txt" "default summary has no display-guard line"

# 5: guarded success stops and restores both units in order
resetsc
STUB_EXIT=0 timeout 60 sh "$run" -g "$sf" -d "$guard" -b "$t/stub" -o "$t/o5" -s "$t/sampler" -r 2 -t 5; rc=$?
ck "[ $rc -eq 0 ]" "guarded rc=$rc"
ck "[ \$(grep -c '^stop ' $t/sc/log) -eq 2 ]" "units stopped once each (whole set)"
ck "[ \"\$(grep '^stop ' $t/sc/log | tr '\\n' ' ')\" = 'stop weston-graphical-session.service stop seatd-weston.service ' ]" "stop order"
ck "[ \"\$(grep '^start ' $t/sc/log | tr '\\n' ' ')\" = 'start seatd-weston.service start weston-graphical-session.service ' ]" "restore order reversed"
ck "grep -q '^is-active seatd-weston.service: active' $t/o5/restore.log" "is-active seatd line"
ck "grep -q '^is-active weston-graphical-session.service: active' $t/o5/restore.log" "is-active session line"
ck "grep -q 'DISPLAY-GUARD restored seatd-weston.service active' $t/o5/restore.log" "guard restore line logged"
ck "sed -n 1p $t/o5/summary.txt | grep -qx 'display-guard: stopped 2 unit(s)'" "stopped summary first"
ck "grep -qx 'display-guard: restore ok' $t/o5/summary.txt" "restore ok"
ck "[ \$(grep -c '^run ' $t/o5/summary.txt) -eq 2 ]" "two runs"

# 6: guarded, m2scene exit 2 still restores
resetsc
STUB_EXIT=2 timeout 60 sh "$run" -g "$sf" -d "$guard" -b "$t/stub" -o "$t/o6" -s "$t/sampler" -t 5; rc=$?
ck "[ $rc -eq 2 ]" "guarded exit2 rc=$rc"
ck "grep -q 'run 1: exit 2 (not DRM master; display units were stopped by -g)' $t/o6/summary.txt" "guarded exit2 text"
ck "! grep -q 'nothing stopped' $t/o6/summary.txt" "no 'nothing stopped' when guarded"
ck "[ ! -e $t/o6/run-2.log ]" "guarded exit2 skips run 2"
ck "grep -qx 'display-guard: restore ok' $t/o6/summary.txt" "exit2 restore ok"
ck "[ \"\$(cat $t/sc/u.seatd-weston.service)\" = active ]" "seatd active after exit2"

# 7: a unit that stays inactive gives exit 70
resetsc
: > "$t/sc/nostart.seatd-weston.service"
STUB_EXIT=0 timeout 90 sh "$run" -g "$sf" -d "$guard" -b "$t/stub" -o "$t/o7" -s "$t/sampler" -r 1 -t 5; rc=$?
ck "[ $rc -eq 70 ]" "restore failure rc=$rc"
ck "grep -qx 'display-guard: restore FAILED' $t/o7/summary.txt" "restore FAILED summary"
ck "grep -q '^is-active seatd-weston.service: inactive' $t/o7/restore.log" "inactive logged"

# 8: SIGTERM during a run still restores
resetsc
STUB_SLEEP=30 sh "$run" -g "$sf" -d "$guard" -b "$t/stub" -o "$t/o8" -s "$t/sampler" -r 1 -t 20 &
bp=$!
i=0
while [ ! -s "$t/o8/run-1.log" ] && [ $i -lt 50 ]; do sleep 0.2 2>/dev/null || sleep 1; i=$((i + 1)); done
sleep 1
kill -TERM "$bp" 2>/dev/null
wait "$bp"; rc=$?
ck "[ $rc -ne 0 ] && [ $rc -ne 124 ]" "sigterm rc=$rc"
ck "grep -qx 'display-guard: restore ok' $t/o8/summary.txt" "sigterm restore ok"
ck "[ \"\$(cat $t/sc/u.seatd-weston.service)\" = active ]" "seatd active after SIGTERM"
ck "[ \"\$(cat $t/sc/u.weston-graphical-session.service)\" = active ]" "session active after SIGTERM"


# 9: finding the m2scene child. A stub timeout on PATH plays the wrapper.
#   detached: m2scene is not a real child of the wrapper; only the PPid line in
#             a fake proc root says it is (kernel without CONFIG_PROC_CHILDREN,
#             whatever the host kernel is)
#   late:     the child starts 0.5 s after the wrapper
#   nochild:  the wrapper never starts it
mkdir "$t/wrap"
cat > "$t/wrap/timeout" <<'S'
#!/bin/sh
shift
case $MODE in
    detached) W=$$; export W; ("$@" &); sleep 3 ;;
    late) sleep 0.5; "$@" ;;
    nochild) # builtins only, so there is no child; alive until the sampler runs
        i=0
        while [ ! -e "$GO" ] && [ $i -lt 3000000 ]; do i=$((i + 1)); done ;;
esac
exit 0
S
cat > "$t/m2scene" <<'S'
#!/bin/sh
echo $$ > "$M2PID"
if [ -n "$W" ]; then
    mkdir -p "$FAKE/$$"
    echo m2scene > "$FAKE/$$/comm"
    sleep "${PUB_DELAY:-0}"
    printf 'PPid:\t%s\n' "$W" > "$FAKE/$$/status"
    if [ -n "$EMPTY" ]; then
        mkdir -p "$FAKE/$W/task/$W"
        : > "$FAKE/$W/task/$W/children"
    fi
fi
sleep 2
:
S
chmod +x "$t/wrap/timeout" "$t/m2scene"
M2PID=$t/m2.pid; export M2PID
GO=$t/go; export GO
realto=$(command -v timeout)

# find_case NAME MODE ENV...: one run with the stub sampler, output in $t/NAME.
find_case() {
    name=$1; mode=$2; shift 2
    rm -f "$M2PID" "$GO"
    env "$@" MODE="$mode" PATH="$t/wrap:$PATH" "$realto" 30 \
        sh "$run" -b "$t/m2scene" -o "$t/$name" -s "$t/sampler" -r 1 -t 5
    frc=$?
    ck "[ $frc -eq 0 ]" "$name rc=$frc"
}
found_child() { # name
    ck "grep -q \"^RUN label=run-1 pid=\$(cat $M2PID) \" $t/$1/run-1.proc" "$1: m2scene pid sampled"
    ck "! grep -q '^# runner:' $t/$1/run-1.proc" "$1: no runner note"
}

mkdir "$t/pm" "$t/pe" "$t/pl"
find_case missing detached FAKE="$t/pm" M2SCENE_PROC_ROOT="$t/pm"
found_child missing
find_case empty detached FAKE="$t/pe" M2SCENE_PROC_ROOT="$t/pe" EMPTY=1
found_child empty
find_case late-ppid detached FAKE="$t/pl" M2SCENE_PROC_ROOT="$t/pl" PUB_DELAY=0.5
found_child late-ppid
find_case late late
found_child late
find_case nochild nochild
ck "[ ! -e $M2PID ]" "nochild: m2scene did not run"
ck "grep -q '^# runner: no m2scene process found; sampler given pid=[0-9]* comm=timeout,' $t/nochild/run-1.proc" "nochild: wrapper figures marked"
ck "head -n 1 $t/nochild/run-1.proc | grep -q '^# date: '" "nochild: date line stays first"

[ $fail -eq 0 ] && echo "board-metrics-run.test.sh: ok"
exit $fail
