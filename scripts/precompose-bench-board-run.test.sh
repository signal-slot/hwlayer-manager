#!/bin/sh
# Self-test of precompose-bench-board-run.sh on a fake sysfs tree with a stub
# harness. Runs the runner under sh, and under dash and busybox ash if present.
# Needs python3 (summariser check; INT case).
# Run: sh scripts/precompose-bench-board-run.test.sh
here=$(cd "$(dirname "$0")" && pwd)
runner=$here/precompose-bench-board-run.sh
work=$(mktemp -d "${TMPDIR:-.}/pbr-test.XXXXXX") || exit 2
work=$(cd "$work" && pwd)
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM
fails=0
sh_name=
ok() { echo "ok   $sh_name: $1"; }
bad() { echo "FAIL $sh_name: $1: $2"; fails=$((fails + 1)); }
check() { # name command...
    name=$1; shift
    if "$@"; then ok "$name"; else bad "$name" "$*"; fi
}
has() { grep -q -e "$2" "$1"; } # file pattern

# Fake tools. bin/ has a taskset that logs its use; nobin/ has none.
mkdir "$work/bin" "$work/nobin"
# path_of <tool>: the file on PATH. (`command -v` in busybox ash prints only the
# name of an applet.)
path_of() (
    IFS=:
    for dir in $PATH; do
        if [ -x "$dir/$1" ]; then echo "$dir/$1"; exit 0; fi
    done
    exit 1
)
for t in sh cat date sleep grep mkdir mv dirname; do
    ln -s "$(path_of $t)" "$work/nobin/$t"
done
cat >"$work/bin/taskset" <<'EOF'
#!/bin/sh
echo "$1 $2" >>"$STUB_DIR/taskset.log"
shift 2
exec "$@"
EOF
chmod +x "$work/bin/taskset"

# Stub harness. STUB_FAIL=N: run N exits 7. STUB_HANG=N: run N sleeps.
# STUB_BREAK=1: makes the governor file impossible to restore.
cat >"$work/drm-harness" <<'EOF'
#!/bin/sh
n=0
[ -f "$STUB_DIR/count" ] && n=$(cat "$STUB_DIR/count")
n=$((n + 1))
echo $n >"$STUB_DIR/count"
echo "$*" >>"$STUB_DIR/args.log"
cat "$PBC_SYSFS/devices/system/cpu/cpufreq/policy0/scaling_governor" >>"$STUB_DIR/gov.log"
echo "stub stderr $n" >&2
if [ "${STUB_FAIL:-0}" = $n ]; then echo partial; exit 7; fi
if [ "${STUB_HANG:-0}" = $n ]; then
    echo $$ >"$STUB_DIR/hang.pid"
    exec sleep 60
fi
if [ -n "${STUB_BREAK:-}" ]; then
    g=$PBC_SYSFS/devices/system/cpu/cpufreq/policy0/scaling_governor
    rm "$g" && mkdir "$g"
fi
echo "PRECOMPOSE-BENCH v1 date=2026-01-01T00:00:0${n}Z soc=stub,soc output=1920x1080 format=XR24 iterations=10"
c=0
for path in shadow shadow-heapsrc shadow-refresh shadow-frame shadow-frame-heapsrc; do
    echo "BENCH case=c1 dst=1920x1080 src=640x360 covered=230400 path=$path ns_min=100 ns_median=$((200 + n)) ns_max=300"
    c=$((c + 1))
done
echo "BENCH-END cases=$c"
EOF
chmod +x "$work/drm-harness"

