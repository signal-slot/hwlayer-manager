#!/bin/sh
# Self-test for cpu-governor-pin.sh using a fake sysfs tree under $TMPDIR.
here=$(cd "$(dirname "$0")" && pwd)
s=$here/cpu-governor-pin.sh
base=${TMPDIR:-$HOME}
case $base in /tmp|/tmp/*|/var/tmp|/var/tmp/*) echo "FAIL: TMPDIR must not be /tmp"; exit 1 ;; esac
t=$(mktemp -d "$base/govpin.XXXXXX") || exit 1
trap 'rm -rf "$t"' EXIT
fail=0
chk() { grep -qxF "$2" "$1" || { echo "FAIL: missing '$2' in $1"; sed 's/^/  | /' "$1"; fail=1; }; }
nochk() { ! grep -qF "$2" "$1" || { echo "FAIL: unexpected '$2'"; fail=1; }; }
ok() { [ "$1" = 0 ] || { echo "FAIL: $2 (status $1)"; fail=1; }; }

mk() { # mk DIR: two policies
    for n in 0 4; do
        d=$1/devices/system/cpu/cpufreq/policy$n
        mkdir -p "$d"
        echo schedutil > "$d/scaling_governor"
        echo "ondemand performance schedutil" > "$d/scaling_available_governors"
        echo 600000 > "$d/scaling_min_freq"
        echo 1800000 > "$d/scaling_max_freq"
        echo 1200000 > "$d/scaling_cur_freq"
        echo 408000 > "$d/cpuinfo_min_freq"
        echo 2400000 > "$d/cpuinfo_max_freq"
        echo "$n" > "$d/affected_cpus"
    done
}
snap() { (cd "$1" && for f in $(find . -type f | sort); do printf '%s=' "$f"; cat "$f"; done); }
g() { cat "$1/devices/system/cpu/cpufreq/policy$2/scaling_governor"; }

mk "$t/a"
# --- record
sh "$s" --sysfs "$t/a" record > "$t/out"; ok $? record
head -1 "$t/out" | grep -Eq '^# date: [0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}Z$' || { echo "FAIL: date line"; fail=1; }
chk "$t/out" "GOVERNOR policy0.governor=schedutil"
chk "$t/out" "GOVERNOR policy4.affected_cpus=4"
chk "$t/out" "GOVERNOR policy0.available_governors=ondemand performance schedutil"
chk "$t/out" "GOVERNOR policy0.cpuinfo_max_freq_kHz=2400000"
rm "$t/a/devices/system/cpu/cpufreq/policy4/scaling_cur_freq"
sh "$s" --sysfs "$t/a" record > "$t/out"
chk "$t/out" "GOVERNOR policy4.cur_freq_kHz=not available"
mkdir "$t/empty"
sh "$s" --sysfs "$t/empty" record > "$t/out"; ok $? record-empty
chk "$t/out" "GOVERNOR policy=not available"
mk "$t/a"

# --- pin + read-back, restore round trip
before=$(snap "$t/a")
sh "$s" --sysfs "$t/a" pin --state "$t/st" > "$t/out"; ok $? pin
chk "$t/out" "PIN ok policy0=performance"
chk "$t/out" "PIN ok policy4=performance"
[ "$(g "$t/a" 0)" = performance ] && [ "$(g "$t/a" 4)" = performance ] || { echo "FAIL: not pinned"; fail=1; }
[ "$(cat "$t/a/devices/system/cpu/cpufreq/policy0/scaling_min_freq")" = 600000 ] || { echo "FAIL: min changed"; fail=1; }
sh "$s" --sysfs "$t/a" restore --state "$t/st" > "$t/out"; ok $? restore
chk "$t/out" "RESTORE ok"
[ "$before" = "$(snap "$t/a")" ] || { echo "FAIL: round trip differs"; fail=1; }
# restore also repairs changed min/max
echo 1000 > "$t/a/devices/system/cpu/cpufreq/policy0/scaling_min_freq"
echo powersave > "$t/a/devices/system/cpu/cpufreq/policy0/scaling_governor"
echo "ondemand performance schedutil powersave" > "$t/a/devices/system/cpu/cpufreq/policy0/scaling_available_governors"
sh "$s" --sysfs "$t/a" restore --state "$t/st" > "$t/out"; ok $? restore2
[ "$(g "$t/a" 0)" = schedutil ] || { echo "FAIL: restore governor"; fail=1; }
mk "$t/a"

# --- governor not available
before=$(snap "$t/a")
sh "$s" --sysfs "$t/a" pin --governor turbo --state "$t/st" > "$t/out"; ok $? na
grep -q '^PIN not-allowed policy0: .*turbo' "$t/out" || { echo "FAIL: not-allowed line"; fail=1; }
[ "$before" = "$(snap "$t/a")" ] || { echo "FAIL: changed on not-available"; fail=1; }
sh "$s" --sysfs "$t/a" restore --state "$t/st" > "$t/out"; ok $? restore-after-na
chk "$t/out" "RESTORE ok"

# --- read-only file (chmod is ignored by root)
if [ "$(id -u)" != 0 ]; then
    chmod 444 "$t/a/devices/system/cpu/cpufreq/policy4/scaling_governor"
    before=$(snap "$t/a")
    sh "$s" --sysfs "$t/a" pin --state "$t/st" > "$t/out"; ok $? readonly
    chk "$t/out" "PIN not-allowed policy4: scaling_governor not writable"
    nochk "$t/out" "PIN ok"
    [ "$before" = "$(snap "$t/a")" ] || { echo "FAIL: changed with read-only"; fail=1; }
    sh "$s" --sysfs "$t/a" restore --state "$t/st" > "$t/out"; ok $? restore-after-ro
    chk "$t/out" "RESTORE ok"
    chmod 644 "$t/a/devices/system/cpu/cpufreq/policy4/scaling_governor"
else
    echo "note: running as root, read-only case skipped"
fi

# --- partial failure rolled back: fake sudo wrapper drops writes to policy4
mkdir "$t/bin"
cat > "$t/bin/fakesudo" <<'EOS'
#!/bin/sh
# fakesudo tee FILE: ignores writes to policy4, otherwise behaves like tee
case $2 in *policy4*) cat >/dev/null; exit 0 ;; esac
exec "$@"
EOS
chmod +x "$t/bin/fakesudo"
mk "$t/a"
before=$(snap "$t/a")
GOVERNOR_SUDO="$t/bin/fakesudo" sh "$s" --sysfs "$t/a" pin --state "$t/st" > "$t/out"
[ $? = 1 ] || { echo "FAIL: partial failure should exit 1"; fail=1; }
chk "$t/out" "PIN ok policy0=performance"
grep -q '^PIN fail policy4' "$t/out" || { echo "FAIL: no PIN fail"; fail=1; }
chk "$t/out" "PIN rolled-back policy0"
[ "$before" = "$(snap "$t/a")" ] || { echo "FAIL: not rolled back"; fail=1; }

# --- sudo prefix works for a good write
mk "$t/a"
GOVERNOR_SUDO="env" sh "$s" --sysfs "$t/a" pin --governor ondemand --state "$t/st" > "$t/out"; ok $? sudo-pin
chk "$t/out" "PIN ok policy0=ondemand"
sh "$s" --sysfs "$t/a" restore --state "$t/st" >/dev/null

# --- restore FAIL on a missing state file
sh "$s" --sysfs "$t/a" restore --state "$t/none" > "$t/out"
[ $? = 1 ] || { echo "FAIL: restore without state should be 1"; fail=1; }
grep -q '^RESTORE FAIL' "$t/out" || { echo "FAIL: no RESTORE FAIL"; fail=1; }

# --- kernel moves scaling_min_freq between record and restore: NOTE, no FAIL
mk "$t/a"
sh "$s" --sysfs "$t/a" pin --state "$t/st" > "$t/out"; ok $? kmove-pin
echo 1608000 > "$t/a/devices/system/cpu/cpufreq/policy4/scaling_min_freq"
sh "$s" --sysfs "$t/a" restore --state "$t/st" > "$t/out"; ok $? kmove-restore
nochk "$t/out" "RESTORE FAIL"
grep -q '^NOTE policy4 min_freq moved' "$t/out" || { echo "FAIL: no NOTE for moved min"; fail=1; }
chk "$t/out" "RESTORE ok"
[ "$(g "$t/a" 4)" = schedutil ] || { echo "FAIL: kmove governor"; fail=1; }
[ "$(cat "$t/a/devices/system/cpu/cpufreq/policy4/scaling_min_freq")" = 1608000 ] || { echo "FAIL: stale min written"; fail=1; }

# --- governor cannot be restored: RESTORE FAIL, exit 1
mk "$t/a"
sh "$s" --sysfs "$t/a" pin --state "$t/st" > "$t/out"; ok $? nores-pin
GOVERNOR_SUDO="$t/bin/fakesudo" sh "$s" --sysfs "$t/a" restore --state "$t/st" > "$t/out"
[ $? = 1 ] || { echo "FAIL: unrestorable governor should exit 1"; fail=1; }
chk "$t/out" "RESTORE FAIL policy4 governor"
nochk "$t/out" "RESTORE ok"
mk "$t/a"

# --- run: normal, failing CMD, SIGTERM
mk "$t/a"
before=$(snap "$t/a")
sh "$s" --sysfs "$t/a" run --state "$t/st" -- sh -c "cat $t/a/devices/system/cpu/cpufreq/policy0/scaling_governor > $t/seen" > "$t/out"
ok $? run-ok
[ "$(cat "$t/seen")" = performance ] || { echo "FAIL: CMD did not see pinned governor"; fail=1; }
[ "$before" = "$(snap "$t/a")" ] || { echo "FAIL: run did not restore"; fail=1; }

sh "$s" --sysfs "$t/a" run --state "$t/st" -- sh -c 'exit 7' > "$t/out"
[ $? = 7 ] || { echo "FAIL: run exit status is not CMD's"; fail=1; }
chk "$t/out" "RESTORE ok"
[ "$before" = "$(snap "$t/a")" ] || { echo "FAIL: not restored after failing CMD"; fail=1; }

sh "$s" --sysfs "$t/a" run --state "$t/st" -- sleep 30 > "$t/out" 2>&1 &
sp=$!
i=0
while [ "$(g "$t/a" 0)" != performance ] && [ $i -lt 100 ]; do sleep 0.1; i=$((i + 1)); done
[ "$(g "$t/a" 0)" = performance ] || { echo "FAIL: run never pinned"; fail=1; }
kill -TERM "$sp"
wait "$sp"; rc=$?
[ "$rc" = 143 ] || { echo "FAIL: SIGTERM status $rc, want 143"; fail=1; }
chk "$t/out" "RESTORE ok"
[ "$before" = "$(snap "$t/a")" ] || { echo "FAIL: not restored after SIGTERM"; fail=1; }

# --- usage and no writes into the real /sys
sh "$s" --bogus >/dev/null 2>&1
[ $? = 2 ] || { echo "FAIL: bad option"; fail=1; }
sh "$s" pin >/dev/null 2>&1
[ $? = 2 ] || { echo "FAIL: pin without --state"; fail=1; }
if grep -n '> */sys' "$s"; then echo "FAIL: redirect into /sys"; fail=1; fi

[ $fail = 0 ] && echo "cpu-governor-pin.test.sh: ok"
exit $fail
