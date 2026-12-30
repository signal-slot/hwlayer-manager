#!/bin/sh
# Self-test of m2scene-sampler.sh with a stub process named m2scene. Host only.
set -u
here=$(cd "$(dirname "$0")" && pwd)
TSH=${M2SCENE_SAMPLER_TEST_SH:-sh}
unset M2SCENE_SAMPLER_OUT M2SCENE_PROC_ROOT
tmp=$(mktemp -d "${TMPDIR:-/tmp}/m2scene-sampler-test.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() {
    echo "FAIL: $1"
    fail=1
}
has() { # name file pattern
    if grep -qE -e "$3" "$2"; then ok "$1"; else bad "$1 (missing: $3)"; fi
}

# A session directory as on a board.
s=$tmp/session
mkdir -p "$s/runs"
cp "$here/m2scene-sampler.sh" "$here/proc-sample.sh" "$here/board-metrics-run.sh" "$s/"
# comm of a "#!" script is its file name. The last ":" keeps sh from exec'ing sleep.
printf '#!/bin/sh\nsleep "${STUB_S:-1}"\n:\n' >"$s/m2scene"
printf '#!/bin/sh\nsleep 4\n:\n' >"$s/other"
chmod +x "$s/m2scene" "$s/other"

check_run() { # name proc hwm
    has "$1: adapter line" "$2" '^# adapter: sampled pid=[0-9]+ comm=m2scene$'
    p=$(sed -n 's/^# adapter: sampled pid=\([0-9]*\) .*/\1/p' "$2")
    has "$1: RUN uses that pid, 0.1 s" "$2" "^RUN label=[^ ]+ pid=$p interval_s=0.1 "
    has "$1: cpu" "$2" '^METRIC name=cpu_utime_ticks unit=ticks value=[0-9]+ t='
    has "$1: rss summary" "$2" '^METRIC name=rss_max_kib unit=KiB value=[1-9][0-9]* samples='
    has "$1: hwm line" "$3" '^HWM t=[0-9.]+ vmhwm_kib=[1-9][0-9]*$'
    n=$(grep -c '^HWM ' "$3")
    [ "$n" -ge 3 ] && ok "$1: several hwm samples ($n)" || bad "$1: hwm samples=$n"
}

# The PID given is the timeout wrapper: the m2scene child is sampled.
timeout 20 "$s/m2scene" &
w=$!
timeout 20 $TSH "$s/m2scene-sampler.sh" -p "$w" -i 1 -n 20 -l wrapped >"$tmp/wrapped.proc" 2>"$tmp/err"
rc=$?
wait "$w"
[ "$rc" -eq 0 ] && ok "wrapped exit 0" || bad "wrapped exit $rc"
check_run wrapped "$tmp/wrapped.proc" "$s/runs/wrapped.hwm"
# coreutils timeout runs the program as its child, busybox timeout execs it in
# place, so only the first has a wrapper PID to step past.
if [ -z "${M2SCENE_SAMPLER_TEST_SH:-}" ]; then
    grep -q "^# adapter: sampled pid=$w " "$tmp/wrapped.proc" &&
        bad "wrapped: sampled the wrapper" || ok "wrapped: sampled the child, not the wrapper"
fi
[ -s "$tmp/err" ] && { bad "wrapped stderr"; cat "$tmp/err"; } || ok "wrapped stderr empty"

# The PID given is m2scene itself.
"$s/m2scene" &
w=$!
timeout 20 $TSH "$s/m2scene-sampler.sh" -p "$w" -i 1 -n 20 -l direct >"$tmp/direct.proc" 2>/dev/null
wait "$w"
check_run direct "$tmp/direct.proc" "$s/runs/direct.hwm"
has "direct: same pid" "$tmp/direct.proc" "^# adapter: sampled pid=$w comm=m2scene\$"

# -n bounds proc-sample at 10 samples per second asked for.
STUB_S=3 "$s/m2scene" &
w=$!
timeout 20 $TSH "$s/m2scene-sampler.sh" -p "$w" -i 1 -n 1 -l bounded >"$tmp/bounded.proc" 2>/dev/null
wait "$w"
n=$(grep -c '^METRIC name=rss_kib' "$tmp/bounded.proc")
[ "$n" -eq 10 ] && ok "-n bound ($n)" || bad "-n bound samples=$n"

# No m2scene child: after the wait the given PID is sampled and named.
"$s/other" &
w=$!
timeout 20 $TSH "$s/m2scene-sampler.sh" -p "$w" -i 1 -n 20 -l other >"$tmp/other.proc" 2>/dev/null
wait "$w"
has "no m2scene: given pid kept" "$tmp/other.proc" "^# adapter: sampled pid=$w comm=other\$"

