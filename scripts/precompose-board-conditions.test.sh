#!/bin/sh
# Self-test of precompose-board-conditions.sh on a fake sysfs tree.
# Run: sh scripts/precompose-board-conditions.test.sh
here=$(cd "$(dirname "$0")" && pwd)
bc=$here/precompose-board-conditions.sh
work=$(mktemp -d "${TMPDIR:-.}/pbc-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1: $2"; fails=$((fails + 1)); }
expect() { # name text pattern
    if printf '%s\n' "$2" | grep -q -e "$3"; then ok "$1"; else bad "$1" "want /$3/ in: $2"; fi
}
mk() { # mk <root> <available-governors>
    p=$1/devices/system/cpu/cpufreq
    for i in 0 4; do
        mkdir -p "$p/policy$i"
        if [ "$i" = 0 ]; then echo "0 1 2 3" >"$p/policy$i/related_cpus"; else echo "4 5" >"$p/policy$i/related_cpus"; fi
        echo schedutil >"$p/policy$i/scaling_governor"
        echo "$2" >"$p/policy$i/scaling_available_governors"
        echo 1200000 >"$p/policy$i/scaling_cur_freq"
        echo 600000 >"$p/policy$i/scaling_min_freq"
        echo 1800000 >"$p/policy$i/scaling_max_freq"
    done
    for z in 0 1; do
        mkdir -p "$1/class/thermal/thermal_zone$z"
        echo "soc$z-thermal" >"$1/class/thermal/thermal_zone$z/type"
        echo "4${z}500" >"$1/class/thermal/thermal_zone$z/temp"
    done
}
gov() { cat "$1/devices/system/cpu/cpufreq/policy$2/scaling_governor"; }

# snapshot
r=$work/a; mk "$r" "conservative schedutil performance"
out=$(PBC_SYSFS=$r sh "$bc" snapshot); rc=$?
[ $rc -eq 0 ] && ok snapshot-rc || bad snapshot-rc $rc
expect snapshot-date "$out" '^date='
expect snapshot-related "$out" '^policy4.related_cpus=4 5$'
expect snapshot-gov "$out" '^policy0.scaling_governor=schedutil$'
expect snapshot-avail "$out" '^policy0.scaling_available_governors=conservative schedutil performance$'
expect snapshot-freq "$out" '^policy0.scaling_cur_freq=1200000$'
expect snapshot-minmax "$out" '^policy0.scaling_max_freq=1800000$'
expect snapshot-type "$out" '^thermal_zone1.type=soc1-thermal$'
expect snapshot-temp "$out" '^thermal_zone0.temp=40500$'
if printf '%s\n' "$out" | grep -q 'cpuinfo_cur_freq'; then bad snapshot-no-cpuinfo "printed"; else ok snapshot-no-cpuinfo; fi
echo 1300000 >"$r/devices/system/cpu/cpufreq/policy0/cpuinfo_cur_freq"
out=$(PBC_SYSFS=$r sh "$bc" snapshot)
expect snapshot-cpuinfo "$out" '^policy0.cpuinfo_cur_freq=1300000$'
if printf '%s\n' "$out" | grep -v '^[A-Za-z0-9_.]*=' | grep -q .; then bad snapshot-keyvalue "non key=value line"; else ok snapshot-keyvalue; fi

# pin / restore with performance available
out=$(PBC_SYSFS=$r sh "$bc" pin 5 "$work/st"); rc=$?
[ $rc -eq 0 ] && [ "$out" = "PIN performance" ] && ok pin-performance || bad pin-performance "rc=$rc $out"
[ "$(gov "$r" 4)" = performance ] && [ "$(gov "$r" 0)" = schedutil ] && ok pin-only-policy || bad pin-only-policy "$(gov "$r" 4) $(gov "$r" 0)"
out=$(PBC_SYSFS=$r sh "$bc" restore "$work/st"); rc=$?
[ $rc -eq 0 ] && [ "$out" = "RESTORE schedutil ok" ] && [ "$(gov "$r" 4)" = schedutil ] && ok restore || bad restore "rc=$rc $out"

# performance not available
r2=$work/b; mk "$r2" "conservative schedutil"
out=$(PBC_SYSFS=$r2 sh "$bc" pin 0 "$work/st2"); rc=$?
[ $rc -eq 0 ] && expect pin-unavailable "$out" '^PIN skipped' || bad pin-unavailable "rc=$rc $out"
[ "$(gov "$r2" 0)" = schedutil ] && ok pin-unavailable-unchanged || bad pin-unavailable-unchanged "$(gov "$r2" 0)"
out=$(PBC_SYSFS=$r2 sh "$bc" restore "$work/st2"); rc=$?
[ $rc -eq 0 ] && [ "$out" = "RESTORE schedutil ok" ] && ok restore-after-skip || bad restore-after-skip "rc=$rc $out"

# no policy for cpu
out=$(PBC_SYSFS=$r2 sh "$bc" pin 9 "$work/st3"); rc=$?
[ $rc -eq 0 ] && expect pin-nocpu "$out" '^PIN skipped' || bad pin-nocpu "rc=$rc $out"

# read-only governor file (chmod does not stop root, so skip then)
r3=$work/c; mk "$r3" "schedutil performance"
chmod 444 "$r3/devices/system/cpu/cpufreq/policy0/scaling_governor"
if [ ! -w "$r3/devices/system/cpu/cpufreq/policy0/scaling_governor" ]; then
    out=$(PBC_SYSFS=$r3 sh "$bc" pin 0 "$work/st4"); rc=$?
    [ $rc -eq 0 ] && expect pin-readonly "$out" '^PIN skipped' || bad pin-readonly "rc=$rc $out"
    [ "$(gov "$r3" 0)" = schedutil ] && ok pin-readonly-unchanged || bad pin-readonly-unchanged "$(gov "$r3" 0)"
else
    echo "skip pin-readonly (running as root)"
fi

# restore failure: governor file replaced by something unwritable/unverifiable
printf 'policy=%s\ngovernor=powersave\n' "$r3/devices/system/cpu/cpufreq/policy4" >"$work/st5"
chmod 444 "$r3/devices/system/cpu/cpufreq/policy4/scaling_governor"
if [ ! -w "$r3/devices/system/cpu/cpufreq/policy4/scaling_governor" ]; then
    out=$(PBC_SYSFS=$r3 sh "$bc" restore "$work/st5"); rc=$?
    [ $rc -eq 1 ] && [ "$out" = "RESTORE failed" ] && ok restore-failed || bad restore-failed "rc=$rc $out"
else
    echo "skip restore-failed (running as root)"
fi
out=$(sh "$bc" restore "$work/missing"); rc=$?
[ $rc -eq 1 ] && [ "$out" = "RESTORE failed" ] && ok restore-nostate || bad restore-nostate "rc=$rc $out"

# sample
PBC_SYSFS=$r sh "$bc" sample 1 1 "$work/samples" &
pid=$!
sleep 3
kill "$pid" 2>/dev/null
wait "$pid" 2>/dev/null
n=$(grep -c . "$work/samples")
[ "$n" -ge 2 ] && ok sample-lines || bad sample-lines "$n lines"
if grep -q -E '^[0-9]+ 1200000 40500 41500$' "$work/samples"; then ok sample-format; else bad sample-format "$(cat "$work/samples")"; fi

[ $fails -eq 0 ] && echo "all passed" || echo "$fails failed"
[ $fails -eq 0 ]