gov() { cat "$sys/devices/system/cpu/cpufreq/policy0/scaling_governor"; }
new() { # new <case>: fresh sysfs tree, stub state and output directory
    d=$work/$case_dir/$1
    sys=$d/sys; out=$d/out; STUB_DIR=$d/stub
    export STUB_DIR PBC_SYSFS="$sys"
    mkdir -p "$STUB_DIR" "$sys/devices/system/cpu/cpufreq/policy0" "$sys/class/thermal/thermal_zone0"
    echo "0 1" >"$sys/devices/system/cpu/cpufreq/policy0/related_cpus"
    echo schedutil >"$sys/devices/system/cpu/cpufreq/policy0/scaling_governor"
    echo "schedutil performance" >"$sys/devices/system/cpu/cpufreq/policy0/scaling_available_governors"
    echo 1200000 >"$sys/devices/system/cpu/cpufreq/policy0/scaling_cur_freq"
    echo soc-thermal >"$sys/class/thermal/thermal_zone0/type"
    echo 40500 >"$sys/class/thermal/thermal_zone0/temp"
}
run() { # run <runner options...>; uses $sh_cmd, sets rc
    PATH="$work/bin:$PATH" $sh_cmd "$runner" --harness "$work/drm-harness" --out "$out" \
        --interval 1 "$@" >"$d/stdout" 2>"$d/stderr"
    rc=$?
}

interrupted() { # interrupted <signal> <exit status>
    new "sig$1"
    export STUB_HANG=2
    # A background job of a script ignores INT, which the shell then cannot
    # trap; python3 resets it to the default before starting the runner.
    PATH="$work/bin:$PATH" python3 -I -c '
import os, signal, sys
signal.signal(signal.SIGINT, signal.SIG_DFL)
os.execvp(sys.argv[1], sys.argv[1:])' \
        $sh_cmd "$runner" --harness "$work/drm-harness" --out "$out" --label s \
        --cpu 0 --pin-governor >"$d/stdout" 2>"$d/stderr" &
    pid=$!
    n=0
    while [ ! -s "$STUB_DIR/hang.pid" ] && [ $n -lt 30 ]; do sleep 1; n=$((n + 1)); done
    check "$1-pinned-during-run" [ "$(gov)" = performance ]
    kill -"$1" "$pid"
    wait "$pid"
    rc=$?
    unset STUB_HANG
    check "$1-exit" [ $rc -eq "$2" ]
    check "$1-governor-restored" [ "$(gov)" = schedutil ]
    check "$1-done" has "$out/s.DONE" "^status=signal-$1\$"
    check "$1-restore-ok" has "$out/s.DONE" '^restore=ok$'
    check "$1-earlier-log" has "$out/s-run1.log" '^BENCH-END'
    if kill -0 "$(cat "$STUB_DIR/hang.pid")" 2>/dev/null; then bad "$1-bench-stopped" "still running"; else ok "$1-bench-stopped"; fi
}