# A kernel without CONFIG_PROC_CHILDREN, simulated in a proc root for the
# lookup: the m2scene process is not a real child of the given PID, only the
# fake PPid line says so, so the result does not depend on the host kernel.
publish() { # root pid ppid comm
    mkdir -p "$1/$2"
    echo "$4" >"$1/$2/comm"
    printf 'Name:\t%s\nPPid:\t%s\n' "$4" "$3" >"$1/$2/status"
}
for case in missing empty late none; do
    root=$tmp/proc-$case
    mkdir "$root"
    "$s/other" &
    w=$!
    STUB_S=3 "$s/m2scene" &
    m=$!
    # Decoys: a parent PID that only starts with $w, and another child of $w.
    publish "$root" 999999901 "${w}1" m2scene
    publish "$root" 999999902 "$w" sleep
    if [ "$case" = empty ]; then
        mkdir -p "$root/$w/task/$w"
        : >"$root/$w/task/$w/children"
    fi
    case $case in
    missing | empty) publish "$root" "$m" "$w" m2scene ;;
    late) (sleep 0.5 && publish "$root" "$m" "$w" m2scene) & ;;
    esac
    M2SCENE_PROC_ROOT=$root timeout 20 $TSH "$s/m2scene-sampler.sh" -p "$w" -i 1 -n 2 -l "$case" >"$tmp/$case.proc" 2>/dev/null
    wait
    if [ "$case" = none ]; then
        has "no child at all: given pid and comm shown" "$tmp/$case.proc" "^# adapter: sampled pid=$w comm=other\$"
    else
        has "children file $case: m2scene found by PPid" "$tmp/$case.proc" "^# adapter: sampled pid=$m comm=m2scene\$"
    fi
done

# A children file that lists the child is used without any status file.
root=$tmp/proc-listed
"$s/other" &
w=$!
STUB_S=3 "$s/m2scene" &
m=$!
mkdir -p "$root/$w/task/$w" "$root/$m"
printf '%s ' "$m" >"$root/$w/task/$w/children"
echo m2scene >"$root/$m/comm"
M2SCENE_PROC_ROOT=$root timeout 20 $TSH "$s/m2scene-sampler.sh" -p "$w" -i 1 -n 2 -l listed >"$tmp/listed.proc" 2>/dev/null
wait
has "children file listed: used" "$tmp/listed.proc" "^# adapter: sampled pid=$m comm=m2scene\$"

# As used in a session: board-metrics-run.sh -s.
(cd "$s" && timeout 60 $TSH ./board-metrics-run.sh -b ./m2scene -o runs -r 2 -s ./m2scene-sampler.sh) >"$tmp/run.log" 2>&1
rc=$?
[ "$rc" -eq 0 ] && ok "runner exit 0" || { bad "runner exit $rc"; cat "$tmp/run.log"; }
for k in 1 2; do
    check_run "runner run-$k" "$s/runs/run-$k.proc" "$s/runs/run-$k.hwm"
done

# A variant set: M2SCENE_SAMPLER_OUT takes the .hwm files, runs/ stays as it was.
before=$(cd "$s/runs" && for f in *; do echo "== $f"; cat "$f"; done)
(cd "$s" && M2SCENE_SAMPLER_OUT=variant timeout 60 $TSH ./board-metrics-run.sh -b ./m2scene -o variant -r 2 -s ./m2scene-sampler.sh) >"$tmp/variant.log" 2>&1
rc=$?
[ "$rc" -eq 0 ] && ok "variant runner exit 0" || { bad "variant runner exit $rc"; cat "$tmp/variant.log"; }
for k in 1 2; do
    check_run "variant run-$k" "$s/variant/run-$k.proc" "$s/variant/run-$k.hwm"
done
after=$(cd "$s/runs" && for f in *; do echo "== $f"; cat "$f"; done)
[ "$before" = "$after" ] && ok "variant: runs/ untouched" || bad "variant: runs/ changed"

# Once more with busybox sh and busybox tools only.
if [ -z "${M2SCENE_SAMPLER_TEST_SH:-}" ]; then
    if command -v busybox >/dev/null 2>&1; then
        bb=$(command -v busybox)
        mkdir "$tmp/bb"
        for a in sh cat chmod cp cut date dirname getconf grep mkdir mktemp rm sed sleep timeout; do
            # getconf is not an applet everywhere; proc-sample.sh then assumes 100.
            "$bb" --list | grep -qx "$a" && ln -s "$bb" "$tmp/bb/$a"
        done
        if PATH=$tmp/bb M2SCENE_SAMPLER_TEST_SH="$tmp/bb/sh" "$tmp/bb/timeout" 120 "$tmp/bb/sh" "$here/m2scene-sampler.test.sh" >"$tmp/bb.log" 2>&1; then
            ok "busybox run"
        else
            bad "busybox run"
            cat "$tmp/bb.log"
        fi
    else
        echo "skip: busybox not installed"
    fi
fi

[ "$fail" -eq 0 ] && echo "all passed"
exit "$fail"
