#!/bin/sh
# Host test of am62p-gobit-sample.sh (with a fake devmem) and of
# am62p-gobit-stats.py (on synthetic traces). No device, no ssh, no network:
# nothing under /dev, /sys or a board is touched.
#
# Usage: sh scripts/am62p-gobit-sample.test.sh
# Exit: 0 all checks passed, 1 a check failed.
set -e
here=$(cd "$(dirname "$0")" && pwd)
stats=$here/am62p-gobit-stats.py
T=$(mktemp -d "${TMPDIR:-/tmp}/gobit.XXXXXX")
trap 'rm -rf "$T"' EXIT
mkdir "$T/bin" "$T/empty" "$T/sh"
SHBIN=$(command -v sh)
fails=0

fail() { echo "FAIL: $1" >&2; fails=$((fails + 1)); }
ok() { echo "pass $1"; }

# --- the sampler -----------------------------------------------------------

# The script checks -r /dev/mem; neutralise that check for the host run, as
# scripts/am62p-dss-regdump.test.sh does. Everything else is the file itself.
sed 's#\[ -r /dev/mem \]#true#' "$here/am62p-gobit-sample.sh" > "$T/sh/sample.sh"
# Force the clock, so the test does not depend on what the host has.
sed 's#GOSAMPLE_CLOCK:-auto#GOSAMPLE_CLOCK:-uptime#' \
    "$T/sh/sample.sh" > "$T/sh/sample-uptime.sh"
sed 's#GOSAMPLE_CLOCK:-auto#GOSAMPLE_CLOCK:-date#' \
    "$T/sh/sample.sh" > "$T/sh/sample-date.sh"

# A fake devmem whose value toggles the GO bit (bit 5) on every other call.
# Its own state file stands in for the register; the sampler never writes one.
# A function, because later checks replace $T/bin/devmem and need it back.
make_toggling() {
    cat > "$T/bin/devmem" <<'F'
#!/bin/sh
# Reads only: a third argument would be a write, and must never arrive.
[ $# -eq 2 ] || exit 2
[ "$2" = 32 ] || exit 2
case $1 in
  0x3020a004) ;;
  *) printf '0x%08x\n' "$1"; exit 0 ;;
esac
n=$(cat "$STATE" 2>/dev/null || echo 0)
n=$((n + 1))
echo "$n" > "$STATE"
# Even calls: GO clear. Odd calls: GO set.
if [ $((n % 2)) -eq 1 ]; then
    echo 0x00000021
else
    echo 0x00000001
fi
F
    chmod +x "$T/bin/devmem"
}
make_toggling
: > "$T/state"

out=$T/out.txt
STATE=$T/state PATH="$T/bin:$PATH" sh "$T/sh/sample.sh" 0x3020a004 12 > "$out" 2>"$T/err.txt"
[ -s "$out" ] || fail "sampler printed nothing"
lines=$(grep -c '^GOSAMPLE ' "$out")
[ "$lines" -eq 12 ] || fail "sampler printed $lines sample lines, want 12"
# Every line is the format the parser reads, and the stamps only move forward.
if ! grep -v '^GOSAMPLE ' "$out" | grep -q .; then
    ok "stdout holds only GOSAMPLE lines"
else
    fail "stdout holds a line that is not a GOSAMPLE line"
fi
if grep -v '^GOSAMPLE [0-9][0-9]* 0x[0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]$' "$out" | grep -q .; then
    fail "a line is not 'GOSAMPLE <ns> <0x8 hex>'"
else
    ok "every line is GOSAMPLE <ns> <0x8 hex>"
fi
# The stamps are ascending, so the parser keeps every sample.
st=$(python3 -I "$stats" "$out" 2>"$T/st-err.txt")
case $st in
    *"out-of-order=0"*) ok "stamps ascend" ;;
    *) fail "stamps do not ascend: $st" ;;
esac
case $st in
    *"samples=12"*) ok "all 12 samples parsed" ;;
    *) fail "samples not all parsed: $st" ;;