suite() {
    new normal
    run --label a.1 --runs 3 --cpu 1 --pin-governor -- --paths \
        shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc --soc stub,soc
    check normal-rc [ $rc -eq 0 ]
    check normal-done has "$out/a.1.DONE" '^status=ok$'
    check normal-runs-ok has "$out/a.1.DONE" '^runs_ok=3$'
    check normal-summariser python3 -I "$here/precompose-bench-runs.py" \
        "$out/a.1-run1.log" "$out/a.1-run2.log" "$out/a.1-run3.log" >"$d/table"
    check normal-stderr-apart has "$out/a.1-run3.err" '^stub stderr 3$'
    check normal-args has "$STUB_DIR/args.log" '^precompose-bench --paths shadow,.*-heapsrc --soc stub,soc$'
    check normal-affinity has "$out/a.1-meta.txt" '^affinity=taskset -c 1$'
    # busybox ash may run its own taskset applet instead of the one on PATH.
    if [ "$(PATH="$work/bin:$PATH" $sh_cmd -c 'command -v taskset')" = "$work/bin/taskset" ]; then
        check normal-taskset has "$STUB_DIR/taskset.log" '^-c 1$'
    else
        echo "skip $sh_name: normal-taskset (the shell has a built-in taskset)"
    fi
    check normal-pinned has "$STUB_DIR/gov.log" '^performance$'
    check normal-restored [ "$(gov)" = schedutil ]
    check normal-meta-exit has "$out/a.1-meta.txt" '^run3.exit=0$'
    check normal-meta-start has "$out/a.1-meta.txt" '^run1.start=20'
    check normal-before has "$out/a.1-snap-before.txt" 'scaling_governor=schedutil'
    check normal-after has "$out/a.1-snap-after.txt" 'scaling_governor=schedutil'
    check normal-sample has "$out/a.1-sample.txt" ' 1200000 40500$'

    # The same label again is refused and changes nothing; another label is not.
    cat "$out"/a.1* >"$d/first"
    run --label a.1 --runs 1
    check overwrite-rc [ $rc -eq 2 ]
    check overwrite-message has "$d/stderr" 'already holds logs'
    cat "$out"/a.1* >"$d/second"
    check overwrite-untouched cmp -s "$d/first" "$d/second"
    run --label b --runs 1
    check second-label [ $rc -eq 0 ]
    check default-not-pinned has "$out/b.DONE" '^restore=not-pinned$'
    echo x >"$out/c-run4.log"
    run --label c
    check overwrite-lone-log [ $rc -eq 2 ]

    new default
    run --label d
    check default-five-runs has "$out/d.DONE" '^runs_ok=5$'
    check default-never-pinned [ ! -e "$out/d-state.txt" ]

    new skip
    echo schedutil >"$sys/devices/system/cpu/cpufreq/policy0/scaling_available_governors"
    run --label k --runs 1 --cpu 0 --pin-governor
    check pin-skipped-rc [ $rc -eq 0 ]
    check pin-skipped-meta has "$out/k-meta.txt" '^pin=PIN skipped'

    new fail
    export STUB_FAIL=2
    run --label f --runs 4 --cpu 0 --pin-governor
    unset STUB_FAIL
    check fail-rc [ $rc -eq 1 ]
    check fail-done has "$out/f.DONE" '^status=run-failed$'
    check fail-meta has "$out/f-meta.txt" '^run2.exit=7$'
    check fail-earlier-log has "$out/f-run1.log" '^BENCH-END'
    check fail-stops [ ! -e "$out/f-run3.log" ]
    check fail-restored [ "$(gov)" = schedutil ]

    new broken
    export STUB_BREAK=1
    run --label r --runs 1 --cpu 0 --pin-governor
    unset STUB_BREAK
    check restore-failed-rc [ $rc -eq 3 ]
    check restore-failed-done has "$out/r.DONE" '^status=restore-failed$'

    interrupted TERM 143
    interrupted INT 130
    interrupted HUP 129

    new notaskset
    # busybox ash may offer its own taskset applet whatever PATH says.
    if PATH="$work/nobin" $sh_cmd -c 'command -v taskset' >/dev/null 2>&1; then
        echo "skip $sh_name: no-taskset (the shell has a built-in taskset)"
    else
        PATH="$work/nobin" $sh_cmd "$runner" --harness "$work/drm-harness" --out "$out" \
            --label n --runs 1 --cpu 0 >"$d/stdout" 2>"$d/stderr"
        rc=$?
        check no-taskset-rc [ $rc -eq 0 ]
        check no-taskset-meta has "$out/n-meta.txt" '^affinity=unpinned (no taskset)$'
    fi

    new usage
    run --label u --pin-governor
    check usage-pin-without-cpu [ $rc -eq 2 ]
    run --label ../u
    check usage-bad-label [ $rc -eq 2 ]
    run --label u --runs 0
    check usage-zero-runs [ $rc -eq 2 ]
}

for sh_name in sh dash busybox; do
    case $sh_name in
        busybox) sh_cmd="busybox ash" ;;
        *) sh_cmd=$sh_name ;;
    esac
    command -v "$sh_name" >/dev/null 2>&1 || { echo "skip $sh_name: not installed"; continue; }
    case_dir=$sh_name
    # A shell outside nobin/ must still be found there by the no-taskset case.
    [ "$sh_name" = sh ] || [ -e "$work/nobin/$sh_name" ] ||
        ln -s "$(path_of "$sh_name")" "$work/nobin/$sh_name"
    suite
done

[ $fails -eq 0 ] && echo "all passed" || echo "$fails failed"
[ $fails -eq 0 ]
