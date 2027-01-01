#!/bin/sh
# Self-test of presented-modes-board-run.sh with a fake harness and a fake sysfs
# tree. Runs the driver under sh, and under dash and busybox ash if present.
# Run: sh scripts/presented-modes-board-run.test.sh
here=$(cd "$(dirname "$0")" && pwd)
driver=$here/presented-modes-board-run.sh
work=$(mktemp -d "${TMPDIR:-.}/pmr-test.XXXXXX") || exit 2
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
same() { # name expected actual
    if [ "$2" = "$3" ]; then ok "$1"; else bad "$1" "want [$2] got [$3]"; fi
}

path_of() (
    IFS=:
    for dir in $PATH; do
        if [ -x "$dir/$1" ]; then echo "$dir/$1"; exit 0; fi
    done
    exit 1
)
# bin/ has a taskset that logs its use; nobin/ has none.
mkdir "$work/bin" "$work/nobin"
for t in sh cat date sleep grep mkdir mv cp rm rmdir sync mktemp dirname; do
    ln -s "$(path_of $t)" "$work/nobin/$t"
done
cat >"$work/bin/taskset" <<'EOF'
#!/bin/sh
echo "$1 $2" >>"$STUB_DIR/taskset.log"
shift 2
exec "$@"
EOF
chmod +x "$work/bin/taskset"

# Fake harness. STUB_FAIL=N: run N exits 7. STUB_HANG=N: run N sleeps.
cat >"$work/drm-harness" <<'EOF'
#!/bin/sh
n=0
[ -f "$STUB_DIR/count" ] && read -r n <"$STUB_DIR/count"
n=$((n + 1))
echo $n >"$STUB_DIR/count"
echo "$*" >>"$STUB_DIR/args.log"
cat "$PBC_SYSFS/devices/system/cpu/cpufreq/policy0/scaling_governor" >>"$STUB_DIR/gov.log"
# What is on storage while a run is going: nothing of this run.
ls "$STUB_OUT" >"$STUB_DIR/seen$n"
echo "stub stderr $n" >&2
echo "stub run $n"
if [ "${STUB_FAIL:-0}" = $n ]; then exit 7; fi
if [ "${STUB_HANG:-0}" = $n ]; then
    echo $$ >"$STUB_DIR/hang.pid"
    exec sleep 60
fi
echo "VERDICT rotate PASS"
EOF
chmod +x "$work/drm-harness"

gov() { cat "$sys/devices/system/cpu/cpufreq/policy0/scaling_governor"; }
new() { # new <case>: fresh sysfs tree, stub state, memory and output directory
    d=$work/$sh_name/$1
    sys=$d/sys; out=$d/out; mem=$d/mem
    STUB_DIR=$d/stub; STUB_OUT=$out
    export STUB_DIR STUB_OUT PBC_SYSFS="$sys"
    mkdir -p "$STUB_DIR" "$mem" "$sys/devices/system/cpu/cpufreq/policy0"
    echo "0 1" >"$sys/devices/system/cpu/cpufreq/policy0/related_cpus"
    echo schedutil >"$sys/devices/system/cpu/cpufreq/policy0/scaling_governor"
    echo "schedutil performance" >"$sys/devices/system/cpu/cpufreq/policy0/scaling_available_governors"
}
run() { # run <driver options...>; uses $sh_cmd, sets rc
    PATH="$work/bin:$PATH" $sh_cmd "$driver" --harness "$work/drm-harness" --out "$out" \
        --device /dev/dri/card9 --memdir "$mem" "$@" >"$d/stdout" 2>"$d/stderr"
    rc=$?
}
order() { # the set names of the meta file's runs, in order
    sed -n 's/^run=\([a-z0-9]*-run[0-9]*\) exit=.*/\1/p' "$1" | tr '\n' ' '
}