esac
# The toggling value gives set periods; with 12 samples there is at least one.
case $st in
    *"SETPERIODS periods="*) ok "SETPERIODS line present" ;;
    *) fail "no SETPERIODS line" ;;
esac
# Notes went to stderr, not into the trace.
grep -q 'am62p-gobit-sample:' "$T/err.txt" || fail "no note on stderr"

# A default address and count: no arguments at all.
out2=$T/out2.txt
STATE=$T/state PATH="$T/bin:$PATH" sh "$T/sh/sample.sh" > "$out2" 2>/dev/null
grep -q '^GOSAMPLE [0-9]* 0x00000021$' "$out2" || fail "default address is not VP0 CONTROL"
[ "$(grep -c '^GOSAMPLE ' "$out2")" -eq 4000 ] || fail "default count is not 4000"
ok "defaults: VP0 CONTROL, 4000 samples"

# The address the sampler reads by default is the one regdump.sh reads for
# VP0 CONTROL: its BASE_VP0 plus its OFF_VP_CONTROL. Read both files' defaults
# the same way, and compare with what a fake devmem is actually asked for.
regaddr=$(sed -n 's/^BASE_VP0=.*:-\(0x[0-9a-fA-F]*\)}.*/\1/p' \
    "$here/am62p-dss-regdump.sh" | head -n 1)
regoff=$(sed -n 's/^OFF_VP_CONTROL=.*:-\(0x[0-9a-fA-F]*\)}.*/\1/p' \
    "$here/am62p-dss-regdump.sh" | head -n 1)
want=$(printf '0x%x' $((regaddr + regoff)))
mkdir -p "$T/binrec"
cat > "$T/binrec/devmem" <<'F'
#!/bin/sh
echo "$1" >> "$RECORDED"
echo 0x00000001
F
chmod +x "$T/binrec/devmem"
RECORDED=$T/recorded.txt PATH="$T/binrec:$PATH" \
    sh "$T/sh/sample.sh" >/dev/null 2>&1 || true
got=$(head -n 1 "$T/recorded.txt" 2>/dev/null)
if [ -n "$regaddr" ] && [ -n "$regoff" ] && [ "$got" = "$want" ]; then
    ok "the default address matches am62p-dss-regdump.sh ($want)"
else
    fail "default address '$got', regdump says '$want' (base '$regaddr' offset '$regoff')"
fi

# The date clock path (a stamp in nanoseconds, ascending).
out3=$T/out3.txt
PATH="$T/bin:$PATH" sh "$T/sh/sample-date.sh" 0x3020a004 20 > "$out3" 2>/dev/null
[ "$(grep -c '^GOSAMPLE ' "$out3")" -eq 20 ] || fail "date clock printed no samples"
ok "date clock path runs"

# No read tool: SKIP, exit 0.
o=$(PATH="$T/empty" "$SHBIN" "$T/sh/sample.sh" 2>/dev/null) || fail "skip exit status"
case $o in
    "GOSAMPLE SKIP: "*) ok "no devmem: SKIP and exit 0" ;;
    *) fail "no SKIP line without a tool: $o" ;;
esac

# A tool that fails: SKIP, exit 0.
printf '#!/bin/sh\nexit 1\n' > "$T/bin/devmem"
o=$(PATH="$T/bin:$PATH" sh "$T/sh/sample.sh" 2>/dev/null) || fail "skip exit status 2"
case $o in
    "GOSAMPLE SKIP: "*) ok "failing devmem: SKIP and exit 0" ;;
    *) fail "no SKIP on a failing tool: $o" ;;
esac

# A tool that answers nonsense: SKIP, exit 0, and nothing on stdout before it.
printf '#!/bin/sh\necho not-a-register\n' > "$T/bin/devmem"
o=$(PATH="$T/bin:$PATH" sh "$T/sh/sample.sh" 2>/dev/null) || fail "skip exit status 3"
case $o in
    "GOSAMPLE SKIP: "*) ok "garbage value: SKIP and exit 0" ;;
    *) fail "no SKIP on a garbage value: $o" ;;
