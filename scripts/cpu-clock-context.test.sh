#!/bin/sh
# Self-test for cpu-clock-context.sh using a fake sysfs tree.
here=$(cd "$(dirname "$0")" && pwd)
s=$here/cpu-clock-context.sh
t=$(mktemp -d) || exit 1
trap 'rm -rf "$t"' EXIT
fail=0
chk() { grep -qxF "$2" "$1" || { echo "FAIL: missing '$2'"; fail=1; }; }

c=$t/sys/devices/system/cpu
mkdir -p "$c/cpu0/cpufreq" "$c/cpu1" "$t/sys/class/thermal/thermal_zone0" "$t/sys/class/thermal/thermal_zone1"
echo schedutil > "$c/cpu0/cpufreq/scaling_governor"
echo 1500000 > "$c/cpu0/cpufreq/scaling_cur_freq"
echo 600000 > "$c/cpu0/cpufreq/cpuinfo_min_freq"
# cpu0 max missing; cpu1 has no cpufreq at all
echo cpu-thermal > "$t/sys/class/thermal/thermal_zone0/type"
echo 48000 > "$t/sys/class/thermal/thermal_zone0/temp"
# zone1: no type, no temp

sh "$s" --sysfs "$t/sys" > "$t/out" || { echo "FAIL: exit status"; fail=1; }
head -1 "$t/out" | grep -Eq '^# date: [0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}Z$' || { echo "FAIL: date line"; fail=1; }
chk "$t/out" "CONTEXT cpu0.governor=schedutil"
chk "$t/out" "CONTEXT cpu0.cur_freq_kHz=1500000"
chk "$t/out" "CONTEXT cpu0.min_freq_kHz=600000"
chk "$t/out" "CONTEXT cpu0.max_freq_kHz=not available"
chk "$t/out" "CONTEXT cpu1.governor=not available"
chk "$t/out" "CONTEXT thermal.cpu-thermal.temp_mC=48000"
chk "$t/out" "CONTEXT thermal.thermal_zone1.temp_mC=not available"

# empty tree: never an error
mkdir "$t/empty"
sh "$s" --sysfs "$t/empty" > "$t/out2" || { echo "FAIL: empty exit"; fail=1; }
chk "$t/out2" "CONTEXT cpu=not available"
chk "$t/out2" "CONTEXT thermal=not available"

sh "$s" --bogus >/dev/null 2>&1
[ $? = 2 ] || { echo "FAIL: bad option"; fail=1; }
if grep -n '> */sys' "$s"; then echo "FAIL: redirect into /sys"; fail=1; fi

[ $fail = 0 ] && echo "cpu-clock-context.test.sh: ok"
exit $fail