suite() {
    new order
    run --rounds 3 --controls 2 --frames 30 --tag a76 --cpu 1 --pin-governor --connector HDMI-A-1
    check order-rc [ $rc -eq 0 ]
    want="controla76-run1 opinplacea76-run1 opdirecta76-run1 pminplacea76-run1 pmshadows1a76-run1 pmshadows3a76-run1 controla76-run2 "
    want="${want}opdirecta76-run2 pminplacea76-run2 pmshadows1a76-run2 pmshadows3a76-run2 opinplacea76-run2 "
    want="${want}pminplacea76-run3 pmshadows1a76-run3 pmshadows3a76-run3 opinplacea76-run3 opdirecta76-run3 "
    same order "$want" "$(order "$out/metaa76.txt")"
    logs=0
    for stem in $want; do
        for s in log err before.txt after.txt; do
            [ -f "$out/$stem.$s" ] || bad log-names "missing $stem.$s"
        done
        logs=$((logs + 1))
    done
    same log-count "$logs" "$(ls "$out"/*.log | grep -c .)"
    same composed-args \
        "--device /dev/dri/card9 --connector HDMI-A-1 --source kernel-lease --planes= --precompose --blend-mode in-place --overlay opaque --frame-records --frames 30 rotate" \
        "$(sed -n 2p "$STUB_DIR/args.log")"
    same control-args \
        "--device /dev/dri/card9 --connector HDMI-A-1 --source master --frame-records --frames 30 rotate" \
        "$(sed -n 1p "$STUB_DIR/args.log")"
    for pair in direct:opaque in-place:premultiplied shadow-s1:premultiplied shadow-s3:premultiplied; do
        check "args-${pair%:*}-${pair#*:}" has "$STUB_DIR/args.log" \
            "--blend-mode ${pair%:*} --overlay ${pair#*:} "
    done
    check log-content has "$out/opinplacea76-run1.log" '^stub run 2$'
    check err-apart has "$out/opinplacea76-run1.err" '^stub stderr 2$'
    check snapshot has "$out/opinplacea76-run1.before.txt" 'scaling_governor=performance'
    if has "$STUB_DIR/seen2" '^opinplace'; then bad not-on-storage-during-run seen; else ok not-on-storage-during-run; fi
    check stored-after-run has "$STUB_DIR/seen2" '^controla76-run1.log$'
    check memory-emptied [ -z "$(ls "$mem")" ]
    check meta-affinity has "$out/metaa76.txt" '^affinity=taskset -c 1$'
    check done-ok has "$out/DONEa76" '^status=ok$'
    check done-count has "$out/DONEa76" '^runs_ok=17$'
    check pinned has "$STUB_DIR/gov.log" '^performance$'
    check restored [ "$(gov)" = schedutil ]
    run --tag a76
    check overwrite-refused [ $rc -eq 2 ]
    rm "$STUB_DIR/count"
    run --rounds 1 --tag a55
    check other-tag [ $rc -eq 0 ]

    new dry
    run --dry-run --rounds 2 --controls 1 --cpu 1 --pin-governor
    check dry-rc [ $rc -eq 0 ]
    check dry-creates-nothing [ ! -e "$out" ]
    check dry-runs-nothing [ ! -e "$STUB_DIR/count" ]
    grep drm-harness "$d/stdout" >"$d/dry"
    # Without --dry-run the fake harness gets exactly these arguments.
    run --rounds 2 --controls 1 --cpu 1 --pin-governor
    same dry-commands "$(sed 's/^.*drm-harness //; s/ >.*//' "$d/dry")" "$(cat "$STUB_DIR/args.log")"
    same dry-count 11 "$(grep -c '^taskset -c 1 ' "$d/dry")"

    new fail
    export STUB_FAIL=2
    run --rounds 2 --cpu 0 --pin-governor
    unset STUB_FAIL
    check fail-rc [ $rc -eq 1 ]
    check fail-meta has "$out/meta.txt" '^run=opdirect-run1 exit=7 '
    check fail-goes-on has "$out/opinplace-run2.log" '^VERDICT'
    check fail-done has "$out/DONE" '^status=run-failed$'
    check fail-counts has "$out/DONE" '^runs_failed=1$'
    check fail-others has "$out/DONE" '^runs_ok=9$'
    check fail-restored [ "$(gov)" = schedutil ]

    new term
    export STUB_HANG=2
    PATH="$work/bin:$PATH" $sh_cmd "$driver" --harness "$work/drm-harness" --out "$out" \
        --device /dev/dri/card9 --memdir "$mem" --cpu 0 --pin-governor >"$d/stdout" 2>"$d/stderr" &
    pid=$!
    n=0
    while [ ! -s "$STUB_DIR/hang.pid" ] && [ $n -lt 30 ]; do sleep 1; n=$((n + 1)); done
    check term-pinned-during-run [ "$(gov)" = performance ]
    kill -TERM "$pid"
    wait "$pid"
    rc=$?
    unset STUB_HANG
    check term-exit [ $rc -eq 143 ]
    check term-restored [ "$(gov)" = schedutil ]
    check term-done has "$out/DONE" '^status=signal-TERM$'
    check term-restore-ok has "$out/DONE" '^restore=ok$'
    check term-partial-log has "$out/opdirect-run1.log" '^stub run 2$'
    check term-memory-removed [ -z "$(ls "$mem")" ]
    if kill -0 "$(cat "$STUB_DIR/hang.pid")" 2>/dev/null; then bad term-harness-stopped running; else ok term-harness-stopped; fi

    new notaskset
    # busybox ash may offer its own taskset applet whatever PATH says.
    if PATH="$work/nobin" $sh_cmd -c 'command -v taskset' >/dev/null 2>&1; then
        echo "skip $sh_name: no-taskset (the shell has a built-in taskset)"
    else
        PATH="$work/nobin" $sh_cmd "$driver" --harness "$work/drm-harness" --out "$out" \
            --device /dev/dri/card9 --memdir "$mem" --rounds 1 --cpu 0 >"$d/stdout" 2>"$d/stderr"
        rc=$?
        check no-taskset-rc [ $rc -eq 0 ]
        check no-taskset-meta has "$out/meta.txt" '^affinity=unpinned (no taskset)$'
    fi

    new usage
    run --pin-governor
    check usage-pin-without-cpu [ $rc -eq 2 ]
    run --tag A76
    check usage-bad-tag [ $rc -eq 2 ]
    run --rounds 0
    check usage-zero-rounds [ $rc -eq 2 ]
}

for sh_name in sh dash busybox; do
    case $sh_name in
        busybox) sh_cmd="busybox ash" ;;
        *) sh_cmd=$sh_name ;;
    esac
    command -v "$sh_name" >/dev/null 2>&1 || { echo "skip $sh_name: not installed"; continue; }
    # A shell outside nobin/ must still be found there by the no-taskset case.
    [ "$sh_name" = sh ] || [ -e "$work/nobin/$sh_name" ] ||
        ln -s "$(path_of "$sh_name")" "$work/nobin/$sh_name"
    suite
done

[ $fails -eq 0 ] && echo "all passed" || echo "$fails failed"
[ $fails -eq 0 ]