esac

# Read-only: the script never calls devmem with a value (a write) and never
# redirects into a file. Same check as scripts/am62p-dss-regdump.test.sh.
if grep -E 'devmem2? +"?[^ ]+"? +(32|w) +(0x|[$"])' "$here/am62p-gobit-sample.sh" >/dev/null; then
    fail "the sampler contains a devmem write form"
else
    ok "no devmem write form"
fi
w=$(grep -E '>[[:space:]]*"?/(dev|sys|proc)' "$here/am62p-gobit-sample.sh" | grep -v '/dev/null' || true)
if [ -n "$w" ]; then
    fail "the sampler writes under /dev, /sys or /proc: $w"
else
    ok "nothing written under /dev, /sys or /proc"
fi

# Bad arguments are a usage error, exit 2, not a SKIP.
rc=0
PATH="$T/bin:$PATH" sh "$T/sh/sample.sh" 0x3020a004 lots >/dev/null 2>&1 || rc=$?
[ "$rc" -eq 2 ] || fail "a bad COUNT exits $rc, want 2"
rc=0
PATH="$T/bin:$PATH" sh "$T/sh/sample.sh" a b c >/dev/null 2>&1 || rc=$?
[ "$rc" -eq 2 ] || fail "three arguments exit $rc, want 2"
ok "a bad argument is a usage error, exit 2"

# devmem2 is used when devmem is absent.
mkdir -p "$T/bin2"
cat > "$T/bin2/devmem2" <<'F'
#!/bin/sh
[ $# -eq 2 ] || exit 2
[ "$2" = w ] || exit 2
echo "Value at address $1: 0x00000021"
F
chmod +x "$T/bin2/devmem2"
o=$(PATH="$T/bin2:$T/empty" "$SHBIN" "$T/sh/sample.sh" 0x3020a004 3 2>/dev/null)
case $o in
    *"GOSAMPLE SKIP:"*) fail "devmem2 was not used" ;;
    *)
        n=$(printf '%s\n' "$o" | grep -c '^GOSAMPLE ')
        [ "$n" -eq 3 ] || fail "devmem2 path printed $n lines, want 3"
        ok "devmem2 fallback runs"
        ;;
esac

# --- the parser ------------------------------------------------------------

synth() { printf '%s\n' "$@"; }

# 1. No transition: GO stays clear the whole time.
synth 'GOSAMPLE 1000000000 0x00000001' \
      'GOSAMPLE 1002000000 0x00000001' \
      'GOSAMPLE 1004000000 0x00000001' > "$T/no-trans.txt"
o=$(python3 -I "$stats" "$T/no-trans.txt")
case $o in
    *"SETPERIODS periods=0 with-both-ends=0"*) ok "no transition: 0 periods" ;;
    *) fail "no transition: $o" ;;
esac
case $o in
    *"SETUS min=none median=none max=none"*) ok "no transition: no durations" ;;
    *) fail "no transition set a duration: $o" ;;
esac
case $o in
    *"GOSAMPLE BOUND"*) ok "no transition still prints the bound" ;;
    *) fail "no transition lost the bound line" ;;
esac
case $o in
    *"INTERVAL min=2000us median=2000us"*) ok "interval from a flat trace" ;;
    *) fail "wrong interval on a flat trace: $o" ;;
esac

# 2. One set period: seen set at 1001 ms and clear at 1004 ms, so 3000 us,
# with sample gaps of 1000, 2000 and 1000 us.
synth 'GOSAMPLE 1000000000 0x00000001' \
      'GOSAMPLE 1001000000 0x00000021' \
      'GOSAMPLE 1003000000 0x00000021' \
      'GOSAMPLE 1004000000 0x00000001' > "$T/one.txt"
o=$(python3 -I "$stats" "$T/one.txt")
case $o in
    *"SETPERIODS periods=1 with-both-ends=1 already-set-in-first-sample=0 open-at-end=0"*)
        ok "one period counted" ;;
    *) fail "one period: $o" ;;
