#!/bin/sh
# Test for x2-session.sh. The "board" is this machine: a stub ssh runs the
# remote command locally (in a unique directory under /tmp that the session
# creates and must remove), with a fake sysfs/by-path tree and a fake /proc
# root for the display-state script. Needs only sh and coreutils.
here=$(cd "$(dirname "$0")" && pwd)
S=$here/x2-session.sh
base=$(mktemp -d "${TMPDIR:-/tmp}/x2session.XXXXXX") || exit 1
trap 'rm -rf "$base"' EXIT
fail=0
ok() { echo "ok   $1"; }
ng() { echo "FAIL $1"; fail=1; }

# stub ssh: log the command, run it like a remote shell would
cat > "$base/ssh" <<'EOF'
#!/bin/sh
[ "$1" = -q ] && shift
echo "ssh $*" >> "$STUB_LOG"
exec sh -c "$*"
EOF
chmod +x "$base/ssh"

fake=$base/fake
mkdir -p "$fake/dev/dri/by-path" "$fake/root/proc/sys/kernel/random"
touch "$fake/dev/dri/card0"
ln -s ../card0 "$fake/dev/dri/by-path/platform-display-subsystem-card"
echo aaaa > "$fake/root/proc/sys/kernel/random/boot_id"
echo 6.12.0 > "$fake/root/proc/sys/kernel/osrelease"
printf 'bin\n' > "$base/prog"
printf 'bin2\n' > "$base/prog2"

# More than one word, as in real use: the prefix must be split everywhere.
export X2_SSH="$base/ssh -q"
export X2_SESSION_SELECT_EXTRA="--dev $fake/dev"
export X2_SESSION_STATE_ARGS="--root $fake/root"
export STUB_LOG=$base/log

leftover() { ls -d /tmp/x2-session.?????? 2>/dev/null | wc -l; }
before_n=$(leftover)

run() { : > "$STUB_LOG"; sh "$S" --out "$base/out" "$@" > "$base/stdout" 2> "$base/stderr"; st=$?; }
line() { grep -n "$1" "$STUB_LOG" | head -n 1 | cut -d: -f1; }

# 1 happy path: order, substitution, no leftovers
run --bin "$base/prog" --bin "$base/prog2" -- sh -c 'echo "card=$1 dir=$2" > "$3"; test -x "$2/prog" && test -x "$2/prog2"' x '{card}' '{dir}' "$base/ran"
[ "$st" -eq 0 ] && ok happy-exit0 || ng "happy-exit0 ($st: $(cat "$base/stderr"))"
[ "$(cut -d' ' -f1 "$base/ran")" = "card=$fake/dev/dri/card0" ] && ok card-substituted || ng "card-substituted: $(cat "$base/ran" 2>&1)"
grep -q 'card1' "$STUB_LOG" && ng no-card1 || ok no-card1
a=$(line 'snapshot .*before.txt'); b=$(line 'drm-card-select.sh. --by-path .platform-display-subsystem-card'); c=$(line "cat > .*/prog'")
d=$(line "exec .*/ran"); e=$(line 'snapshot .*after.txt'); f=$(line 'compare'); g=$(line 'sh -s --'); h=$(line 'rmdir')
if [ -n "$a" ] && [ -n "$b" ] && [ -n "$c" ] && [ -n "$d" ] && [ -n "$e" ] && [ -n "$f" ] && [ -n "$g" ] && [ -n "$h" ] &&
   [ "$a" -lt "$b" ] && [ "$b" -lt "$c" ] && [ "$c" -lt "$d" ] && [ "$d" -lt "$e" ] && [ "$e" -lt "$f" ] && [ "$f" -lt "$g" ] && [ "$g" -lt "$h" ]; then
    ok order
else ng "order: $a $b $c $d $e $f $g $h"; fi
grep -q SAME "$base/stdout" && ok state-same || ng "state-same"
[ -s "$base/out/before.txt" ] && [ -s "$base/out/after.txt" ] && ok records-kept || ng records-kept
[ "$(leftover)" -eq "$before_n" ] && ok cleaned-happy || ng cleaned-happy

# 2 command fails: exit 1, cleanup still ran
run --bin "$base/prog" -- sh -c 'exit 7'
[ "$st" -eq 1 ] && ok cmd-fail-exit1 || ng "cmd-fail-exit1 ($st)"
grep -q 'status 7' "$base/stderr" && ok cmd-fail-reported || ng cmd-fail-reported
[ "$(line 'sh -s --')" ] && [ "$(leftover)" -eq "$before_n" ] && ok cleaned-on-failure || ng cleaned-on-failure

# 3 state differs after run: exit 4, reported, cleanup ran
run -- sh -c 'echo bbbb > "$1"' x "$fake/root/proc/sys/kernel/random/boot_id"
[ "$st" -eq 4 ] && ok diff-exit4 || ng "diff-exit4 ($st)"
grep -q DIFFERENT "$base/stdout" && ok diff-reported || ng diff-reported
[ "$(leftover)" -eq "$before_n" ] && ok cleaned-on-diff || ng cleaned-on-diff
echo aaaa > "$fake/root/proc/sys/kernel/random/boot_id"

# 4 card selection fails: exit 3, command never runs, cleanup ran
rm "$fake/dev/dri/by-path/platform-display-subsystem-card"
run --bin "$base/prog" -- sh -c 'echo ran > "$1"' x "$base/ran2"
[ "$st" -eq 3 ] && ok select-fail-exit3 || ng "select-fail-exit3 ($st)"
[ ! -e "$base/ran2" ] && ok cmd-not-run || ng cmd-not-run
[ "$(leftover)" -eq "$before_n" ] && ok cleaned-on-select-fail || ng cleaned-on-select-fail
ln -s ../card0 "$fake/dev/dri/by-path/platform-display-subsystem-card"

# 5 interrupt: TERM during the command still cleans up
: > "$STUB_LOG"
sh "$S" --out "$base/out" -- sh -c 'sleep 30' > /dev/null 2> "$base/stderr" &
pid=$!
n=0
while [ "$n" -lt 100 ] && ! grep -q 'exec' "$STUB_LOG" 2>/dev/null; do sleep 0.1; n=$((n + 1)); done
kill -TERM "$pid" 2>/dev/null
wait "$pid"; st=$?
sleep 1
pkill -f 'sleep 30' 2>/dev/null
[ "$st" -eq 143 ] && ok term-exit143 || ng "term-exit143 ($st)"
n=0
while [ "$n" -lt 50 ] && [ "$(leftover)" -ne "$before_n" ]; do sleep 0.1; n=$((n + 1)); done
[ "$(leftover)" -eq "$before_n" ] && ok cleaned-on-term || ng cleaned-on-term

# 6 usage
sh "$S" --bin "$base/prog" > /dev/null 2>&1; [ $? -eq 2 ] && ok usage-no-command || ng usage-no-command
X2_SSH= sh "$S" -- true > /dev/null 2>&1; [ $? -eq 2 ] && ok usage-no-x2ssh || ng usage-no-x2ssh
sh "$S" --bin "$base/missing" -- true > /dev/null 2>&1; [ $? -eq 2 ] && ok usage-missing-bin || ng usage-missing-bin

exit "$fail"