esac
case $o in
    *"SETUS min=3000us median=3000us max=3000us"*) ok "one period: 3000us" ;;
    *) fail "one period duration: $o" ;;
esac
case $o in
    *"INTERVAL min=1000us median=1000us max=2000us"*) ok "one period: interval" ;;
    *) fail "one period interval: $o" ;;
esac
case $o in
    # max 3000 us plus two intervals of 1000 us.
    *"upper bound on the longest set period is 5000 us"*)
        ok "one period: upper bound is max plus two intervals" ;;
    *) fail "one period bound: $o" ;;
esac
case $o in
    *"span=4 ms"*) ok "the span is in ms" ;;
    *) fail "span: $o" ;;
esac

# 3. Many periods, strictly increasing stamps by construction: twenty runs of
# 100, 200, ... 2000 us between 100 us gaps.
t=1000000000
{
    echo "GOSAMPLE $t 0x00000001"
    i=0
    while [ $i -lt 20 ]; do
        t=$((t + 100000))
        echo "GOSAMPLE $t 0x00000021"
        k=0
        while [ $k -lt $i ]; do
            t=$((t + 100000))
            echo "GOSAMPLE $t 0x00000021"
            k=$((k + 1))
        done
        t=$((t + 100000))
        echo "GOSAMPLE $t 0x00000001"
        i=$((i + 1))
    done
} > "$T/many.txt"
o=$(python3 -I "$stats" "$T/many.txt")
case $o in
    *"samples=231"*"out-of-order=0"*"SETPERIODS periods=20 with-both-ends=20"*)
        ok "many periods counted, every stamp kept" ;;
    *) fail "many periods: $o" ;;
esac
case $o in
    *"SETUS min=100us median=1050us max=2000us"*) ok "many periods: 100 to 2000 us" ;;
    *) fail "many periods durations: $o" ;;
esac
nums=$(printf '%s\n' "$o" | sed -n 's/^GOSAMPLE SETUS min=\([0-9.]*\)us median=\([0-9.]*\)us max=\([0-9.]*\)us$/\1 \2 \3/p')
set -- $nums
if [ $# -eq 3 ] && [ "$1" -le "$2" ] && [ "$2" -le "$3" ]; then
    ok "many periods: min <= median <= max ($1 $2 $3)"
else
    fail "many periods: min/median/max not ordered: $nums"
fi

# 4. A period already set in the first sample (no measurable start) and one
# still open at the end of the trace.
synth 'GOSAMPLE 1000000000 0x00000021' \
      'GOSAMPLE 1001000000 0x00000021' \
      'GOSAMPLE 1002000000 0x00000001' \
      'GOSAMPLE 1003000000 0x00000021' > "$T/open.txt"
o=$(python3 -I "$stats" "$T/open.txt")
case $o in
    *"SETPERIODS periods=2 with-both-ends=0 already-set-in-first-sample=1 open-at-end=1"*)
        ok "an open period and an unknown start are both counted" ;;
    *) fail "open period: $o" ;;
esac
case $o in
    *"SETUS min=none median=none max=none"*)
        ok "neither end-measured period gets a duration" ;;
    *) fail "open period duration: $o" ;;
esac

# 5. Malformed lines: counted, listed on stderr, and the run still succeeds.
synth 'GOSAMPLE 1000000000 0x00000021' \
      'GOSAMPLE not-a-number 0x1' \
      'GOSAMPLE 1001000000 0xzz' \
      'nonsense here' \
      'GOSAMPLE 1002000000 0x00000001' > "$T/bad.txt"
o=$(python3 -I "$stats" "$T/bad.txt" 2>"$T/bad-err.txt") || fail "malformed input failed the run"
case $o in
    *"samples=2"*"malformed=3"*) ok "malformed lines counted, samples kept" ;;
    *) fail "malformed handling: $o" ;;
esac
[ "$(grep -c 'malformed line' "$T/bad-err.txt")" -eq 3 ] || fail "malformed lines not all reported"
ok "malformed lines reported on stderr"

# 6. SKIP-only input: no samples, and a bound line that claims nothing.
synth 'GOSAMPLE SKIP: /dev/mem is not readable' > "$T/skip.txt"
o=$(python3 -I "$stats" "$T/skip.txt") || fail "SKIP-only input failed the run"
case $o in
    *"NOSAMPLES"*) ok "SKIP-only: no samples" ;;
    *) fail "SKIP-only: $o" ;;
esac
case $o in
    *"not a statement about the GO bit"*) ok "SKIP-only claims nothing" ;;
    *) fail "SKIP-only bound line: $o" ;;
esac

# 7. A comment and a blank line are ignored.
synth '# a note' '' 'GOSAMPLE 1000000000 0x00000001' > "$T/comment.txt"
o=$(python3 -I "$stats" "$T/comment.txt")
case $o in
    *"samples=1 comments=1 malformed=0"*) ok "comments and blanks ignored" ;;
    *) fail "comment handling: $o" ;;
esac

# 8. A stamp that goes backwards is dropped and counted.
synth 'GOSAMPLE 2000000000 0x00000001' \
      'GOSAMPLE 1000000000 0x00000001' > "$T/back.txt"
o=$(python3 -I "$stats" "$T/back.txt")
case $o in
    *"samples=1"*"out-of-order=1"*) ok "a backwards stamp is dropped and counted" ;;
    *) fail "backwards stamp: $o" ;;
esac

# 9. Repeated stamps (a coarse clock) are kept and reported, not treated as gaps.
synth 'GOSAMPLE 1000000000 0x00000001' \
      'GOSAMPLE 1000000000 0x00000021' \
      'GOSAMPLE 1000000000 0x00000021' \
      'GOSAMPLE 1010000000 0x00000001' > "$T/tick.txt"
o=$(python3 -I "$stats" "$T/tick.txt")
case $o in
    *"samples=4"*"out-of-order=0"*) ok "repeated stamps are kept" ;;
    *) fail "repeated stamps: $o" ;;
esac
case $o in
    *"2 of 3 consecutive samples share a stamp"*) ok "repeated stamps are counted" ;;
    *) fail "repeated stamp count: $o" ;;
esac

# 10. --gobit picks another bit.
synth 'GOSAMPLE 1000000000 0x00000001' \
      'GOSAMPLE 1001000000 0x00000003' \
      'GOSAMPLE 1002000000 0x00000001' > "$T/bit1.txt"
o=$(python3 -I "$stats" --gobit 1 "$T/bit1.txt")
case $o in
    *"SETPERIODS periods=1 with-both-ends=1"*) ok "--gobit 1 finds the period" ;;
    *) fail "--gobit: $o" ;;
esac

# 11. Commit alignment: a commit before a set period gets a latency; a commit
# with no set period after it says so; a commit inside a running period is not
# counted as that period's.
synth 'GOSAMPLE 1000000000 0x00000001' \
      'GOSAMPLE 1000040000 0x00000021' \
      'GOSAMPLE 1002000000 0x00000021' \
      'GOSAMPLE 1002040000 0x00000001' \
      'GOSAMPLE 1003000000 0x00000021' \
      'GOSAMPLE 1005000000 0x00000001' > "$T/commits-trace.txt"
synth '999000000 scene-1-first' > "$T/commits.txt"
o=$(python3 -I "$stats" --commits "$T/commits.txt" \
        --commit-time-unit ns --commit-clock-offset-ns 0 "$T/commits-trace.txt")
case $o in
    *"GOSAMPLE COMMIT scene-1-first: set at +1040 us, clear at +3040 us, commit-to-latch <= 3040 us"*)
        ok "a commit is aligned to its set period" ;;
    *) fail "commit alignment: $o" ;;
esac
case $o in
    *"upper bounds on the true commit-to-latch latency"*)
        ok "the commit figure is labelled an upper bound" ;;
    *) fail "commit bound label: $o" ;;
esac

# A commit with nothing after it inside the trace.
synth '5000000000 late-commit' > "$T/commits2.txt"
o=$(python3 -I "$stats" --commits "$T/commits2.txt" \
        --commit-time-unit ns "$T/commits-trace.txt")
case $o in
    *"GOSAMPLE COMMIT late-commit: no set period at or after it"*)
        ok "a commit past the trace says so" ;;
    *) fail "commit past the trace: $o" ;;
esac

# A commit inside the only period of a trace is not that period's latch.
synth 'GOSAMPLE 1000000000 0x00000001' \
      'GOSAMPLE 1000040000 0x00000021' \
      'GOSAMPLE 1002000000 0x00000021' \
      'GOSAMPLE 1002040000 0x00000001' > "$T/commits-trace2.txt"
synth '1001000000 mid-commit' > "$T/commits3.txt"
o=$(python3 -I "$stats" --commits "$T/commits3.txt" \
        --commit-time-unit ns "$T/commits-trace2.txt")
case $o in
    *"GOSAMPLE COMMIT mid-commit: the set period was already going (960 us before the commit)"*)
        ok "a commit inside a run is not counted" ;;
    *) fail "commit inside a run: $o" ;;
esac

# A commit whose first set period is past the window.
synth '1000000000 windowed' > "$T/commits4.txt"
o=$(python3 -I "$stats" --commits "$T/commits4.txt" --commit-time-unit ns \
        --commit-window-us 1 "$T/commits-trace.txt")
case $o in
    *"past the 1 us window"*) ok "a commit past the window says so" ;;
    *) fail "commit past the window: $o" ;;
esac

# A malformed commit line is counted, not fatal.
synth 'oops' '999000000 good-one' > "$T/commits5.txt"
o=$(python3 -I "$stats" --commits "$T/commits5.txt" \
        --commit-time-unit ns "$T/commits-trace.txt")
case $o in
    *"1 malformed"*) ok "a malformed commit line is counted" ;;
    *) fail "malformed commit line: $o" ;;
esac

# 12. Errors and defaults.
python3 -I "$stats" "$T/no-such-file.txt" >/dev/null 2>&1 && fail "a missing FILE did not fail"
rc=0
python3 -I "$stats" --gobit 99 "$T/one.txt" >/dev/null 2>&1 || rc=$?
[ "$rc" -eq 2 ] || fail "--gobit 99 exits $rc, want 2"
rc=0
python3 -I "$stats" --nonsense "$T/one.txt" >/dev/null 2>&1 || rc=$?
[ "$rc" -eq 2 ] || fail "an unknown option exits $rc, want 2"
o=$(cat "$T/one.txt" | python3 -I "$stats")
case $o in
    *"SETPERIODS periods=1"*) ok "stdin is read when no FILE is given" ;;
    *) fail "stdin: $o" ;;
esac
python3 -I "$stats" --help >/dev/null 2>&1 || fail "--help did not exit 0"
ok "usage errors exit 2, stdin and --help work"

# 13. The whole chain: the sampler's own output, piped into the parser. Run
# with the uptime clock forced and no `date` on PATH, so the run does not
# depend on what the host has; /proc/uptime's centiseconds then show up as
# repeated stamps, which is what the parser is meant to cope with.
make_toggling
: > "$T/state"
PATH="$T/bin:/usr/bin:/bin" "$SHBIN" "$T/sh/sample-uptime.sh" 0x3020a004 40 2>/dev/null \
    | python3 -I "$stats" > "$T/chain.txt" || fail "the chain failed"
c=$(cat "$T/chain.txt")
case $c in
    *"SETPERIODS periods="*"SETUS"*) ok "sampler output feeds the parser" ;;
    *) fail "chain output: $c" ;;
esac
case $c in
    *"NOSAMPLES"*) fail "the chain collected no samples" ;;
    *) ok "the chain collected samples on the uptime clock" ;;
esac

[ "$fails" -eq 0 ] || { echo "$fails check(s) failed" >&2; exit 1; }
echo "ok"